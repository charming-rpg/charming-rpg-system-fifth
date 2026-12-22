//! Spells cast in the temple.

use super::*;

/// Preserve Life is a feature of Tamsin's sheet from 3rd level, listed
/// with no one Bloodied, and is offered as an action, with a use of Channel
/// Divinity, once a creature within 30 feet is Bloodied (see
/// `preserve_life_is_offered_only_when_it_can_heal` in fifth_play.rs).
#[test]
fn tamsins_preserve_life_is_listed_and_offered_when_someone_is_bloodied() {
    let mut game = temple();
    let [tamsin, brannoc] = ["tamsin", "brannoc"].map(|k| id(&game, k));
    stand(&mut game, tamsin, 22, 33);
    stand(&mut game, brannoc, 23, 33);
    assert!(labels(&game, tamsin, "preserve_life").is_empty());
    let low = Edit::Set {
        entity: brannoc,
        attribute: "HP".into(),
        value: Value::whole(1),
    };
    game.edit(low, None).unwrap();
    let offered = labels(&game, tamsin, "preserve_life");
    assert_eq!(offered.len(), 1, "{offered:?}");
}

/// Where a player chooses whom to heal, each target says how hurt it is
/// (B 35 of 2026-12-13): a character's hit points, as the party sees them
/// on its card, and nothing for a monster unless it is Bloodied, as a
/// player sees its hit points only so (SRD 5.2.1, Bloodied).
#[test]
fn healing_words_targets_say_how_hurt_each_is() {
    let mut game = temple();
    let [tamsin, brannoc, wren] = ["tamsin", "brannoc", "wren"].map(|k| id(&game, k));
    for (who, x) in [(tamsin, 22), (brannoc, 23), (wren, 24)] {
        stand(&mut game, who, x, 33);
    }
    let low = Edit::Set {
        entity: brannoc,
        attribute: "HP".into(),
        value: Value::whole(19),
    };
    game.edit(low, None).unwrap();
    let max = number(&game, brannoc, "HP_MAX");
    let notes: Vec<(String, Option<String>)> = game
        .actions_for(tamsin)
        .into_iter()
        .filter(|o| o.action == "healing_word")
        .map(|o| (o.label, o.note))
        .collect();
    let note = |name: &str| {
        notes
            .iter()
            .find(|(l, _)| l.contains(&format!("on {name}")))
            .and_then(|(_, n)| n.clone())
    };
    assert_eq!(
        note("Brannoc").as_deref(),
        Some(format!("19 of {max} hit points").as_str()),
        "{notes:?}"
    );
    let wren_max = number(&game, wren, "HP_MAX");
    assert_eq!(
        note("Wren").as_deref(),
        Some(format!("{wren_max} of {wren_max} hit points").as_str()),
        "{notes:?}"
    );
}

/// "You can cast it once without a spell slot, and you regain the ability to
/// cast it in that way when you finish a Long Rest. You can also cast the
/// spell using any spell slots you have" (SRD 5.2.1, Magic Initiate):
/// Tamsin's Command is offered with no slot and with one, the free cast
/// spends no slot and is not offered again, and a Long Rest gives it back.
#[test]
fn magic_initiates_spell_is_cast_once_without_a_slot() {
    let mut game = temple();
    let tamsin = id(&game, "tamsin");
    let hssik = id(&game, "marsh_kin_1");
    stand(&mut game, tamsin, 22, 28);
    let command = |game: &Game<MemoryStorage>| -> Vec<String> {
        labels(game, tamsin, "command")
            .into_iter()
            .filter(|l| l.starts_with("Command"))
            .collect()
    };
    let offered = command(&game);
    assert!(
        offered.iter().any(|l| l.contains("with no slot")),
        "{offered:?}"
    );
    assert!(
        offered.iter().any(|l| !l.contains("with no slot")),
        "slots too: {offered:?}"
    );
    let slots = slot(&game, tamsin, 1);
    let mut free = offer(&game, tamsin, "command", "Command with no slot");
    free.insert(
        "targets".to_string(),
        Input::List(vec![Input::Entity(hssik)]),
    );
    free.insert("word".to_string(), Input::of(&Value::String("halt".into())));
    accepted(take(&mut game, tamsin, "command", free));
    assert_eq!(slot(&game, tamsin, 1), slots, "no slot spent");
    let offered = command(&game);
    assert!(
        offered.iter().all(|l| !l.contains("with no slot")),
        "spent: {offered:?}"
    );
    // Casting with a slot is still offered, and spends one
    assert!(!offered.is_empty(), "{offered:?}");
    // Not given back by a Short Rest, but by a Long one
    accepted(
        game.run_command("short_rest", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert!(command(&game).iter().all(|l| !l.contains("with no slot")));
    accepted(
        game.run_command("long_rest", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert!(command(&game).iter().any(|l| l.contains("with no slot")));
    // Bless is cast with slots only: she has it from her class, not the feat
    assert!(
        labels(&game, tamsin, "bless")
            .iter()
            .all(|l| !l.contains("with no slot")),
        "{:?}",
        labels(&game, tamsin, "bless")
    );
}

/// "You can cast it once without a spell slot, and you regain the ability
/// to cast it in that way when you finish a Long Rest. You can also cast
/// the spell using any spell slots you have of the appropriate level" (SRD
/// 5.2.1, Elven Lineage): Ilse, a high elf wizard, has Detect Magic from her
/// lineage at 3rd level and in her spellbook, prepared, as AGENTS.md says.
/// Each is cast its own way: the lineage's with no slot, once, with
/// Intelligence she chose for it, or with a slot; the spellbook's with slots
/// only, and casting one does not spend the other.
#[test]
fn a_high_elfs_detect_magic_from_two_sources_is_cast_each_its_own_way() {
    let mut game = temple();
    let ilse = id(&game, "ilse");
    let detect = |game: &Game<MemoryStorage>| -> Vec<String> {
        labels(game, ilse, "detect_magic")
            .into_iter()
            .filter(|l| l.starts_with("Detect Magic"))
            .collect()
    };
    // The spellbook's copy casts with slots, as the lineage's would with the
    // same Intelligence, so the lineage's slot casts are left out: it keeps
    // its cast with no slot, once, and says how many are left
    let free_label = "Detect Magic with no slot (High elf, 1 left until a Long Rest)";
    assert_eq!(
        detect(&game),
        ["Detect Magic", "Detect Magic at 2nd level", free_label]
    );
    let slots = slot(&game, ilse, 1);
    let free = offer(&game, ilse, "detect_magic", "Detect Magic with no slot");
    accepted(take(&mut game, ilse, "detect_magic", free));
    assert_eq!(slot(&game, ilse, 1), slots, "no slot spent");
    assert_eq!(
        game.attribute(ilse, "INITIATE_USED").unwrap(),
        Value::List(vec![Value::String("High elf: Detect Magic".into())])
    );
    // The lineage's is spent, so it is offered no more: the spellbook's remain
    let left = detect(&game);
    assert_eq!(left.len(), 2, "{left:?}");
    assert!(left.iter().all(|l| !l.contains("no slot")), "{left:?}");
    accepted(
        game.run_command("long_rest", &[ilse], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert!(detect(&game).contains(&free_label.to_string()));
    // Misty Step, her 5th level spell, is not hers at 3rd level
    assert!(labels(&game, ilse, "misty_step").is_empty());
}

/// "When you reach character levels 3 and 5, you learn a higher-level
/// spell": a high elf's Misty Step comes at 5th level, not before, and is
/// cast once without a slot too; at 3rd it is not hers by lineage (SRD 5.2.1,
/// Elven Lineage). Lowering the level takes it away.
#[test]
fn a_high_elfs_misty_step_comes_at_fifth_level_and_is_cast_without_a_slot() {
    let mut game = temple();
    let ilse = id(&game, "ilse");
    let from_lineage = |game: &Game<MemoryStorage>| -> Vec<String> {
        labels(game, ilse, "misty_step")
            .into_iter()
            .filter(|l| l.contains("High elf"))
            .collect()
    };
    assert!(from_lineage(&game).is_empty(), "{:?}", from_lineage(&game));
    set_level(&mut game, ilse, "LEVEL", 5);
    let offered = from_lineage(&game);
    assert!(
        offered
            .iter()
            .any(|l| l.contains("1 left until a Long Rest")),
        "{offered:?}"
    );
    let free = offer(&game, ilse, "misty_step", "Misty Step");
    let slots = slot(&game, ilse, 2);
    // A point she can reach: the first of those near her which is open
    let mut cast = None;
    for (x, y) in [(23, 35), (19, 35), (21, 33), (21, 37), (22, 36)] {
        let mut given = free.clone();
        given.insert(
            "there".to_string(),
            Input::Point {
                point: Point::whole(x, y).unwrap(),
                version: None,
            },
        );
        if let Outcome::Accepted { .. } = take(&mut game, ilse, "misty_step", given) {
            cast = Some((x, y));
            break;
        }
    }
    assert!(cast.is_some(), "no point to step to");
    assert_eq!(slot(&game, ilse, 2), slots, "no slot spent");
    assert!(
        from_lineage(&game)
            .iter()
            .all(|l| !l.contains("with no slot"))
    );
    set_level(&mut game, ilse, "LEVEL", 3);
    assert!(from_lineage(&game).is_empty());
}

/// "You can cast it without a spell slot a number of times equal to your
/// Proficiency Bonus, and you regain all expended uses when you finish a
/// Long Rest" (SRD 5.2.1, Gnomish Lineage): a forest gnome's Speak with
/// Animals, from 1st level, twice at Wren's 3rd, then with a slot only.
#[test]
fn a_forest_gnomes_speak_with_animals_is_cast_as_often_as_the_proficiency_bonus() {
    let mut game = temple();
    let wren = id(&game, "wren");
    let made = Edit::Create {
        description: None,
        key: None,
        name: "Forest gnome".into(),
        entity_type: None,
        definition: Some("forest_gnome".into()),
        location: Some(wren),
        holder: Some("lineage".into()),
        values: BTreeMap::new(),
    };
    accepted(game.edit(made, None).unwrap());
    let prof = number(&game, wren, "PROF");
    assert_eq!(prof, 2);
    let speak = |game: &Game<MemoryStorage>| -> Vec<String> {
        labels(game, wren, "cast_speak_with_animals")
    };
    for _ in 0..prof {
        let offered = speak(&game);
        assert!(
            offered.iter().any(|l| l.contains("with no slot")),
            "{offered:?}"
        );
        let free = offer(
            &game,
            wren,
            "cast_speak_with_animals",
            "Cast Speak with Animals with no slot",
        );
        accepted(take(&mut game, wren, "cast_speak_with_animals", free));
        pass_time(&mut game);
    }
    assert!(
        speak(&game).iter().all(|l| !l.contains("with no slot")),
        "{:?}",
        speak(&game)
    );
    accepted(
        game.run_command("long_rest", &[wren], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert!(speak(&game).iter().any(|l| l.contains("with no slot")));
}

/// A spell attack's critical hit is called one, as a weapon's is: across
/// seeds, Ilse's Fire Bolt which rolls a 20 says "A critical hit!", and
/// shows its d20 in the Log.
#[test]
fn a_spell_attacks_critical_hit_is_called_one() {
    for seed in 1..=60 {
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
        let ilse = id(&game, "ilse");
        stand(&mut game, ilse, 21, 27);
        let bolt = offer(&game, ilse, "fire_bolt", "Fire Bolt at Hssik");
        accepted(take(&mut game, ilse, "fire_bolt", bolt));
        let log = game.event_log();
        assert!(
            log.iter().any(|l| l.starts_with("Ilse rolls 1d20: ")),
            "{log:?}"
        );
        if let Some(roll) = game.timeline().unwrap().iter().find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "attack") => {
                Some(record.natural)
            }
            _ => None,
        }) && roll == charming_rpg_dsl::decimal::Decimal::from_int(20).unwrap()
        {
            assert!(
                log.iter().any(|l| l.ends_with("A critical hit!")),
                "{log:?}"
            );
            return;
        }
    }
    panic!("no 20 in sixty seeds");
}

/// Ovin's Spellcasting is the priest's stat block (SRD 5.2.1, Monsters):
/// Light and Thaumaturgy At Will, Spirit Guardians once a day, by Wisdom
/// against the DC of 13, with no slot. Each is offered to the GM as a spell
/// to cast, not as the stat block's text, and Spirit Guardians is spent
/// after one cast, though Light is not.
#[test]
fn ovin_casts_his_spells_at_will_and_once_a_day() {
    let mut game = temple();
    let ovin = id(&game, "ovin");
    let casts = |game: &Game<MemoryStorage>| -> Vec<(String, Option<String>)> {
        game.actions_for(ovin)
            .into_iter()
            .filter(|o| o.action.starts_with("priest_spellcasting_"))
            .map(|o| (o.label, o.unavailable))
            .collect()
    };
    let offered = casts(&game);
    let said: Vec<&str> = offered.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(
        said,
        [
            "Cast Light (DC 13, At Will)",
            "Cast Thaumaturgy (DC 13, At Will)",
            "Cast Spirit Guardians (DC 13, 1/Day)"
        ]
    );
    // Divine Aid is a bonus action, three times a day among its spells
    let aid: Vec<String> = game
        .actions_for(ovin)
        .into_iter()
        .filter(|o| o.action.starts_with("priest_divine_aid_"))
        .map(|o| o.label)
        .collect();
    assert!(
        aid.contains(
            &"Cast Bless (DC 13, bonus action, 3/Day) from Divine Aid, one pool".to_string()
        ),
        "{aid:?}"
    );
    // The stat block's text is not offered as well
    assert!(
        labels(&game, ovin, "priest_spellcasting").is_empty(),
        "the text is offered as well"
    );
    // Each spell once, though Healing Word is listed for each of its side,
    // and Lesser Restoration while one beside him has a condition it ends
    // (Dispel Magic is offered only while a creature in sight has a spell on
    // it which says its level, so it is not among them here)
    start(&mut game, ovin, "poisoned");
    let spells: std::collections::BTreeSet<String> = game
        .actions_for(ovin)
        .into_iter()
        .filter(|o| o.action.starts_with("priest_divine_aid_"))
        .map(|o| o.action)
        .collect();
    assert_eq!(
        spells.len(),
        3,
        "Divine Aid: Bless, Healing Word, Lesser Restoration"
    );

    let light = offer(&game, ovin, "priest_spellcasting_light", "Cast Light");
    accepted(take(&mut game, ovin, "priest_spellcasting_light", light));
    let said = game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::Message { message } if game.render(message) == "Ovin Sallow casts Light, using Wisdom (spell save DC 13). What it does is for the GM to say.")
    });
    assert!(said, "no message saying Ovin cast Light");
    // The Action is spent, not Light
    let after = casts(&game);
    assert!(after.iter().all(|(_, u)| u.is_some()), "{after:?}");

    let edit = Edit::Set {
        entity: ovin,
        attribute: "ACTIONS".into(),
        value: Value::whole(1),
    };
    game.edit(edit, None).unwrap();
    let light = offer(&game, ovin, "priest_spellcasting_light", "Cast Light");
    accepted(take(&mut game, ovin, "priest_spellcasting_light", light));

    let edit = Edit::Set {
        entity: ovin,
        attribute: "ACTIONS".into(),
        value: Value::whole(1),
    };
    game.edit(edit, None).unwrap();
    let guardians = offer(
        &game,
        ovin,
        "priest_spellcasting_spirit_guardians",
        "Cast Spirit Guardians",
    );
    accepted(take(
        &mut game,
        ovin,
        "priest_spellcasting_spirit_guardians",
        guardians,
    ));
    let edit = Edit::Set {
        entity: ovin,
        attribute: "ACTIONS".into(),
        value: Value::whole(1),
    };
    game.edit(edit, None).unwrap();
    let spent: Vec<_> = casts(&game)
        .into_iter()
        .map(|(l, u)| (l.starts_with("Cast Spirit"), u))
        .collect();
    assert_eq!(
        spent,
        [
            (false, None),
            (false, None),
            (true, Some("Spirit Guardians has no uses left".to_string()))
        ]
    );
}

/// A spell a character has from two sources is offered once, not once for
/// each: Tamsin's Life Domain gives her Bless always prepared, so her own copy
/// went as she gained the level, and she prepared another in its place (SRD
/// 5.2.1, Cleric: "those spells don't count against the number of spells you
/// can prepare"). Her Bless is offered at 1st and 2nd level, with nothing said
/// of where it is from.
#[test]
fn a_spell_had_from_two_sources_is_offered_once() {
    let game = temple();
    let tamsin = id(&game, "tamsin");
    assert_eq!(
        labels(&game, tamsin, "bless"),
        ["Bless", "Bless at 2nd level (1 more target)"]
    );
    // Her own copy is not among her spells, and the two she prepared in
    // its place are
    let spells = abilities(&game, tamsin, "spell");
    let bless = spells.iter().filter(|(n, _)| n == "Bless").count();
    assert_eq!(bless, 1, "{spells:?}");
    assert!(spells.contains(&("Protection from Evil and Good".to_string(), true)));
    assert!(spells.contains(&("Detect Magic".to_string(), true)));
    // Six prepared by her table, and Command, Aid, Bless, Cure Wounds and
    // Lesser Restoration besides, which are always prepared
    assert_eq!(spells.iter().filter(|(_, r)| *r).count(), 11, "{spells:?}");
}

/// Ovin's Spirit Guardians and Bless, a priest's own, are played by the
/// rules in the temple, as the play-test of 2026-12-05 found them left to
/// the GM: Spirit Guardians needs no one chosen, as its spirits strike as
/// they are come among, and Bless asks whom, up to three, and blesses them.
#[test]
fn ovins_spirit_guardians_and_bless_are_played_in_the_temple() {
    let mut game = temple();
    let ovin = id(&game, "ovin");
    let cultist = id(&game, "cultist_1");
    // Neither is left to the GM, as "The GM applies it" options are
    let all: Vec<String> = game
        .actions_for(ovin)
        .into_iter()
        .map(|o| o.label)
        .collect();
    assert!(all.iter().all(|l| !l.contains("GM applies")), "{all:?}");
    let mut bless = offer(
        &game,
        ovin,
        "priest_divine_aid_bless",
        "Cast Bless (DC 13, bonus action, 3/Day)",
    );
    bless.insert(
        "who".to_string(),
        Input::List(vec![Input::Entity(ovin), Input::Entity(cultist)]),
    );
    accepted(take(&mut game, ovin, "priest_divine_aid_bless", bless));
    assert!(has(&game, ovin, "blessed") && has(&game, cultist, "blessed"));
    let guardians = offer(
        &game,
        ovin,
        "priest_spellcasting_spirit_guardians",
        "Cast Spirit Guardians (DC 13, 1/Day)",
    );
    assert!(
        guardians.is_empty() || !guardians.contains_key("targets"),
        "{guardians:?}"
    );
    accepted(take(
        &mut game,
        ovin,
        "priest_spellcasting_spirit_guardians",
        guardians,
    ));
    assert!(has(&game, ovin, "spirit_guardians"));
    assert_eq!(number(&game, ovin, "SPIRIT_DC"), 13);
}

/// What happens to Bless is said in the Log, which the table of 2026-12-20
/// found missing (a broken concentration, a Bless running out): SRD 5.2.1,
/// Bless, lasts up to 1 minute, concentration.
fn blessed_by_ovin(
    game: &mut charming_rpg_engine::Game<charming_rpg_engine::storage::MemoryStorage>,
) {
    let ovin = id(game, "ovin");
    let cultist = id(game, "cultist_1");
    let mut bless = offer(
        game,
        ovin,
        "priest_divine_aid_bless",
        "Cast Bless (DC 13, bonus action, 3/Day)",
    );
    bless.insert(
        "who".to_string(),
        Input::List(vec![Input::Entity(ovin), Input::Entity(cultist)]),
    );
    accepted(take(game, ovin, "priest_divine_aid_bless", bless));
}

#[test]
fn bless_ending_by_a_broken_concentration_or_by_time_is_said_in_the_log() {
    let mut game = temple();
    let ovin = id(&game, "ovin");
    blessed_by_ovin(&mut game);
    let stop = offer(&game, ovin, "end_sustain", "Stop Concentrating: Bless");
    accepted(take(&mut game, ovin, "end_sustain", stop));
    let said = game.event_log().join("\n");
    assert!(said.contains(": it is no longer kept up."), "{said}");
    let mut game = temple();
    blessed_by_ovin(&mut game);
    accepted(game.advance_time_sure(10).unwrap());
    let said = game.event_log().join("\n");
    assert!(
        said.contains("Blessed ends on Ovin Sallow and Cultist: it runs out."),
        "{said}"
    );
}

/// Tamsin's Command, from Magic Initiate (Cleric), asks whom and which word,
/// and the target saves with Wisdom against her DC of 13: on a failure the
/// word's status is on it, and the message says so, not "The GM applies it".
#[test]
fn tamsins_command_asks_whom_and_which_word_and_the_target_saves() {
    let mut game = temple();
    let tamsin = id(&game, "tamsin");
    let hssik = id(&game, "marsh_kin_1");
    let at = game.world().position(hssik).unwrap();
    stand(
        &mut game,
        tamsin,
        at.x.to_string().parse::<i64>().unwrap(),
        at.y.to_string().parse::<i64>().unwrap() + 2,
    );
    let mut command = offer(&game, tamsin, "command", "Command with no slot (DC 13)");
    command.insert("targets".into(), Input::List(vec![Input::Entity(hssik)]));
    command.insert(
        "word".into(),
        Input::Value {
            value: Value::String("halt".into()),
        },
    );
    accepted(take(&mut game, tamsin, "command", command));
    let said = log(&game);
    assert!(said.contains("Tamsin casts Command"), "{said}");
    // Hssik saved with Wisdom against 13, and the word is on it if it failed
    assert!(said.contains("against 13."), "{said}");
    assert_eq!(
        said.contains("Hssik fails"),
        has(&game, hssik, "commanded_halt"),
        "{said}"
    );
    assert!(!said.contains("GM applies"), "{said}");
}

/// Ilse's Shield is Magic Initiate's, cast once without a slot (SRD 5.2.1,
/// the feat): with no slot left the reaction is still asked, offers "No
/// slot", spends the feat's use, and is not offered again before a Long
/// Rest.
#[test]
fn shield_is_cast_free_from_magic_initiate_once() {
    for seed in 1..=300 {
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
        let (ilse, hssik) = (id(&game, "ilse"), id(&game, "marsh_kin_1"));
        let at = game.world().position(hssik).unwrap();
        let (x, y) = (
            at.x.to_string().parse::<i64>().unwrap(),
            at.y.to_string().parse::<i64>().unwrap(),
        );
        stand(&mut game, ilse, x, y + 1);
        let none = Edit::Set {
            entity: ilse,
            attribute: "SLOTS".into(),
            value: Value::List(vec![Value::whole(0); 9]),
        };
        game.edit(none, None).unwrap();
        let attacks = Edit::Set {
            entity: hssik,
            attribute: "ATTACKS_LEFT".into(),
            value: Value::whole(2),
        };
        game.edit(attacks, None).unwrap();
        let Some(bite) = game.actions_for(hssik).into_iter().find(|o| {
            o.action == "marsh_kin_bite" && o.inputs.get("target") == Some(&Input::Entity(ilse))
        }) else {
            panic!("{:?}", labels(&game, hssik, "marsh_kin_bite"));
        };
        game.submit_as(Some(hssik), "marsh_kin_bite", &bite.inputs, Answerer::Gm)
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
        assert_eq!(
            levels,
            ["No slot, from Magic Initiate (Wizard), with Intelligence"]
        );
        let chose = Inputs::from([(
            "level".to_string(),
            prompt.inputs[0].options[0].input.clone(),
        )]);
        accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
        assert!(has(&game, ilse, "shielded"));
        assert_eq!(slot(&game, ilse, 1), 0);
        // The feat's one use is spent, and a slot was not
        let Value::List(used) = game.attribute(ilse, "INITIATE_USED").unwrap() else {
            panic!("INITIATE_USED is not a list");
        };
        assert_eq!(used.len(), 1, "{used:?}");
        return;
    }
    panic!("Shield was never asked");
}

/// A spell needs a clear path to its target (SRD 5.2.1, Spellcasting). On a
/// map with fog, a seat is offered what any of its characters has found, so
/// with Brannoc beside Ovin, Fire Bolt listed him for Ilse, under the wall
/// across the nave, though Magic Missile's darts, which need a creature she
/// sees, could not go to him. Now both agree.
#[test]
fn a_spell_is_not_aimed_through_a_wall() {
    let mut game = temple();
    let (ilse, ovin, brannoc) = (id(&game, "ilse"), id(&game, "ovin"), id(&game, "brannoc"));
    put(&mut game, ovin, "temple", 8, 1);
    put(&mut game, brannoc, "temple", 8, 2);
    put(&mut game, ilse, "temple", 9, 9);
    let seen = |game: &Game<MemoryStorage>| {
        labels(game, ilse, "fire_bolt")
            .iter()
            .any(|l| l.contains("Ovin"))
    };
    let mut given = offer(&game, ilse, "magic_missile", "Magic Missile (level 1)");
    given.insert(
        "darts".to_string(),
        Input::List(vec![Input::Entity(ovin); 3]),
    );
    let dart_flies = matches!(
        take(&mut game, ilse, "magic_missile", given),
        Outcome::Accepted { .. }
    );
    assert_eq!(
        seen(&game),
        dart_flies,
        "Fire Bolt and Magic Missile differ"
    );
    assert!(!dart_flies, "Ilse cannot see through the wall");
}

/// Ritual Adept (SRD 5.2.1, Wizard): "You can cast any spell as a Ritual if
/// that spell has the Ritual tag and the spell is in your spellbook. You
/// needn't have the spell prepared." Ilse's book holds Comprehend Languages,
/// unprepared, and she is offered its ritual from the book: no slot, 10
/// minutes longer, the GM saying what it does. A cleric, who has no Ritual
/// Adept, is offered the ritual of no spell she does not have prepared.
#[test]
fn ritual_adept_offers_comprehend_languages_from_the_book() {
    let mut game = temple();
    let ilse = id(&game, "ilse");
    let slots = game.attribute(ilse, "SLOTS").unwrap();
    let listed = |game: &Game<MemoryStorage>, who: EntityId| -> Vec<(String, String)> {
        game.actions_for(who)
            .into_iter()
            .filter(|o| o.label.contains("Comprehend Languages") && o.label.contains("ritual"))
            .map(|o| (o.action, o.label))
            .collect()
    };
    let offered = listed(&game, ilse);
    assert_eq!(
        offered,
        [(
            "ritual_book_comprehend_languages".to_string(),
            "Cast Comprehend Languages (ritual, 10 minutes, from the spellbook)".to_string()
        )]
    );
    automatic(&mut game);
    let before = game.world().time.now;
    let given = offer(
        &game,
        ilse,
        "ritual_book_comprehend_languages",
        "Cast Comprehend Languages (ritual",
    );
    accepted(take(
        &mut game,
        ilse,
        "ritual_book_comprehend_languages",
        given,
    ));
    assert_eq!(game.world().time.now - before, 101);
    assert!(!has(&game, ilse, "performing_ritual"), "done as it ends");
    assert_eq!(
        game.attribute(ilse, "SLOTS").unwrap(),
        slots,
        "no slot spent"
    );
    assert!(
        game.event_log()
            .iter()
            .any(|l| l.contains("finishes the ritual")),
        "{:?}",
        game.event_log()
    );
    // Not in the book, not offered: Tamsin has no Ritual Adept
    let tamsin = id(&game, "tamsin");
    assert!(listed(&game, tamsin).is_empty());
    // Prepared, it is the usual ritual and the book's is left out
    let mut game = temple();
    let ilse = id(&game, "ilse");
    after_a_long_rest(&mut game, ilse);
    let away = offer(&game, ilse, "unprepare_spell", "Unprepare Sleep");
    accepted(take(&mut game, ilse, "unprepare_spell", away));
    let prepare = offer(&game, ilse, "prepare_spell", "Prepare Comprehend Languages");
    accepted(take(&mut game, ilse, "prepare_spell", prepare));
    assert_eq!(
        listed(&game, ilse),
        [(
            "ritual_comprehend_languages".to_string(),
            "Cast Comprehend Languages (ritual, 10 minutes)".to_string()
        )]
    );
}
