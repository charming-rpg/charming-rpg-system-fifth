//! Fifth's recipes (see Fifth's recipes in its PLAN.md): each answered with
//! real answers, the blocks it makes written into The Crypt as the page
//! writes them, loaded, and played. The trap springs, is found and
//! disarmed, the door is forced,
//! the key unlocks its door, the person is met and reminded of, and the way on moves whoever stops
//! there.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;

use std::collections::BTreeMap;

use charming_rpg_dsl::model::GameDefinition;
use charming_rpg_dsl::recipe::{Answer, MadeBlock, Taken, make};
use charming_rpg_dsl::structure::{Edit as FileEdit, edit_hcl, map_with};
use fifth::*;
use serde_json::{Value as Json, json};

/// A place below The Crypt, for a way on to lead to.
const CELLAR: &str = r#"
map "cellar" {
  type    = place
  name    = "The Cellar"
  grid    = "square"
  columns = 8
  rows    = 8
  scale   = 5

  entry {
    from = crypt
    at   = point(1, 1)
  }
}
"#;

/// A game from a scenario's text, in a folder of its own.
fn load(text: &str, name: &str) -> GameDefinition {
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fifth_recipes_{name}_{call}"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("scenario.charmrpg"), text).unwrap();
    charming_rpg_dsl::load_game(&private("systems/fifth"), &dir)
        .unwrap_or_else(|f| panic!("{}", f.render()))
}

/// The blocks a recipe made, written into a scenario's file as the page
/// writes them: a map's inside its block, the rest after the others.
fn written(mut text: String, made: &[MadeBlock]) -> String {
    let mut inside: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for block in made {
        if let Some(map) = &block.into {
            inside.entry(map).or_default().push(block.text.clone());
        }
    }
    for (map, children) in inside {
        let (at, block) = map_with(&text, map, &children).unwrap().unwrap();
        text = edit_hcl(
            &text,
            &FileEdit::SetBlock {
                at: vec![at],
                text: block,
            },
        )
        .unwrap();
    }
    for block in made.iter().filter(|b| b.into.is_none()) {
        text = edit_hcl(
            &text,
            &FileEdit::SetBlock {
                at: vec![],
                text: block.text.clone(),
            },
        )
        .unwrap();
    }
    text
}

/// The Crypt with `more`, then a recipe answered and what it made written
/// into it, loaded: the game, and the blocks.
fn made(more: &str, recipe: &str, given: &[(&str, Json)]) -> (GameDefinition, Vec<MadeBlock>) {
    let scenario =
        std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
    let text = format!("{scenario}{more}");
    let before = load(&text, recipe);
    let found = before.recipes.iter().find(|r| r.name == recipe).unwrap();
    let answers: BTreeMap<String, Answer> = given
        .iter()
        .map(|(ask, json)| {
            let kind = &found.ask(ask).unwrap().kind;
            (ask.to_string(), Answer::read(kind, json).unwrap())
        })
        .collect();
    let blocks = make(found, &answers, &Taken::of(&before), Some(&before))
        .unwrap_or_else(|e| panic!("{e:?}"));
    (load(&written(text, &blocks), recipe), blocks)
}

fn world(game: GameDefinition) -> Game<MemoryStorage> {
    Game::create_seeded(game, MemoryStorage::default(), Box::new(FixedClock(0)), 3).unwrap()
}

/// Walks a character along a route, as its player, rolling what it must.
fn walk(game: &mut Game<MemoryStorage>, who: EntityId, route: &[(i64, i64)]) {
    let path = route
        .iter()
        .map(|(x, y)| Point::whole(*x, *y).unwrap())
        .collect();
    let given = Inputs::from([(
        "route".to_string(),
        Input::Path {
            path,
            version: None,
        },
    )]);
    let mut outcome = take(game, who, "walk", given);
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(true, Answerer::Player).unwrap();
    }
}

/// Whether a map's trigger, or a zone's, by its name, fired for `who`.
fn fired(game: &Game<MemoryStorage>, trigger: &str, who: EntityId) -> bool {
    game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::TriggerFired { name, .. } | EntryKind::ZoneFired { name, .. } if name == trigger)
            && e.target == Some(who)
    })
}

fn said(game: &Game<MemoryStorage>) -> String {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Message { .. } => Some(game.entry_text(e, false)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn map_of(game: &Game<MemoryStorage>, who: EntityId) -> EntityId {
    game.world()
        .entity(who)
        .unwrap()
        .location
        .as_ref()
        .unwrap()
        .parent()
}

/// A trap asked for over the cells of an area the map has is put on that
/// area, and no second is made over it.
#[test]
fn a_trap_over_the_cells_of_an_area_uses_it() {
    let (defs, made) = made(
        "",
        "trap",
        &[
            ("name", json!("Loose flagstones")),
            (
                "where",
                json!({"map": "crypt", "cells": [{"x": "5", "y": "5"}, {"x": "5", "y": "4"}]}),
            ),
        ],
    );
    let keys: Vec<(&str, &str)> = made
        .iter()
        .map(|b| (b.kind.as_str(), b.key.as_str()))
        .collect();
    assert_eq!(keys, [("entity", "loose_flagstones")]);
    assert!(made[0].text.contains("WHERE      = region.pit"), "{made:?}");
    // It stands on the area's first cell, by row, then column
    assert!(
        made[0].text.contains("at         = point(5, 4)"),
        "{made:?}"
    );
    let crypt = defs.entities.iter().find(|e| e.key == "crypt").unwrap();
    let regions = &crypt.map.as_ref().unwrap().regions;
    assert_eq!(
        regions
            .iter()
            .filter(|r| r.name.starts_with("loose"))
            .count(),
        0
    );
}

#[test]
fn the_trap_springs_on_whoever_steps_there() {
    let (defs, made) = made(
        "",
        "trap",
        &[
            ("name", json!("Tilting flagstone")),
            (
                "where",
                json!({"map": "crypt", "cells": [{"x": "11", "y": "4"}, {"x": "11", "y": "5"}]}),
            ),
            ("dc", json!(30)),
            ("kind", json!("fire")),
            ("prone", json!(true)),
        ],
    );
    // Whether it knocks them prone is asked, as the map's trigger form does
    assert!(
        made.iter().any(|b| b.text.contains("PRONE      = true")),
        "{made:?}"
    );
    // Its damage type is asked, not chosen for the GM
    assert!(
        made.iter()
            .any(|b| b.text.contains("KIND       = \"fire\"")),
        "{made:?}"
    );
    let keys: Vec<(&str, &str)> = made
        .iter()
        .map(|b| (b.kind.as_str(), b.key.as_str()))
        .collect();
    assert_eq!(
        keys,
        [
            ("region", "tilting_flagstone"),
            ("entity", "tilting_flagstone")
        ]
    );
    // Hidden, as a trap is, and for any creature
    let crypt_map = defs.entities.iter().find(|e| e.key == "crypt").unwrap();
    let region = &crypt_map.map.as_ref().unwrap().regions.last().unwrap();
    assert_eq!(region.name, "tilting_flagstone");
    assert!(!region.visible);

    let mut game = world(defs);
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 10, 4);
    let before = number(&game, brannoc, "HP");
    walk(&mut game, brannoc, &[(11, 4)]);
    assert!(fired(&game, "trap.spring", brannoc));
    // A save against DC 30 is never held, so he is caught, and hurt
    let said = said(&game);
    assert!(
        said.contains("Tilting flagstone! Brannoc makes a Dexterity saving throw, ")
            && said.contains(" against DC 30, and is caught."),
        "{said}"
    );
    assert!(number(&game, brannoc, "HP") < before);
}

/// The Crypt with thieves' tools in Wren's pack.
const TOOLS: &str = r#"
entity "wren_tools" {
  definition = thieves_tools
  location   = wren
  holder     = "pack"
}
"#;

/// A trap made by the recipe is hidden until found, and then disarmed with
/// thieves' tools against the DC asked, from beside it; disarmed, it sets
/// nothing off.
#[test]
fn the_trap_is_found_and_disarmed() {
    let (defs, _) = made(
        TOOLS,
        "trap",
        &[
            ("name", json!("Tripwire")),
            (
                "where",
                json!({"map": "crypt", "cells": [{"x": "11", "y": "4"}]}),
            ),
            ("find_dc", json!(1)),
            ("disarm_dc", json!(1)),
        ],
    );
    let mut game = world(defs);
    let (wren, trap) = (id(&game, "wren"), id(&game, "tripwire"));
    stand(&mut game, wren, 10, 5);
    assert!(
        labels(&game, wren, "disarm_trap").is_empty(),
        "not yet found"
    );
    let mut outcome = take(&mut game, wren, "search_for_traps", Inputs::new());
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(true, Answerer::Player).unwrap();
    }
    accepted(outcome);
    assert_eq!(game.attribute(trap, "FOUND").unwrap(), Value::Bool(true));
    if game.time_request().is_some() {
        accepted(game.approve_time_sure().unwrap());
    }
    let disarm = offer(&game, wren, "disarm_trap", "Disarm Tripwire (DC 1)");
    let mut outcome = take(&mut game, wren, "disarm_trap", disarm);
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(true, Answerer::Player).unwrap();
    }
    accepted(outcome);
    assert!(
        said(&game).contains("and it is disarmed."),
        "{}",
        said(&game)
    );
    assert_eq!(game.attribute(trap, "DISARMED").unwrap(), Value::Bool(true));
    // It needs a check, so it is not made safe without one
    assert!(labels(&game, wren, "make_trap_safe").is_empty());
    walk(&mut game, wren, &[(11, 5), (11, 4)]);
    assert!(!fired(&game, "trap.spring", wren));
}

#[test]
fn the_locked_door_is_forced() {
    let (defs, made) = made(
        "",
        "locked_door",
        &[
            ("name", json!("The north door")),
            (
                "line",
                json!({"map": "crypt", "points": [{"x": "9", "y": "3"}, {"x": "9", "y": "7"}]}),
            ),
            ("lock_dc", json!(12)),
            ("force_dc", json!(1)),
        ],
    );
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].key, "the_north_door");
    assert_eq!(made[0].into, None);
    let mut game = world(defs);
    let door = id(&game, "the_north_door");
    let wren = id(&game, "wren");
    assert_eq!(game.attribute(door, "LOCKED").unwrap(), Value::Bool(true));
    assert_eq!(number(&game, door, "LOCK_DC"), 12);
    assert_eq!(number(&game, door, "FORCE_DC"), 1);
    // Shut, it stops her at the doorway
    stand(&mut game, wren, 8, 4);
    let _ = take(&mut game, wren, "walk", {
        let path = vec![Point::whole(9, 4).unwrap(), Point::whole(10, 4).unwrap()];
        Inputs::from([(
            "route".to_string(),
            Input::Path {
                path,
                version: None,
            },
        )])
    });
    assert_ne!(game.world().position(wren), Point::whole(10, 4));
    // Forced, with a Strength (Athletics) check against its DC
    assert_eq!(
        labels(&game, wren, "force_door"),
        ["Force The north door (DC 1)"]
    );
    let heave = offer(&game, wren, "force_door", "Force The north door (DC 1)");
    let mut outcome = take(&mut game, wren, "force_door", heave);
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(true, Answerer::Player).unwrap();
    }
    let said = said(&game);
    assert!(said.contains("Wren heaves at The north door:"), "{said}");
    // If it held, the GM lets it give, as a GM may
    if game.attribute(door, "OPEN").unwrap() != Value::Bool(true) {
        let open = Edit::Set {
            entity: door,
            attribute: "OPEN".into(),
            value: Value::Bool(true),
        };
        accepted(game.edit(open, None).unwrap());
    }
    walk(&mut game, wren, &[(9, 4), (10, 4)]);
    assert_eq!(game.world().position(wren), Point::whole(10, 4));
}

/// A door which is not locked has its own recipe: nothing to pick or force,
/// and it is opened by hand.
#[test]
fn a_plain_door_is_opened_by_hand() {
    let (defs, made) = made(
        "",
        "door",
        &[
            ("name", json!("The south door")),
            (
                "line",
                json!({"map": "crypt", "points": [{"x": "9", "y": "3"}, {"x": "9", "y": "7"}]}),
            ),
        ],
    );
    assert_eq!(made[0].key, "the_south_door");
    let mut game = world(defs);
    let door = id(&game, "the_south_door");
    let wren = id(&game, "wren");
    assert_eq!(game.attribute(door, "LOCKED").unwrap(), Value::Bool(false));
    stand(&mut game, wren, 8, 4);
    assert!(labels(&game, wren, "pick_lock").is_empty());
    assert!(labels(&game, wren, "force_door").is_empty());
    let open = offer(&game, wren, "open_door", "Open The south door");
    accepted(take(&mut game, wren, "open_door", open));
    walk(&mut game, wren, &[(9, 4), (10, 4)]);
    assert_eq!(game.world().position(wren), Point::whole(10, 4));
}

/// A door made stuck shut by the recipe, with the Force DC it was asked
/// for, is not opened by hand: Force is offered and Open is not, until it
/// is forced, and then it is open for good.
#[test]
fn a_stuck_door_is_forced_and_not_opened_by_hand() {
    let (defs, made) = made(
        "",
        "door",
        &[
            ("name", json!("The swollen door")),
            (
                "line",
                json!({"map": "crypt", "points": [{"x": "9", "y": "3"}, {"x": "9", "y": "7"}]}),
            ),
            ("stuck", json!(true)),
            ("force_dc", json!(1)),
        ],
    );
    assert!(made[0].text.contains("STUCK"), "{}", made[0].text);
    let mut game = world(defs);
    let door = id(&game, "the_swollen_door");
    let wren = id(&game, "wren");
    assert_eq!(game.attribute(door, "STUCK").unwrap(), Value::Bool(true));
    assert_eq!(number(&game, door, "FORCE_DC"), 1);
    stand(&mut game, wren, 8, 4);
    assert!(labels(&game, wren, "open_door").is_empty());
    assert!(labels(&game, wren, "pick_lock").is_empty());
    let heave = offer(&game, wren, "force_door", "Force The swollen door (DC 1)");
    let mut forced = take(&mut game, wren, "force_door", heave);
    while matches!(forced, Outcome::Waiting { .. }) {
        forced = game.answer(true, Answerer::Player).unwrap();
    }
    // A d20 and no more than 1 to beat: it gives, and is open, and no longer stuck
    assert_eq!(game.attribute(door, "OPEN").unwrap(), Value::Bool(true));
    assert_eq!(game.attribute(door, "STUCK").unwrap(), Value::Bool(false));
    // Shut again by hand, it opens by hand
    let shut = offer(&game, wren, "close_door", "Shut The swollen door");
    accepted(take(&mut game, wren, "close_door", shut));
    assert!(!labels(&game, wren, "open_door").is_empty());
}

/// A plain door's recipe, asked for nothing more, writes what it was asked:
/// not stuck, and no Force DC.
#[test]
fn a_plain_doors_recipe_writes_its_defaults() {
    let (defs, _) = made(
        "",
        "door",
        &[
            ("name", json!("The south door")),
            (
                "line",
                json!({"map": "crypt", "points": [{"x": "9", "y": "3"}, {"x": "9", "y": "7"}]}),
            ),
        ],
    );
    let game = world(defs);
    let door = id(&game, "the_south_door");
    assert_eq!(game.attribute(door, "STUCK").unwrap(), Value::Bool(false));
    assert_eq!(number(&game, door, "FORCE_DC"), 0);
}

/// A locked door and its key: the key lies where the GM put it, is picked
/// up, and unlocks the door for whoever carries it; without it, nothing
/// is offered but picking and forcing.
#[test]
fn the_door_and_key_opens_for_whoever_carries_the_key() {
    let (defs, made) = made(
        "",
        "door_and_key",
        &[
            ("name", json!("The cell door")),
            (
                "line",
                json!({"map": "crypt", "points": [{"x": "9", "y": "3"}, {"x": "9", "y": "7"}]}),
            ),
            ("key_name", json!("The cell key")),
            ("key_at", json!({"map": "crypt", "x": "6", "y": "4"})),
        ],
    );
    // The door names the key by the key the key was given
    assert_eq!(made.len(), 2);
    assert_eq!(made[0].key, "the_cell_door");
    assert_eq!(made[1].key, "the_cell_door_key");
    assert!(
        made[0]
            .text
            .contains("UNLOCKED_BY = [entity.the_cell_door_key]"),
        "{}",
        made[0].text
    );
    let mut game = world(defs);
    let door = id(&game, "the_cell_door");
    let key = id(&game, "the_cell_door_key");
    let wren = id(&game, "wren");
    assert_eq!(game.attribute(door, "LOCKED").unwrap(), Value::Bool(true));
    // At the door with no key: no key to turn, and the door does not open
    stand(&mut game, wren, 8, 4);
    assert!(labels(&game, wren, "unlock_with_key").is_empty());
    assert!(labels(&game, wren, "open_door").is_empty());
    assert!(labels(&game, wren, "pick_up").is_empty());
    // The key, lying a step away, is picked up into her pack
    stand(&mut game, wren, 6, 5);
    let pick = offer(&game, wren, "pick_up", "Pick up The cell key");
    accepted(take(&mut game, wren, "pick_up", pick));
    assert_eq!(
        game.world()
            .entity(key)
            .unwrap()
            .location
            .as_ref()
            .unwrap()
            .parent(),
        wren
    );
    assert!(labels(&game, wren, "pick_up").is_empty());
    // Carried, it unlocks the door, and locks it again
    stand(&mut game, wren, 8, 4);
    assert_eq!(
        labels(&game, wren, "unlock_with_key"),
        ["Unlock The cell door with The cell key"]
    );
    let unlock = offer(&game, wren, "unlock_with_key", "Unlock The cell door");
    accepted(take(&mut game, wren, "unlock_with_key", unlock));
    assert_eq!(game.attribute(door, "LOCKED").unwrap(), Value::Bool(false));
    assert!(said(&game).contains("Wren unlocks The cell door with The cell key."));
    let lock = offer(&game, wren, "lock_with_key", "Lock The cell door");
    accepted(take(&mut game, wren, "lock_with_key", lock));
    assert_eq!(game.attribute(door, "LOCKED").unwrap(), Value::Bool(true));
    let unlock = offer(&game, wren, "unlock_with_key", "Unlock The cell door");
    accepted(take(&mut game, wren, "unlock_with_key", unlock));
    let open = offer(&game, wren, "open_door", "Open The cell door");
    accepted(take(&mut game, wren, "open_door", open));
    assert!(labels(&game, wren, "lock_with_key").is_empty());
    walk(&mut game, wren, &[(9, 4), (10, 4)]);
    assert_eq!(game.world().position(wren), Point::whole(10, 4));
}

/// A key carried by someone of the scenario's, taken from them when they
/// fall, then turned in its door.
#[test]
fn a_key_carried_is_taken_from_the_fallen() {
    let (defs, made) = made(
        "",
        "door_and_carried_key",
        &[
            ("name", json!("The cell door")),
            (
                "line",
                json!({"map": "crypt", "points": [{"x": "9", "y": "3"}, {"x": "9", "y": "7"}]}),
            ),
            ("key_name", json!("The goblin's key")),
            ("carrier", json!("goblin_1")),
        ],
    );
    assert!(
        made[1].text.contains("location = entity.goblin_1"),
        "{}",
        made[1].text
    );
    let mut game = world(defs);
    let key = id(&game, "the_cell_door_key");
    let goblin = id(&game, "goblin_1");
    let wren = id(&game, "wren");
    assert_eq!(
        game.world()
            .entity(key)
            .unwrap()
            .location
            .as_ref()
            .unwrap()
            .holder(),
        Some("pack")
    );
    // Standing, the goblin keeps it
    stand(&mut game, wren, 7, 4);
    assert!(labels(&game, wren, "take_from_fallen").is_empty());
    start(&mut game, goblin, "dead");
    let mut given = offer(&game, wren, "take_from_fallen", "Take something from");
    given.insert("item".into(), Input::Entity(key));
    accepted(take(&mut game, wren, "take_from_fallen", given));
    assert_eq!(
        game.world()
            .entity(key)
            .unwrap()
            .location
            .as_ref()
            .unwrap()
            .parent(),
        wren
    );
    stand(&mut game, wren, 8, 4);
    let unlock = offer(
        &game,
        wren,
        "unlock_with_key",
        "Unlock The cell door with The goblin's key",
    );
    accepted(take(&mut game, wren, "unlock_with_key", unlock));
}

/// A door may have several keys, and a key open several doors, so a
/// scenario has more than one way through.
#[test]
fn keys_and_doors_are_many_to_many() {
    let more = r#"
entity "cell_key" {
  type     = gear
  name     = "The cell key"
  location = crypt
  at       = point(1, 1)
}

entity "master_key" {
  type     = gear
  name     = "The master key"
  location = wren
  holder   = "pack"
}

entity "north_cell" {
  type        = door
  name        = "The north cell"
  location    = crypt
  at          = [point(9, 6), point(9, 7)]
  LOCKED      = true
  UNLOCKED_BY = [entity.cell_key, entity.master_key]
}

entity "south_cell" {
  type        = door
  name        = "The south cell"
  location    = crypt
  at          = [point(9, 7), point(9, 8)]
  LOCKED      = true
  UNLOCKED_BY = [entity.master_key]
}
"#;
    let scenario =
        std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
    let mut game = world(load(&format!("{scenario}{more}"), "many_keys"));
    let wren = id(&game, "wren");
    stand(&mut game, wren, 8, 6);
    // The master key opens both, though it is the north cell's second key
    let mut offered = labels(&game, wren, "unlock_with_key");
    offered.sort();
    assert_eq!(
        offered,
        [
            "Unlock The north cell with The master key",
            "Unlock The south cell with The master key"
        ]
    );
}

/// In a fight one object interaction a turn is free, and the next takes
/// the Utilize action (SRD 5.2.1, Time-Limited Object Interactions).
#[test]
fn one_object_interaction_a_turn_is_free_in_a_fight() {
    let (defs, _) = made(
        "",
        "door",
        &[
            ("name", json!("The south door")),
            (
                "line",
                json!({"map": "crypt", "points": [{"x": "9", "y": "3"}, {"x": "9", "y": "7"}]}),
            ),
        ],
    );
    let mut game = world(defs);
    let wren = id(&game, "wren");
    stand(&mut game, wren, 8, 4);
    // Outside a fight, each is free
    let open = offer(&game, wren, "open_door", "Open The south door");
    accepted(take(&mut game, wren, "open_door", open));
    let shut = offer(&game, wren, "close_door", "Shut The south door");
    accepted(take(&mut game, wren, "close_door", shut));
    assert_eq!(number(&game, wren, "ACTIONS"), 1);
    accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
    assert_eq!(number(&game, wren, "INTERACTIONS"), 1);
    let open = offer(&game, wren, "open_door", "Open The south door");
    accepted(take(&mut game, wren, "open_door", open));
    assert_eq!(number(&game, wren, "INTERACTIONS"), 0);
    assert_eq!(number(&game, wren, "ACTIONS"), 1);
    // The second takes her action, and says so
    assert_eq!(
        labels(&game, wren, "close_door"),
        ["Shut The south door (Utilize action)"]
    );
    let shut = offer(&game, wren, "close_door", "Shut The south door");
    accepted(take(&mut game, wren, "close_door", shut));
    assert_eq!(number(&game, wren, "ACTIONS"), 0);
}

#[test]
fn someone_is_met_and_reminded_of() {
    let (defs, made) = made(
        "",
        "someone",
        &[
            ("name", json!("Hssik the ferryman")),
            ("who", json!("goblin_warrior")),
            ("at", json!({"map": "crypt", "x": 14, "y": 1})),
            (
                "know",
                json!("He knows the way to the cellar, and will say for a coin."),
            ),
        ],
    );
    let keys: Vec<(&str, &str)> = made
        .iter()
        .map(|b| (b.kind.as_str(), b.key.as_str()))
        .collect();
    assert_eq!(
        keys,
        [
            ("entity", "hssik_the_ferryman"),
            ("trigger", "hssik_the_ferryman")
        ]
    );
    let mut game = world(defs);
    let hssik = id(&game, "hssik_the_ferryman");
    let wren = id(&game, "wren");
    assert_eq!(
        game.attribute(hssik, "SIDE").unwrap(),
        Value::String("neutral".into())
    );
    assert_eq!(game.world().position(hssik), Point::whole(14, 1));
    assert_eq!(map_of(&game, hssik), id(&game, "crypt"));
    // Coming within 10 feet of him reminds the GM of what is known
    stand(&mut game, wren, 10, 1);
    assert!(!fired(&game, "hssik_the_ferryman", wren));
    walk(&mut game, wren, &[(11, 1), (12, 1)]);
    assert!(fired(&game, "hssik_the_ferryman", wren));
    let reminded = game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::Reminded { note } if note.contains("the way to the cellar"))
    });
    assert!(reminded, "the GM is given the note");
}

#[test]
fn the_way_on_moves_whoever_stops_there() {
    let (defs, made) = made(
        CELLAR,
        "way_on",
        &[
            ("name", json!("The stair down")),
            (
                "where",
                json!({"map": "crypt", "cells": [{"x": "14", "y": "8"}, {"x": "15", "y": "8"}]}),
            ),
            ("to", json!("cellar")),
        ],
    );
    let keys: Vec<(&str, &str)> = made
        .iter()
        .map(|b| (b.kind.as_str(), b.key.as_str()))
        .collect();
    assert_eq!(
        keys,
        [("region", "the_stair_down"), ("trigger", "the_stair_down")]
    );
    // What it leads to is seen: the way on is not a secret
    let crypt_map = defs.entities.iter().find(|e| e.key == "crypt").unwrap();
    assert!(
        crypt_map
            .map
            .as_ref()
            .unwrap()
            .regions
            .last()
            .unwrap()
            .visible
    );
    let mut game = world(defs);
    let (wren, cellar) = (id(&game, "wren"), id(&game, "cellar"));
    stand(&mut game, wren, 12, 8);
    walk(&mut game, wren, &[(13, 8), (14, 8)]);
    assert_eq!(map_of(&game, wren), cellar);
    assert_eq!(game.world().position(wren), Point::whole(1, 1));
    // Anyone, not only a character in a seat
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 12, 6);
    walk(&mut game, goblin, &[(13, 7), (14, 8)]);
    assert_eq!(map_of(&game, goblin), cellar);
}

#[test]
fn what_a_recipe_made_is_named_apart_from_what_is_there() {
    // Made twice, the second is named apart, and both are in the game
    let scenario =
        std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
    let first = made(
        "",
        "trap",
        &[
            ("name", json!("Loose stone")),
            (
                "where",
                json!({"map": "crypt", "cells": [{"x": "11", "y": "8"}]}),
            ),
        ],
    );
    let again = {
        let text = written(scenario, &first.1);
        let game = load(&text, "again");
        let found = game.recipes.iter().find(|r| r.name == "trap").unwrap();
        let answers: BTreeMap<String, Answer> = [
            ("name", json!("Loose stone")),
            (
                "where",
                json!({"map": "crypt", "cells": [{"x": "12", "y": "8"}]}),
            ),
        ]
        .iter()
        .map(|(ask, json)| {
            (
                ask.to_string(),
                Answer::read(&found.ask(ask).unwrap().kind, json).unwrap(),
            )
        })
        .collect();
        make(found, &answers, &Taken::of(&game), Some(&game)).unwrap()
    };
    assert_eq!(first.1[0].key, "loose_stone");
    assert_eq!(again[0].key, "loose_stone_2");
    assert_eq!(again[1].key, "loose_stone_2");
}
