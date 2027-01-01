//! Taking a second class, and what each class chooses.

use super::*;

/// Multiclassing: 13 in the new class's primary ability and the old's. A
/// cleric with Wisdom 15 and Strength 14 can become a fighter, and gains a
/// fighter's 1st level features, its style, and the average of a d10.
#[test]
fn a_cleric_takes_a_level_of_fighter() {
    let mut m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "DEX_BASE", "INT_BASE", "CHA_BASE",
    ]);
    // A Thaumaturge, with no heavy armour or martial weapons of its own
    m.pick("divine_order", &["thaumaturge"]);
    m.pick(
        "cantrips",
        &["sacred_flame", "guidance", "light", "resistance"],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &m.draft).unwrap(),
    };
    let refused: Vec<String> = level
        .options("class")
        .into_iter()
        .filter(|c| c.2.is_some())
        .map(|c| c.0)
        .collect();
    // Dexterity 12 and Charisma 9: not a monk, a paladin or a ranger, which
    // need two abilities each
    assert_eq!(
        refused,
        [
            "rogue", "wizard", "bard", "monk", "paladin", "ranger", "sorcerer", "warlock"
        ]
    );
    let two = gain_level(
        &m,
        &m.draft,
        &[
            ("class", &["fighter"]),
            ("style", &["defense"]),
            (
                "masteries",
                &["mastery_longsword", "mastery_handaxe", "mastery_javelin"],
            ),
            ("hp_method", &["average_hp"]),
        ],
    );
    let done = draft::finish(&m.game, &two).unwrap();
    assert_eq!(held(&done, "classes"), ["cleric", "fighter"]);
    assert_eq!(number(&done, "FIGHTER_LEVEL"), "1");
    assert_eq!(number(&done, "CLERIC_LEVEL"), "1");
    // 8 and 1 at 1st, then 6 and 1
    assert_eq!(number(&done, "HP_MAX"), "16");
    // A fighter's level adds no spell slots
    assert_eq!(slot(&done, 1), "2");
    let had = all_abilities(&m.game, &done);
    for has in ["Second Wind", "Weapon Mastery", "Fighting style: Defense"] {
        assert!(had.contains(&has.to_string()), "{has} not in {had:?}");
    }
    // A hit die of each class; and a fighter taken later gives martial
    // weapons, beside the cleric's armour and shields, but not heavy armour
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert_eq!(row(&sheet, "life", "Hit dice left"), "1d8, 1d10");
    assert_eq!(
        chips(&sheet, "character/proficiencies/training"),
        [
            "light armour",
            "medium armour",
            "shields",
            "simple weapons",
            "martial weapons"
        ]
    );
    assert_eq!(number(&done, "HIT_D10"), "1");
}

/// The classes a 1st level character of this class, with these scores in
/// order from the standard array, may take a new level in, and why each
/// other is refused.
fn new_classes(class: &str, scores: [&str; 6]) -> (Vec<String>, Vec<(String, String)>) {
    let mut m = Maker::new("Ilse", 5);
    m.pick("class", &[class]);
    m.array(scores);
    let level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &m.draft).unwrap(),
    };
    let (offered, refused): (Vec<_>, Vec<_>) = level
        .options("class")
        .into_iter()
        .filter(|c| c.0 != class)
        .partition(|c| c.2.is_none());
    (
        offered.into_iter().map(|c| c.0).collect(),
        refused.into_iter().map(|c| (c.0, c.2.unwrap())).collect(),
    )
}

/// A level's Review shows the Hit Dice it adds by their SRD name and die, not
/// as "d8 hit dice left" (the user, 2026-12-02).
#[test]
fn hit_dice_are_named_as_the_srd_names_them() {
    let game = fifth();
    for (attribute, label) in [
        ("HIT_D6", "Hit Dice (d6) left"),
        ("HIT_D8", "Hit Dice (d8) left"),
        ("HIT_D10", "Hit Dice (d10) left"),
        ("HIT_D12", "Hit Dice (d12) left"),
    ] {
        let got = game.attribute("character", attribute).unwrap();
        assert_eq!(got.label.as_deref(), Some(label), "{attribute}");
    }
}

/// A class's card in the maker says what the class gives the character
/// choosing it: all its starting proficiencies as a first class, and as a
/// later one only some of them (SRD 5.2.1, Multiclassing, Proficiencies):
/// no saving throws, no heavy armour and no two skills for a Paladin, but
/// martial weapons, light and medium armour and shields.
#[test]
fn a_later_class_card_shows_only_what_a_later_class_gives() {
    let parts = |m: &Maker, id: &str| -> Vec<(String, String)> {
        let options = draft::options(&m.game, &m.draft, "class", None, None, 1)
            .unwrap()
            .options;
        let card = options
            .iter()
            .find(|o| o.id == id)
            .and_then(|o| o.card.clone())
            .unwrap_or_else(|| panic!("no card for {id}"));
        assert!(card.errors.is_empty(), "{id}: {:?}", card.errors);
        card.parts
            .iter()
            .filter_map(|p| match p {
                PartModel::Row { path, value, .. } => Some((path.clone(), value.text.clone())),
                _ => None,
            })
            .collect()
    };
    let get = |rows: &[(String, String)], path: &str| -> Option<String> {
        rows.iter().find(|r| r.0 == path).map(|r| r.1.clone())
    };

    // As the first class: the whole of it
    let mut first = Maker::new("Ilse", 5);
    let whole = parts(&first, "paladin");
    assert_eq!(
        get(&whole, "card/saves").as_deref(),
        Some("Wisdom and Charisma")
    );
    assert!(
        get(&whole, "card/skills").unwrap().starts_with("Choose 2"),
        "{whole:?}"
    );
    assert!(
        get(&whole, "card/armour").unwrap().contains("heavy"),
        "{whole:?}"
    );
    assert_eq!(get(&whole, "card/later"), None);

    // As a later one: what SRD 5.2.1 gives
    let rogue_whole = parts(&first, "rogue");
    first.pick("class", &["cleric"]);
    // The card a player chose from does not change under them once a class
    // is chosen, the chosen one's own or another's: a character being made
    // has no earlier class (the maker's recording, 2026-12-15)
    for id in ["paladin", "rogue", "cleric", "wizard"] {
        let now = parts(&first, id);
        assert_eq!(get(&now, "card/later"), None, "{id}: {now:?}");
    }
    assert_eq!(parts(&first, "rogue"), rogue_whole);
    assert_eq!(parts(&first, "paladin"), whole);
    first.array([
        "WIS_BASE", "STR_BASE", "CHA_BASE", "CON_BASE", "INT_BASE", "DEX_BASE",
    ]);
    let level = Maker {
        game: first.game.clone(),
        draft: draft::new_level(&first.game, &first.draft).unwrap(),
    };
    let later = parts(&level, "paladin");
    assert!(get(&later, "card/later").is_some(), "{later:?}");
    assert_eq!(get(&later, "card/saves"), None, "{later:?}");
    assert_eq!(get(&later, "card/skills"), None, "{later:?}");
    assert_eq!(get(&later, "card/weapons").as_deref(), Some("martial"));
    assert_eq!(
        get(&later, "card/armour").as_deref(),
        Some("light, medium, shields")
    );
    // A wizard gives a later class nothing
    let wizard = parts(&level, "wizard");
    assert_eq!(get(&wizard, "card/weapons"), None, "{wizard:?}");
    assert_eq!(get(&wizard, "card/armour"), None, "{wizard:?}");
    // A rogue gives its tool and one skill
    let rogue = parts(&level, "rogue");
    assert_eq!(get(&rogue, "card/tools").as_deref(), Some("Thieves' tools"));
    assert!(
        get(&rogue, "card/skills").unwrap().starts_with("Choose 1"),
        "{rogue:?}"
    );
}

/// Why a class is refused, as `new_classes` gives it.
fn refused_for(refused: &[(String, String)], class: &str) -> String {
    refused
        .iter()
        .find(|r| r.0 == class)
        .map(|r| r.1.clone())
        .unwrap_or_else(|| panic!("{class} not refused: {refused:?}"))
}

/// Multiclassing's prerequisites are SRD 5.2.1's: 13 in the primary
/// ability of the new class, where a monk's and a ranger's are Dexterity
/// and Wisdom, a paladin's Strength and Charisma, and a fighter's Strength
/// or Dexterity. Monk and Ranger were offered to a character with
/// Dexterity 8 (the play-test before going live, in BACKLOG.md).
#[test]
fn a_new_class_needs_13_in_each_of_its_primary_abilities() {
    // Wisdom 15, Strength 14, Charisma 13, Dexterity 8: not a monk or a
    // ranger, but a paladin, and a fighter by Strength alone
    let (offered, refused) = new_classes(
        "cleric",
        [
            "WIS_BASE", "STR_BASE", "CHA_BASE", "CON_BASE", "INT_BASE", "DEX_BASE",
        ],
    );
    assert_eq!(
        offered,
        [
            "fighter",
            "barbarian",
            "bard",
            "druid",
            "paladin",
            "sorcerer",
            "warlock"
        ]
    );
    assert_eq!(
        refused.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
        ["rogue", "wizard", "monk", "ranger"]
    );
    for class in ["monk", "ranger"] {
        assert_eq!(
            refused_for(&refused, class),
            "Taking {} needs 13 in Dexterity and Wisdom; you have Dexterity 8, Wisdom 15."
                .replace("{}", if class == "monk" { "Monk" } else { "Ranger" })
        );
    }
    assert_eq!(
        refused_for(&refused, "wizard"),
        "Taking Wizard needs 13 in Intelligence; you have Intelligence 10."
    );

    // Wisdom 15, Dexterity 14, Strength 13, Charisma 8: a monk and a
    // ranger, and a fighter, but not a paladin
    let (offered, refused) = new_classes(
        "cleric",
        [
            "WIS_BASE", "DEX_BASE", "STR_BASE", "CON_BASE", "INT_BASE", "CHA_BASE",
        ],
    );
    assert_eq!(
        offered,
        ["fighter", "rogue", "barbarian", "druid", "monk", "ranger"]
    );
    assert_eq!(
        refused_for(&refused, "paladin"),
        "Taking Paladin needs 13 in Strength and Charisma; you have Strength 13, Charisma 8."
    );
}

/// The other half of multiclassing's prerequisites: each class held needs
/// its primary abilities too. A monk with Dexterity 15 and Wisdom 12,
/// though made a monk at 1st, as a starting class needs neither, takes no
/// other class; and a rogue with Dexterity 15 and Wisdom 8 may be a
/// fighter, by Dexterity alone, but not a monk or a ranger.
#[test]
fn a_monk_needs_dexterity_and_wisdom_to_take_another_class() {
    // Dexterity 15, Strength 14, Intelligence 13, Wisdom 12
    let (offered, refused) = new_classes(
        "monk",
        [
            "DEX_BASE", "STR_BASE", "INT_BASE", "WIS_BASE", "CON_BASE", "CHA_BASE",
        ],
    );
    assert!(offered.is_empty(), "{offered:?}");
    assert_eq!(refused.len(), 11, "{refused:?}");
    assert_eq!(
        refused_for(&refused, "fighter"),
        "To take another class, your Monk needs 13 in Dexterity and Wisdom; you have Dexterity 15, Wisdom 12."
    );

    // Dexterity 15, Strength 14, Wisdom 13
    let (offered, _) = new_classes(
        "monk",
        [
            "DEX_BASE", "STR_BASE", "WIS_BASE", "CON_BASE", "INT_BASE", "CHA_BASE",
        ],
    );
    assert_eq!(
        offered,
        ["fighter", "rogue", "cleric", "barbarian", "druid", "ranger"]
    );

    // A rogue: Dexterity 15, Intelligence 14, Strength 12, Wisdom 8
    let (offered, refused) = new_classes(
        "rogue",
        [
            "DEX_BASE", "INT_BASE", "CON_BASE", "STR_BASE", "CHA_BASE", "WIS_BASE",
        ],
    );
    assert_eq!(offered, ["fighter", "wizard"]);
    for class in ["monk", "ranger"] {
        assert_eq!(
            refused_for(&refused, class),
            "Taking {} needs 13 in Dexterity and Wisdom; you have Dexterity 15, Wisdom 8."
                .replace("{}", if class == "monk" { "Monk" } else { "Ranger" })
        );
    }
}

/// A cleric taking rogue levels: a rogue's skill, expertise and language,
/// thieves' tools and light armour, and expertise again at 6th.
#[test]
fn a_cleric_takes_rogue_levels_with_expertise_at_6th() {
    // Wisdom 15, Dexterity 14
    let m = a_cleric([
        "WIS_BASE", "DEX_BASE", "CON_BASE", "STR_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let mut made = gain_level(
        &m,
        &m.draft,
        &[
            ("class", &["rogue"]),
            ("class_skill", &["skill_stealth"]),
            ("expertise", &["skill_stealth", "skill_perception"]),
            ("masteries", &["mastery_shortsword", "mastery_shortbow"]),
            ("rogue_language", &["elvish_tongue"]),
            ("hp_method", &["average_hp"]),
        ],
    );
    let second = draft::finish(&m.game, &made).unwrap();
    let sheet = draft::finished_sheet(&m.game, &second, Some("character")).unwrap();
    // The acolyte's supplies, and a rogue's tools
    assert_eq!(
        chips(&sheet, "character/proficiencies/tools"),
        ["Calligrapher's supplies", "Thieves' tools"]
    );
    assert_eq!(row(&sheet, "life", "Hit dice left"), "2d8");
    // Stealth and Perception are taken: they are not offered again
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &made).unwrap(),
    };
    level.pick("class", &["rogue"]);
    assert!(!level.steps().contains(&"expertise".to_string()));

    made = gain_level(&m, &made, &[("class", &["rogue"])]);
    made = gain_level(
        &m,
        &made,
        &[("class", &["rogue"]), ("subclass", &["thief"])],
    );
    made = gain_level(&m, &made, &[("class", &["rogue"]), ("feat", &["asi_dex"])]);
    made = gain_level(&m, &made, &[("class", &["rogue"])]);
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &made).unwrap(),
    };
    level.pick("class", &["rogue"]);
    let offered = level.ids("expertise");
    assert!(
        !offered.contains(&"skill_stealth".to_string()),
        "{offered:?}"
    );
    made = gain_level(
        &m,
        &made,
        &[
            ("class", &["rogue"]),
            ("expertise", &["skill_medicine", "skill_history"]),
        ],
    );
    let seventh = draft::finish(&m.game, &made).unwrap();
    assert_eq!(number(&seventh, "ROGUE_LEVEL"), "6");
    assert_eq!(held(&seventh, "expert").len(), 4);
}

/// A dwarf bard, from the classes taken from SRD 5.2.1 by a script: two
/// bard cantrips and four 1st level bard spells, all prepared, two spell
/// slots, and Bardic Inspiration from its table.
#[test]
fn a_bard_learns_its_spells_and_has_two_slots() {
    let mut m = Maker::new("Wyn", 1);
    m.pick("class", &["bard"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "CHA_BASE", "DEX_BASE", "CON_BASE", "WIS_BASE", "INT_BASE", "STR_BASE",
    ]);
    m.pick(
        "skills",
        &["skill_performance", "skill_persuasion", "skill_insight"],
    );
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    // Three musical instruments of the player's choice (SRD 5.2.1, Bard)
    assert_eq!(
        m.ids("class_tools"),
        [
            "bagpipes",
            "drum",
            "dulcimer",
            "flute",
            "horn",
            "lute",
            "lyre",
            "pan_flute",
            "shawm",
            "viol"
        ]
    );
    m.pick("class_tools", &["lute", "lyre", "flute"]);
    // Cantrips and spells of the bard's own list
    let cantrips = m.ids("cantrips");
    assert!(cantrips.contains(&"vicious_mockery".to_string()));
    assert!(!cantrips.contains(&"fire_bolt".to_string()));
    m.pick("cantrips", &["vicious_mockery", "light"]);
    m.pick(
        "known_spells",
        &["healing_word", "dissonant_whispers", "sleep", "heroism"],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    assert_eq!(done.attributes["BARD_LEVEL"], Value::whole(1));
    assert_eq!(
        done.attributes["SLOTS"],
        Value::List(
            [2, 0, 0, 0, 0, 0, 0, 0, 0]
                .into_iter()
                .map(Value::whole)
                .collect()
        )
    );
    let mut spells = held(&done, "spell");
    spells.sort_unstable();
    assert_eq!(
        spells,
        ["dissonant_whispers", "healing_word", "heroism", "sleep"]
    );
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert_eq!(
        chips(&sheet, "character/proficiencies/tools"),
        ["Dice", "Lute", "Lyre", "Flute"]
    );

    // A bard taken later gives a skill and an instrument of the player's
    // choice (SRD 5.2.1, Bard: As a Multiclass Character)
    let m = a_cleric([
        "WIS_BASE", "CHA_BASE", "CON_BASE", "DEX_BASE", "STR_BASE", "INT_BASE",
    ]);
    let two = gain_level(
        &m,
        &m.draft,
        &[
            ("class", &["bard"]),
            ("class_skill", &["skill_performance"]),
            ("class_tool", &["viol"]),
            ("cantrips", &["vicious_mockery", "minor_illusion"]),
            (
                "known_spells",
                &["charm_person", "dissonant_whispers", "sleep", "heroism"],
            ),
            ("hp_method", &["average_hp"]),
        ],
    );
    let done = draft::finish(&m.game, &two).unwrap();
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert!(chips(&sheet, "character/proficiencies/tools").contains(&"Viol".to_string()));
    assert_eq!(
        row(&sheet, "abilities", "Performance").chars().next(),
        Some('+')
    );
    assert!(held(&done, "trained").contains(&"skill_performance"));
}

/// A druid chooses its Primal Order as it is made (SRD 5.2.1, Druid): a
/// Magician knows a cantrip more and adds its Wisdom to Arcana and Nature,
/// and a Warden is trained with martial weapons and medium armour.
#[test]
fn a_druid_chooses_a_primal_order() {
    let mut m = a_druid("magician");
    assert_eq!(m.ids("primal_order"), ["magician", "warden"]);
    m.pick("cantrips", &["druidcraft", "produce_flame", "guidance"]);
    m.pick(
        "prepared",
        &[
            "animal_friendship",
            "cure_wounds",
            "faerie_fire",
            "thunderwave",
        ],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    let had = all_abilities(&m.game, &done);
    assert!(had.iter().any(|a| a.contains("Magician")), "{had:?}");
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    // +1 Intelligence, +2 trained, +2 Wisdom; Nature untrained; Religion
    // has no bonus
    assert_eq!(row(&sheet, "abilities", "Arcana"), "+5");
    assert_eq!(row(&sheet, "abilities", "Nature"), "+3");
    assert_eq!(row(&sheet, "abilities", "Religion"), "+1");
    assert_eq!(
        chips(&sheet, "character/proficiencies/training"),
        ["light armour", "shields", "simple weapons"]
    );

    let mut m = a_druid("warden");
    let three = m.try_pick("cantrips", &["druidcraft", "produce_flame", "guidance"]);
    assert!(three.is_err(), "a Warden knows two cantrips");
    m.pick("cantrips", &["druidcraft", "produce_flame"]);
    m.pick(
        "prepared",
        &[
            "animal_friendship",
            "cure_wounds",
            "faerie_fire",
            "thunderwave",
        ],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert_eq!(row(&sheet, "abilities", "Arcana"), "+3");
    assert_eq!(
        chips(&sheet, "character/proficiencies/training"),
        [
            "light armour",
            "medium armour",
            "shields",
            "simple weapons",
            "martial weapons"
        ]
    );

    // A cleric taking a first druid level chooses an order too, and a
    // Magician learns three druid cantrips with it
    let m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "DEX_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let two = gain_level(
        &m,
        &m.draft,
        &[
            ("class", &["druid"]),
            ("primal_order", &["magician"]),
            ("cantrips", &["druidcraft", "produce_flame", "shillelagh"]),
            ("hp_method", &["average_hp"]),
        ],
    );
    let done = draft::finish(&m.game, &two).unwrap();
    assert_eq!(held(&done, "classes"), ["cleric", "druid"]);
    let had = all_abilities(&m.game, &done);
    assert!(had.iter().any(|a| a.contains("Magician")), "{had:?}");
}

/// A barbarian masters two kinds of weapon, simple or martial melee ones
/// only; a warlock has one Pact Magic slot, of 1st level, and learns its
/// two spells.
#[test]
fn a_barbarian_masters_melee_weapons_and_a_warlock_has_a_pact_slot() {
    let mut m = Maker::new("Ugo", 1);
    m.pick("class", &["barbarian"]);
    let masteries = m.ids("masteries");
    assert!(masteries.contains(&"mastery_greataxe".to_string()));
    assert!(!masteries.contains(&"mastery_longbow".to_string()));
    // Two to choose
    m.pick("masteries", &["mastery_greataxe"]);
    assert!(m.problems().contains(&"Choose 1 more".to_string()));

    let mut m = Maker::new("Vex", 1);
    m.pick("class", &["warlock"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "CHA_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "STR_BASE",
    ]);
    m.pick("skills", &["skill_arcana", "skill_deception"]);
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    // Eldritch Invocations: one of 1st level, so not Agonizing Blast
    let invocations = m.ids("invocations");
    assert!(invocations.contains(&"pact_of_the_blade".to_string()));
    assert!(!invocations.contains(&"agonizing_blast".to_string()));
    m.pick("invocations", &["armor_of_shadows"]);
    let cantrips: Vec<String> = m.ids("cantrips").into_iter().take(2).collect();
    let cantrips: Vec<&str> = cantrips.iter().map(String::as_str).collect();
    m.pick("cantrips", &cantrips);
    let spells: Vec<String> = m.ids("known_spells").into_iter().take(2).collect();
    let spells: Vec<&str> = spells.iter().map(String::as_str).collect();
    m.pick("known_spells", &spells);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    assert_eq!(
        done.attributes["SLOTS"],
        Value::List(
            [1, 0, 0, 0, 0, 0, 0, 0, 0]
                .into_iter()
                .map(Value::whole)
                .collect()
        )
    );
    assert_eq!(held(&done, "spell").len(), 2);
}

/// Metamagic (SRD 5.2.1): a sorcerer chooses two options at 2nd level, of
/// the ten.
#[test]
fn a_sorcerer_chooses_two_metamagic_options_at_2nd_level() {
    let m = a_sorcerer();
    let mut two = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    two.pick("class", &["sorcerer"]);
    assert!(two.steps().contains(&"metamagic".to_string()));
    let options = two.ids("metamagic");
    assert_eq!(options.len(), 10, "{options:?}");
    let three = ["quickened_spell", "heightened_spell", "subtle_spell"];
    assert!(two.try_pick("metamagic", &three).is_err());
    two.pick("metamagic", &three[..2]);
}

/// Draconic Resilience (SRD 5.2.1): 3 more hit points as a sorcerer takes
/// Draconic Sorcery at 3rd level, and 1 more each level after.
#[test]
fn draconic_resilience_raises_hit_points_by_level() {
    let m = a_sorcerer();
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["sorcerer"]);
    let quick = ["quickened_spell", "heightened_spell"];
    level.pick("metamagic", &quick);
    let spells: Vec<String> = level.ids("known_spells").into_iter().take(2).collect();
    let spells: Vec<&str> = spells.iter().map(String::as_str).collect();
    level.pick("known_spells", &spells);
    level.pick("hp_method", &["average_hp"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let two = edit::made_from(&level.draft);
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &two).unwrap(),
    };
    level.pick("class", &["sorcerer"]);
    level.pick("subclass", &["draconic_sorcery"]);
    // Command, which the subclass gives, was one of the sorcerer's own
    let own = level.ids("free_spells");
    assert_eq!(own, ["chromatic_orb"]);
    let own: Vec<&str> = own.iter().map(String::as_str).collect();
    level.pick("free_spells", &own);
    let spells: Vec<String> = level.ids("known_spells").into_iter().take(3).collect();
    let spells: Vec<&str> = spells.iter().map(String::as_str).collect();
    level.pick("known_spells", &spells);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let three = edit::made_from(&level.draft);
    let hp = |d: &Draft| {
        number(&draft::finish(&m.game, d).unwrap(), "HP_MAX")
            .parse::<i64>()
            .unwrap()
    };
    // The average of a d6, 4, and Constitution at 2nd; 3 more at 3rd
    let gained = hp(&two) - hp(&m.draft);
    assert_eq!(hp(&three) - hp(&two), gained + 3);
}

/// A paladin's Fighting Style (SRD 5.2.1): chosen at 2nd level, as a
/// fighter's is at 1st.
#[test]
fn a_paladin_chooses_a_fighting_style_at_2nd_level() {
    let mut m = Maker::new("Ilse", 1);
    m.pick("class", &["paladin"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "STR_BASE", "CHA_BASE", "CON_BASE", "WIS_BASE", "DEX_BASE", "INT_BASE",
    ]);
    m.pick("skills", &["skill_insight", "skill_religion"]);
    for (step, n) in [
        ("languages", 2),
        ("background_tool", 1),
        ("masteries", 2),
        ("known_spells", 2),
    ] {
        let ids: Vec<String> = m.ids(step).into_iter().take(n).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        m.pick(step, &ids);
    }
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let mut two = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    two.pick("class", &["paladin"]);
    assert!(
        two.steps().contains(&"style".to_string()),
        "{:?}",
        two.steps()
    );
    let styles = two.ids("style");
    assert!(styles.contains(&"defense".to_string()), "{styles:?}");
    two.pick("style", &["defense"]);
}

/// Expertise (SRD 5.2.1): a bard's at 2nd level, in two skills it is
/// proficient in, and a ranger's Deft Explorer at 2nd, in one. Neither was
/// given before: the level asked for no choice, and the sheet had none.
#[test]
fn a_bard_and_a_ranger_choose_expertise_at_2nd_level() {
    // A bard: two skills of the three it is proficient in
    let m = a_bard();
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["bard"]);
    assert!(level.steps().contains(&"expertise".to_string()));
    let offered = level.ids("expertise");
    assert!(
        offered.contains(&"skill_performance".to_string()),
        "{offered:?}"
    );
    assert!(
        !offered.contains(&"skill_arcana".to_string()),
        "{offered:?}"
    );
    level.pick("expertise", &["skill_performance", "skill_persuasion"]);
    level.pick("hp_method", &["average_hp"]);
    level.pick("known_spells", &["thunderwave"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let two = draft::finish(&m.game, &edit::made_from(&level.draft)).unwrap();
    assert_eq!(held(&two, "expert").len(), 2);
    // One skill is not enough
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["bard"]);
    level.pick("expertise", &["skill_performance"]);
    // Of the steps still to do, Expertise wants one more
    assert!(
        level.problems().contains(&"Choose 1 more".to_string()),
        "{:?}",
        level.problems()
    );
}

/// Deft Explorer (SRD 5.2.1): "You know two languages of your choice from
/// the language tables", asked at a ranger's 2nd level, never Common nor one
/// already known, and still known at later levels, which do not ask again.
/// It was neither asked nor given.
/// Thieves' Cant is known once, whichever way it came: a rogue level's
/// feature is not offered again by Deft Explorer, and a ranger who chose it
/// there and then takes a rogue level lists it once
#[test]
fn thieves_cant_is_known_once_by_a_rogue_ranger() {
    // Wisdom 15, Dexterity 14: enough for rogue and ranger levels
    let m = a_cleric([
        "WIS_BASE", "DEX_BASE", "CON_BASE", "STR_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let made = gain_level(
        &m,
        &m.draft,
        &[
            ("class", &["rogue"]),
            ("class_skill", &["skill_stealth"]),
            ("expertise", &["skill_stealth", "skill_perception"]),
            ("masteries", &["mastery_shortsword", "mastery_shortbow"]),
            ("rogue_language", &["elvish_tongue"]),
            ("hp_method", &["average_hp"]),
        ],
    );
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &made, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["ranger"]);
    let skill: Vec<String> = level.ids("class_skill").into_iter().take(1).collect();
    level.pick("class_skill", &[skill[0].as_str()]);
    let spells: Vec<String> = level.ids("known_spells").into_iter().take(2).collect();
    level.pick("known_spells", &[spells[0].as_str(), spells[1].as_str()]);
    if level.steps().contains(&"hp_method".to_string()) {
        level.pick("hp_method", &["average_hp"]);
    }
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let made = edit::made_from(&level.draft);
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &made).unwrap(),
    };
    level.pick("class", &["ranger"]);
    let offered = level.ids("deft_languages");
    assert!(!offered.is_empty());
    assert!(
        !offered.contains(&"thieves_cant_tongue".to_string()),
        "{offered:?}"
    );
    assert!(
        !offered.contains(&"elvish_tongue".to_string()),
        "{offered:?}"
    );

    // The other way round: a ranger who chose the cant, then a rogue level
    let mut r = Maker::new("Ilse", 1);
    r.pick("class", &["ranger"]);
    r.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    r.array([
        "DEX_BASE", "WIS_BASE", "CON_BASE", "STR_BASE", "CHA_BASE", "INT_BASE",
    ]);
    r.pick(
        "skills",
        &["skill_insight", "skill_nature", "skill_stealth"],
    );
    for (step, n) in [
        ("languages", 2),
        ("background_tool", 1),
        ("masteries", 2),
        ("known_spells", 2),
    ] {
        let ids: Vec<String> = r.ids(step).into_iter().take(n).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        r.pick(step, &ids);
    }
    r.finish();
    let mut level = Maker {
        game: r.game.clone(),
        draft: edit::start_level(&r.game, &r.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["ranger"]);
    level.pick("style", &["archery"]);
    level.pick("expertise", &["skill_stealth"]);
    let other: Vec<String> = level
        .ids("deft_languages")
        .into_iter()
        .filter(|id| id != "thieves_cant_tongue")
        .take(1)
        .collect();
    level.pick(
        "deft_languages",
        &["thieves_cant_tongue", other[0].as_str()],
    );
    let spell: Vec<String> = level.ids("known_spells").into_iter().take(1).collect();
    level.pick("known_spells", &[spell[0].as_str()]);
    level.pick("hp_method", &["average_hp"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let made = edit::made_from(&level.draft);
    let mut level = Maker {
        game: r.game.clone(),
        draft: draft::new_level(&r.game, &made).unwrap(),
    };
    level.pick("class", &["rogue"]);
    for step in level.steps() {
        let need = match step.as_str() {
            "class_skill" | "rogue_language" => 1,
            "expertise" | "masteries" => 2,
            _ => 0,
        };
        if need > 0 {
            let ids: Vec<String> = level.ids(&step).into_iter().take(need).collect();
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            level.pick(&step, &ids);
        }
    }
    if level.steps().contains(&"hp_method".to_string()) {
        level.pick("hp_method", &["average_hp"]);
    }
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let third = draft::finish(&r.game, &edit::made_from(&level.draft)).unwrap();
    let sheet = draft::finished_sheet(&r.game, &third, Some("character")).unwrap();
    let languages = chips(&sheet, "character/proficiencies/languages");
    assert_eq!(
        languages.iter().filter(|l| *l == "Thieves' Cant").count(),
        1,
        "{languages:?}"
    );
}

#[test]
fn a_ranger_chooses_two_languages_at_2nd_level() {
    let mut m = Maker::new("Ilse", 1);
    m.pick("class", &["ranger"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "DEX_BASE", "WIS_BASE", "CON_BASE", "STR_BASE", "CHA_BASE", "INT_BASE",
    ]);
    m.pick(
        "skills",
        &["skill_insight", "skill_nature", "skill_stealth"],
    );
    for (step, n) in [
        ("languages", 2),
        ("background_tool", 1),
        ("masteries", 2),
        ("known_spells", 2),
    ] {
        let ids: Vec<String> = m.ids(step).into_iter().take(n).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        m.pick(step, &ids);
    }
    let known = held(&m.finish(), "languages").len();
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["ranger"]);
    level.pick("style", &["archery"]);
    level.pick("expertise", &["skill_stealth"]);
    // Asked, two of them, not Common, nor one the ranger already knows
    assert!(level.steps().contains(&"deft_languages".to_string()));
    let offered = level.ids("deft_languages");
    assert!(
        !offered.contains(&"common_tongue".to_string()),
        "{offered:?}"
    );
    let first = held(&m.finish(), "languages")[0].to_string();
    assert!(!offered.contains(&first), "{first} {offered:?}");
    assert!(
        level
            .try_pick("deft_languages", &[offered[0].as_str()])
            .is_ok()
    );
    assert!(
        level.problems().contains(&"Choose 1 more".to_string()),
        "{:?}",
        level.problems()
    );
    level.pick(
        "deft_languages",
        &[offered[0].as_str(), offered[1].as_str()],
    );
    let spell: Vec<String> = level.ids("known_spells").into_iter().take(1).collect();
    level.pick("known_spells", &[spell[0].as_str()]);
    level.pick("hp_method", &["average_hp"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let two = draft::finish(&m.game, &edit::made_from(&level.draft)).unwrap();
    assert_eq!(held(&two, "languages").len(), known + 2);
    // The 3rd level does not ask again, and the two are still known
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &edit::made_from(&level.draft)).unwrap(),
    };
    level.pick("class", &["ranger"]);
    assert!(!level.steps().contains(&"deft_languages".to_string()));
    level.pick("subclass", &["hunter"]);
    level.pick("feature_option", &["colossus_slayer"]);
    let spell: Vec<String> = level.ids("known_spells").into_iter().take(1).collect();
    level.pick("known_spells", &[spell[0].as_str()]);
    let three = draft::finish(&m.game, &edit::made_from(&level.draft)).unwrap();
    assert_eq!(held(&three, "languages").len(), known + 2);
}

/// Hunter's Prey (SRD 5.2.1): a ranger taking the Hunter at 3rd level
/// chooses Colossus Slayer or Horde Breaker, as a feature's option.
#[test]
fn a_hunter_chooses_its_prey_at_3rd_level() {
    let mut m = Maker::new("Ilse", 1);
    m.pick("class", &["ranger"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "DEX_BASE", "WIS_BASE", "CON_BASE", "STR_BASE", "CHA_BASE", "INT_BASE",
    ]);
    m.pick(
        "skills",
        &["skill_insight", "skill_nature", "skill_stealth"],
    );
    for (step, n) in [
        ("languages", 2),
        ("background_tool", 1),
        ("masteries", 2),
        ("known_spells", 2),
    ] {
        let ids: Vec<String> = m.ids(step).into_iter().take(n).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        m.pick(step, &ids);
    }
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["ranger"]);
    level.pick("style", &["archery"]);
    // Deft Explorer's Expertise is one skill, not two
    assert!(
        level
            .try_pick("expertise", &["skill_stealth", "skill_nature"])
            .is_err()
    );
    level.pick("expertise", &["skill_stealth"]);
    let tongues: Vec<String> = level.ids("deft_languages").into_iter().take(2).collect();
    level.pick(
        "deft_languages",
        &tongues.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    let spell: Vec<String> = level.ids("known_spells").into_iter().take(1).collect();
    level.pick("known_spells", &[spell[0].as_str()]);
    level.pick("hp_method", &["average_hp"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let two = edit::made_from(&level.draft);
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &two).unwrap(),
    };
    level.pick("class", &["ranger"]);
    level.pick("subclass", &["hunter"]);
    assert!(
        level.steps().contains(&"feature_option".to_string()),
        "{:?}",
        level.steps()
    );
    assert_eq!(
        level.ids("feature_option"),
        ["colossus_slayer", "horde_breaker"]
    );
    level.pick("feature_option", &["colossus_slayer"]);
}

/// Blessed Strikes and Elemental Fury (SRD 5.2.1): "You gain one of the
/// following options of your choice", as a cleric's or a druid's own 7th
/// level is gained, of its class's two, and at no other level.
#[test]
fn a_cleric_and_a_druid_choose_their_strikes_at_7th_level() {
    let cleric = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "CHA_BASE", "DEX_BASE", "INT_BASE",
    ]);
    let mut druid = a_druid("warden");
    druid.pick("cantrips", &["druidcraft", "guidance"]);
    druid.pick(
        "prepared",
        &["cure_wounds", "entangle", "faerie_fire", "thunderwave"],
    );
    for (m, class, subclass, options) in [
        (
            &cleric,
            "cleric",
            "life",
            ["divine_strike", "cleric_potent_spellcasting"],
        ),
        (
            &druid,
            "druid",
            "circle_of_the_land",
            ["primal_strike", "druid_potent_spellcasting"],
        ),
    ] {
        let mut made = m.draft.clone();
        for level in 2..=8 {
            let mut now = Maker {
                game: m.game.clone(),
                draft: edit::start_level(&m.game, &made, "ilse", "Ilse", None).unwrap(),
            };
            now.pick("class", &[class]);
            let asked = now.steps().contains(&"feature_option".to_string());
            assert_eq!(asked, level == 7, "{class} at {level}");

            let (own, sub) = ([class], [subclass]);
            let mut steps: Vec<(&str, &[&str])> = vec![("class", &own)];
            match level {
                2 => steps.push(("hp_method", &["average_hp"])),
                3 => {
                    steps.push(("subclass", &sub));
                    if class == "druid" {
                        steps.push(("land", &["arid_land"]));
                    }
                }
                4 => {
                    steps.push(("cantrips", &["mending"]));
                    steps.push(("feat", &["asi_wis_cha"]));
                }
                7 => {
                    assert_eq!(now.ids("feature_option"), options, "{class}");
                    steps.push(("feature_option", &options[1..]));
                }
                8 => steps.push(("feat", &["asi_str_dex"])),
                _ => {}
            }
            made = gain_level(m, &made, &steps);
        }
        let done = draft::finish(&m.game, &made).unwrap();
        assert_eq!(held(&done, "choices"), [options[1]], "{class}");
    }
}

/// A Thaumaturge (SRD 5.2.1, Divine Order) adds their Wisdom modifier, at
/// least 1, to Arcana and Religion checks, and to no other skill's: each is
/// so much more than the same cleric's as a Protector, 2 with Wisdom 15.
#[test]
fn a_thaumaturge_adds_wisdom_to_arcana_and_religion() {
    let bonuses = |order: &str, cantrips: &[&str]| {
        let mut m = a_cleric([
            "WIS_BASE", "STR_BASE", "CON_BASE", "DEX_BASE", "INT_BASE", "CHA_BASE",
        ]);
        m.pick("divine_order", &[order]);
        m.pick("cantrips", cantrips);
        assert!(m.problems().is_empty(), "{:?}", m.problems());
        let sheet = draft::finished_sheet(&m.game, &m.finish(), Some("character")).unwrap();
        ["Arcana", "Religion", "Nature"]
            .map(|s| row(&sheet, "abilities", s).parse::<i64>().unwrap())
    };
    let protector = bonuses("protector", &["sacred_flame", "guidance", "light"]);
    let thaumaturge = bonuses(
        "thaumaturge",
        &["sacred_flame", "guidance", "light", "resistance"],
    );
    let more = [0, 1, 2].map(|i| thaumaturge[i] - protector[i]);
    assert_eq!(more, [2, 2, 0]);
}
