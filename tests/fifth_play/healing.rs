//! Healing, potions, Channel Divinity and the conditions magic ends.

use super::*;

/// Lesser Restoration ends one condition, chosen, of Blinded, Deafened,
/// Paralyzed and Poisoned, as a bonus action.
#[test]
fn lesser_restoration_ends_the_condition_chosen() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    start(&mut game, brannoc, "deafened");
    start(&mut game, brannoc, "poisoned");
    let offered = labels(&game, tamsin, "lesser_restoration");
    assert!(
        offered
            .iter()
            .any(|l| l.starts_with("Lesser Restoration on Brannoc")),
        "{offered:?}"
    );

    let mut given = offer(
        &game,
        tamsin,
        "lesser_restoration",
        "Lesser Restoration on Brannoc",
    );
    given.insert(
        "condition".to_string(),
        Input::Value {
            value: Value::block(charming_rpg_dsl::model::BlockKind::Status, "deafened"),
        },
    );
    // A bonus action, not an action: with no action left it can be cast,
    // and with no bonus action it cannot
    let spend = |game: &mut Game<MemoryStorage>, what: &str, n: i64| {
        let set = Edit::Set {
            entity: tamsin,
            attribute: what.into(),
            value: Value::whole(n),
        };
        game.edit(set, None).unwrap();
    };
    spend(&mut game, "BONUS_ACTIONS", 0);
    assert!(
        !matches!(
            take(&mut game, tamsin, "lesser_restoration", given.clone()),
            Outcome::Accepted { .. }
        ),
        "cast with no bonus action"
    );
    spend(&mut game, "BONUS_ACTIONS", 1);
    spend(&mut game, "ACTIONS", 0);
    let slots = slot(&game, tamsin, 2);
    accepted(take(&mut game, tamsin, "lesser_restoration", given));
    assert_eq!(slot(&game, tamsin, 2), slots - 1);
    assert!(!has(&game, brannoc, "deafened"));
    assert!(has(&game, brannoc, "poisoned"));
}

/// Spiritual Weapon lasts while its caster concentrates: casting another
/// concentration spell ends it, and the weapon goes at once.
#[test]
fn spiritual_weapon_goes_when_concentration_ends() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let mut there = offer(&game, tamsin, "spiritual_weapon", "Spiritual Weapon");
    there.insert(
        "there".to_string(),
        Input::Point {
            point: Point::whole(3, 6).unwrap(),
            version: None,
        },
    );
    accepted(take(&mut game, tamsin, "spiritual_weapon", there));
    let weapons = |g: &Game<MemoryStorage>| {
        g.world()
            .entities
            .iter()
            .filter(|e| e.definition.as_deref() == Some("spiritual_weapon_token"))
            .count()
    };
    assert_eq!(weapons(&game), 1);
    game.advance_time(1).unwrap();
    assert_eq!(weapons(&game), 1, "it lasts while the caster concentrates");

    // Shield of Faith needs concentration too, so the weapon goes
    let mut shield = offer(
        &game,
        tamsin,
        "shield_of_faith",
        "Shield of Faith on Brannoc (ends Spiritual weapon)",
    );
    shield.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, tamsin, "shield_of_faith", shield));
    assert_eq!(weapons(&game), 0);
    assert!(labels(&game, tamsin, "swing_spiritual_weapon").is_empty());
}

/// Spiritual Weapon (SRD 5.2.1): "you can immediately make one melee spell
/// attack against one creature within 5 feet of the force", for "1d8 plus your
/// spellcasting ability modifier", and "1d8 for every slot level above 2"; and
/// "as a Bonus Action on your later turns, you can move the force up to 20 feet
/// and repeat the attack". Brannoc casts it with Wisdom, from a 3rd-level slot.
#[test]
fn spiritual_weapon_strikes_as_it_is_cast_and_follows_its_foe() {
    let make = paladin("spiritual_weapon", "spectral");
    let mut hits = [0, 0];
    for seed in 1..=12 {
        let mut game = make(seed);
        let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
        let slots = [0, 1, 1, 0, 0, 0, 0, 0, 0].map(Value::whole).to_vec();
        let set = Edit::Set {
            entity: brannoc,
            attribute: "SLOTS".into(),
            value: Value::List(slots),
        };
        accepted(game.edit(set, None).unwrap());
        set_level(&mut game, brannoc, "WIS_BASE", 18);
        let plus = number(&game, brannoc, "WIS_MOD");
        assert!(plus >= 4, "{plus}");
        set_level(&mut game, goblin, "HP_MAX", 200);
        set_level(&mut game, goblin, "HP", 200);
        let other = id(&game, "goblin_2");
        stand(&mut game, other, 12, 8);
        stand(&mut game, goblin, 8, 3);
        let bonus = number(&game, brannoc, "PROF") + plus;

        let at = |x, y| Input::Point {
            point: Point::whole(x, y).unwrap(),
            version: None,
        };
        let mut cast = offer(&game, brannoc, "spiritual_weapon", "Spiritual Weapon");
        cast.insert("level".to_string(), Input::of(&Value::whole(3)));
        cast.insert("there".to_string(), at(9, 3));
        cast.insert(
            "target".to_string(),
            Input::List(vec![Input::Entity(goblin)]),
        );
        accepted(take(&mut game, brannoc, "spiritual_weapon", cast));
        assert_eq!(last_bonus(&game, "attack"), bonus);
        let struck = |game: &Game<MemoryStorage>, before: i64| {
            let lost = before - number(game, goblin, "HP");
            if lost > 0 {
                let blow = last_roll(game, "damage");
                let dice = &blow.parts[0].dice;
                assert!(dice == "2d8" || dice == "4d8", "{dice}");
                assert_eq!(lost, blow.total.to_string().parse::<i64>().unwrap());
                let most = if dice == "2d8" { 16 } else { 32 };
                assert!((2 + plus..=most + plus).contains(&lost), "{lost} of {dice}");
            }
            lost > 0
        };
        hits[0] += i32::from(struck(&game, 200));

        // 25 feet from the weapon, it comes 20 feet, and strikes
        set_level(&mut game, brannoc, "BONUS_ACTIONS", 1);
        stand(&mut game, goblin, 4, 3);
        let before = number(&game, goblin, "HP");
        let swing = offer(
            &game,
            brannoc,
            "swing_spiritual_weapon",
            "Spiritual weapon strikes Goblin",
        );
        accepted(take(&mut game, brannoc, "swing_spiritual_weapon", swing));
        assert_eq!(last_bonus(&game, "attack"), bonus);
        let weapon = game
            .world()
            .things()
            .find(|e| e.definition.as_deref() == Some("spiritual_weapon_token"))
            .map(|e| e.id)
            .unwrap();
        assert_eq!(
            game.world().position(weapon),
            Some(Point::whole(5, 3).unwrap())
        );
        hits[1] += i32::from(struck(&game, before));

        // 30 feet from it, it cannot reach
        set_level(&mut game, brannoc, "BONUS_ACTIONS", 1);
        stand(&mut game, goblin, 11, 3);
        let strikes = labels(&game, brannoc, "swing_spiritual_weapon");
        assert!(strikes.is_empty(), "{strikes:?}");
    }
    assert!(hits[0] > 0 && hits[1] > 0, "{hits:?}");
}

/// Cure Wounds heals 2d8 + the spellcasting modifier, with Disciple of
/// Life's 2 + the spell's level: from 2 + 3 + 3 = 8 to 16 + 3 + 3 = 22.
#[test]
fn cure_wounds_heals_two_dice() {
    let mut healed = Vec::new();
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let tamsin = id(&game, "tamsin");
        let brannoc = id(&game, "brannoc");
        let low = Edit::Set {
            entity: brannoc,
            attribute: "HP".into(),
            value: Value::whole(1),
        };
        game.edit(low, None).unwrap();
        let mut given = offer(&game, tamsin, "cure_wounds", "Cure Wounds on Brannoc");
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        accepted(take(&mut game, tamsin, "cure_wounds", given));
        healed.push(number(&game, brannoc, "HP") - 1);
    }
    assert!(healed.iter().all(|h| (8..=22).contains(h)), "{healed:?}");
    assert!(healed.iter().any(|h| *h > 14), "{healed:?}");
}

/// Cure Wounds heals "a creature you touch", and Healing Word "a creature of
/// your choice" (SRD 5.2.1), an Undead as any other: neither says it has no
/// effect on one.
#[test]
fn cure_wounds_and_healing_word_heal_an_undead() {
    for (spell, label) in [
        ("cure_wounds", "Cure Wounds on Brannoc"),
        ("healing_word", "Healing Word on Brannoc"),
    ] {
        let mut game = crypt(1);
        let (tamsin, brannoc) = (id(&game, "tamsin"), id(&game, "brannoc"));
        let undead = Edit::Set {
            entity: brannoc,
            attribute: "KIND".into(),
            value: Value::List(vec![Value::String("undead".into())]),
        };
        game.edit(undead, None).unwrap();
        set_level(&mut game, brannoc, "HP", 1);
        let mut given = offer(&game, tamsin, spell, label);
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        accepted(take(&mut game, tamsin, spell, given));
        assert!(number(&game, brannoc, "HP") > 1, "{spell}");
    }
}

/// The Log says a healing roll as it says a d20 test's: the dice, and what
/// was added to it, so a player sees what healed them and what changed it.
#[test]
fn the_log_says_a_healing_roll_and_what_added_to_it() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    let low = Edit::Set {
        entity: brannoc,
        attribute: "HP".into(),
        value: Value::whole(1),
    };
    game.edit(low, None).unwrap();
    let mut given = offer(&game, tamsin, "cure_wounds", "Cure Wounds on Brannoc");
    given.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, tamsin, "cure_wounds", given));
    let log = game.event_log();
    assert!(
        log.iter().any(|l| l.starts_with("Tamsin rolls 2d8")),
        "{log:?}"
    );
}

/// A spell cast with a higher slot assumes the higher level (SRD 5.2.1):
/// with only 2nd-level slots left, Cure Wounds, Healing Word and Guiding
/// Bolt are still offered, spend a 2nd-level slot, heal or hurt with their
/// extra dice, and Disciple of Life adds 2 + the slot's level.
#[test]
fn healing_and_guiding_bolt_can_use_a_higher_slot() {
    let mut healed = Vec::new();
    let mut word = Vec::new();
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let tamsin = id(&game, "tamsin");
        let brannoc = id(&game, "brannoc");
        only_second_slots(&mut game, tamsin, 2);
        let low = Edit::Set {
            entity: brannoc,
            attribute: "HP".into(),
            value: Value::whole(1),
        };
        game.edit(low, None).unwrap();
        let offered = game.actions_for(tamsin);
        assert!(
            offered
                .iter()
                .filter(|o| o.action == "cure_wounds")
                .all(|o| o.unavailable.is_none()),
            "greyed out"
        );
        let mut given = offer(&game, tamsin, "cure_wounds", "Cure Wounds on Brannoc");
        given.insert("level".to_string(), Input::of(&Value::whole(2)));
        accepted(take(&mut game, tamsin, "cure_wounds", given));
        assert_eq!(slot(&game, tamsin, 2), 1);
        let after_cure = number(&game, brannoc, "HP");
        healed.push(after_cure - 1);

        // A turn later: one spell with a slot is cast a turn
        let next = Edit::Set {
            entity: tamsin,
            attribute: "SLOT_SPELL_LEFT".into(),
            value: Value::whole(1),
        };
        game.edit(next, None).unwrap();
        let mut given = offer(&game, tamsin, "healing_word", "Healing Word on Brannoc");
        given.insert("level".to_string(), Input::of(&Value::whole(2)));
        accepted(take(&mut game, tamsin, "healing_word", given));
        assert_eq!(slot(&game, tamsin, 2), 0);
        word.push(number(&game, brannoc, "HP") - after_cure);
    }
    // 4d8 + 3 + (2 + 2) is at least 11, and more than 1st level's most, 22
    assert!(healed.iter().all(|h| *h >= 11), "{healed:?}");
    assert!(healed.iter().any(|h| *h > 22), "{healed:?}");
    // 4d4 + 3 + 4 is at least 11, unless Brannoc's hit points are full
    assert!(word.iter().all(|h| *h >= 0), "{word:?}");

    // Guiding Bolt: 5d6 at 2nd level
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let tamsin = id(&game, "tamsin");
        only_second_slots(&mut game, tamsin, 2);
        let mut given = offer(&game, tamsin, "guiding_bolt", "Guiding Bolt at Goblin");
        given.insert("level".to_string(), Input::of(&Value::whole(2)));
        accepted(take(&mut game, tamsin, "guiding_bolt", given));
        assert_eq!(slot(&game, tamsin, 2), 1);
        if damage_taken(&game).is_empty() {
            continue;
        }
        let dice = damage_dice(&game);
        assert!(dice.iter().any(|d| d == "5d6" || d == "10d6"), "{dice:?}");
        return;
    }
    panic!("Guiding Bolt never hit");
}

/// Burning Hands adds 1d6 a slot level above the 1st, and Bless one more
/// target.
#[test]
fn burning_hands_and_bless_grow_with_the_slot() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    only_second_slots(&mut game, ilse, 1);
    stand(&mut game, ilse, 6, 3);
    let mut cast = offer(&game, ilse, "burning_hands", "Burning Hands");
    cast.insert("level".to_string(), Input::of(&Value::whole(2)));
    cast.insert(
        "cone".to_string(),
        Input::Area {
            area: Point::whole(7, 3).unwrap(),
            shape: None,
            version: None,
        },
    );
    accepted(take(&mut game, ilse, "burning_hands", cast));
    assert_eq!(slot(&game, ilse, 2), 0);
    assert_eq!(last_roll(&game, "damage").parts[0].dice, "4d6");

    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let all: Vec<_> = ["brannoc", "wren", "ilse", "novice"]
        .iter()
        .map(|n| id(&game, n))
        .collect();
    for (i, who) in all.iter().enumerate() {
        stand(&mut game, *who, 4 + i as i64, 3);
    }
    let four = Input::List(all.iter().map(|w| Input::Entity(*w)).collect());
    let mut first = offer(&game, tamsin, "bless", "Bless");
    first.insert("level".to_string(), Input::of(&Value::whole(1)));
    first.insert("who".to_string(), four.clone());
    assert!(
        !matches!(
            take(&mut game, tamsin, "bless", first),
            Outcome::Accepted { .. }
        ),
        "four with a 1st-level slot"
    );
    let mut second = offer(&game, tamsin, "bless", "Bless at 2nd level");
    second.insert("who".to_string(), four);
    accepted(take(&mut game, tamsin, "bless", second));
    assert!(has(&game, all[3], "blessed"));
}

/// A dead creature has no Hit Points and cannot regain them (SRD 5.2.1, the
/// Dead condition), so a spell for allies leaves it out: Bless is refused for
/// a dead ally, as the living are not.
#[test]
fn the_dead_are_no_ally_to_bless() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let (brannoc, wren) = (id(&game, "brannoc"), id(&game, "wren"));
    stand(&mut game, brannoc, 4, 3);
    stand(&mut game, wren, 5, 3);
    start(&mut game, brannoc, "dead");
    let bless = |game: &Game<MemoryStorage>, who: EntityId| {
        let mut given = offer(game, tamsin, "bless", "Bless");
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        given.insert("who".to_string(), Input::List(vec![Input::Entity(who)]));
        given
    };
    let dead = bless(&game, brannoc);
    let refused = game
        .submit_as(Some(tamsin), "bless", &dead, Answerer::Player)
        .unwrap();
    assert!(matches!(refused, Outcome::Rejected { .. }), "{refused:?}");
    let living = bless(&game, wren);
    accepted(take(&mut game, tamsin, "bless", living));
    assert!(has(&game, wren, "blessed"));
}

/// Divine Spark's harm is "Necrotic or Radiant damage (your choice)" (SRD
/// 5.2.1, Cleric, Channel Divinity): the cleric chooses.
#[test]
fn divine_spark_harms_with_the_damage_chosen() {
    for kind in ["radiant", "necrotic"] {
        let mut game = crypt(1);
        let tamsin = id(&game, "tamsin");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, tamsin, 4, 3);
        stand(&mut game, goblin, 6, 3);
        let mut given = offer(
            &game,
            tamsin,
            "divine_spark_harm",
            "Divine Spark: harm Goblin",
        );
        given.insert("kind".to_string(), Input::of(&Value::String(kind.into())));
        accepted(take(&mut game, tamsin, "divine_spark_harm", given));
        let lines = said(&game);
        assert!(lines.iter().any(|l| l.contains(kind)), "{kind}: {lines:?}");
    }
}

/// Divine Spark (SRD 5.2.1): "You roll an additional d8 when you reach
/// Cleric levels 7 (2d8), 13 (3d8), and 18 (4d8)." Heal and harm alike, and
/// their labels say how many.
#[test]
fn divine_spark_adds_a_d8_at_cleric_levels_7_13_and_18() {
    for (level, dice) in [(6, "1d8"), (7, "2d8"), (13, "3d8"), (18, "4d8")] {
        let mut game = crypt(1);
        let tamsin = id(&game, "tamsin");
        let wren = id(&game, "wren");
        let goblin = id(&game, "goblin_1");
        set_level(&mut game, tamsin, "CLERIC_LEVEL", level);
        stand(&mut game, tamsin, 4, 3);
        stand(&mut game, wren, 5, 3);
        stand(&mut game, goblin, 6, 3);
        let heal = labels(&game, tamsin, "divine_spark_heal");
        assert!(
            heal.iter().any(|l| l.contains(&format!("({dice} + "))),
            "{level}: {heal:?}"
        );
        let harm = labels(&game, tamsin, "divine_spark_harm");
        assert!(
            harm.iter().any(|l| l.contains(&format!("({dice} + "))),
            "{level}: {harm:?}"
        );
        let given = offer(
            &game,
            tamsin,
            "divine_spark_heal",
            "Divine Spark: heal Wren",
        );
        accepted(take(&mut game, tamsin, "divine_spark_heal", given));
        assert_eq!(
            last_roll(&game, "healing").parts[0].dice,
            dice,
            "heal at {level}"
        );
        let again = Edit::Set {
            entity: tamsin,
            attribute: "ACTIONS".into(),
            value: Value::whole(1),
        };
        game.edit(again, None).unwrap();
        let mut given = offer(
            &game,
            tamsin,
            "divine_spark_harm",
            "Divine Spark: harm Goblin",
        );
        given.insert(
            "kind".to_string(),
            Input::of(&Value::String("radiant".into())),
        );
        accepted(take(&mut game, tamsin, "divine_spark_harm", given));
        assert_eq!(
            last_roll(&game, "damage").parts[0].dice,
            dice,
            "harm at {level}"
        );
    }
}

/// Preserve Life heals only the Bloodied (SRD 5.2.1), so a Life cleric is
/// not offered it, and so does not spend a use of Channel Divinity, with
/// nobody within 30 feet to heal.
#[test]
fn preserve_life_is_offered_only_when_it_can_heal() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    assert!(labels(&game, tamsin, "preserve_life").is_empty());
    let low = Edit::Set {
        entity: brannoc,
        attribute: "HP".into(),
        value: Value::whole(1),
    };
    game.edit(low, None).unwrap();
    let offered = labels(&game, tamsin, "preserve_life");
    assert_eq!(offered.len(), 1, "{offered:?}");
    accepted(give(&mut game, tamsin, "preserve_life", "Brannoc", 10));
    assert!(number(&game, brannoc, "HP") > 1);
    // The Log says who regained what from what, as a rolled heal does
    let healed = number(&game, brannoc, "HP") - 1;
    let said = format!("Brannoc regains {healed} hit points from Preserve Life.");
    let log = game.event_log();
    assert!(log.iter().any(|l| l == &said), "{said}: {log:?}");
}

/// Tamsin gives a creature some of Preserve Life's hit points, by the action
/// which begins it or the one which goes on with it.
fn give(
    game: &mut Game<MemoryStorage>,
    tamsin: EntityId,
    action: &str,
    to: &str,
    amount: i64,
) -> Outcome {
    let mut given = offer(game, tamsin, action, &format!("Preserve Life on {to}"));
    given.insert("amount".to_string(), Input::of(&Value::whole(amount)));
    take(game, tamsin, action, given)
}

/// Preserve Life (SRD 5.2.1): "a number of Hit Points equal to five times your
/// Cleric level. Choose Bloodied creatures within 30 feet of yourself (which
/// can include you), and divide those Hit Points among them." Tamsin, of the
/// 3rd level, has 15 for three who each lack more, with one action and one use
/// of Channel Divinity.
#[test]
fn preserve_life_divides_its_hit_points_and_gives_no_more() {
    let mut game = crypt(1);
    let [tamsin, brannoc, wren, ilse] = ["tamsin", "brannoc", "wren", "ilse"].map(|k| id(&game, k));
    for (who, x) in [(tamsin, 3), (brannoc, 4), (wren, 5), (ilse, 6)] {
        stand(&mut game, who, x, 3);
    }
    for who in [brannoc, wren, ilse] {
        set_level(&mut game, who, "HP_MAX", 100);
        set_level(&mut game, who, "HP", 1);
    }
    assert!(labels(&game, tamsin, "preserve_life_more").is_empty());
    // No more than the 15
    let refused = give(&mut game, tamsin, "preserve_life", "Brannoc", 16);
    assert!(matches!(refused, Outcome::Rejected { .. }), "{refused:?}");
    accepted(give(&mut game, tamsin, "preserve_life", "Brannoc", 8));
    assert_eq!(number(&game, brannoc, "HP"), 9);
    // Wren and Ilse, whom she has not chosen, have nothing yet
    assert_eq!(number(&game, wren, "HP"), 1);
    assert_eq!(number(&game, ilse, "HP"), 1);
    // The rest, though her action is spent, and no more than the rest
    assert_eq!(number(&game, tamsin, "ACTIONS"), 0);
    let refused = give(&mut game, tamsin, "preserve_life_more", "Wren", 8);
    assert!(matches!(refused, Outcome::Rejected { .. }), "{refused:?}");
    accepted(give(&mut game, tamsin, "preserve_life_more", "Wren", 5));
    accepted(give(&mut game, tamsin, "preserve_life_more", "Ilse", 2));
    let regained: i64 = [brannoc, wren, ilse]
        .iter()
        .map(|w| number(&game, *w, "HP") - 1)
        .sum();
    assert_eq!(regained, 15);
    assert!(labels(&game, tamsin, "preserve_life_more").is_empty());
}

/// "This feature can restore a creature to no more than half its Hit Point
/// maximum", and what is not given is lost as the turn ends.
#[test]
fn preserve_life_stops_at_half_and_at_the_end_of_the_turn() {
    let mut game = crypt(1);
    let [tamsin, brannoc, wren] = ["tamsin", "brannoc", "wren"].map(|k| id(&game, k));
    for (who, x) in [(tamsin, 3), (brannoc, 4), (wren, 5)] {
        stand(&mut game, who, x, 3);
    }
    set_level(&mut game, brannoc, "HP_MAX", 20);
    set_level(&mut game, brannoc, "HP", 6);
    set_level(&mut game, wren, "HP", 1);
    let refused = give(&mut game, tamsin, "preserve_life", "Brannoc", 5);
    assert!(matches!(refused, Outcome::Rejected { .. }), "{refused:?}");
    accepted(give(&mut game, tamsin, "preserve_life", "Brannoc", 4));
    assert_eq!(number(&game, brannoc, "HP"), 10);
    assert_eq!(
        labels(&game, tamsin, "preserve_life_more"),
        ["Preserve Life on Wren (11 hit points left)"]
    );
    pass_time(&mut game);
    assert_eq!(number(&game, tamsin, "PRESERVE_LEFT"), 0);
    assert!(labels(&game, tamsin, "preserve_life_more").is_empty());
}

/// Petrified: incapacitated, halving all damage, and not poisoned.
#[test]
fn petrified_resists_everything_and_cannot_be_poisoned() {
    let mut blinded = 0;
    for seed in 1..=10 {
        // The same blow, on the same seed, to Brannoc as he is and in stone
        let mut lost = Vec::new();
        for stone in [false, true] {
            let mut game = crypt(seed);
            let brannoc = id(&game, "brannoc");
            if stone {
                start(&mut game, brannoc, "petrified");
                assert!(labels(&game, brannoc, "attack").is_empty());
            }
            let before = number(&game, brannoc, "HP");
            let blow = BTreeMap::from([
                ("dice".to_string(), Value::String("2d6".into())),
                ("kind".to_string(), Value::String("bludgeoning".into())),
            ]);
            accepted(game.run_command("deal_damage", &[brannoc], blow).unwrap());
            lost.push(before - number(&game, brannoc, "HP"));
            if stone {
                // Malice blinds on a failed save, but cannot poison
                accepted(
                    game.run_command("malice", &[brannoc], BTreeMap::new())
                        .unwrap(),
                );
                assert!(!has(&game, brannoc, "poisoned"));
                if has(&game, brannoc, "blinded") {
                    blinded += 1;
                }
            }
        }
        assert!(lost[0] >= 2, "{lost:?}");
        assert_eq!(lost[1], lost[0] / 2, "{lost:?}");
    }
    assert!(blinded > 0, "no seed failed the save");
}

/// A potion of healing is a bonus action, and can be given to a creature
/// within 5 feet: Tamsin beside Brannoc, not Wren two squares away.
#[test]
fn a_potion_is_given_as_a_bonus_action() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let tamsin = id(&game, "tamsin");
    let wren = id(&game, "wren");
    let set = |game: &mut Game<MemoryStorage>, who: EntityId, what: &str, n: i64| {
        let edit = Edit::Set {
            entity: who,
            attribute: what.into(),
            value: Value::whole(n),
        };
        game.edit(edit, None).unwrap();
    };
    set(&mut game, tamsin, "HP", 1);
    let given = |to: EntityId| {
        let mut inputs = offer(&game, brannoc, "drink_potion", "Use Potion of Healing");
        inputs.insert("drinker".to_string(), Input::Entity(to));
        inputs
    };
    let (to_wren, to_tamsin) = (given(wren), given(tamsin));
    let outcome = take(&mut game, brannoc, "drink_potion", to_wren);
    assert!(!matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
    set(&mut game, brannoc, "BONUS_ACTIONS", 0);
    let outcome = take(&mut game, brannoc, "drink_potion", to_tamsin.clone());
    assert!(!matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");

    set(&mut game, brannoc, "BONUS_ACTIONS", 1);
    set(&mut game, brannoc, "ACTIONS", 0);
    let before = game.timeline().unwrap().last().unwrap().id;
    accepted(take(&mut game, brannoc, "drink_potion", to_tamsin));
    let hp = number(&game, tamsin, "HP");
    assert!((5..=11).contains(&hp), "{hp}");
    // The potion is named as it is drunk, though it is gone once it is
    let log = game.event_log_after(before);
    assert!(
        log.iter().any(|l| l == "Tamsin drinks Potion of Healing."),
        "{log:?}"
    );
    // And to a player who sees Brannoc, from whose pack it came
    let seen = charming_rpg_engine::Viewer::player(Some(tamsin));
    let log = game.event_log_after_for(before, seen);
    assert!(
        log.iter().any(|l| l == "Tamsin drinks Potion of Healing."),
        "{log:?}"
    );
}

/// Healing Word and Divine Spark both reach a creature the cleric "can see"
/// (SRD 5.2.1), Healing Word at 60 feet and Divine Spark at 30, so what one
/// offers the other offers within 30: a friend on the far side of a wall
/// (the crypt's wall at x = 9) is offered by neither, and one in the open
/// by both.
#[test]
fn healing_word_and_divine_spark_offer_the_same_creatures_in_sight() {
    let mut game = crypt(1);
    let (tamsin, wren, brannoc) = (id(&game, "tamsin"), id(&game, "wren"), id(&game, "brannoc"));
    stand(&mut game, tamsin, 8, 1);
    stand(&mut game, wren, 10, 1);
    stand(&mut game, brannoc, 8, 2);
    let word = labels(&game, tamsin, "healing_word");
    let spark = labels(&game, tamsin, "divine_spark_heal");
    for list in [&word, &spark] {
        assert!(list.iter().any(|l| l.contains("Brannoc")), "{list:?}");
        assert!(!list.iter().any(|l| l.contains("Wren")), "{list:?}");
    }
    // Out of the wall's shadow, both offer her
    stand(&mut game, wren, 8, 3);
    for action in ["healing_word", "divine_spark_heal"] {
        let list = labels(&game, tamsin, action);
        assert!(
            list.iter().any(|l| l.contains("Wren")),
            "{action}: {list:?}"
        );
    }
}

/// Order of Application (SRD 5.2.1): "Resistance is applied second; and
/// Vulnerability is applied third", so one with both to a type takes the
/// damage halved, rounded down, and then doubled.
#[test]
fn resistance_and_vulnerability_to_one_type_both_count() {
    for (resists, vulnerable, taken) in [
        (false, false, 23),
        (true, false, 11),
        (false, true, 46),
        (true, true, 22),
    ] {
        let mut game = crypt(1);
        let brannoc = id(&game, "brannoc");
        set_level(&mut game, brannoc, "HP_MAX", 100);
        set_level(&mut game, brannoc, "HP", 100);
        for (has_it, attribute) in [(resists, "RESIST_BASE"), (vulnerable, "VULNERABLE")] {
            if has_it {
                let edit = Edit::Set {
                    entity: brannoc,
                    attribute: attribute.into(),
                    value: Value::List(vec![Value::String("fire".into())]),
                };
                game.edit(edit, None).unwrap();
            }
        }
        let blow = BTreeMap::from([
            ("dice".to_string(), Value::String("23".into())),
            ("kind".to_string(), Value::String("fire".into())),
        ]);
        accepted(game.run_command("deal_damage", &[brannoc], blow).unwrap());
        assert_eq!(
            100 - number(&game, brannoc, "HP"),
            taken,
            "{resists} {vulnerable}"
        );
    }
}
