//! Spells, one at a time: from Barkskin to Haste and Slow.

use super::*;

/// Orla, who knows the next spells a party meets: Barkskin, Longstrider,
/// Protection from Energy, Hypnotic Pattern and Revivify, in a seat of her own.
const ORLA: &str = r#"
entity "orla" {
  type       = character
  name       = "Orla"
  location   = crypt
  at         = point(6, 3)
  WIS_BASE   = 16
  CHA_BASE   = 16
  LEVEL      = 5
  BARD_LEVEL = 5
  SLOTS      = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities  = [barkskin, longstrider, protection_from_energy, hypnotic_pattern, revivify, haste, slow]
}
"#;

const SEAT_ORLA: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, orla]",
);

fn orla_game(seed: u64, name: &str) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(ORLA, SEAT_ORLA, name);
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

/// Barkskin (SRD 5.2.1): "the target has an Armor Class of 17 if its AC is
/// lower than that", as a bonus action: Orla's 10 + Dexterity modifier
/// becomes 17, and the AC of one already above is left as it is.
#[test]
fn barkskin_lifts_armour_class_to_17_and_no_higher() {
    let mut game = orla_game(1, "barkskin");
    let (orla, brannoc) = (id(&game, "orla"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    let (before, mail) = (number(&game, orla, "AC"), number(&game, brannoc, "AC"));
    assert!(before < 17);
    let mut given = offer(&game, orla, "barkskin", "Barkskin on Orla");
    given.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, orla, "barkskin", given));
    assert_eq!(number(&game, orla, "AC"), 17);
    assert_eq!(number(&game, orla, "BONUS_ACTIONS"), 0, "a bonus action");
    assert_eq!(slot(&game, orla, 2), 2);
    // Brannoc's armour is as good or better: Barkskin takes nothing from it
    set_level(&mut game, orla, "SLOT_SPELL_LEFT", 1);
    set_level(&mut game, orla, "BONUS_ACTIONS", 1);
    let mut given = offer(&game, orla, "barkskin", "Barkskin on Brannoc");
    given.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, orla, "barkskin", given));
    assert_eq!(number(&game, brannoc, "AC"), mail.max(17));
}

/// Longstrider (SRD 5.2.1): "The target's Speed increases by 10 feet", and one
/// more creature for each slot level above the 1st.
#[test]
fn longstrider_adds_ten_feet_of_speed_to_each_creature_touched() {
    let mut game = orla_game(1, "longstrider");
    let (orla, brannoc, wren) = (id(&game, "orla"), id(&game, "brannoc"), id(&game, "wren"));
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, wren, 5, 3);
    let (a, b, c) = (
        number(&game, orla, "SPEED"),
        number(&game, brannoc, "SPEED"),
        number(&game, wren, "SPEED"),
    );
    let mut given = offer(&game, orla, "longstrider", "Longstrider at 2nd");
    given.insert("level".to_string(), Input::of(&Value::whole(2)));
    given.insert(
        "who".to_string(),
        Input::List(vec![Input::Entity(brannoc), Input::Entity(wren)]),
    );
    accepted(take(&mut game, orla, "longstrider", given));
    assert_eq!(number(&game, brannoc, "SPEED"), b + 10);
    assert_eq!(number(&game, wren, "SPEED"), c + 10);
    assert_eq!(number(&game, orla, "SPEED"), a);
}

/// Protection from Energy (SRD 5.2.1): Resistance to one damage type of the
/// caster's choice, which goes as the spell does.
#[test]
fn protection_from_energy_gives_resistance_to_the_type_chosen() {
    let mut game = orla_game(1, "energy");
    let (orla, brannoc) = (id(&game, "orla"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    let resists = |game: &Game<MemoryStorage>| match game.attribute(brannoc, "RESIST").unwrap() {
        Value::List(l) => l.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    let before = resists(&game);
    let mut given = offer(
        &game,
        orla,
        "protection_from_energy",
        "Protection from Energy on Brannoc",
    );
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    given.insert(
        "kind".to_string(),
        Input::of(&Value::String("lightning".into())),
    );
    accepted(take(&mut game, orla, "protection_from_energy", given));
    assert!(has(&game, brannoc, "energy_warded"));
    let during = resists(&game);
    assert_eq!(during.len(), before.len() + 1, "{during:?}");
    assert!(during.iter().any(|r| r.contains("lightning")), "{during:?}");
    // It ends as concentration does, on another spell
    set_level(&mut game, orla, "SLOT_SPELL_LEFT", 1);
    set_level(&mut game, orla, "ACTIONS", 1);
    let mut cast = offer(&game, orla, "cast_hypnotic_pattern", "Hypnotic Pattern");
    area_at(&mut cast, 7, 3);
    accepted(take(&mut game, orla, "cast_hypnotic_pattern", cast));
    assert!(!has(&game, brannoc, "energy_warded"));
    assert_eq!(resists(&game), before);
}

/// Fey Ancestry (SRD 5.2.1): "You have Advantage on saving throws you make to
/// avoid or end the Charmed condition", which is what Hypnotic Pattern's save
/// avoids: Ilse, an elf, has it, and Brannoc, a human beside her, does not.
#[test]
fn an_elf_saves_against_hypnotic_pattern_with_advantage() {
    for (name, dice) in [("ilse", "2d20kh1"), ("brannoc", "1d20")] {
        let mut game = orla_game(1, "hypnotic_elf");
        let (orla, who) = (id(&game, "orla"), id(&game, name));
        stand(&mut game, orla, 3, 3);
        // The rest are out of the pattern, so the one save is this creature's
        for (y, other) in (2..).zip(["wren", "tamsin", "ilse", "brannoc", "goblin_1", "goblin_2"]) {
            let other = id(&game, other);
            stand(&mut game, other, 1, y);
        }
        stand(&mut game, who, 7, 3);
        let mut cast = offer(&game, orla, "cast_hypnotic_pattern", "Hypnotic Pattern");
        area_at(&mut cast, 7, 3);
        accepted(take(&mut game, orla, "cast_hypnotic_pattern", cast));
        let saves = game.timeline().unwrap();
        let saves = saves.iter().filter(|e| {
            matches!(&e.kind, charming_rpg_engine::timeline::EntryKind::Roll { record, .. }
                if record.tags.iter().any(|t| t == "wis_save"))
        });
        assert_eq!(saves.count(), 1);
        assert_eq!(last_roll(&game, "wis_save").notation, dice, "{name}");
    }
}

/// Hypnotic Pattern (SRD 5.2.1): a creature which fails its Wisdom save is
/// Charmed and Incapacitated, with a Speed of 0; "The spell ends for an
/// affected creature if it takes any damage or if someone else uses an action
/// to shake the creature out of its stupor."
#[test]
fn hypnotic_pattern_holds_a_creature_until_it_is_hurt_or_shaken() {
    let mut seen = (false, false);
    for seed in 1..=80 {
        let mut game = orla_game(seed, "hypnotic");
        let (orla, brannoc) = (id(&game, "orla"), id(&game, "brannoc"));
        let (goblin, other) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
        stand(&mut game, orla, 3, 3);
        stand(&mut game, brannoc, 2, 6);
        stand(&mut game, goblin, 7, 3);
        stand(&mut game, other, 8, 3);
        let mut cast = offer(&game, orla, "cast_hypnotic_pattern", "Hypnotic Pattern");
        area_at(&mut cast, 7, 3);
        accepted(take(&mut game, orla, "cast_hypnotic_pattern", cast));
        let entranced: Vec<_> = [goblin, other]
            .into_iter()
            .filter(|g| has(&game, *g, "hypnotized"))
            .collect();
        let Some(&victim) = entranced.first() else {
            continue;
        };
        assert!(has(&game, victim, "charmed") && has(&game, victim, "incapacitated"));
        assert_eq!(number(&game, victim, "SPEED"), 0);
        stand(&mut game, brannoc, 7, 4);
        if !seen.0 {
            // Brannoc hurts it, and it wakes
            set_level(&mut game, victim, "HP_MAX", 100);
            set_level(&mut game, victim, "HP", 100);
            let name = number_name(&game, victim);
            for _ in 0..8 {
                strike(&mut game, brannoc, &name);
                set_level(&mut game, brannoc, "ACTIONS", 1);
                if !has(&game, victim, "hypnotized") {
                    break;
                }
            }
            assert!(!has(&game, victim, "hypnotized"));
            assert!(!has(&game, victim, "charmed") && !has(&game, victim, "incapacitated"));
            seen.0 = true;
        } else {
            // Or another shakes it awake with an action
            stand(&mut game, brannoc, 7, 4);
            let name = number_name(&game, victim);
            let shake = offer(
                &game,
                brannoc,
                "shake_awake",
                &format!("Shake {name} out of"),
            );
            accepted(take(&mut game, brannoc, "shake_awake", shake));
            assert!(!has(&game, victim, "hypnotized"));
            assert!(!has(&game, victim, "incapacitated"));
            seen.1 = true;
        }
        if seen.0 && seen.1 {
            return;
        }
    }
    panic!("hypnotized and woken: {seen:?}");
}

fn number_name(game: &Game<MemoryStorage>, who: EntityId) -> String {
    match game.attribute(who, "name").unwrap() {
        Value::String(s) => s,
        other => panic!("{other:?}"),
    }
}

/// Revivify (SRD 5.2.1): "You touch a creature that has died within the last
/// minute. That creature revives with 1 Hit Point." One dead longer is not
/// offered, and the one revived is no longer dead or dying.
#[test]
fn revivify_brings_back_one_dead_within_a_minute() {
    let mut game = orla_game(1, "revivify");
    let (orla, brannoc) = (id(&game, "orla"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    let nobody = game
        .actions_for(orla)
        .into_iter()
        .find(|o| o.action == "revivify");
    assert!(nobody.is_none_or(|o| o.unavailable.is_some() || !o.inputs.contains_key("target")));
    set_level(&mut game, brannoc, "HP", 0);
    start(&mut game, brannoc, "dead");
    assert_eq!(number(&game, brannoc, "HP"), 0);
    // Too late: the minute is 10 rounds
    set_level(&mut game, brannoc, "DIED_AT", -50);
    assert!(labels(&game, orla, "revivify").is_empty());
    set_level(&mut game, brannoc, "DIED_AT", 0);
    let mut given = offer(&game, orla, "revivify", "Revivify Brannoc");
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    accepted(take(&mut game, orla, "revivify", given));
    assert!(!has(&game, brannoc, "dead"));
    assert!(!has(&game, brannoc, "unconscious"));
    assert_eq!(number(&game, brannoc, "HP"), 1);
    assert_eq!(number(&game, brannoc, "DEATH_FAILURES"), 0);
    assert_eq!(slot(&game, orla, 3), 1);
}

/// Mirror Image (SRD 5.2.1): three duplicates; "Each time a creature hits you
/// with an attack roll ... roll a d6 for each of your remaining duplicates. If
/// any of the d6s rolls a 3 or higher, one of the duplicates is hit instead
/// of you, and the duplicate is destroyed." The hit does Vesna no harm, and
/// the spell ends with the third duplicate.
#[test]
fn mirror_image_takes_hits_in_her_place_until_the_duplicates_are_gone() {
    let mut game = vesna_game(5, "mirror_image");
    let (vesna, goblin) = (id(&game, "vesna"), id(&game, "goblin_1"));
    stand(&mut game, vesna, 6, 3);
    stand(&mut game, goblin, 6, 4);
    cast_at_level(&mut game, vesna, "mirror_image", "Mirror Image", 2);
    assert_eq!(number(&game, vesna, "IMAGES"), 3);
    assert!(has(&game, vesna, "mirror_imaged"));
    let mut diverted = 0;
    for _ in 0..80 {
        let (hp, images) = (number(&game, vesna, "HP"), number(&game, vesna, "IMAGES"));
        if images == 0 {
            break;
        }
        set_level(&mut game, goblin, "ACTIONS", 1);
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.label.starts_with("Attack Vesna"))
            .unwrap()
            .inputs;
        let mut outcome = game
            .submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Gm).unwrap();
        }
        accepted(outcome);
        if number(&game, vesna, "IMAGES") < images {
            diverted += 1;
            assert_eq!(number(&game, vesna, "HP"), hp, "the duplicate was hit");
            assert!(
                game.event_log()
                    .iter()
                    .any(|l| l.contains("is hit instead")),
                "the Log says so"
            );
        }
        // Whole again, for the next hit
        let whole = number(&game, vesna, "HP_MAX");
        set_level(&mut game, vesna, "HP", whole);
    }
    assert_eq!(number(&game, vesna, "IMAGES"), 0, "{diverted} diverted");
    assert_eq!(diverted, 3);
    assert!(!has(&game, vesna, "mirror_imaged"));
}

/// Haste (SRD 5.2.1): "the target's Speed is doubled, it gains a +2 bonus to
/// Armor Class, it has Advantage on Dexterity saving throws, and it gains an
/// additional action on each of its turns. That action can be used to take
/// only the Attack (one attack only), Dash, Disengage, Hide, or Utilize
/// action." A hasted fighter with Extra Attack, its action spent, has the one
/// attack and no other action.
#[test]
fn haste_adds_armour_speed_and_one_action_for_five_actions_alone() {
    let mut game = orla_game(1, "haste");
    let (orla, brannoc, goblin) = (
        id(&game, "orla"),
        id(&game, "brannoc"),
        id(&game, "goblin_1"),
    );
    set_level(&mut game, brannoc, "FIGHTER_LEVEL", 5);
    stand(&mut game, orla, 6, 3);
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, goblin, 7, 4);
    let (ac, speed) = (
        number(&game, brannoc, "AC"),
        number(&game, brannoc, "SPEED"),
    );
    ask_for_save(&mut game, brannoc, "DEX");
    assert_eq!(saves_with(&game, "dex_save"), [false]);
    cast_at_level(&mut game, orla, "haste", "Haste on Brannoc", 3);
    assert!(has(&game, brannoc, "hasted"));
    assert_eq!(number(&game, brannoc, "AC"), ac + 2);
    assert_eq!(number(&game, brannoc, "SPEED"), speed * 2);
    assert_eq!(number(&game, brannoc, "HASTED_ACTION"), 1);
    assert_eq!(slot(&game, orla, 3), 1);
    ask_for_save(&mut game, brannoc, "DEX");
    assert_eq!(saves_with(&game, "dex_save"), [false, true]);
    // With its action spent, what Haste's may be is listed, by what it costs
    set_level(&mut game, brannoc, "ACTIONS", 0);
    for action in ["dash", "disengage", "hide", "unarmed_strike"] {
        let option = game
            .actions_for(brannoc)
            .into_iter()
            .find(|o| o.action == action)
            .unwrap();
        assert_eq!(option.unavailable, None, "{action}");
        assert_eq!(option.costs.len(), 1, "{action}");
        assert_eq!(option.costs[0].attribute, "HASTED_ACTION");
        assert_eq!(option.costs[0].label, "Hasted action");
    }
    // and no other action is
    for action in ["dodge", "search", "help"] {
        let option = game
            .actions_for(brannoc)
            .into_iter()
            .find(|o| o.action == action);
        assert!(option.is_none_or(|o| o.unavailable.is_some()), "{action}");
    }
    // One attack, with none of Extra Attack's
    let attack = game
        .actions_for(brannoc)
        .into_iter()
        .find(|o| o.action == "attack" && o.label.starts_with("Attack Goblin"))
        .unwrap();
    assert_eq!(attack.unavailable, None);
    assert_eq!(attack.costs[0].label, "Hasted action");
    strike(&mut game, brannoc, "Goblin");
    assert_eq!(number(&game, brannoc, "HASTED_ACTION"), 0);
    assert_eq!(number(&game, brannoc, "ATTACKS_LEFT"), 0);
    assert_eq!(number(&game, brannoc, "ACTIONS"), 0);
    for action in ["attack", "dash", "disengage", "hide"] {
        let option = game
            .actions_for(brannoc)
            .into_iter()
            .find(|o| o.action == action);
        assert!(option.is_none_or(|o| o.unavailable.is_some()), "{action}");
    }
    // An action left is spent first, and Haste's kept
    set_level(&mut game, brannoc, "ACTIONS", 1);
    set_level(&mut game, brannoc, "HASTED_ACTION", 1);
    let dash = offer(&game, brannoc, "dash", "Dash");
    accepted(take(&mut game, brannoc, "dash", dash));
    assert_eq!(number(&game, brannoc, "ACTIONS"), 0);
    assert_eq!(number(&game, brannoc, "HASTED_ACTION"), 1);
}

/// A hasted creature's Attack action after another action: the Attack action
/// of the action it has is as it was, with Extra Attack, and Haste's is the
/// one attack. Haste's action comes again as each of its turns starts.
#[test]
fn a_hasted_fighters_own_action_keeps_its_extra_attack_and_haste_comes_each_turn() {
    let mut game = orla_game(1, "haste_turns");
    let (orla, brannoc, goblin) = (
        id(&game, "orla"),
        id(&game, "brannoc"),
        id(&game, "goblin_1"),
    );
    set_level(&mut game, brannoc, "FIGHTER_LEVEL", 5);
    stand(&mut game, orla, 6, 3);
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, goblin, 7, 4);
    set_level(&mut game, goblin, "HP_MAX", 500);
    set_level(&mut game, goblin, "HP", 500);
    cast_at_level(&mut game, orla, "haste", "Haste on Brannoc", 3);
    strike(&mut game, brannoc, "Goblin");
    assert_eq!(number(&game, brannoc, "ACTIONS"), 0);
    assert_eq!(number(&game, brannoc, "ATTACKS_LEFT"), 1, "Extra Attack");
    assert_eq!(number(&game, brannoc, "HASTED_ACTION"), 1);
    strike(&mut game, brannoc, "Goblin");
    assert_eq!(number(&game, brannoc, "ATTACKS_LEFT"), 0);
    strike(&mut game, brannoc, "Goblin");
    assert_eq!(number(&game, brannoc, "HASTED_ACTION"), 0);
    assert_eq!(number(&game, brannoc, "ATTACKS_LEFT"), 0);
    // It is there on its next turn
    accepted(game.set_encounter(true, Some(vec![orla, brannoc])).unwrap());
    let mut turns = 0;
    loop {
        next_turn(&mut game);
        turns += 1;
        assert!(turns < 8);
        if game.turn_of().first() == Some(&brannoc) {
            break;
        }
    }
    assert_eq!(number(&game, brannoc, "ACTIONS"), 1);
    assert_eq!(number(&game, brannoc, "HASTED_ACTION"), 1);
}

/// Haste: "When the spell ends, the target is Incapacitated and has a Speed
/// of 0 until the end of its next turn, as a wave of lethargy washes over
/// it." It ends as concentration does, on another spell.
#[test]
fn when_haste_ends_the_target_is_incapacitated_with_no_speed_until_its_next_turn_ends() {
    let mut game = orla_game(1, "haste_ends");
    let (orla, brannoc, goblin) = (
        id(&game, "orla"),
        id(&game, "brannoc"),
        id(&game, "goblin_1"),
    );
    stand(&mut game, orla, 3, 3);
    stand(&mut game, brannoc, 4, 3);
    stand(&mut game, goblin, 8, 3);
    let (ac, speed) = (
        number(&game, brannoc, "AC"),
        number(&game, brannoc, "SPEED"),
    );
    cast_at_level(&mut game, orla, "haste", "Haste on Brannoc", 3);
    assert!(has(&game, brannoc, "hasted"));
    set_level(&mut game, orla, "SLOT_SPELL_LEFT", 1);
    set_level(&mut game, orla, "ACTIONS", 1);
    let mut cast = offer(&game, orla, "cast_hypnotic_pattern", "Hypnotic Pattern");
    area_at(&mut cast, 8, 3);
    accepted(take(&mut game, orla, "cast_hypnotic_pattern", cast));
    assert!(!has(&game, brannoc, "hasted"));
    assert!(has(&game, brannoc, "lethargic") && has(&game, brannoc, "incapacitated"));
    assert_eq!(number(&game, brannoc, "SPEED"), 0);
    assert_eq!(number(&game, brannoc, "AC"), ac);
    assert_eq!(number(&game, brannoc, "HASTED_ACTION"), 0);
    // Through its next turn, to the end
    accepted(game.set_encounter(true, Some(vec![orla, brannoc])).unwrap());
    let mut turns = 0;
    while game.turn_of().first() != Some(&brannoc) {
        next_turn(&mut game);
        turns += 1;
        assert!(turns < 8);
    }
    assert!(has(&game, brannoc, "lethargic"), "still, on its turn");
    next_turn(&mut game);
    assert!(!has(&game, brannoc, "lethargic") && !has(&game, brannoc, "incapacitated"));
    assert_eq!(number(&game, brannoc, "SPEED"), speed);
}

/// Slow (SRD 5.2.1): "up to six creatures of your choice in a 40-foot Cube",
/// each making a Wisdom save. The Cube holds those chosen: two apart by more
/// than 40 feet are refused.
#[test]
fn slow_takes_creatures_within_one_forty_foot_cube() {
    let mut game = orla_game(1, "slow_cube");
    let (orla, goblin, other) = (
        id(&game, "orla"),
        id(&game, "goblin_1"),
        id(&game, "goblin_2"),
    );
    stand(&mut game, orla, 3, 3);
    stand(&mut game, goblin, 1, 5);
    stand(&mut game, other, 12, 5);
    let mut given = offer(&game, orla, "cast_slow", "Slow on  (");
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    given.insert(
        "targets".to_string(),
        Input::List(vec![Input::Entity(goblin), Input::Entity(other)]),
    );
    let said = rejected(take(&mut game, orla, "cast_slow", given.clone()));
    assert!(said.contains("within one 40-foot Cube"), "{said}");
    assert_eq!(slot(&game, orla, 3), 2);
    // 35 feet apart is within one
    stand(&mut game, other, 8, 5);
    accepted(take(&mut game, orla, "cast_slow", given));
    assert_eq!(slot(&game, orla, 3), 1);
}

/// Slow: "An affected target's Speed is halved, it takes a -2 penalty to AC
/// and Dexterity saving throws, and it can't take Reactions. On its turns, it
/// can take either an action or a Bonus Action, not both, and it can make
/// only one attack if it takes the Attack action." "An affected target
/// repeats the save at the end of each of its turns, ending the spell on
/// itself on a success."
#[test]
fn slow_halves_speed_takes_two_off_and_leaves_an_action_or_a_bonus_action() {
    let mut seen = (false, false);
    for seed in 1..=60 {
        let mut game = orla_game(seed, "slow");
        let (orla, goblin) = (id(&game, "orla"), id(&game, "goblin_1"));
        stand(&mut game, orla, 3, 3);
        stand(&mut game, goblin, 7, 3);
        let (ac, speed) = (number(&game, goblin, "AC"), number(&game, goblin, "SPEED"));
        let mut given = offer(&game, orla, "cast_slow", "Slow on  (");
        given.insert("level".to_string(), Input::of(&Value::whole(3)));
        given.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(goblin)]),
        );
        accepted(take(&mut game, orla, "cast_slow", given));
        if !has(&game, goblin, "slowed") {
            assert_eq!(number(&game, goblin, "AC"), ac);
            continue;
        }
        assert_eq!(number(&game, goblin, "AC"), ac - 2);
        assert_eq!(number(&game, goblin, "SPEED"), speed / 2);
        assert_eq!(number(&game, goblin, "REACTIONS"), 0);
        // An action, or a Bonus Action: with the action spent, no Bonus Action
        assert_eq!(number(&game, goblin, "ACTIONS"), 1);
        assert_eq!(number(&game, goblin, "BONUS_ACTIONS"), 1);
        let dash = offer(&game, goblin, "dash", "Dash");
        accepted(take(&mut game, goblin, "dash", dash));
        assert_eq!(number(&game, goblin, "ACTIONS"), 0);
        assert_eq!(number(&game, goblin, "BONUS_ACTIONS"), 0);
        // Its save is repeated as each of its turns ends
        accepted(game.set_encounter(true, Some(vec![orla, goblin])).unwrap());
        let before = wis_saves(&game).len();
        while wis_saves(&game).len() == before {
            next_turn(&mut game);
        }
        let record = last_roll(&game, "wis_save");
        if record.succeeded.unwrap() {
            assert!(!has(&game, goblin, "slowed"));
            assert_eq!(number(&game, goblin, "SPEED"), speed);
            seen.0 = true;
        } else {
            assert!(has(&game, goblin, "slowed"));
            seen.1 = true;
        }
        if seen.0 && seen.1 {
            return;
        }
    }
    panic!("a slow ended by its save, and one which was not: {seen:?}");
}

/// Slow: a slowed creature "can make only one attack if it takes the Attack
/// action", whatever Extra Attack gives it, and "takes a -2 penalty" to
/// Dexterity saving throws.
#[test]
fn a_slowed_fighter_makes_one_attack_and_saves_two_worse() {
    let mut game = orla_game(1, "slow_fighter");
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
    set_level(&mut game, brannoc, "FIGHTER_LEVEL", 5);
    stand(&mut game, brannoc, 6, 3);
    stand(&mut game, goblin, 7, 3);
    set_level(&mut game, goblin, "HP_MAX", 500);
    set_level(&mut game, goblin, "HP", 500);
    ask_for_save(&mut game, brannoc, "DEX");
    let plain = last_roll(&game, "dex_save");
    start(&mut game, brannoc, "slowed");
    strike(&mut game, brannoc, "Goblin");
    assert_eq!(number(&game, brannoc, "ACTIONS"), 0);
    assert_eq!(number(&game, brannoc, "ATTACKS_LEFT"), 0, "one attack");
    ask_for_save(&mut game, brannoc, "DEX");
    let slowed = last_roll(&game, "dex_save");
    let added = |r: &charming_rpg_engine::timeline::RollRecord| {
        r.total
            .checked_sub(r.natural)
            .unwrap()
            .to_string()
            .parse::<i64>()
            .unwrap()
    };
    assert_eq!(added(&slowed), added(&plain) - 2);
}

/// Slow: "it can take either an action or a Bonus Action, not both": a Bonus
/// Action spent, no action is left, and the other way about.
#[test]
fn a_slowed_creature_which_takes_a_bonus_action_has_no_action() {
    let mut game = orla_game(1, "slow_bonus");
    let (orla, brannoc) = (id(&game, "orla"), id(&game, "brannoc"));
    stand(&mut game, orla, 6, 3);
    stand(&mut game, brannoc, 6, 4);
    start(&mut game, orla, "slowed");
    assert_eq!(number(&game, orla, "ACTIONS"), 1);
    cast_at_level(&mut game, orla, "barkskin", "Barkskin on Orla", 2);
    assert_eq!(number(&game, orla, "BONUS_ACTIONS"), 0);
    assert_eq!(
        number(&game, orla, "ACTIONS"),
        0,
        "a bonus action, so no action"
    );
    let dash = game
        .actions_for(orla)
        .into_iter()
        .find(|o| o.action == "dash")
        .unwrap();
    assert!(dash.unavailable.is_some());
    // As each turn starts both are back, but one is spent as the other is
    accepted(game.set_encounter(true, Some(vec![orla, brannoc])).unwrap());
    while game.turn_of().first() != Some(&orla) {
        next_turn(&mut game);
    }
    assert_eq!(number(&game, orla, "ACTIONS"), 1);
    assert_eq!(number(&game, orla, "BONUS_ACTIONS"), 1);
    assert_eq!(number(&game, orla, "REACTIONS"), 0, "no Reactions");
}

/// Haste's action may be used to "Utilize": in a fight a second object
/// interaction in a turn takes the Utilize action, which Haste's pays for as
/// an action does, and nothing else of the turn's budgets is spent.
#[test]
fn a_hasted_creatures_second_object_interaction_is_paid_by_its_action() {
    let mut game = orla_game(1, "haste_utilize");
    let (orla, brannoc) = (id(&game, "orla"), id(&game, "brannoc"));
    stand(&mut game, orla, 6, 3);
    stand(&mut game, brannoc, 6, 4);
    cast_at_level(&mut game, orla, "haste", "Haste on Brannoc", 3);
    accepted(game.set_encounter(true, Some(vec![orla, brannoc])).unwrap());
    while game.turn_of().first() != Some(&brannoc) {
        next_turn(&mut game);
    }
    let give = |game: &Game<MemoryStorage>| {
        game.actions_for(brannoc)
            .into_iter()
            .find(|o| o.action == "give" && o.label.starts_with("Give something to Orla"))
            .unwrap_or_else(|| panic!("{:?}", labels_of(game, brannoc)))
    };
    // The first interaction is free, the second takes an action
    assert_eq!(give(&game).costs[0].attribute, "INTERACTIONS");
    set_level(&mut game, brannoc, "INTERACTIONS", 0);
    assert_eq!(give(&game).costs[0].attribute, "ACTIONS");
    set_level(&mut game, brannoc, "ACTIONS", 0);
    let hasted = give(&game);
    assert_eq!(hasted.unavailable, None);
    assert_eq!(hasted.costs.len(), 1);
    assert_eq!(hasted.costs[0].attribute, "HASTED_ACTION");
    set_level(&mut game, brannoc, "HASTED_ACTION", 0);
    assert!(give(&game).unavailable.is_some());
}

/// A hasted monster has the one attack of Haste's action, and never a Bonus
/// Action's attack, which its action does not pay for.
#[test]
fn a_hasted_monsters_action_is_one_attack() {
    let mut game = orla_game(1, "haste_monster");
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
    stand(&mut game, brannoc, 6, 3);
    stand(&mut game, goblin, 7, 3);
    start(&mut game, goblin, "hasted");
    // Its action comes as its turn starts, or as the spell is cast
    set_level(&mut game, goblin, "HASTED_ACTION", 1);
    set_level(&mut game, goblin, "ACTIONS", 0);
    let attacks = |game: &Game<MemoryStorage>| -> Vec<charming_rpg_engine::ActionOption> {
        game.actions_for(goblin)
            .into_iter()
            .filter(|o| o.action == "goblin_warrior_shortbow" && o.unavailable.is_none())
            .collect()
    };
    let before = attacks(&game);
    assert!(
        !before.is_empty(),
        "{:?}",
        game.actions_for(goblin)
            .iter()
            .map(|o| (&o.action, &o.label, &o.unavailable))
            .collect::<Vec<_>>()
    );
    assert_eq!(before[0].costs[0].attribute, "HASTED_ACTION");
    let given = before[0].inputs.clone();
    let mut outcome = game
        .submit_as(
            Some(goblin),
            "goblin_warrior_shortbow",
            &given,
            Answerer::Gm,
        )
        .unwrap();
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(false, Answerer::Gm).unwrap();
    }
    accepted(outcome);
    assert_eq!(number(&game, goblin, "HASTED_ACTION"), 0);
    assert!(attacks(&game).is_empty());
}

/// A spell reaches every creature it targets past the fourth, as Slow's six
/// do: Zane's Magic Missile, five darts at five creatures, strikes each.
#[test]
fn magic_missile_strikes_five_creatures() {
    let defs = crypt_defs_with(COUNTER_PAIR, SEAT_COUNTER_PAIR, "five_darts");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let zane = id(&game, "zane");
    let mut foes = vec![];
    for (who, x) in [
        ("goblin_1", 2),
        ("goblin_2", 3),
        ("skeleton", 4),
        ("zombie", 5),
    ] {
        let it = id(&game, who);
        stand(&mut game, it, x, 6);
        foes.push(it);
    }
    foes.push(bring(&mut game, "cultist_fanatic", 7, 6));
    let mut given = offer(&game, zane, "magic_missile", "Magic Missile");
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    given.insert(
        "darts".to_string(),
        Input::List(foes.iter().map(|f| Input::Entity(*f)).collect()),
    );
    let mut outcome = take(&mut game, zane, "magic_missile", given);
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(false, Answerer::Player).unwrap();
    }
    accepted(outcome);
    assert!(
        game.event_log()
            .join("\n")
            .contains("5 glowing darts strike")
    );
    for foe in foes {
        assert!(
            number(&game, foe, "HP") < number(&game, foe, "HP_MAX"),
            "{:?}",
            game.event_log()
        );
    }
}

/// Slow's "up to six creatures" each save, the fifth too, which was let fall
/// as the spell was asked about Sanctuary (see ward_targets).
#[test]
fn slow_asks_each_of_five_creatures_to_save() {
    let mut game = orla_game(1, "slow_five");
    let orla = id(&game, "orla");
    stand(&mut game, orla, 3, 3);
    let mut foes = vec![];
    for (who, x) in [
        ("goblin_1", 2),
        ("goblin_2", 3),
        ("skeleton", 4),
        ("zombie", 5),
    ] {
        let it = id(&game, who);
        stand(&mut game, it, x, 6);
        foes.push(it);
    }
    foes.push(bring(&mut game, "cultist_fanatic", 6, 6));
    let mut given = offer(&game, orla, "cast_slow", "Slow on  (");
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    given.insert(
        "targets".to_string(),
        Input::List(foes.iter().map(|f| Input::Entity(*f)).collect()),
    );
    accepted(take(&mut game, orla, "cast_slow", given));
    assert_eq!(
        saves_with(&game, "wis_save").len(),
        5,
        "{:?}",
        game.event_log()
    );
}

/// Light (SRD 5.2.1): "When you take the Attack action on your turn and attack
/// with a Light weapon, you can make one extra attack as a Bonus Action".
/// Haste's action is an Attack action of one attack: Wren, hasted, her own
/// action spent, attacks with her shortsword by Haste's, and may follow it
/// with her dagger.
#[test]
fn a_hasted_attack_alone_keeps_the_light_weapons_bonus_attack() {
    let mut game = orla_game(1, "haste_light");
    let (wren, goblin) = (id(&game, "wren"), id(&game, "goblin_1"));
    stand(&mut game, wren, 6, 4);
    stand(&mut game, goblin, 7, 4);
    set_level(&mut game, goblin, "HP_MAX", 500);
    set_level(&mut game, goblin, "HP", 500);
    start(&mut game, wren, "hasted");
    set_level(&mut game, wren, "ACTIONS", 0);
    strike(&mut game, wren, "Goblin");
    assert_eq!(number(&game, wren, "HASTED_ACTION"), 0, "paid by Haste's");
    let off = offer(&game, wren, "off_hand_attack", "Off-hand attack on Goblin");
    accepted(take(&mut game, wren, "off_hand_attack", off));
    assert_eq!(number(&game, wren, "BONUS_ACTIONS"), 0);
}

/// Haste begun by the GM's edit, which sets nothing off, gives its action
/// at once, as a cast does: "The target ... gains an additional action on
/// each of its turns."
#[test]
fn haste_begun_by_the_gm_gives_its_action_at_once() {
    let mut game = orla_game(1, "haste_edit");
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, goblin, 7, 4);
    set_level(&mut game, brannoc, "ACTIONS", 0);
    let dash = game
        .actions_for(brannoc)
        .into_iter()
        .find(|o| o.action == "dash")
        .unwrap();
    assert!(dash.unavailable.is_some(), "no action, and not hasted");
    start(&mut game, brannoc, "hasted");
    let dash = offer(&game, brannoc, "dash", "Dash");
    accepted(take(&mut game, brannoc, "dash", dash));
    assert_eq!(number(&game, brannoc, "HASTED_ACTION"), 0);
}

/// Slow: "it can take either an action or a Bonus Action, not both", with
/// two actions from Action Surge too: Brannoc, slowed, surges, takes one,
/// and has no Bonus Action left.
#[test]
fn a_slowed_fighter_who_surges_takes_no_bonus_action_after_an_action() {
    let mut game = orla_game(1, "slow_surge");
    let brannoc = id(&game, "brannoc");
    start(&mut game, brannoc, "slowed");
    let surge = offer(&game, brannoc, "action_surge", "Action Surge");
    accepted(take(&mut game, brannoc, "action_surge", surge));
    assert_eq!(number(&game, brannoc, "ACTIONS"), 2);
    assert_eq!(number(&game, brannoc, "BONUS_ACTIONS"), 1);
    let dash = offer(&game, brannoc, "dash", "Dash");
    accepted(take(&mut game, brannoc, "dash", dash));
    assert_eq!(
        number(&game, brannoc, "ACTIONS"),
        1,
        "the other action is left"
    );
    assert_eq!(number(&game, brannoc, "BONUS_ACTIONS"), 0, "not both");
}

/// Slow: "If it casts a spell with a Somatic component, there is a 25
/// percent chance the spell fails". Orla, slowed, casts Barkskin (V, S, M):
/// on a 1 on the d4 it fails, its slot and Bonus Action spent, and else it
/// goes off.
#[test]
fn a_slowed_casters_somatic_spell_fails_one_time_in_four() {
    let mut seen = (0, 0);
    for seed in 1..=40 {
        let mut game = orla_game(seed, "slow_somatic");
        let orla = id(&game, "orla");
        start(&mut game, orla, "slowed");
        cast_at_level(&mut game, orla, "barkskin", "Barkskin on Orla", 2);
        assert_eq!(slot(&game, orla, 2), 2, "the slot is spent either way");
        let said = game.event_log().join("\n");
        assert!(said.contains("on a d4"), "{said}");
        if has(&game, orla, "barkskinned") {
            seen.0 += 1;
        } else {
            seen.1 += 1;
            assert!(said.contains("the spell fails"), "{said}");
        }
        if seen.0 > 0 && seen.1 > 0 {
            return;
        }
    }
    panic!("went off and failed: {seen:?}");
}

/// A monster's casting slowed: the cultist fanatic's Spiritual Weapon (V, S)
/// is asked the d4, and its Thaumaturgy (V) is not.
#[test]
fn a_slowed_monsters_somatic_spell_is_asked_the_d4() {
    let mut game = crypt(1);
    let fanatic = bring(&mut game, "cultist_fanatic", 5, 3);
    start(&mut game, fanatic, "slowed");
    let words = "cultist_fanatic_spellcasting_thaumaturgy";
    let given = offer(&game, fanatic, words, "Cast Thaumaturgy");
    accepted(
        game.submit_as(Some(fanatic), words, &given, Answerer::Gm)
            .unwrap(),
    );
    assert!(!game.event_log().join("\n").contains("on a d4"));
    // Its turn's next, to have a Bonus Action again
    set_level(&mut game, fanatic, "ACTIONS", 1);
    set_level(&mut game, fanatic, "BONUS_ACTIONS", 1);
    let weapon = "cultist_fanatic_spiritual_weapon_spiritual_weapon";
    let mut given = offer(&game, fanatic, weapon, "Cast Spiritual Weapon");
    // Played now, so it is cast at a point
    given.insert(
        "there".to_string(),
        Input::Point {
            point: Point::whole(6, 3).unwrap(),
            version: None,
        },
    );
    accepted(
        game.submit_as(Some(fanatic), weapon, &given, Answerer::Gm)
            .unwrap(),
    );
    assert!(
        game.event_log().join("\n").contains("on a d4"),
        "{:?}",
        game.event_log()
    );
}

/// Every power which casts a monster's spell is known by its components, in
/// whichever table it is: a bronze dragon's Guiding Bolt (V, S), in a table
/// of its own, is asked the d4 too.
#[test]
fn a_slowed_monsters_spell_from_any_table_is_asked_the_d4() {
    let mut game = crypt(1);
    let dragon = bring(&mut game, "adult_bronze_dragon", 5, 3);
    start(&mut game, dragon, "slowed");
    let bolt = "adult_bronze_dragon_spellcasting_guiding_bolt";
    let given = offer(&game, dragon, bolt, "Cast Guiding Bolt");
    accepted(
        game.submit_as(Some(dragon), bolt, &given, Answerer::Gm)
            .unwrap(),
    );
    let said = game.event_log().join("\n");
    assert!(said.contains("on a d4"), "{said}");
}

/// Slow's d4 is for "a spell with a Somatic component": a couatl's casting
/// "requiring no spell components" has none, so a slowed couatl is not asked.
#[test]
fn a_slowed_casting_requiring_no_spell_components_is_not_asked_the_d4() {
    let mut game = crypt(1);
    let couatl = bring(&mut game, "couatl", 5, 3);
    start(&mut game, couatl, "slowed");
    let action = "couatl_spellcasting_detect_magic";
    let given = offer(&game, couatl, action, "Cast Detect Magic");
    accepted(
        game.submit_as(Some(couatl), action, &given, Answerer::Gm)
            .unwrap(),
    );
    let said = game.event_log().join("\n");
    assert!(!said.contains("on a d4"), "{said}");
    assert!(said.contains("casts Detect Magic"), "{said}");
}

/// Slow: "it can take either an action or a Bonus Action, not both". Brannoc,
/// slowed, takes his Bonus Action first, so his action is gone, and the one
/// Action Surge gives is gone with it. (An action first, and a surge, leave
/// two actions: see a_slowed_fighter_who_surges_takes_no_bonus_action_after_an_action.)
#[test]
fn a_slowed_fighters_action_surge_after_a_bonus_action_gives_no_action() {
    let mut game = orla_game(1, "slow_bonus_surge");
    let brannoc = id(&game, "brannoc");
    start(&mut game, brannoc, "slowed");
    set_level(&mut game, brannoc, "HP", 5);
    let wind = offer(&game, brannoc, "second_wind", "Second Wind");
    accepted(take(&mut game, brannoc, "second_wind", wind));
    assert_eq!(number(&game, brannoc, "BONUS_ACTIONS"), 0);
    assert_eq!(
        number(&game, brannoc, "ACTIONS"),
        0,
        "a bonus action, so no action"
    );
    let surge = offer(&game, brannoc, "action_surge", "Action Surge");
    accepted(take(&mut game, brannoc, "action_surge", surge));
    assert_eq!(
        number(&game, brannoc, "ACTIONS"),
        0,
        "the surge's action is lost with it"
    );
}
