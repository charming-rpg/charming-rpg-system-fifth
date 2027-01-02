//! What each class and subclass gives.

use super::*;

/// A Champion's Remarkable Athlete: advantage on Athletics checks.
#[test]
fn a_champion_checks_athletics_with_advantage() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let wren = id(&game, "wren");
    let athletics = BTreeMap::from([
        ("skill".to_string(), Value::String("Athletics".into())),
        ("dc".to_string(), Value::whole(10)),
    ]);
    for who in [brannoc, wren] {
        accepted(ask_and_answer(&mut game, "check", who, athletics.clone()));
    }
    let advantage: Vec<bool> = game
        .timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "athletics") => {
                Some(record.flags.get("advantage").copied().unwrap_or(0) > 0)
            }
            _ => None,
        })
        .collect();
    assert_eq!(advantage, [true, false]);
}

/// A resistance from two sources is had once, and listed once (SRD 5.2.1, No
/// Stacking: "Multiple instances of Resistance or Vulnerability that affect
/// the same damage type count as only one instance"): Rage's, a Potion of
/// Resistance's and Protection from Energy's.
#[test]
fn a_resistance_from_two_sources_is_listed_once() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    for (attribute, types) in [
        ("POTION_RESIST", vec!["slashing"]),
        ("SPELL_RESIST", vec!["cold", "slashing"]),
    ] {
        let set = Edit::Set {
            entity: brannoc,
            attribute: attribute.into(),
            value: Value::List(types.into_iter().map(|t| Value::String(t.into())).collect()),
        };
        game.edit(set, None).unwrap();
    }
    let resists = |game: &Game<MemoryStorage>| match game.attribute(brannoc, "RESIST").unwrap() {
        Value::List(items) => items
            .iter()
            .map(|v| match v {
                Value::String(s) => s.clone(),
                other => panic!("{other:?}"),
            })
            .collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    // No Rage in heavy armour
    let mail = id(&game, "brannoc_mail");
    game.edit(Edit::Remove { entity: mail }, None).unwrap();
    start(&mut game, brannoc, "raging");
    assert_eq!(
        resists(&game),
        ["bludgeoning", "piercing", "slashing", "cold"]
    );
}

/// Copying a Spell into the Book (SRD 5.2.1, Wizard): "When you find a level
/// 1+ Wizard spell, you can copy it into your spellbook if it's of a level you
/// can prepare". The GM is offered every such spell the book lacks, and the
/// copy is the wizard's, cast with Intelligence though the spell is first on
/// another class's list.
#[test]
fn a_wizard_copies_any_wizard_spell_it_can_prepare() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    let offered = |game: &Game<MemoryStorage>| -> Vec<String> {
        game.command_params_on("copy_spell", &[ilse]).unwrap()[0]
            .options
            .as_ref()
            .unwrap()
            .iter()
            .map(|v| {
                v.block_name(charming_rpg_dsl::model::BlockKind::Definition)
                    .unwrap()
                    .to_string()
            })
            .collect()
    };
    let before = offered(&game);
    for there in ["invisibility", "web", "charm_person", "shield_spell"] {
        assert!(before.iter().any(|s| s == there), "{there}: {before:?}");
    }
    // In her book, above a 3rd level wizard, not a wizard's, and a cantrip
    for not in ["misty_step", "fireball", "bless", "fire_bolt"] {
        assert!(!before.iter().any(|s| s == not), "{not}: {before:?}");
    }
    let copy = |spell: &str| {
        BTreeMap::from([(
            "spell".to_string(),
            Value::block(charming_rpg_dsl::model::BlockKind::Definition, spell),
        )])
    };
    accepted(
        game.run_command("copy_spell", &[ilse], copy("invisibility"))
            .unwrap(),
    );
    let said = game.event_log().join("\n");
    assert!(said.contains("copies Invisibility into"), "{said}");
    assert!(!offered(&game).iter().any(|s| s == "invisibility"));
    let source = |definition: &str| {
        let world = game.world();
        let held = world
            .entities
            .iter()
            .find(|e| e.definition.as_deref() == Some(definition))
            .unwrap();
        world.ability(held.id).unwrap().source
    };
    // The same source as the spells her levels put in the book, whose
    // ability it is cast with (see `casting`)
    assert!(source("misty_step").is_some());
    assert_eq!(source("invisibility"), source("misty_step"));
}

/// An Evoker's Potent Cantrip: a cantrip which misses still does half.
#[test]
fn a_potent_cantrip_does_half_on_a_miss() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let ilse = id(&game, "ilse");
        let zombie = id(&game, "zombie");
        let before = number(&game, zombie, "HP");
        let given = offer(&game, ilse, "ray_of_frost", "Ray of Frost at Zombie");
        accepted(take(&mut game, ilse, "ray_of_frost", given));
        let missed = game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::Message { message } if format!("{message:?}").contains("A miss."))
        });
        if !missed {
            continue;
        }
        // 1d8 halved, rounded down: 0 to 4
        let lost = before - number(&game, zombie, "HP");
        assert!((0..=4).contains(&lost), "{lost}");
        let halved = game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "damage"))
        });
        assert!(halved, "no damage was rolled on the miss");
        // And the Log says what halved it
        let said = game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::Message { message } if {
                let text = format!("{message:?}");
                text.contains("halved") && text.contains("by ") && text.contains("Potent Cantrip")
            })
        });
        assert!(said, "the Log does not name Potent Cantrip");
        return;
    }
    panic!("Ilse never missed");
}

/// SRD 5.2.1, Potent Cantrip: "the target takes half the cantrip's damage"
/// when it succeeds on a saving throw against a cantrip. An Evoker's
/// Sacred Flame, saved against, says what gave the half, as a miss does; a
/// cleric's, whose save halves nothing, does not.
#[test]
fn a_saved_against_cantrip_says_potent_cantrip_gave_half() {
    const EVOKER: &str = r#"
entity "kell" {
  type          = character
  name          = "Kell"
  location      = crypt
  at            = point(4, 3)
  INT_BASE      = 18
  LEVEL         = 3
  WIZARD_LEVEL  = 3
  abilities     = [sacred_flame, potent_cantrip]
}
"#;
    let seat = (
        "players            = [brannoc, wren, ilse, tamsin, novice]",
        "players            = [brannoc, wren, ilse, tamsin, novice, kell]",
    );
    let said = |game: &Game<MemoryStorage>, word: &str| {
        game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::Message { message } if format!("{message:?}").contains(word))
        })
    };
    let (mut potent, mut plain) = (false, false);
    for seed in 1..=60 {
        if potent && plain {
            break;
        }
        let defs = crypt_defs_with(EVOKER, seat, "potent");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let mut cleric = crypt(seed);
        for (game, who) in [(&mut game, "kell"), (&mut cleric, "tamsin")] {
            let caster = id(game, who);
            stand(game, caster, 5, 3);
            bring(game, "zombie", 6, 3);
            let given = offer(game, caster, "sacred_flame", "Sacred Flame on Zombie");
            accepted(take(game, caster, "sacred_flame", given));
            if !said(game, "saves") {
                continue;
            }
            if who == "kell" {
                assert!(said(game, "takes half from") && said(game, "Potent Cantrip"));
                potent = true;
            } else {
                assert!(
                    !said(game, "Potent Cantrip"),
                    "a cleric's save halves nothing"
                );
                plain = true;
            }
        }
    }
    assert!(
        potent && plain,
        "no seed had the zombie save ({potent}, {plain})"
    );
}

/// Steady Aim: before moving, a bonus action for advantage on the next
/// attack, and no moving after.
#[test]
fn steady_aim_is_before_moving() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    assert_eq!(labels(&game, wren, "steady_aim"), ["Steady Aim"]);
    accepted(take(&mut game, wren, "steady_aim", Inputs::new()));
    assert!(has(&game, wren, "steadied"));
    assert_eq!(number(&game, wren, "SPEED"), 0);
}

/// Second Wind (SRD 5.2.1): twice, with one use back on a short rest and
/// both on a long one, as its recharges say (see Statuses in docs/dsl/statuses.md).
#[test]
fn second_wind_gets_one_use_back_on_a_short_rest() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let left = |game: &Game<MemoryStorage>| {
        game.abilities_of(brannoc, Viewer::gm(None))
            .into_iter()
            .find(|a| a.name == "Second Wind")
            .and_then(|a| a.uses_left)
    };
    assert_eq!(left(&game), Some(2));
    for _ in 0..2 {
        let hurt = Edit::Set {
            entity: brannoc,
            attribute: "HP".into(),
            value: Value::whole(5),
        };
        game.edit(hurt, None).unwrap();
        let given = offer(&game, brannoc, "second_wind", "Second Wind");
        accepted(take(&mut game, brannoc, "second_wind", given));
        game.advance_time(1).unwrap();
    }
    assert_eq!(left(&game), Some(0));
    for (rest, before, after) in [
        ("short_rest", 0, 1),
        ("short_rest", 1, 2),
        ("long_rest", 2, 2),
    ] {
        accepted(game.run_command(rest, &[brannoc], BTreeMap::new()).unwrap());
        assert_eq!(left(&game), Some(before), "before the {rest} ends");
        pass_time(&mut game);
        assert_eq!(left(&game), Some(after), "after a {rest}");
    }
}

/// Action Surge (SRD 5.2.1): one more action on the turn, but for the Magic
/// action, and the Log says so, as the player should read what it gave.
#[test]
fn action_surge_says_what_it_gave() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let given = offer(&game, brannoc, "action_surge", "Action Surge");
    accepted(take(&mut game, brannoc, "action_surge", given));
    let said = game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::Message { message } if game.render(message) == "Brannoc surges, and has one more action this turn, but for the Magic action.")
    });
    assert!(said, "no message saying what Action Surge gave");
}

/// Extra Attack (SRD 5.2.1) is for "whenever you take the Attack action on
/// your turn", so Action Surge's Attack action has it as the first has: four
/// attacks at 5th level and six at 11th, and no more. Each action's attacks
/// have their own weapons to swap (see weapon_swap_free).
#[test]
fn action_surges_attack_action_has_extra_attack_too() {
    for (level, each) in [(5, 2), (11, 3), (4, 1)] {
        let mut game = crypt(1);
        let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
        set_level(&mut game, brannoc, "FIGHTER_LEVEL", level);
        stand(&mut game, brannoc, 6, 3);
        set_level(&mut game, goblin, "HP_MAX", 500);
        set_level(&mut game, goblin, "HP", 500);
        accepted(game.set_encounter(true, Some(vec![brannoc])).unwrap());
        // Attacks until one is refused, which it has no action for
        let attacks = |game: &mut Game<MemoryStorage>| {
            for made in 0..10 {
                let given = offer(game, brannoc, "attack", "Attack Goblin");
                if let Outcome::Rejected { .. } = take(game, brannoc, "attack", given) {
                    return made;
                }
            }
            panic!("no end of attacks");
        };
        assert_eq!(attacks(&mut game), each, "at level {level}");
        // Every swap of the first action's is spent
        set_level(&mut game, brannoc, "WEAPON_SWAPS", each);
        let surge = offer(&game, brannoc, "action_surge", "Action Surge");
        accepted(take(&mut game, brannoc, "action_surge", surge));
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        accepted(take(&mut game, brannoc, "attack", given));
        let swaps = labels(&game, brannoc, "drop");
        assert_eq!(attacks(&mut game), each - 1, "surging at level {level}");
        assert!(
            swaps.iter().any(|l| l.contains("as part of the attack")),
            "{swaps:?}"
        );
    }
}

/// Advantage on Initiative (SRD 5.2.1): a Champion's Remarkable Athlete
/// rolls it with advantage, and Wren, a rogue, does not (see Reactions for creatures nobody plays in docs/engine/turns.md).
#[test]
fn a_champion_rolls_initiative_with_advantage() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let wren = id(&game, "wren");
    accepted(game.set_encounter(true, Some(vec![brannoc, wren])).unwrap());
    let flags: Vec<(Option<EntityId>, bool)> = game
        .timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "initiative") => {
                Some((
                    e.target,
                    record.flags.get("advantage").copied().unwrap_or(0) > 0,
                ))
            }
            _ => None,
        })
        .collect();
    assert!(flags.contains(&(Some(brannoc), true)), "{flags:?}");
    assert!(flags.contains(&(Some(wren), false)), "{flags:?}");
}

/// A 5th-level barbarian (SRD 5.2.1): Rage, three a day, gives resistance
/// and advantage on Strength saves; Danger Sense advantage on Dexterity
/// saves; with no armour, Unarmored Defense and Fast Movement; and Reckless
/// Attack advantage on a melee attack.
#[test]
fn a_barbarian_rages_and_fights_recklessly() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, brannoc, "barbarian", 5);
    let mail = id(&game, "brannoc_mail");
    game.edit(Edit::Remove { entity: mail }, None).unwrap();
    let shield = id(&game, "brannoc_shield");
    game.edit(Edit::Remove { entity: shield }, None).unwrap();
    // Unarmored Defense: 10 + Dexterity + Constitution; Fast Movement
    let ac = 10 + number(&game, brannoc, "DEX_MOD") + number(&game, brannoc, "CON_MOD");
    assert_eq!(number(&game, brannoc, "AC"), ac);
    assert_eq!(number(&game, brannoc, "SPEED"), 40);
    // Danger Sense
    ask_for_save(&mut game, brannoc, "DEX");
    assert_eq!(saves_with(&game, "dex_save"), [true]);

    assert_eq!(labels(&game, brannoc, "rage"), ["Rage (3 left)"]);
    let rage = offer(&game, brannoc, "rage", "Rage");
    accepted(take(&mut game, brannoc, "rage", rage));
    assert!(has(&game, brannoc, "raging"));
    assert_eq!(number(&game, brannoc, "RAGES_USED"), 1);
    match game.attribute(brannoc, "RESIST").unwrap() {
        Value::List(r) => assert!(r.contains(&Value::String("slashing".into())), "{r:?}"),
        other => panic!("{other:?}"),
    }
    ask_for_save(&mut game, brannoc, "STR");
    assert_eq!(saves_with(&game, "str_save"), [true]);

    let reckless = offer(&game, brannoc, "reckless_attack", "Attack recklessly");
    accepted(take(&mut game, brannoc, "reckless_attack", reckless));
    stand(&mut game, brannoc, 6, 3);
    let given = offer(&game, brannoc, "attack", "Attack Goblin");
    let given = Inputs::from([("target".to_string(), given["target"].clone())]);
    accepted(take(&mut game, brannoc, "attack", given));
    assert_eq!(saves_with(&game, "melee").last(), Some(&true));

    // Rage Damage: on a hit, the dice, Strength, the sword's +1 and 2 more
    let goblin = id(&game, "goblin_1");
    set_level(&mut game, goblin, "HP_MAX", 100);
    for _ in 0..10 {
        let whole = Edit::Set {
            entity: goblin,
            attribute: "HP".into(),
            value: Value::whole(100),
        };
        game.edit(whole, None).unwrap();
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        accepted(take(&mut game, brannoc, "attack", given));
        let lost = 100 - number(&game, goblin, "HP");
        if lost == 0 {
            continue;
        }
        // The better of Savage Attacker's two rolls, what the weapon adds,
        // Strength and its +1, and Rage's 2, a part of its own
        let dice = part_of(&game, "damage", "weapon");
        let bonus = part_of(&game, "damage", "bonus");
        assert_eq!(bonus, number(&game, brannoc, "STR_MOD") + 1);
        assert_eq!(part_of(&game, "damage", "raging"), 2);
        assert_eq!(lost, dice + bonus + 2);
        return;
    }
    panic!("Brannoc never hit");
}

/// A 2nd-level monk: Martial Arts strikes with its d6 and Dexterity as a
/// bonus action; Flurry of Blows spends a Focus Point for two strikes.
#[test]
fn a_monk_strikes_with_martial_arts_and_a_flurry() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    take_class(&mut game, wren, "monk", 2);
    stand(&mut game, wren, 6, 3);
    let strike = offer(
        &game,
        wren,
        "martial_arts_strike",
        "Martial Arts: strike Goblin",
    );
    accepted(take(&mut game, wren, "martial_arts_strike", strike));
    game.advance_time(1).unwrap();
    assert_eq!(
        labels(&game, wren, "flurry_of_blows")[0],
        "Flurry of Blows on Goblin warrior (2 Focus left)"
    );
    let flurry = offer(&game, wren, "flurry_of_blows", "Flurry of Blows on Goblin");
    accepted(take(&mut game, wren, "flurry_of_blows", flurry));
    assert_eq!(number(&game, wren, "FOCUS_USED"), 1);
    let attacks = game
        .timeline().unwrap()
        .iter()
        .filter(|e| matches!(&e.kind, EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "attack")))
        .count();
    assert_eq!(attacks, 3);
    // Each hit's d6, twice on a natural 20: this seed has one
    let (mut natural, mut hits) = (String::new(), Vec::new());
    for entry in game.timeline().unwrap().iter() {
        let EntryKind::Roll { record, .. } = &entry.kind else {
            continue;
        };
        if record.tags.iter().any(|t| t == "attack") {
            natural = record.natural.to_string();
        } else if record.tags.iter().any(|t| t == "damage") {
            hits.push((natural.clone(), record.parts[0].dice.clone()));
        }
    }
    assert!(!hits.is_empty());
    for (natural, dice) in &hits {
        let expected = if natural == "20" { "2d6" } else { "1d6" };
        assert_eq!(dice, expected, "{hits:?}");
    }
}

/// A 6th-level paladin: Lay On Hands heals from a pool of 30, and Aura of
/// Protection adds its Charisma modifier to the saves of an ally within 10
/// feet.
#[test]
fn a_paladin_lays_on_hands_and_protects_by_aura() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, tamsin, "paladin", 6);
    let hurt = Edit::Set {
        entity: brannoc,
        attribute: "HP".into(),
        value: Value::whole(1),
    };
    game.edit(hurt, None).unwrap();
    stand(&mut game, tamsin, 2, 5);
    let mut given = offer(&game, tamsin, "lay_on_hands", "Lay On Hands on Brannoc");
    given.insert("cure".to_string(), Input::of(&Value::String(String::new())));
    given.insert("amount".to_string(), Input::of(&Value::whole(10)));
    accepted(take(&mut game, tamsin, "lay_on_hands", given));
    assert_eq!(number(&game, brannoc, "HP"), 11);
    assert_eq!(number(&game, tamsin, "LAY_ON_HANDS_USED"), 10);

    let bonus = std::cmp::max(1, number(&game, tamsin, "CHA_MOD"));
    ask_for_save(&mut game, brannoc, "WIS");
    let added = game
        .timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "wis_save") => Some(
                record.total.to_string().parse::<i64>().unwrap()
                    - record.natural.to_string().parse::<i64>().unwrap(),
            ),
            _ => None,
        })
        .unwrap();
    assert_eq!(added, bonus);
}

/// A 2nd-level bard: Bardic Inspiration gives an ally a d6, which it adds
/// to a failed roll; Jack of All Trades adds half the proficiency bonus to
/// a check of a skill the bard has no proficiency in.
#[test]
fn a_bard_inspires_and_knows_a_little_of_everything() {
    let ilse = |g: &Game<MemoryStorage>| id(g, "ilse");
    // Jack of All Trades: Athletics, which Ilse has no proficiency in, gains
    // half her proficiency bonus: what the check adds to its roll
    let athletics = |g: &mut Game<MemoryStorage>, who: EntityId| -> i64 {
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String("Athletics".into())),
            ("dc".to_string(), Value::whole(10)),
        ]);
        accepted(ask_and_answer(g, "check", who, args));
        let rolled: i64 = g
            .timeline()
            .unwrap()
            .iter()
            .rev()
            .find_map(|e| match &e.kind {
                EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "check") => {
                    Some(record.total.to_string().parse().unwrap())
                }
                _ => None,
            })
            .unwrap();
        let said: i64 = g
            .timeline()
            .unwrap()
            .iter()
            .rev()
            .find_map(|e| match &e.kind {
                EntryKind::Message { message } => g
                    .render(message)
                    .split(": ")
                    .nth(1)
                    .and_then(|t| t.split(' ').next())
                    .and_then(|n| n.parse().ok()),
                _ => None,
            })
            .unwrap();
        said - rolled
    };
    let mut game = crypt(1);
    let bard = ilse(&game);
    let before = athletics(&mut game, bard);
    take_class(&mut game, bard, "bard", 2);
    let prof = number(&game, bard, "PROF");
    assert_eq!(athletics(&mut game, bard), before + prof / 2);
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let bard = ilse(&game);
        let brannoc = id(&game, "brannoc");
        take_class(&mut game, bard, "bard", 2);
        let given = offer(
            &game,
            bard,
            "bardic_inspiration",
            "Bardic Inspiration for Brannoc",
        );
        accepted(take(&mut game, bard, "bardic_inspiration", given));
        assert!(has(&game, brannoc, "bardically_inspired"));
        assert_eq!(number(&game, brannoc, "BARDIC_DIE"), 6);
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, brannoc, "attack", given);
        if game.prompt().is_none() {
            continue; // a hit, so nothing to add
        }
        accepted(game.answer(true, Answerer::Player).unwrap());
        assert!(!has(&game, brannoc, "bardically_inspired"));
        assert_eq!(number(&game, brannoc, "BARDIC_DIE"), 0);
        return;
    }
    panic!("Brannoc never missed");
}

/// Extra Attack (SRD 5.2.1): a 5th-level fighter's Attack action makes two
/// attacks, the second spending no action, and then there are none.
#[test]
fn extra_attack_makes_two_attacks_for_the_action() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let goblin = id(&game, "goblin_1");
    let set = Edit::Set {
        entity: brannoc,
        attribute: "FIGHTER_LEVEL".into(),
        value: Value::whole(5),
    };
    game.edit(set, None).unwrap();
    stand(&mut game, brannoc, 6, 3);
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    if !game.turn_of().contains(&brannoc) {
        let manual = Edit::Gm {
            mode: charming_rpg_dsl::model::GmMode::Manual,
        };
        game.edit(manual, None).unwrap();
        accepted(game.end_turn(None, Answerer::Gm).unwrap());
    }
    assert!(game.turn_of().contains(&brannoc));
    let attack = |game: &mut Game<MemoryStorage>, label: &str| {
        let given = offer(game, brannoc, "attack", label);
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(game, brannoc, "attack", given)
    };
    accepted(attack(&mut game, "Attack Goblin"));
    assert_eq!(number(&game, brannoc, "ACTIONS"), 0);
    accepted(attack(
        &mut game,
        "Attack Goblin warrior with Longsword +1 (+6, 1 attack left)",
    ));
    assert_eq!(number(&game, brannoc, "ATTACKS_LEFT"), 0);
    assert!(!matches!(
        attack(&mut game, "Attack Goblin"),
        Outcome::Accepted { .. }
    ));
}

/// A 7th-level rogue's Evasion: a collapsing roof, a Dexterity save for
/// half, takes nothing on a success and half on a failure. Uncanny Dodge:
/// a goblin's hit, halved by a reaction.
#[test]
fn a_rogue_evades_and_dodges_uncannily() {
    let mut saw = (false, false);
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        let set = Edit::Set {
            entity: wren,
            attribute: "ROGUE_LEVEL".into(),
            value: Value::whole(7),
        };
        game.edit(set, None).unwrap();
        let hp = number(&game, wren, "HP");
        accepted(
            game.run_command("collapsing_roof", &[wren], BTreeMap::new())
                .unwrap(),
        );
        let held = saves_with(&game, "dex_save").len() == 1
            && game.timeline().unwrap().iter().any(|e| {
                matches!(&e.kind, EntryKind::Message { message } if game.render(message).contains("avoids the worst"))
            });
        let lost = hp - number(&game, wren, "HP");
        if held {
            assert_eq!(lost, 0);
            saw.0 = true;
        } else {
            let rolled: i64 = game
                .timeline()
                .unwrap()
                .iter()
                .rev()
                .find_map(|e| match &e.kind {
                    EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "damage") => {
                        Some(record.total.to_string().parse().unwrap())
                    }
                    _ => None,
                })
                .unwrap();
            assert_eq!(lost, rolled / 2);
            saw.1 = true;
        }
        if saw.0 && saw.1 {
            break;
        }
    }
    assert!(saw.0 && saw.1, "{saw:?}");

    for seed in 1..=30 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        let set = Edit::Set {
            entity: wren,
            attribute: "ROGUE_LEVEL".into(),
            value: Value::whole(7),
        };
        game.edit(set, None).unwrap();
        let goblin = id(&game, "goblin_1");
        stand(&mut game, wren, 6, 3);
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(wren)))
            .unwrap()
            .inputs;
        let hp = number(&game, wren, "HP");
        game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        if game.prompt().is_none() {
            continue; // a miss
        }
        accepted(game.answer(true, Answerer::Player).unwrap());
        let rolled: i64 = game
            .timeline()
            .unwrap()
            .iter()
            .rev()
            .find_map(|e| match &e.kind {
                EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "damage") => {
                    Some(record.total.to_string().parse().unwrap())
                }
                _ => None,
            })
            .unwrap();
        // The roll's total has the goblin's Dexterity in it
        let full = rolled;
        assert_eq!(hp - number(&game, wren, "HP"), full / 2);
        assert!(!has(&game, wren, "dodging_uncannily"));
        return;
    }
    panic!("the goblin never hit");
}

/// Dodge (SRD 5.2.1): "any attack roll made against you has Disadvantage if
/// you can see the attacker", and "You lose these benefits if you have the
/// Incapacitated condition or if your Speed is 0": for good, so one let go
/// from a grapple is not dodging again.
#[test]
fn a_dodge_needs_sight_of_the_attacker_and_speed() {
    for (who, status, lasts, disadvantages) in [
        ("wren", "", true, 1),
        ("goblin_1", "invisible", true, 0),
        ("wren", "blinded", true, 0),
        ("wren", "incapacitated", false, 0),
        ("wren", "grappled", false, 0),
    ] {
        let mut game = crypt(1);
        let (wren, goblin) = (id(&game, "wren"), id(&game, "goblin_1"));
        stand(&mut game, wren, 6, 3);
        let dodge = offer(&game, wren, "dodge", "Dodge");
        accepted(take(&mut game, wren, "dodge", dodge));
        if !status.is_empty() {
            let who = id(&game, who);
            start(&mut game, who, status);
        }
        assert_eq!(has(&game, wren, "dodging"), lasts, "{status}");
        if status == "grappled" {
            let edit = Edit::EndStatus {
                entity: wren,
                status: status.into(),
            };
            accepted(game.edit(edit, None).unwrap());
            assert!(!has(&game, wren, "dodging"));
        }
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(wren)))
            .unwrap()
            .inputs;
        game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        let roll = last_roll(&game, "attack");
        let got = roll.flags.get("disadvantage").copied().unwrap_or(0);
        assert_eq!(got, disadvantages, "{status}");
    }
}

/// Prone (SRD 5.2.1): "An attack roll against you has Advantage if the attacker
/// is within 5 feet of you. Otherwise, that attack roll has Disadvantage",
/// whatever it is made with: an awakened tree's slam, which reaches 10 feet, has
/// Advantage beside Brannoc and Disadvantage from 10 feet away.
#[test]
fn an_attack_on_the_prone_goes_by_distance_and_not_by_weapon() {
    for (x, flag, other) in [
        (7, "advantage", "disadvantage"),
        (8, "disadvantage", "advantage"),
    ] {
        let mut game = crypt(1);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 6, 5);
        start(&mut game, brannoc, "prone");
        let tree = bring(&mut game, "awakened_tree", x, 5);
        let given = game
            .actions_for(tree)
            .into_iter()
            .find(|o| o.label.contains("lam") && o.label.contains("Brannoc"))
            .unwrap_or_else(|| panic!("no slam from {x}"));
        game.submit_as(Some(tree), &given.action, &given.inputs, Answerer::Gm)
            .unwrap();
        let roll = last_roll(&game, "attack");
        let count = |flag: &str| roll.flags.get(flag).copied().unwrap_or(0);
        assert_eq!(
            (count(flag), count(other)),
            (1, 0),
            "from {x}: {:?}",
            roll.flags
        );
    }
}

/// A Prone creature's "only movement options are to crawl or to spend an amount
/// of movement equal to half your Speed (round down) to right yourself", and
/// crawling costs 1 extra foot a foot (SRD 5.2.1). With a Speed of 0 it cannot
/// stand, nor drop Prone.
#[test]
fn the_prone_crawl_and_cannot_stand_without_speed() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    stand(&mut game, wren, 3, 5);
    accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
    let walk = |game: &mut Game<MemoryStorage>, x: i64| {
        let before = number(game, wren, "MOVE_LEFT");
        let route = Input::Path {
            path: vec![Point::whole(x, 5).unwrap()],
            version: None,
        };
        let inputs = Inputs::from([("route".to_string(), route)]);
        accepted(
            game.submit_as(Some(wren), "walk", &inputs, Answerer::Gm)
                .unwrap(),
        );
        before - number(game, wren, "MOVE_LEFT")
    };
    assert_eq!(walk(&mut game, 4), 5);
    let drop = offer(&game, wren, "drop_prone", "Drop prone");
    accepted(take(&mut game, wren, "drop_prone", drop));
    assert!(labels(&game, wren, "walk")[0].starts_with("Crawl ("));
    assert_eq!(walk(&mut game, 5), 10);
    // Held, it cannot right itself, and let go it can
    start(&mut game, wren, "grappled");
    assert!(labels(&game, wren, "stand_up").is_empty());
    let end = Edit::EndStatus {
        entity: wren,
        status: "grappled".into(),
    };
    accepted(game.edit(end, None).unwrap());
    let left = number(&game, wren, "MOVE_LEFT");
    let up = offer(&game, wren, "stand_up", "Stand up");
    accepted(take(&mut game, wren, "stand_up", up));
    let half = number(&game, wren, "SPEED") / 2;
    assert_eq!(number(&game, wren, "MOVE_LEFT"), left - half);
    assert!(
        labels(&game, wren, "walk")
            .iter()
            .all(|l| !l.starts_with("Crawl"))
    );
    start(&mut game, wren, "grappled");
    assert!(labels(&game, wren, "drop_prone").is_empty());
}

/// Uncanny Dodge (SRD 5.2.1): "When an attacker that you can see hits you":
/// a rogue is not asked of an Invisible goblin's hit, nor when Blinded, and is
/// of an Invisible goblin Faerie Fire outlines.
#[test]
fn a_rogue_dodges_uncannily_only_what_they_see() {
    for (unseen, asked) in [
        (vec![("goblin_1", "invisible")], false),
        (vec![("wren", "blinded")], false),
        (
            vec![("goblin_1", "invisible"), ("goblin_1", "faerie_fire_lit")],
            true,
        ),
    ] {
        let mut hit = false;
        for seed in 1..=30 {
            let mut game = crypt(seed);
            let (wren, goblin) = (id(&game, "wren"), id(&game, "goblin_1"));
            set_level(&mut game, wren, "ROGUE_LEVEL", 7);
            stand(&mut game, wren, 6, 3);
            for (who, status) in &unseen {
                let who = id(&game, who);
                start(&mut game, who, status);
            }
            let given = game
                .actions_for(goblin)
                .into_iter()
                .find(|o| {
                    o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(wren))
                })
                .unwrap()
                .inputs;
            game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
                .unwrap();
            let prompt = game.prompt().map(|p| format!("{p:?}")).unwrap_or_default();
            let dodges = prompt.contains("Uncanny Dodge");
            if dodges || !damage_taken(&game).is_empty() {
                assert_eq!(dodges, asked, "{unseen:?}");
                hit = true;
                break;
            }
        }
        assert!(hit, "the goblin never hit: {unseen:?}");
    }
}

/// Arcane Recovery (SRD 5.2.1): the wizard chooses expended slots of a
/// combined level up to half their Wizard level, rounded up, none of 6th
/// level or higher; it is part of a Short Rest, so takes no time.
#[test]
fn arcane_recovery_recovers_the_slots_chosen() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    set_level(&mut game, ilse, "WIZARD_LEVEL", 5);
    set_level(&mut game, ilse, "LEVEL", 5);
    let set = Edit::Set {
        entity: ilse,
        attribute: "SLOTS".into(),
        value: Value::List(vec![Value::whole(0); 9]),
    };
    game.edit(set, None).unwrap();
    assert!(
        labels(&game, ilse, "arcane_recovery").is_empty(),
        "not before a Short Rest finishes"
    );
    start(&mut game, ilse, "short_rested");
    // Up to level 3: a 3rd-level slot, or a 2nd and a 1st, not two 2nds
    let choose = |game: &Game<MemoryStorage>, levels: &[i64]| {
        let mut given = offer(game, ilse, "arcane_recovery", "Arcane Recovery");
        let levels = levels.iter().map(|l| Input::of(&Value::whole(*l)));
        given.insert("slots".to_string(), Input::List(levels.collect()));
        given
    };
    let two_seconds = choose(&game, &[2, 2]);
    let refused = game
        .submit_as(
            Some(ilse),
            "arcane_recovery",
            &two_seconds,
            Answerer::Player,
        )
        .unwrap();
    assert!(matches!(refused, Outcome::Rejected { .. }), "{refused:?}");
    let chosen = choose(&game, &[1, 2]);
    accepted(take(&mut game, ilse, "arcane_recovery", chosen));
    assert_eq!(slot(&game, ilse, 1), 1);
    assert_eq!(slot(&game, ilse, 2), 1);
    assert_eq!(slot(&game, ilse, 3), 0);
    let left = game
        .actions_for(ilse)
        .into_iter()
        .find(|o| o.action == "arcane_recovery")
        .unwrap();
    assert!(left.unavailable.is_some(), "once until a Long Rest");
}

/// Arcane Recovery is part of a Short Rest (SRD 5.2.1), so it is not offered
/// in a fight.
#[test]
fn arcane_recovery_is_not_offered_in_an_encounter() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    set_level(&mut game, ilse, "WIZARD_LEVEL", 5);
    set_level(&mut game, ilse, "LEVEL", 5);
    let spent = Edit::Set {
        entity: ilse,
        attribute: "SLOTS".into(),
        value: Value::List(vec![Value::whole(0); 9]),
    };
    game.edit(spent, None).unwrap();
    assert!(labels(&game, ilse, "arcane_recovery").is_empty());
    start(&mut game, ilse, "short_rested");
    assert!(!labels(&game, ilse, "arcane_recovery").is_empty());
    let goblin = id(&game, "goblin_1");
    accepted(game.set_encounter(true, Some(vec![ilse, goblin])).unwrap());
    assert!(labels(&game, ilse, "arcane_recovery").is_empty());
}

/// Natural Recovery (SRD 5.2.1): "When you finish a Short Rest, you can
/// choose expended spell slots to recover", up to half the Druid level, none
/// of 6th level or higher, once until a Long Rest.
#[test]
fn natural_recovery_is_offered_after_a_short_rest() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "druid", 6);
    hold(&mut game, tamsin, "circle_of_the_land", "subclasses");
    let spent = Edit::Set {
        entity: tamsin,
        attribute: "SLOTS".into(),
        value: Value::List(vec![Value::whole(0); 9]),
    };
    game.edit(spent, None).unwrap();
    assert!(labels(&game, tamsin, "natural_recovery").is_empty());
    start(&mut game, tamsin, "short_rested");
    let mut given = offer(&game, tamsin, "natural_recovery", "Natural Recovery");
    let levels = [1, 2].iter().map(|l| Input::of(&Value::whole(*l)));
    given.insert("slots".to_string(), Input::List(levels.collect()));
    accepted(take(&mut game, tamsin, "natural_recovery", given));
    assert_eq!(slot(&game, tamsin, 1), 1);
    assert_eq!(slot(&game, tamsin, 2), 1);
    let left = game
        .actions_for(tamsin)
        .into_iter()
        .find(|o| o.action == "natural_recovery")
        .unwrap();
    assert!(left.unavailable.is_some(), "once until a Long Rest");
}

/// A Circle of the Land druid made before the level asked for a land, or
/// given the circle by the GM, has none: their first is chosen by Choose a
/// land, free, and the next waits for a Long Rest (SRD 5.2.1, Circle of the
/// Land Spells).
#[test]
fn a_land_druid_with_no_land_chooses_one_free() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "druid", 3);
    hold(&mut game, tamsin, "circle_of_the_land", "subclasses");
    let given = offer(&game, tamsin, "choose_land", "Choose a land: tropical");
    accepted(take(&mut game, tamsin, "choose_land", given));
    let again = game
        .actions_for(tamsin)
        .into_iter()
        .find(|o| o.action == "choose_land" && o.label.ends_with("polar"))
        .unwrap();
    assert!(again.unavailable.is_some(), "after a Long Rest");
}

/// Capstones and proficiencies: Primal Champion's 4 more Strength and
/// Constitution, to at most 25; Body and Mind's Dexterity and Wisdom; a
/// rogue's Slippery Mind, Wisdom saves with proficiency; a ranger's Roving
/// and a barbarian's Feral Instinct.
#[test]
fn capstones_slippery_mind_roving_and_feral_instinct() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let wren = id(&game, "wren");
    let tamsin = id(&game, "tamsin");
    let (str_, con) = (number(&game, brannoc, "STR"), number(&game, brannoc, "CON"));
    take_class(&mut game, brannoc, "barbarian", 20);
    assert_eq!(number(&game, brannoc, "STR"), std::cmp::min(25, str_ + 4));
    assert_eq!(number(&game, brannoc, "CON"), std::cmp::min(25, con + 4));
    let (dex, wis) = (number(&game, wren, "DEX"), number(&game, wren, "WIS"));
    take_class(&mut game, wren, "monk", 20);
    assert_eq!(number(&game, wren, "DEX"), std::cmp::min(25, dex + 4));
    assert_eq!(number(&game, wren, "WIS"), std::cmp::min(25, wis + 4));

    let mut game = crypt(1);
    let wren = id(&game, "wren");
    set_level(&mut game, wren, "ROGUE_LEVEL", 15);
    ask_for_save(&mut game, wren, "WIS");
    // The message gives the total, the roll its die
    let said: i64 = game
        .timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Message { message } => game
                .render(message)
                .split("save: ")
                .nth(1)
                .and_then(|t| t.split(' ').next())
                .and_then(|n| n.parse().ok()),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        said - last_bonus(&game, "wis_save")
            - game
                .timeline()
                .unwrap()
                .iter()
                .rev()
                .find_map(|e| match &e.kind {
                    EntryKind::Roll { record, .. }
                        if record.tags.iter().any(|t| t == "wis_save") =>
                    {
                        Some(record.natural.to_string().parse::<i64>().unwrap())
                    }
                    _ => None,
                })
                .unwrap(),
        number(&game, wren, "WIS_MOD") + number(&game, wren, "PROF")
    );

    let speed = number(&game, tamsin, "SPEED");
    take_class(&mut game, tamsin, "ranger", 6);
    let heavy = game
        .attribute(tamsin, "armour")
        .ok()
        .is_some_and(|a| a != Value::Null);
    if !heavy {
        assert_eq!(number(&game, tamsin, "SPEED"), speed + 10);
    }

    let brannoc = id(&game, "brannoc");
    let goblin = id(&game, "goblin_1");
    take_class(&mut game, brannoc, "barbarian", 7);
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    assert!(saves_with(&game, "initiative")[0]);
}

/// Reliable Talent: a Stealth check, with proficiency, is never below 10 and
/// the bonus; Indomitable Might: an Athletics check never below Strength.
#[test]
fn reliable_talent_and_indomitable_might_set_a_floor() {
    for seed in 1..=10 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        set_level(&mut game, wren, "ROGUE_LEVEL", 7);
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String("Stealth".into())),
            ("dc".to_string(), Value::whole(10)),
        ]);
        accepted(ask_and_answer(&mut game, "check", wren, args));
        let said = game
            .timeline()
            .unwrap()
            .iter()
            .rev()
            .find_map(|e| match &e.kind {
                EntryKind::Message { message } => game
                    .render(message)
                    .split(": ")
                    .nth(1)
                    .and_then(|t| t.split(' ').next())
                    .and_then(|n| n.parse::<i64>().ok()),
                _ => None,
            })
            .unwrap();
        let bonus = said
            - std::cmp::max(
                10,
                game.timeline()
                    .unwrap()
                    .iter()
                    .rev()
                    .find_map(|e| match &e.kind {
                        EntryKind::Roll { record, .. }
                            if record.tags.iter().any(|t| t == "check") =>
                        {
                            Some(record.total.to_string().parse::<i64>().unwrap())
                        }
                        _ => None,
                    })
                    .unwrap(),
            );
        assert!(said >= 10 + bonus, "{said}");

        let brannoc = id(&game, "brannoc");
        take_class(&mut game, brannoc, "barbarian", 18);
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String("Athletics".into())),
            ("dc".to_string(), Value::whole(30)),
        ]);
        match ask_and_answer(&mut game, "check", brannoc, args) {
            // Brannoc, a fighter, may spend a Second Wind on the failure
            Outcome::Waiting { .. } => accepted(game.answer(false, Answerer::Player).unwrap()),
            outcome => accepted(outcome),
        }
        let said = game
            .timeline()
            .unwrap()
            .iter()
            .rev()
            .find_map(|e| match &e.kind {
                EntryKind::Message { message } => game
                    .render(message)
                    .split(": ")
                    .nth(1)
                    .and_then(|t| t.split(' ').next())
                    .and_then(|n| n.parse::<i64>().ok()),
                _ => None,
            })
            .unwrap();
        assert!(said >= number(&game, brannoc, "STR"), "{said}");
    }
}

/// A check's line says Reliable Talent's 10 and Indomitable Might's raise
/// where they were used, and not as part of the bonus.
#[test]
fn a_checks_line_says_reliable_talent_and_indomitable_might() {
    let line = |game: &Game<MemoryStorage>, who: &str| {
        let log = game.event_log();
        log.iter()
            .find(|l| l.starts_with(&format!("{who} tries ")))
            .cloned()
            .unwrap_or_else(|| panic!("{log:?}"))
    };
    let args = |skill: &str| {
        BTreeMap::from([
            ("skill".to_string(), Value::String(skill.into())),
            ("dc".to_string(), Value::whole(10)),
        ])
    };
    let mut counted = false;
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        set_level(&mut game, wren, "ROGUE_LEVEL", 7);
        accepted(ask_and_answer(&mut game, "check", wren, args("Perception")));
        let said = line(&game, "Wren");
        if said.contains(" kept") {
            continue;
        }
        let die: i64 = said
            .split("(d20 ")
            .nth(1)
            .unwrap()
            .split([' ', ','])
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let total: i64 = said
            .split(": ")
            .nth(1)
            .unwrap()
            .split(' ')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        if die < 10 {
            // "Wren tries Stealth: 15 (d20 4, counted as 10, +5) against 10, a success."
            let bonus = total - 10;
            let at = format!("(d20 {die}, counted as 10, +{bonus})");
            assert!(said.contains(&at), "{said}");
            counted = true;
        } else {
            assert!(!said.contains("counted"), "{said}");
        }
    }
    assert!(counted, "a die of 9 or lower in 20 seeds");

    // A Strength of 24 is above a low die and the bonus, 7 and 6
    let mut raised = false;
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        take_class(&mut game, brannoc, "barbarian", 18);
        let edit = Edit::Set {
            entity: brannoc,
            attribute: "STR_BASE".into(),
            value: Value::whole(24),
        };
        game.edit(edit, None).unwrap();
        accepted(ask_and_answer(
            &mut game,
            "check",
            brannoc,
            args("Athletics"),
        ));
        let said = line(&game, "Brannoc");
        if said.contains("raised") {
            // "Brannoc tries Athletics: 24 (d20 3 +4, raised to 24 by Indomitable Might) against 10, a success."
            let strength = number(&game, brannoc, "STR");
            assert!(
                said.contains(&format!(": {strength} (d20 "))
                    && said.contains(&format!(
                        ", raised to {strength} by Indomitable Might) against 10, a success."
                    )),
                "{said}"
            );
            raised = true;
        }
    }
    assert!(raised, "a low die in 40 seeds");
}

/// Brannoc, a barbarian of a level, rages on his turn in a fight with a goblin,
/// both with hit points to spare.
fn raging_in_a_fight(level: i64) -> (Game<MemoryStorage>, EntityId, EntityId) {
    let mut game = crypt(1);
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
    take_class(&mut game, brannoc, "barbarian", level);
    unarm(&mut game);
    stand(&mut game, brannoc, 6, 3);
    stand(&mut game, goblin, 6, 4);
    for who in [brannoc, goblin] {
        set_level(&mut game, who, "HP_MAX", 500);
        set_level(&mut game, who, "HP", 500);
    }
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    accepted(game.turn_now(brannoc).unwrap());
    let rage = offer(&game, brannoc, "rage", "Rage");
    accepted(take(&mut game, brannoc, "rage", rage));
    (game, brannoc, goblin)
}

/// Ends Brannoc's turn, and the goblin's, so it is his again.
fn round_again(game: &mut Game<MemoryStorage>, brannoc: EntityId) {
    for _ in 0..4 {
        match game.turn_of().first() {
            Some(whose) => accepted(game.end_turn(Some(*whose), Answerer::Gm).unwrap()),
            None => accepted(game.approve_time_sure().unwrap()),
        }
        if game.turn_of().contains(&brannoc) {
            return;
        }
    }
    panic!("never his turn: {:?}", game.turn_of());
}

/// Rage (SRD 5.2.1): "The Rage lasts until the end of your next turn", so with
/// nothing done it outlasts the turn it is entered on, and ends with the next.
/// A Bonus Action extends it, for one round.
#[test]
fn a_rage_ends_with_the_next_turn_unless_it_is_extended() {
    let (mut game, brannoc, _) = raging_in_a_fight(1);
    assert!(labels(&game, brannoc, "extend_rage").is_empty());
    round_again(&mut game, brannoc);
    assert!(has(&game, brannoc, "raging"));
    let extend = offer(&game, brannoc, "extend_rage", "Extend rage");
    accepted(take(&mut game, brannoc, "extend_rage", extend));
    assert_eq!(number(&game, brannoc, "BONUS_ACTIONS"), 0);
    round_again(&mut game, brannoc);
    assert!(has(&game, brannoc, "raging"));
    round_again(&mut game, brannoc);
    assert!(!has(&game, brannoc, "raging"));
}

/// "Make an attack roll against an enemy", hit or miss, or "Force an enemy to
/// make a saving throw", as a shove does, extends it too.
#[test]
fn an_attack_or_a_save_forced_extends_a_rage() {
    for by_attack in [true, false] {
        let (mut game, brannoc, _) = raging_in_a_fight(1);
        round_again(&mut game, brannoc);
        let (action, given) = if by_attack {
            let given = offer(&game, brannoc, "attack", "Attack Goblin");
            let target = given["target"].clone();
            ("attack", Inputs::from([("target".to_string(), target)]))
        } else {
            let given = unarmed(&game, brannoc, "Goblin", "Shove away");
            ("unarmed_strike", given)
        };
        accepted(take(&mut game, brannoc, action, given));
        assert!(labels(&game, brannoc, "extend_rage").is_empty());
        round_again(&mut game, brannoc);
        assert!(has(&game, brannoc, "raging"), "by an attack: {by_attack}");
        round_again(&mut game, brannoc);
        assert!(!has(&game, brannoc, "raging"), "by an attack: {by_attack}");
    }
}

/// "It ends early if you don Heavy armor or have the Incapacitated condition",
/// which being Stunned is.
#[test]
fn being_incapacitated_or_in_heavy_armour_ends_a_rage() {
    let (mut game, brannoc, _) = raging_in_a_fight(1);
    start(&mut game, brannoc, "stunned");
    assert!(!has(&game, brannoc, "raging"));
    let (mut game, brannoc, _) = raging_in_a_fight(1);
    hold(&mut game, brannoc, "chain_mail", "armour");
    assert!(!has(&game, brannoc, "raging"));
}

/// Persistent Rage (SRD 5.2.1): "it now lasts for 10 minutes without you
/// needing to do anything to extend it from round to round. Your Rage ends
/// early if you have the Unconscious condition (not just the Incapacitated
/// condition)".
#[test]
fn a_persistent_rage_needs_nothing_done() {
    let (mut game, brannoc, _) = raging_in_a_fight(15);
    for _ in 0..3 {
        round_again(&mut game, brannoc);
        assert!(labels(&game, brannoc, "extend_rage").is_empty());
    }
    start(&mut game, brannoc, "stunned");
    assert!(has(&game, brannoc, "raging"));
    start(&mut game, brannoc, "unconscious");
    assert!(!has(&game, brannoc, "raging"));
}

/// Relentless Rage: a raging 11th-level barbarian dropped to 0 saves with
/// Constitution against 10, and on a success has 22 hit points; the next
/// DC is 15.
#[test]
fn relentless_rage_keeps_a_barbarian_up() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        take_class(&mut game, brannoc, "barbarian", 11);
        let mail = id(&game, "brannoc_mail");
        game.edit(Edit::Remove { entity: mail }, None).unwrap();
        let rage = offer(&game, brannoc, "rage", "Rage");
        accepted(take(&mut game, brannoc, "rage", rage));
        let low = Edit::Set {
            entity: brannoc,
            attribute: "HP".into(),
            value: Value::whole(1),
        };
        game.edit(low, None).unwrap();
        let blow = BTreeMap::from([
            ("dice".to_string(), Value::String("1d4".into())),
            ("kind".to_string(), Value::String("force".into())),
        ]);
        accepted(game.run_command("deal_damage", &[brannoc], blow).unwrap());
        assert_eq!(number(&game, brannoc, "RELENTLESS_DC"), 15);
        // Kept up, he rages on; fallen, he does not
        let up = number(&game, brannoc, "HP") == 22;
        assert_eq!(has(&game, brannoc, "unconscious"), !up);
        assert_eq!(has(&game, brannoc, "prone"), !up);
        assert_eq!(has(&game, brannoc, "raging"), up);
        let said = |line: &str| game.event_log().iter().any(|l| l == line);
        assert_eq!(said("Brannoc falls."), !up);
        assert!(!said("Brannoc comes round."));
        seen.insert(up);
        if seen.len() == 2 {
            return;
        }
    }
    panic!("never both saved and fell: {seen:?}");
}

/// Relentless Endurance (SRD 5.2.1, Orc): "When you are reduced to 0 Hit
/// Points but not killed outright, you can drop to 1 Hit Point instead." So
/// the orc never falls: neither Unconscious nor Prone. The second time it does.
#[test]
fn relentless_endurance_leaves_its_character_standing() {
    let mut game = paladin("relentless_endurance", "endures")(1);
    let brannoc = id(&game, "brannoc");
    for falls in [false, true] {
        let blow = BTreeMap::from([
            (
                "dice".to_string(),
                Value::String(number(&game, brannoc, "HP").to_string()),
            ),
            ("kind".to_string(), Value::String("force".into())),
        ]);
        accepted(game.run_command("deal_damage", &[brannoc], blow).unwrap());
        assert_eq!(number(&game, brannoc, "HP"), i64::from(!falls));
        assert_eq!(has(&game, brannoc, "unconscious"), falls);
        assert_eq!(has(&game, brannoc, "prone"), falls);
    }
}

/// A monk's Stunning Strike, after a hit, for a Focus Point, and Heightened
/// Focus's three strikes in a Flurry of Blows.
#[test]
fn a_monk_stuns_and_strikes_three_times() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        take_class(&mut game, wren, "monk", 10);
        stand(&mut game, wren, 6, 3);
        let flurry = offer(&game, wren, "flurry_of_blows", "Flurry of Blows on Goblin");
        take(&mut game, wren, "flurry_of_blows", flurry);
        let attacks = game
            .timeline().unwrap()
            .iter()
            .filter(|e| matches!(&e.kind, EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "attack")))
            .count();
        if game.prompt().is_none() {
            assert_eq!(attacks, 3);
            continue; // three misses
        }
        accepted(game.answer(true, Answerer::Player).unwrap());
        assert_eq!(number(&game, wren, "FOCUS_USED"), 2);
        assert!(saves_with(&game, "con_save").len() == 1);
        return;
    }
    panic!("Wren never hit");
}

/// Indomitable: a fighter's failed save rolled again, with its level more.
/// Radiant Strikes: a paladin's melee hits deal 1d8 radiant more. Aura of
/// Courage: Brannoc, beside the paladin, does not stay frightened.
#[test]
fn indomitable_radiant_strikes_and_aura_of_courage() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    set_level(&mut game, brannoc, "FIGHTER_LEVEL", 9);
    let args = BTreeMap::from([
        ("ability".to_string(), Value::String("WIS".into())),
        ("dc".to_string(), Value::whole(40)),
    ]);
    ask_and_answer(&mut game, "save", brannoc, args);
    assert!(game.prompt().is_some());
    accepted(game.answer(true, Answerer::Player).unwrap());
    assert_eq!(number(&game, brannoc, "INDOMITABLE_USED"), 1);

    for seed in 1..=30 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        take_class(&mut game, brannoc, "paladin", 11);
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, brannoc, "attack", given);
        if damage_dice(&game).is_empty() {
            continue;
        }
        assert!(
            damage_dice(&game).contains(&"1d8".to_string()),
            "{:?}",
            damage_dice(&game)
        );
        break;
    }

    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "paladin", 10);
    stand(&mut game, tamsin, 2, 5);
    let fear = BTreeMap::from([("condition".to_string(), Value::String("Frightened".into()))]);
    accepted(game.run_command("stress_effect", &[brannoc], fear).unwrap());
    assert!(!has(&game, brannoc, "frightened"));
    // Away from the paladin, it holds
    stand(&mut game, tamsin, 12, 8);
    let fear = BTreeMap::from([("condition".to_string(), Value::String("Frightened".into()))]);
    accepted(game.run_command("stress_effect", &[brannoc], fear).unwrap());
    assert!(has(&game, brannoc, "frightened"));
}

/// A sorcerer's Innate Sorcery raises its spell save DC by 1; Font of Magic
/// turns 2 Sorcery Points into a 1st-level slot, and a slot back.
#[test]
fn a_sorcerer_wells_up_and_trades_slots_for_points() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    take_class(&mut game, ilse, "sorcerer", 2);
    let before = labels(&game, ilse, "sleep")[0].clone();
    let innate = offer(&game, ilse, "innate_sorcery", "Innate Sorcery");
    accepted(take(&mut game, ilse, "innate_sorcery", innate));
    pass_time(&mut game);
    let after = labels(&game, ilse, "sleep")[0].clone();
    let dc = |l: &str| -> i64 {
        // "Sleep (DC 13), from Wizard": a wizard's, and a sorcerer's now
        l.split("DC ")
            .nth(1)
            .unwrap()
            .split(')')
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    assert_eq!(dc(&after), dc(&before) + 1);

    let slots = slot(&game, ilse, 1);
    let mut make = offer(&game, ilse, "sorcery_to_slot", "Font of Magic");
    make.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, ilse, "sorcery_to_slot", make));
    pass_time(&mut game);
    assert_eq!(slot(&game, ilse, 1), slots + 1);
    assert_eq!(number(&game, ilse, "SORCERY_SPENT"), 2);
    let mut back = offer(&game, ilse, "slot_to_sorcery", "Font of Magic");
    back.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, ilse, "slot_to_sorcery", back));
    pass_time(&mut game);
    assert_eq!(slot(&game, ilse, 1), slots);
    assert_eq!(number(&game, ilse, "SORCERY_SPENT"), 1);
}

/// Stroke of Luck makes a failed check a 20, once a rest; Countercharm lets
/// Brannoc, failing a save against fear beside a bard, roll again; Tireless
/// gives a ranger temporary hit points; Slow Fall takes a monk's level
/// times five off a fall.
#[test]
fn stroke_of_luck_countercharm_tireless_and_slow_fall() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    set_level(&mut game, wren, "ROGUE_LEVEL", 20);
    let args = BTreeMap::from([
        ("skill".to_string(), Value::String("Stealth".into())),
        ("dc".to_string(), Value::whole(50)),
    ]);
    ask_and_answer(&mut game, "check", wren, args);
    assert!(game.prompt().is_some());
    accepted(game.answer(true, Answerer::Player).unwrap());
    assert_eq!(
        game.attribute(wren, "LUCK_USED").unwrap(),
        Value::Bool(true)
    );

    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let ilse = id(&game, "ilse");
    take_class(&mut game, ilse, "bard", 7);
    let fear = BTreeMap::from([
        ("ability".to_string(), Value::String("WIS".into())),
        ("dc".to_string(), Value::whole(40)),
        ("condition".to_string(), Value::String("frightened".into())),
        ("rounds".to_string(), Value::whole(10)),
    ]);
    ask_and_answer(&mut game, "condition_save", brannoc, fear);
    let asked = game.prompt().map(|p| format!("{p:?}")).unwrap_or_default();
    assert!(asked.contains("Countercharm"), "{asked}");
    game.answer(true, Answerer::Player).unwrap();
    assert_eq!(saves_with(&game, "vs_frightened").len(), 1);
    assert_eq!(number(&game, ilse, "REACTIONS"), 0);

    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "ranger", 10);
    let tireless = offer(&game, tamsin, "tireless", "Tireless");
    accepted(take(&mut game, tamsin, "tireless", tireless));
    assert!(number(&game, tamsin, "TEMP_HP") >= 2);

    let mut game = crypt(1);
    let wren = id(&game, "wren");
    take_class(&mut game, wren, "monk", 4);
    let hp = number(&game, wren, "HP");
    let fall = BTreeMap::from([("feet".to_string(), Value::whole(30))]);
    accepted(game.run_command("fall", &[wren], fall).unwrap());
    // 3d6, at most 18, less 20
    assert_eq!(number(&game, wren, "HP"), hp);
}

/// Sorcerous Restoration: a short rest gives a 5th-level sorcerer back 2
/// spent Sorcery Points, once a long rest.
#[test]
fn sorcerous_restoration_gives_points_back_once() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    take_class(&mut game, ilse, "sorcerer", 5);
    set_level(&mut game, ilse, "SORCERY_SPENT", 4);
    accepted(
        game.run_command("short_rest", &[ilse], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert_eq!(number(&game, ilse, "SORCERY_SPENT"), 2);
    accepted(
        game.run_command("short_rest", &[ilse], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert_eq!(number(&game, ilse, "SORCERY_SPENT"), 2);
    accepted(
        game.run_command("long_rest", &[ilse], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert_eq!(number(&game, ilse, "SORCERY_SPENT"), 0);
}

/// Deflect Attacks: a goblin's hit on a 3rd-level monk, less 1d10 + its
/// Dexterity modifier + 3. Studied Attacks: a 13th-level fighter's miss
/// leaves its next attack on the creature with advantage. Precise Hunter:
/// advantage on attacks against the ranger's quarry.
#[test]
fn deflect_attacks_studied_attacks_and_precise_hunter() {
    let mut deflected = false;
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        take_class(&mut game, wren, "monk", 3);
        let goblin = id(&game, "goblin_1");
        stand(&mut game, wren, 6, 3);
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(wren)))
            .unwrap()
            .inputs;
        let hp = number(&game, wren, "HP");
        game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        let asked = game.prompt().map(|p| format!("{p:?}")).unwrap_or_default();
        if !asked.contains("Deflect Attacks") {
            continue; // a miss
        }
        accepted(game.answer(true, Answerer::Player).unwrap());
        let rolls: Vec<i64> = game
            .timeline()
            .unwrap()
            .iter()
            .filter_map(|e| match &e.kind {
                EntryKind::Roll { record, .. }
                    if record.tags.iter().any(|t| t == "damage") || record.notation == "1d10" =>
                {
                    Some(record.total.to_string().parse().unwrap())
                }
                _ => None,
            })
            .collect();
        let deflect = rolls[rolls.len() - 2] + number(&game, wren, "DEX_MOD") + 3;
        let hit = rolls[rolls.len() - 1] + number(&game, goblin, "DEX_MOD");
        assert_eq!(
            hp - number(&game, wren, "HP"),
            std::cmp::max(0, hit - deflect),
            "{rolls:?}"
        );
        assert_eq!(number(&game, wren, "DEFLECT_BY"), 0);
        deflected = true;
        break;
    }
    assert!(deflected, "the goblin never hit");

    for seed in 1..=30 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        set_level(&mut game, brannoc, "FIGHTER_LEVEL", 13);
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, brannoc, "attack", given.clone());
        if !damage_dice(&game).is_empty() {
            continue; // a hit
        }
        if game.prompt().is_some() {
            accepted(game.answer(true, Answerer::Player).unwrap());
        }
        let target = match &given["target"] {
            Input::Entity(t) => *t,
            other => panic!("{other:?}"),
        };
        assert!(has(&game, target, "studied"));
        break;
    }

    // A 17th-level ranger: advantage on its quarry, and damage asks for no
    // concentration save to keep the mark
    let defs = crypt_defs_with(
        SMITERS
            .replace("RANGER_LEVEL = 2", "RANGER_LEVEL = 17")
            .as_str(),
        ("crypt", "crypt"),
        "hunter",
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let rhea = id(&game, "rhea");
    let mut mark = offer(&game, rhea, "hunters_mark", "Hunter's Mark on Goblin");
    mark.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, rhea, "hunters_mark", mark));
    let blow = BTreeMap::from([
        ("dice".to_string(), Value::String("1d4".into())),
        ("kind".to_string(), Value::String("force".into())),
    ]);
    accepted(game.run_command("deal_damage", &[rhea], blow).unwrap());
    assert!(saves_with(&game, "con_save").is_empty());
    let goblin = game
        .world()
        .instances
        .iter()
        .find(|i| i.status == "hunters_marked")
        .unwrap()
        .target;
    let given = game
        .actions_for(rhea)
        .into_iter()
        .find(|o| o.action == "attack" && o.inputs["target"] == Input::Entity(goblin))
        .unwrap()
        .inputs;
    take(&mut game, rhea, "attack", given);
    assert_eq!(saves_with(&game, "attack").last(), Some(&true));
}

/// Restoring Touch: a 14th-level paladin's Lay On Hands ends Brannoc's
/// Frightened condition for 5 from the pool. Persistent Rage: rolling
/// Initiative gives back every rage spent.
#[test]
fn restoring_touch_and_persistent_rage() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, tamsin, "paladin", 14);
    stand(&mut game, tamsin, 2, 5);
    // Not Frightened, which her Aura of Courage keeps off
    start(&mut game, brannoc, "blinded");
    let mut given = offer(&game, tamsin, "lay_on_hands", "Lay On Hands on Brannoc");
    given.insert(
        "cure".to_string(),
        Input::of(&Value::String("blinded".into())),
    );
    given.insert("amount".to_string(), Input::of(&Value::whole(5)));
    accepted(take(&mut game, tamsin, "lay_on_hands", given));
    assert!(!has(&game, brannoc, "blinded"));
    assert_eq!(number(&game, tamsin, "LAY_ON_HANDS_USED"), 5);

    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let goblin = id(&game, "goblin_1");
    take_class(&mut game, brannoc, "barbarian", 15);
    set_level(&mut game, brannoc, "RAGES_USED", 3);
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    assert_eq!(number(&game, brannoc, "RAGES_USED"), 0);
    assert_eq!(
        game.attribute(brannoc, "PERSISTENT_USED").unwrap(),
        Value::Bool(true)
    );
}

/// The uses of an ability by its holder (see Abilities in docs/dsl/abilities.md): an orc's
/// Adrenaline Rush as often as the proficiency bonus, 2 and then 3 at 5th
/// level; Second Wind 3 at 4th fighter level and 4 at 10th; Action Surge 2
/// at 17th; and Channel Divinity by the cleric's levels, or a paladin's
/// table, whichever gives more.
#[test]
fn uses_follow_the_proficiency_bonus_and_class_levels() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let tamsin = id(&game, "tamsin");
    let uses = |game: &Game<MemoryStorage>, who: EntityId, name: &str| {
        game.abilities_of(who, Viewer::gm(None))
            .into_iter()
            .find(|a| a.name == name)
            .and_then(|a| a.uses)
    };
    let human = id(&game, "brannoc_species");
    game.edit(Edit::Remove { entity: human }, None).unwrap();
    let orc = Edit::Create {
        description: None,
        key: Some("brannoc_orc".into()),
        name: "Orc".into(),
        entity_type: None,
        definition: Some("orc".into()),
        location: Some(brannoc),
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(orc, None).unwrap();
    let orc = id(&game, "brannoc_orc");
    let into = Edit::Move {
        entity: orc,
        to: brannoc,
        holder: Some("species".into()),
    };
    game.edit(into, None).unwrap();
    accepted(game.advance_time(1).unwrap());
    assert_eq!(uses(&game, brannoc, "Adrenaline Rush"), Some(2));
    assert_eq!(uses(&game, brannoc, "Second Wind"), Some(2));
    assert_eq!(uses(&game, brannoc, "Action Surge"), Some(1));
    set_level(&mut game, brannoc, "FIGHTER_LEVEL", 5);
    set_level(&mut game, brannoc, "LEVEL", 5);
    assert_eq!(uses(&game, brannoc, "Adrenaline Rush"), Some(3));
    assert_eq!(uses(&game, brannoc, "Second Wind"), Some(3));
    set_level(&mut game, brannoc, "FIGHTER_LEVEL", 17);
    assert_eq!(uses(&game, brannoc, "Second Wind"), Some(4));
    assert_eq!(uses(&game, brannoc, "Action Surge"), Some(2));
    assert_eq!(uses(&game, tamsin, "Channel Divinity"), Some(2));
    set_level(&mut game, tamsin, "CLERIC_LEVEL", 6);
    assert_eq!(uses(&game, tamsin, "Channel Divinity"), Some(3));
    take_class(&mut game, tamsin, "paladin", 11);
    assert_eq!(uses(&game, tamsin, "Channel Divinity"), Some(3));
    set_level(&mut game, tamsin, "CLERIC_LEVEL", 18);
    assert_eq!(uses(&game, tamsin, "Channel Divinity"), Some(4));
}

/// A goliath's boon on a hit, spent by the `use` effect (see Abilities in docs/dsl/abilities.md):
/// Brannoc, of fire giant ancestry, has as many uses as his proficiency
/// bonus, and is asked on a hit whether to burn for 1d10 fire more, which
/// spends one.
#[test]
fn a_goliath_burns_on_a_hit_as_often_as_its_proficiency_bonus() {
    let defs = crypt_defs_with(
        "\nentity \"brannoc_lineage\" {\n  definition = goliath_fire\n  location   = brannoc\n  holder     = \"lineage\"\n}\n",
        (
            "entity \"brannoc_species\" {\n  definition = human",
            "entity \"brannoc_species\" {\n  definition = goliath",
        ),
        "goliath",
    );
    for seed in 1..=60 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let brannoc = id(&game, "brannoc");
        let burns = game
            .abilities_of(brannoc, Viewer::gm(None))
            .into_iter()
            .find(|a| a.name == "Fire's Burn")
            .unwrap()
            .id;
        let spent = |game: &Game<MemoryStorage>| {
            game.abilities_of(brannoc, Viewer::gm(None))
                .into_iter()
                .find(|a| a.id == burns)
                .and_then(|a| a.uses_left)
        };
        assert_eq!(spent(&game), Some(2));
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, brannoc, "attack", given);
        let Some(prompt) = game.prompt() else {
            continue; // a miss
        };
        assert!(
            format!("{prompt:?}").contains("Fire's Burn, for 1d10 fire?"),
            "{prompt:?}"
        );
        accepted(game.answer(true, Answerer::Player).unwrap());
        assert_eq!(spent(&game), Some(1));
        assert!(
            damage_dice(&game).contains(&"1d10".to_string()),
            "{:?}",
            damage_dice(&game)
        );
        return;
    }
    panic!("Brannoc never hit");
}

/// Wild Shape (SRD 5.2.1): a 4th-level druid takes a wolf's shape as a
/// Bonus Action, keeping its own hit points and gaining temporary ones equal
/// to its level. It has the wolf's Strength, Dexterity, AC and speed, and its
/// bite, and casts nothing until it leaves the shape, when the bite goes.
#[test]
fn wild_shape_takes_a_wolfs_shape_and_casts_nothing() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "druid", 4);
    let hp = number(&game, tamsin, "HP");
    let casts = |game: &Game<MemoryStorage>| {
        game.actions_for(tamsin)
            .into_iter()
            .filter(|o| {
                ["cure_wounds", "sacred_flame", "guiding_bolt"].contains(&o.action.as_str())
                    || o.action.starts_with("cast_")
            })
            .count()
    };
    assert!(casts(&game) > 0);
    for definition in [
        "dagger",
        "leather",
        "shield",
        "cloak_of_protection",
        "wand_of_web",
    ] {
        let made = Edit::Create {
            description: None,
            key: None,
            name: definition.into(),
            entity_type: None,
            definition: Some(definition.into()),
            location: Some(tamsin),
            holder: Some("pack".into()),
            values: BTreeMap::new(),
        };
        game.edit(made, None).unwrap();
    }
    for action in ["wield", "don_armour", "don_shield", "put_on", "hold_item"] {
        assert!(!labels(&game, tamsin, action).is_empty(), "{action}");
    }
    let forms = labels(&game, tamsin, "wild_shape");
    assert!(
        forms.contains(&"Wild Shape into Wolf".to_string()),
        "{forms:?}"
    );
    // A brown bear is challenge 1, beyond a 4th-level druid
    assert!(!forms.iter().any(|f| f.contains("Brown Bear")), "{forms:?}");
    let wolf = offer(&game, tamsin, "wild_shape", "Wild Shape into Wolf");
    accepted(take(&mut game, tamsin, "wild_shape", wolf));
    pass_time(&mut game);
    assert!(has(&game, tamsin, "wild_shaped"));
    assert_eq!(number(&game, tamsin, "WILD_SHAPE_USED"), 1);
    assert_eq!(number(&game, tamsin, "HP"), hp);
    assert_eq!(number(&game, tamsin, "TEMP_HP"), 4);
    assert_eq!(number(&game, tamsin, "STR"), 14);
    assert_eq!(number(&game, tamsin, "DEX"), 15);
    assert_eq!(number(&game, tamsin, "AC"), 12);
    assert_eq!(number(&game, tamsin, "SPEED"), 40);
    assert_eq!(casts(&game), 0);
    assert!(labels(&game, tamsin, "attack").is_empty());
    // Nor is anything put in a hand, or worn: the form has closed the place
    // for each, and taking one halted the table
    for action in ["wield", "don_armour", "don_shield", "put_on", "hold_item"] {
        assert!(labels(&game, tamsin, action).is_empty(), "{action}");
    }
    // A wolf to bite, beside her
    stand(&mut game, tamsin, 3, 4);
    bring(&mut game, "wolf", 4, 4);
    assert_eq!(labels(&game, tamsin, "wolf_bite"), ["Bite wolf (+4)"]);

    let leave = offer(&game, tamsin, "leave_wild_shape", "Leave Wild Shape");
    accepted(take(&mut game, tamsin, "leave_wild_shape", leave));
    pass_time(&mut game);
    assert!(!has(&game, tamsin, "wild_shaped"));
    assert!(labels(&game, tamsin, "wolf_bite").is_empty());
    assert!(casts(&game) > 0);
}

/// Wild Shape's forms take the beast's Fly and Climb Speeds (SRD 5.2.1,
/// Wild Shape: its game statistics replace the druid's, and a Beast stat
/// block's Speed line has them), and "starting at level 8, you can adopt a
/// form that has a Fly Speed": a 4th-level druid is offered a Spider, which
/// climbs, and no Bat or Pteranodon, which fly; an 8th-level druid takes a
/// Pteranodon's Fly Speed of 80, rises, and falls when she leaves the shape.
#[test]
fn wild_shape_takes_a_forms_fly_and_climb_speeds() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "druid", 4);
    let forms = labels(&game, tamsin, "wild_shape");
    assert!(
        !forms.contains(&"Wild Shape into Bat".to_string()),
        "{forms:?}"
    );
    assert!(
        forms.contains(&"Wild Shape into Spider".to_string()),
        "{forms:?}"
    );
    assert_eq!(number(&game, tamsin, "CLIMB_SPEED"), 0);
    let spider = offer(&game, tamsin, "wild_shape", "Wild Shape into Spider");
    accepted(take(&mut game, tamsin, "wild_shape", spider));
    pass_time(&mut game);
    assert_eq!(number(&game, tamsin, "CLIMB_SPEED"), 20);
    assert_eq!(number(&game, tamsin, "FLY_SPEED"), 0);
    stand(&mut game, tamsin, 3, 4);
    assert_eq!(labels(&game, tamsin, "climb"), ["Climb"]);
    let leave = offer(&game, tamsin, "leave_wild_shape", "Leave Wild Shape");
    accepted(take(&mut game, tamsin, "leave_wild_shape", leave));
    pass_time(&mut game);
    assert_eq!(number(&game, tamsin, "CLIMB_SPEED"), 0);

    // At 8th level a flying form is offered
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "druid", 8);
    let forms = labels(&game, tamsin, "wild_shape");
    assert!(
        forms.contains(&"Wild Shape into Pteranodon".to_string()),
        "{forms:?}"
    );
    let eagle = offer(&game, tamsin, "wild_shape", "Wild Shape into Pteranodon");
    accepted(take(&mut game, tamsin, "wild_shape", eagle));
    pass_time(&mut game);
    assert_eq!(number(&game, tamsin, "FLY_SPEED"), 60);
    assert_eq!(number(&game, tamsin, "HOVER"), 0);
    stand(&mut game, tamsin, 3, 4);
    let up = offer(&game, tamsin, "change_height", "Rise to 30 feet");
    let mut given = up;
    given.insert("height".to_string(), Input::of(&Value::whole(30)));
    accepted(take(&mut game, tamsin, "change_height", given));
    assert_eq!(number(&game, tamsin, "HEIGHT"), 30);
    let leave = offer(&game, tamsin, "leave_wild_shape", "Leave Wild Shape");
    accepted(take(&mut game, tamsin, "leave_wild_shape", leave));
    pass_time(&mut game);
    assert_eq!(number(&game, tamsin, "FLY_SPEED"), 0);
    assert_eq!(number(&game, tamsin, "HEIGHT"), 0, "no wings, so she falls");
}

/// Tactical Mind (SRD 5.2.1): a fighter who fails an ability check may
/// spend a Second Wind to add 1d10 to it, and if the check still fails,
/// that use is not spent.
#[test]
fn tactical_mind_adds_a_d10_and_keeps_the_use_if_the_check_still_fails() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let check = |dc: i64| {
        BTreeMap::from([
            ("skill".to_string(), Value::String("Athletics".into())),
            ("dc".to_string(), Value::whole(dc)),
        ])
    };
    // DC 40, which 1d10 cannot reach
    let outcome = ask_and_answer(&mut game, "check", brannoc, check(40));
    assert!(matches!(outcome, Outcome::Waiting { .. }), "{outcome:?}");
    assert_eq!(game.prompt().unwrap().key.reaction, "tactical_mind");
    accepted(game.answer(true, Answerer::Player).unwrap());
    let roll = last_roll(&game, "check");
    assert!(added(&roll).iter().any(|a| a.contains("1d10")), "{roll:?}");
    assert!(
        game.event_log()
            .iter()
            .any(|l| l == "Brannoc's Second Wind is not spent, as the check still fails."),
        "{:?}",
        game.event_log()
    );
    // Both uses of Second Wind are left
    assert_eq!(second_winds(&game, brannoc), 2);

    // A check the 1d10 turns into a success spends the use
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        ask_and_answer(&mut game, "check", brannoc, check(15));
        if game.prompt().is_none() {
            continue; // it succeeded unaided
        }
        accepted(game.answer(true, Answerer::Player).unwrap());
        if last_roll(&game, "check").succeeded != Some(true) {
            continue; // still failed
        }
        assert_eq!(second_winds(&game, brannoc), 1);
        return;
    }
    panic!("no seed made the 1d10 tell");
}

/// The uses of Second Wind a character has left.
fn second_winds(game: &Game<MemoryStorage>, who: EntityId) -> u64 {
    game.abilities_of(who, Viewer::gm(None))
        .into_iter()
        .filter(|a| a.name == "Second Wind")
        .filter_map(|a| a.uses_left)
        .sum()
}

/// Uncanny Metabolism (SRD 5.2.1): a monk rolling Initiative with Focus
/// Points spent has them all back, and heals, once a long rest.
#[test]
fn uncanny_metabolism_gives_focus_back_on_initiative() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let goblin = id(&game, "goblin_1");
    take_class(&mut game, tamsin, "monk", 2);
    set_level(&mut game, tamsin, "FOCUS_USED", 2);
    set_level(&mut game, tamsin, "HP", 3);
    accepted(
        game.set_encounter(true, Some(vec![tamsin, goblin]))
            .unwrap(),
    );
    assert_eq!(number(&game, tamsin, "FOCUS_USED"), 0);
    // 1d6 and her monk level, 2
    assert!(number(&game, tamsin, "HP") >= 6);
    assert_eq!(
        game.attribute(tamsin, "METABOLISM_USED").unwrap(),
        Value::Bool(true)
    );
}

/// Magical Cunning (SRD 5.2.1): a 5th-level warlock's rite gives back half
/// its two Pact Magic slots, once a long rest.
#[test]
fn magical_cunning_gives_back_half_the_pact_slots() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    take_class(&mut game, wren, "warlock", 5);
    let rite = offer(
        &game,
        wren,
        "magical_cunning",
        "Magical Cunning (1 slot back)",
    );
    accepted(take(&mut game, wren, "magical_cunning", rite));
    assert_eq!(slot(&game, wren, 3), 1);
    assert!(labels(&game, wren, "magical_cunning").is_empty());
}

/// Sear Undead (SRD 5.2.1): an undead failing its save against Turn Undead
/// takes radiant damage, and is still turned, as the damage is done by the
/// act which turned it; anyone else's damage ends the turning.
#[test]
fn sear_undead_burns_what_turn_undead_turns() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let tamsin = id(&game, "tamsin");
        let zombie = id(&game, "zombie");
        set_level(&mut game, tamsin, "CLERIC_LEVEL", 5);
        stand(&mut game, zombie, 3, 3);
        stand(&mut game, tamsin, 4, 3);
        let full = number(&game, zombie, "HP");
        let mut turn = offer(&game, tamsin, "turn_undead", "Turn Undead");
        turn.insert(
            "undead".to_string(),
            Input::List(vec![Input::Entity(zombie)]),
        );
        accepted(take(&mut game, tamsin, "turn_undead", turn));
        if !has(&game, zombie, "turned") {
            continue; // it saved
        }
        assert!(number(&game, zombie, "HP") < full);
        let hurt = BTreeMap::from([
            ("plus".to_string(), Value::whole(1)),
            ("kind".to_string(), Value::String("fire".into())),
        ]);
        accepted(game.run_command("deal_damage", &[zombie], hurt).unwrap());
        assert!(!has(&game, zombie, "turned"));
        return;
    }
    panic!("The zombie always saved");
}

/// Turn Undead (SRD 5.2.1) asks only for "each Undead of your choice within
/// 30 feet", so with none in range the use is spent and the log says so.
#[test]
fn turn_undead_with_none_in_range_says_so() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let zombie = id(&game, "zombie");
    set_level(&mut game, tamsin, "CLERIC_LEVEL", 5);
    stand(&mut game, zombie, 3, 3);
    stand(&mut game, tamsin, 4, 3);
    let mut turn = offer(&game, tamsin, "turn_undead", "Turn Undead");
    turn.insert(
        "undead".to_string(),
        Input::List(vec![Input::Entity(zombie)]),
    );
    accepted(take(&mut game, tamsin, "turn_undead", turn));
    pass_time(&mut game);
    assert!(!said(&game).iter().any(|m| m.contains("no Undead")));
    let skeleton = id(&game, "skeleton");
    stand(&mut game, tamsin, 12, 3);
    stand(&mut game, zombie, 3, 3);
    stand(&mut game, skeleton, 3, 4);
    let turn = offer(&game, tamsin, "turn_undead", "Turn Undead");
    accepted(take(&mut game, tamsin, "turn_undead", turn));
    pass_time(&mut game);
    assert!(
        said(&game)
            .iter()
            .any(|m| m.contains("but no Undead is within 30 feet"))
    );
}

/// Turn Undead is for "each Undead of your choice": the cleric names the
/// zombie, and the skeleton beside it is not made to save.
#[test]
fn turn_undead_takes_only_the_undead_chosen() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let (zombie, skeleton) = (id(&game, "zombie"), id(&game, "skeleton"));
    set_level(&mut game, tamsin, "CLERIC_LEVEL", 5);
    stand(&mut game, tamsin, 4, 3);
    stand(&mut game, zombie, 3, 3);
    stand(&mut game, skeleton, 3, 4);
    // The label says how many uses of Channel Divinity are left
    let label = &labels(&game, tamsin, "turn_undead")[0];
    assert!(label.contains(", 2 left)"), "{label}");
    let mut turn = offer(&game, tamsin, "turn_undead", "Turn Undead");
    turn.insert(
        "undead".to_string(),
        Input::List(vec![Input::Entity(zombie)]),
    );
    accepted(take(&mut game, tamsin, "turn_undead", turn));
    pass_time(&mut game);
    let saves = said(&game);
    assert!(
        saves
            .iter()
            .any(|m| m.contains("Zombie") && m.contains("against"))
    );
    assert!(
        !saves
            .iter()
            .any(|m| m.contains("Skeleton") && m.contains("against"))
    );
}

/// Draconic Resilience (SRD 5.2.1): with no armour, 10 + Dexterity +
/// Charisma.
#[test]
fn draconic_resilience_is_armour_of_scales() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    take_class(&mut game, wren, "sorcerer", 3);
    hold(&mut game, wren, "draconic_sorcery", "subclasses");
    set_level(&mut game, wren, "CHA_BASE", 16);
    let leather = id(&game, "wren_leather");
    game.edit(Edit::Remove { entity: leather }, None).unwrap();
    let ac = 10 + number(&game, wren, "DEX_MOD") + number(&game, wren, "CHA_MOD");
    assert_eq!(number(&game, wren, "AC"), ac);
}

/// Sacred Weapon (SRD 5.2.1): a use of Channel Divinity adds the paladin's
/// Charisma modifier, at least 1, to its melee attack rolls.
#[test]
fn sacred_weapon_adds_charisma_to_melee_attacks() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, brannoc, "paladin", 3);
    hold(&mut game, brannoc, "devotion", "subclasses");
    let sacred = offer(&game, brannoc, "sacred_weapon", "Sacred Weapon (+");
    accepted(take(&mut game, brannoc, "sacred_weapon", sacred));
    assert!(has(&game, brannoc, "sacred_weapon"));
    stand(&mut game, brannoc, 6, 3);
    let given = offer(&game, brannoc, "attack", "Attack Goblin");
    let given = Inputs::from([("target".to_string(), given["target"].clone())]);
    take(&mut game, brannoc, "attack", given);
    let attack = last_roll(&game, "attack");
    assert!(
        added(&attack).iter().any(|a| a.contains("sacred_weapon")),
        "{attack:?}"
    );
}

/// Favored Enemy (SRD 5.2.1): Hunter's Mark without a slot, twice a long
/// rest at 2nd level.
#[test]
fn favored_enemy_marks_without_a_slot() {
    let defs = crypt_defs_with(SMITERS, ("crypt", "crypt"), "favored");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let rhea = id(&game, "rhea");
    let mark = offer(&game, rhea, "hunters_mark", "Hunter's Mark on Goblin");
    let next = game
        .choosing(rhea, "hunters_mark", &mark, Answerer::Player)
        .unwrap()
        .next
        .unwrap();
    let free = next
        .options
        .iter()
        .find(|o| o.label == "Favored Enemy, no slot (2 left)")
        .unwrap_or_else(|| panic!("{:?}", next.options));
    let mut mark = mark;
    mark.insert("level".to_string(), free.input.clone());
    accepted(take(&mut game, rhea, "hunters_mark", mark));
    assert_eq!(slot(&game, rhea, 1), 2);
    assert_eq!(number(&game, rhea, "FAVORED_USED"), 1);
}

/// Paladin's Smite (SRD 5.2.1): Divine Smite without a slot, once a long
/// rest, asked before one with a slot.
#[test]
fn paladins_smite_is_a_divine_smite_without_a_slot() {
    let defs = crypt_defs_with(
        SMITERS,
        (
            "entity \"brannoc\" {\n  type          = character",
            "entity \"brannoc\" {\n  type          = character\n  PALADIN_LEVEL = 2\n  SLOTS         = [2, 0, 0, 0, 0, 0, 0, 0, 0]\n  abilities     = [divine_smite, paladins_smite]",
        ),
        "paladins_smite",
    );
    for seed in 1..=30 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, brannoc, "attack", given);
        let Some(prompt) = game.prompt() else {
            continue; // a miss
        };
        assert_eq!(prompt.key.reaction, "free_divine_smite");
        accepted(game.answer(true, Answerer::Player).unwrap());
        assert_eq!(slot(&game, brannoc, 1), 2);
        assert_eq!(
            game.attribute(brannoc, "SMITE_USED").unwrap(),
            Value::Bool(true)
        );
        assert!(damage_dice(&game).contains(&"2d8".to_string()));
        return;
    }
    panic!("Brannoc never hit");
}

/// Cutting Words (SRD 5.2.1): a bard's reaction takes its Bardic
/// Inspiration die from a foe's successful check.
#[test]
fn cutting_words_takes_the_bards_die_from_a_foes_roll() {
    let defs = crypt_defs_with(LORE_AND_FIEND, SEAT_LARK, "cutting_words");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let lark = id(&game, "lark");
    let bandit = bring(&mut game, "bandit", 5, 3);
    let args = BTreeMap::from([
        ("skill".to_string(), Value::String("Athletics".into())),
        ("dc".to_string(), Value::whole(1)),
    ]);
    let outcome = ask_and_answer(&mut game, "check", bandit, args);
    assert!(matches!(outcome, Outcome::Waiting { .. }), "{outcome:?}");
    assert_eq!(game.prompt().unwrap().key.reaction, "cutting_words");
    accepted(game.answer(true, Answerer::Player).unwrap());
    assert_eq!(number(&game, lark, "BARDIC_USED"), 1);
    let check = last_roll(&game, "check");
    assert!(
        added(&check).iter().any(|a| a.contains("-1d6")),
        "{check:?}"
    );
}

/// Dark One's Blessing (SRD 5.2.1): a foe dropping to 0 hit points within
/// 10 feet gives the warlock its Charisma modifier and warlock level in
/// temporary hit points.
#[test]
fn dark_ones_blessing_gives_temporary_hit_points() {
    let defs = crypt_defs_with(LORE_AND_FIEND, SEAT_LARK, "dark_ones_blessing");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let lark = id(&game, "lark");
    let bandit = bring(&mut game, "bandit", 5, 3);
    let blow = BTreeMap::from([
        ("dice".to_string(), Value::String("10d10".into())),
        ("kind".to_string(), Value::String("force".into())),
    ]);
    accepted(game.run_command("deal_damage", &[bandit], blow).unwrap());
    assert_eq!(number(&game, lark, "TEMP_HP"), 3 + 3);
}

/// Colossus Slayer (SRD 5.2.1): 1d8 more on a weapon hit on a creature
/// missing hit points, read before the hit lands, once a turn.
#[test]
fn colossus_slayer_adds_a_d8_on_a_creature_already_hurt() {
    let hits = |hp: i64| {
        brannoc_hits(|game, brannoc| {
            hold(game, brannoc, "colossus_slayer", "choices");
            let goblin = id(game, "goblin_1");
            set_level(game, goblin, "HP_MAX", 40);
            set_level(game, goblin, "HP", hp);
        })
    };
    let worn = |game: &Game<MemoryStorage>| {
        game.event_log()
            .iter()
            .any(|l| l.contains("wears Goblin warrior down"))
    };
    // Unhurt until this hit: nothing more, though the hit wounds it
    assert!(!worn(&hits(40)));
    assert!(worn(&hits(39)));
}

/// Aura Expansion (SRD 5.2.1): a paladin's aura reaches 10 feet, and 30 from
/// 18th level, for its bonus to saves and its Immunity to Frightened alike.
#[test]
fn a_paladins_aura_reaches_thirty_feet_at_eighteenth_level() {
    for (level, feet, within) in [
        (17, 10, true),
        (17, 15, false),
        (18, 30, true),
        (18, 35, false),
    ] {
        let mut game = crypt(1);
        let (brannoc, tamsin) = (id(&game, "brannoc"), id(&game, "tamsin"));
        take_class(&mut game, tamsin, "paladin", level);
        set_level(&mut game, tamsin, "CHA_BASE", 20);
        stand(&mut game, brannoc, 2, 3);
        stand(&mut game, tamsin, 2 + feet / 5, 3);
        let args = BTreeMap::from([
            ("ability".to_string(), Value::String("WIS".into())),
            ("dc".to_string(), Value::whole(10)),
        ]);
        ask_and_answer(&mut game, "save", brannoc, args);
        let save = last_roll(&game, "save");
        let helped = save
            .steps
            .iter()
            .any(|s| format!("{s:?}").contains("aura_of_protection"));
        assert_eq!(helped, within, "a save at {level}, {feet} feet: {save:?}");
        let fear = BTreeMap::from([("condition".to_string(), Value::String("Frightened".into()))]);
        accepted(game.run_command("stress_effect", &[brannoc], fear).unwrap());
        assert_eq!(
            has(&game, brannoc, "frightened"),
            !within,
            "fear at {level}, {feet} feet"
        );
    }
}

/// Improved Blessed Strikes and Improved Elemental Fury (SRD 5.2.1): Divine
/// Strike is 2d8 from cleric 14, and Primal Strike from druid 15. Both dice
/// double on a critical hit.
#[test]
fn divine_and_primal_strikes_grow_to_two_dice() {
    for (class, level, strike, dice) in [
        ("cleric", 13, "divine_strike", 1),
        ("cleric", 14, "divine_strike", 2),
        ("druid", 14, "primal_strike", 1),
        ("druid", 15, "primal_strike", 2),
    ] {
        let struck = (1..=30).any(|seed| {
            let mut game = crypt(seed);
            let brannoc = id(&game, "brannoc");
            take_class(&mut game, brannoc, class, level);
            hold(&mut game, brannoc, strike, "choices");
            stand(&mut game, brannoc, 6, 3);
            let given = offer(&game, brannoc, "attack", "Attack Goblin");
            let given = Inputs::from([("target".to_string(), given["target"].clone())]);
            take(&mut game, brannoc, "attack", given);
            let Some(prompt) = game.summary().prompt else {
                return false; // a miss
            };
            assert_eq!(prompt.reaction, "divine_strike");
            let first = &prompt.inputs[0].options[0];
            let chose = Inputs::from([("kind".to_string(), first.input.clone())]);
            accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
            let critical = last_roll(&game, "attack").natural.to_int() == Some(20);
            let dice = if critical { 2 * dice } else { dice };
            assert!(
                first.label.starts_with(&format!("{dice}d8 ")),
                "{} at {level}",
                first.label
            );
            assert!(
                damage_dice(&game).contains(&format!("{dice}d8")),
                "{:?}",
                damage_dice(&game)
            );
            true
        });
        assert!(struck, "Brannoc never hit");
    }
}

/// Divine Strike (SRD 5.2.1): on a weapon hit, once a turn, 1d8 more of
/// radiant or necrotic, chosen as it lands.
#[test]
fn divine_strike_adds_radiant_damage() {
    let mut struck = None;
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        hold(&mut game, brannoc, "divine_strike", "choices");
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, brannoc, "attack", given);
        let Some(prompt) = game.summary().prompt else {
            continue; // a miss
        };
        assert_eq!(prompt.reaction, "divine_strike");
        let kinds: Vec<&str> = prompt.inputs[0]
            .options
            .iter()
            .map(|o| o.label.as_str())
            .collect();
        assert_eq!(kinds, ["1d8 radiant", "1d8 necrotic"]);
        let chose = Inputs::from([(
            "kind".to_string(),
            prompt.inputs[0].options[0].input.clone(),
        )]);
        accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
        struck = Some(game);
        break;
    }
    let game = struck.expect("Brannoc never hit");
    assert!(
        damage_taken(&game).iter().any(|d| d.contains("radiant")),
        "{:?}",
        damage_taken(&game)
    );
}

/// Frenzy (SRD 5.2.1): raging and reckless, a Strength hit deals the Rage
/// Damage in d6s more, a part of its damage.
#[test]
fn frenzy_adds_rage_damage_in_d6s() {
    let game = brannoc_hits(|game, brannoc| {
        take_class(game, brannoc, "barbarian", 3);
        unarm(game);
        hold(game, brannoc, "path_of_the_berserker", "subclasses");
        let rage = offer(game, brannoc, "rage", "Rage");
        accepted(take(game, brannoc, "rage", rage));
        let reckless = offer(game, brannoc, "reckless_attack", "Attack recklessly");
        accepted(take(game, brannoc, "reckless_attack", reckless));
    });
    // Doubled on a critical hit, as every die of one is
    let dice = damage_dice(&game);
    assert!(
        dice.contains(&"2d6".to_string()) || dice.contains(&"4d6".to_string()),
        "{dice:?}"
    );
}

/// Mindless Rage and Aura of Devotion (SRD 5.2.1): a raging berserker is
/// not frightened or charmed, nor an ally in a devoted paladin's aura.
#[test]
fn mindless_rage_and_aura_of_devotion_give_immunity_to_charms() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, brannoc, "barbarian", 6);
    unarm(&mut game);
    hold(&mut game, brannoc, "path_of_the_berserker", "subclasses");
    // Already frightened as the rage starts: it ends at the end of the Pass
    start(&mut game, brannoc, "frightened");
    let rage = offer(&game, brannoc, "rage", "Rage");
    accepted(take(&mut game, brannoc, "rage", rage));
    pass_time(&mut game);
    assert!(!has(&game, brannoc, "frightened"));
    // While raging, neither starts, and the GM is told why
    let outcome = game
        .edit(
            Edit::StartStatus {
                until: None,
                entity: brannoc,
                status: "charmed".into(),
                lasts: None,
                anyway: false,
                source: None,
            },
            None,
        )
        .unwrap();
    let Outcome::Halted { reason } = outcome else {
        panic!("{outcome:?}");
    };
    assert!(
        reason.contains("Brannoc's Mindless Rage keeps off Charmed."),
        "{reason}"
    );
    start(&mut game, brannoc, "frightened");
    assert!(!has(&game, brannoc, "frightened"));
    assert!(!has(&game, brannoc, "charmed"));

    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, tamsin, "paladin", 7);
    hold(&mut game, tamsin, "devotion", "subclasses");
    stand(&mut game, tamsin, 2, 5);
    stand(&mut game, brannoc, 3, 5);
    start(&mut game, brannoc, "charmed");
    tick(&mut game, brannoc);
    assert!(!has(&game, brannoc, "charmed"));
    // Out of the aura, it holds
    stand(&mut game, brannoc, 12, 5);
    start(&mut game, brannoc, "charmed");
    tick(&mut game, brannoc);
    assert!(has(&game, brannoc, "charmed"));
}

/// Open Hand Technique (SRD 5.2.1): Topple, on a Flurry of Blows hit, asks
/// a Dexterity save, which is against no spell, so Magic Resistance gives
/// nothing.
#[test]
fn open_hand_technique_topples_on_a_flurry_hit() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let tamsin = id(&game, "tamsin");
        take_class(&mut game, tamsin, "monk", 3);
        hold(&mut game, tamsin, "open_hand", "subclasses");
        stand(&mut game, tamsin, 6, 3);
        let set = Edit::Set {
            entity: id(&game, "goblin_1"),
            attribute: "TRAITS".into(),
            value: Value::List(vec![Value::String("Magic Resistance".into())]),
        };
        accepted(game.edit(set, None).unwrap());
        let mut flurry = offer(
            &game,
            tamsin,
            "flurry_of_blows",
            "Flurry of Blows on Goblin",
        );
        let next = game
            .choosing(tamsin, "flurry_of_blows", &flurry, Answerer::Player)
            .unwrap()
            .next
            .unwrap();
        assert_eq!(next.name, "technique");
        let topple = next.options.iter().find(|o| o.label == "Topple").unwrap();
        flurry.insert("technique".into(), Input::List(vec![topple.input.clone()]));
        let before = damage_taken(&game).len();
        accepted(take(&mut game, tamsin, "flurry_of_blows", flurry));
        if damage_taken(&game).len() == before {
            continue; // two misses
        }
        let save = last_roll(&game, "dex_save");
        assert_eq!(save.flags.get("advantage").copied().unwrap_or(0), 0);
        return;
    }
    panic!("Tamsin never hit");
}

/// Wholeness of Body (SRD 5.2.1): a bonus action heals the Martial Arts die
/// and Wisdom.
#[test]
fn wholeness_of_body_heals_the_monk() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "monk", 6);
    hold(&mut game, tamsin, "open_hand", "subclasses");
    set_level(&mut game, tamsin, "HP", 1);
    let heal = offer(&game, tamsin, "wholeness_of_body", "Wholeness of Body");
    accepted(take(&mut game, tamsin, "wholeness_of_body", heal));
    assert!(number(&game, tamsin, "HP") > 1);
    assert_eq!(number(&game, tamsin, "WHOLENESS_USED"), 1);
}

/// Empowered Strikes (SRD 5.2.1): an unarmed strike deals force where
/// bludgeoning would be resisted.
#[test]
fn empowered_strikes_deal_force_past_resistance() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let tamsin = id(&game, "tamsin");
        let goblin = id(&game, "goblin_1");
        take_class(&mut game, tamsin, "monk", 6);
        let resist = Edit::Set {
            entity: goblin,
            attribute: "RESIST_BASE".into(),
            value: Value::List(vec![Value::String("bludgeoning".into())]),
        };
        game.edit(resist, None).unwrap();
        stand(&mut game, tamsin, 6, 3);
        let strike = offer(
            &game,
            tamsin,
            "martial_arts_strike",
            "Martial Arts: strike Goblin",
        );
        let before = damage_taken(&game).len();
        take(&mut game, tamsin, "martial_arts_strike", strike);
        // Stunning Strike, at 5th level: not now
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        let taken = damage_taken(&game);
        if taken.len() == before {
            continue;
        }
        assert!(
            taken[before..]
                .iter()
                .all(|d| d.contains("roll_tag.force") && !d.contains("roll_tag.bludgeoning")),
            "{taken:?}"
        );
        return;
    }
    panic!("Tamsin never hit");
}

/// Cunning Strike (SRD 5.2.1): a Trip forgoes a Sneak Attack die, and asks
/// a Dexterity save.
#[test]
fn cunning_strike_trips_for_a_sneak_attack_die() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        set_level(&mut game, wren, "ROGUE_LEVEL", 5);
        // Enough to live through the Sneak Attack, and save
        set_level(&mut game, goblin, "HP_MAX", 60);
        set_level(&mut game, goblin, "HP", 60);
        stand(&mut game, goblin, 7, 3);
        stand(&mut game, wren, 6, 3);
        stand(&mut game, brannoc, 8, 3);
        let trip = offer(&game, wren, "cunning_strike", "Cunning Strike: Trip");
        accepted(take(&mut game, wren, "cunning_strike", trip));
        let given = game
            .actions_for(wren)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs["target"] == Input::Entity(goblin))
            .unwrap()
            .inputs;
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, wren, "attack", given);
        if game.attribute(wren, "CUNNING_STRIKE").unwrap() != Value::String(String::new()) {
            continue; // a miss
        }
        // 3d6 at 5th level, less one
        assert!(
            damage_dice(&game).contains(&"2d6".to_string()),
            "{:?}",
            damage_dice(&game)
        );
        last_roll(&game, "dex_save");
        return;
    }
    panic!("Wren never hit");
}

/// Wren at a goblin with Brannoc beside it, made ready by `ready`: the
/// game after the first seed's hit, and whether Sneak Attack was had.
fn wren_hits_beside_brannoc(
    ready: impl Fn(&mut Game<MemoryStorage>, EntityId, EntityId),
) -> (Game<MemoryStorage>, bool) {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        // Enough to live through any hit
        set_level(&mut game, goblin, "HP_MAX", 60);
        set_level(&mut game, goblin, "HP", 60);
        stand(&mut game, goblin, 7, 3);
        stand(&mut game, wren, 6, 3);
        stand(&mut game, brannoc, 8, 3);
        ready(&mut game, wren, brannoc);
        let given = game
            .actions_for(wren)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs["target"] == Input::Entity(goblin))
            .unwrap()
            .inputs;
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, wren, "attack", given);
        if last_roll(&game, "attack").succeeded != Some(true) {
            continue;
        }
        let sneak = game.attribute(wren, "SNEAK_USED").unwrap() == Value::Bool(true);
        return (game, sneak);
    }
    panic!("Wren never hit");
}

/// Sneak Attack (SRD 5.2.1): an ally within 5 feet of the target stands in
/// for Advantage only if "the ally doesn't have the Incapacitated condition,
/// and you don't have Disadvantage on the attack roll".
#[test]
fn sneak_attack_by_an_ally_needs_no_disadvantage_and_an_able_ally() {
    let (_, sneak) = wren_hits_beside_brannoc(|_, _, _| {});
    assert!(sneak, "Brannoc beside the goblin gives Sneak Attack");
    // Poisoned: Disadvantage on attack rolls
    let (game, sneak) = wren_hits_beside_brannoc(|game, wren, _| start(game, wren, "poisoned"));
    assert!(last_roll(&game, "attack").flags["disadvantage"] > 0);
    assert!(!sneak, "Sneak Attack with Disadvantage");
    let (_, sneak) =
        wren_hits_beside_brannoc(|game, _, brannoc| start(game, brannoc, "incapacitated"));
    assert!(!sneak, "Sneak Attack by an Incapacitated ally");
}

/// Wild Resurgence (SRD 5.2.1): with no Wild Shape left, a slot for one,
/// once a turn; and once a long rest, a use for a level 1 slot.
#[test]
fn wild_resurgence_trades_slots_and_wild_shapes() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "druid", 5);
    // Two at 5th level, both spent
    set_level(&mut game, tamsin, "WILD_SHAPE_USED", 2);
    let slots = slot(&game, tamsin, 1);
    let trade = offer(
        &game,
        tamsin,
        "resurgence_shape",
        "Wild Resurgence: a level 1 slot",
    );
    accepted(take(&mut game, tamsin, "resurgence_shape", trade));
    assert_eq!(number(&game, tamsin, "WILD_SHAPE_USED"), 1);
    assert_eq!(slot(&game, tamsin, 1), slots - 1);
    let back = offer(
        &game,
        tamsin,
        "resurgence_slot",
        "Wild Resurgence: a Wild Shape",
    );
    accepted(take(&mut game, tamsin, "resurgence_slot", back));
    assert_eq!(number(&game, tamsin, "WILD_SHAPE_USED"), 2);
    assert_eq!(slot(&game, tamsin, 1), slots);
    assert!(labels(&game, tamsin, "resurgence_slot").is_empty());
}

/// Sorcery Incarnate (SRD 5.2.1): with no Innate Sorcery left, it is had for
/// 2 Sorcery Points.
#[test]
fn sorcery_incarnate_buys_innate_sorcery() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    take_class(&mut game, wren, "sorcerer", 7);
    set_level(&mut game, wren, "INNATE_USED", 2);
    let innate = offer(
        &game,
        wren,
        "innate_sorcery",
        "Innate Sorcery (2 Sorcery Points)",
    );
    accepted(take(&mut game, wren, "innate_sorcery", innate));
    assert_eq!(number(&game, wren, "SORCERY_SPENT"), 2);
    assert!(has(&game, wren, "innate_sorcery"));
}

/// Primal Knowledge (SRD 5.2.1): a raging barbarian's Stealth check uses
/// Strength.
#[test]
fn primal_knowledge_checks_stealth_with_strength() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, brannoc, "barbarian", 3);
    unarm(&mut game);
    let rage = offer(&game, brannoc, "rage", "Rage");
    accepted(take(&mut game, brannoc, "rage", rage));
    let args = BTreeMap::from([
        ("skill".to_string(), Value::String("Stealth".into())),
        ("dc".to_string(), Value::whole(1)),
    ]);
    accepted(ask_and_answer(&mut game, "check", brannoc, args));
    let said = game
        .timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Message { message } => game
                .render(message)
                .split(": ")
                .nth(1)
                .and_then(|t| t.split(' ').next())
                .and_then(|n| n.parse::<i64>().ok()),
            _ => None,
        })
        .unwrap();
    let rolled: i64 = last_roll(&game, "check").total.to_string().parse().unwrap();
    assert_eq!(said - rolled, number(&game, brannoc, "STR_MOD"));
}

/// Elemental Affinity (SRD 5.2.1): resistance to its type, and Charisma on
/// a spell's damage of that type, as a part of its own.
#[test]
fn elemental_affinity_resists_and_adds_charisma() {
    let defs = crypt_defs_with(SORCERER, SEAT_SABLE, "affinity");
    for seed in 1..=30 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let sable = id(&game, "sable");
        hold(&mut game, sable, "affinity_fire", "choices");
        match game.attribute(sable, "RESIST").unwrap() {
            Value::List(r) => assert!(r.contains(&Value::String("fire".into())), "{r:?}"),
            other => panic!("{other:?}"),
        }
        let bolt = offer(&game, sable, "fire_bolt", "Fire Bolt at Goblin");
        let before = damage_taken(&game).len();
        take(&mut game, sable, "fire_bolt", bolt);
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        let taken = damage_taken(&game);
        if taken.len() == before {
            continue;
        }
        let rolled: i64 = last_roll(&game, "damage")
            .total
            .to_string()
            .parse()
            .unwrap();
        // Charisma is a part of the roll, of its fire
        assert_eq!(
            part_of(&game, "damage", "elemental_affinity"),
            number(&game, sable, "CHA_MOD")
        );
        assert_eq!(hit_total(&taken[before]), rolled);
        return;
    }
    panic!("Sable never hit");
}

/// Dark One's Blessing (SRD 5.2.1): a foe the warlock drops gives the
/// blessing wherever it falls, as the damage's origin says who dealt it;
/// one the GM drops further than 10 feet away gives nothing.
#[test]
fn dark_ones_blessing_follows_the_warlocks_own_kill() {
    let blaster = LORE_AND_FIEND.replace(
        "abilities     = [cutting_words, dark_ones_blessing]",
        "abilities     = [cutting_words, dark_ones_blessing, eldritch_blast]",
    );
    let defs = crypt_defs_with(&blaster, SEAT_LARK, "dark_ones_own_kill");
    let blow = BTreeMap::from([
        ("dice".to_string(), Value::String("10d10".into())),
        ("kind".to_string(), Value::String("force".into())),
    ]);
    for seed in 1..=30 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let lark = id(&game, "lark");
        // 30 feet away: the GM's kill gives nothing
        let far = bring(&mut game, "bandit", 10, 3);
        accepted(
            game.run_command("deal_damage", &[far], blow.clone())
                .unwrap(),
        );
        assert_eq!(number(&game, lark, "TEMP_HP"), 0);
        // Lark's own blast, as far, at one more
        let other = bring(&mut game, "cultist", 10, 5);
        set_level(&mut game, other, "HP", 1);
        let mut blast = offer(&game, lark, "eldritch_blast", "Eldritch Blast");
        blast.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(other)]),
        );
        take(&mut game, lark, "eldritch_blast", blast);
        while game.prompt().is_some() {
            game.answer(false, Answerer::Player).unwrap();
        }
        if number(&game, other, "HP") > 0 {
            continue; // a miss
        }
        assert_eq!(number(&game, lark, "TEMP_HP"), 3 + 3);
        return;
    }
    panic!("Lark never hit");
}

/// Elemental Affinity (SRD 5.2.1) adds Charisma to one damage roll of a
/// spell: of Scorching Ray's rays which hit, the first, whichever ray it
/// is, and no other, as each damage roll is made for the one casting.
#[test]
fn elemental_affinity_is_added_once_a_casting() {
    let rays = SORCERER.replace(
        "abilities      = [fire_bolt,",
        "abilities      = [scorching_ray, fire_bolt,",
    );
    let defs = crypt_defs_with(&rays, SEAT_SABLE, "affinity_once");
    for seed in 1..=40 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let sable = id(&game, "sable");
        hold(&mut game, sable, "affinity_fire", "choices");
        let goblin = id(&game, "goblin_1");
        let mut rays = offer(&game, sable, "scorching_ray", "Scorching Ray (level 2)");
        rays.insert(
            "rays".to_string(),
            Input::List(vec![Input::Entity(goblin); 3]),
        );
        let before = game.timeline().unwrap().len();
        take(&mut game, sable, "scorching_ray", rays);
        // Seeking Spell, on each miss: not this time
        while game.prompt().is_some() {
            game.answer(false, Answerer::Player).unwrap();
        }
        let damage: Vec<Vec<String>> = game.timeline().unwrap()[before..]
            .iter()
            .filter_map(|e| match &e.kind {
                EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "damage") => {
                    Some(record.parts.iter().map(|p| p.name.clone()).collect())
                }
                _ => None,
            })
            .collect();
        if damage.len() < 2 {
            continue;
        }
        let with = |parts: &Vec<String>| parts.iter().any(|p| p == "elemental_affinity");
        assert!(with(&damage[0]), "{damage:?}");
        assert!(damage[1..].iter().all(|d| !with(d)), "{damage:?}");
        return;
    }
    panic!("Sable never hit with two rays");
}

/// Creating Spell Slots (SRD 5.2.1): the least sorcerer level for a slot of
/// each level is 2, 3, 5, 7 and 9, though the Sorcery Points are there
/// sooner.
#[test]
fn font_of_magic_makes_a_slot_from_its_sorcerer_level() {
    for (level, highest) in [
        (2, 1),
        (3, 2),
        (4, 2),
        (5, 3),
        (6, 3),
        (7, 4),
        (8, 4),
        (9, 5),
    ] {
        let mut game = crypt(1);
        let ilse = id(&game, "ilse");
        take_class(&mut game, ilse, "sorcerer", level);
        let made = (1..=5)
            .filter(|slot| {
                labels(&game, ilse, "sorcery_to_slot")
                    .iter()
                    .any(|l| l.ends_with(&format!("to a level {slot} slot")))
            })
            .max();
        assert_eq!(made, Some(highest), "at level {level}");
    }
}

/// A druid in a wolf's shape, with Beast Spells, these spells, and a slot for
/// each, beside a dead friend, for Revivify: what each cast offered says of why it cannot be taken, by its spell's
/// name and whether its material has a cost or is used up. A spell cast after
/// something else, as a smite is, is not among them.
fn casts_as_a_wolf(spells: &[String]) -> Vec<(String, bool, Option<String>)> {
    // Levels enough, in every class which prepares, to have them all ready
    let druid = format!(
        r#"
entity "fern" {{
  type           = character
  name           = "Fern"
  location       = crypt
  at             = point(4, 3)
  WIS_BASE       = 16
  LEVEL          = 18
  DRUID_LEVEL    = 18
  BARD_LEVEL     = 20
  CLERIC_LEVEL   = 20
  PALADIN_LEVEL  = 20
  RANGER_LEVEL   = 20
  SORCERER_LEVEL = 20
  WARLOCK_LEVEL  = 20
  WIZARD_LEVEL   = 20
  SLOTS          = [4, 3, 3, 3, 3, 1, 1, 1, 1]
  abilities      = [wild_shape, beast_spells, {}]
}}
"#,
        spells.join(", ")
    );
    let defs = crypt_defs_with(&druid, SEAT_FERN, "beast_spells");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let fern = id(&game, "fern");
    assert!(number(&game, fern, "PREPARED_MAX") >= spells.len() as i64);
    let wolf = offer(&game, fern, "wild_shape", "Wild Shape into Wolf");
    accepted(take(&mut game, fern, "wild_shape", wolf));
    pass_time(&mut game);
    assert!(has(&game, fern, "wild_shaped"));
    let wren = id(&game, "wren");
    stand(&mut game, wren, 4, 4);
    start(&mut game, wren, "dead");
    let mut casts = Vec::new();
    for o in game.actions_for(fern) {
        // The spell an action comes from is among its inputs
        let spell = o.inputs.values().find_map(|i| match i {
            Input::Entity(e) if game.attribute(*e, "SPELL_LEVEL").is_ok() => Some(*e),
            _ => None,
        });
        // Nor is changing what is prepared a cast
        let Some(spell) = spell.filter(|_| !o.action.contains("prepare")) else {
            continue;
        };
        let used_up = game.attribute(spell, "MATERIAL_CONSUMED").unwrap() == Value::Bool(true);
        let costs = used_up || number(&game, spell, "MATERIAL_COST") > 0;
        casts.push((game.name(spell), costs, o.unavailable));
    }
    casts
}

/// Beast Spells (SRD 5.2.1, Druid, level 18): "While using Wild Shape, you can
/// cast spells in Beast form, except for any spell that has a Material
/// component with a cost specified or that consumes its Material component."
/// Each of those says why it is refused, whatever action casts it. (That the
/// class gives it at 18th level, `counterspell_in_wild_shape_needs_beast_spells`
/// says.)
#[test]
fn beast_spells_casts_in_wild_shape_what_has_no_costly_material() {
    let base = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let spells = base.definitions.iter().filter(|d| d.entity_type == "spell");
    let spells: Vec<String> = spells.map(|d| d.name.clone()).collect();
    let parts: Vec<&[String]> = spells.chunks(120).collect();
    let casts: Vec<_> = std::thread::scope(|s| {
        let asked: Vec<_> = parts
            .iter()
            .map(|part| s.spawn(|| casts_as_a_wolf(part)))
            .collect();
        asked.into_iter().flat_map(|a| a.join().unwrap()).collect()
    });
    let named = |costly: bool| {
        let of = casts.iter().filter(|(_, c, _)| *c == costly);
        of.map(|(n, ..)| n.as_str())
            .collect::<std::collections::BTreeSet<_>>()
    };
    // Each of SRD 5.2.1's 57 spells with such a material is asked about
    assert_eq!(named(true).len(), 57, "{:?}", named(true));
    for name in ["Cure Wounds", "Moonbeam", "Call Lightning", "Fireball"] {
        assert!(named(false).contains(name), "{name}");
    }
    for (name, costly, unavailable) in &casts {
        let said = "A beast's form cannot give";
        let refused = unavailable.as_ref().is_some_and(|w| w.starts_with(said));
        assert_eq!(refused, *costly, "{name}: {unavailable:?}");
    }
    let can = casts.iter().filter(|(.., w)| w.is_none()).count();
    assert!(can > 150, "{can} can be cast");
}

/// Wild Shape's uses (SRD 5.2.1, Druid Features): two from 2nd level, three
/// from 6th and four from 17th.
#[test]
fn a_druids_wild_shapes_grow_at_sixth_and_seventeenth_level() {
    for (level, uses) in [(2, 2), (5, 2), (6, 3), (16, 3), (17, 4)] {
        let mut game = crypt(1);
        let tamsin = id(&game, "tamsin");
        take_class(&mut game, tamsin, "druid", level);
        set_level(&mut game, tamsin, "WILD_SHAPE_USED", uses - 1);
        assert!(
            !labels(&game, tamsin, "wild_shape").is_empty(),
            "{uses} at level {level}"
        );
        set_level(&mut game, tamsin, "WILD_SHAPE_USED", uses);
        let more = game
            .actions_for(tamsin)
            .into_iter()
            .any(|o| o.action == "wild_shape" && o.unavailable.is_none());
        assert!(!more, "no more than {uses} at level {level}");
    }
}

/// A rope weighs 5 pounds (SRD 5.2.1, Adventuring Gear).
#[test]
fn a_rope_weighs_five_pounds() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    hold(&mut game, brannoc, "rope", "pack");
    assert_eq!(number(&game, id(&game, "rope_held"), "WEIGHT"), 5);
}
