//! Fights, walking in and out of them, and Wren's weapons.

use super::*;

/// A marsh-kin is the scenario's own row of Fifth's monsters, with its own
/// attacks, and makes two of them by Multiattack, as a book's monster does.
#[test]
fn a_marsh_kin_fights_as_the_books_monsters_do() {
    let mut game = temple();
    let hssik = id(&game, "marsh_kin_1");
    let brannoc = id(&game, "brannoc");
    assert_eq!(number(&game, hssik, "HP"), 22);
    assert_eq!(number(&game, hssik, "AC"), 13);
    stand(&mut game, brannoc, 21, 28);
    accepted(
        game.set_encounter(true, Some(vec![brannoc, hssik]))
            .unwrap(),
    );
    if !game.turn_of().contains(&hssik) {
        accepted(game.end_turn(Some(brannoc), Answerer::Player).unwrap());
    }
    let multi = offer(&game, hssik, "multiattack_count", "Multiattack (2 attacks)");
    accepted(take(&mut game, hssik, "multiattack_count", multi));
    let bite = offer(
        &game,
        hssik,
        "marsh_kin_bite",
        "Bite Brannoc (+4, 2 attacks left)",
    );
    accepted(take(&mut game, hssik, "marsh_kin_bite", bite));
    let spear = offer(
        &game,
        hssik,
        "marsh_kin_spear",
        "Bone Spear Brannoc (+4, 1 attack left)",
    );
    accepted(take(&mut game, hssik, "marsh_kin_spear", spear));
    assert_eq!(number(&game, hssik, "ATTACKS_LEFT"), 0);
}

/// Outside a fight, walking costs nothing: Wren walks up the causeway and
/// through the temple's door in two walks of her full speed, with no round
/// passing between them, and the door takes her in, as walking is still by
/// the rules.
#[test]
fn outside_a_fight_a_character_walks_on_and_through_the_door() {
    let mut game = temple();
    let wren = id(&game, "wren");
    let temple_map = id(&game, "temple");
    stand(&mut game, wren, 22, 33);
    walk(
        &mut game,
        wren,
        &[(22, 32), (22, 31), (22, 30), (22, 29), (22, 28), (22, 27)],
    );
    walk(
        &mut game,
        wren,
        &[(22, 26), (22, 25), (22, 24), (22, 23), (22, 22), (22, 21)],
    );
    assert_eq!(map_of(&game, wren), temple_map);
    assert_eq!(game.world().position(wren), Point::whole(8, 10));
}

/// A walk out of a fight is not held to the walker's speed: Wren walks 60
/// feet at once, to and through the door, with her speed 30.
#[test]
fn outside_a_fight_one_walk_may_be_longer_than_the_speed() {
    let mut game = temple();
    let wren = id(&game, "wren");
    let temple_map = id(&game, "temple");
    stand(&mut game, wren, 22, 33);
    let route: Vec<(i64, i64)> = (21..=32).rev().map(|y| (22, y)).collect();
    walk(&mut game, wren, &route);
    assert_eq!(map_of(&game, wren), temple_map);
}

/// What a fight's turns spent is not left spent when the fight ends: Wren
/// uses her action, and has it again as the GM ends the encounter, to pick a
/// lock without waiting for time to pass.
#[test]
fn a_fights_end_gives_back_the_actions_it_spent() {
    let mut game = temple();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 21, 28);
    accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
    accepted(take(&mut game, wren, "dash", Inputs::new()));
    assert_eq!(number(&game, wren, "ACTIONS"), 0);
    assert_eq!(number(&game, wren, "MOVE_LEFT"), 60);
    accepted(game.set_encounter(false, None).unwrap());
    assert_eq!(number(&game, wren, "ACTIONS"), 1);
    assert_eq!(number(&game, wren, "MOVE_LEFT"), 30);
}

/// Steady Aim holds a rogue's speed at 0 for the turn, so she cannot walk
/// after it, in a fight or out of one, where walking otherwise costs
/// nothing; and not after the attack it gave Advantage to either, as the
/// Speed lasts the turn.
#[test]
fn after_steady_aim_a_rogue_cannot_walk() {
    for fight in [false, true] {
        let mut game = temple();
        let wren = id(&game, "wren");
        // Beside Hssik, by the fire
        stand(&mut game, wren, 21, 28);
        if fight {
            accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
        }
        assert_eq!(labels(&game, wren, "walk").len(), 1, "fight: {fight}");
        accepted(take(&mut game, wren, "steady_aim", Inputs::new()));
        assert!(labels(&game, wren, "walk").is_empty(), "fight: {fight}");
        let at_hssik = game
            .actions_for(wren)
            .into_iter()
            .find(|o| o.action == "attack" && o.unavailable.is_none() && o.label.contains("Hssik"))
            .unwrap_or_else(|| panic!("{:?}", labels(&game, wren, "attack")));
        let mut outcome = game
            .submit_as(Some(wren), "attack", &at_hssik.inputs, Answerer::Player)
            .unwrap();
        // Any reaction offered on the way is turned down
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        assert!(
            labels(&game, wren, "walk").is_empty(),
            "after the attack, fight: {fight}"
        );
    }
}

/// A creature which yields is no foe, is drawn as none and takes no more
/// turns, in one command, and an attack on it is offered with the note of a
/// neutral.
#[test]
fn a_creature_which_yields_is_no_foe_and_leaves_the_turns() {
    let mut game = temple();
    let brannoc = id(&game, "brannoc");
    let cultist = id(&game, "cultist_1");
    let place = Edit::Place {
        entity: brannoc,
        map: Some(id(&game, "temple")),
        at: Point::whole(7, 6).unwrap(),
        facing: None,
    };
    game.edit(place, None).unwrap();
    accepted(
        game.set_encounter(true, Some(vec![brannoc, cultist]))
            .unwrap(),
    );
    let colour = |game: &Game<MemoryStorage>, who: EntityId| {
        let map = game
            .world()
            .entity(who)
            .unwrap()
            .location
            .as_ref()
            .unwrap()
            .parent();
        game.map_for(map, charming_rpg_engine::Viewer::gm(None))
            .unwrap()
            .unwrap()
            .tokens
            .into_iter()
            .find(|t| t.id == who)
            .and_then(|t| t.color)
    };
    // The party's blue, the foes' red
    assert_eq!(colour(&game, brannoc).as_deref(), Some("#3b6ea5"));
    assert_eq!(colour(&game, cultist).as_deref(), Some("#a53b3b"));
    assert!(
        game.world()
            .time
            .turns
            .as_ref()
            .unwrap()
            .participants
            .iter()
            .any(|(p, _)| *p == cultist)
    );

    accepted(
        game.run_command("yield", &[cultist], BTreeMap::new())
            .unwrap(),
    );
    // On no side, drawn so, and out of the order of turns
    assert_eq!(
        game.attribute(cultist, "SIDE").unwrap(),
        Value::String("neutral".into())
    );
    assert_eq!(colour(&game, cultist).as_deref(), Some("#a08a3c"));
    let turns = game.world().time.turns.as_ref().unwrap();
    assert!(!turns.participants.iter().any(|(p, _)| *p == cultist));
    assert!(!turns.slots.iter().any(|s| s.rolled_by == cultist));
    // Those who may still attack it are told what it is, as for a neutral
    let name = game.name(cultist);
    let attacks: Vec<_> = game
        .actions_for(brannoc)
        .into_iter()
        .filter(|o| o.action == "attack" && o.label.contains(&name))
        .collect();
    assert!(!attacks.is_empty());
    assert!(
        attacks.iter().all(|o| o.note.as_deref() == Some("Neutral")),
        "{attacks:?}"
    );
    // The GM's edit is on the Timeline, a command of the GM's
    assert!(
        game.event_log().iter().any(|l| l.contains("yields")),
        "{:?}",
        game.event_log()
    );
}

/// A round passes, as the GM approves it.
fn slip(game: &mut Game<MemoryStorage>) {
    accepted(game.advance_time(1).unwrap());
    assert!(!has(game, id(game, "wren"), "grappled"));
}

/// A bite which grapples and restrains until the grapple ends, as a
/// crocodile's: the GM's Grapple holds Wren by Hssik, restraining her, and
/// when the grapple ends, so does the Restrained it brought, but not one
/// from anywhere else.
#[test]
fn a_restraining_grapple_ends_with_the_grapple() {
    let mut game = temple();
    let [wren, hssik] = ["wren", "marsh_kin_1"].map(|k| id(&game, k));
    stand(&mut game, wren, 21, 28);
    let held = BTreeMap::from([
        ("by".to_string(), Value::Entity(hssik)),
        ("restrains".to_string(), Value::Bool(true)),
    ]);
    accepted(game.run_command("grapple", &[wren], held).unwrap());
    assert!(has(&game, wren, "grappled"));
    assert!(has(&game, wren, "restrained"));
    // Hssik goes down, and as the round passes the grapple slips
    let down = Edit::Set {
        entity: hssik,
        attribute: "HP".into(),
        value: Value::whole(0),
    };
    accepted(game.edit(down, None).unwrap());
    slip(&mut game);
    assert!(!has(&game, wren, "restrained"));

    // A Restrained from elsewhere, such as a net, stays
    start(&mut game, wren, "restrained");
    let held = BTreeMap::from([
        ("by".to_string(), Value::Entity(hssik)),
        ("restrains".to_string(), Value::Bool(false)),
    ]);
    accepted(game.run_command("grapple", &[wren], held).unwrap());
    slip(&mut game);
    assert!(has(&game, wren, "restrained"));
}

/// The off-hand attack (SRD 5.2.1, Light) comes after the Attack action
/// with a light weapon, not before it: beside Hssik, Wren is offered it
/// only once she has attacked with her shortsword.
#[test]
fn the_off_hand_attack_follows_the_attack_action() {
    let mut game = temple();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 21, 28);
    accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
    assert!(labels(&game, wren, "off_hand_attack").is_empty());
    let at_hssik = game
        .actions_for(wren)
        .into_iter()
        .find(|o| o.action == "attack" && o.unavailable.is_none() && o.label.contains("Hssik"))
        .unwrap();
    let mut outcome = game
        .submit_as(Some(wren), "attack", &at_hssik.inputs, Answerer::Player)
        .unwrap();
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(false, Answerer::Player).unwrap();
    }
    accepted(outcome);
    assert!(
        labels(&game, wren, "off_hand_attack")
            .iter()
            .any(|l| l.contains("Hssik")),
        "{:?}",
        labels(&game, wren, "off_hand_attack")
    );
}

/// Hit Dice are for resting: Wren, hurt, may spend one out of a fight,
/// and not in one, nor while paralysed.
#[test]
fn hit_dice_are_not_spent_in_a_fight_or_paralysed() {
    let hurt = |game: &mut Game<MemoryStorage>, wren| {
        let set = Edit::Set {
            entity: wren,
            attribute: "HP".into(),
            value: Value::whole(5),
        };
        accepted(game.edit(set, None).unwrap());
    };
    let mut game = temple();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 22, 33);
    hurt(&mut game, wren);
    assert!(labels(&game, wren, "spend_hit_die").is_empty(), "no rest");
    start(&mut game, wren, "short_rested");
    assert!(!labels(&game, wren, "spend_hit_die").is_empty());
    start(&mut game, wren, "paralyzed");
    // Listed, not hidden, and unavailable for the one reason that she cannot
    // act, and refused if sent, by the GM too
    let listed = game.actions_for(wren);
    let hit_dice: Vec<_> = listed
        .iter()
        .filter(|o| o.action == "spend_hit_die")
        .collect();
    assert!(!hit_dice.is_empty());
    for o in hit_dice {
        // Said with the condition which stops her (`stops_acting`)
        assert_eq!(
            o.unavailable.as_deref(),
            Some("Wren cannot act now: Paralyzed.")
        );
    }
    let spent = listed
        .iter()
        .find(|o| o.action == "spend_hit_die")
        .unwrap()
        .inputs
        .clone();
    let refused = game
        .submit_as(Some(wren), "spend_hit_die", &spent, Answerer::Gm)
        .unwrap();
    assert!(
        matches!(&refused, Outcome::Rejected { reason } if reason == "Wren cannot act now: Paralyzed."),
        "{refused:?}"
    );

    let mut game = temple();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 22, 33);
    hurt(&mut game, wren);
    start(&mut game, wren, "short_rested");
    accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
    assert!(labels(&game, wren, "spend_hit_die").is_empty());
}

/// A walk says nothing of its own about who cannot act, and was offered to one
/// who could not: Incapacitated, which leaves her speed alone, now lists it
/// unavailable, as every action is (see Who cannot act in docs/dsl/entity-types.md).
#[test]
fn a_walk_is_not_offered_to_one_who_cannot_act() {
    let mut game = temple();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 22, 33);
    assert!(
        game.actions_for(wren)
            .iter()
            .any(|o| o.action == "walk" && o.unavailable.is_none())
    );
    start(&mut game, wren, "incapacitated");
    let walks: Vec<_> = game
        .actions_for(wren)
        .into_iter()
        .filter(|o| o.action == "walk")
        .collect();
    assert!(!walks.is_empty());
    for o in walks {
        assert_eq!(
            o.unavailable.as_deref(),
            Some("Wren cannot act now: Incapacitated.")
        );
    }
}

/// A two-handed weapon wants both hands: Wren, drawing her shortbow, puts
/// her dagger away with her shortsword.
#[test]
fn drawing_a_bow_puts_the_dagger_away() {
    let mut game = temple();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 22, 33);
    let bow = offer(&game, wren, "wield", "Wield Shortbow");
    accepted(take(&mut game, wren, "wield", bow));
    let holders: Vec<(String, Option<String>)> = game
        .world()
        .entities
        .into_iter()
        .filter(|e| e.location.as_ref().is_some_and(|l| l.parent() == wren))
        .filter(|e| matches!(e.definition.as_deref(), Some("shortbow" | "dagger")))
        .map(|e| {
            (
                e.definition.clone().unwrap(),
                e.location
                    .as_ref()
                    .and_then(|l| l.holder().map(str::to_string)),
            )
        })
        .collect();
    assert!(
        holders.contains(&("shortbow".into(), Some("main_hand".into()))),
        "{holders:?}"
    );
    assert!(
        holders.contains(&("dagger".into(), Some("pack".into()))),
        "{holders:?}"
    );
}

/// The bundle of ammunition an entity carries, by its definition.
fn bundle(game: &Game<MemoryStorage>, who: EntityId, definition: &str) -> EntityId {
    game.world()
        .entities
        .into_iter()
        .find(|e| {
            e.definition.as_deref() == Some(definition)
                && e.location.as_ref().is_some_and(|l| l.parent() == who)
        })
        .map(|e| e.id)
        .unwrap()
}

/// Each attack with a weapon which has the Ammunition property expends one
/// piece (SRD 5.2.1, Ammunition): Wren's 20 arrows are 18 after two shots,
/// the name says so, and with none left the attack is refused, in words.
#[test]
fn each_shot_spends_an_arrow_and_none_left_refuses() {
    let mut game = temple();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 21, 28);
    let bow = offer(&game, wren, "wield", "Wield Shortbow");
    accepted(take(&mut game, wren, "wield", bow));
    let arrows = bundle(&game, wren, "arrows");
    assert_eq!(number(&game, arrows, "PIECES"), 20);
    let shoot = |game: &mut Game<MemoryStorage>| {
        let at = game
            .actions_for(wren)
            .into_iter()
            .find(|o| o.action == "attack")
            .unwrap_or_else(|| {
                panic!(
                    "{:?}",
                    game.actions_for(wren)
                        .iter()
                        .map(|o| (&o.label, &o.unavailable))
                        .collect::<Vec<_>>()
                )
            });
        if let Some(why) = &at.unavailable {
            return Err(why.clone());
        }
        let mut outcome = game
            .submit_as(Some(wren), "attack", &at.inputs, Answerer::Player)
            .unwrap();
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        // A new turn each time, so an action is left
        set_level(game, wren, "ACTIONS", 1);
        Ok(())
    };
    shoot(&mut game).unwrap();
    shoot(&mut game).unwrap();
    assert_eq!(number(&game, arrows, "PIECES"), 18);
    set_level(&mut game, arrows, "PIECES", 1);
    shoot(&mut game).unwrap();
    assert_eq!(number(&game, arrows, "PIECES"), 0);
    let why = shoot(&mut game).unwrap_err();
    assert!(why.contains("no arrows left"), "{why}");
}

/// After a fight, a minute's search recovers half the ammunition shot in
/// it, rounded down, and the rest is lost (SRD 5.2.1, Ammunition): Wren
/// shoots five arrows in a fight, and may recover two, once it is over and
/// not before, taking a minute; shots out of a fight are not counted.
#[test]
fn half_the_arrows_shot_in_a_fight_are_recovered_after_it() {
    let mut game = temple();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 21, 28);
    let bow = offer(&game, wren, "wield", "Wield Shortbow");
    accepted(take(&mut game, wren, "wield", bow));
    let arrows = bundle(&game, wren, "arrows");
    let shoot = |game: &mut Game<MemoryStorage>| {
        let at = game
            .actions_for(wren)
            .into_iter()
            .find(|o| o.action == "attack" && o.unavailable.is_none())
            .unwrap();
        let mut outcome = game
            .submit_as(Some(wren), "attack", &at.inputs, Answerer::Player)
            .unwrap();
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        set_level(game, wren, "ACTIONS", 1);
        at.inputs
    };
    // One shot out of a fight is not part of one
    let inputs = shoot(&mut game);
    assert_eq!(number(&game, arrows, "USED"), 0);
    assert!(labels(&game, wren, "recover_ammunition").is_empty());

    let Some(Input::Entity(target)) = inputs.get("target").cloned() else {
        panic!("{inputs:?}");
    };
    accepted(game.set_encounter(true, Some(vec![wren, target])).unwrap());
    for _ in 0..4 {
        if game.turn_of().contains(&wren) {
            break;
        }
        let ender = game.turn_of()[0];
        accepted(game.end_turn(Some(ender), Answerer::Gm).unwrap());
    }
    for _ in 0..5 {
        shoot(&mut game);
    }
    assert_eq!(number(&game, arrows, "PIECES"), 14);
    assert_eq!(number(&game, arrows, "USED"), 5);
    assert!(labels(&game, wren, "recover_ammunition").is_empty());

    accepted(game.set_encounter(false, None).unwrap());
    assert_eq!(number(&game, arrows, "USED"), 0);
    assert_eq!(number(&game, arrows, "RECOVERABLE"), 2);
    assert_eq!(
        labels(&game, wren, "recover_ammunition"),
        ["Recover arrows (2), 1 minute"]
    );
    let given = offer(&game, wren, "recover_ammunition", "Recover arrows");
    accepted(take(&mut game, wren, "recover_ammunition", given));
    pass_time(&mut game);
    assert_eq!(number(&game, arrows, "PIECES"), 16);
    assert_eq!(number(&game, arrows, "RECOVERABLE"), 0);
    assert!(labels(&game, wren, "recover_ammunition").is_empty());
}

/// A wight's Multiattack (SRD 5.2.1) can use Life Drain in place of one of
/// its two attacks: Maddoc, having taken Multiattack, drains with one, and
/// has one attack left.
#[test]
fn maddoc_drains_life_in_place_of_an_attack() {
    let mut game = temple();
    let [maddoc, wren] = ["maddoc", "wren"].map(|k| id(&game, k));
    put(&mut game, maddoc, "undercroft", 4, 6);
    put(&mut game, wren, "undercroft", 5, 6);
    accepted(game.set_encounter(true, Some(vec![maddoc, wren])).unwrap());
    let multi = offer(&game, maddoc, "wight_multiattack_1", "Multiattack");
    accepted(take(&mut game, maddoc, "wight_multiattack_1", multi));
    let drain = game
        .actions_for(maddoc)
        .into_iter()
        .find(|o| o.action == "wight_life_drain")
        .unwrap();
    assert_eq!(drain.unavailable, None, "{:?}", drain.unavailable);
    accepted(take(&mut game, maddoc, "wight_life_drain", drain.inputs));
    assert_eq!(number(&game, maddoc, "ATTACKS_LEFT"), 1);
}

/// Other stat blocks which say so mark what their Multiattack lets them use
/// in place of an attack: a gladiator's Shield Bash, and an adult red
/// dragon's Spellcasting to cast Scorching Ray, and the chimera's Fire Breath
/// (a recharge in an area), each spends one of the Multiattack's attacks and
/// leaves the rest; a young brass dragon's Sleep Breath replaces two, as its
/// stat block says.
#[test]
fn other_monsters_use_a_power_in_place_of_an_attack() {
    for (key, action, left) in [
        ("gladiator", "gladiator_shield_bash", 2),
        (
            "adult_red_dragon",
            "adult_red_dragon_spellcasting_scorching_ray",
            2,
        ),
        ("chimera", "chimera_fire_breath", 2),
        ("young_brass_dragon", "young_brass_dragon_sleep_breath", 1),
    ] {
        let mut game = temple();
        let [wren, fen] = ["wren", "fen"].map(|k| id(&game, k));
        let made = Edit::Create {
            description: None,
            key: Some(key.into()),
            name: key.into(),
            entity_type: None,
            definition: Some(key.into()),
            location: Some(fen),
            holder: None,
            values: BTreeMap::new(),
        };
        game.edit(made, None).unwrap();
        let who = id(&game, key);
        put(&mut game, who, "undercroft", 4, 6);
        put(&mut game, wren, "undercroft", 5, 6);
        accepted(game.set_encounter(true, Some(vec![who, wren])).unwrap());
        let multi = offer(&game, who, &format!("{key}_multiattack_1"), "Multiattack");
        accepted(take(&mut game, who, &format!("{key}_multiattack_1"), multi));
        assert_eq!(number(&game, who, "ATTACKS_LEFT"), 3, "{key}");
        let power = game
            .actions_for(who)
            .into_iter()
            .find(|o| o.action == action)
            .unwrap_or_else(|| panic!("{key} is not offered {action}"));
        assert_eq!(power.unavailable, None, "{key}: {:?}", power.unavailable);
        let mut given = power.inputs;
        if key == "chimera" {
            // A breath in a cone is aimed
            given.insert(
                "area".to_string(),
                Input::Area {
                    area: Point::whole(6, 6).unwrap(),
                    shape: None,
                    version: None,
                },
            );
        }
        if key == "adult_red_dragon" {
            // Scorching Ray is played now: its three rays are aimed
            given.insert(
                "rays".to_string(),
                Input::List(vec![Input::Entity(wren); 3]),
            );
        }
        accepted(take(&mut game, who, action, given));
        assert_eq!(number(&game, who, "ATTACKS_LEFT"), left, "{key}");
    }
}

/// Surprise (SRD 5.2.1): the GM's Surprise marks the marsh-kin caught
/// unawares, and each rolls its Initiative with Disadvantage as the fight
/// starts; Wren, who was not, rolls one d20.
#[test]
fn the_surprised_roll_initiative_with_disadvantage() {
    let mut game = temple();
    let [wren, hssik] = ["wren", "marsh_kin_1"].map(|k| id(&game, k));
    stand(&mut game, wren, 21, 28);
    accepted(
        game.run_command("surprise", &[hssik], BTreeMap::new())
            .unwrap(),
    );
    accepted(game.set_encounter(true, Some(vec![wren, hssik])).unwrap());
    let rolled = |who: EntityId| {
        game.timeline()
            .unwrap()
            .iter()
            .find_map(|e| match &e.kind {
                EntryKind::Roll { record, .. }
                    if e.target == Some(who) && record.tags.iter().any(|t| t == "initiative") =>
                {
                    Some(record.notation.clone())
                }
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(rolled(hssik), "2d20kl1");
    assert_eq!(rolled(wren), "1d20");
}

/// Drawing a weapon is an interaction with an object (SRD 5.2.1, Time-Limited
/// Object Interactions: "one free interaction per turn ... Any additional
/// interactions require the Utilize action"), so in a fight Wren's first draw
/// spends the turn's free one and a second takes the Utilize action, as
/// picking something up does; out of a fight each is free.
#[test]
fn drawing_a_weapon_in_a_fight_is_an_object_interaction() {
    let mut game = temple();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 21, 28);
    let label = |game: &Game<MemoryStorage>, name: &str| -> String {
        game.actions_for(wren)
            .into_iter()
            .find(|o| o.action == "wield" && o.label.starts_with(name))
            .unwrap_or_else(|| panic!("{name} offered"))
            .label
    };
    // Out of a fight: free, and the label says nothing of a cost
    assert_eq!(label(&game, "Wield Shortbow"), "Wield Shortbow");
    accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
    assert_eq!(label(&game, "Wield Dagger"), "Wield Dagger");
    let (interactions, actions) = (
        number(&game, wren, "INTERACTIONS"),
        number(&game, wren, "ACTIONS"),
    );
    let bow = offer(&game, wren, "wield", "Wield Shortbow");
    accepted(take(&mut game, wren, "wield", bow));
    assert_eq!(number(&game, wren, "INTERACTIONS"), interactions - 1);
    assert_eq!(number(&game, wren, "ACTIONS"), actions);
    // The second draw is a Utilize action
    assert_eq!(
        label(&game, "Wield Dagger"),
        "Wield Dagger (Utilize action)"
    );
    let sword = offer(&game, wren, "wield", "Wield Dagger");
    accepted(take(&mut game, wren, "wield", sword));
    assert_eq!(number(&game, wren, "ACTIONS"), actions - 1);
}
