//! The flagstone, the cage, and traps found.

use super::*;

/// Wren's own thieves' tools, from her rogue's kit and not given by the
/// test, are enough beside the cage: she is offered to pick its lock and
/// to force it, not only to put the tools in the party's treasure.
#[test]
fn wrens_own_thieves_tools_pick_the_bone_cage() {
    let mut game = temple();
    let wren = id(&game, "wren");
    put(&mut game, wren, "temple", 4, 6);
    assert_eq!(
        labels(&game, wren, "pick_lock"),
        ["Pick the lock of The bone cage (DC 12)"]
    );
    assert_eq!(
        labels(&game, wren, "force_door"),
        ["Force The bone cage (DC 14)"]
    );
}

/// The bone cage is a door of Fifth's: shut and locked, it stops Sesk and
/// anyone reaching her. Beside it, Wren, with thieves' tools, may pick its
/// lock or force it, and not open it; unlocked, she opens it, and Sesk
/// walks out.
#[test]
fn the_bone_cage_is_a_door_to_pick_force_or_open() {
    let mut game = temple();
    let [wren, sesk, cage] = ["wren", "sesk", "cage_door"].map(|k| id(&game, k));
    put(&mut game, wren, "temple", 4, 6);
    let tools = BTreeMap::from([(
        "item".to_string(),
        Value::block(
            charming_rpg_dsl::model::BlockKind::Definition,
            "thieves_tools",
        ),
    )]);
    accepted(game.run_command("give_item", &[wren], tools).unwrap());
    assert_eq!(
        labels(&game, wren, "pick_lock"),
        ["Pick the lock of The bone cage (DC 12)"]
    );
    assert_eq!(
        labels(&game, wren, "force_door"),
        ["Force The bone cage (DC 14)"]
    );
    assert!(labels(&game, wren, "open_door").is_empty());
    // Shut, nobody passes
    let route = Inputs::from([(
        "route".to_string(),
        Input::Path {
            path: vec![
                Point::whole(1, 6).unwrap(),
                Point::whole(2, 6).unwrap(),
                Point::whole(3, 6).unwrap(),
            ],
            version: None,
        },
    )]);
    let _ = take(&mut game, sesk, "walk", route.clone());
    assert_ne!(game.world().position(sesk), Point::whole(3, 6));

    // A picked lock is the same as one unlocked, here by the GM's key
    let open = BTreeMap::from([("locked".to_string(), Value::Bool(false))]);
    accepted(game.run_command("lock_door", &[cage], open).unwrap());
    assert!(labels(&game, wren, "pick_lock").is_empty());
    assert_eq!(labels(&game, wren, "open_door"), ["Open The bone cage"]);
    let door = offer(&game, wren, "open_door", "Open The bone cage");
    accepted(take(&mut game, wren, "open_door", door));
    assert_eq!(game.attribute(cage, "OPEN").unwrap(), Value::Bool(true));
    accepted(take(&mut game, sesk, "walk", route));
    assert_eq!(game.world().position(sesk), Point::whole(3, 6));
}

/// Ovin carries the cage's key, as the map's note says: fallen, it is taken
/// from him, and whoever carries it unlocks the cage with it, with no
/// thieves' tools and no roll (the table of 2026-12-20 found no key to hand
/// over).
#[test]
fn ovins_key_taken_from_him_unlocks_the_bone_cage() {
    let mut game = temple();
    let [wren, ovin, cage, key] = ["wren", "ovin", "cage_door", "cage_key"].map(|k| id(&game, k));
    let carried = game.world().entity(key).unwrap().location.clone().unwrap();
    assert_eq!((carried.parent(), carried.holder()), (ovin, Some("pack")));
    put(&mut game, ovin, "temple", 4, 7);
    put(&mut game, wren, "temple", 4, 6);
    assert!(labels(&game, wren, "unlock_with_key").is_empty());
    start(&mut game, ovin, "dead");
    let mut given = offer(&game, wren, "take_from_fallen", "Take something from");
    given.insert("item".into(), Input::Entity(key));
    accepted(take(&mut game, wren, "take_from_fallen", given));
    assert_eq!(
        labels(&game, wren, "unlock_with_key"),
        ["Unlock The bone cage with Ovin's bone key"]
    );
    let unlock = offer(&game, wren, "unlock_with_key", "Unlock The bone cage");
    accepted(take(&mut game, wren, "unlock_with_key", unlock));
    assert_eq!(game.attribute(cage, "LOCKED").unwrap(), Value::Bool(false));
}

/// The cage opened, the GM is told that Sesk is still a captive, and Side is
/// on her line to bring her over, with her present side among its choices;
/// a player reads nothing of it (see Commands in docs/dsl/commands.md).
#[test]
fn the_cage_opening_reminds_the_gm_to_bring_sesk_over() {
    use charming_rpg_dsl::model::PlaceName;
    use charming_rpg_engine::sheet::Place;
    let mut game = temple();
    let [sesk, cage, wren] = ["sesk", "cage_door", "wren"].map(|k| id(&game, k));
    let told =
        |game: &Game<MemoryStorage>| game.event_log().iter().any(|l| l.contains("press Side"));
    assert!(!told(&game));
    let open = BTreeMap::from([("locked".to_string(), Value::Bool(false))]);
    accepted(game.run_command("lock_door", &[cage], open).unwrap());
    assert!(told(&game), "{:?}", game.event_log());
    let theirs = game
        .event_log_since_restart_for(Viewer::player(Some(wren)))
        .join("\n");
    assert!(!theirs.contains("press Side"), "{theirs}");
    // Side is a button on her line, and she may be put back as a captive
    let line = game
        .form_of(sesk, Place::at(PlaceName::List), Viewer::gm(None))
        .unwrap();
    let buttons: Vec<String> = line
        .parts
        .iter()
        .filter_map(|p| match p {
            PartModel::Actions { buttons, .. } => Some(buttons.iter().map(|b| b.label.clone())),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(buttons.contains(&"Side".to_string()), "{buttons:?}");
    let sides = game
        .commands()
        .into_iter()
        .find(|c| c.command == "change_side")
        .unwrap()
        .params[0]
        .options
        .clone()
        .unwrap();
    assert!(
        sides.contains(&Value::String("captive".into())),
        "{sides:?}"
    );
    let back = BTreeMap::from([("side".to_string(), Value::String("captive".into()))]);
    accepted(game.run_command("change_side", &[sesk], back).unwrap());
    assert_eq!(
        game.attribute(sesk, "SIDE").unwrap(),
        Value::String("captive".into())
    );
}

/// The tilting flagstone is anyone's to step on, not only the characters
/// in seats': Sesk, walked by the GM, sets it off. It goes off once, as
/// most traps do, and lies tipped, so everyone knows where it is.
#[test]
fn anyone_sets_off_the_flagstone() {
    let mut game = temple();
    let (sesk, wren) = (id(&game, "sesk"), id(&game, "wren"));
    let tipped = |game: &Game<MemoryStorage>| {
        game.timeline()
            .unwrap()
            .iter()
            .filter(|e| {
                matches!(&e.kind, EntryKind::ZoneFired { name, .. } if name == "trap.spring")
                    && e.target == Some(sesk)
            })
            .count()
    };
    put(&mut game, sesk, "temple", 7, 10);
    put(&mut game, wren, "temple", 5, 10);
    assert_eq!(flagstone_shown(&game, wren), None, "hidden");
    answered(&mut game, sesk, "walk", route(&[(7, 9), (7, 8)]));
    assert_eq!(tipped(&game), 1);
    let said = said(&game);
    assert!(
        said.contains("The tilting flagstone! Sesk makes a Dexterity saving throw,"),
        "{said}"
    );
    assert!(said.contains("against DC 12"), "{said}");
    assert_eq!(
        flagstone_shown(&game, wren),
        Some(vec![
            Point::whole(7, 8).unwrap(),
            Point::whole(8, 8).unwrap()
        ]),
        "sprung, it is seen where it is"
    );
    // Off it and back on: it is inert now
    answered(&mut game, sesk, "walk", route(&[(7, 9), (8, 9), (8, 8)]));
    assert_eq!(tipped(&game), 1, "it goes off once");
}

/// Takes an action, its rolls each rolled by the player as they are asked,
/// and the round it asks for passing, as the GM approves it.
fn answered(game: &mut Game<MemoryStorage>, who: EntityId, action: &str, given: Inputs) {
    let mut outcome = take(game, who, action, given);
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(true, Answerer::Player).unwrap();
    }
    accepted(outcome);
    if game.time_request().is_some() {
        accepted(game.approve_time_sure().unwrap());
    }
}

/// The cells of the tilting flagstone `who`'s player is shown on the
/// temple's map, with its token, or `None` if they are shown neither.
fn flagstone_shown(game: &Game<MemoryStorage>, who: EntityId) -> Option<Vec<Point>> {
    let map = game
        .map_for(id(game, "temple"), Viewer::player(Some(who)))
        .unwrap()
        .unwrap();
    let token = serde_json::to_string(&map.tokens)
        .unwrap()
        .contains("The tilting flagstone");
    let zone = map
        .zones
        .iter()
        .find(|z| z.label == "The tilting flagstone")
        .map(|z| z.cells.iter().map(|c| c.0).collect::<Vec<_>>());
    assert_eq!(token, zone.is_some(), "its token and its cells together");
    zone
}

/// The flagstone is hidden from the players until a Search beats its DC,
/// and then they see it and its cells; found, it is made safe from beside
/// it with no check, as an iron spike wedges it, and then steps over it
/// set nothing off.
#[test]
fn a_search_finds_the_flagstone_and_it_is_made_safe() {
    let mut game = temple();
    let (wren, trap) = (id(&game, "wren"), id(&game, "sump_trap"));
    put(&mut game, wren, "temple", 7, 10);
    assert_eq!(flagstone_shown(&game, wren), None);
    assert!(labels(&game, wren, "make_trap_safe").is_empty());

    // A search which falls short finds nothing, and says nothing of it
    set(&mut game, trap, "FIND_DC", Value::whole(40));
    answered(&mut game, wren, "search_for_traps", Inputs::new());
    assert_eq!(flagstone_shown(&game, wren), None);
    assert!(!said(&game).contains("finds"), "{}", said(&game));
    assert!(
        said(&game).contains("Nothing found."),
        "a search which found nothing says so: {}",
        said(&game)
    );

    set(&mut game, trap, "FIND_DC", Value::whole(1));
    answered(&mut game, wren, "search_for_traps", Inputs::new());
    assert!(
        said(&game).contains("Wren finds The tilting flagstone."),
        "{}",
        said(&game)
    );
    assert!(
        !said(&game).contains("Nothing found. Wren finds"),
        "a search which found a trap does not say it found nothing: {}",
        said(&game)
    );
    assert_eq!(
        flagstone_shown(&game, wren),
        Some(vec![
            Point::whole(7, 8).unwrap(),
            Point::whole(8, 8).unwrap()
        ])
    );
    let log = game
        .event_log_since_restart_for(Viewer::player(Some(wren)))
        .join("\n");
    assert!(log.contains("Wren finds The tilting flagstone."), "{log}");
    // Two cells off it is out of reach; beside it, it is made safe
    assert!(labels(&game, wren, "make_trap_safe").is_empty());
    assert!(
        labels(&game, wren, "disarm_trap").is_empty(),
        "it needs no tools"
    );
    put(&mut game, wren, "temple", 7, 9);
    let safe = offer(
        &game,
        wren,
        "make_trap_safe",
        "Make The tilting flagstone safe",
    );
    answered(&mut game, wren, "make_trap_safe", safe);
    assert_eq!(game.attribute(trap, "DISARMED").unwrap(), Value::Bool(true));
    answered(&mut game, wren, "walk", route(&[(7, 8), (8, 8)]));
    let fired = game
        .timeline()
        .unwrap()
        .iter()
        .any(|e| matches!(&e.kind, EntryKind::ZoneFired { .. }));
    assert!(!fired, "made safe, it sets nothing off");
}

/// A trap found with Investigation, as a Hidden Pit's lid is, is found by a
/// Study, and not by a Search however high, nor the other way round.
#[test]
fn a_trap_is_found_with_its_own_skill() {
    let mut game = temple();
    let (wren, trap) = (id(&game, "wren"), id(&game, "sump_trap"));
    put(&mut game, wren, "temple", 7, 10);
    set(&mut game, trap, "FIND_DC", Value::whole(1));
    set(
        &mut game,
        trap,
        "FIND_SKILL",
        Value::String("Investigation".into()),
    );
    answered(&mut game, wren, "search_for_traps", Inputs::new());
    assert_eq!(game.attribute(trap, "FOUND").unwrap(), Value::Bool(false));
    answered(&mut game, wren, "study_for_traps", Inputs::new());
    assert_eq!(game.attribute(trap, "FOUND").unwrap(), Value::Bool(true));
    // The GM calling for one does the same, with the skill chosen
    let mut game = temple();
    let (wren, trap) = (id(&game, "wren"), id(&game, "sump_trap"));
    put(&mut game, wren, "temple", 7, 10);
    set(&mut game, trap, "FIND_DC", Value::whole(1));
    let skill = BTreeMap::from([("skill".to_string(), Value::String("Perception".into()))]);
    let mut outcome = game
        .run_command("search_for_traps", &[wren], skill)
        .unwrap();
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(true, Answerer::Player).unwrap();
    }
    accepted(outcome);
    assert_eq!(game.attribute(trap, "FOUND").unwrap(), Value::Bool(true));
}

/// Far off, or behind a wall, a trap is not found by looking.
#[test]
fn a_trap_out_of_sight_is_not_found() {
    let mut game = temple();
    let (wren, trap) = (id(&game, "wren"), id(&game, "sump_trap"));
    set(&mut game, trap, "FIND_DC", Value::whole(1));
    // Outside the temple's south wall, beyond it
    put(&mut game, wren, "temple", 3, 12);
    answered(&mut game, wren, "search_for_traps", Inputs::new());
    assert_eq!(game.attribute(trap, "FOUND").unwrap(), Value::Bool(false));
}

/// A character hands an item to someone beside her: Wren gives Sesk her
/// eggs, from her pack to Sesk's. Someone across the room is not offered.
#[test]
fn wren_gives_sesk_her_eggs() {
    let mut game = temple();
    let [wren, sesk, ilse] = ["wren", "sesk", "ilse"].map(|k| id(&game, k));
    let eggs = BTreeMap::from([(
        "item".to_string(),
        Value::block(charming_rpg_dsl::model::BlockKind::Definition, "sesks_eggs"),
    )]);
    accepted(game.run_command("give_item", &[wren], eggs).unwrap());
    put(&mut game, sesk, "temple", 4, 10);
    put(&mut game, wren, "temple", 5, 10);
    put(&mut game, ilse, "temple", 14, 10);
    let to: Vec<String> = labels(&game, wren, "give");
    assert!(to.iter().any(|l| l == "Give something to Sesk"), "{to:?}");
    assert!(!to.iter().any(|l| l.contains("Ilse")), "{to:?}");
    let mut given = offer(&game, wren, "give", "Give something to Sesk");
    let egg = game
        .world()
        .entities
        .into_iter()
        .find(|e| e.definition.as_deref() == Some("sesks_eggs"))
        .unwrap()
        .id;
    given.insert("item".to_string(), Input::Entity(egg));
    accepted(take(&mut game, wren, "give", given));
    let holder = game.world().entity(egg).unwrap().location.clone().unwrap();
    assert_eq!(holder.parent(), sesk);
}

/// Search and Study are two actions side by side, so each says its skill.
#[test]
fn the_search_and_the_study_for_traps_say_their_skills() {
    let mut game = temple();
    let wren = id(&game, "wren");
    put(&mut game, wren, "temple", 7, 10);
    assert_eq!(
        labels(&game, wren, "search_for_traps"),
        ["Search for traps (Wisdom, Perception)"]
    );
    assert_eq!(
        labels(&game, wren, "study_for_traps"),
        ["Study the place for traps (Intelligence, Investigation)"]
    );
}
