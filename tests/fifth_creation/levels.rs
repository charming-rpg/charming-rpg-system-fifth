//! Levels gained, in the maker and in a world.

use super::*;

/// A cleric gains its 2nd and 3rd levels by the advancement: Channel
/// Divinity at 2nd, the Life domain at 3rd with its spells, the 2nd level
/// cleric spells known, and hit points and spell slots by level.
/// The sheet beside the steps says the level: 1st while a character is
/// made, the one it is at and the one it reaches while it gains a level, and
/// the one it will be at in Review (the user, 2026-12-02: Gain a level never
/// said which level was being reached).
#[test]
fn the_sheet_beside_the_steps_says_the_level_being_reached() {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let level_of = |g: &GameDefinition, d: &Draft, finished: bool| {
        let sheet = draft::sheet(g, d, Some("character"), finished).unwrap();
        row(&sheet, "reaching", "Level")
    };
    // Made: 1st level
    assert_eq!(level_of(&m.game, &m.draft, false), "1");
    // Gaining the 2nd, and then its Review, which has the level it reaches
    let level = draft::new_level(&m.game, &m.draft).unwrap();
    assert_eq!(level_of(&m.game, &level, false), "1 to 2");
    assert_eq!(level_of(&m.game, &level, true), "2");
    // The 3rd, after one gained
    let two = gain_level(
        &m,
        &m.draft,
        &[("class", &["cleric"]), ("hp_method", &["average_hp"])],
    );
    let level = draft::new_level(&m.game, &two).unwrap();
    assert_eq!(level_of(&m.game, &level, false), "2 to 3");
}

#[test]
fn a_cleric_gains_levels_and_the_life_domain_by_the_advancement() {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let first = m.finish();
    // Constitution 15: 8 and 2 at 1st
    assert_eq!(number(&first, "HP_MAX"), "10");

    // 2nd: the cleric, the only class its Wisdom of 12 allows; the average
    // of a d8, 5, and 2
    let level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &m.draft).unwrap(),
    };
    let classes = level.options("class");
    let refused: Vec<&str> = classes
        .iter()
        .filter(|c| c.2.is_some())
        .map(|c| c.0.as_str())
        .collect();
    assert_eq!(
        refused,
        [
            "fighter",
            "rogue",
            "wizard",
            "barbarian",
            "bard",
            "druid",
            "monk",
            "paladin",
            "ranger",
            "sorcerer",
            "warlock"
        ],
        "{classes:?}"
    );
    let two = gain_level(
        &m,
        &m.draft,
        &[("class", &["cleric"]), ("hp_method", &["average_hp"])],
    );
    let second = draft::finish(&m.game, &two).unwrap();
    assert_eq!(number(&second, "CLERIC_LEVEL"), "2");
    assert_eq!(number(&second, "LEVEL"), "2");
    assert_eq!(number(&second, "HP_MAX"), "17");
    assert_eq!(slot(&second, 1), "3");
    assert!(all_abilities(&m.game, &second).contains(&"Channel Divinity".to_string()));

    // 3rd: a subclass, and no hit point method asked again
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &two).unwrap(),
    };
    level.pick("class", &["cleric"]);
    assert_eq!(
        level.steps(),
        [
            "class",
            "replace_cantrip",
            "subclass",
            "prepared",
            "hp_method",
            "review"
        ]
    );
    assert_eq!(level.ids("subclass"), ["life"]);
    let three = gain_level(&m, &two, &[("class", &["cleric"]), ("subclass", &["life"])]);
    let third = draft::finish(&m.game, &three).unwrap();
    assert_eq!(number(&third, "CLERIC_LEVEL"), "3");
    assert_eq!(number(&third, "HP_MAX"), "24");
    assert_eq!(slot(&third, 1), "4");
    assert_eq!(slot(&third, 2), "2");
    assert_eq!(held(&third, "subclasses"), ["life"]);
    let had = all_abilities(&m.game, &third);
    for has in [
        "Disciple of Life",
        "Aid",
        "Lesser Restoration",
        "Spiritual Weapon",
    ] {
        assert!(had.contains(&has.to_string()), "{has} not in {had:?}");
    }
    // The domain's spells are the domain's: not learnt again from the list
    assert!(
        !held(&third, "spell").contains(&"aid"),
        "{:?}",
        held(&third, "spell")
    );
    assert!(held(&third, "spell").contains(&"spiritual_weapon"));
}

/// Levels past 3rd by the cleric's table: a cantrip more at 4th, 3rd level
/// slots at 5th, and more spells prepared at each.
#[test]
fn a_cleric_learns_a_cantrip_at_4th_and_gains_3rd_level_slots_at_5th() {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let two = gain_level(
        &m,
        &m.draft,
        &[("class", &["cleric"]), ("hp_method", &["average_hp"])],
    );
    let three = gain_level(&m, &two, &[("class", &["cleric"]), ("subclass", &["life"])]);

    // 4th: one cantrip, not one the class gave already, but one known
    // only from Magic Initiate, as a second spell
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &three).unwrap(),
    };
    level.pick("class", &["cleric"]);
    assert_eq!(
        level.steps(),
        [
            "class",
            "replace_cantrip",
            "cantrips",
            "feat",
            "prepared",
            "hp_method",
            "review"
        ]
    );
    let offered = level.ids("cantrips");
    assert!(
        !offered.contains(&"sacred_flame".to_string()),
        "{offered:?}"
    );
    assert!(offered.contains(&"thaumaturgy".to_string()), "{offered:?}");
    let four = gain_level(
        &m,
        &three,
        &[
            ("class", &["cleric"]),
            ("cantrips", &["mending"]),
            ("feat", &["asi_wis_cha"]),
        ],
    );
    let fourth = draft::finish(&m.game, &four).unwrap();
    assert!(held(&fourth, "cantrip").contains(&"mending"));
    // 7 by the table: the domain's spells and Magic Initiate's are on top
    let spells = draft::finished_sheet(&m.game, &fourth, Some("spells")).unwrap();
    assert_eq!(stat(&spells, "spells/casting/prepared"), "7");
    assert_eq!(slot(&fourth, 3), "0");

    // 5th: no cantrip, and 3rd level slots
    let five = gain_level(&m, &four, &[("class", &["cleric"])]);
    let fifth = draft::finish(&m.game, &five).unwrap();
    assert_eq!(number(&fifth, "CLERIC_LEVEL"), "5");
    assert_eq!(slot(&fifth, 1), "4");
    assert_eq!(slot(&fifth, 2), "3");
    assert_eq!(slot(&fifth, 3), "2");
    let spells = draft::finished_sheet(&m.game, &fifth, Some("spells")).unwrap();
    assert_eq!(stat(&spells, "spells/casting/prepared"), "9");
    let tracks: Vec<String> = parts(&spells)
        .into_iter()
        .filter_map(|p| match p {
            PartModel::Track { label, .. } => Some(label.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        tracks,
        ["1st level slots", "2nd level slots", "3rd level slots"]
    );
}

/// A cleric at the levels its class gives a feat: an Ability Score
/// Improvement raises its scores, Grappler needs 13 in Strength or
/// Dexterity and is taken only once, and no score goes above 20.
#[test]
fn a_cleric_takes_feats_at_4th_and_8th_level() {
    // Intelligence 15 and the acolyte's 2, Wisdom 14, Constitution 13,
    // Charisma 12 and 1, Strength 10, Dexterity 8
    let m = a_cleric([
        "INT_BASE", "WIS_BASE", "CON_BASE", "CHA_BASE", "STR_BASE", "DEX_BASE",
    ]);
    let mut made = gain_level(
        &m,
        &m.draft,
        &[("class", &["cleric"]), ("hp_method", &["average_hp"])],
    );
    made = gain_level(
        &m,
        &made,
        &[("class", &["cleric"]), ("subclass", &["life"])],
    );
    let feats = |made: &Draft| {
        let mut level = Maker {
            game: m.game.clone(),
            draft: draft::new_level(&m.game, made).unwrap(),
        };
        level.pick("class", &["cleric"]);
        level.options("feat")
    };
    let refusal = |offered: &[(String, Option<String>, Option<String>)], id: &str| {
        offered
            .iter()
            .find(|o| o.0 == id)
            .unwrap_or_else(|| panic!("{id} not in {offered:?}"))
            .2
            .clone()
    };
    let offered = feats(&made);
    assert_eq!(
        refusal(&offered, "grappler_str").as_deref(),
        Some("Needs 13 in Strength or Dexterity.")
    );
    assert_eq!(refusal(&offered, "asi_wis"), None);
    assert_eq!(
        refusal(&offered, "boon_fate_wis").as_deref(),
        Some("Needs level 19.")
    );

    // 4th: Strength and Dexterity, to 11 and 9
    made = gain_level(
        &m,
        &made,
        &[
            ("class", &["cleric"]),
            ("cantrips", &["mending"]),
            ("feat", &["asi_str_dex"]),
        ],
    );
    let fourth = draft::finish(&m.game, &made).unwrap();
    let sheet = draft::finished_sheet(&m.game, &fourth, Some("character")).unwrap();
    assert_eq!(score(&sheet, "Strength"), "11");
    assert_eq!(score(&sheet, "Dexterity"), "9");
    assert!(all_abilities(&m.game, &fourth).contains(&"Ability Score Improvement".to_string()));

    // 8th: Strength to 13 lets it take Grappler, and the same Improvement
    // can be taken again
    made = gain_level(&m, &made, &[("class", &["cleric"])]);
    made = gain_level(&m, &made, &[("class", &["cleric"])]);
    made = gain_level(&m, &made, &[("class", &["cleric"])]);
    let offered = feats(&made);
    assert_eq!(refusal(&offered, "asi_str_dex"), None);
    made = gain_level(&m, &made, &[("class", &["cleric"]), ("feat", &["asi_str"])]);
    let eighth = draft::finish(&m.game, &made).unwrap();
    assert_eq!(number(&eighth, "CLERIC_LEVEL"), "8");
    let sheet = draft::finished_sheet(&m.game, &eighth, Some("character")).unwrap();
    assert_eq!(score(&sheet, "Strength"), "13");

    // 12th: Grappler now, and then not again. 16th: Intelligence to 19,
    // so at 19th 2 more would be 21
    made = gain_level(&m, &made, &[("class", &["cleric"])]);
    made = gain_level(
        &m,
        &made,
        &[("class", &["cleric"]), ("cantrips", &["resistance"])],
    );
    made = gain_level(&m, &made, &[("class", &["cleric"])]);
    let offered = feats(&made);
    assert_eq!(refusal(&offered, "grappler_str"), None);
    made = gain_level(
        &m,
        &made,
        &[("class", &["cleric"]), ("feat", &["grappler_str"])],
    );
    let twelfth = draft::finish(&m.game, &made).unwrap();
    assert!(all_abilities(&m.game, &twelfth).contains(&"Grappler".to_string()));
    // Each feat taken is on the Features page, with its picture
    let sheet = draft::finished_sheet(&m.game, &twelfth, Some("features")).unwrap();
    let feats_shown: Vec<(String, Option<String>)> = parts(&sheet)
        .into_iter()
        .filter_map(|p| match p {
            PartModel::Row { label, value, .. } if label == "Feat" => {
                Some((value.text.clone(), value.image.clone()))
            }
            _ => None,
        })
        .collect();
    assert!(
        feats_shown.contains(&(
            "Grappler, with Strength +1".into(),
            Some("feat_grappler.webp".into())
        )),
        "{feats_shown:?}"
    );
    for _ in 13..16 {
        made = gain_level(&m, &made, &[("class", &["cleric"])]);
    }
    let offered = feats(&made);
    assert_eq!(
        refusal(&offered, "grappler_dex").as_deref(),
        Some("Taken already.")
    );
    made = gain_level(&m, &made, &[("class", &["cleric"]), ("feat", &["asi_int"])]);
    made = gain_level(&m, &made, &[("class", &["cleric"])]);
    made = gain_level(&m, &made, &[("class", &["cleric"])]);
    let offered = feats(&made);
    assert_eq!(
        refusal(&offered, "asi_int").as_deref(),
        Some("A score would go above 20.")
    );
    assert_eq!(refusal(&offered, "asi_int_wis"), None);
    // At 19th, the Epic Boons, to at most 30, and Spell Recall for a caster
    assert_eq!(refusal(&offered, "boon_fate_int"), None);
    assert_eq!(refusal(&offered, "boon_spell_recall_wis"), None);
    assert_eq!(
        refusal(&offered, "grappler_dex").as_deref(),
        Some("Taken already.")
    );
}

/// Hit points rolled: the roll is the class's die, kept, and added with
/// Constitution.
#[test]
fn a_level_can_roll_its_hit_points() {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["cleric"]);
    level.pick("hp_method", &["rolled_hp"]);
    assert_eq!(
        level.steps(),
        [
            "class",
            "replace_cantrip",
            "prepared",
            "hp_method",
            "hp_roll",
            "review"
        ]
    );
    level.pick("prepared", &["command"]);
    draft::roll(&level.game, &mut level.draft, "hp_roll", false).unwrap();
    let rolled = level.draft.rolls["hp_roll"].clone();
    assert_eq!(rolled.dice, "1d8");
    let two = edit::made_from(&level.draft);
    let done = draft::finish(&m.game, &two).unwrap();
    let roll: i64 = number(&done, "HP_ROLL").parse().unwrap();
    assert!((1..=8).contains(&roll), "{roll}");
    assert_eq!(number(&done, "HP_MAX"), (10 + roll + 2).to_string());
}

/// Gaining a Level (SRD 5.2.1): "Each time you gain a level ... Instead of
/// rolling, you can use the fixed value". Each level has its own choice, which
/// starts as the one before, and changing it leaves the levels before alone.
#[test]
fn each_level_chooses_to_roll_or_take_the_average() {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    // A level with what it picks, and the roll it owes, if any, made `rolled`
    let level = |made: &Draft, picks: &[(&str, &[&str])], rolled: Option<i64>| -> Draft {
        let mut level = Maker {
            game: m.game.clone(),
            draft: draft::new_level(&m.game, made).unwrap(),
        };
        level.pick("class", &["cleric"]);
        for (step, options) in picks {
            level.pick(step, options);
        }
        assert!(level.steps().contains(&"hp_method".to_string()));
        assert_eq!(
            level.steps().contains(&"hp_roll".to_string()),
            rolled.is_some()
        );
        if let Some(rolled) = rolled {
            draft::roll(&level.game, &mut level.draft, "hp_roll", false).unwrap();
            let roll = level.draft.rolls.get_mut("hp_roll").unwrap();
            roll.faces = vec![rolled];
            roll.total = charming_rpg_dsl::decimal::Decimal::from_thousandths(rolled * 1000);
        }
        level.complete();
        edit::made_from(&level.draft)
    };
    // 10 at 1st level, and Constitution's 2 with each level's own
    let first = hp_max(&m, &m.draft);
    let second = level(&m.draft, &[("hp_method", &["rolled_hp"])], Some(8));
    assert_eq!(hp_max(&m, &second), first + 8 + 2);
    // 3rd is rolled as 2nd was, with nothing chosen
    let third = level(&second, &[("subclass", &["life"])], Some(7));
    assert_eq!(hp_max(&m, &third), first + 10 + 7 + 2);
    // 4th takes the average of a d8 instead, and 5th does as 4th did
    let fourth = level(
        &third,
        &[("feat", &["asi_wis"]), ("hp_method", &["average_hp"])],
        None,
    );
    assert_eq!(hp_max(&m, &fourth), first + 10 + 9 + 5 + 2);
    let fifth = level(&fourth, &[], None);
    assert_eq!(hp_max(&m, &fifth), first + 10 + 9 + 7 + 5 + 2);
}

/// Gaining a Level (SRD 5.2.1): "add your Constitution modifier to the roll,
/// and add the total (minimum of 1) to your Hit Point maximum". A 1 rolled
/// with a Constitution of 8 adds 1, not 0.
#[test]
fn a_level_adds_at_least_1_hit_point() {
    let m = a_cleric([
        "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE", "CON_BASE",
    ]);
    let first: i64 = number(&m.finish(), "HP_MAX").parse().unwrap();
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["cleric"]);
    level.pick("hp_method", &["rolled_hp"]);
    level.pick("prepared", &["command"]);
    draft::roll(&level.game, &mut level.draft, "hp_roll", false).unwrap();
    // A 5 shows what the Constitution takes off
    for (rolled, added) in [(5, 4), (1, 1)] {
        let roll = level.draft.rolls.get_mut("hp_roll").unwrap();
        roll.faces = vec![rolled];
        roll.total = charming_rpg_dsl::decimal::Decimal::from_thousandths(rolled * 1000);
        let done = draft::finish(&m.game, &edit::made_from(&level.draft)).unwrap();
        assert_eq!(number(&done, "HP_MAX"), (first + added).to_string());
    }
}

/// A feat which raises the Constitution modifier (SRD 5.2.1, Gaining a Level)
/// gives 1 for each level "in addition to the Hit Points gained" for the new
/// one, which are at least 1 by the modifier from before. At 4th level, with a
/// Constitution of 8 made 10, a 1 rolled adds 1 and 4, and a 5 adds 4 and 4.
#[test]
fn a_rise_in_constitution_is_on_top_of_the_least_a_level_adds() {
    let m = a_cleric([
        "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE", "CON_BASE",
    ]);
    let rolling = |made: &Draft, picks: &[(&str, &[&str])], rolled: i64| -> Draft {
        let mut level = Maker {
            game: m.game.clone(),
            draft: draft::new_level(&m.game, made).unwrap(),
        };
        level.pick("class", &["cleric"]);
        for (step, options) in picks {
            level.pick(step, options);
        }
        draft::roll(&level.game, &mut level.draft, "hp_roll", false).unwrap();
        let roll = level.draft.rolls.get_mut("hp_roll").unwrap();
        roll.faces = vec![rolled];
        roll.total = charming_rpg_dsl::decimal::Decimal::from_thousandths(rolled * 1000);
        level.complete();
        edit::made_from(&level.draft)
    };
    let first = hp_max(&m, &m.draft);
    let second = rolling(&m.draft, &[("hp_method", &["rolled_hp"])], 5);
    let third = rolling(&second, &[("subclass", &["life"])], 5);
    assert_eq!(hp_max(&m, &third), first + 4 + 4);
    for (rolled, added) in [(5, 4 + 4), (1, 1 + 4)] {
        let fourth = rolling(&third, &[("feat", &["asi_con"])], rolled);
        assert_eq!(hp_max(&m, &fourth) - hp_max(&m, &third), added, "{rolled}");
    }
}

/// A level for a character seated in a world: the change it makes is
/// worked out from the start, before the class is chosen, as the page asks
/// for it at every step. It changes nothing until then, as the advancement's
/// `finish` reads `this.class`.
#[test]
fn a_seated_character_gains_a_level_from_its_first_step() {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let done = m.finish();
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("novice").unwrap();
    world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(&m.draft),
            &[],
        )
        .unwrap();
    let made_from = world.seat_choices(seat).unwrap().made_from.clone();
    let game = world.definition().clone();
    let now = world.current_character(seat);
    let mut level = Maker {
        game: game.clone(),
        draft: edit::start_level(&game, &made_from, "novice", "Ilse", Some("crypt")).unwrap(),
    };
    let change = edit::change(&game, &level.draft, &now).unwrap();
    assert_eq!(change.problems, ["Choose 1 more"]);
    assert!(change.values.is_empty(), "{:?}", change.values);

    level.pick("class", &["cleric"]);
    level.pick("hp_method", &["average_hp"]);
    level.pick("prepared", &["command"]);
    let change = edit::change(&game, &level.draft, &now).unwrap();
    assert!(change.problems.is_empty(), "{:?}", change.problems);
    let second = draft::finish(&game, &edit::made_from(&level.draft)).unwrap();
    assert_eq!(number(&second, "CLERIC_LEVEL"), "2");
    assert_eq!(number(&second, "HP_MAX"), "17");
}

/// A 1st level cleric seated in The Crypt, awarded `xp` by the GM's Award
/// experience, gains 2nd level as the GM approves it on the page: the
/// change worked out on the character as play left it, and applied. Gives
/// the character's values before the level and after.
fn level_in_the_crypt(
    xp: i64,
) -> (
    std::collections::BTreeMap<String, Value>,
    std::collections::BTreeMap<String, Value>,
) {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let done = m.finish();
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("novice").unwrap();
    world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(&m.draft),
            &[],
        )
        .unwrap();
    if xp > 0 {
        let amount = [("amount".to_string(), Value::whole(xp))].into();
        let out = world.run_command("award_xp", &[seat], amount).unwrap();
        assert!(matches!(out, charming_rpg_engine::Outcome::Accepted { .. }));
    }
    let before = world.current_character(seat).attributes;
    let made_from = world.seat_choices(seat).unwrap().made_from.clone();
    let game = world.definition().clone();
    let mut level = Maker {
        game: game.clone(),
        draft: edit::start_level(&game, &made_from, "novice", "Ilse", Some("crypt")).unwrap(),
    };
    level.pick("class", &["cleric"]);
    level.pick("hp_method", &["average_hp"]);
    level.pick("prepared", &["command"]);
    let change = edit::change(&game, &level.draft, &world.current_character(seat)).unwrap();
    assert!(change.can_apply(), "{change:?}");
    let applied = edit::AppliedEdit {
        at: 0,
        world: Some("crypt".into()),
        change,
    };
    let rolls = edit::rolled(&level.draft);
    let out = world
        .apply_character_edit(
            seat,
            "Level".into(),
            applied,
            edit::made_from(&level.draft),
            &rolls,
        )
        .unwrap();
    assert!(matches!(out, charming_rpg_engine::Outcome::Accepted { .. }));
    (before, world.current_character(seat).attributes)
}

/// Experience is a running total (SRD 5.2.1, Character Advancement): a
/// level gained in a world leaves what the GM awarded, and raises only what
/// is short of the level's threshold, levels.csv's 300 for 2nd. A level once
/// doubled it, adding the 300 the level's replay gained from 0 to the 300
/// awarded (the play-test before going live). What else the level adds is
/// added once.
#[test]
fn a_level_gained_in_a_world_leaves_the_experience_awarded() {
    let whole = |v: &Value| match v {
        Value::Number(n) => n.to_string(),
        other => panic!("{other:?}"),
    };
    for (awarded, after) in [(300, "300"), (450, "450"), (0, "300")] {
        let (was, now) = level_in_the_crypt(awarded);
        assert_eq!(whole(&was["XP"]), awarded.to_string());
        assert_eq!(whole(&now["XP"]), after, "{awarded} XP awarded");
        assert_eq!(whole(&now["LEVEL"]), "2");
        assert_eq!(whole(&now["CLERIC_LEVEL"]), "2");
        assert_eq!(whole(&now["HIT_D8"]), "2");
        assert_eq!(whole(&was["HP_MAX"]), "10");
        assert_eq!(whole(&now["HP_MAX"]), "17");
        assert_eq!(whole(&now["HP"]), "17");
    }
}

/// Hob, a human fighter with Alert, made in a library for The Drowned
/// Temple's Brannoc seat, a character the scenario writes as its choices.
/// He replaces Brannoc whole: nothing of Brannoc's items, skills,
/// languages, tools, feats or choices stays under him, his own feat is
/// kept, his Armor Class is his own, and he can gain a level (the
/// play-test of 2026-12-02, where he came out merged with Brannoc, with his
/// Shield and Longsword +1, and his level failed as `hp_method` was full).
#[test]
fn a_library_character_replaces_a_seats_character_made_by_choices() {
    let mut m = Maker::new("Hob", 3);
    m.pick("class", &["fighter"]);
    m.pick("species", &["human"]);
    m.pick("size", &["size_medium"]);
    m.pick("background", &["soldier"]);
    m.give("background_scores", "STR_BG", Decimal::from_int(2).unwrap());
    m.give("background_scores", "CON_BG", Decimal::from_int(1).unwrap());
    m.pick("kit_choice", &["background_kit"]);
    m.array([
        "STR_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    m.pick("origin_feat", &["feat_savage_attacker"]);
    m.pick("versatile", &["feat_alert"]);
    m.pick("skills", &["skill_animal_handling", "skill_persuasion"]);
    m.pick("skillful", &["skill_stealth"]);
    m.pick("languages", &["elvish_tongue", "giant_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    m.pick("style", &["defense"]);
    m.pick(
        "masteries",
        &["mastery_greatsword", "mastery_flail", "mastery_javelin"],
    );
    m.pick("class_kit", &["fighter_kit_a"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    // Chain mail's 16 and Defense's 1, with no shield
    assert_eq!(stat(&sheet, "character/fight/ac"), "17");

    let defs = support::load_cached(
        &private("systems/fifth"),
        &private("scenarios/fifth_temple"),
    );
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("brannoc").unwrap();
    let place = world.world().entity(seat).unwrap().location.clone();
    assert_eq!(world.attribute(seat, "AC").unwrap(), Value::whole(19));
    let fit = world.fit_character(seat, &done.attributes, &done.items);
    assert!(fit.left_out.is_empty(), "{:?}", fit.left_out);
    // The GM is told what of Brannoc goes before accepting
    let said = fit.replaced.join("\n");
    assert!(said.contains("Brannoc's things go: "), "{said}");
    assert!(said.contains("Longsword +1"), "{said}");
    assert!(
        said.contains("The choices Brannoc was made by go"),
        "{said}"
    );
    let out = world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(&m.draft),
            &[],
        )
        .unwrap();
    assert!(
        matches!(out, charming_rpg_engine::Outcome::Accepted { .. }),
        "{out:?}"
    );

    // What he holds and knows is his, no more and no less
    let pairs = |items: &[draft::HeldItem]| {
        let mut all: Vec<(String, String)> = items
            .iter()
            .map(|i| (i.holder.clone(), i.definition.clone()))
            .collect();
        all.sort();
        all
    };
    let now = world.current_character(seat);
    assert_eq!(pairs(&now.items), pairs(&done.items));
    assert_eq!(now.name, "Hob");
    let had = |holder: &str| {
        let mut these: Vec<String> = now
            .items
            .iter()
            .filter(|i| i.holder == holder)
            .map(|i| i.definition.clone())
            .collect();
        these.sort();
        these
    };
    assert_eq!(had("versatile_feat"), ["feat_alert"]);
    assert_eq!(had("shield"), Vec::<String>::new());
    assert_eq!(had("main_hand"), ["greatsword"]);
    assert_eq!(world.attribute(seat, "AC").unwrap(), Value::whole(17));
    // The seat keeps its key and its place on the map
    assert_eq!(world.by_key("brannoc"), Some(seat));
    assert_eq!(world.world().entity(seat).unwrap().location, place);
    // Brannoc's found sword and potion went with him
    assert_eq!(world.by_key("brannoc_sword"), None);
    assert_eq!(world.by_key("brannoc_potion"), None);

    // And a level applies, on his own choices
    let made_from = world.seat_choices(seat).unwrap().made_from.clone();
    let game = world.definition().clone();
    let mut level = Maker {
        game: game.clone(),
        draft: edit::start_level(&game, &made_from, "brannoc", "Hob", Some("temple")).unwrap(),
    };
    level.pick("class", &["fighter"]);
    level.pick("hp_method", &["average_hp"]);
    let change = edit::change(&game, &level.draft, &world.current_character(seat)).unwrap();
    assert!(change.can_apply(), "{change:?}");
    let applied = edit::AppliedEdit {
        at: 0,
        world: Some("temple".into()),
        change,
    };
    let rolls = edit::rolled(&level.draft);
    let out = world
        .apply_character_edit(
            seat,
            "Level".into(),
            applied,
            edit::made_from(&level.draft),
            &rolls,
        )
        .unwrap();
    assert!(
        matches!(out, charming_rpg_engine::Outcome::Accepted { .. }),
        "{out:?}"
    );
    assert_eq!(
        world.attribute(seat, "FIGHTER_LEVEL").unwrap(),
        Value::whole(2)
    );
}

/// The hit point maximum of a character as made.
fn hp_max(m: &Maker, made: &Draft) -> i64 {
    number(&draft::finish(&m.game, made).unwrap(), "HP_MAX")
        .parse()
        .unwrap()
}

/// A Constitution modifier which rises by 1 (SRD 5.2.1, Gaining a Level)
/// raises the hit point maximum by 1 for each level attained, those before
/// it too, and a feat which does not raise it changes nothing.
#[test]
fn a_higher_constitution_counts_for_every_level() {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let cleric: (&str, &[&str]) = ("class", &["cleric"]);
    let mut made = gain_level(&m, &m.draft, &[cleric, ("hp_method", &["average_hp"])]);
    made = gain_level(&m, &made, &[cleric, ("subclass", &["life"])]);
    // Constitution 15: 5 and 2 each level
    assert_eq!(hp_max(&m, &made), 10 + 7 * 2);
    // 4th, and 17: 5 and 3 for the level, and 1 for each of the three before
    let mending: (&str, &[&str]) = ("cantrips", &["mending"]);
    let fourth = gain_level(&m, &made, &[cleric, mending, ("feat", &["asi_con"])]);
    assert_eq!(hp_max(&m, &fourth), 24 + 8 + 3);
    let done = draft::finish(&m.game, &fourth).unwrap();
    assert_eq!(number(&done, "HP"), number(&done, "HP_MAX"));
    // or with Strength in its place, 7
    let other = gain_level(&m, &made, &[cleric, mending, ("feat", &["asi_str"])]);
    assert_eq!(hp_max(&m, &other), 24 + 7);
    // 5th to 8th, with Strength at 8th: the rise is not counted again
    made = fourth;
    for _ in 5..=7 {
        made = gain_level(&m, &made, &[cleric]);
    }
    made = gain_level(&m, &made, &[cleric, ("feat", &["asi_str"])]);
    assert_eq!(hp_max(&m, &made), 35 + 8 * 4);
    // and the other way about, Strength at 4th and Constitution at 8th
    made = other;
    for _ in 5..=7 {
        made = gain_level(&m, &made, &[cleric]);
    }
    made = gain_level(&m, &made, &[cleric, ("feat", &["asi_con"])]);
    assert_eq!(hp_max(&m, &made), 35 + 8 * 4);
}

/// Primal Champion (SRD 5.2.1, barbarian, 20th): Constitution rises by 4, so
/// the hit point maximum by 2 for each of the 20 levels.
#[test]
fn primal_champion_raises_hit_points_for_every_level() {
    let m = made_as("barbarian");
    let mut made = edit::made_from(&m.draft);
    let mut before = 0;
    for level in 2..=20 {
        let mut next = Maker {
            game: m.game.clone(),
            draft: draft::new_level(&m.game, &made).unwrap(),
        };
        next.pick("class", &["barbarian"]);
        if level == 2 {
            next.pick("hp_method", &["average_hp"]);
        }
        next.complete();
        before = hp_max(&m, &made);
        made = edit::made_from(&next.draft);
    }
    let done = draft::finish(&m.game, &made).unwrap();
    assert_eq!(number(&done, "BARBARIAN_LEVEL"), "20");
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    let con: i64 = score(&sheet, "Constitution").parse().unwrap();
    assert!(con <= 24, "{con}: the most is not in the way");
    let was = (con - 4 - 10).div_euclid(2);
    let species = hp_max(&m, &made) - before - (7 + was + 2 * 20);
    assert_eq!(species, 0, "{before} to {}", hp_max(&m, &made));
}
