//! A library character of Fifth taken back from its seat and brought in
//! again, as the server does it, its world read again from its file between
//! each step (see Taking a character back in docs/engine/characters.md, and What the play-test
//! of MVPs 55 and 56 found in BACKLOG.md): a cleric wearing a Cloak of
//! Protection, with Shield of Faith on, freed from its seat, another
//! character brought in and taken back, then this one again, which plays on.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

use std::path::{Path, PathBuf};

use charming_rpg_dsl::decimal::Decimal;
use charming_rpg_dsl::model::GameDefinition;
use charming_rpg_engine::draft::{self, Draft, Finished, Request};
use charming_rpg_engine::storage::FixedClock;
use charming_rpg_engine::timeline::Answerer;
use charming_rpg_engine::world::{Edit, EntityId, Input, Inputs, Value};
use charming_rpg_engine::{Game, Outcome};
use charming_rpg_storage::SqliteStorage;

fn private(dir: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(dir)
}

fn fifth() -> GameDefinition {
    charming_rpg_dsl::load_system(&private("systems/fifth"))
        .unwrap_or_else(|f| panic!("{}", f.render()))
}

/// A cleric of Fifth, made as a player makes one, with Magic Initiate's
/// Shield of Faith, always prepared.
fn cleric(game: &GameDefinition, name: &str) -> (Draft, Finished) {
    let mut d = draft::new_draft(game, 5).unwrap();
    let mut choose = |step: &str, request: Request| {
        draft::choose(game, &mut d, step, &request).unwrap_or_else(|e| panic!("{step}: {e}"));
    };
    let pick = |chosen: &[&str]| Request::Picked {
        chosen: chosen.iter().map(|c| c.to_string()).collect(),
    };
    let value = |id: &str, n: i64| Request::Value {
        id: id.into(),
        value: Decimal::from_int(n).unwrap(),
    };
    choose("name", Request::Text { text: name.into() });
    choose("class", pick(&["cleric"]));
    choose("class_kit", pick(&["class_gold"]));
    choose("species", pick(&["elf"]));
    choose("background", pick(&["acolyte"]));
    choose("background_scores", value("INT_BG", 2));
    choose("background_scores", value("CHA_BG", 1));
    choose("origin_feat", pick(&["feat_mi_cleric_wis"]));
    choose("kit_choice", pick(&["background_kit"]));
    choose("lineage", pick(&["high_elf"]));
    choose("origin_casting", pick(&["casting_intelligence"]));
    choose("keen_senses", pick(&["skill_perception"]));
    choose("method", pick(&["standard_array"]));
    for (id, n) in [
        "WIS_BASE", "CON_BASE", "STR_BASE", "DEX_BASE", "INT_BASE", "CHA_BASE",
    ]
    .iter()
    .zip([15, 14, 13, 12, 10, 8])
    {
        choose("abilities", value(id, n));
    }
    choose("divine_order", pick(&["protector"]));
    choose(
        "prepared",
        pick(&["bless", "cure_wounds", "guiding_bolt", "healing_word"]),
    );
    choose("languages", pick(&["dwarvish_tongue", "draconic_tongue"]));
    choose("skills", pick(&["skill_medicine", "skill_history"]));
    choose("cantrips", pick(&["sacred_flame", "guidance", "light"]));
    choose(
        "initiate_cantrips",
        pick(&["thaumaturgy", "spare_the_dying"]),
    );
    choose("initiate_spell", pick(&["shield_of_faith"]));
    let done = draft::finish(game, &d).unwrap_or_else(|e| panic!("{e}"));
    (d, done)
}

/// The world, read again from its file, as the server does whenever it
/// opens a world it had closed.
fn reopened(game: Game<SqliteStorage>, path: &Path) -> Game<SqliteStorage> {
    drop(game);
    let storage = SqliteStorage::open_file(path).unwrap();
    Game::resume(storage, Box::new(FixedClock(0))).unwrap()
}

#[track_caller]
fn accepted(outcome: Outcome) {
    assert!(matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
}

fn labels(game: &Game<SqliteStorage>, who: EntityId, action: &str) -> Vec<String> {
    game.actions_for(who)
        .into_iter()
        .filter(|o| o.action == action)
        .map(|o| o.label)
        .collect()
}

/// `who` takes the option of an action whose label starts so.
#[track_caller]
fn take(
    game: &mut Game<SqliteStorage>,
    who: EntityId,
    action: &str,
    label: &str,
    more: &[(&str, Value)],
) {
    let mut given: Inputs = game
        .actions_for(who)
        .into_iter()
        .find(|o| o.action == action && o.label.starts_with(label))
        .unwrap_or_else(|| panic!("no {action} {label}: {:?}", labels(game, who, action)))
        .inputs;
    for (name, value) in more {
        given.insert((*name).to_string(), Input::of(value));
    }
    accepted(
        game.submit_as(Some(who), action, &given, Answerer::Player)
            .unwrap(),
    );
}

fn has(game: &Game<SqliteStorage>, who: EntityId, status: &str) -> bool {
    game.world()
        .instances
        .iter()
        .any(|i| i.target == who && i.status == status)
}

fn number(game: &Game<SqliteStorage>, who: EntityId, attr: &str) -> i64 {
    match game.attribute(who, attr).unwrap() {
        Value::Number(n) => n.to_string().parse().unwrap(),
        other => panic!("{attr} is {other:?}"),
    }
}

/// What the library has back, as the server takes it: the seat's statuses
/// ended first, then what it gives back, then the seat released.
struct Back {
    name: String,
    attributes: std::collections::BTreeMap<String, Value>,
    items: Vec<charming_rpg_engine::draft::HeldItem>,
    made_from: Option<Draft>,
}

fn take_back(game: &mut Game<SqliteStorage>, seat: EntityId) -> Back {
    match game.end_statuses_of(seat).unwrap() {
        None | Some(Outcome::Accepted { .. }) => {}
        Some(other) => panic!("its statuses did not end: {other:?}"),
    }
    let back = game.returned_character(seat);
    let name = back.name.clone();
    accepted(
        game.release_library_seat(seat, &format!("{name} goes back to its library"))
            .unwrap()
            .unwrap(),
    );
    // Stored as the library stores it, as JSON
    let items = serde_json::to_string(&back.items).unwrap();
    Back {
        name,
        attributes: back.attributes,
        items: serde_json::from_str(&items).unwrap(),
        made_from: back.choices.map(|c| c.made_from),
    }
}

fn bring_in(game: &mut Game<SqliteStorage>, seat: EntityId, library: &str, c: &Back) {
    accepted(
        game.seat_library_character(
            seat,
            "GM",
            library,
            &c.name,
            &c.attributes,
            &c.items,
            c.made_from.as_ref(),
            None,
            &[],
            &[],
        )
        .unwrap(),
    );
}

#[test]
fn a_cleric_taken_back_and_brought_in_again_plays_on() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("crypt.db");
    let defs =
        charming_rpg_dsl::load_game(&private("systems/fifth"), &private("scenarios/fifth_crypt"))
            .unwrap_or_else(|f| panic!("{}", f.render()));
    let storage = SqliteStorage::create_file(&path).unwrap();
    let mut game = Game::create_seeded(defs, storage, Box::new(FixedClock(0)), 1).unwrap();
    let system = fifth();
    let seat = game.by_key("novice").unwrap();

    // Bramble comes in from a library, wears a Cloak of Protection, attuned,
    // and casts Shield of Faith on herself
    let (made, done) = cleric(&system, "Bramble");
    let bramble = Back {
        name: done.name,
        attributes: done.attributes,
        items: done.items,
        made_from: Some(made),
    };
    bring_in(&mut game, seat, "bramble-1", &bramble);
    let bare = number(&game, seat, "AC");
    let cloak = Edit::Create {
        description: None,
        key: Some("cloak_of_protection_found".into()),
        name: "cloak_of_protection".into(),
        entity_type: None,
        definition: Some("cloak_of_protection".into()),
        location: Some(seat),
        holder: Some("pack".into()),
        values: Default::default(),
    };
    accepted(game.edit(cloak, None).unwrap());
    take(&mut game, seat, "put_on", "Put on cloak_of_protection", &[]);
    take(
        &mut game,
        seat,
        "attune",
        "Attune to cloak_of_protection",
        &[],
    );
    // The hour it takes, which The Crypt's GM approves
    if game.time_request().is_some() {
        accepted(game.approve_time_sure().unwrap());
    }
    assert_eq!(number(&game, seat, "AC"), bare + 1, "the cloak's 1");
    take(
        &mut game,
        seat,
        "shield_of_faith",
        "Shield of Faith on Bramble",
        &[("level", Value::whole(1))],
    );
    assert!(has(&game, seat, "faithful"));
    let worn = number(&game, seat, "AC");
    assert_eq!(worn, bare + 1 + 2, "the cloak's 1 and the shield's 2");
    let mut game = reopened(game, &path);

    // Freed: Shield of Faith ends as it goes back, and the cloak goes with it
    // What it learnt goes back, so the player is not told it is left
    let told = game.returned_character(seat);
    assert_eq!(told.left_behind, Vec::<String>::new());
    assert!(told.items.iter().any(|i| i.definition == "shield_of_faith"));
    let back = take_back(&mut game, seat);
    assert!(
        back.items
            .iter()
            .any(|i| i.definition == "cloak_of_protection"),
        "{:?}",
        back.items
    );
    let mut game = reopened(game, &path);

    // Another library character takes the seat, and goes back in turn
    let (made, done) = cleric(&system, "Hob");
    let hob = Back {
        name: done.name,
        attributes: done.attributes,
        items: done.items,
        made_from: Some(made),
    };
    bring_in(&mut game, seat, "hob-1", &hob);
    assert_eq!(game.name(seat), "Hob");
    assert!(!has(&game, seat, "faithful"));
    let mut game = reopened(game, &path);
    take_back(&mut game, seat);
    let mut game = reopened(game, &path);

    // Bramble again, as the library has her, and she plays on: the cloak
    // on, Shield of Faith to cast again
    bring_in(&mut game, seat, "bramble-1", &back);
    let mut game = reopened(game, &path);
    assert_eq!(game.name(seat), "Bramble");
    assert!(!has(&game, seat, "faithful"));
    // The cloak worn again, and still attuned: an item's own values go back
    // to a library with it (SRD 5.2.1, Attunement: it ends only as its rules
    // say), so she does not spend the hour again, and has its 1
    let worn_cloak = game.attribute(seat, "cloak").unwrap();
    assert_ne!(worn_cloak, Value::Null);
    let Value::Entity(cloak) = worn_cloak else {
        panic!("{worn_cloak:?}")
    };
    assert_eq!(
        game.attribute(cloak, "ATTUNED").unwrap(),
        Value::Bool(true),
        "attuned still"
    );
    // Attuned to her, not to the seat's old self: the id is the seat's
    assert_eq!(
        game.attribute(cloak, "ATTUNED_TO").unwrap(),
        Value::Entity(seat)
    );
    assert_eq!(number(&game, seat, "AC"), bare + 1, "the cloak's 1");
    assert!(
        labels(&game, seat, "attune").is_empty(),
        "nothing to attune"
    );
    // Back with the bonus action she spent, which a round gives her again,
    // as it would have in the world (SRD 5.2.1, Bonus Actions: one on each
    // turn)
    assert_eq!(number(&game, seat, "BONUS_ACTIONS"), 0);
    accepted(game.advance_time_sure(1).unwrap());
    take(
        &mut game,
        seat,
        "shield_of_faith",
        "Shield of Faith on Bramble",
        &[("level", Value::whole(1))],
    );
    assert!(has(&game, seat, "faithful"));
}
