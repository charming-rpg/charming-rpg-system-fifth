//! The Command spell, word by word.

use super::*;

/// Tamsin commands Hssik with `word`, from the first seed on which its
/// Wisdom save fails, in a fight of the two, and its turn then starts,
/// taken by the rules with `auto`, an automatic GM's. `ready` makes each
/// game ready before the fight. The game, and the two.
fn commanded(
    word: &str,
    auto: bool,
    ready: impl Fn(&mut Game<MemoryStorage>, EntityId, EntityId),
) -> (Game<MemoryStorage>, EntityId, EntityId) {
    for seed in 1..=40 {
        let defs = support::load_cached(
            &private("systems/fifth"),
            &private("scenarios/fifth_temple"),
        );
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let tamsin = id(&game, "tamsin");
        let hssik = id(&game, "marsh_kin_1");
        ready(&mut game, tamsin, hssik);
        accepted(game.set_encounter(true, Some(vec![tamsin, hssik])).unwrap());
        if !game.turn_of().contains(&tamsin) {
            accepted(game.end_turn(Some(hssik), Answerer::Gm).unwrap());
        }
        let mut cast = offer(&game, tamsin, "command", "Command (");
        cast.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(hssik)]),
        );
        cast.insert("word".to_string(), Input::of(&Value::String(word.into())));
        accepted(take(&mut game, tamsin, "command", cast));
        if has(&game, hssik, &format!("commanded_{word}")) {
            if auto {
                automatic(&mut game);
            }
            accepted(game.end_turn(Some(tamsin), Answerer::Player).unwrap());
            // A new round, if Hssik went first, asks for the time to pass
            pass_time(&mut game);
            assert_eq!(
                game.turn_of().contains(&hssik),
                !auto,
                "{:?}",
                game.turn_of()
            );
            return (game, tamsin, hssik);
        }
    }
    panic!("Hssik never failed its save against {word}");
}

/// Approach (SRD 5.2.1, Command): "The target moves toward you by the
/// shortest and most direct route, ending its turn if it moves within 5
/// feet of you." Hssik walks to Tamsin as its turn starts, and its turn
/// is over beside her; from further than its Speed, it walks its Speed
/// towards her and keeps its action.
#[test]
fn command_approach_walks_the_target_to_the_caster_and_ends_its_turn() {
    let (game, tamsin, hssik) = commanded("approach", false, |game, tamsin, hssik| {
        stand(game, tamsin, 22, 28);
        stand(game, hssik, 26, 28);
    });
    assert_eq!(at(&game, hssik), Point::whole(23, 28).unwrap());
    assert_eq!(number(&game, hssik, "ACTIONS"), 0);
    assert_eq!(number(&game, hssik, "MOVE_LEFT"), 0);
    assert!(said(&game).contains("Hssik comes within 5 feet of Tamsin"));
    let _ = tamsin;
    // Too far to reach: its Speed of 30 feet towards her, and its action kept
    let (game, _, hssik) = commanded("approach", false, |game, tamsin, hssik| {
        stand(game, tamsin, 16, 26);
        stand(game, hssik, 28, 26);
    });
    assert_eq!(at(&game, hssik), Point::whole(22, 26).unwrap());
    assert_eq!(number(&game, hssik, "ACTIONS"), 1);
}

/// Flee (SRD 5.2.1, Command): "The target spends its turn moving away from
/// you by the fastest available means": the Dash, twice its Speed away,
/// and nothing else that turn.
#[test]
fn command_flee_moves_the_target_away_and_spends_its_turn() {
    let (game, tamsin, hssik) = commanded("flee", false, |game, tamsin, hssik| {
        stand(game, tamsin, 22, 28);
        stand(game, hssik, 24, 28);
    });
    let (from, to) = (at(&game, tamsin), at(&game, hssik));
    let whole = |d: charming_rpg_dsl::decimal::Decimal| d.to_int().unwrap();
    let apart = (whole(to.x) - whole(from.x))
        .abs()
        .max((whole(to.y) - whole(from.y)).abs());
    // From 10 feet, as far as 60 feet more takes it: further, and no further
    assert!(apart > 2 && apart <= 14, "{to:?}");
    assert_eq!(number(&game, hssik, "ACTIONS"), 0);
    assert_eq!(number(&game, hssik, "MOVE_LEFT"), 0);
    assert!(said(&game).contains("Hssik flees from Tamsin, as commanded."));
}

/// Drop (SRD 5.2.1, Command): "The target drops whatever it is holding and
/// then ends its turn": its spear lies at its feet, where Tamsin can pick
/// it up from beside it.
#[test]
fn command_drop_puts_what_the_target_holds_on_the_ground() {
    let (game, tamsin, hssik) = commanded("drop", false, |game, tamsin, hssik| {
        stand(game, tamsin, 22, 28);
        stand(game, hssik, 23, 28);
        hold(game, hssik, "spear", "main_hand");
    });
    let spear = id(&game, "spear_held");
    let lying = game.world().entity(spear).unwrap();
    assert_eq!(
        lying.location.as_ref().unwrap().parent(),
        map_of(&game, hssik)
    );
    assert_eq!(game.world().position(spear), Some(at(&game, hssik)));
    assert_eq!(number(&game, hssik, "ACTIONS"), 0);
    assert!(
        said(&game).contains("Hssik drops spear, as commanded."),
        "{}",
        said(&game)
    );
    assert!(
        labels(&game, tamsin, "pick_up")
            .iter()
            .any(|l| l.starts_with("Pick up spear")),
        "{:?}",
        labels(&game, tamsin, "pick_up")
    );
}

/// Halt, under an automatic GM: the monsters' tactics leave its turn to
/// the word, so Hssik neither attacks Tamsin beside it nor moves.
#[test]
fn a_halted_monster_does_not_attack_on_the_turn_the_rules_take() {
    let (game, tamsin, hssik) = commanded("halt", true, |game, tamsin, hssik| {
        stand(game, tamsin, 22, 28);
        stand(game, hssik, 23, 28);
    });
    assert_eq!(at(&game, hssik), Point::whole(23, 28).unwrap());
    let hp = number(&game, tamsin, "HP");
    assert_eq!(hp, number(&game, tamsin, "HP_MAX"), "Tamsin was hurt");
    assert!(!said(&game).contains("Hssik attacks"), "{}", said(&game));
}

/// Approach ends a turn only "if it moves within 5 feet of you" (SRD 5.2.1,
/// Command), so one left short has its action: under an automatic GM,
/// Hssik walks its Speed towards Tamsin, stops beside Wren, and attacks her.
/// Within 5 feet of Tamsin, its turn ends and it attacks no one.
#[test]
fn command_approach_leaves_the_monster_its_action_when_it_stops_short() {
    let (game, tamsin, hssik) = commanded("approach", true, |game, tamsin, hssik| {
        let wren = id(game, "wren");
        stand(game, tamsin, 16, 26);
        stand(game, hssik, 28, 26);
        stand(game, wren, 22, 27);
    });
    let wren = id(&game, "wren");
    assert_eq!(at(&game, hssik), Point::whole(22, 26).unwrap());
    assert!(
        said(&game).contains("Hssik attacks Wren"),
        "{}",
        said(&game)
    );
    let _ = (tamsin, wren);
    // Within 5 feet of her, its turn is over, though Wren is in reach
    let (game, tamsin, hssik) = commanded("approach", true, |game, tamsin, hssik| {
        let wren = id(game, "wren");
        stand(game, tamsin, 22, 28);
        stand(game, hssik, 26, 28);
        stand(game, wren, 23, 29);
    });
    assert_eq!(at(&game, hssik), Point::whole(23, 28).unwrap());
    assert!(!said(&game).contains("Hssik attacks"), "{}", said(&game));
    let _ = tamsin;
}
