//! The temple's maps, its doors and stairs, and what coming to each wakes.

use super::*;

/// Up the steps and through the door, a character is in the temple, at its
/// entry from the fen; out through the door again, it is back on the fen,
/// at the entry from the temple.
#[test]
fn the_temple_door_joins_the_two_maps() {
    let mut game = temple();
    let fen = id(&game, "fen");
    let temple_map = id(&game, "temple");
    let wren = id(&game, "wren");
    stand(&mut game, wren, 22, 23);
    walk(&mut game, wren, &[(22, 22), (22, 21)]);
    assert_eq!(map_of(&game, wren), temple_map);
    assert_eq!(game.world().position(wren), Point::whole(8, 10));
    walk(&mut game, wren, &[(8, 11), (8, 12)]);
    assert_eq!(map_of(&game, wren), fen);
    assert_eq!(game.world().position(wren), Point::whole(22, 23));
}

/// The party starts on the causeway, out of the village's sight, and the GM
/// is reminded the marsh-kin have seen them as one comes up to the fire.
#[test]
fn coming_up_to_the_fire_reminds_the_gm_the_village_has_seen_them() {
    let mut game = temple();
    let wren = id(&game, "wren");
    let seen = |game: &Game<MemoryStorage>| {
        game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::TriggerFired { name, .. } if name == "seen")
                && e.target == Some(wren)
        })
    };
    assert!(!seen(&game));
    walk(&mut game, wren, &[(23, 33), (23, 32)]);
    assert!(seen(&game));
    // The reminder names the place, not the trigger's id
    let title = &game.world().reminders.last().unwrap().title;
    assert_eq!(title, "Wren reached the village.");
}

/// The bell is for Ovin, whom the GM plays: a map's trigger fires for the
/// characters in seats unless it says `who`, so reaching the altar in a
/// fight must remind the GM to wake the graveyard.
#[test]
fn ovin_reaching_the_altar_reminds_the_gm_of_the_bell() {
    let mut game = temple();
    let ovin = id(&game, "ovin");
    let rung = |game: &Game<MemoryStorage>| {
        game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::TriggerFired { name, .. } if name == "bell")
                && e.target == Some(ovin)
        })
    };
    stand(&mut game, ovin, 8, 3);
    assert!(!rung(&game));
    walk(&mut game, ovin, &[(8, 2), (8, 1)]);
    assert!(rung(&game));
}

/// The players see the doors marked, and not the GM's notes, such as where
/// Sesk's eggs are, or the DC of the cage's lock.
#[test]
fn the_players_see_the_doors_and_not_the_gms_notes() {
    let mut game = temple();
    let wren = id(&game, "wren");
    let layers = |game: &Game<MemoryStorage>, map: &str| {
        let seen = game.map_for(id(game, map), Viewer::player(Some(wren)));
        serde_json::to_string(&seen.unwrap().unwrap().layers).unwrap()
    };
    let fen = layers(&game, "fen");
    assert!(fen.contains("The temple door"), "{fen}");
    assert!(!fen.contains("eggs"), "{fen}");
    stand(&mut game, wren, 22, 23);
    walk(&mut game, wren, &[(22, 22), (22, 21)]);
    let temple = layers(&game, "temple");
    assert!(temple.contains("The door out"), "{temple}");
    assert!(!temple.contains("DC 12"), "{temple}");
}

/// Sesk's Hollow is left for Greywater by the causeway alone: its entries
/// from the temple's door and from the culvert are ways in from those maps,
/// not three marks "To The Greywater Fens" (GM 7, 46, 2026-12-13).
#[test]
fn the_hollow_is_left_by_the_causeway_alone() {
    let game = temple();
    let wren = id(&game, "wren");
    let fen = game.map_for(id(&game, "fen"), Viewer::player(Some(wren)));
    let fen = fen.unwrap().unwrap();
    assert_eq!(fen.way_out.as_deref(), Some("The Greywater Fens"));
    assert_eq!(fen.way_out_at, vec![support::p(22, 34)]);
}

/// The GM can move a character to the temple's map before placing it, as at
/// the table, and its actions say nothing of a distance which is nothing:
/// what is not on the map is in no one's reach.
#[test]
fn a_character_on_a_map_with_no_place_has_actions_without_errors() {
    let mut game = temple();
    let wren = id(&game, "wren");
    let temple_map = id(&game, "temple");
    let carried = Edit::Move {
        entity: wren,
        to: temple_map,
        holder: None,
    };
    accepted(game.edit(carried, None).unwrap());
    assert_eq!(game.world().position(wren), None);
    let actions = game.actions_for(wren);
    assert!(!actions.is_empty());
    for a in &actions {
        let why = a.unavailable.as_deref().unwrap_or_default();
        assert!(!why.contains("nothing"), "{}: {why}", a.label);
    }
}

/// The doors are anyone's, not only the characters in seats': Sesk, freed
/// and walked out by the GM, comes down the steps to the fen.
#[test]
fn anyone_can_use_the_temple_door() {
    let mut game = temple();
    let fen = id(&game, "fen");
    let sesk = id(&game, "sesk");
    stand(&mut game, sesk, 8, 10);
    walk(&mut game, sesk, &[(8, 11), (8, 12)]);
    assert_eq!(map_of(&game, sesk), fen);
}

/// A door takes in only who stops on it: Wren, walking across the top of the
/// temple's steps and on, stays on the fen.
#[test]
fn walking_across_the_door_does_not_go_through_it() {
    let mut game = temple();
    let fen = id(&game, "fen");
    let wren = id(&game, "wren");
    stand(&mut game, wren, 20, 21);
    walk(&mut game, wren, &[(21, 21), (22, 21), (23, 21)]);
    assert_eq!(map_of(&game, wren), fen);
    assert_eq!(game.world().position(wren), Point::whole(23, 21));
}

/// Freed, Sesk joins the party by the GM's command, and is no longer a foe
/// for Wren to attack.
#[test]
fn the_gm_can_bring_sesk_over_to_the_party() {
    let mut game = temple();
    let temple_map = id(&game, "temple");
    let wren = id(&game, "wren");
    let sesk = id(&game, "sesk");
    let place = Edit::Place {
        entity: wren,
        map: Some(temple_map),
        at: Point::whole(2, 7).unwrap(),
        facing: None,
    };
    game.edit(place, None).unwrap();
    let at_sesk = |game: &Game<MemoryStorage>| {
        labels(game, wren, "attack")
            .iter()
            .any(|l| l.contains("Sesk"))
    };
    assert!(at_sesk(&game));
    let party = BTreeMap::from([("side".to_string(), Value::String("party".into()))]);
    accepted(game.run_command("change_side", &[sesk], party).unwrap());
    assert!(!at_sesk(&game));
}

/// The slab over the stair is a door of Fifth's, shut, which stops anyone
/// at the stair until it is forced, by an Athletics check against DC 15
/// from beside it, with Help as any check has; then the stair takes
/// whoever stops on it down into the undercroft, and its foot back up.
#[test]
fn the_stair_goes_down_once_the_slab_is_forced() {
    let mut game = temple();
    let wren = id(&game, "wren");
    let slab = id(&game, "slab");
    let [temple_map, undercroft] = ["temple", "undercroft"].map(|k| id(&game, k));
    put(&mut game, wren, "temple", 14, 6);
    // Shut, it stops her before the stair
    let route = Inputs::from([(
        "route".to_string(),
        Input::Path {
            path: vec![Point::whole(14, 7).unwrap(), Point::whole(14, 8).unwrap()],
            version: None,
        },
    )]);
    let _ = take(&mut game, wren, "walk", route);
    assert_eq!(map_of(&game, wren), temple_map);
    assert_ne!(game.world().position(wren), Point::whole(14, 8));
    assert_eq!(game.world().position(wren), Point::whole(14, 6));
    // Forced, not picked; far from it, nobody is offered it
    assert_eq!(
        labels(&game, wren, "force_door"),
        ["Force The slab over the stair (DC 15)"]
    );
    assert!(labels(&game, wren, "pick_lock").is_empty());
    // It is stuck, so nobody is offered Open before it is forced
    assert!(labels(&game, wren, "open_door").is_empty());
    let ilse = id(&game, "ilse");
    put(&mut game, ilse, "temple", 2, 10);
    assert!(labels(&game, ilse, "force_door").is_empty());
    let heave = offer(
        &game,
        wren,
        "force_door",
        "Force The slab over the stair (DC 15)",
    );
    let mut forced = take(&mut game, wren, "force_door", heave);
    // Her check is hers to roll
    while matches!(forced, Outcome::Waiting { .. }) {
        forced = game.answer(true, Answerer::Player).unwrap();
    }
    let said = game
        .timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Message { .. } => Some(game.entry_text(e, false)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    let gave = game.attribute(slab, "OPEN").unwrap() == Value::Bool(true);
    assert!(
        said.contains("Wren heaves at The slab over the stair:")
            && said.contains(" against 15, ")
            && said.contains(if gave {
                "and it gives."
            } else {
                "and it holds."
            }),
        "{said}"
    );
    // If it held, the GM lets it give, as a GM may
    if !gave {
        let open = Edit::Set {
            entity: slab,
            attribute: "OPEN".into(),
            value: Value::Bool(true),
        };
        accepted(game.edit(open, None).unwrap());
    }
    assert!(labels(&game, wren, "force_door").is_empty());

    put(&mut game, wren, "temple", 14, 6);
    walk(&mut game, wren, &[(14, 7)]);
    assert_eq!(map_of(&game, wren), undercroft);
    assert_eq!(game.world().position(wren), Point::whole(14, 2));
    walk(&mut game, wren, &[(14, 1), (14, 0)]);
    assert_eq!(map_of(&game, wren), temple_map);
    assert_eq!(game.world().position(wren), Point::whole(14, 6));
}

/// The undercroft's other way in: the culvert from the reeds at the fen's
/// edge, and back out.
#[test]
fn the_culvert_joins_the_fen_and_the_undercroft() {
    let mut game = temple();
    let wren = id(&game, "wren");
    let [fen, undercroft] = ["fen", "undercroft"].map(|k| id(&game, k));
    stand(&mut game, wren, 3, 22);
    walk(&mut game, wren, &[(2, 21)]);
    assert_eq!(map_of(&game, wren), undercroft);
    assert_eq!(game.world().position(wren), Point::whole(2, 10));
    walk(&mut game, wren, &[(1, 11)]);
    assert_eq!(map_of(&game, wren), fen);
    assert_eq!(game.world().position(wren), Point::whole(3, 20));
}

/// Coming to the drowned altar reminds the GM to start The drowned altar,
/// whoever comes.
#[test]
fn coming_to_the_drowned_altar_wakes_the_pool() {
    let mut game = temple();
    let sesk = id(&game, "sesk");
    let woke = |game: &Game<MemoryStorage>| {
        game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::TriggerFired { name, .. } if name == "the_pool")
                && e.target == Some(sesk)
        })
    };
    put(&mut game, sesk, "undercroft", 4, 7);
    walk(&mut game, sesk, &[(3, 6)]);
    assert!(woke(&game));
    // And the encounter is there to start, with Maddoc
    let altar = game
        .prepared()
        .into_iter()
        .find(|e| e.name == "the_drowned_altar")
        .unwrap();
    assert!(altar.creatures.iter().any(|c| c.label == "Brother Maddoc"));
}

/// More dead rise each night: the second night's are the first's and two
/// skeletons more, still a low fight for the party of four at 3rd level, as
/// Step 7 of docs/SCENARIO_DESIGN.md winds the clock.
#[test]
fn the_dead_rise_again_on_the_second_night_with_two_skeletons_more() {
    let game = temple();
    let creatures = |name: &str| -> Vec<(String, usize)> {
        game.prepared()
            .into_iter()
            .find(|e| e.name == name)
            .unwrap()
            .creatures
            .into_iter()
            .map(|c| (c.label, c.count))
            .collect()
    };
    let first = creatures("the_dead_rise");
    let second = creatures("the_dead_rise_again");
    assert_eq!(first[0], ("Skeleton".into(), 4));
    assert_eq!(second[0], ("Skeleton".into(), 6));
    assert_eq!(first[1..], second[1..]);
    let party: Vec<EntityId> = ["brannoc", "wren", "ilse", "tamsin"]
        .iter()
        .map(|k| id(&game, k))
        .collect();
    let difficulty = |name: &str| game.prepared_difficulty(name, &party, &[], &Default::default());
    assert_eq!(difficulty("the_dead_rise"), Some("Low".into()));
    assert_eq!(difficulty("the_dead_rise_again"), Some("Low".into()));
}
