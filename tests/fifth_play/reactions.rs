//! Spells and features which answer another's action.

use super::*;

/// Shield takes 5 off the hit which set it off, as +5 AC against it would,
/// and the +5 AC lasts for later attacks; the hit is not judged against both,
/// so a hit by 5 or more still lands.
#[test]
fn shield_counts_once_against_the_hit_which_set_it_off() {
    let mut still_hit = false;
    for seed in 1..=200 {
        let mut game = crypt(seed);
        let ilse = id(&game, "ilse");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, ilse, 6, 3);
        let ac = number(&game, ilse, "AC");
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(ilse)))
            .unwrap()
            .inputs;
        game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        match game.prompt() {
            Some(p) if game.render(&p.question).starts_with("Cast Shield") => {}
            _ => continue, // a miss, or a critical hit
        }
        let prompt = game.summary().prompt.unwrap();
        let chose = Inputs::from([(
            "level".to_string(),
            prompt.inputs[0].options[0].input.clone(),
        )]);
        accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
        let said = said(&game);
        let line = said.iter().find(|l| l.contains("attacks Ilse")).unwrap();
        let (total, rest) = line
            .split_once(": ")
            .unwrap()
            .1
            .split_once(" (d20 ")
            .unwrap();
        let total: i64 = total.parse().unwrap();
        let rest = rest.split_once(") against AC ").unwrap().1;
        assert!(rest.starts_with(&format!("{}.", ac + 5)), "{line}");
        let hit = total >= ac + 5;
        assert!(
            line.ends_with(if hit { "A hit." } else { "A miss." }),
            "{line}"
        );
        assert!(has(&game, ilse, "shielded"));
        assert_eq!(number(&game, ilse, "AC"), ac + 5);
        still_hit |= hit;
        if still_hit {
            return;
        }
    }
    panic!("no hit by 5 or more was shielded");
}

/// The Shield question says the attack's total, the d20 and the bonus, as
/// SRD 5.2.1's Shield is cast "when you are hit by an attack roll" and the
/// player deciding wants what hit: the same total as the attack is said
/// to have made, for a monster's attack and a character's alike.
#[test]
fn the_shield_question_says_the_attacks_total() {
    let mut asked_of = [false; 2];
    for seed in 1..=400 {
        let mut game = crypt(seed);
        let ilse = id(&game, "ilse");
        let (attacker, kind) = if seed % 2 == 0 {
            (id(&game, "goblin_1"), 0)
        } else {
            (id(&game, "brannoc"), 1)
        };
        stand(&mut game, ilse, 6, 3);
        stand(&mut game, attacker, 6, 4);
        // Against a character, Ilse is on the other side
        if kind == 1 {
            let set = Edit::Set {
                entity: ilse,
                attribute: "SIDE".into(),
                value: Value::String("monsters".into()),
            };
            game.edit(set, None).unwrap();
        }
        let Some(given) = game
            .actions_for(attacker)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(ilse)))
            .map(|o| o.inputs)
        else {
            continue;
        };
        game.submit_as(Some(attacker), "attack", &given, Answerer::Gm)
            .unwrap();
        let Some(p) = game.prompt() else { continue };
        let question = game.render(&p.question);
        if !question.starts_with("Cast Shield") {
            continue;
        }
        let ac = number(&game, ilse, "AC");
        let (_, rest) = question.split_once(" hit of ").unwrap();
        let (total, rest) = rest.split_once(", against AC ").unwrap();
        assert!(rest.starts_with(&format!("{ac} ")), "{question}");
        let total: i64 = total.parse().unwrap();
        accepted(
            game.answer_with(false, &Inputs::new(), Answerer::Player)
                .unwrap(),
        );
        let said = said(&game);
        let line = said.iter().find(|l| l.contains("attacks Ilse")).unwrap();
        assert!(
            line.contains(&format!(": {total} (d20 ")),
            "{question} / {line}"
        );
        asked_of[kind] = true;
        if asked_of == [true, true] {
            return;
        }
    }
    panic!("Shield was not asked of both a monster's and a character's attack: {asked_of:?}");
}

/// Shield takes any slot, as any spell may (SRD 5.2.1, Casting Spells: Spell
/// Slots): with only 2nd-level slots left it is still offered, asks which
/// slot, and spends a 2nd-level one.
#[test]
fn shield_can_use_a_higher_slot() {
    for seed in 1..=200 {
        let mut game = crypt(seed);
        let ilse = id(&game, "ilse");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, ilse, 6, 3);
        only_second_slots(&mut game, ilse, 2);
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(ilse)))
            .unwrap()
            .inputs;
        game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        match game.prompt() {
            Some(p) if game.render(&p.question).starts_with("Cast Shield") => {}
            _ => continue,
        }
        let prompt = game.summary().prompt.unwrap();
        let levels: Vec<&str> = prompt.inputs[0]
            .options
            .iter()
            .map(|o| o.label.as_str())
            .collect();
        // Magic Initiate's free cast comes first, and then the slots
        assert_eq!(levels.len(), 2, "{levels:?}");
        assert!(levels[0].starts_with("No slot"), "{levels:?}");
        assert_eq!(levels[1], "Level 2");
        let chose = Inputs::from([(
            "level".to_string(),
            prompt.inputs[0].options[1].input.clone(),
        )]);
        accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
        assert!(has(&game, ilse, "shielded"));
        assert_eq!(slot(&game, ilse, 2), 1);
        return;
    }
    panic!("Shield was never offered");
}

/// Zane casts Magic Missile with a 1st-level slot, and Cora counters it with
/// one of 3rd level. Returns the game once Cora's Prompt is answered yes, and
/// whether Zane's Constitution save held.
fn counterspelled(seed: u64) -> (Game<MemoryStorage>, bool) {
    let defs = crypt_defs_with(COUNTER_PAIR, SEAT_COUNTER_PAIR, "counterspell");
    let mut game = Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap();
    let (zane, goblin) = (id(&game, "zane"), id(&game, "goblin_1"));
    stand(&mut game, goblin, 6, 5);
    let mut given = offer(&game, zane, "magic_missile", "Magic Missile");
    given.insert("level".to_string(), Input::of(&Value::whole(1)));
    let dart = Input::Entity(goblin);
    given.insert(
        "darts".to_string(),
        Input::List(vec![dart.clone(), dart.clone(), dart]),
    );
    let outcome = game
        .submit_as(Some(zane), "magic_missile", &given, Answerer::Player)
        .unwrap();
    let prompt = game
        .prompt()
        .unwrap_or_else(|| panic!("Cora is asked: {outcome:?} {:?}", said(&game)));
    let question = game.render(&prompt.question);
    assert_eq!(question, "Cast Counterspell on Zane's Magic Missile?");
    let chose = Inputs::from([("level".to_string(), Input::of(&Value::whole(3)))]);
    accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
    let held = last_roll(&game, "con_save").succeeded.unwrap();
    (game, held)
}

/// Counterspell (SRD 5.2.1): the creature "makes a Constitution saving
/// throw. On a failed save, the spell dissipates with no effect, and the
/// action ... used to cast it is wasted. If that spell was cast with a spell
/// slot, the slot isn't expended." Cora's own slot and Reaction are spent.
#[test]
fn counterspell_stops_a_spell_on_a_failed_save_and_keeps_its_slot() {
    for seed in 1..=200 {
        let (game, held) = counterspelled(seed);
        if held {
            continue;
        }
        let (cora, zane, goblin) = (id(&game, "cora"), id(&game, "zane"), id(&game, "goblin_1"));
        // The spell did nothing
        assert_eq!(number(&game, goblin, "HP"), number(&game, goblin, "HP_MAX"));
        // Zane's slot is back, his action is not, and the slot spell of the
        // turn is not used up
        assert_eq!(slot(&game, zane, 1), 4);
        assert_eq!(number(&game, zane, "ACTIONS"), 0);
        assert_eq!(number(&game, zane, "SLOT_SPELL_LEFT"), 1);
        // Cora spent her Reaction and a 3rd-level slot
        assert_eq!(number(&game, cora, "REACTIONS"), 0);
        assert_eq!(slot(&game, cora, 3), 1);
        let said = said(&game);
        assert!(
            said.iter()
                .any(|l| l.contains("The spell dissipates with no effect")),
            "{said:?}"
        );
        assert!(
            !said.iter().any(|l| l.contains("glowing darts")),
            "{said:?}"
        );
        return;
    }
    panic!("Zane always held the save");
}

#[test]
fn counterspell_save_held_lets_the_spell_go_off_and_the_slot_is_spent() {
    for seed in 1..=200 {
        let (game, held) = counterspelled(seed);
        if !held {
            continue;
        }
        let (cora, zane, goblin) = (id(&game, "cora"), id(&game, "zane"), id(&game, "goblin_1"));
        assert!(number(&game, goblin, "HP") < number(&game, goblin, "HP_MAX"));
        assert_eq!(slot(&game, zane, 1), 3);
        assert_eq!(number(&game, zane, "SLOT_SPELL_LEFT"), 0);
        // Cora's slot is spent all the same
        assert_eq!(slot(&game, cora, 3), 1);
        assert_eq!(number(&game, cora, "REACTIONS"), 0);
        return;
    }
    panic!("Zane never held the save");
}

/// A mage's Protective Magic (SRD 5.2.1) casts Counterspell at a spell a
/// foe casts, taken by the rules, with the stat block's DC 14 and a use of
/// the power, which has three a day.
#[test]
fn a_mages_protective_magic_counters_a_spell_by_the_rules() {
    let more = format!(
        "{COUNTER_PAIR}\nentity \"mage_1\" {{\n  definition = mage\n  location   = crypt\n  at         = point(8, 4)\n}}\n"
    );
    for seed in 1..=200 {
        let defs = crypt_defs_with(&more, SEAT_COUNTER_PAIR, "mage_counter");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (zane, goblin, mage) = (
            id(&game, "zane"),
            id(&game, "goblin_1"),
            id(&game, "mage_1"),
        );
        stand(&mut game, goblin, 6, 5);
        let mut given = offer(&game, zane, "magic_missile", "Magic Missile");
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        let dart = Input::Entity(goblin);
        given.insert(
            "darts".to_string(),
            Input::List(vec![dart.clone(), dart.clone(), dart]),
        );
        take(&mut game, zane, "magic_missile", given);
        // Cora is asked first, as she knows it too, and says no, and again
        // to the mage's Counterspell, a spell she may counter in turn
        while game.prompt().is_some() {
            game.answer(false, Answerer::Player).unwrap();
        }
        assert_eq!(number(&game, mage, "REACTIONS"), 0);
        let rolled = last_roll(&game, "con_save");
        assert!(
            said(&game)
                .iter()
                .any(|l| l.contains("Mage casts Counterspell at Zane's Magic Missile"))
        );
        if rolled.succeeded.unwrap() {
            continue;
        }
        assert_eq!(slot(&game, zane, 1), 4);
        assert_eq!(number(&game, goblin, "HP"), number(&game, goblin, "HP_MAX"));
        return;
    }
    panic!("Zane always held the save");
}

/// A spell a monster casts which the rules leave to the GM (`monster_cast`)
/// announces its start as a character's does, so Counterspell answers it
/// (SRD 5.2.1, Counterspell: "a creature ... casting a spell"). The cultist
/// fanatic's Spiritual Weapon is cast by a power of its own, not its
/// Spellcasting. It was the GM's to apply when this was written and is played
/// now (a point is chosen), and the question is the same for a spell played
/// and one left to the GM. A failed save leaves it with no effect: nothing
/// said and no concentration started, and its Bonus Action wasted.
#[test]
fn counterspell_stops_a_spell_a_monster_casts_by_hand() {
    let more = format!(
        "{COUNTER_PAIR}\nentity \"fanatic\" {{\n  definition = cultist_fanatic\n  location   = crypt\n  at         = point(8, 4)\n}}\n"
    );
    for seed in 1..=200 {
        let defs = crypt_defs_with(&more, SEAT_COUNTER_PAIR, "monster_cast_countered");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (cora, fanatic) = (id(&game, "cora"), id(&game, "fanatic"));
        let action = "cultist_fanatic_spiritual_weapon_spiritual_weapon";
        let mut given = offer(&game, fanatic, action, "Cast Spiritual Weapon");
        // Played now, so it is cast at a point of the fanatic's choosing
        given.insert(
            "there".to_string(),
            Input::Point {
                point: Point::whole(7, 4).unwrap(),
                version: None,
            },
        );
        let outcome = game
            .submit_as(Some(fanatic), action, &given, Answerer::Gm)
            .unwrap();
        let prompt = game
            .prompt()
            .unwrap_or_else(|| panic!("Cora is asked: {outcome:?} {:?}", said(&game)));
        assert_eq!(
            game.render(&prompt.question),
            "Cast Counterspell on Cultist Fanatic's Spiritual Weapon?"
        );
        let chose = Inputs::from([("level".to_string(), Input::of(&Value::whole(3)))]);
        accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
        assert_eq!(slot(&game, cora, 3), 1);
        if last_roll(&game, "con_save").succeeded.unwrap() {
            continue;
        }
        let said = said(&game);
        assert!(
            said.iter()
                .any(|l| l.contains("The spell dissipates with no effect")),
            "{said:?}"
        );
        assert!(
            !said.iter().any(|l| l.contains("casts Spiritual Weapon")),
            "{said:?}"
        );
        assert!(!has(&game, fanatic, "concentrating_on_spell"));
        assert_eq!(number(&game, fanatic, "BONUS_ACTIONS"), 0);
        return;
    }
    panic!("the fanatic always held the save");
}

/// A spell cast as a reaction announces as a spell cast by an action does,
/// so Counterspell answers it (SRD 5.2.1: "a creature ... casting a
/// spell"): Zane's Shield, against a goblin's hit. Countered, it "dissipates
/// with no effect, and the ... Reaction used to cast it is wasted", and "the
/// slot isn't expended".
#[test]
fn counterspell_answers_a_shield_cast_as_a_reaction() {
    let pair = COUNTER_PAIR.replacen(SHIELD_PAIR.0, SHIELD_PAIR.1, 1);
    for seed in 1..=300 {
        let defs = crypt_defs_with(&pair, SEAT_COUNTER_PAIR, "counter_shield");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (cora, zane, goblin) = (id(&game, "cora"), id(&game, "zane"), id(&game, "goblin_1"));
        stand(&mut game, goblin, 6, 5);
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.label.starts_with("Attack Zane"))
            .unwrap()
            .inputs;
        game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        match game.prompt() {
            Some(p) if game.render(&p.question).starts_with("Cast Shield") => {}
            _ => continue,
        }
        let one = Inputs::from([("level".to_string(), Input::of(&Value::whole(1)))]);
        game.answer_with(true, &one, Answerer::Player).unwrap();
        let prompt = game
            .prompt()
            .unwrap_or_else(|| panic!("Cora is asked: {:?}", said(&game)));
        assert_eq!(
            game.render(&prompt.question),
            "Cast Counterspell on Zane's Shield?"
        );
        let three = Inputs::from([("level".to_string(), Input::of(&Value::whole(3)))]);
        accepted(game.answer_with(true, &three, Answerer::Player).unwrap());
        assert_eq!(slot(&game, cora, 3), 1);
        assert_eq!(number(&game, zane, "REACTIONS"), 0);
        if last_roll(&game, "con_save").succeeded.unwrap() {
            assert!(has(&game, zane, "shielded"));
            assert_eq!(slot(&game, zane, 1), 3);
            continue;
        }
        assert!(!has(&game, zane, "shielded"));
        assert_eq!(slot(&game, zane, 1), 4, "the slot isn't expended");
        assert!(
            !said(&game).iter().any(|l| l.contains("shimmering barrier")),
            "{:?}",
            said(&game)
        );
        return;
    }
    panic!("never countered a Shield");
}

/// Counterspell keeps a slot alone (SRD 5.2.1: "If that spell was cast with a
/// spell slot, the slot isn't expended"). Ilse's Detect Magic, cast without
/// a slot as her lineage lets her once a Long Rest, is countered, and that
/// use is spent all the same.
#[test]
fn a_spell_cast_without_a_slot_and_countered_spends_its_use() {
    for seed in 1..=200 {
        let defs = crypt_defs_with(COUNTER_PAIR, SEAT_COUNTER_PAIR, "counter_free");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let ilse = id(&game, "ilse");
        stand(&mut game, ilse, 6, 5);
        let used = |game: &Game<MemoryStorage>| match game.attribute(ilse, "INITIATE_USED").unwrap()
        {
            Value::List(items) => items.len(),
            other => panic!("{other:?}"),
        };
        let before = used(&game);
        let free = game
            .actions_for(ilse)
            .into_iter()
            .find(|o| o.action == "detect_magic" && o.label.contains("with no slot"));
        let mut given = match free {
            Some(o) => o.inputs,
            None => panic!("{:?}", labels(&game, ilse, "detect_magic")),
        };
        given.insert("level".to_string(), Input::of(&Value::whole(0)));
        let outcome = game
            .submit_as(Some(ilse), "detect_magic", &given, Answerer::Player)
            .unwrap();
        let prompt = game
            .prompt()
            .unwrap_or_else(|| panic!("Cora is asked: {outcome:?} {:?}", said(&game)));
        assert_eq!(
            game.render(&prompt.question),
            "Cast Counterspell on Ilse's Detect Magic?"
        );
        let three = Inputs::from([("level".to_string(), Input::of(&Value::whole(3)))]);
        accepted(game.answer_with(true, &three, Answerer::Player).unwrap());
        if last_roll(&game, "con_save").succeeded.unwrap() {
            continue;
        }
        assert!(!has(&game, ilse, "detecting_magic"));
        assert_eq!(used(&game), before + 1, "the use is spent");
        return;
    }
    panic!("Ilse always held the save");
}

/// Counterspell's one component is Somatic (SRD 5.2.1, "Components: S"),
/// which needs a hand: Cora, a greatsword in both hands, is not asked.
#[test]
fn counterspell_needs_a_free_hand() {
    let defs = crypt_defs_with(COUNTER_PAIR, SEAT_COUNTER_PAIR, "counter_hands");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let (cora, zane, goblin) = (id(&game, "cora"), id(&game, "zane"), id(&game, "goblin_1"));
    hold(&mut game, cora, "greatsword", "main_hand");
    stand(&mut game, goblin, 6, 6);
    let mut given = offer(&game, zane, "magic_missile", "Magic Missile");
    given.insert("level".to_string(), Input::of(&Value::whole(1)));
    let dart = Input::Entity(goblin);
    given.insert(
        "darts".to_string(),
        Input::List(vec![dart.clone(), dart.clone(), dart]),
    );
    accepted(take(&mut game, zane, "magic_missile", given));
    assert_eq!(slot(&game, cora, 3), 2, "not asked");
}

/// A reaction which is a spell follows Beast Spells (SRD 5.2.1, Druid, level
/// 18) as any spell does: Cora, in a wolf's shape, is asked for Counterspell
/// with it, and not without.
#[test]
fn counterspell_in_wild_shape_needs_beast_spells() {
    for (level, asked) in [(17, false), (18, true)] {
        let defs = crypt_defs_with(COUNTER_PAIR, SEAT_COUNTER_PAIR, "counter_beast");
        let mut game =
            Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1)
                .unwrap();
        let (cora, zane, goblin) = (id(&game, "cora"), id(&game, "zane"), id(&game, "goblin_1"));
        take_class(&mut game, cora, "druid", level);
        let wolf = offer(&game, cora, "wild_shape", "Wild Shape into Wolf");
        accepted(take(&mut game, cora, "wild_shape", wolf));
        pass_time(&mut game);
        assert!(has(&game, cora, "wild_shaped"));
        stand(&mut game, goblin, 6, 5);
        let mut given = offer(&game, zane, "magic_missile", "Magic Missile");
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        let dart = Input::Entity(goblin);
        given.insert(
            "darts".to_string(),
            Input::List(vec![dart.clone(), dart.clone(), dart]),
        );
        take(&mut game, zane, "magic_missile", given);
        assert_eq!(game.prompt().is_some(), asked, "level {level}");
    }
}

/// Subtle Spell (SRD 5.2.1): "you can spend 1 Sorcery Point to cast it
/// without any Verbal, Somatic, or Material components", and Counterspell
/// answers "a creature ... casting a spell with Verbal, Somatic, or Material
/// components": Cora is asked of Sable's Fire Bolt, and not of a subtle one,
/// nor of a subtle Shocking Grasp, which asks for a slot and then whom.
#[test]
fn counterspell_cannot_answer_a_subtle_spell() {
    let sorcerer = SORCERER.replacen("[fire_bolt, ", "[fire_bolt, shocking_grasp, ", 1);
    let more = format!("{sorcerer}{COUNTER_PAIR}");
    let seats = (
        SEAT_SABLE.0,
        "players            = [brannoc, wren, ilse, tamsin, novice, sable, cora, zane]",
    );
    let defs = crypt_defs_with(&more, seats, "counter_subtle");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let sable = id(&game, "sable");
    stand(&mut game, sable, 5, 3);
    let bolt = changed(&game, sable, "subtle_spell", "Fire Bolt at Goblin");
    let mut outcome = take(&mut game, sable, "fire_bolt", bolt);
    // Only Seeking Spell, on a miss, is asked
    while let Outcome::Waiting { question } = &outcome {
        assert!(question.starts_with("Waiting for Sable"), "{question}");
        outcome = game.answer(false, Answerer::Player).unwrap();
    }
    assert!(game.event_log().join("\n").contains("Subtle Spell"));
    set_level(&mut game, sable, "ACTIONS", 1);
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 6, 3);
    let mut grasp = changed(&game, sable, "subtle_spell", "Shocking Grasp");
    grasp.insert("level".to_string(), Input::of(&Value::whole(0)));
    grasp.insert("target".to_string(), Input::Entity(goblin));
    let mut outcome = take(&mut game, sable, "cast_shocking_grasp", grasp);
    while let Outcome::Waiting { question } = &outcome {
        assert!(question.starts_with("Waiting for Sable"), "{question}");
        outcome = game.answer(false, Answerer::Player).unwrap();
    }
    accepted(outcome);
    set_level(&mut game, sable, "ACTIONS", 1);
    let bolt = offer(&game, sable, "fire_bolt", "Fire Bolt at Goblin");
    let outcome = take(&mut game, sable, "fire_bolt", bolt);
    assert_eq!(
        outcome,
        Outcome::Waiting {
            question: "Waiting for Cora: Cast Counterspell on Sable's Fire Bolt?".to_string()
        }
    );
    let mut outcome = game.answer(false, Answerer::Player).unwrap();
    while let Outcome::Waiting { .. } = &outcome {
        outcome = game.answer(false, Answerer::Player).unwrap();
    }
    set_level(&mut game, sable, "ACTIONS", 1);
    // The bolt may have killed the goblin
    set_level(&mut game, goblin, "HP", 7);
    let mut grasp = offer(&game, sable, "cast_shocking_grasp", "Shocking Grasp");
    grasp.insert("level".to_string(), Input::of(&Value::whole(0)));
    grasp.insert("target".to_string(), Input::Entity(goblin));
    assert_eq!(
        take(&mut game, sable, "cast_shocking_grasp", grasp),
        Outcome::Waiting {
            question: "Waiting for Cora: Cast Counterspell on Sable's Shocking Grasp?".to_string()
        }
    );
}

/// A monster's casting "requiring no spell components" (SRD 5.2.1, Monsters:
/// Spellcasting; a couatl's) has no Verbal, Somatic or Material component
/// for Counterspell to see, so Cora is not asked of its Detect Magic, as she
/// is of a cultist fanatic's Spiritual Weapon.
#[test]
fn counterspell_cannot_answer_a_casting_requiring_no_spell_components() {
    let more = format!(
        "{COUNTER_PAIR}\nentity \"couatl_1\" {{\n  definition = couatl\n  location   = crypt\n  at         = point(8, 4)\n}}\n"
    );
    let defs = crypt_defs_with(&more, SEAT_COUNTER_PAIR, "counter_no_components");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let couatl = id(&game, "couatl_1");
    let action = "couatl_spellcasting_detect_magic";
    let given = offer(&game, couatl, action, "Cast Detect Magic");
    let outcome = game
        .submit_as(Some(couatl), action, &given, Answerer::Gm)
        .unwrap();
    accepted(outcome);
    assert!(game.prompt().is_none(), "nobody is asked");
    assert!(
        game.event_log().join("\n").contains("casts Detect Magic"),
        "{:?}",
        game.event_log()
    );
}

/// A monster's recharge "requiring no spell components" (SRD 5.2.1: the stone
/// golem's Slow, the vampire's Charm, the ice devil's Ice Wall) is marked
/// `NO_COMPONENTS` as its Spellcasting is, so Counterspell and Slow's gestures
/// see no components in it, and one not so worded is not marked.
#[test]
fn a_recharge_requiring_no_spell_components_is_marked_so() {
    let text =
        std::fs::read_to_string(private("systems/fifth/monsters/monster_recharges.csv")).unwrap();
    let mut marked = Vec::new();
    for line in text.lines().skip(1) {
        let id = line.split(',').next().unwrap();
        let says = line.contains("requiring no spell components");
        assert_eq!(says, line.ends_with(",true"), "{id}");
        if says {
            marked.push(id.to_string());
        }
    }
    assert_eq!(
        marked,
        ["ice_devil_ice_wall", "stone_golem_slow", "vampire_charm"]
    );
}

/// Shocking Grasp (SRD 5.2.1): "On a hit, the target ... can't make
/// Opportunity Attacks until the start of its next turn." Sable walks away
/// from the goblin she hits, and not from the one she misses.
#[test]
fn shocking_grasp_stops_an_opportunity_attack_on_a_hit() {
    let sorcerer = SORCERER.replacen("[fire_bolt, ", "[fire_bolt, shocking_grasp, ", 1);
    let defs = crypt_defs_with(&sorcerer, SEAT_SABLE, "shocking_grasp");
    let (mut hits, mut misses) = (0, 0);
    for seed in 1..=20 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (sable, goblin) = (id(&game, "sable"), id(&game, "goblin_1"));
        set_level(&mut game, goblin, "HP_MAX", 60);
        set_level(&mut game, goblin, "HP", 60);
        stand(&mut game, goblin, 6, 3);
        stand(&mut game, sable, 5, 3);
        accepted(game.set_encounter(true, Some(vec![sable, goblin])).unwrap());
        accepted(game.turn_now(sable).unwrap());
        let mut grasp = offer(&game, sable, "cast_shocking_grasp", "Shocking Grasp");
        grasp.insert("level".to_string(), Input::of(&Value::whole(0)));
        grasp.insert("target".to_string(), Input::Entity(goblin));
        let mut outcome = take(&mut game, sable, "cast_shocking_grasp", grasp);
        // Seeking Spell, on a miss
        while let Outcome::Waiting { .. } = &outcome {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        let hit = number(&game, goblin, "HP") < 60;
        assert_eq!(has(&game, goblin, "addled"), hit, "seed {seed}");

        let route = Input::Path {
            path: vec![Point::whole(4, 3).unwrap(), Point::whole(3, 3).unwrap()],
            version: None,
        };
        let given = Inputs::from([("route".to_string(), route)]);
        take(&mut game, sable, "walk", given);
        let struck = game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::Reaction { reaction, yes: true, .. } if reaction == "opportunity_attack")
        });
        assert_eq!(struck, !hit, "seed {seed}");
        if hit {
            hits += 1;
            game.end_turn(Some(sable), Answerer::Gm).unwrap();
            assert_eq!(game.turn_of(), [goblin]);
            assert!(!has(&game, goblin, "addled"), "its next turn has started");
        } else {
            misses += 1;
        }
    }
    assert!(hits > 0 && misses > 0, "{hits} hits, {misses} misses");
}
