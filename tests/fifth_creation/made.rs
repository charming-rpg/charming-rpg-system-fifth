//! Whole characters, made a step at a time.

use super::*;

/// SRD 5.2.1's origins: a dwarf gives no ability scores, the soldier raises
/// two of its three, and gives Savage Attacker, a gaming set and its kit.
#[test]
fn a_dwarf_soldier_has_its_scores_tools_languages_and_kit() {
    let mut m = Maker::new("Hale", 1);
    m.pick("class", &["fighter"]);
    m.pick("species", &["dwarf"]);
    m.pick("background", &["soldier"]);
    // Only the soldier's three can be raised, and only they are listed (A
    // human QA pass, 35)
    let refused = m.try_give_value("background_scores", "INT_BG", 1);
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(m.ids("background_scores"), ["STR_BG", "DEX_BG", "CON_BG"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        true,
    );
    // Strength 17 and Constitution 15
    m.array([
        "STR_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    // No lineage, size or spellcasting to choose; a gaming set to choose
    let steps = m.steps();
    for none in ["lineage", "size", "origin_casting", "versatile"] {
        assert!(!steps.contains(&none.to_string()), "{none} in {steps:?}");
    }
    assert_eq!(
        m.ids("background_tool"),
        [
            "playing_cards",
            "dice_set",
            "three_dragon_ante",
            "dragonchess"
        ]
    );
    m.pick("background_tool", &["dice_set"]);
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("skills", &["skill_perception", "skill_survival"]);
    m.pick("style", &["defense"]);
    m.pick(
        "masteries",
        &["mastery_longsword", "mastery_handaxe", "mastery_javelin"],
    );

    // Two light weapons leave no hand for a shield, so it is not asked
    m.pick("weapon", &["shortsword"]);
    m.pick("off_hand", &["dagger"]);
    assert!(!m.steps().contains(&"shield".to_string()));
    // A longsword is not light, so the off hand's step no longer applies,
    // and its dagger counts for nothing
    m.pick("weapon", &["longsword"]);
    assert!(!m.steps().contains(&"off_hand".to_string()));
    m.pick("armour", &["chain_mail"]);
    m.pick("shield", &["shield"]);
    // What cannot be paid for says so in coins
    m.pick("more_weapons", &["javelin", "longbow"]);
    assert_eq!(m.gold(), "18 gp 5 sp");
    let crossbow = m
        .options("more_weapons")
        .into_iter()
        .find(|o| o.0 == "heavy_crossbow")
        .unwrap();
    assert_eq!(
        crossbow.2.as_deref(),
        Some("Costs 50 gp, with 18 gp 5 sp left")
    );
    m.pick("more_weapons", &["javelin"]);
    m.pick("gear", &["rope"]);
    assert_eq!(m.gold(), "67 gp 5 sp");
    assert!(m.problems().is_empty(), "{:?}", m.problems());

    let done = m.finish();
    assert_eq!(
        done.attributes["GOLD"],
        Value::Number(Decimal::parse("67.5").unwrap())
    );
    assert_eq!(
        done.attributes["STR_BG"],
        Value::Number(Decimal::from_int(2).unwrap())
    );
    assert_eq!(held(&done, "main_hand"), ["longsword"]);
    assert!(held(&done, "off_hand").is_empty());
    assert_eq!(held(&done, "origin_feat"), ["feat_savage_attacker"]);
    // The javelin bought, the rope, and the soldier's kit with its weapons
    assert_eq!(
        held(&done, "pack"),
        [
            "javelin",
            "rope",
            "arrows",
            "healers_kit",
            "travelers_clothes",
            "quiver",
            "spear",
            "shortbow"
        ]
    );
    assert_eq!(held(&done, "tools"), ["dice_set"]);
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert_eq!(
        chips(&sheet, "character/proficiencies/languages"),
        ["Common", "Dwarvish", "Giant"]
    );
    assert_eq!(chips(&sheet, "character/proficiencies/tools"), ["Dice"]);
    // A dwarf's hit point, beside the fighter's 10 and Constitution's 2
    assert_eq!(
        done.attributes["HP_MAX"],
        Value::Number(Decimal::from_int(13).unwrap())
    );
}

/// Trinkets (SRD 5.2.1): "When you make your character, you can roll once on
/// the Trinkets table". It is the player's to take or leave: one who leaves it
/// owes no roll, and one who takes it has the trinket rolled in the pack.
#[test]
fn a_character_can_roll_a_trinket_as_it_is_made() {
    let mut m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "CHA_BASE", "DEX_BASE", "INT_BASE",
    ]);
    assert!(m.steps().contains(&"trinket_choice".to_string()));
    assert!(!m.steps().contains(&"trinket_roll".to_string()));
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let trinkets = |m: &Maker| -> Vec<String> {
        held(&m.finish(), "pack")
            .into_iter()
            .filter(|i| i.starts_with("trinket"))
            .map(Into::into)
            .collect()
    };
    assert!(trinkets(&m).is_empty());

    m.pick("trinket_choice", &["roll_trinket_once"]);
    assert!(!m.problems().is_empty(), "the roll is owed");
    draft::roll(&m.game, &mut m.draft, "trinket_roll", false).unwrap();
    assert_eq!(m.draft.rolls["trinket_roll"].dice, "1d100");
    // Once: it is not rolled again
    assert!(draft::roll(&m.game, &mut m.draft, "trinket_roll", false).is_err());
    for rolled in [1, 17, 100] {
        let roll = m.draft.rolls.get_mut("trinket_roll").unwrap();
        roll.faces = vec![rolled];
        roll.total = Decimal::from_int(rolled).unwrap();
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        assert_eq!(trinkets(&m), [format!("trinket_{rolled}")]);
    }

    // Left after all, it is not carried
    m.pick("trinket_choice", &[]);
    assert!(trinkets(&m).is_empty());
}

/// SRD 5.2.1's fighting styles: Archery adds 2 to ranged attacks only, and
/// Two-Weapon Fighting adds the ability modifier to the off hand's damage.
#[test]
fn a_fighters_style_shows_on_its_attacks() {
    let mut m = Maker::new("Hale", 1);
    m.pick("class", &["fighter"]);
    m.origin(
        "human",
        "soldier",
        ["DEX_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.pick("size", &["size_medium"]);
    m.pick("versatile", &["feat_alert"]);
    m.pick("skillful", &["skill_arcana"]);
    m.pick("background_tool", &["dice_set"]);
    // Dexterity 17 with the soldier's 2: +3. Strength 10
    m.array([
        "DEX_BASE", "CON_BASE", "WIS_BASE", "INT_BASE", "STR_BASE", "CHA_BASE",
    ]);
    assert_eq!(
        m.ids("style"),
        [
            "archery",
            "defense",
            "great_weapon_fighting",
            "two_weapon_fighting"
        ]
    );
    m.pick("weapon", &["shortsword"]);
    m.pick("off_hand", &["dagger"]);
    m.pick("more_weapons", &["shortbow"]);

    m.pick("style", &["archery"]);
    m.pick(
        "masteries",
        &["mastery_longsword", "mastery_handaxe", "mastery_javelin"],
    );
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    assert_eq!(
        row(&sheet, "attacks", "Shortbow"),
        "+7 to hit, 1d6+3 piercing, 80/320 feet"
    );
    assert_eq!(
        row(&sheet, "attacks", "Shortsword"),
        "+5 to hit, 1d6+3 piercing"
    );
    assert_eq!(
        row(&sheet, "attacks", "Dagger, off hand"),
        "+5 to hit, 1d4 piercing, thrown 20/60 feet"
    );

    m.pick("style", &["two_weapon_fighting"]);
    m.pick(
        "masteries",
        &["mastery_longsword", "mastery_handaxe", "mastery_javelin"],
    );
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    assert_eq!(
        row(&sheet, "attacks", "Shortbow"),
        "+5 to hit, 1d6+3 piercing, 80/320 feet"
    );
    assert_eq!(
        row(&sheet, "attacks", "Dagger, off hand"),
        "+5 to hit, 1d4+3 piercing, thrown 20/60 feet"
    );

    // Chain mail needs Strength 13. With 10 it can be worn, as SRD 5.2.1
    // allows, but costs 10 feet of speed
    m.pick("more_weapons", &[]);
    m.pick("armour", &["chain_mail"]);
    m.pick("skills", &["skill_perception", "skill_survival"]);
    m.pick("languages", &["goblin_tongue", "elvish_tongue"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    assert_eq!(
        done.attributes["MOVE_LEFT"],
        Value::Number(Decimal::from_int(20).unwrap())
    );
}

#[test]
fn a_rogue_rolls_its_scores_and_chooses_languages() {
    let mut m = Maker::new("Nim", 3);
    m.pick("class", &["rogue"]);
    m.origin(
        "human",
        "criminal",
        ["DEX_BG", "INT_BG"],
        "feat_alert",
        true,
    );
    // A human's Versatile offers any origin feat but the background's
    let versatile = m.ids("versatile");
    assert!(
        !versatile.contains(&"feat_alert".to_string()),
        "{versatile:?}"
    );
    assert!(versatile.contains(&"feat_skilled".to_string()));
    m.pick("size", &["size_small"]);
    m.pick("versatile", &["feat_savage_attacker"]);
    m.pick("skillful", &["skill_deception"]);
    m.pick("method", &["rolled"]);
    let steps = m.steps();
    assert!(steps.contains(&"roll".to_string()) && steps.contains(&"rolled_scores".to_string()));
    draft::roll(&m.game, &mut m.draft, "roll", false).unwrap();
    // Once rolled, it stays
    assert!(draft::roll(&m.game, &mut m.draft, "roll", false).is_err());
    let view = draft::view(&m.game, &m.draft).unwrap();
    let values: Vec<Decimal> = view
        .steps
        .iter()
        .find(|s| s.id == "rolled_scores")
        .and_then(|s| s.values.clone())
        .unwrap()
        .iter()
        .map(|v| Decimal::parse(v).unwrap())
        .collect();
    assert_eq!(values.len(), 6);
    let three = Decimal::from_int(3).unwrap();
    let eighteen = Decimal::from_int(18).unwrap();
    assert!(
        values.iter().all(|v| *v >= three && *v <= eighteen),
        "{values:?}"
    );
    for (id, v) in [
        "DEX_BASE", "CON_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE", "STR_BASE",
    ]
    .iter()
    .zip(&values)
    {
        m.give("rolled_scores", id, *v);
    }
    // Two languages besides Common, which is not offered, nor a rare one,
    // which only features give
    let languages = m.ids("languages");
    assert!(!languages.contains(&"common_tongue".to_string()));
    assert!(languages.contains(&"draconic_tongue".to_string()));
    assert!(!languages.contains(&"thieves_cant_tongue".to_string()));
    m.pick("languages", &["elvish_tongue", "halfling_tongue"]);
    m.pick(
        "skills",
        &[
            "skill_acrobatics",
            "skill_perception",
            "skill_athletics",
            "skill_insight",
        ],
    );
    m.pick("expertise", &["skill_stealth", "skill_perception"]);
    m.pick("masteries", &["mastery_shortsword", "mastery_shortbow"]);
    m.pick("rogue_language", &["dwarvish_tongue"]);
    // The rogue and the criminal both give thieves' tools: another in place
    m.pick("other_tools", &["forgery_kit"]);
    m.pick("weapon", &["shortsword"]);
    m.pick("off_hand", &["dagger"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    assert_eq!(done.attributes["DEX_BASE"], Value::Number(values[0]));
    assert_eq!(held(&done, "off_hand"), ["dagger"]);
    // The criminal's kit: two pouches, and two daggers, one of them the one
    // in the off hand, at no cost (A human QA pass, 8)
    assert_eq!(
        held(&done, "pack"),
        [
            "thieves_tools",
            "crowbar",
            "travelers_clothes",
            "pouch",
            "pouch",
            "dagger"
        ]
    );
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert_eq!(
        chips(&sheet, "character/proficiencies/languages"),
        ["Common", "Thieves' Cant", "Elvish", "Halfling", "Dwarvish"]
    );
    assert_eq!(
        chips(&sheet, "character/proficiencies/tools"),
        ["Thieves' tools", "Forgery kit"]
    );
}

/// A Life cleric, made and seated in the crypt.
#[test]
fn a_cleric_knows_every_cleric_spell_and_prepares_some() {
    let mut m = Maker::new("Ilse", 5);
    m.pick("class", &["cleric"]);
    // The acolyte raises Intelligence and Charisma, not Wisdom
    m.origin(
        "elf",
        "acolyte",
        ["INT_BG", "CHA_BG"],
        "feat_mi_cleric_wis",
        true,
    );
    m.pick("lineage", &["high_elf"]);
    m.pick("origin_casting", &["casting_intelligence"]);
    m.pick("keen_senses", &["skill_perception"]);
    m.array([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    // A Thaumaturge knows a cantrip more
    m.pick("divine_order", &["thaumaturge"]);
    // Every cleric spell is known, Detect Magic among them, as SRD 5.2.1's
    // lists say: no step chooses them. Four are prepared, from a list sorted
    // by name,
    // with no domain until 3rd level
    assert!(!m.steps().contains(&"cleric_spells".to_string()));
    assert_eq!(
        m.ids("prepared"),
        [
            "bane",
            "bless",
            "command",
            "create_or_destroy_water",
            "cure_wounds",
            "detect_evil_and_good",
            "detect_magic",
            "detect_poison_and_disease",
            "guiding_bolt",
            "healing_word",
            "inflict_wounds",
            "protection_from_evil_and_good",
            "purify_food_and_drink",
            "sanctuary",
            "shield_of_faith"
        ]
    );
    m.pick(
        "prepared",
        &["bless", "cure_wounds", "guiding_bolt", "healing_word"],
    );
    m.pick("languages", &["dwarvish_tongue", "draconic_tongue"]);
    m.pick("skills", &["skill_medicine", "skill_history"]);
    m.pick(
        "cantrips",
        &["sacred_flame", "guidance", "light", "mending"],
    );
    // Magic Initiate (Cleric): two cleric cantrips, not those the class
    // chose, and a 1st level spell, which say they came from the feat
    assert_eq!(
        m.ids("initiate_cantrips"),
        ["spare_the_dying", "resistance", "thaumaturgy"]
    );
    m.pick("initiate_cantrips", &["thaumaturgy", "resistance"]);
    m.pick("initiate_spell", &["shield_of_faith"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    // The holy symbol is the class's and the background's, and is had once
    assert_eq!(
        held(&done, "pack")
            .iter()
            .filter(|i| **i == "holy_symbol")
            .count(),
        1
    );
    // Shield of Faith twice: Magic Initiate's, always prepared, first, and
    // the cleric's
    assert_eq!(
        held(&done, "spell"),
        [
            "shield_of_faith",
            "bless",
            "cure_wounds",
            "guiding_bolt",
            "healing_word",
            "detect_magic",
            "shield_of_faith",
            "bane",
            "command",
            "create_or_destroy_water",
            "detect_evil_and_good",
            "detect_poison_and_disease",
            "inflict_wounds",
            "protection_from_evil_and_good",
            "purify_food_and_drink",
            "sanctuary"
        ]
    );

    // Seated, the four prepared are ready, and Magic Initiate's spell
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
    let mut ready: Vec<(String, bool)> = world
        .abilities_of(seat, Viewer::gm(None))
        .into_iter()
        .filter(|a| a.kind == "spell")
        .map(|a| (a.name, a.ready))
        .collect();
    ready.sort();
    // The other ten known are not prepared, and Magic Initiate's Shield of
    // Faith
    assert_eq!(ready.iter().filter(|(_, r)| !r).count(), 11);
    ready.retain(|(name, r)| *r || name == "Shield of Faith");
    assert_eq!(
        ready,
        [
            ("Bless".to_string(), true),
            ("Cure Wounds".to_string(), true),
            ("Guiding Bolt".to_string(), true),
            ("Healing Word".to_string(), true),
            ("Shield of Faith".to_string(), false),
            ("Shield of Faith".to_string(), true),
        ]
    );
}

/// The character of the fifth play (see A fifth play in
/// docs/REVIEW_FIFTH_CREATION.md), and what its sheet says.
#[test]
fn a_high_elf_rogues_sheet_says_what_a_player_looks_for() {
    let mut m = Maker::new("Ilyra", 9);
    m.pick("class", &["rogue"]);
    // A rogue has no Spells page, until it has a spell
    let tabs = |m: &Maker| {
        draft::sheet(&m.game, &m.draft, None, false)
            .unwrap()
            .pages
            .into_iter()
            .map(|p| p.name)
            .collect::<Vec<_>>()
    };
    assert!(!tabs(&m).contains(&"spells".to_string()));
    m.origin("elf", "criminal", ["DEX_BG", "CON_BG"], "feat_alert", true);
    // A high elf's cantrip is the lineage's, cast with the ability chosen
    assert_eq!(m.ids("lineage"), ["drow", "high_elf", "wood_elf"]);
    m.pick("lineage", &["high_elf"]);
    m.pick("origin_casting", &["casting_intelligence"]);
    m.pick("keen_senses", &["skill_perception"]);
    // Each score by its name, with what the background adds
    m.pick("method", &["standard_array"]);
    let scores = draft::options(&m.game, &m.draft, "abilities", None, None, 1).unwrap();
    let dex = &scores.options[1];
    assert_eq!(dex.label, "Dexterity");
    assert_eq!(
        dex.short.as_deref(),
        Some("Armour class, finesse and ranged attacks, Stealth. Your background adds 2.")
    );
    assert_eq!(
        scores.options[0].short.as_deref(),
        Some("Melee attacks, Athletics, carrying.")
    );
    // Dexterity 17, Wisdom 13, Strength 8
    m.array([
        "DEX_BASE", "CON_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE", "STR_BASE",
    ]);
    m.pick("languages", &["goblin_tongue", "elvish_tongue"]);
    m.pick(
        "skills",
        &[
            "skill_acrobatics",
            "skill_insight",
            "skill_deception",
            "skill_investigation",
        ],
    );
    // Only what it is trained in, and its thieves' tools
    let expertise = m.ids("expertise");
    assert!(!expertise.contains(&"thieves_tools_expertise".to_string()));
    assert!(!expertise.contains(&"skill_arcana".to_string()));
    assert_eq!(expertise.len(), 7, "{expertise:?}");
    m.pick("expertise", &["skill_stealth", "skill_acrobatics"]);
    m.pick("masteries", &["mastery_shortsword", "mastery_shortbow"]);
    // Thieves' Cant is known already; the other may be a rare language
    m.pick("rogue_language", &["undercommon_tongue"]);
    // A rogue is not trained with shields, so is not asked
    assert!(!m.steps().contains(&"shield".to_string()));
    // A rogue criminal chooses any tool in place of its second thieves'
    // tools
    assert!(m.ids("other_tools").contains(&"smiths_tools".to_string()));
    m.pick("other_tools", &["disguise_kit"]);
    // The lineage's cantrip is on the sheet while the character is made
    let drafting = draft::sheet(&m.game, &m.draft, Some("spells"), false).unwrap();
    assert!(drafting.pages.iter().any(|p| p.name == "spells"));
    assert_eq!(group_label(&drafting, "known").as_deref(), Some("Spells"));
    m.pick("weapon", &["shortsword"]);
    m.pick("off_hand", &["dagger"]);
    m.pick("more_weapons", &["shortbow", "battleaxe"]);
    // Attacks is filled by Weapon first, though the background's Dexterity
    // is in it too
    let drafting = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    let attacks = drafting
        .columns
        .iter()
        .flat_map(|c| &c.groups)
        .find(|g| g.name == "attacks")
        .unwrap();
    assert_eq!(attacks.steps[0], "weapon", "{:?}", attacks.steps);
    m.pick("armour", &["studded_leather"]);
    // What the kit gives is not for sale again
    let gear = m.ids("gear");
    for had in ["thieves_tools", "crowbar"] {
        assert!(!gear.contains(&had.to_string()), "{had} in {gear:?}");
    }
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();

    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert_eq!(group_label(&sheet, "who").as_deref(), Some("Level 1"));
    let line = parts(&sheet).into_iter().find_map(|p| match p {
        PartModel::Text { path, value, .. } if path == "character/who/line" => {
            Some(value.text.clone())
        }
        _ => None,
    });
    assert_eq!(line.as_deref(), Some("High elf · Rogue 1 · Criminal"));
    // The line a library shows beside the name
    let summary = Some("Level 1 · High elf · Rogue 1 · Criminal".to_string());
    assert_eq!(sheet.summary, summary);
    assert_eq!(draft::finished_summary(&m.game, &done).unwrap(), summary);
    // The off hand adds no Dexterity to its damage; the bow has its range;
    // the battleaxe is no rogue's, so adds no proficiency; one of the kit's
    // two daggers is the one in the off hand, the other carried
    assert_eq!(
        rows(&sheet, "attacks"),
        [
            ("Shortsword".into(), "+5 to hit, 1d6+3 piercing".into()),
            (
                "Dagger, off hand".into(),
                "+5 to hit, 1d4 piercing, thrown 20/60 feet".into()
            ),
            (
                "Shortbow".into(),
                "+5 to hit, 1d6+3 piercing, 80/320 feet".into()
            ),
            ("Battleaxe".into(), "−1 to hit, 1d8−1 slashing".into()),
            (
                "Dagger".into(),
                "+5 to hit, 1d4+3 piercing, thrown 20/60 feet".into()
            ),
            ("Sneak Attack".into(), "+1d6 damage, once a turn".into()),
        ]
    );
    // An off-hand modifier which is negative is still taken: Strength 8
    let mut other = Maker {
        game: m.game.clone(),
        draft: m.draft.clone(),
    };
    other.pick("off_hand", &["handaxe"]);
    let axe = draft::sheet(&other.game, &other.draft, Some("character"), false).unwrap();
    assert_eq!(
        row(&axe, "attacks", "Handaxe, off hand"),
        "+1 to hit, 1d6−1 slashing, thrown 20/60 feet"
    );
    // Wisdom 13 and Perception from keen senses: 10 + 1 + 2
    assert_eq!(row(&sheet, "defences", "Passive Perception"), "13");
    assert_eq!(row(&sheet, "life", "Hit dice left"), "1d8");
    assert_eq!(
        chips(&sheet, "character/proficiencies/tools"),
        ["Thieves' tools", "Disguise kit"]
    );
    let expert: Vec<Option<String>> = parts(&sheet)
        .into_iter()
        .find_map(|p| match p {
            PartModel::Chips { path, chips, .. } if path == "character/proficiencies/tools" => {
                Some(chips.iter().map(|c| c.mark.clone()).collect())
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(expert, [None, None]);

    // The species' traits and the background's feat, and no empty lists
    let features = draft::finished_sheet(&m.game, &done, Some("features")).unwrap();
    assert_eq!(
        abilities(&features),
        [
            (
                "features/features/features".to_string(),
                vec![
                    "Expertise".to_string(),
                    "Sneak Attack".to_string(),
                    "Thieves' Cant".to_string(),
                    "Weapon Mastery".to_string()
                ]
            ),
            (
                "features/features/traits".to_string(),
                vec![
                    "Darkvision".to_string(),
                    "Elven Lineage".to_string(),
                    "Fey Ancestry".to_string(),
                    "Keen Senses".to_string(),
                    "Trance".to_string()
                ]
            ),
            (
                "features/features/feats".to_string(),
                vec!["Alert".to_string()]
            ),
        ]
    );

    // A rogue's cantrip is not in a spellbook, and it has no slots
    let spells = draft::finished_sheet(&m.game, &done, Some("spells")).unwrap();
    assert_eq!(group_label(&spells, "known").as_deref(), Some("Spells"));
    assert!(
        !parts(&spells)
            .iter()
            .any(|p| matches!(p, PartModel::Track { .. }))
    );

    // What is worn and held, beside the pack, and how much it all weighs:
    // 2 + 1 + 13, and 2 + 4 + 1 + 5 + 4 + 1 + 1 + 1 in the pack, one of the
    // kit's two daggers being the one in the off hand
    let inventory = draft::finished_sheet(&m.game, &done, Some("inventory")).unwrap();
    assert_eq!(row(&inventory, "carried", "Carrying"), "35 lb of 120 lb");
    let worn = parts(&inventory).into_iter().find_map(|p| match p {
        PartModel::List { path, entries, .. } if path == "inventory/carried/worn" => {
            Some(entries.iter().map(|e| e.name.clone()).collect::<Vec<_>>())
        }
        _ => None,
    });
    assert_eq!(
        worn.unwrap(),
        ["Shortsword", "Dagger", "Studded leather armour"]
    );
}

/// One choice of a character: a pick, or a value given.
enum Made {
    Pick(&'static str, &'static [&'static str]),
    Give(&'static str, &'static str, i64),
}

/// Makes a character with these choices in this order. A choice an earlier
/// one has not made possible yet is tried again after the rest, so every
/// order ends with every choice made.
fn made_in_order(choices: &[&Made]) -> Finished {
    let mut m = Maker::new("Order", 1);
    let mut left: Vec<&Made> = choices.to_vec();
    let mut refused = Vec::new();
    for _ in 0..choices.len() {
        let mut later = Vec::new();
        refused.clear();
        for c in left {
            let (step, tried) = match c {
                Made::Pick(step, ids) => (step, m.try_pick(step, ids)),
                Made::Give(step, id, n) => (step, m.try_give_value(step, id, *n)),
            };
            if let Err(e) = tried {
                refused.push(format!("{step}: {e}"));
                later.push(c);
            }
        }
        left = later;
        if left.is_empty() {
            break;
        }
    }
    assert!(left.is_empty(), "never made: {refused:?}");
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m.finish()
}

/// The order choices are made in changes nothing: the same choices made
/// forwards, backwards and interleaved finish the same character (A human
/// QA pass, 4, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn the_order_of_choices_changes_nothing() {
    let choices = [
        Made::Pick("class", &["fighter"]),
        Made::Pick("species", &["elf"]),
        Made::Pick("lineage", &["wood_elf"]),
        Made::Pick("origin_casting", &["casting_wisdom"]),
        Made::Pick("background", &["soldier"]),
        Made::Give("background_scores", "DEX_BG", 2),
        Made::Give("background_scores", "CON_BG", 1),
        Made::Pick("origin_feat", &["feat_savage_attacker"]),
        Made::Pick("kit_choice", &["background_kit"]),
        Made::Pick("class_kit", &["class_gold"]),
        Made::Pick("background_tool", &["dice_set"]),
        Made::Pick("method", &["standard_array"]),
        Made::Give("abilities", "DEX_BASE", 15),
        Made::Give("abilities", "CON_BASE", 14),
        Made::Give("abilities", "WIS_BASE", 13),
        Made::Give("abilities", "STR_BASE", 12),
        Made::Give("abilities", "INT_BASE", 10),
        Made::Give("abilities", "CHA_BASE", 8),
        Made::Pick("keen_senses", &["skill_perception"]),
        Made::Pick("skills", &["skill_acrobatics", "skill_survival"]),
        Made::Pick("languages", &["goblin_tongue", "dwarvish_tongue"]),
        Made::Pick("style", &["archery"]),
        Made::Pick(
            "masteries",
            &["mastery_longbow", "mastery_shortsword", "mastery_dagger"],
        ),
        Made::Pick("weapon", &["shortsword"]),
        Made::Pick("off_hand", &["dagger"]),
        Made::Pick("more_weapons", &["longbow"]),
        Made::Pick("armour", &["leather"]),
        Made::Pick("gear", &["rope"]),
    ];
    let forwards: Vec<&Made> = choices.iter().collect();
    let backwards: Vec<&Made> = choices.iter().rev().collect();
    let interleaved: Vec<&Made> = choices
        .iter()
        .step_by(2)
        .chain(choices.iter().skip(1).step_by(2).rev())
        .collect();
    let first = made_in_order(&forwards);
    for (how, order) in [("backwards", backwards), ("interleaved", interleaved)] {
        let again = made_in_order(&order);
        assert_eq!(again.attributes, first.attributes, "{how}");
        assert_eq!(
            again
                .items
                .iter()
                .map(|i| (&i.holder, &i.definition))
                .collect::<Vec<_>>(),
            first
                .items
                .iter()
                .map(|i| (&i.holder, &i.definition))
                .collect::<Vec<_>>(),
            "{how}"
        );
    }
}
