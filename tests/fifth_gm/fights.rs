//! Fights: their measure, opportunity attacks and what the GM starts.

use super::*;

/// How hard a fight is, by SRD 5.2.1's XP budget: the four undead and
/// goblins are 200 XP, with no multiplier for their number.
#[test]
fn a_fight_is_measured_against_the_xp_budget() {
    let game = crypt(1);
    let [brannoc, wren, ilse, tamsin, novice] =
        ["brannoc", "wren", "ilse", "tamsin", "novice"].map(|k| id(&game, k));
    let foes = ["goblin_1", "goblin_2", "skeleton", "zombie"].map(|k| id(&game, k));
    let fight = |party: &[EntityId]| {
        let mut with = party.to_vec();
        with.extend(foes);
        game.difficulty(&with)
    };
    // Four at 3rd level, and the novice counting as 1st: a low budget of 650
    assert_eq!(
        fight(&[brannoc, wren, ilse, tamsin, novice]).as_deref(),
        Some("Low")
    );
    // One at 3rd level: 150 low, 225 moderate
    assert_eq!(fight(&[wren]).as_deref(), Some("Moderate"));
    // The novice alone: 100 high
    assert_eq!(fight(&[novice]).as_deref(), Some("Beyond high"));
}

/// SRD 5.2.1's undead are immune to being poisoned and to exhaustion.
#[test]
fn the_undead_are_immune_to_poison_and_exhaustion() {
    let mut game = crypt(1);
    let zombie = id(&game, "zombie");
    for _ in 0..5 {
        accepted(
            game.run_command("malice", &[zombie], BTreeMap::new())
                .unwrap(),
        );
    }
    assert!(!has(&game, zombie, "poisoned"));
    // The command leaves out one it cannot apply to
    game.run_command("exhaust", &[zombie], BTreeMap::new())
        .unwrap();
    assert!(!has(&game, zombie, "exhaustion"));
}

/// A ready-made character levels by the GM's edit of its class's level: its
/// class's and subclass's progressions grant what the level gives, and take
/// it back (see Advancement in docs/engine/characters.md).
#[test]
fn a_gm_edit_of_a_class_level_grants_its_features() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let names = |game: &Game<MemoryStorage>| -> Vec<String> {
        game.abilities_of(brannoc, Viewer::gm(None))
            .into_iter()
            .map(|a| a.name)
            .collect()
    };
    let level = |game: &mut Game<MemoryStorage>, n: i64| {
        let set = Edit::Set {
            entity: brannoc,
            attribute: "FIGHTER_LEVEL".into(),
            value: Value::whole(n),
        };
        game.edit(set, None).unwrap();
    };
    // A Champion at 3rd: Improved Critical, so a 19 is a critical hit
    for has in [
        "Second Wind",
        "Action Surge",
        "Improved Critical",
        "Remarkable Athlete",
    ] {
        assert!(names(&game).contains(&has.to_string()), "{has}");
    }
    assert_eq!(number(&game, brannoc, "CRIT_ON"), 19);
    assert!(!names(&game).contains(&"Extra Attack".to_string()));
    // 15th: Extra Attack from the fighter, Superior Critical from the Champion
    level(&mut game, 15);
    for has in [
        "Extra Attack",
        "Indomitable",
        "Heroic Warrior",
        "Superior Critical",
    ] {
        assert!(names(&game).contains(&has.to_string()), "{has}");
    }
    assert_eq!(number(&game, brannoc, "CRIT_ON"), 18);
    // And back to 3rd: they go
    level(&mut game, 3);
    assert!(!names(&game).contains(&"Extra Attack".to_string()));
    assert_eq!(number(&game, brannoc, "CRIT_ON"), 19);
}

/// A goblin nobody plays takes an opportunity attack by the rules as
/// Brannoc walks out of its reach (see Reactions for creatures nobody plays in docs/engine/turns.md).
#[test]
fn a_monster_nobody_plays_takes_an_opportunity_attack() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let goblin = id(&game, "goblin_1");
    stand(&mut game, brannoc, 6, 3);
    let route = Input::Path {
        path: vec![Point::whole(5, 3).unwrap(), Point::whole(4, 3).unwrap()],
        version: None,
    };
    let given = Inputs::from([("route".to_string(), route)]);
    accepted(take(&mut game, brannoc, "walk", given));
    let taken: Vec<(Option<EntityId>, Answerer)> = game
        .timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Reaction {
                reaction,
                yes: true,
                by,
                ..
            } if reaction == "opportunity_attack" => Some((e.target, *by)),
            _ => None,
        })
        .collect();
    assert_eq!(taken, [(Some(goblin), Answerer::Rules)]);
}

/// A goblin on another map is out of reach of a walk, wherever its cell
/// is: nothing there takes an opportunity attack (see Measuring in ENGINE.md).
#[test]
fn a_monster_on_another_map_takes_no_opportunity_attack() {
    let hollow = "\nmap \"hollow\" {\n  type = place\n  name = \"The Hollow\"\n  grid = \"square\"\n  columns = 16\n  rows = 10\n  scale = 5\n}\n";
    let defs = crypt_defs_with(
        hollow,
        ("entity \"brannoc\"", "entity \"brannoc\""),
        "two_maps",
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let brannoc = id(&game, "brannoc");
    let goblin = id(&game, "goblin_1");
    stand(&mut game, brannoc, 6, 3);
    // The goblin stands where it would reach, on the other map
    let at = game.world().position(goblin).unwrap();
    let place = Edit::Place {
        entity: goblin,
        map: Some(id(&game, "hollow")),
        at,
        facing: None,
    };
    game.edit(place, None).unwrap();
    let route = Input::Path {
        path: vec![Point::whole(5, 3).unwrap(), Point::whole(4, 3).unwrap()],
        version: None,
    };
    let given = Inputs::from([("route".to_string(), route)]);
    accepted(take(&mut game, brannoc, "walk", given));
    let struck = game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::Reaction { reaction, .. } if reaction == "opportunity_attack")
    });
    assert!(!struck, "a goblin on another map struck");
}

/// Detect Poison and Disease, from spell_gm.csv, by its own action: the GM applies it, so
/// casting it says what it does, spends a 1st-level slot, and starts concentration. Fern,
/// below, knows it.
#[test]
fn a_spell_the_gm_applies_is_cast_by_its_own_action() {
    let defs = crypt_defs_with(DRUID, SEAT_FERN, "gm_spell");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let fern = id(&game, "fern");
    let slots = slot(&game, fern, 1);
    let given = offer(
        &game,
        fern,
        "cast_detect_poison_and_disease",
        "Cast Detect Poison and Disease",
    );
    accepted(take(
        &mut game,
        fern,
        "cast_detect_poison_and_disease",
        given,
    ));
    assert_eq!(slot(&game, fern, 1), slots - 1);
    assert!(has(&game, fern, "concentrating_on_spell"));
    let said = game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::Message { message } if game.render(message) == "Fern casts Detect Poison and Disease. What it does is for the GM to say.")
    });
    assert!(said, "no message saying what the spell does");
}

/// The Crypt's prepared encounters (see The `encounter` block in MVP44.md):
/// the goblin ambush, its lookouts and two more behind the party, started by
/// the GM, measured first with nothing made.
#[test]
fn the_gm_starts_the_goblin_ambush() {
    let mut game = crypt(1);
    let party = ["brannoc", "wren", "ilse", "tamsin"].map(|k| id(&game, k));
    let listed = game.prepared();
    let names: Vec<&str> = listed.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["goblin_ambush", "far_hall"]);
    let before = game.world().entities.len();
    assert!(
        game.prepared_difficulty("goblin_ambush", &party, &[], &Default::default())
            .is_some_and(|d| !d.starts_with("Error"))
    );
    // Four goblin warriors of 50 XP, against the budgets of low, moderate
    // and high of four characters of 3rd level, 150, 225 and 400 each (see
    // What a creature is worth in MVP44.md)
    let worth = game
        .prepared_worth("goblin_ambush", &party, &[], &Default::default())
        .unwrap();
    assert_eq!(worth.label, "XP");
    assert_eq!(worth.total, "200");
    let budget: Vec<(Option<&str>, &str)> = worth
        .budget
        .iter()
        .map(|t| (t.label.as_deref(), t.value.as_str()))
        .collect();
    assert_eq!(
        budget,
        [
            (Some("Low"), "600"),
            (Some("Moderate"), "900"),
            (Some("High"), "1600")
        ]
    );
    assert_eq!(game.world().entities.len(), before);

    accepted(
        game.start_prepared(
            "goblin_ambush",
            Some(party.to_vec()),
            Vec::new(),
            Default::default(),
        )
        .unwrap(),
    );
    let goblins: Vec<EntityId> = game
        .world()
        .entities
        .iter()
        .filter(|e| e.definition.as_deref() == Some("goblin_warrior"))
        .map(|e| e.id)
        .collect();
    assert_eq!(goblins.len(), 4);
    let turns = game.world().time.turns.as_ref().unwrap();
    let taking: Vec<EntityId> = turns.participants.iter().map(|(e, _)| *e).collect();
    for who in goblins.iter().chain(&party) {
        assert!(taking.contains(who), "{who:?}");
    }
    let behind: Vec<_> = goblins
        .iter()
        .filter_map(|g| game.world().position(*g))
        .filter(|p| p.x == charming_rpg_dsl::decimal::Decimal::ZERO)
        .collect();
    assert_eq!(behind.len(), 2, "two come in at the west wall");
}

/// The far hall wakes as someone walks onto the far wall: its trigger
/// starts it, the dead and two risen skeletons, facing west, with whoever
/// is on the map.
#[test]
fn walking_to_the_far_wall_wakes_the_far_hall() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    stand(&mut game, wren, 14, 4);
    game.edit(
        Edit::Set {
            entity: wren,
            attribute: "MOVE_LEFT".into(),
            value: Value::whole(30),
        },
        None,
    )
    .unwrap();
    let route = Input::Path {
        path: vec![Point::whole(15, 4).unwrap()],
        version: None,
    };
    accepted(
        game.submit_as(
            Some(wren),
            "walk",
            &Inputs::from([("route".to_string(), route)]),
            Answerer::Gm,
        )
        .unwrap(),
    );
    assert!(
        game.prepared()
            .iter()
            .any(|e| e.name == "far_hall" && e.started)
    );
    let risen: Vec<EntityId> = game
        .world()
        .entities
        .iter()
        .filter(|e| e.definition.as_deref() == Some("skeleton") && e.key.is_none())
        .map(|e| e.id)
        .collect();
    assert_eq!(risen.len(), 2);
    assert!(risen.iter().all(|s| game.world().facing(*s) == Some(270)));
    let taking: Vec<EntityId> = game
        .world()
        .time
        .turns
        .as_ref()
        .unwrap()
        .participants
        .iter()
        .map(|(e, _)| *e)
        .collect();
    for who in risen
        .iter()
        .chain(&[wren, id(&game, "skeleton"), id(&game, "zombie")])
    {
        assert!(taking.contains(who), "{who:?}");
    }
}

/// Nimble Escape is a Bonus Action, taken on the goblin's own turn: its
/// opportunity attack on another's turn leaves it (see Reactions for
/// creatures nobody plays in docs/engine/turns.md).
#[test]
fn a_goblins_opportunity_attack_on_anothers_turn_leaves_its_bonus_action() {
    let walk = |encounter: bool| {
        let mut hit_somewhere = false;
        for seed in 1..=30 {
            let mut game = crypt(seed);
            let brannoc = id(&game, "brannoc");
            let goblin = id(&game, "goblin_1");
            stand(&mut game, brannoc, 6, 3);
            if encounter {
                accepted(
                    game.set_encounter(true, Some(vec![brannoc, goblin]))
                        .unwrap(),
                );
                accepted(game.turn_now(brannoc).unwrap());
            }
            // The goblin's own turn, if it came first, may have used it
            if number(&game, goblin, "BONUS_ACTIONS") == 0 {
                continue;
            }
            let route = Input::Path {
                path: vec![Point::whole(5, 3).unwrap(), Point::whole(4, 3).unwrap()],
                version: None,
            };
            let given = Inputs::from([("route".to_string(), route)]);
            accepted(take(&mut game, brannoc, "walk", given));
            hit_somewhere |= number(&game, goblin, "BONUS_ACTIONS") == 0;
        }
        hit_somewhere
    };
    // Outside turns it slips away on a hit, as before
    assert!(walk(false), "the goblin never hit and escaped");
    // On Brannoc's turn it does not, hit or miss
    assert!(!walk(true));
}
