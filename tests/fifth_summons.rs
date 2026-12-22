//! Fifth's summons (SRD 5.2.1): creatures a spell calls, which their caster
//! commands, taking their actions, turns and Prompts by the caster's seat
//! (see Commanded entities in docs/dsl/maps.md).

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

use std::path::PathBuf;

use charming_rpg_dsl::geometry::Point;
use charming_rpg_engine::Game;
use charming_rpg_engine::storage::{FixedClock, MemoryStorage};
use charming_rpg_engine::timeline::Answerer;
use charming_rpg_engine::world::{EntityId, Input, Inputs, Value};

mod support;
use support::{accepted, id, private};

/// Mira, a wizard who knows every summoning spell, in a seat of her own,
/// in a copy of the crypt.
const SUMMONER: &str = r#"
entity "mira" {
  type         = character
  name         = "Mira"
  location     = crypt
  at           = point(4, 3)
  INT_BASE     = 16
  LEVEL        = 9
  WIZARD_LEVEL = 9
  SLOTS        = [4, 3, 3, 3, 1, 0, 0, 0, 0]
  abilities    = [alarm, animate_dead, find_familiar, find_steed, giant_insect, silence, summon_dragon]
}
"#;

/// The crypt with Mira in it, written once: the tests run at the same time,
/// and one must not read the file while another writes it.
fn summoner_dir() -> &'static PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fifth_crypt_summoner");
        std::fs::create_dir_all(&dir).unwrap();
        let scenario =
            std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
        let seats = (
            "players            = [brannoc, wren, ilse, tamsin, novice]",
            "players            = [brannoc, wren, ilse, tamsin, novice, mira]",
        );
        assert!(scenario.contains(seats.0));
        let scenario = scenario.replacen(seats.0, seats.1, 1);
        std::fs::write(dir.join("scenario.charmrpg"), scenario + SUMMONER).unwrap();
        dir
    })
}

fn crypt(seed: u64) -> Game<MemoryStorage> {
    let defs = support::load_cached(&private("systems/fifth"), summoner_dir());
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

/// Casts a spell: its option by label, each input chosen by the label of
/// its option, then a point on the map.
fn cast(
    game: &mut Game<MemoryStorage>,
    who: EntityId,
    action: &str,
    label: &str,
    choices: &[&str],
    at: (i64, i64),
) {
    let option = game
        .actions_for(who)
        .into_iter()
        .find(|o| o.action == action && o.label.starts_with(label))
        .unwrap_or_else(|| panic!("no {action} {label}"));
    let mut inputs: Inputs = option.inputs;
    for choice in choices {
        let next = game
            .choosing(who, action, &inputs, Answerer::Player)
            .unwrap()
            .next
            .unwrap();
        let picked = next
            .options
            .iter()
            .find(|o| o.label == *choice)
            .unwrap_or_else(|| {
                panic!(
                    "no {choice} for {}: {:?}",
                    next.name,
                    next.options.iter().map(|o| &o.label).collect::<Vec<_>>()
                )
            });
        inputs.insert(next.name.clone(), picked.input.clone());
    }
    let there = game
        .choosing(who, action, &inputs, Answerer::Player)
        .unwrap()
        .next
        .unwrap();
    inputs.insert(
        there.name,
        Input::Point {
            point: Point::whole(at.0, at.1).unwrap(),
            version: None,
        },
    );
    accepted(
        game.submit_as(Some(who), action, &inputs, Answerer::Player)
            .unwrap(),
    );
}

/// Casts a ritual whose point is asked first: the point, then each choice by
/// the label of its option.
fn cast_there_first(
    game: &mut Game<MemoryStorage>,
    who: EntityId,
    action: &str,
    label: &str,
    choices: &[&str],
    at: (i64, i64),
) {
    let option = game
        .actions_for(who)
        .into_iter()
        .find(|o| o.action == action && o.label.starts_with(label))
        .unwrap_or_else(|| panic!("no {action} {label}"));
    let mut inputs: Inputs = option.inputs;
    let there = game
        .choosing(who, action, &inputs, Answerer::Player)
        .unwrap()
        .next
        .unwrap();
    inputs.insert(
        there.name,
        Input::Point {
            point: Point::whole(at.0, at.1).unwrap(),
            version: None,
        },
    );
    for choice in choices {
        let next = game
            .choosing(who, action, &inputs, Answerer::Player)
            .unwrap()
            .next
            .unwrap();
        let picked = next
            .options
            .iter()
            .find(|o| o.label == *choice)
            .unwrap_or_else(|| panic!("no {choice} for {}", next.name));
        inputs.insert(next.name.clone(), picked.input.clone());
    }
    accepted(
        game.submit_as(Some(who), action, &inputs, Answerer::Player)
            .unwrap(),
    );
}

fn made(game: &Game<MemoryStorage>, definition: &str) -> EntityId {
    let of = |e: &&charming_rpg_engine::world::Entity| e.definition.as_deref() == Some(definition);
    game.world().things().find(of).map(|e| e.id).unwrap()
}

fn read(game: &Game<MemoryStorage>, who: EntityId, attribute: &str) -> Value {
    game.attribute(who, attribute).unwrap()
}

/// Find Familiar: an owl, on Mira's side, which her seat commands, with its
/// actions listed under its name.
#[test]
fn a_familiar_is_its_casters_to_command() {
    let mut game = crypt(1);
    let mira = id(&game, "mira");
    cast(
        &mut game,
        mira,
        "find_familiar",
        "Find Familiar",
        &["Owl"],
        (4, 4),
    );
    let owl = made(&game, "owl");
    assert_eq!(read(&game, owl, "COMMANDER"), Value::Entity(mira));
    assert_eq!(read(&game, owl, "SIDE"), read(&game, mira, "SIDE"));
    assert_eq!(game.commanding(mira), [owl]);
    let theirs = game.seat_actions(mira);
    assert!(
        theirs
            .iter()
            .any(|o| o.actor == Some(owl) && o.label.starts_with("Owl: ")),
        "{:?}",
        theirs.iter().map(|o| &o.label).collect::<Vec<_>>()
    );
    // One familiar only.
    assert!(
        game.actions_for(mira)
            .iter()
            .all(|o| o.action != "find_familiar")
    );
}

/// SRD 5.2.1's Ritual rule: "The Ritual version of a spell takes 10 minutes
/// longer to cast than normal" and spends no slot, and a spell cast over a
/// minute or more needs Concentration, which broken makes it fail. Find
/// Familiar (1 hour, so 700 rounds as a ritual) puts its familiar down as the
/// ritual ends; broken off, none appears and no slot is spent.
#[test]
fn find_familiar_is_cast_as_a_ritual() {
    let mut game = crypt(1);
    let mira = id(&game, "mira");
    let slots = read(&game, mira, "SLOTS");
    cast_there_first(
        &mut game,
        mira,
        "find_familiar_ritual",
        "Find Familiar (ritual",
        &["Owl"],
        (4, 4),
    );
    assert_eq!(game.time_request().unwrap().amount, 700);
    // Nothing yet: it is the ritual's end which brings the familiar
    assert!(game.commanding(mira).is_empty());
    accepted(game.approve_time_sure().unwrap());
    let owl = made(&game, "owl");
    assert_eq!(read(&game, owl, "COMMANDER"), Value::Entity(mira));
    assert_eq!(game.commanding(mira), [owl]);
    assert_eq!(read(&game, mira, "SLOTS"), slots, "no slot spent");
    // One familiar only
    assert!(
        game.actions_for(mira)
            .iter()
            .all(|o| o.action != "find_familiar_ritual")
    );

    // Broken off, the spell fails
    let mut game = crypt(1);
    let mira = id(&game, "mira");
    cast_there_first(
        &mut game,
        mira,
        "find_familiar_ritual",
        "Find Familiar (ritual",
        &["Owl"],
        (4, 4),
    );
    accepted(game.hold_time().unwrap());
    accepted(
        game.run_command(
            "break_off_ritual",
            &[mira],
            std::collections::BTreeMap::new(),
        )
        .unwrap(),
    );
    accepted(game.advance_time_sure(700).unwrap());
    assert!(game.commanding(mira).is_empty(), "the spell fails");
}

/// "The Ritual version of a spell takes 10 minutes longer to cast than
/// normal": Alarm's casting time is 1 minute, so its ritual takes 11 (110
/// rounds), where a spell of an action takes 10 (101).
#[test]
fn a_ritual_takes_ten_minutes_more_than_the_spells_own_time() {
    let mut game = crypt(1);
    let mira = id(&game, "mira");
    let option = game
        .actions_for(mira)
        .into_iter()
        .find(|o| o.label == "Cast Alarm (ritual, 11 minutes)")
        .expect("no ritual of Alarm");
    accepted(
        game.submit_as(Some(mira), &option.action, &option.inputs, Answerer::Player)
            .unwrap(),
    );
    assert_eq!(game.time_request().unwrap().amount, 110);
}

/// Silence as a ritual: the sphere is put down as the ritual ends, with no
/// slot spent.
#[test]
fn silence_is_cast_as_a_ritual() {
    let mut game = crypt(1);
    let mira = id(&game, "mira");
    let slots = read(&game, mira, "SLOTS");
    cast(
        &mut game,
        mira,
        "silence_ritual",
        "Silence (ritual",
        &[],
        (6, 4),
    );
    assert_eq!(game.time_request().unwrap().amount, 101);
    let sphere = |game: &Game<MemoryStorage>| {
        game.world()
            .things()
            .any(|e| e.definition.as_deref() == Some("silence_sphere"))
    };
    assert!(!sphere(&game));
    accepted(game.approve_time_sure().unwrap());
    assert!(sphere(&game));
    assert_eq!(read(&game, mira, "SLOTS"), slots, "no slot spent");
}

/// Find Steed: an Otherworldly Steed with the slot's Armor Class and Hit
/// Points, which goes straight after Mira in a fight.
#[test]
fn a_steed_shares_its_casters_initiative_and_grows_with_the_slot() {
    let mut game = crypt(1);
    let mira = id(&game, "mira");
    let goblin = id(&game, "goblin_1");
    accepted(game.set_encounter(true, Some(vec![mira, goblin])).unwrap());
    let option = game
        .actions_for(mira)
        .into_iter()
        .find(|o| o.action == "find_steed" && o.label.contains("Level 3"));
    let label = option.map_or("Find Steed".to_string(), |o| o.label);
    cast(&mut game, mira, "find_steed", &label, &["fey"], (4, 4));
    let steed = made(&game, "otherworldly_steed");
    let level = if label.contains("Level 3") { 3 } else { 2 };
    assert_eq!(read(&game, steed, "HP_MAX"), Value::whole(5 + 10 * level));
    assert_eq!(read(&game, steed, "NATURAL_AC"), Value::whole(10 + level));
    // "Fly 60 ft. (requires level 4+ spell)": not with a 2nd or 3rd-level slot
    assert_eq!(read(&game, steed, "FLY_SPEED"), Value::whole(0));
    let turns = (*game.world().time.turns).clone().unwrap();
    let order: Vec<EntityId> = turns.slots.iter().map(|s| s.rolled_by).collect();
    let at = order.iter().position(|e| *e == mira).unwrap();
    assert_eq!(order.get(at + 1), Some(&steed), "{order:?}");
}

/// Summon Dragon: a Draconic Spirit, kept up by concentration, which goes
/// when Mira stops concentrating.
#[test]
fn a_dragon_spirit_goes_when_concentration_ends() {
    let mut game = crypt(1);
    let mira = id(&game, "mira");
    cast(
        &mut game,
        mira,
        "summon_dragon",
        "Summon Dragon",
        &[],
        (5, 4),
    );
    let spirit = made(&game, "draconic_spirit");
    assert_eq!(read(&game, spirit, "HP_MAX"), Value::whole(50));
    assert_eq!(read(&game, spirit, "NATURAL_AC"), Value::whole(19));
    assert_eq!(read(&game, spirit, "FLY_SPEED"), Value::whole(60));
    let stop = game
        .actions_for(mira)
        .into_iter()
        .find(|o| o.label.starts_with("Stop Concentrating: Draconic Spirit"))
        .unwrap();
    accepted(
        game.submit_as(Some(mira), &stop.action, &stop.inputs, Answerer::Player)
            .unwrap(),
    );
    assert!(game.world().entity(spirit).is_none());
}

/// A Draconic Spirit is immune to Poisoned, which its stat block says in
/// a word nothing matched before conditions were statuses (see Immunity in
/// DSL.md).
#[test]
fn a_dragon_spirit_cannot_be_poisoned() {
    let mut game = crypt(1);
    let mira = id(&game, "mira");
    cast(
        &mut game,
        mira,
        "summon_dragon",
        "Summon Dragon",
        &[],
        (5, 4),
    );
    let spirit = made(&game, "draconic_spirit");
    let edit = charming_rpg_engine::world::Edit::StartStatus {
        until: None,
        entity: spirit,
        status: "poisoned".into(),
        lasts: None,
        anyway: false,
        source: None,
    };
    let outcome = game.edit(edit, None).unwrap();
    assert!(
        matches!(&outcome, charming_rpg_engine::Outcome::Halted { reason } if reason.starts_with("Draconic Spirit is immune to Poisoned.")),
        "{outcome:?}"
    );
}

/// Animate Dead: a Skeleton from bones, which Mira commands.
#[test]
fn the_dead_rise_to_their_casters_command() {
    let mut game = crypt(1);
    let mira = id(&game, "mira");
    cast(
        &mut game,
        mira,
        "animate_dead",
        "Animate Dead",
        &["A Skeleton"],
        (4, 4),
    );
    let skeleton = game
        .commanding(mira)
        .into_iter()
        .find(|e| {
            game.world()
                .entity(*e)
                .and_then(|e| e.definition.as_deref())
                == Some("skeleton")
        })
        .unwrap();
    assert_eq!(read(&game, skeleton, "SIDE"), read(&game, mira, "SIDE"));
}
