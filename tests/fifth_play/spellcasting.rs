//! Casting by the rules: slots, cantrips, rituals, metamagic, areas and the dice of a slot.

use super::*;
use charming_rpg_engine::timeline::RollRecord;

/// Sleep (SRD 5.2.1): a failed save leaves a foe drowsy and incapacitated;
/// as the round passes it saves again, and sleeps if it fails.
#[test]
fn sleep_takes_two_failed_saves() {
    let mut slept = false;
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let ilse = id(&game, "ilse");
        let goblin = id(&game, "goblin_1");
        let mut given = offer(&game, ilse, "sleep", "Sleep");
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        given.insert(
            "burst".to_string(),
            Input::Area {
                area: Point::whole(7, 3).unwrap(),
                shape: None,
                version: None,
            },
        );
        accepted(take(&mut game, ilse, "sleep", given));
        pass_time(&mut game);
        // Casting passes a round, so the second save is made already: a
        // goblin which failed both sleeps, and is incapacitated
        let saves = game
            .timeline().unwrap()
            .iter()
            .filter(|e| matches!(&e.kind, EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "wis_save")))
            .count();
        if has(&game, goblin, "asleep") {
            assert!(saves >= 2, "{saves} saves");
            // Asleep is the spell Sleep, cast at the 1st level
            assert_eq!(level_of(&game, goblin, "asleep"), Some(1));
            assert!(labels(&game, goblin, "attack").is_empty());
            slept = true;
            break;
        }
    }
    assert!(slept, "no goblin ever slept");
}

/// Confusion (SRD 5.2.1): "The Sphere's radius increases by 5 feet for each
/// spell slot level above 4." The area reads the slot chosen before it, so
/// what the map lights and the Sphere cast are as big as the slot says.
#[test]
fn confusions_sphere_grows_five_feet_for_each_slot_above_fourth() {
    let mut game = paladin("confusion, fireball", "spheres")(1);
    let brannoc = id(&game, "brannoc");
    let slots: Vec<Value> = [0, 0, 0, 2, 2, 2, 0, 0, 0].map(Value::whole).to_vec();
    let set = Edit::Set {
        entity: brannoc,
        attribute: "SLOTS".into(),
        value: Value::List(slots),
    };
    game.edit(set, None).unwrap();
    let at = Point::whole(7, 3).unwrap();
    // What a page sends with the slot: the spell it is for, and the slot
    let covered = |action: &str, label: &str| {
        let given = offer(&game, brannoc, action, label);
        let area = game
            .area_for(brannoc, action, at, Viewer::gm(Some(brannoc)), &given)
            .unwrap()
            .unwrap();
        assert_eq!(area.refused, None);
        area.cells.len()
    };
    let confusion = |label: &str| covered("cast_confusion", label);
    let (fourth, fifth, sixth) = (
        confusion("Confusion ("),
        confusion("Confusion at 5th"),
        confusion("Confusion at 6th"),
    );
    // A 10-, 15- and 20-foot radius: each covers more than the one before
    assert!(fourth < fifth && fifth < sixth, "{fourth} {fifth} {sixth}");
    // Spells which do not grow stay as they were at any slot
    let fireball = |label: &str| covered("cast_fireball", label);
    assert_eq!(fireball("Fireball at 4th"), fireball("Fireball at 6th"));
}

/// "Each creature in a 20-foot-radius Sphere" (SRD 5.2.1, Fireball) is its
/// caster too, who is asked first, and saves. Weird's are "of your choice",
/// Entangle's are "other than you", and a Cone starts from its caster: none
/// of those catches them.
#[test]
fn a_caster_in_their_own_fireball_saves_and_is_hurt() {
    let cast = |spell: &str, label: &str, at: (i64, i64)| {
        let action = &format!("cast_{spell}");
        let mut game = paladin(spell, "own_blast")(1);
        let brannoc = id(&game, "brannoc");
        let slots: Vec<Value> = [2, 0, 2, 0, 2, 0, 0, 0, 2].map(Value::whole).to_vec();
        let set = Edit::Set {
            entity: brannoc,
            attribute: "SLOTS".into(),
            value: Value::List(slots),
        };
        game.edit(set, None).unwrap();
        set_level(&mut game, brannoc, "HP_MAX", 200);
        set_level(&mut game, brannoc, "HP", 200);
        let mut given = offer(&game, brannoc, action, label);
        let point = Point::whole(at.0, at.1).unwrap();
        let ask = game
            .area_for(brannoc, action, point, Viewer::gm(Some(brannoc)), &given)
            .unwrap()
            .unwrap()
            .ask
            .unwrap_or_default();
        area_at(&mut given, at.0, at.1);
        accepted(take(&mut game, brannoc, action, given));
        let saved = game
            .event_log()
            .iter()
            .any(|m| m.starts_with("Brannoc") && m.contains(" against "));
        (
            ask.contains("Brannoc"),
            saved,
            number(&game, brannoc, "HP") < 200,
        )
    };
    assert_eq!(cast("fireball", "Fireball", (6, 3)), (true, true, true));
    let missed = (false, false, false);
    assert_eq!(cast("weird", "Weird", (6, 3)), missed);
    assert_eq!(cast("entangle", "Entangle", (6, 3)), missed);
    assert_eq!(cast("cone_of_cold", "Cone of Cold", (7, 3)), missed);
}

/// A cone's point of origin is not in it (SRD 5.2.1, Areas of Effect), so
/// the Burning Hands preview does not say it covers its caster; it does say
/// it covers the goblin in the cone.
#[test]
fn the_burning_hands_preview_does_not_cover_its_caster() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    let goblin = id(&game, "goblin_1");
    stand(&mut game, ilse, 4, 3);
    stand(&mut game, goblin, 5, 3);
    let given = offer(&game, ilse, "burning_hands", "Burning Hands");
    let model = game
        .area_for(
            ilse,
            "burning_hands",
            Point::whole(5, 3).unwrap(),
            charming_rpg_engine::Viewer::gm(Some(ilse)),
            &given,
        )
        .unwrap()
        .unwrap();
    let covered: Vec<_> = model.entities.iter().map(|e| e.id).collect();
    assert!(covered.contains(&goblin), "{covered:?}");
    assert!(!covered.contains(&ilse), "{covered:?}");
}

/// Shatter, from spell_save_areas.csv, by its own action: a 2nd-level slot spent, each
/// creature in the burst saves with Constitution, and takes 3d8 thunder
/// damage, or half on a success.
#[test]
fn shatter_is_cast_by_its_row_of_the_area_pattern() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    let goblin = id(&game, "goblin_1");
    swap_prepared(&mut game, ilse, "Burning Hands", "Shatter");
    let hp = number(&game, goblin, "HP");
    let mut given = offer(&game, ilse, "cast_shatter", "Shatter");
    given.insert(
        "area".to_string(),
        Input::Area {
            area: Point::whole(7, 3).unwrap(),
            shape: None,
            version: None,
        },
    );
    accepted(take(&mut game, ilse, "cast_shatter", given));
    assert_eq!(slot(&game, ilse, 2), 1);
    assert_eq!(saves_with(&game, "con_save").len(), 1);
    let damage = game
        .timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "damage") => {
                Some(record.total.to_string().parse::<i64>().unwrap())
            }
            _ => None,
        })
        .unwrap();
    assert!((3..=24).contains(&damage), "{damage}");
    // Whole or half, and no more than it had
    let taken = hp - number(&game, goblin, "HP");
    assert!(
        [damage, damage / 2].iter().any(|d| *d.min(&hp) == taken),
        "{taken} of {damage}"
    );
}

/// Divine Favor (SRD 5.2.1): for a minute, each weapon hit deals 1d4
/// radiant more, a part of the one hit, which the Event Log names (see
/// A roll's parts in docs/dsl/rolls.md).
#[test]
fn divine_favor_adds_radiant_to_each_weapon_hit() {
    let game_of = paladin("divine_favor", "divine_favor");
    for seed in 1..=30 {
        let mut game = game_of(seed);
        let brannoc = id(&game, "brannoc");
        let favor = offer(&game, brannoc, "divine_favor", "Divine Favor");
        accepted(take(&mut game, brannoc, "divine_favor", favor));
        assert_eq!(slot(&game, brannoc, 1), 1);
        assert!(has(&game, brannoc, "divinely_favored"));
        if !brannoc_attacks(&mut game, |_| None) {
            continue;
        }
        let taken = damage_taken(&game);
        assert_eq!(taken.len(), 1, "one hit: {taken:?}");
        assert!(taken[0].contains("roll_tag.radiant"), "{taken:?}");
        let favor = part_of(&game, "damage", "divine_favor_damage");
        assert!((1..=8).contains(&favor), "{favor}");
        let log = said(&game);
        assert!(
            log.iter().any(|m| m.starts_with("Goblin warrior takes")
                && m.contains(&format!("{favor} radiant (Divine Favor)"))),
            "{log:?}"
        );
        return;
    }
    panic!("Brannoc never hit");
}

/// Searing Smite (SRD 5.2.1): as a melee weapon hits, a slot for 1d6 fire
/// more, a part of the hit, and the target burns as each of its turns
/// starts, until a Constitution save puts it out.
#[test]
fn searing_smite_sets_a_hit_alight() {
    let game_of = paladin("searing_smite", "searing_smite");
    for seed in 1..=30 {
        let mut game = game_of(seed);
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        let level = |question: &str| {
            question
                .starts_with("Searing Smite on Goblin")
                .then(|| Inputs::from([("level".to_string(), Input::of(&Value::whole(1)))]))
        };
        if !brannoc_attacks(&mut game, level) {
            continue;
        }
        assert_eq!(slot(&game, brannoc, 1), 1);
        let taken = damage_taken(&game);
        assert_eq!(taken.len(), 1, "one hit: {taken:?}");
        assert!(taken[0].contains("roll_tag.fire"), "{taken:?}");
        if has(&game, goblin, "dead") {
            continue;
        }
        assert!(has(&game, goblin, "seared"));
        // The goblin's turn: it burns, and saves
        let manual = Edit::Gm {
            mode: charming_rpg_dsl::model::GmMode::Manual,
        };
        game.edit(manual, None).unwrap();
        accepted(
            game.set_encounter(true, Some(vec![brannoc, goblin]))
                .unwrap(),
        );
        // Its turn may come first, or after Brannoc's
        while !said(&game)
            .iter()
            .any(|m| m.starts_with("Goblin warrior burns"))
        {
            let whose = game.turn_of()[0];
            assert_ne!(whose, goblin, "{:?}", said(&game));
            accepted(game.end_turn(Some(whose), Answerer::Gm).unwrap());
        }
        let log = said(&game);
        assert!(
            log.iter()
                .any(|m| m.starts_with("Goblin warrior takes") && m.ends_with("fire.")),
            "{log:?}"
        );
        assert_eq!(damage_taken(&game).len(), 2);
        assert_eq!(saves_with(&game, "con_save").len(), 1);
        return;
    }
    panic!("Brannoc never hit, or killed the goblin each time");
}

/// Divine Smite: after a melee hit, the paladin (Brannoc, a seat's) is
/// asked, and with the lowest slot deals 2d8 radiant more. Hunter's Mark: the ranger marks a
/// goblin, and each of her hits on it deals 1d6 force more.
#[test]
fn divine_smite_and_hunters_mark_add_their_dice_to_a_hit() {
    let defs = crypt_defs_with(
        SMITERS,
        (
            "entity \"brannoc\" {\n  type          = character",
            "entity \"brannoc\" {\n  type          = character\n  PALADIN_LEVEL = 2\n  SLOTS         = [2, 0, 0, 0, 0, 0, 0, 0, 0]\n  abilities     = [divine_smite]",
        ),
        "smiters",
    );
    let game_of = |seed: u64| {
        Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap()
    };
    let mut smote = false;
    for seed in 1..=30 {
        let mut game = game_of(seed);
        let aldo = id(&game, "brannoc");
        stand(&mut game, aldo, 6, 3);
        let given = offer(&game, aldo, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, aldo, "attack", given);
        let Some(prompt) = game.prompt() else {
            continue; // a miss
        };
        let asked = game.summary().prompt.unwrap().question;
        assert!(asked.starts_with("Divine Smite on Goblin"), "{prompt:?}");
        // The slot is chosen: level 1, 2d8
        let level = &game.summary().prompt.unwrap().inputs[0];
        assert!(level.options[0].label.starts_with("Level 1: "), "{level:?}");
        let chose = Inputs::from([("level".to_string(), level.options[0].input.clone())]);
        accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
        assert_eq!(slot(&game, aldo, 1), 1);
        assert!(
            damage_dice(&game).contains(&"2d8".to_string()),
            "{:?}",
            damage_dice(&game)
        );
        smote = true;
        break;
    }
    assert!(smote, "Brannoc never hit");

    for seed in 1..=30 {
        let mut game = game_of(seed);
        let rhea = id(&game, "rhea");
        let mut mark = offer(&game, rhea, "hunters_mark", "Hunter's Mark on Goblin");
        mark.insert("level".to_string(), Input::of(&Value::whole(1)));
        accepted(take(&mut game, rhea, "hunters_mark", mark));
        assert_eq!(slot(&game, rhea, 1), 1);
        let goblin = game
            .world()
            .instances
            .iter()
            .find(|i| i.status == "hunters_marked")
            .unwrap()
            .target;
        let before = damage_dice(&game).len();
        let given = game
            .actions_for(rhea)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs["target"] == Input::Entity(goblin))
            .unwrap()
            .inputs;
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, rhea, "attack", given);
        let after = damage_dice(&game);
        if after.len() == before {
            continue; // a miss
        }
        assert!(after[before..].contains(&"1d6".to_string()), "{after:?}");
        return;
    }
    panic!("Rhea never hit");
}

/// Rage (SRD 5.2.1): "You can't maintain Concentration, and you can't cast
/// spells." Tamsin, with a level of barbarian, loses the spell she
/// concentrates on as she rages, and is offered none until the Rage ends.
#[test]
fn a_rage_ends_concentration_and_no_spell_can_be_cast_in_it() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "barbarian", 1);
    // No Rage in heavy armour
    let mail = id(&game, "tamsin_mail");
    accepted(game.edit(Edit::Remove { entity: mail }, None).unwrap());
    let spells = ["sacred_flame", "cure_wounds", "shield_of_faith"];
    let cast = |game: &Game<MemoryStorage>| -> Vec<&str> {
        spells
            .into_iter()
            .filter(|a| !labels(game, tamsin, a).is_empty())
            .collect()
    };
    assert_eq!(cast(&game), spells);
    let mut faith = offer(
        &game,
        tamsin,
        "shield_of_faith",
        "Shield of Faith on Tamsin",
    );
    faith.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, tamsin, "shield_of_faith", faith));
    assert!(!labels(&game, tamsin, "end_sustain").is_empty());
    let ac = number(&game, tamsin, "AC");
    set_level(&mut game, tamsin, "BONUS_ACTIONS", 1);
    let rage = offer(&game, tamsin, "rage", "Rage");
    accepted(take(&mut game, tamsin, "rage", rage));
    assert!(labels(&game, tamsin, "end_sustain").is_empty());
    assert_eq!(number(&game, tamsin, "AC"), ac - 2);
    assert_eq!(cast(&game), [""; 0]);
    let calm = offer(&game, tamsin, "end_rage", "End rage");
    accepted(take(&mut game, tamsin, "end_rage", calm));
    assert_eq!(cast(&game), spells);
}

/// The save to keep Concentration (SRD 5.2.1): "The DC equals 10 or half the
/// damage taken (round down), whichever number is higher, up to a maximum DC
/// of 30."
#[test]
fn concentration_is_kept_against_thirty_at_most() {
    for (damage, dc) in [(5, 10), (45, 22), (61, 30), (90, 30)] {
        let mut game = crypt(1);
        let tamsin = id(&game, "tamsin");
        set_level(&mut game, tamsin, "HP_MAX", 500);
        set_level(&mut game, tamsin, "HP", 500);
        let label = "Shield of Faith on Tamsin";
        let mut faith = offer(&game, tamsin, "shield_of_faith", label);
        faith.insert("level".to_string(), Input::of(&Value::whole(1)));
        accepted(take(&mut game, tamsin, "shield_of_faith", faith));
        let blow = BTreeMap::from([
            ("dice".to_string(), Value::String(damage.to_string())),
            ("kind".to_string(), Value::String("fire".into())),
        ]);
        accepted(game.run_command("deal_damage", &[tamsin], blow).unwrap());
        let said = game.event_log().join("\n");
        assert!(
            said.contains("Tamsin keeps concentrating? ")
                && said.contains(&format!(" against {dc}.")),
            "{damage}: {said}"
        );
    }
}

/// Nor by a reaction, nor straight after a hit: Brannoc, a paladin too, with
/// Shield and Hellish Rebuke, is asked about each as he fights, and about none
/// in a Rage.
#[test]
fn no_spell_is_asked_about_in_a_rage() {
    let defs = crypt_defs_with(
        "",
        (
            "entity \"brannoc\" {\n  type          = character",
            "entity \"brannoc\" {\n  type          = character\n  PALADIN_LEVEL = 2\n  SLOTS         = [2, 0, 0, 0, 0, 0, 0, 0, 0]\n  abilities     = [divine_smite, shield_spell, hellish_rebuke]",
        ),
        "raging_spells",
    );
    let asked = |raging: bool| {
        let mut asked = std::collections::BTreeSet::new();
        for seed in 1..=12 {
            let mut game = Game::create_seeded(
                defs.clone(),
                MemoryStorage::default(),
                Box::new(FixedClock(0)),
                seed,
            )
            .unwrap();
            let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
            let mail = id(&game, "brannoc_mail");
            game.edit(Edit::Remove { entity: mail }, None).unwrap();
            stand(&mut game, brannoc, 6, 3);
            stand(&mut game, goblin, 6, 4);
            for who in [brannoc, goblin] {
                set_level(&mut game, who, "HP_MAX", 200);
                set_level(&mut game, who, "HP", 200);
            }
            if raging {
                start(&mut game, brannoc, "raging");
            }
            for (who, at) in [(brannoc, "Attack Goblin"), (goblin, "Attack Brannoc")] {
                let given = offer(&game, who, "attack", at);
                let given = Inputs::from([("target".to_string(), given["target"].clone())]);
                game.submit_as(Some(who), "attack", &given, Answerer::Gm)
                    .unwrap();
                while game.prompt().is_some() {
                    let question = game.summary().prompt.unwrap().question;
                    for spell in ["Divine Smite", "Shield", "Hellish Rebuke"] {
                        if question.contains(spell) {
                            asked.insert(spell);
                        }
                    }
                    game.answer(false, Answerer::Player).unwrap();
                }
            }
        }
        asked.into_iter().collect::<Vec<_>>()
    };
    assert_eq!(asked(false), ["Divine Smite", "Hellish Rebuke", "Shield"]);
    assert_eq!(asked(true), [""; 0]);
}

/// Hex (SRD 5.2.1): a bonus action and a slot curse a creature, which takes
/// 1d6 necrotic more from each of the warlock's attack hits, spells too: a
/// part of each Eldritch Blast beam's hit (see A roll's parts in docs/dsl/rolls.md).
#[test]
fn hex_adds_necrotic_to_each_beam() {
    let warlock = WARLOCK.replace(
        "abilities     = [eldritch_blast, agonizing_blast]",
        "abilities     = [eldritch_blast, agonizing_blast, hex]\n  SLOTS         = [2, 0, 0, 0, 0, 0, 0, 0, 0]",
    );
    let defs = crypt_defs_with(&warlock, ("crypt", "crypt"), "hex");
    for seed in 1..=30 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let vex = id(&game, "vex");
        let goblin = id(&game, "goblin_1");
        let mut hex = offer(&game, vex, "hex", "Hex on Goblin");
        hex.insert("level".to_string(), Input::of(&Value::whole(1)));
        accepted(take(&mut game, vex, "hex", hex));
        assert!(has(&game, goblin, "hexed"));
        let mut given = offer(&game, vex, "eldritch_blast", "Eldritch Blast");
        given.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(goblin)]),
        );
        accepted(take(&mut game, vex, "eldritch_blast", given));
        let taken = damage_taken(&game);
        if taken.is_empty() {
            continue;
        }
        // Each beam which hits is one hit, of force and the Hex's necrotic
        for t in &taken {
            assert!(
                t.contains("roll_tag.force") && t.contains("roll_tag.necrotic"),
                "{t}"
            );
        }
        let log = said(&game);
        assert!(log.iter().any(|m| m.contains("necrotic (Hex)")), "{log:?}");
        return;
    }
    panic!("Vex never hit");
}

/// Eldritch Blast at 5th level: two beams, each its own spell attack, of
/// 1d10 force with the Charisma modifier of Agonizing Blast.
#[test]
fn eldritch_blast_fires_a_beam_for_each_tier_with_agonizing_blast() {
    let defs = crypt_defs_with(WARLOCK, ("crypt", "crypt"), "warlock");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let vex = id(&game, "vex");
    let goblin = id(&game, "goblin_1");
    let mut given = offer(&game, vex, "eldritch_blast", "Eldritch Blast");
    given.insert(
        "targets".to_string(),
        Input::List(vec![Input::Entity(goblin)]),
    );
    accepted(take(&mut game, vex, "eldritch_blast", given));
    let attacks = game
        .timeline().unwrap()
        .iter()
        .filter(|e| matches!(&e.kind, EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "attack")))
        .count();
    assert_eq!(attacks, 2);
    let hurt: Vec<String> = game
        .timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Event { event, args, .. } if event == "damaged" => Some(args.join(" ")),
            _ => None,
        })
        .collect();
    let dice = damage_dice(&game);
    assert!(dice.iter().all(|d| d == "1d10" || d == "2d10"), "{dice:?}");
    // Each hit is its die and 4 more, both force
    for (h, d) in hurt.iter().zip(
        game.timeline()
            .unwrap()
            .iter()
            .filter_map(|e| match &e.kind {
                EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "damage") => {
                    Some(record.parts[0].total.to_string().parse::<i64>().unwrap())
                }
                _ => None,
            }),
    ) {
        assert_eq!(hit_total(h), d + 4, "{h} after {d}");
        assert_eq!(h.matches("roll_tag.force").count(), 2, "{h}");
    }
}

/// The d8s of each throw of Sorcerous Burst's dice, in the order thrown (see
/// `burst_dice` in spells.charmrpg).
fn burst_throws(game: &Game<MemoryStorage>) -> Vec<Vec<i64>> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { name, record, .. } if name == "dice" => {
                Some(record.dice.iter().map(|d| d.face).collect())
            }
            _ => None,
        })
        .collect()
}

/// Sorcerous Burst (SRD 5.2.1): "If you roll an 8 on a d8 for this spell, you
/// can roll another d8, and add it to the damage ... the maximum number of
/// these d8s you can add ... equals your spellcasting ability modifier". Each
/// extra d8 may roll an 8 too. A 17th-level sorcerer throws four d8s, and with
/// a modifier of +1 may add one in all, however many 8s come up; with a
/// modifier of 0, none.
#[test]
fn sorcerous_burst_adds_a_d8_for_each_eight_up_to_the_modifier() {
    for (cha, cap, seeds) in [(12, 1, 120), (10, 0, 20), (18, 4, 30)] {
        let sorcerer = SORCERER
            .replace(
                "abilities      = [fire_bolt, hold_person, quickened_spell, heightened_spell, seeking_spell, subtle_spell]",
                "abilities      = [sorcerous_burst]",
            )
            .replace("CHA_BASE       = 18", &format!("CHA_BASE       = {cha}"))
            .replace("LEVEL          = 5", "LEVEL          = 17");
        let defs = crypt_defs_with(&sorcerer, SEAT_SABLE, "burst");
        let (mut hits, mut extras, mut capped) = (0, 0, 0);
        for seed in 1..=seeds {
            let mut game = Game::create_seeded(
                defs.clone(),
                MemoryStorage::default(),
                Box::new(FixedClock(0)),
                seed,
            )
            .unwrap();
            let sable = id(&game, "sable");
            let mut burst = offer(&game, sable, "sorcerous_burst", "Sorcerous Burst at Goblin");
            burst.insert("kind".to_string(), Input::of(&Value::String("fire".into())));
            accepted(take(&mut game, sable, "sorcerous_burst", burst));
            let throws = burst_throws(&game);
            let taken = damage_taken(&game);
            if taken.is_empty() {
                // A miss deals no damage, so throws no dice
                assert!(throws.is_empty(), "seed {seed}: {throws:?}");
                continue;
            }
            hits += 1;
            // Four d8s, or eight on a critical hit; then each throw is the
            // d8s earned by the 8s of the last, while the modifier lasts
            assert!(throws[0].len() == 4 || throws[0].len() == 8, "{throws:?}");
            let mut left = cap;
            for pair in throws.windows(2) {
                let earned = pair[0].iter().filter(|f| **f == 8).count().min(left);
                assert_eq!(pair[1].len(), earned, "seed {seed}: {throws:?}");
                left -= earned;
            }
            let last = throws.last().unwrap();
            let earned = last.iter().filter(|f| **f == 8).count().min(left);
            assert_eq!(earned, 0, "seed {seed} stopped early: {throws:?}");
            let added: usize = throws[1..].iter().map(Vec::len).sum();
            assert!(added <= cap, "seed {seed}: {throws:?}");
            extras += usize::from(added > 0);
            capped += usize::from(added == cap && cap > 0);
            // All the dice are the damage, of the type chosen, and no more
            let dice: i64 = throws.iter().flatten().sum();
            assert_eq!(hit_total(&taken[0]), dice, "seed {seed}: {taken:?}");
            assert!(taken[0].contains("roll_tag.fire"), "{taken:?}");
        }
        assert!(hits > 8, "cap {cap}: only {hits} hits");
        if cap > 0 {
            assert!(extras > 0, "cap {cap}: no extra d8 in {hits} hits");
        } else {
            assert_eq!(extras, 0);
        }
        if cap == 1 {
            assert!(capped > 0, "no 8 was ever held back by the modifier");
        }
    }
}

/// Metamagic (SRD 5.2.1): action modifiers, each chosen as a spell is cast,
/// which fit the spells they say and can be paid for. Quickened Spell casts
/// Fire Bolt with a Bonus Action, keeping the action, for 2 Sorcery Points;
/// Heightened Spell gives Hold Person's target, a bandit, disadvantage on
/// its save; and a caster with none is offered none.
#[test]
fn metamagic_quickens_and_heightens_a_spell_for_sorcery_points() {
    let defs = crypt_defs_with(SORCERER, SEAT_SABLE, "sorcerer");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let sable = id(&game, "sable");
    // Her turn, alone, so actions are counted
    accepted(game.set_encounter(true, Some(vec![sable])).unwrap());
    let tamsin = id(&game, "tamsin");
    // A bandit, a humanoid whom Hold Person can hold, as a goblin is fey
    bring(&mut game, "bandit", 6, 3);
    // No Metamagic, nothing offered
    assert!(metamagic(&game, tamsin).is_empty());
    // Seeking Spell is a reaction to a miss, so not among them
    assert_eq!(
        metamagic(&game, sable),
        [
            "Heightened Spell (2 Sorcery Points)",
            "Quickened Spell (2 Sorcery Points)",
            "Subtle Spell (1 Sorcery Point)"
        ]
    );
    // Fire Bolt is an attack, so Heightened Spell does not change it
    let heightened = changed_labels(&game, sable, "heightened_spell");
    assert!(
        !heightened.iter().any(|l| l.starts_with("Fire Bolt")),
        "{heightened:?}"
    );

    let bolt = changed(&game, sable, "quickened_spell", "Fire Bolt at Goblin");
    let actions = number(&game, sable, "ACTIONS");
    let bonus = number(&game, sable, "BONUS_ACTIONS");
    accepted(take(&mut game, sable, "fire_bolt", bolt));
    assert_eq!(number(&game, sable, "SORCERY_SPENT"), 2);
    assert_eq!(number(&game, sable, "ACTIONS"), actions);
    assert_eq!(number(&game, sable, "BONUS_ACTIONS"), bonus - 1);
    if game.prompt().is_some() {
        // Seeking Spell, on a miss: not this time
        accepted(game.answer(false, Answerer::Player).unwrap());
    }

    // Hold Person forces a save: Heightened Spell, but no Bonus Action left
    // to quicken it
    assert!(changed_labels(&game, sable, "quickened_spell").is_empty());
    let mut hold = changed(&game, sable, "heightened_spell", "Hold Person on bandit");
    hold.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, sable, "hold_person", hold));
    assert_eq!(number(&game, sable, "SORCERY_SPENT"), 4);
    let save = game
        .timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "wis_save") => {
                Some(record.clone())
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(save.flags.get("disadvantage"), Some(&1), "{save:?}");
    // It lasts, for the casting's later saves (see
    // heightened_spell_covers_every_save_against_the_spell)
    assert!(has(&game, id(&game, "bandit"), "heightened"));
    // One Sorcery Point left: only Subtle Spell
    assert_eq!(metamagic(&game, sable), ["Subtle Spell (1 Sorcery Point)"]);
}

/// A player's spell names each of those it takes as that creature's, so a
/// player who can no longer see one reads "Something" (see What a player
/// reads in Charming's docs/engine/visibility.md).
#[test]
fn a_players_list_of_targets_keeps_the_name_of_one_gone_from_sight() {
    // A second map, in fog, which no one of the party is on
    let more = format!(
        "{SORCERER}\nmap \"cellar\" {{\n  type = place\n  name = \"The cellar\"\n  grid = \"square\"\n  columns = 6\n  rows = 6\n  scale = 5\n  fog = \"sight\"\n}}\n"
    );
    let defs = crypt_defs_with(&more, SEAT_SABLE, "gone_from_sight");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let [sable, wren] = ["sable", "wren"].map(|k| id(&game, k));
    let near = bring(&mut game, "bandit", 4, 4);
    let gone = bring(&mut game, "bandit_captain", 4, 5);
    let mut hold = offer(&game, sable, "hold_person", "Hold Person");
    hold.insert("target".into(), Input::of(&Value::Entity(near)));
    hold.insert("level".into(), Input::of(&Value::whole(3)));
    hold.insert(
        "also".into(),
        Input::of(&Value::List(vec![Value::Entity(gone)])),
    );
    accepted(take(&mut game, sable, "hold_person", hold));
    // The GM moves one of them where no one of the party sees
    let away = Edit::Place {
        entity: gone,
        map: Some(id(&game, "cellar")),
        at: Point::whole(1, 1).unwrap(),
        facing: None,
    };
    game.edit(away, None).unwrap();
    let seen = charming_rpg_engine::Viewer::player(Some(wren));
    assert!(!game.can_see(gone, seen));
    let log = game.event_log_after_for(0, seen);
    let line = "Sable speaks a word of binding at bandit, Something.";
    assert!(log.iter().any(|l| l == line), "{log:?}");
    let all = game.event_log();
    let line = "Sable speaks a word of binding at bandit, bandit_captain.";
    assert!(all.iter().any(|l| l == line), "{all:?}");
}

/// Distant Spell (SRD 5.2.1): a touch spell reaches 30 feet, so a goblin
/// out of reach is offered as a target, and it costs a Sorcery Point.
#[test]
fn distant_spell_reaches_a_goblin_a_touch_cannot() {
    let sorcerer = SORCERER.replace(
        "abilities      = [fire_bolt, hold_person, quickened_spell, heightened_spell, seeking_spell, subtle_spell]",
        "abilities      = [chill_touch, distant_spell]",
    );
    let defs = crypt_defs_with(&sorcerer, SEAT_SABLE, "distant");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let sable = id(&game, "sable");
    let goblin = id(&game, "goblin_1");
    stand(&mut game, sable, 3, 3);
    stand(&mut game, goblin, 7, 3);
    let plain = labels(&game, sable, "chill_touch");
    assert!(plain.is_empty(), "{plain:?}");
    let touch = changed(
        &game,
        sable,
        "distant_spell",
        "Chill Touch on Goblin warrior (",
    );
    accepted(take(&mut game, sable, "chill_touch", touch));
    assert_eq!(number(&game, sable, "SORCERY_SPENT"), 1);
    let said = game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::Message { message } if game.render(message).ends_with("With Distant Spell."))
    });
    assert!(said);
}

/// Careful Spell (SRD 5.2.1): "A chosen creature automatically succeeds on
/// its saving throw against the spell, and it takes no damage if it would
/// normally take half damage on a successful save." The caster is asked whom,
/// of those the area catches, up to the Charisma modifier; without it, no one
/// is asked and everyone saves.
#[test]
fn careful_spell_spares_the_creatures_chosen() {
    let sorcerer = SORCERER.replacen(
        "abilities      = [",
        "abilities      = [fireball, burning_hands, careful_spell, ",
        1,
    );
    let defs = crypt_defs_with(&sorcerer, SEAT_SABLE, "careful");
    let start = |seed: u64| {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (sable, tamsin, goblin) = (
            id(&game, "sable"),
            id(&game, "tamsin"),
            id(&game, "goblin_1"),
        );
        stand(&mut game, goblin, 7, 3);
        stand(&mut game, tamsin, 7, 4);
        (game, sable, tamsin, goblin)
    };
    let at = |x, y| Input::Area {
        area: Point::whole(x, y).unwrap(),
        shape: None,
        version: None,
    };
    let these =
        |who: &[EntityId]| Input::List(who.iter().map(|w| Input::of(&Value::Entity(*w))).collect());

    // Without it: both save
    let (mut game, sable, tamsin, goblin) = start(1);
    let mut fire = offer(&game, sable, "cast_fireball", "Fireball");
    fire.insert("level".to_string(), Input::of(&Value::whole(3)));
    fire.insert("area".to_string(), at(7, 3));
    let (of_tamsin, of_goblin) = (number(&game, tamsin, "HP"), number(&game, goblin, "HP"));
    accepted(take(&mut game, sable, "cast_fireball", fire));
    // Tamsin, the goblin and whoever else the burst reaches
    let caught = saves_with(&game, "dex_save").len();
    assert!(number(&game, tamsin, "HP") < of_tamsin);
    assert!(number(&game, goblin, "HP") < of_goblin);

    // With it, Tamsin chosen: she is not hurt, and rolls nothing
    let (mut game, sable, tamsin, goblin) = start(1);
    let mut fire = changed(&game, sable, "careful_spell", "Fireball");
    fire.insert("level".to_string(), Input::of(&Value::whole(3)));
    fire.insert("area".to_string(), at(7, 3));
    // Asked whom, of those caught, up to the Charisma modifier
    let asked = game
        .choosing(sable, "cast_fireball", &fire, Answerer::Player)
        .unwrap()
        .next
        .unwrap();
    assert_eq!(asked.name, "spared");
    let names: Vec<String> = asked.options.iter().map(|o| o.label.clone()).collect();
    assert!(names.contains(&"Tamsin".to_string()), "{names:?}");
    // Someone must be chosen
    let none = rejected(take(&mut game, sable, "cast_fireball", fire.clone()));
    assert!(none.contains("spared"), "{none}");
    fire.insert("spared".to_string(), these(&[tamsin]));
    let (of_tamsin, of_goblin) = (number(&game, tamsin, "HP"), number(&game, goblin, "HP"));
    accepted(take(&mut game, sable, "cast_fireball", fire));
    assert_eq!(number(&game, sable, "SORCERY_SPENT"), 1);
    assert_eq!(saves_with(&game, "dex_save").len(), caught - 1);
    assert_eq!(number(&game, tamsin, "HP"), of_tamsin);
    assert!(number(&game, goblin, "HP") < of_goblin);
    let log = said(&game);
    assert!(
        log.iter()
            .any(|m| m == "With Careful Spell, Sable spares Tamsin."),
        "{log:?}"
    );
    assert!(!log.iter().any(|m| m.contains("the GM applies")), "{log:?}");

    // Three of them, listed as Fifth lists names, each kept as who it is, so
    // a player who cannot see one is not told it
    let (mut game, sable, tamsin, goblin) = start(1);
    let (brannoc, wren) = (id(&game, "brannoc"), id(&game, "wren"));
    stand(&mut game, brannoc, 6, 3);
    stand(&mut game, wren, 8, 3);
    let mut fire = changed(&game, sable, "careful_spell", "Fireball");
    fire.insert("level".to_string(), Input::of(&Value::whole(3)));
    fire.insert("area".to_string(), at(7, 3));
    fire.insert("spared".to_string(), these(&[tamsin, brannoc, wren]));
    let friends = [tamsin, brannoc, wren];
    let before = friends.map(|who| number(&game, who, "HP"));
    let of_goblin = number(&game, goblin, "HP");
    accepted(take(&mut game, sable, "cast_fireball", fire));
    assert_eq!(friends.map(|who| number(&game, who, "HP")), before);
    assert!(number(&game, goblin, "HP") < of_goblin);
    let line = game
        .timeline()
        .unwrap()
        .iter()
        .find_map(|e| match &e.kind {
            EntryKind::Message { message } if game.render(message).contains(" spares ") => {
                Some(message.clone())
            }
            _ => None,
        })
        .unwrap();
    let said_line = game.render(&line);
    assert!(
        said_line.ends_with("Sable spares Brannoc, Wren and Tamsin."),
        "{said_line}"
    );
    let named: Vec<EntityId> = line
        .iter()
        .filter_map(|s| match s {
            charming_rpg_engine::timeline::Segment::Named(who, _) => Some(*who),
            _ => None,
        })
        .collect();
    for who in friends {
        assert!(named.contains(&who), "{line:?}");
    }

    // A spell with a row of its own, and both chosen
    let (mut game, sable, tamsin, goblin) = start(2);
    stand(&mut game, goblin, 5, 3);
    stand(&mut game, tamsin, 6, 3);
    let mut hands = changed(&game, sable, "careful_spell", "Burning Hands");
    hands.insert("level".to_string(), Input::of(&Value::whole(1)));
    hands.insert("cone".to_string(), at(6, 3));
    hands.insert("spared".to_string(), these(&[tamsin, goblin]));
    let (of_tamsin, of_goblin) = (number(&game, tamsin, "HP"), number(&game, goblin, "HP"));
    accepted(take(&mut game, sable, "burning_hands", hands));
    assert!(saves_with(&game, "dex_save").is_empty());
    assert_eq!(number(&game, tamsin, "HP"), of_tamsin);
    assert_eq!(number(&game, goblin, "HP"), of_goblin);
}

/// Empowered Spell (SRD 5.2.1): "When you roll damage for a spell, you can
/// spend 1 Sorcery Point to reroll a number of the damage dice up to your
/// Charisma modifier (minimum of one), and you must use the new rolls. You
/// can use Empowered Spell even if you've already used a different Metamagic
/// option during the casting of the spell." It is asked with the dice in
/// sight, and the very dice chosen are thrown again, each in its own part: on
/// an area's one roll, on a spell of two dice and two damage types, on a
/// critical hit, on each dart and on damage done later, by the caster's action
/// or by a rule. Not without a Sorcery Point, nor on another's spell.
#[test]
fn empowered_spell_rolls_chosen_damage_dice_again() {
    let sorcerer = SORCERER
        .replacen(
            "abilities      = [",
            "abilities      = [fireball, ice_storm, magic_missile, call_lightning, heat_metal, wall_of_fire, dragons_breath, careful_spell, empowered_spell, ",
            1,
        )
        .replace(
            "[4, 3, 2, 0, 0, 0, 0, 0, 0]",
            "[4, 3, 3, 3, 0, 0, 0, 0, 1]",
        );
    let defs = crypt_defs_with(&sorcerer, SEAT_SABLE, "empowered");
    let start = |seed: u64| {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (sable, tamsin, goblin) = (
            id(&game, "sable"),
            id(&game, "tamsin"),
            id(&game, "goblin_1"),
        );
        stand(&mut game, goblin, 7, 3);
        stand(&mut game, tamsin, 7, 4);
        set_level(&mut game, goblin, "HP", 7);
        (game, sable, tamsin, goblin)
    };
    let at = || Input::Area {
        area: Point::whole(7, 3).unwrap(),
        shape: None,
        version: None,
    };
    let cast =
        |game: &mut Game<MemoryStorage>, who: EntityId, action: &str, label: &str, level: i64| {
            let mut given = offer(game, who, action, label);
            given.insert("level".to_string(), Input::of(&Value::whole(level)));
            given.insert("area".to_string(), at());
            take(game, who, action, given)
        };
    let chosen = |these: &[usize]| -> Inputs {
        let places = these
            .iter()
            .map(|n| Input::of(&Value::whole(*n as i64)))
            .collect();
        [("dice".to_string(), Input::List(places))].into()
    };
    let asked = |game: &Game<MemoryStorage>| {
        game.prompt()
            .is_some_and(|p| p.key.reaction == "empowered_spell")
    };
    // Yes, to the dice at these places
    let empower = |game: &mut Game<MemoryStorage>, these: &[usize]| {
        assert!(asked(game), "{:?}", game.prompt());
        game.answer_with(true, &chosen(these), Answerer::Player)
            .unwrap()
    };
    // The dice of a roll which were thrown again
    let thrown_again = |roll: &RollRecord| -> Vec<usize> {
        (0..roll.dice.len())
            .filter(|i| !roll.dice[*i].rerolls.is_empty())
            .collect()
    };
    let part = |roll: &RollRecord, tag: &str| -> i64 {
        roll.parts
            .iter()
            .filter(|p| p.tags.iter().any(|t| t == tag))
            .map(|p| p.total.to_string().parse::<i64>().unwrap())
            .sum()
    };
    let faces = |roll: &RollRecord, these: std::ops::Range<usize>| -> i64 {
        these.map(|i| roll.dice[i].face).sum()
    };

    // Not offered among the modifiers: it is asked once the dice are rolled
    let (game, sable, ..) = start(1);
    assert!(
        !metamagic(&game, sable)
            .iter()
            .any(|m| m.starts_with("Empowered"))
    );

    // Fireball, with Careful Spell beside it. Eight d6 must show some face
    // twice, so two dice offered alike are told apart
    let (mut game, sable, tamsin, goblin) = start(1);
    let mut fire = changed(&game, sable, "careful_spell", "Fireball");
    fire.insert("level".to_string(), Input::of(&Value::whole(3)));
    fire.insert("area".to_string(), at());
    fire.insert(
        "spared".to_string(),
        Input::List(vec![Input::of(&Value::Entity(tamsin))]),
    );
    let of_tamsin = number(&game, tamsin, "HP");
    take(&mut game, sable, "cast_fireball", fire);
    let prompt = game.prompt().expect("asked").clone();
    assert!(game.render(&prompt.question).contains("Empowered Spell"));
    // Charisma 18: up to four dice, of the eight
    let dice = &prompt.inputs[0];
    assert_eq!((dice.min, dice.max, dice.options.len()), (1, Some(4), 8));
    let labels: Vec<String> = dice.options.iter().map(|o| game.render(&o.label)).collect();
    let (one, other) = (0..8)
        .flat_map(|a| (a + 1..8).map(move |b| (a, b)))
        .find(|(a, b)| labels[*a] == labels[*b])
        .expect("eight d6 show a face twice");
    assert!(labels[one].ends_with(" on a d6"), "{labels:?}");
    // Five is one too many
    let too_many = game
        .answer_with(true, &chosen(&[0, 1, 2, 3, 4]), Answerer::Player)
        .unwrap();
    rejected(too_many);
    accepted(empower(&mut game, &[one, other]));
    assert!(game.prompt().is_none());
    // Careful Spell's point and Empowered Spell's
    assert_eq!(number(&game, sable, "SORCERY_SPENT"), 2);
    assert_eq!(number(&game, tamsin, "HP"), of_tamsin);
    let roll = last_roll(&game, "damage");
    assert_eq!(roll.dice.len(), 8);
    assert_eq!(thrown_again(&roll), [one, other]);
    assert_eq!(roll.total.to_string(), faces(&roll, 0..8).to_string());
    assert_eq!(number(&game, goblin, "HP"), 0, "8d6 kills a goblin");

    // Ice Storm: 2d10 bludgeoning and 4d6 cold, one of each rolled again
    let (mut game, sable, ..) = start(3);
    cast(&mut game, sable, "cast_ice_storm", "Ice Storm", 4);
    let labels: Vec<String> = game.prompt().unwrap().inputs[0]
        .options
        .iter()
        .map(|o| game.render(&o.label))
        .collect();
    assert_eq!(labels.len(), 6, "{labels:?}");
    assert!(labels[..2].iter().all(|l| l.ends_with(" on a d10")));
    assert!(labels[2..].iter().all(|l| l.ends_with(" on a d6")));
    accepted(empower(&mut game, &[1, 4]));
    let roll = last_roll(&game, "damage");
    assert_eq!(thrown_again(&roll), [1, 4]);
    assert_eq!((roll.dice[1].sides, roll.dice[4].sides), (10, 6));
    assert_eq!(part(&roll, "bludgeoning"), faces(&roll, 0..2));
    assert_eq!(part(&roll, "cold"), faces(&roll, 2..6));

    // A 9th-level slot's Fireball, 14d6, within the engine's step limit
    let (mut game, sable, ..) = start(1);
    cast(&mut game, sable, "cast_fireball", "Fireball", 9);
    assert_eq!(game.prompt().unwrap().inputs[0].options.len(), 14);
    accepted(empower(&mut game, &[10, 11, 12, 13]));
    let roll = last_roll(&game, "damage");
    assert_eq!(thrown_again(&roll), [10, 11, 12, 13]);

    // A critical hit's dice are all offered
    let critical = (1..400).any(|seed| {
        let (mut game, sable, ..) = start(seed);
        let bolt = offer(&game, sable, "fire_bolt", "Fire Bolt at Goblin");
        take(&mut game, sable, "fire_bolt", bolt);
        if !asked(&game) || game.prompt().unwrap().inputs[0].options.len() != 4 {
            return false;
        }
        accepted(empower(&mut game, &[0, 3]));
        let roll = last_roll(&game, "damage");
        assert!(roll.tags.iter().any(|t| t == "critical"), "{:?}", roll.tags);
        assert_eq!(thrown_again(&roll), [0, 3]);
        true
    });
    assert!(critical, "Sable never rolled a 20");

    // Each dart of Magic Missile is rolled by the rules, on the creature it
    // strikes, and is asked of
    let (mut game, sable, _, goblin) = start(1);
    set_level(&mut game, goblin, "HP", 100);
    let mut darts = offer(&game, sable, "magic_missile", "Magic Missile");
    darts.insert("level".to_string(), Input::of(&Value::whole(1)));
    darts.insert(
        "darts".to_string(),
        Input::List(vec![Input::Entity(goblin); 3]),
    );
    take(&mut game, sable, "magic_missile", darts);
    let mut asked_of = 0;
    while asked(&game) {
        asked_of += 1;
        empower(&mut game, &[0]);
    }
    assert_eq!((asked_of, number(&game, sable, "SORCERY_SPENT")), (3, 3));

    // A later bolt of Call Lightning, and a later burn of Heat Metal
    let (mut game, sable, ..) = start(1);
    let mut storm = offer(&game, sable, "call_lightning", "Call Lightning");
    storm.insert("level".to_string(), Input::of(&Value::whole(3)));
    storm.insert("storm".to_string(), Input::of(&Value::whole(0)));
    storm.insert("area".to_string(), at());
    take(&mut game, sable, "call_lightning", storm);
    game.answer(false, Answerer::Player).unwrap();
    pass_time(&mut game);
    set_level(&mut game, sable, "ACTIONS", 1);
    let mut again = offer(&game, sable, "call_down_lightning", "Call down lightning");
    again.insert("area".to_string(), at());
    take(&mut game, sable, "call_down_lightning", again);
    accepted(empower(&mut game, &[0]));
    assert_eq!(number(&game, sable, "SORCERY_SPENT"), 1);

    let (mut game, sable, ..) = start(1);
    let mut heat = offer(&game, sable, "heat_metal", "Heat Metal on Tamsin");
    heat.insert("level".to_string(), Input::of(&Value::whole(2)));
    take(&mut game, sable, "heat_metal", heat);
    while game.prompt().is_some() {
        game.answer(false, Answerer::Player).unwrap();
    }
    pass_time(&mut game);
    let again = offer(
        &game,
        sable,
        "heat_metal_again",
        "Heat Metal again on Tamsin",
    );
    take(&mut game, sable, "heat_metal_again", again);
    accepted(empower(&mut game, &[0]));
    assert_eq!(thrown_again(&last_roll(&game, "damage")), [0]);

    // Her own Dragon's Breath is her spell, on herself; breathed by another
    // it is not
    for on_herself in [true, false] {
        let (mut game, sable, tamsin, _) = start(1);
        let breather = if on_herself { sable } else { tamsin };
        stand(&mut game, tamsin, 4, 4);
        let mut breath = offer(&game, sable, "dragons_breath", "Dragon's Breath on");
        breath.insert("level".to_string(), Input::of(&Value::whole(2)));
        breath.insert("target".to_string(), Input::Entity(breather));
        breath.insert("kind".to_string(), Input::of(&Value::String("fire".into())));
        accepted(take(&mut game, sable, "dragons_breath", breath));
        pass_time(&mut game);
        set_level(&mut game, breather, "ACTIONS", 1);
        let mut exhale = offer(&game, breather, "exhale_dragons_breath", "Exhale");
        exhale.insert("area".to_string(), at());
        take(&mut game, breather, "exhale_dragons_breath", exhale);
        assert_eq!(asked(&game), on_herself, "{:?}", game.prompt());
    }

    // Wall of Fire's flames, rolled by a rule of the wall's
    let (mut game, sable, ..) = start(1);
    let mut wall = offer(&game, sable, "cast_wall_of_fire", "Wall of Fire");
    for (end, y) in [("from", 1), ("to", 8)] {
        let point = Point::whole(7, y).unwrap();
        wall.insert(
            end.to_string(),
            Input::Point {
                point,
                version: None,
            },
        );
    }
    wall.insert(
        "side".to_string(),
        Input::List(vec![Input::of(&Value::whole(1))]),
    );
    take(&mut game, sable, "cast_wall_of_fire", wall);
    assert!(asked(&game), "{:?}", game.prompt());
    while asked(&game) {
        empower(&mut game, &[0]);
    }

    // No Sorcery Point left: not asked
    let (mut game, sable, ..) = start(1);
    set_level(&mut game, sable, "SORCERY_SPENT", 5);
    accepted(cast(&mut game, sable, "cast_fireball", "Fireball", 3));
    assert!(game.prompt().is_none(), "{:?}", game.prompt());

    // Another character's spell, and a monster's: not asked
    let more = format!("{sorcerer}{COUNTER_PAIR}");
    let seats = (
        SEAT_SABLE.0,
        "players            = [brannoc, wren, ilse, tamsin, novice, sable, cora, zane]",
    );
    let defs = crypt_defs_with(&more, seats, "empowered_others");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let (zane, goblin) = (id(&game, "zane"), id(&game, "goblin_1"));
    stand(&mut game, goblin, 6, 6);
    let mut darts = offer(&game, zane, "magic_missile", "Magic Missile");
    darts.insert("level".to_string(), Input::of(&Value::whole(1)));
    darts.insert(
        "darts".to_string(),
        Input::List(vec![Input::Entity(goblin); 3]),
    );
    take(&mut game, zane, "magic_missile", darts);
    while game.prompt().is_some() {
        assert!(!asked(&game), "{:?}", game.prompt());
        game.answer(false, Answerer::Player).unwrap();
    }
    assert!(said(&game).iter().any(|m| m.contains("darts strike")));
}

/// Transmuted Spell (SRD 5.2.1): "When you cast a spell that deals a type of
/// damage from the following list, you can spend 1 Sorcery Point to change
/// that damage type to one of the other listed types: Acid, Cold, Fire,
/// Lightning, Poison, Thunder." It is offered on the spells which deal one,
/// the spell then asks which of the others, and immunity follows the new
/// type, as do a spell's later bolts and burns. A spell cast for the GM asks
/// too, and says the type to the GM.
#[test]
fn transmuted_spell_changes_a_spells_damage_type() {
    let sorcerer = SORCERER
        .replacen(
            "abilities      = [",
            "abilities      = [fireball, flame_strike, eldritch_blast, magic_missile, call_lightning, heat_metal, command, meteor_swarm, transmuted_spell, ",
            1,
        )
        .replace(
            "[4, 3, 2, 0, 0, 0, 0, 0, 0]",
            "[4, 3, 3, 0, 1, 0, 0, 0, 1]",
        );
    let defs = crypt_defs_with(&sorcerer, SEAT_SABLE, "transmuted");
    let start = |seed: u64| {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let sable = id(&game, "sable");
        // Immune to fire
        let hound = bring(&mut game, "hell_hound", 7, 3);
        (game, sable, hound)
    };
    let at = || Input::Area {
        area: Point::whole(7, 3).unwrap(),
        shape: None,
        version: None,
    };
    let tags = |game: &Game<MemoryStorage>| -> Vec<String> {
        last_roll(game, "damage")
            .parts
            .iter()
            .filter(|p| p.total.to_string() != "0")
            .flat_map(|p| p.tags.clone())
            .collect()
    };

    // Changed to this type: the spell, and the type it asks for
    let to = |game: &Game<MemoryStorage>, sable: EntityId, kind: &str, label: &str| {
        let mut given = changed(game, sable, "transmuted_spell", label);
        given.insert(
            "damage_type".to_string(),
            Input::List(vec![Input::of(&Value::String(kind.into()))]),
        );
        given
    };
    // What the spell asks, of those its damage can be changed to
    let types = |game: &Game<MemoryStorage>,
                 sable: EntityId,
                 action: &str,
                 given: &Inputs|
     -> Vec<String> {
        let asked = game
            .choosing(sable, action, given, Answerer::Player)
            .unwrap()
            .next
            .unwrap();
        assert_eq!(asked.name, "damage_type");
        assert_eq!((asked.min, asked.max), (Some(1), Some(1)));
        asked.options.iter().map(|o| o.label.clone()).collect()
    };

    // Offered on what deals one of the types, and on no other
    let (game, sable, _) = start(1);
    assert_eq!(
        metamagic(&game, sable)
            .iter()
            .filter(|m| m.starts_with("Transmuted Spell"))
            .count(),
        1
    );
    let offered = changed_labels(&game, sable, "transmuted_spell");
    for spell in [
        "Fire Bolt",
        "Fireball",
        "Flame Strike",
        "Call Lightning",
        "Heat Metal",
        "Cast Meteor Swarm",
    ] {
        assert!(offered.iter().any(|l| l.contains(spell)), "{offered:?}");
    }
    for spell in ["Eldritch Blast", "Magic Missile", "Hold Person", "Command"] {
        assert!(!offered.iter().any(|l| l.contains(spell)), "{offered:?}");
    }

    // The types but its own; the type must be chosen, and from them
    let mut bolt = changed(&game, sable, "transmuted_spell", "Fire Bolt at hell_hound");
    let others = ["acid", "cold", "lightning", "poison", "thunder"];
    assert_eq!(types(&game, sable, "fire_bolt", &bolt), others);
    let (mut unchosen, sable, _) = start(1);
    let none = rejected(take(&mut unchosen, sable, "fire_bolt", bolt.clone()));
    assert!(none.contains("damage_type"), "{none}");
    bolt.insert(
        "damage_type".to_string(),
        Input::List(vec![Input::of(&Value::String("fire".into()))]),
    );
    rejected(take(&mut unchosen, sable, "fire_bolt", bolt));
    assert_eq!(number(&unchosen, sable, "SORCERY_SPENT"), 0);
    // Without it, nothing is asked
    let plain = offer(&unchosen, sable, "fire_bolt", "Fire Bolt at hell_hound");
    let asked = unchosen
        .choosing(sable, "fire_bolt", &plain, Answerer::Player)
        .unwrap();
    assert!(asked.next.is_none(), "{:?}", asked.next);

    // Fire Bolt does nothing to a hell hound, and as cold hurts it
    let mut hit = false;
    for seed in 1..=30 {
        let (mut game, sable, hound) = start(seed);
        let of_hound = number(&game, hound, "HP");
        let bolt = to(&game, sable, "cold", "Fire Bolt at hell_hound");
        take(&mut game, sable, "fire_bolt", bolt);
        if game.prompt().is_some() || number(&game, hound, "HP") == of_hound {
            continue; // a miss
        }
        assert_eq!(tags(&game), ["cold"]);
        let log = said(&game);
        assert!(
            log.iter()
                .any(|m| m.ends_with("With Transmuted Spell, its damage is cold.")),
            "{log:?}"
        );
        assert!(!log.iter().any(|m| m.contains("the GM applies")), "{log:?}");
        hit = true;
        break;
    }
    assert!(hit, "Sable never hit");

    // Fireball, as the fire it is and as lightning
    for (kind, hurt) in [(None, false), (Some("lightning"), true)] {
        let (mut game, sable, hound) = start(1);
        let mut fire = match kind {
            None => offer(&game, sable, "cast_fireball", "Fireball"),
            Some(kind) => to(&game, sable, kind, "Fireball"),
        };
        fire.insert("level".to_string(), Input::of(&Value::whole(3)));
        fire.insert("area".to_string(), at());
        let of_hound = number(&game, hound, "HP");
        accepted(take(&mut game, sable, "cast_fireball", fire));
        assert_eq!(number(&game, hound, "HP") < of_hound, hurt, "{kind:?}");
    }

    // Flame Strike: its fire changes, its radiant does not
    let (mut game, sable, _) = start(1);
    let mut strike = to(&game, sable, "acid", "Flame Strike");
    strike.insert("level".to_string(), Input::of(&Value::whole(5)));
    strike.insert("area".to_string(), at());
    accepted(take(&mut game, sable, "cast_flame_strike", strike));
    assert_eq!(tags(&game), ["acid", "radiant"]);

    // Call Lightning's later bolts are of the type chosen as it was cast
    let (mut game, sable, _) = start(1);
    let mut storm = to(&game, sable, "thunder", "Call Lightning");
    storm.insert("level".to_string(), Input::of(&Value::whole(3)));
    storm.insert("storm".to_string(), Input::of(&Value::whole(0)));
    storm.insert("area".to_string(), at());
    accepted(take(&mut game, sable, "call_lightning", storm));
    assert_eq!(tags(&game), ["thunder"]);
    pass_time(&mut game);
    let mut again = offer(&game, sable, "call_down_lightning", "Call down lightning");
    again.insert("area".to_string(), at());
    accepted(take(&mut game, sable, "call_down_lightning", again));
    assert_eq!(tags(&game), ["thunder"]);

    // And Heat Metal's later burns
    let (mut game, sable, hound) = start(1);
    let mut heat = to(&game, sable, "cold", "Heat Metal on hell_hound");
    heat.insert("level".to_string(), Input::of(&Value::whole(2)));
    let of_hound = number(&game, hound, "HP");
    accepted(take(&mut game, sable, "heat_metal", heat));
    let burnt = number(&game, hound, "HP");
    assert!(burnt < of_hound);
    pass_time(&mut game);
    let again = offer(
        &game,
        sable,
        "heat_metal_again",
        "Heat Metal again on hell_hound",
    );
    accepted(take(&mut game, sable, "heat_metal_again", again));
    assert!(number(&game, hound, "HP") < burnt);

    // A spell cast for the GM: the Log says the type, for the GM to apply
    let (mut game, sable, _) = start(1);
    let mut swarm = to(&game, sable, "cold", "Cast Meteor Swarm");
    swarm.insert("level".to_string(), Input::of(&Value::whole(9)));
    accepted(take(&mut game, sable, "cast_meteor_swarm", swarm));
    let log = said(&game);
    assert!(
        log.iter()
            .any(|m| m.contains("With Transmuted Spell, its damage is cold.")),
        "{log:?}"
    );
}

/// Seeking Spell (SRD 5.2.1): a missed spell attack is rolled again, for a
/// Sorcery Point.
#[test]
fn seeking_spell_rolls_a_missed_spell_attack_again() {
    for seed in 1..=30 {
        let defs = crypt_defs_with(SORCERER, SEAT_SABLE, "seeking");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let sable = id(&game, "sable");
        let bolt = offer(&game, sable, "fire_bolt", "Fire Bolt at Goblin");
        take(&mut game, sable, "fire_bolt", bolt);
        let Some(prompt) = game.prompt() else {
            continue; // a hit
        };
        assert_eq!(prompt.key.reaction, "seeking_spell");
        accepted(game.answer(true, Answerer::Player).unwrap());
        assert_eq!(number(&game, sable, "SORCERY_SPENT"), 1);
        return;
    }
    panic!("Sable never missed");
}

/// Heightened Spell (SRD 5.2.1) gives disadvantage on every save against
/// the spell: Hold Person's at the end of each of its target's turns as
/// well as the first, as each is made for the casting, and not the save
/// against another casting.
#[test]
fn heightened_spell_covers_every_save_against_the_spell() {
    let defs = crypt_defs_with(SORCERER, SEAT_SABLE, "heightened_every_save");
    for seed in 1..=30 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let sable = id(&game, "sable");
        let bandit = bring(&mut game, "bandit", 6, 3);
        let mut hold = changed(&game, sable, "heightened_spell", "Hold Person on bandit");
        hold.insert("level".to_string(), Input::of(&Value::whole(2)));
        accepted(take(&mut game, sable, "hold_person", hold));
        assert_eq!(wis_saves(&game), [1]);
        if !has(&game, bandit, "held") {
            continue; // it shook it off
        }
        assert!(has(&game, bandit, "paralyzed"));
        // Its turn ends, and it saves again, for the casting
        let manual = Edit::Gm {
            mode: charming_rpg_dsl::model::GmMode::Manual,
        };
        game.edit(manual, None).unwrap();
        accepted(game.set_encounter(true, Some(vec![sable, bandit])).unwrap());
        while wis_saves(&game).len() < 2 {
            next_turn(&mut game);
        }
        assert_eq!(wis_saves(&game), [1, 1]);
        if !has(&game, bandit, "held") {
            assert!(!has(&game, bandit, "paralyzed"), "the hold ends both");
            continue;
        }
        // Another Hold Person, with no Metamagic, on Sable's next turn: its
        // save is against another casting
        while game.turn_of().first() != Some(&sable) {
            next_turn(&mut game);
        }
        let mut hold = offer(&game, sable, "hold_person", "Hold Person on bandit");
        hold.insert("level".to_string(), Input::of(&Value::whole(2)));
        accepted(take(&mut game, sable, "hold_person", hold));
        assert_eq!(wis_saves(&game)[2], 0);
        return;
    }
    panic!("the bandit always shook off the hold, or its second save");
}

/// Hold Person (SRD 5.2.1): "You can target one additional Humanoid for each
/// spell slot level above 2". Sable's 3rd-level slot holds two bandits, each
/// saves; a 2nd-level slot takes no second.
#[test]
fn hold_person_takes_one_more_humanoid_for_each_slot_level_above_the_second() {
    let defs = crypt_defs_with(SORCERER, SEAT_SABLE, "hold_upcast");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let sable = id(&game, "sable");
    let first = bring(&mut game, "bandit", 6, 3);
    let second = bring(&mut game, "cultist_fanatic", 6, 4);
    let mut hold = offer(&game, sable, "hold_person", "");
    hold.insert("target".to_string(), Input::Entity(first));
    hold.insert("level".to_string(), Input::of(&Value::whole(2)));
    hold.insert("also".to_string(), Input::List(vec![Input::Entity(second)]));
    let outcome = game
        .submit_as(Some(sable), "hold_person", &hold, Answerer::Player)
        .unwrap();
    assert!(
        !matches!(outcome, Outcome::Accepted { .. }),
        "a 2nd-level slot holds one: {outcome:?}"
    );
    hold.insert("level".to_string(), Input::of(&Value::whole(3)));
    accepted(take(&mut game, sable, "hold_person", hold));
    assert_eq!(slot(&game, sable, 3), 1);
    assert_eq!(wis_saves(&game).len(), 2, "each of the two saves");
    let said = game.event_log().join("\n");
    assert!(said.contains("speaks a word of binding at"), "{said}");
}

/// One Spell with a Spell Slot per Turn (SRD 5.2.1, Casting Spells): a cleric
/// who casts Cure Wounds with a slot cannot cast Healing Word with one too,
/// in the bonus action, on the same turn, and is told why; and on her next
/// turn she can.
#[test]
fn a_cleric_casts_one_spell_with_a_slot_a_turn() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    automatic(&mut game);
    accepted(
        game.set_encounter(true, Some(vec![tamsin, brannoc]))
            .unwrap(),
    );
    if !game.turn_of().contains(&tamsin) {
        accepted(game.end_turn(Some(brannoc), Answerer::Player).unwrap());
    }
    let slots = slot(&game, tamsin, 1);
    let mut given = offer(&game, tamsin, "cure_wounds", "Cure Wounds on Brannoc");
    given.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, tamsin, "cure_wounds", given));
    assert_eq!(slot(&game, tamsin, 1), slots - 1);
    let second = game
        .actions_for(tamsin)
        .into_iter()
        .find(|o| {
            o.action == "healing_word"
                && o.label.starts_with("Healing Word on Brannoc")
                && !o.label.contains("with no slot")
        })
        .unwrap();
    assert_eq!(
        second.unavailable.as_deref(),
        Some("Tamsin has spent a spell slot on a spell this turn, and can spend only one."),
    );
    accepted(game.end_turn(Some(tamsin), Answerer::Player).unwrap());
    accepted(game.end_turn(Some(brannoc), Answerer::Player).unwrap());
    let mut again = offer(&game, tamsin, "healing_word", "Healing Word on Brannoc");
    again.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, tamsin, "healing_word", again));
    assert_eq!(slot(&game, tamsin, 1), slots - 2);
}

/// Produce Flame (SRD 5.2.1): a Bonus Action puts a flame in the caster's
/// hand, and "you can take a Magic action to hurl fire" at a creature within
/// 60 feet: a ranged spell attack of 1d8 fire damage, 2d8 at 5th level. The
/// flame stays in the hand to hurl again, and casting the spell again starts
/// it afresh. There is nothing to hurl before the spell is cast.
#[test]
fn produce_flame_is_a_bonus_action_and_each_hurl_a_magic_action() {
    let druid = DRUID
        .replace(
            "abilities   = [moonbeam, spike_growth, bless, bane, detect_poison_and_disease]",
            "abilities   = [produce_flame]",
        )
        .replace("LEVEL       = 3", "LEVEL       = 5");
    let defs = crypt_defs_with(&druid, SEAT_FERN, "flame");
    for seed in 1..=40 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let fern = id(&game, "fern");
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, goblin, 8, 3);
        automatic(&mut game);
        accepted(game.set_encounter(true, Some(vec![fern, brannoc])).unwrap());
        if !game.turn_of().contains(&fern) {
            accepted(game.end_turn(Some(brannoc), Answerer::Player).unwrap());
        }
        assert!(labels(&game, fern, "hurl_flame").is_empty());
        let cast = offer(&game, fern, "produce_flame", "Produce Flame");
        accepted(take(&mut game, fern, "produce_flame", cast));
        assert!(has(&game, fern, "flame_in_hand"));
        // A bonus action, so the action is still to take
        assert_eq!(number(&game, fern, "BONUS_ACTIONS"), 0);
        assert_eq!(number(&game, fern, "ACTIONS"), 1);
        let hurl = offer(&game, fern, "hurl_flame", "Hurl the flame at Goblin");
        accepted(take(&mut game, fern, "hurl_flame", hurl));
        assert_eq!(number(&game, fern, "ACTIONS"), 0);
        let taken = damage_taken(&game);
        if taken.is_empty() {
            continue; // a miss
        }
        assert_eq!(damage_dice(&game), ["2d8"]);
        assert!(taken[0].contains("roll_tag.fire"), "{taken:?}");
        // The flame is still in her hand, for the next turn's hurl
        assert!(has(&game, fern, "flame_in_hand"));
        accepted(game.end_turn(Some(fern), Answerer::Player).unwrap());
        accepted(game.end_turn(Some(brannoc), Answerer::Player).unwrap());
        assert!(!labels(&game, fern, "hurl_flame").is_empty());
        // Cast again, and the first goes out as a new one starts
        let cast = offer(&game, fern, "produce_flame", "Produce Flame");
        accepted(take(&mut game, fern, "produce_flame", cast));
        assert!(
            said(&game)
                .iter()
                .any(|m| m.contains("The earlier flame goes out"))
        );
        return;
    }
    panic!("Fern never hit");
}

/// True Strike (SRD 5.2.1): "you make one attack with the weapon used in the
/// spell's casting. The attack uses your spellcasting ability for the attack
/// and damage rolls instead of using Strength or Dexterity ... it can be
/// Radiant damage or the weapon's normal damage type (your choice)", and
/// "extra Radiant damage when you reach levels 5 (1d6), 11 (2d6), and 17
/// (3d6)". Ilse, a wizard with a quarterstaff, Intelligence 17 and Strength 8,
/// strikes with her Intelligence in place of her Strength, and the
/// quarterstaff is as it was after.
#[test]
fn true_strike_attacks_with_the_spellcasting_ability_and_radiant_damage() {
    let defs = crypt_defs_with(
        "",
        (
            r#"step "cantrips" { chosen = [ray_of_frost, fire_bolt, light] }"#,
            r#"step "cantrips" { chosen = [ray_of_frost, fire_bolt, true_strike] }"#,
        ),
        "true_strike",
    );
    // The damage chosen, her level, and the d6s of extra Radiant damage
    for (damage, level, extra) in [("radiant", 5, 1), ("bludgeoning", 5, 1), ("radiant", 3, 0)] {
        let mut checked = false;
        for seed in 1..=40 {
            let mut game = Game::create_seeded(
                defs.clone(),
                MemoryStorage::default(),
                Box::new(FixedClock(0)),
                seed,
            )
            .unwrap();
            let ilse = id(&game, "ilse");
            let goblin = id(&game, "goblin_1");
            set_level(&mut game, ilse, "LEVEL", level);
            stand(&mut game, goblin, 2, 5);
            set_level(&mut game, goblin, "HP_MAX", 100);
            set_level(&mut game, goblin, "HP", 100);
            let Ok(Value::Entity(staff)) = game.attribute(ilse, "main_hand") else {
                panic!("no quarterstaff in her hand");
            };
            let (prof, int, strength) = (
                number(&game, ilse, "PROF"),
                number(&game, ilse, "INT_MOD"),
                number(&game, ilse, "STR_MOD"),
            );
            assert!(int > strength, "{int} {strength}");
            let plain = format!("(+{}", strength + prof);
            assert!(labels(&game, ilse, "attack")[0].contains(&plain));
            let mut strike = offer(&game, ilse, "true_strike", "True Strike with Quarterstaff");
            strike.insert("target".to_string(), Input::Entity(goblin));
            strike.insert(
                "damage".to_string(),
                Input::of(&Value::String(damage.into())),
            );
            accepted(take(&mut game, ilse, "true_strike", strike));
            // One attack, with Intelligence in place of Strength
            assert_eq!(last_bonus(&game, "attack"), int + prof);
            // The weapon is as it was
            assert!(!has(&game, staff, "true_struck"));
            assert_eq!(
                game.attribute(staff, "SPELL_ABILITY").unwrap(),
                Value::String(String::new())
            );
            set_level(&mut game, ilse, "ACTIONS", 1);
            assert!(labels(&game, ilse, "attack")[0].contains(&plain));
            let taken = damage_taken(&game);
            if taken.is_empty() {
                continue; // a miss
            }
            checked = true;
            // The weapon's die, its damage type as chosen, and Intelligence
            assert_eq!(part_of(&game, "damage", "bonus"), int);
            assert!(
                taken[0].contains(&format!("roll_tag.{damage}")),
                "{taken:?}"
            );
            let radiant = taken[0].matches("roll_tag.radiant").count();
            // Radiant: the die and its modifier, and the extra dice; the
            // staff's own type: the die and its modifier, and the extra dice
            // alone
            match (damage, extra) {
                ("radiant", 0) => assert_eq!(radiant, 2, "{taken:?}"),
                ("radiant", _) => assert_eq!(radiant, 3, "{taken:?}"),
                _ => {
                    assert_eq!(radiant, 1, "{taken:?}");
                    assert_eq!(
                        taken[0].matches("roll_tag.bludgeoning").count(),
                        2,
                        "{taken:?}"
                    );
                }
            }
            assert_eq!(
                damage_dice(&game).len(),
                1 + extra,
                "{:?}",
                damage_dice(&game)
            );
            break;
        }
        assert!(checked, "Ilse never hit with {damage} at {level}");
    }
}

/// True Strike uses the spellcasting ability "instead of using Strength or
/// Dexterity", so a finesse weapon does not take the better of them: Ilse with
/// a dagger and Intelligence below her Dexterity strikes with her Intelligence,
/// where the Attack action takes her Dexterity.
#[test]
fn true_strike_uses_the_spellcasting_ability_though_dexterity_is_better() {
    let defs = crypt_defs_with(
        "",
        (
            r#"step "cantrips" { chosen = [ray_of_frost, fire_bolt, light] }"#,
            r#"step "cantrips" { chosen = [ray_of_frost, fire_bolt, true_strike] }"#,
        ),
        "true_strike_finesse",
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let ilse = id(&game, "ilse");
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 2, 5);
    set_level(&mut game, ilse, "INT_BASE", 6);
    let wield = offer(&game, ilse, "wield", "Wield Dagger");
    accepted(take(&mut game, ilse, "wield", wield));
    let (prof, int, dex) = (
        number(&game, ilse, "PROF"),
        number(&game, ilse, "INT_MOD"),
        number(&game, ilse, "DEX_MOD"),
    );
    assert!(int < dex, "{int} {dex}");
    assert!(labels(&game, ilse, "attack")[0].contains(&format!("(+{}", dex + prof)));
    let mut strike = offer(&game, ilse, "true_strike", "True Strike with Dagger");
    strike.insert("target".to_string(), Input::Entity(goblin));
    strike.insert(
        "damage".to_string(),
        Input::of(&Value::String("radiant".into())),
    );
    accepted(take(&mut game, ilse, "true_strike", strike));
    assert_eq!(last_bonus(&game, "attack"), int + prof);
}

/// Fern, a druid with a quarterstaff, who knows Shillelagh, at 5th level.
fn fern_with_a_staff() -> String {
    DRUID
        .replace(
            "abilities   = [moonbeam, spike_growth, bless, bane, detect_poison_and_disease]",
            "abilities   = [shillelagh]",
        )
        .replace("LEVEL       = 3", "LEVEL       = 5")
        + r#"
entity "fern_staff" {
  definition = quarterstaff
  location   = fern
  holder     = "main_hand"
}
"#
}

/// Shillelagh (SRD 5.2.1): "A Club or Quarterstaff you are holding is imbued
/// ... you can use your spellcasting ability instead of Strength for the attack
/// and damage rolls ... the weapon's damage die becomes a d8" (d10 at 5th level,
/// d12 at 11th, 2d6 at 17th); it "can be Force damage or the weapon's normal
/// damage type (your choice)", and "ends early if you cast it again or if you
/// let go of the weapon". Fern's Wisdom is 16 and her Strength 10: with it her
/// attack is +3 higher, and a quarterstaff deals 1d10 and 3 Force, or
/// bludgeoning where she chooses.
#[test]
fn shillelagh_imbues_a_staff_with_wisdom_a_bigger_die_and_force() {
    let defs = crypt_defs_with(&fern_with_a_staff(), SEAT_FERN, "shillelagh");
    let (mut checked, mut toggled) = (false, false);
    for seed in 1..=40 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (fern, goblin, staff) = (
            id(&game, "fern"),
            id(&game, "goblin_1"),
            id(&game, "fern_staff"),
        );
        stand(&mut game, goblin, 5, 3);
        set_level(&mut game, goblin, "HP_MAX", 100);
        set_level(&mut game, goblin, "HP", 100);
        let (prof, wis, strength) = (
            number(&game, fern, "PROF"),
            number(&game, fern, "WIS_MOD"),
            number(&game, fern, "STR_MOD"),
        );
        assert!(wis > strength);
        assert!(labels(&game, fern, "attack")[0].contains(&format!("(+{}", strength + prof)));
        assert!(labels(&game, fern, "shillelagh_damage").is_empty());
        let cast = offer(&game, fern, "shillelagh", "Shillelagh on Quarterstaff");
        accepted(take(&mut game, fern, "shillelagh", cast));
        assert!(has(&game, staff, "shillelagh_imbued"));
        assert!(labels(&game, fern, "attack")[0].contains(&format!("(+{}", wis + prof)));
        let attack = offer(&game, fern, "attack", "Attack Goblin");
        accepted(take(&mut game, fern, "attack", attack));
        let taken = damage_taken(&game);
        if taken.is_empty() {
            continue; // a miss
        }
        checked = true;
        // The die and Wisdom, of Force
        assert_eq!(damage_dice(&game), ["1d10"]);
        assert_eq!(part_of(&game, "damage", "bonus"), wis);
        assert!(
            taken[0].contains("roll_tag.force") && !taken[0].contains("roll_tag.bludgeoning"),
            "{taken:?}"
        );
        // Or the staff's own type, as chosen
        let own = offer(
            &game,
            fern,
            "shillelagh_damage",
            "Shillelagh: deal bludgeoning",
        );
        accepted(take(&mut game, fern, "shillelagh_damage", own));
        assert!(labels(&game, fern, "shillelagh_damage")[0].contains("deal force"));
        for _ in 0..40 {
            set_level(&mut game, fern, "ACTIONS", 1);
            let attack = offer(&game, fern, "attack", "Attack Goblin");
            accepted(take(&mut game, fern, "attack", attack));
            let hits = damage_taken(&game);
            if hits.len() > taken.len() {
                let last = hits.last().unwrap();
                assert!(
                    last.contains("roll_tag.bludgeoning") && !last.contains("roll_tag.force"),
                    "{last}"
                );
                toggled = true;
                break;
            }
        }
        break;
    }
    assert!(checked && toggled, "Fern never hit");
}

/// Shillelagh's die by level, which a versatile weapon's bigger die in two
/// hands is too; it ends where the weapon is let go, or Shillelagh is cast
/// again on another; and it takes only a Club or a Quarterstaff.
#[test]
fn shillelaghs_die_grows_and_it_ends_as_the_weapon_is_let_go_or_it_is_cast_again() {
    let defs = crypt_defs_with(&fern_with_a_staff(), SEAT_FERN, "shillelagh_die");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let (fern, staff) = (id(&game, "fern"), id(&game, "fern_staff"));
    let die = |game: &Game<MemoryStorage>, who: EntityId| {
        (
            number(game, who, "DICE_COUNT"),
            number(game, who, "DICE_SIDES"),
            number(game, who, "VERSATILE"),
        )
    };
    assert_eq!(die(&game, staff), (1, 6, 8));
    for (level, expected) in [
        (1, (1, 8, 8)),
        (5, (1, 10, 10)),
        (11, (1, 12, 12)),
        (17, (2, 6, 6)),
    ] {
        set_level(&mut game, fern, "LEVEL", level);
        set_level(&mut game, fern, "BONUS_ACTIONS", 1);
        let cast = offer(&game, fern, "shillelagh", "Shillelagh on Quarterstaff");
        accepted(take(&mut game, fern, "shillelagh", cast));
        assert_eq!(die(&game, staff), expected, "at level {level}");
    }
    // Cast again, it is the one imbuing, not two
    assert_eq!(stacks(&game, staff, "shillelagh_imbued"), 1);
    // Let go of the staff and it is over, and a club takes it as well
    let away = Edit::Move {
        entity: staff,
        to: fern,
        holder: Some("pack".into()),
    };
    game.edit(away, None).unwrap();
    assert!(!has(&game, staff, "shillelagh_imbued"));
    assert_eq!(die(&game, staff), (1, 6, 8));
    hold(&mut game, fern, "club", "main_hand");
    let club = id(&game, "club_held");
    set_level(&mut game, fern, "BONUS_ACTIONS", 1);
    let cast = offer(&game, fern, "shillelagh", "Shillelagh on club");
    accepted(take(&mut game, fern, "shillelagh", cast));
    assert!(has(&game, club, "shillelagh_imbued"));
    // A club has no bigger die for two hands
    assert_eq!(die(&game, club), (2, 6, 0));
    // Let go of it, and it is over
    let away = Edit::Move {
        entity: club,
        to: fern,
        holder: Some("pack".into()),
    };
    game.edit(away, None).unwrap();
    assert!(!has(&game, club, "shillelagh_imbued"));
    assert_eq!(die(&game, club), (1, 4, 0));
    // No other weapon takes it
    hold(&mut game, fern, "dagger", "main_hand");
    set_level(&mut game, fern, "BONUS_ACTIONS", 1);
    assert!(labels(&game, fern, "shillelagh").is_empty());
}

/// Pyra, a wizard who knows Mage Armor and Misty Step, in a seat of her own.
const CASTER: &str = r#"
entity "pyra" {
  type         = character
  name         = "Pyra"
  location     = crypt
  at           = point(4, 3)
  INT_BASE     = 16
  LEVEL        = 5
  WIZARD_LEVEL = 5
  SLOTS        = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities    = [fire_bolt, mage_armor, misty_step]
}
"#;

/// The same for a wizard: Mage Armor with a slot, then Misty Step with
/// another, in the bonus action, is refused; a cantrip is not held; and
/// the cantrip after a slot's spell is allowed.
#[test]
fn a_wizard_casts_one_spell_with_a_slot_a_turn_and_any_cantrips() {
    let defs = crypt_defs_with(CASTER, SEAT_PYRA, "one_slot");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let pyra = id(&game, "pyra");
    let slots = slot(&game, pyra, 1);
    let mut cast = offer(&game, pyra, "mage_armor", "Mage Armor");
    cast.insert("level".to_string(), Input::of(&Value::whole(1)));
    let refused = game
        .actions_for(pyra)
        .into_iter()
        .filter(|o| o.action == "misty_step" || o.action == "fire_bolt")
        .map(|o| (o.action, o.unavailable))
        .collect::<Vec<_>>();
    assert!(refused.iter().all(|(_, u)| u.is_none()), "{refused:?}");
    accepted(take(&mut game, pyra, "mage_armor", cast));
    assert_eq!(slot(&game, pyra, 1), slots - 1);
    let after = game
        .actions_for(pyra)
        .into_iter()
        .filter(|o| o.action == "misty_step" || o.action == "fire_bolt")
        .map(|o| (o.action, o.unavailable))
        .collect::<Vec<_>>();
    for (action, unavailable) in &after {
        if action == "misty_step" {
            assert_eq!(
                unavailable.as_deref(),
                Some("Pyra has spent a spell slot on a spell this turn, and can spend only one.")
            );
        } else {
            assert_ne!(
                unavailable.as_deref(),
                Some("Pyra has spent a spell slot on a spell this turn, and can spend only one."),
                "a cantrip is held"
            );
        }
    }
}

/// "The Ritual version of a spell takes 10 minutes longer to cast than
/// normal" (SRD 5.2.1, Spellcasting): Detect Magic's action and 100 rounds of
/// 6 seconds, the 100 asked for at length on purpose, so an automatic GM
/// passes the ritual whole where it stops at 100 for a request made by
/// mistake.
#[test]
fn detect_magics_ritual_passes_under_an_automatic_gm() {
    let mut game = crypt(1);
    automatic(&mut game);
    let ilse = id(&game, "ilse");
    let given = offer(&game, ilse, "detect_magic_ritual", "Detect Magic (ritual");
    let before = game.world().time.now;
    accepted(take(&mut game, ilse, "detect_magic_ritual", given));
    assert_eq!(game.world().time.now - before, 101);
    assert!(game.time_request().is_none());
    // Concentration for its 10 minutes starts as the ritual ends
    assert!(has(&game, ilse, "detecting_magic"));
    assert!(
        !game
            .timeline()
            .unwrap()
            .iter()
            .any(|e| matches!(e.kind, EntryKind::Halted { .. })),
        "nothing halted"
    );
}

/// SRD 5.2.1's Detect Magic ritual: "The Ritual version of a spell takes 10
/// minutes longer", and the spell takes effect as it ends. The status is not
/// on during the ritual's rounds, and is on after them for the spell's 100.
#[test]
fn detect_magics_ritual_takes_effect_as_it_ends() {
    let mut game = crypt(1);
    automatic(&mut game);
    let ilse = id(&game, "ilse");
    let given = offer(&game, ilse, "detect_magic_ritual", "Detect Magic (ritual");
    let before = game.world().time.now;
    accepted(take(&mut game, ilse, "detect_magic_ritual", given));
    assert_eq!(game.world().time.now - before, 101);
    assert!(has(&game, ilse, "detecting_magic"), "on as it ends");
    // It lasts the spell's 100 rounds from then, not the ritual's 101 too
    let log = game.event_log();
    assert!(
        log.iter().any(|l| l.contains("finishes the ritual")),
        "{log:?}"
    );
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    let given = offer(&game, ilse, "detect_magic_ritual", "Detect Magic (ritual");
    accepted(take(&mut game, ilse, "detect_magic_ritual", given));
    assert!(!has(&game, ilse, "detecting_magic"), "not on during it");
    pass_time(&mut game);
    assert!(has(&game, ilse, "detecting_magic"), "on after it");
    accepted(game.advance_time(99).unwrap());
    assert!(has(&game, ilse, "detecting_magic"), "on at 99 rounds");
    accepted(game.advance_time(2).unwrap());
    assert!(!has(&game, ilse, "detecting_magic"), "off after 100");
}

/// SRD 5.2.1's Scorching Ray: "You hurl three fiery rays. You can hurl them
/// at one target within range or at several. Make a ranged spell attack for
/// each ray", and a slot above 2nd gives "one more ray for each slot level
/// above 2". The slot is asked for, the rays go where each is sent, and
/// each is its own attack.
#[test]
fn scorching_ray_asks_for_a_slot_and_splits_its_rays() {
    let rays = SORCERER.replace(
        "abilities      = [fire_bolt,",
        "abilities      = [scorching_ray, fire_bolt,",
    );
    let defs = crypt_defs_with(&rays, SEAT_SABLE, "scorching_split");
    let attacks_of = |game: &Game<MemoryStorage>, from: usize| -> usize {
        game.timeline().unwrap()[from..]
            .iter()
            .filter_map(|e| match &e.kind {
                EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "attack") => {
                    Some(())
                }
                _ => None,
            })
            .count()
    };
    for (level, count) in [(2, 3), (3, 4)] {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            1,
        )
        .unwrap();
        let sable = id(&game, "sable");
        let one = id(&game, "goblin_1");
        let two = id(&game, "goblin_2");
        // Each slot Sable has of 2nd level or more is offered
        let offered = labels(&game, sable, "scorching_ray");
        assert_eq!(
            offered,
            ["Scorching Ray (level 2)", "Scorching Ray (level 3)"]
        );
        let mut given = offer(
            &game,
            sable,
            "scorching_ray",
            &format!("Scorching Ray (level {level})"),
        );
        let targets: Vec<EntityId> = (0..count)
            .map(|n| if n % 2 == 0 { one } else { two })
            .collect();
        given.insert(
            "rays".to_string(),
            Input::List(targets.iter().map(|t| Input::Entity(*t)).collect()),
        );
        let before = game.timeline().unwrap().len();
        take(&mut game, sable, "scorching_ray", given);
        while game.prompt().is_some() {
            game.answer(false, Answerer::Player).unwrap();
        }
        let attacks = attacks_of(&game, before);
        assert_eq!(attacks, count, "level {level}");
        let slots = game
            .world()
            .entity(sable)
            .unwrap()
            .stored
            .get("SLOTS")
            .cloned();
        let left = |l: usize| match &slots {
            Some(Value::List(v)) => v[l].clone(),
            other => panic!("{other:?}"),
        };
        // One slot of the level cast at is spent: of 3 and 2, 2 and 1 are left
        assert_eq!(
            left(level - 1),
            Value::whole(if level == 2 { 2 } else { 1 })
        );
    }
}

/// SRD 5.2.1's Ritual Adept: "You can cast any spell as a Ritual if that
/// spell has the Ritual tag and the spell is in your spellbook. You needn't
/// have the spell prepared". Ilse, a wizard, performs Detect Magic's ritual
/// from her book with it unprepared; a cleric, who has no such feature, does
/// not, though she performs it with the spell prepared.
#[test]
fn ritual_adept_casts_an_unprepared_ritual_from_the_spellbook() {
    let mut game = crypt(1);
    automatic(&mut game);
    let ilse = id(&game, "ilse");
    // Prepared, the ritual is the usual one
    assert!(!labels(&game, ilse, "detect_magic_ritual").is_empty());
    assert!(labels(&game, ilse, "detect_magic_ritual_from_book").is_empty());
    after_a_long_rest(&mut game, ilse);
    let given = offer(&game, ilse, "unprepare_spell", "Unprepare Detect Magic");
    accepted(take(&mut game, ilse, "unprepare_spell", given));
    // Her lineage gives it too, always prepared, so only that ritual is left
    assert!(
        labels(&game, ilse, "detect_magic_ritual")
            .iter()
            .all(|l| !l.contains("from Wizard")),
        "{:?}",
        labels(&game, ilse, "detect_magic_ritual")
    );
    let given = offer(
        &game,
        ilse,
        "detect_magic_ritual_from_book",
        "Detect Magic (ritual",
    );
    let before = game.world().time.now;
    accepted(take(
        &mut game,
        ilse,
        "detect_magic_ritual_from_book",
        given,
    ));
    assert_eq!(game.world().time.now - before, 101);
    assert!(has(&game, ilse, "detecting_magic"));
    // No slot spent and nothing cast by the slot's rules, but for the one her
    // lineage gives
    assert!(
        labels(&game, ilse, "detect_magic")
            .iter()
            .all(|l| !l.contains("Wizard")),
        "{:?}",
        labels(&game, ilse, "detect_magic")
    );

    // A cleric has no Ritual Adept: her ritual is of a spell prepared
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    assert!(labels(&game, tamsin, "detect_magic_ritual_from_book").is_empty());
    let prepared = labels(&game, tamsin, "detect_magic_ritual");
    if !prepared.is_empty() {
        after_a_long_rest(&mut game, tamsin);
        let given = offer(&game, tamsin, "unprepare_spell", "Unprepare Detect Magic");
        accepted(take(&mut game, tamsin, "unprepare_spell", given));
    }
    assert!(labels(&game, tamsin, "detect_magic_ritual_from_book").is_empty());
    assert!(labels(&game, tamsin, "detect_magic_ritual").is_empty());
}

/// A spell held twice is offered once, with nothing said of where it is
/// from, where the copies are cast alike: Tamsin's Bless and Cure Wounds are
/// her domain's, always prepared, and the cleric's own, which she still has
/// prepared (a character made before the domain's copy freed hers), cast with
/// the same Wisdom, so the class's, which comes first, keeps the entries. A
/// spell held once says nothing of it either.
#[test]
fn a_spell_held_twice_is_offered_once_where_cast_alike() {
    let game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let labels = |action: &str| -> Vec<String> {
        game.actions_for(tamsin)
            .into_iter()
            .filter(|o| o.action == action)
            .map(|o| o.label)
            .collect()
    };
    assert_eq!(
        labels("bless"),
        ["Bless", "Bless at 2nd level (1 more target)"]
    );
    let cure = labels("cure_wounds");
    assert_eq!(cure.len(), 3, "{cure:?}");
    assert!(
        cure.contains(&"Cure Wounds on Ilse".to_string()),
        "{cure:?}"
    );
    assert!(cure.iter().all(|l| !l.contains("from")), "{cure:?}");
    let once = labels("command");
    assert!(once.iter().all(|l| !l.contains("from")), "{once:?}");
}

/// A character made before the domain's copy freed the class's, Tamsin of The
/// Crypt, has both ready. She sees Bless once, and may Unprepare her own after
/// a Long Rest, which is then not offered to Prepare again: it is hers
/// already, from her domain, and she prepares another in its place.
#[test]
fn an_existing_cleric_puts_away_her_wasted_copy_and_is_not_offered_it_again() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    assert_eq!(
        labels(&game, tamsin, "bless"),
        ["Bless", "Bless at 2nd level (1 more target)"]
    );
    after_a_long_rest(&mut game, tamsin);
    let given = offer(&game, tamsin, "unprepare_spell", "Unprepare Bless");
    accepted(take(&mut game, tamsin, "unprepare_spell", given));
    // Still offered once: now the domain's copy casts it
    assert_eq!(
        labels(&game, tamsin, "bless"),
        ["Bless", "Bless at 2nd level (1 more target)"]
    );
    // Not offered to prepare again, nor Cure Wounds, which she has twice
    let prepare = labels(&game, tamsin, "prepare_spell");
    assert!(
        prepare
            .iter()
            .all(|l| !l.contains("Bless") && !l.contains("Cure Wounds")),
        "{prepare:?}"
    );
}

/// Agonizing Blast adds the Charisma modifier to the cantrip it was taken
/// for (SRD 5.2.1: "Choose one of your known Warlock cantrips that deals
/// damage"), and to no other: here Poison Spray's 2d12 at 5th level.
#[test]
fn agonizing_blast_is_for_the_cantrip_it_was_taken_for() {
    for (invocation, plus) in [("agonizing_blast_poison_spray", 4), ("agonizing_blast", 0)] {
        let warlock = WARLOCK.replace(
            "[eldritch_blast, agonizing_blast]",
            &format!("[eldritch_blast, poison_spray, {invocation}]"),
        );
        let defs = crypt_defs_with(&warlock, ("crypt", "crypt"), invocation);
        let hit = (1..=40).find_map(|seed| {
            let mut game = Game::create_seeded(
                defs.clone(),
                MemoryStorage::default(),
                Box::new(FixedClock(0)),
                seed,
            )
            .unwrap();
            let vex = id(&game, "vex");
            let ogre = bring(&mut game, "ogre", 5, 3);
            let given = offer(&game, vex, "poison_spray", "Poison Spray at ogre");
            accepted(take(&mut game, vex, "poison_spray", given));
            let dice = game
                .timeline()
                .unwrap()
                .iter()
                .find_map(|e| match &e.kind {
                    EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "damage") => {
                        Some(record.parts[0].total.to_string().parse::<i64>().unwrap())
                    }
                    _ => None,
                })?;
            let lost = number(&game, ogre, "HP_MAX") - number(&game, ogre, "HP");
            Some((lost, dice))
        });
        let (lost, dice) = hit.expect("Vex never hit");
        assert_eq!(lost, dice + plus, "{invocation}");
    }
}

/// A scenario's `abilities = [...]` may still say a ranger's Hunter's Mark,
/// which Favored Enemy gives too: it is offered once.
#[test]
fn a_scenarios_hunters_mark_beside_the_features_is_offered_once() {
    let defs = crypt_defs_with(SMITERS, ("crypt", "crypt"), "rhea_once");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let (rhea, goblin) = (id(&game, "rhea"), id(&game, "goblin_1"));
    stand(&mut game, goblin, 6, 5);
    let marks: Vec<String> = labels(&game, rhea, "hunters_mark")
        .into_iter()
        .filter(|l| l.contains("Goblin warrior"))
        .collect();
    let mut once = marks.clone();
    once.dedup();
    assert!(!marks.is_empty() && marks == once, "{marks:?}");
}

/// A roll's total, as a whole number.
fn total(record: &RollRecord) -> i64 {
    record.total.to_string().parse().unwrap()
}

/// Brannoc with a Charisma well above his Intelligence and Wisdom, and his
/// spell save DC by Charisma.
fn charismatic(game: &mut Game<MemoryStorage>) -> i64 {
    let brannoc = id(game, "brannoc");
    for (ability, score) in [("CHA_BASE", 18), ("INT_BASE", 8), ("WIS_BASE", 8)] {
        set_level(game, brannoc, ability, score);
    }
    let charisma = number(game, brannoc, "CHA_MOD");
    let guess = number(game, brannoc, "INT_MOD").max(number(game, brannoc, "WIS_MOD"));
    assert!(charisma >= guess + 3, "{charisma} {guess}");
    8 + number(game, brannoc, "PROF") + charisma
}

/// Searing Smite (SRD 5.2.1): the burning target's saves are against the
/// caster's spell save DC, by Charisma for a paladin, not the better of
/// Intelligence and Wisdom.
#[test]
fn searing_smites_later_save_is_against_a_paladins_charisma() {
    let game_of = paladin("searing_smite", "searing_dc");
    for seed in 1..=120 {
        let mut game = game_of(seed);
        let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
        let dc = charismatic(&mut game);
        set_level(&mut game, goblin, "HP_MAX", 90);
        set_level(&mut game, goblin, "HP", 90);
        let level = |question: &str| {
            question
                .starts_with("Searing Smite on Goblin")
                .then(|| Inputs::from([("level".to_string(), Input::of(&Value::whole(1)))]))
        };
        if !brannoc_attacks(&mut game, level) || !has(&game, goblin, "seared") {
            continue;
        }
        let manual = Edit::Gm {
            mode: charming_rpg_dsl::model::GmMode::Manual,
        };
        game.edit(manual, None).unwrap();
        accepted(
            game.set_encounter(true, Some(vec![brannoc, goblin]))
                .unwrap(),
        );
        // Its turn may come first, or after Brannoc's
        if saves_with(&game, "con_save").is_empty() {
            accepted(game.end_turn(Some(brannoc), Answerer::Gm).unwrap());
        }
        let save = total(&last_roll(&game, "con_save"));
        assert_eq!(
            has(&game, goblin, "seared"),
            save < dc,
            "{save} against {dc}"
        );
        // One the guess would have let off
        if save < dc && save >= dc - 3 {
            return;
        }
    }
    panic!("no save fell between the two DCs");
}

/// Sleep (SRD 5.2.1): the second save is against the first one's DC, by the
/// ability it was cast with, here a low Intelligence, and not the caster's
/// better Wisdom.
#[test]
fn sleeps_second_save_is_against_the_dc_it_was_cast_with() {
    let game_of = paladin("sleep", "sleep_dc");
    for seed in 1..=120 {
        let mut game = game_of(seed);
        let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
        for (ability, score) in [("INT_BASE", 8), ("WIS_BASE", 18)] {
            set_level(&mut game, brannoc, ability, score);
        }
        let dc = 8 + number(&game, brannoc, "PROF") + number(&game, brannoc, "INT_MOD");
        let mut given = offer(&game, brannoc, "sleep", &format!("Sleep (DC {dc})"));
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        given.insert(
            "burst".to_string(),
            Input::Area {
                area: Point::whole(7, 3).unwrap(),
                shape: None,
                version: None,
            },
        );
        accepted(take(&mut game, brannoc, "sleep", given));
        if !has(&game, goblin, "drowsy") {
            continue;
        }
        pass_time(&mut game);
        let line = said(&game)
            .into_iter()
            .find(|l| {
                l.starts_with("Goblin warrior shakes off")
                    || l.starts_with("Goblin warrior falls asleep")
            })
            .unwrap();
        // The other goblin saves as well, so this one's is read from its line
        let said = line.split_once(": ").unwrap().1;
        let save: i64 = said.split_once(' ').unwrap().0.parse().unwrap();
        assert_eq!(
            has(&game, goblin, "asleep"),
            save < dc,
            "{line} against {dc}"
        );
        // One the guess would have put to sleep
        if save >= dc && save < dc + 3 {
            return;
        }
    }
    panic!("no save fell between the two DCs");
}
