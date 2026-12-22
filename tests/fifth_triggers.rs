//! Triggers chosen, not written (see Triggers in docs/engine/maps.md): The Crypt's
//! pit and far hall, and the temple's way out to the fen, each made with
//! Add a trigger's choices, are the triggers their scenarios write, effect
//! by effect, and play the same; and the temple's tilting flagstone, a trap
//! of Fifth's, made as a trigger plays as the trap does; and The Crypt's pit,
//! a `trap` of the recipe's, found by a Study and made safe.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;

use charming_rpg_dsl::model::TriggerDef;
use charming_rpg_engine::world::{NewTrigger, TriggerChange, TriggerDoes, TriggerWho};
use fifth::*;

fn temple(seed: u64) -> Game<MemoryStorage> {
    let defs = support::load_cached(
        &private("systems/fifth"),
        &private("scenarios/fifth_temple"),
    );
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

fn trigger(game: &Game<MemoryStorage>, map: EntityId, name: &str) -> TriggerDef {
    let held = game.world().maps.get(&map).unwrap();
    let found = held.def.triggers.iter().find(|t| t.name == name);
    found.unwrap().clone()
}

fn last_trigger(game: &Game<MemoryStorage>, map: EntityId) -> TriggerDef {
    let held = game.world().maps.get(&map).unwrap();
    held.def.triggers.last().unwrap().clone()
}

/// A value as JSON, with no spans: where it was read from is all that
/// tells a written trigger from one made on the page.
fn as_written<T: serde::Serialize>(value: &T) -> serde_json::Value {
    fn no_spans(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(fields) => {
                fields.remove("span");
                fields.values_mut().for_each(no_spans);
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(no_spans),
            _ => {}
        }
    }
    let mut json = serde_json::to_value(value).unwrap();
    no_spans(&mut json);
    json
}

/// Whether a trigger made on the page does what a written one does.
fn same_as_written(made: &TriggerDef, written: &TriggerDef) {
    assert_eq!(made.on, written.on);
    assert_eq!(made.place, written.place);
    assert_eq!(made.repeat, written.repeat);
    assert_eq!(made.stop, written.stop);
    assert_eq!(made.when, written.when);
    assert_eq!(as_written(&made.who), as_written(&written.who));
    assert_eq!(as_written(&made.effects), as_written(&written.effects));
}

/// Switches the scenario's own trigger off and makes one in its place with
/// Add a trigger's choices, which must be the same.
fn made_in_its_place(game: &mut Game<MemoryStorage>, map: &str, name: &str, new: NewTrigger) {
    let map = id(game, map);
    let written = trigger(game, map, name);
    let off = Edit::Trigger {
        map,
        change: TriggerChange::Set {
            id: written.id,
            enabled: Some(false),
            remind: None,
            stop: None,
            label: None,
            who: None,
            on: None,
            repeat: None,
            does: None,
        },
    };
    accepted(game.edit(off, None).unwrap());
    let add = Edit::Trigger {
        map,
        change: TriggerChange::Add(Box::new(new)),
    };
    accepted(game.edit(add, None).unwrap());
    same_as_written(&last_trigger(game, map), &written);
}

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
    // A save is its player's to roll
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(true, Answerer::Player).unwrap();
    }
}

/// What a trigger did: each roll, and who has what afterwards, by name.
fn what_it_did(game: &Game<MemoryStorage>, who: EntityId) -> (Vec<String>, String) {
    let rolls = game
        .timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { name, record, .. } => Some(format!(
                "{name} {:?} {} {:?}",
                record.dice.iter().map(|d| d.face).collect::<Vec<_>>(),
                record.total,
                record.succeeded
            )),
            _ => None,
        })
        .collect();
    let entity = game.world().entity(who).unwrap();
    let made = game.world().entities.len();
    (
        rolls,
        format!("{:?}", (&entity.stored, &entity.location, made)),
    )
}

fn values(pairs: &[(&str, Value)]) -> BTreeMap<String, Value> {
    pairs
        .iter()
        .map(|(n, v)| (n.to_string(), v.clone()))
        .collect()
}

fn text(s: &str) -> Value {
    Value::String(s.to_string())
}

fn number(n: i64) -> Value {
    Value::whole(n)
}

fn pit(name: &str, dc: i64) -> TriggerDoes {
    TriggerDoes::Event {
        event: "trap_sprung".into(),
        args: values(&[
            ("name", text(name)),
            ("ability", text("DEX")),
            ("dc", number(dc)),
            ("dice", text("2d6")),
            ("kind", text("bludgeoning")),
            ("prone", Value::Bool(true)),
        ]),
    }
}

/// The pit The Crypt had as a trigger, made on the page instead, over the
/// same cells: it springs on whoever steps there, who saves against it, and
/// takes its damage where the save fails. (It is not hidden, found or disarmed:
/// The Crypt's own pit is the recipe's `trap` for that.)
#[test]
fn a_pit_made_on_the_page_springs_and_is_saved_against() {
    let mut game = crypt(3);
    let crypt = id(&game, "crypt");
    let add = Edit::Trigger {
        map: crypt,
        change: TriggerChange::Add(Box::new(NewTrigger {
            on: "enter".into(),
            region: Some("pit".into()),
            label: Some("The form's pit".into()),
            does: Some(pit("A pit opens", 15)),
            ..NewTrigger::default()
        })),
    };
    accepted(game.edit(add, None).unwrap());
    // The written trap is made safe, so only the form's goes off
    let safe = Edit::Set {
        entity: id(&game, "pit_trap"),
        attribute: "DISARMED".into(),
        value: Value::Bool(true),
    };
    accepted(game.edit(safe, None).unwrap());
    let brannoc = id(&game, "brannoc");
    walk(&mut game, brannoc, &[(3, 4), (4, 4), (5, 4)]);
    let fired =
        game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::TriggerFired { .. }) && e.target == Some(brannoc)
        });
    assert!(fired, "the pit opens under Brannoc");
    let log = game.event_log().join("\n");
    assert!(
        log.contains("A pit opens! Brannoc makes a Dexterity saving throw,"),
        "{log}"
    );
    assert!(log.contains("against DC 15"), "{log}");
}

#[test]
fn the_far_hall_made_on_the_page_wakes_as_written() {
    let play = |page: bool| {
        let mut game = crypt(3);
        if page {
            made_in_its_place(
                &mut game,
                "crypt",
                "far_hall_wakes",
                NewTrigger {
                    on: "enter".into(),
                    region: Some("far_wall".into()),
                    does: Some(TriggerDoes::Encounter("far_hall".into())),
                    ..NewTrigger::default()
                },
            );
        }
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 14, 4);
        walk(&mut game, brannoc, &[(15, 4)]);
        let skeleton = id(&game, "skeleton");
        assert_eq!(
            game.world().position(skeleton),
            Point::whole(12, 4),
            "the far hall's skeleton stands where it is prepared"
        );
        (
            format!("{:?}", game.world().prepared_started),
            what_it_did(&game, skeleton),
        )
    };
    assert_eq!(play(true), play(false));
}

/// The temple's flagstone is a trap of Fifth's, on its region, not a
/// trigger. Made on the page instead, on the same region, for any creature,
/// with the trap made safe, it does to Sesk what the trap does.
#[test]
fn the_temples_flagstone_made_on_the_page_is_anyones() {
    let play = |page: bool| {
        let mut game = temple(5);
        if page {
            let trap = id(&game, "sump_trap");
            let safe = Edit::Set {
                entity: trap,
                attribute: "DISARMED".into(),
                value: Value::Bool(true),
            };
            accepted(game.edit(safe, None).unwrap());
            let add = Edit::Trigger {
                map: id(&game, "temple"),
                change: TriggerChange::Add(Box::new(NewTrigger {
                    on: "enter".into(),
                    region: Some("sump".into()),
                    who: TriggerWho::Type("creature".into()),
                    does: Some(pit("The tilting flagstone", 12)),
                    ..NewTrigger::default()
                })),
            };
            accepted(game.edit(add, None).unwrap());
        }
        let sesk = id(&game, "sesk");
        let temple = id(&game, "temple");
        let place = Edit::Place {
            entity: sesk,
            map: Some(temple),
            at: Point::whole(7, 10).unwrap(),
            facing: None,
        };
        game.edit(place, None).unwrap();
        walk(&mut game, sesk, &[(7, 9), (7, 8)]);
        let fired = game.timeline().unwrap().iter().any(|e| {
            matches!(
                &e.kind,
                EntryKind::TriggerFired { .. } | EntryKind::ZoneFired { .. }
            ) && e.target == Some(sesk)
        });
        assert!(fired, "Sesk, whom no seat plays, tips it");
        what_it_did(&game, sesk)
    };
    assert_eq!(play(true), play(false));
}

#[test]
fn the_way_out_to_the_fen_made_on_the_page_is_a_door() {
    let play = |page: bool| {
        let mut game = temple(5);
        let fen = id(&game, "fen");
        if page {
            made_in_its_place(
                &mut game,
                "temple",
                "out_to_the_fen",
                NewTrigger {
                    on: "stop".into(),
                    region: Some("steps".into()),
                    who: TriggerWho::Type("creature".into()),
                    repeat: Some("each".into()),
                    does: Some(TriggerDoes::Move(fen)),
                    ..NewTrigger::default()
                },
            );
        }
        let sesk = id(&game, "sesk");
        stand(&mut game, sesk, 8, 10);
        walk(&mut game, sesk, &[(8, 11), (8, 12)]);
        let entity = game.world().entity(sesk).unwrap();
        assert_eq!(entity.location.as_ref().unwrap().parent(), fen);
        what_it_did(&game, sesk)
    };
    assert_eq!(play(true), play(false));
}

/// Taken to the design, the pit made on the page is The Crypt's block,
/// with what is left at Fifth's defaults not written.
#[test]
fn the_pit_made_on_the_page_is_taken_as_the_crypts_block() {
    let mut game = crypt(3);
    let crypt = id(&game, "crypt");
    let add = Edit::Trigger {
        map: crypt,
        change: TriggerChange::Add(Box::new(NewTrigger {
            on: "enter".into(),
            region: Some("pit".into()),
            label: Some("The pit".into()),
            does: Some(pit("A pit opens", 15)),
            ..NewTrigger::default()
        })),
    };
    accepted(game.edit(add, None).unwrap());
    let (hcl, left) = game.map_hcl_taken(crypt).unwrap();
    assert!(left.is_empty(), "{left:?}");
    let block = "    effect \"emit\" {\n      event  = trap_sprung\n      target = trigger.entity\n      args {\n        name  = \"A pit opens\"\n        prone = true\n      }\n    }\n";
    assert!(hcl.contains(block), "{hcl}");
}

/// Fifth still offers A trap to Add a trigger, with its values and their
/// options, and points to the recipe's trap, which can be found and
/// disarmed where one sent by a trigger only goes off.
#[test]
fn fifth_offers_a_trap_to_add_as_a_trigger() {
    let game = crypt(3);
    let offers = game.trigger_offers();
    let trap = offers
        .events
        .iter()
        .find(|e| e.name == "trap_sprung")
        .unwrap();
    assert_eq!(trap.label, "A trap");
    let names: Vec<&str> = trap.params.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["name", "ability", "dc", "dice", "kind", "prone"]);
    let options = |name: &str| {
        trap.params
            .iter()
            .find(|p| p.name == name)
            .unwrap()
            .options
            .clone()
    };
    assert_eq!(options("ability").map(|o| o.len()), Some(6));
    assert_eq!(options("kind").map(|o| o.len()), Some(13));
    assert!(
        offers.recipes.contains(&"A trap".to_string()),
        "{:?}",
        offers.recipes
    );
}

/// Takes an action, its rolls each rolled by the player as they are asked,
/// and the time it asks for passing, as the GM approves it.
fn answered(game: &mut Game<MemoryStorage>, who: EntityId, action: &str, given: Inputs) {
    let mut outcome = take(game, who, action, given);
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(true, Answerer::Player).unwrap();
    }
    accepted(outcome);
    pass_time(game);
}

/// The cells of the pit `who`'s player is shown on The Crypt's map, or
/// `None` if they are shown nothing of it.
fn pit_shown(game: &Game<MemoryStorage>, who: EntityId) -> Option<usize> {
    let map = game
        .map_for(id(game, "crypt"), Viewer::player(Some(who)))
        .unwrap()
        .unwrap();
    map.zones
        .iter()
        .find(|z| z.label == "A pit opens")
        .map(|z| z.cells.len())
}

/// The Crypt's pit is a trap of Fifth's, as the recipe makes: hidden from the
/// party, it is found by a Study (an Intelligence (Investigation) check, SRD
/// 5.2.1's Hidden Pit) and not by a Search, then seen with its cells, and
/// wedged shut from beside it with no check, after which stepping on it
/// sets nothing off.
#[test]
fn the_crypts_pit_is_found_by_a_study_and_made_safe() {
    let mut game = crypt(3);
    let (wren, brannoc, pit) = (
        id(&game, "wren"),
        id(&game, "brannoc"),
        id(&game, "pit_trap"),
    );
    stand(&mut game, wren, 3, 4);
    assert_eq!(pit_shown(&game, wren), None, "hidden");
    assert!(labels(&game, wren, "make_trap_safe").is_empty());

    // The lid is found by a Study, so a Search, however well rolled, misses it
    set(&mut game, pit, "FIND_DC", Value::whole(1));
    answered(&mut game, wren, "search_for_traps", Inputs::new());
    assert_eq!(pit_shown(&game, wren), None, "a Search does not find a lid");
    answered(&mut game, wren, "study_for_traps", Inputs::new());
    assert!(
        said(&game).contains("Wren finds A pit opens."),
        "{}",
        said(&game)
    );
    assert_eq!(pit_shown(&game, wren), Some(2), "found, it is seen");

    // It needs no check and no tools: beside it, an iron spike wedges it
    assert!(labels(&game, wren, "disarm_trap").is_empty());
    stand(&mut game, wren, 4, 4);
    let safe = offer(&game, wren, "make_trap_safe", "Make A pit opens safe");
    answered(&mut game, wren, "make_trap_safe", safe);
    assert_eq!(game.attribute(pit, "DISARMED").unwrap(), Value::Bool(true));
    stand(&mut game, brannoc, 3, 5);
    answered(&mut game, brannoc, "walk", route(&[(4, 5), (5, 5)]));
    assert!(!sprung(&game, brannoc), "made safe, it sets nothing off");
}

/// Not found, the pit goes off on whoever steps on it: a Dexterity save
/// against DC 15, and 2d6 bludgeoning and prone where it is not made.
#[test]
fn the_crypts_pit_springs_on_whoever_steps_there() {
    let mut game = crypt(3);
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 3, 4);
    answered(&mut game, brannoc, "walk", route(&[(4, 4), (5, 4)]));
    assert!(sprung(&game, brannoc));
    let said = said(&game);
    assert!(
        said.contains("A pit opens! Brannoc makes a Dexterity saving throw,"),
        "{said}"
    );
    assert!(said.contains("against DC 15"), "{said}");
    assert_eq!(
        game.attribute(id(&game, "pit_trap"), "FOUND").unwrap(),
        Value::Bool(true),
        "sprung, everyone knows where it is"
    );
}

fn sprung(game: &Game<MemoryStorage>, who: EntityId) -> bool {
    game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::ZoneFired { name, .. } if name == "trap.spring")
            && e.target == Some(who)
    })
}

fn route(cells: &[(i64, i64)]) -> Inputs {
    Inputs::from([(
        "route".to_string(),
        Input::Path {
            path: cells
                .iter()
                .map(|(x, y)| Point::whole(*x, *y).unwrap())
                .collect(),
            version: None,
        },
    )])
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

fn set(game: &mut Game<MemoryStorage>, who: EntityId, attribute: &str, value: Value) {
    let edit = Edit::Set {
        entity: who,
        attribute: attribute.into(),
        value,
    };
    accepted(game.edit(edit, None).unwrap());
}

#[test]
fn the_temples_tilting_flagstone_is_listed_for_the_gms_drops() {
    // A drop onto its cells asks, as one onto a map's trigger does
    let game = temple(7);
    let listed = game.zone_triggers_on(id(&game, "temple")).unwrap();
    let sump: Vec<_> = listed
        .iter()
        .filter(|t| t.label == "The tilting flagstone")
        .collect();
    assert_eq!(sump.len(), 1, "{listed:?}");
    assert!(sump[0].does.is_some(), "{:?}", sump[0]);
    assert!(
        sump[0].cells.iter().any(|c| c.0 == support::p(8, 8)),
        "{:?}",
        sump[0].cells
    );
    // Once it has gone off it is inert, and a drop onto it asks nothing
    // (the GM's drop of 2026-12-20 came after Brannoc had sprung it)
    let mut game = game;
    let sprung = Edit::Set {
        entity: id(&game, "sump_trap"),
        attribute: "SPRUNG".into(),
        value: Value::Bool(true),
    };
    accepted(game.edit(sprung, None).unwrap());
    let listed = game.zone_triggers_on(id(&game, "temple")).unwrap();
    assert!(
        listed.iter().all(|t| t.label != "The tilting flagstone"),
        "{listed:?}"
    );
}

/// A character the GM sets on the flagstone's cell is told to the GM in the
/// hidden region's own words, and to a player by the map, as the flagstone
/// is not theirs to know until it is found (the table of 2026-12-20).
#[test]
fn a_character_placed_on_the_hidden_flagstone_is_said_by_the_map_to_a_player() {
    let mut game = temple(7);
    let before = game.summary().last_entry;
    let place = Edit::Place {
        entity: id(&game, "brannoc"),
        map: Some(id(&game, "temple")),
        at: support::p(8, 8),
        facing: None,
    };
    accepted(game.edit(place, None).unwrap());
    let said = |game: &Game<MemoryStorage>, viewer| game.event_log_after_for(before, viewer);
    let player = Viewer::player(Some(id(&game, "brannoc")));
    let seen = said(&game, player);
    assert!(seen.iter().all(|l| !l.contains("flagstone")), "{seen:?}");
    let gm = said(&game, Viewer::gm(None));
    assert!(
        seen.iter()
            .any(|l| l.starts_with("The GM placed Brannoc on ")),
        "{seen:?} / {gm:?}"
    );
    assert!(
        gm.iter().any(|l| l.contains("in The tilting flagstone")),
        "{gm:?}"
    );
}
