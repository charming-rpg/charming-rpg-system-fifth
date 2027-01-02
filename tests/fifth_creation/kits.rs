//! Kits, gear and weapons.

use super::*;

#[test]
fn only_what_is_for_sale_is_offered_at_its_price() {
    let mut m = Maker::new("Hale", 1);
    let weapons = m.ids("weapon");
    for gone in ["slam", "bite", "longsword_plus_1", "ogre_club"] {
        assert!(
            !weapons.contains(&gone.to_string()),
            "{gone} in {weapons:?}"
        );
    }
    let shields = m.ids("shield");
    assert_eq!(shields, ["shield"]);
    // Prices as a fifth edition player says them
    let club = m
        .options("weapon")
        .into_iter()
        .find(|o| o.0 == "club")
        .unwrap();
    assert_eq!(club.1.as_deref(), Some("1 sp"));
    let torch = m
        .options("gear")
        .into_iter()
        .find(|o| o.0 == "torch")
        .unwrap();
    assert_eq!(torch.1.as_deref(), Some("1 cp"));
    // A class lists only its own skills
    m.pick("class", &["fighter"]);
    assert_eq!(
        m.ids("skills"),
        [
            "skill_acrobatics",
            "skill_animal_handling",
            "skill_athletics",
            "skill_history",
            "skill_insight",
            "skill_intimidation",
            "skill_perception",
            "skill_persuasion",
            "skill_survival"
        ]
    );
    // What is bought is said in coins: the fighter's 155, and the soldier's
    // 14 beside its kit, or 50 in place of both
    m.pick("background", &["soldier"]);
    assert_eq!(m.gold(), "169 gp");
    m.pick("weapon", &["club"]);
    assert_eq!(m.gold(), "168 gp 9 sp");
    m.pick("kit_choice", &["background_gold"]);
    assert_eq!(m.gold(), "204 gp 9 sp");
}

/// The class's kit is worn: its first weapon in hand, its armour on and its
/// shield on the arm, until the player chooses otherwise, so pressing Next
/// on "Choose one, or none" does not leave a cleric's shield in the pack
/// (A seventh play, 2, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn a_kit_is_worn_until_the_player_chooses_otherwise() {
    let mut m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "INT_BASE", "CHA_BASE", "DEX_BASE",
    ]);
    m.pick("class_kit", &["cleric_kit"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    assert_eq!(held(&done, "main_hand"), ["mace"]);
    assert_eq!(held(&done, "armour"), ["chain_shirt"]);
    assert_eq!(held(&done, "shield"), ["shield"]);
    // Chain shirt 13, Dexterity 8 takes 1, and the shield's 2
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert_eq!(stat(&sheet, "character/fight/ac"), "14");
    let off = |m: &Maker, step: &str| {
        draft::view(&m.game, &m.draft)
            .unwrap()
            .steps
            .into_iter()
            .find(|s| s.id == step)
            .map(|s| s.taken_off)
            .unwrap_or_default()
    };
    // Nothing the kit gave is taken off yet, so Review says nothing
    for step in ["main_hand", "weapon", "armour", "shield"] {
        assert!(off(&m, step).is_empty(), "{step}");
    }
    // None is a choice, and is kept, and Review says what it took off
    m.pick("shield", &[]);
    assert!(held(&m.finish(), "shield").is_empty());
    assert_eq!(off(&m, "shield"), ["Shield"]);
    assert!(off(&m, "armour").is_empty());
    // Choosing the kit's again is not taking it off
    m.pick("shield", &["shield"]);
    assert!(off(&m, "shield").is_empty());
    m.pick("shield", &[]);
    // With the gold in place of the kit, nothing is worn
    m.pick("class_kit", &["class_gold"]);
    let done = m.finish();
    assert!(held(&done, "main_hand").is_empty());
    assert!(held(&done, "armour").is_empty());
    // The gold gave no kit, so there is none to take off
    assert!(off(&m, "shield").is_empty());
    // Another armour than the kit's takes the kit's off
    m.pick("class_kit", &["cleric_kit"]);
    m.pick("armour", &["leather"]);
    assert_eq!(off(&m, "armour"), ["Chain shirt"]);
}

/// A Protector is trained with heavy armour (SRD 5.2.1, Divine Order), so
/// a cleric made one may wear chain mail; a Thaumaturge may not, and
/// loses it on becoming one.
#[test]
fn a_protector_wears_heavy_armour_as_it_is_made() {
    let mut m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "DEX_BASE", "INT_BASE", "CHA_BASE",
    ]);
    m.pick("class_kit", &["class_gold"]);
    m.pick("armour", &["chain_mail"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m.pick("divine_order", &["thaumaturge"]);
    m.pick(
        "cantrips",
        &["sacred_flame", "guidance", "light", "resistance"],
    );
    // The chain mail is taken off, and refused
    assert!(m.ids_chosen("armour").is_empty());
    let refused = m.try_pick("armour", &["chain_mail"]).unwrap_err();
    assert!(
        refused.to_string().contains("not trained in heavy armour"),
        "{refused}"
    );
}

/// A weapon the background's kit gives goes in a hand at no cost, and the
/// kit does not put a second in the pack; and a monk is told why no armour
/// is offered (A human QA pass, 8 and 9, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn a_kit_weapon_is_held_free_and_a_monk_is_told_why_no_armour() {
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["monk"]);
    m.origin(
        "human",
        "sage",
        ["INT_BG", "WIS_BG"],
        "feat_mi_wizard_int",
        true,
    );
    // A monk's 50 gp and the sage's 8 beside its kit
    assert_eq!(m.gold(), "58 gp");
    m.pick("weapon", &["quarterstaff"]);
    assert_eq!(m.gold(), "58 gp");
    m.pick("weapon", &["spear"]);
    assert_eq!(m.gold(), "57 gp");
    m.pick("weapon", &["quarterstaff"]);
    let view = draft::view(&m.game, &m.draft).unwrap();
    let armour = view.steps.iter().find(|s| s.id == "armour").unwrap();
    assert!(
        armour
            .short
            .as_deref()
            .unwrap()
            .starts_with("Monks are not trained with armour, so none is offered"),
        "{:?}",
        armour.short
    );
    m.array([
        "DEX_BASE", "WIS_BASE", "CON_BASE", "STR_BASE", "INT_BASE", "CHA_BASE",
    ]);
    m.pick("size", &["size_medium"]);
    m.pick("versatile", &["feat_savage_attacker"]);
    m.pick("skillful", &["skill_stealth"]);
    m.pick("skills", &["skill_acrobatics", "skill_insight"]);
    m.pick("languages", &["goblin_tongue", "elvish_tongue"]);
    m.pick("initiate_cantrips", &["light", "mage_hand"]);
    m.pick("initiate_spell", &["magic_missile"]);
    // A monk chooses an artisan's tool or a musical instrument (SRD 5.2.1,
    // Monk), but not the calligrapher's supplies the sage gives already
    let tools = m.ids("class_tools");
    assert!(
        tools.contains(&"woodcarvers_tools".to_string()),
        "{tools:?}"
    );
    assert!(tools.contains(&"lute".to_string()), "{tools:?}");
    assert!(!tools.contains(&"calligraphy".to_string()), "{tools:?}");
    assert!(!tools.contains(&"dice_set".to_string()), "{tools:?}");
    m.pick("class_tools", &["woodcarvers_tools"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert_eq!(
        chips(&sheet, "character/proficiencies/tools"),
        ["Calligrapher's supplies", "Woodcarver's tools"]
    );
    assert_eq!(held(&done, "main_hand"), ["quarterstaff"]);
    assert!(
        !held(&done, "pack").contains(&"quarterstaff"),
        "{:?}",
        held(&done, "pack")
    );
}

/// A class's kit, SRD 5.2.1's choice A, or its gold, choice B: a kit gives
/// as many of each as it says, four handaxes and a criminal's two daggers,
/// with its little gold, and its weapons, armour and shield cost nothing to
/// hold or wear; one not worn is carried.
#[test]
fn a_class_kit_gives_as_many_as_it_says_and_its_gold() {
    let mut m = Maker::new("Ugo", 1);
    m.pick("class", &["barbarian"]);
    m.origin(
        "human",
        "criminal",
        ["DEX_BG", "CON_BG"],
        "feat_alert",
        true,
    );
    // A barbarian's kit, or its 75 gp in its place, beside the criminal's 16
    assert_eq!(m.ids("class_kit"), ["class_gold", "barbarian_kit"]);
    assert_eq!(m.gold(), "91 gp");
    m.pick("class_kit", &["barbarian_kit"]);
    assert_eq!(m.gold(), "31 gp");
    // A weapon the kit gives shows no price, not "0 gp", which reads as its
    // worth; one it does not give shows its price
    let weapons = m.options("weapon");
    let cost = |id: &str| weapons.iter().find(|o| o.0 == id).map(|o| o.1.clone());
    assert_eq!(cost("handaxe"), Some(None), "{weapons:?}");
    assert_eq!(cost("spear"), Some(Some("1 gp".to_string())), "{weapons:?}");
    // A handaxe in each hand, free, as the kit has four
    m.pick("weapon", &["handaxe"]);
    m.pick("off_hand", &["handaxe"]);
    assert_eq!(m.gold(), "31 gp");
    m.array([
        "STR_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    m.pick("size", &["size_medium"]);
    m.pick("versatile", &["feat_savage_attacker"]);
    m.pick("skillful", &["skill_perception"]);
    m.pick("skills", &["skill_athletics", "skill_intimidation"]);
    m.pick("languages", &["goblin_tongue", "elvish_tongue"]);
    m.pick("masteries", &["mastery_greataxe", "mastery_handaxe"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    let mut pack = held(&done, "pack");
    pack.sort_unstable();
    assert_eq!(
        pack,
        [
            "crowbar",
            "dagger",
            "dagger",
            "explorers_pack",
            "greataxe",
            "handaxe",
            "handaxe",
            "pouch",
            "pouch",
            "thieves_tools",
            "travelers_clothes",
        ]
    );
    assert_eq!(done.attributes["GOLD"], Value::whole(31));

    // A fighter has two kits, and its chain mail is carried until worn
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["fighter"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    assert_eq!(
        m.ids("class_kit"),
        ["class_gold", "fighter_kit_a", "fighter_kit_b"]
    );
    m.pick("class_kit", &["fighter_kit_a"]);
    assert_eq!(m.gold(), "54 gp");
    m.pick("armour", &["chain_mail"]);
    assert_eq!(m.gold(), "54 gp");
    m.pick("armour", &["chain_shirt"]);
    assert_eq!(m.gold(), "4 gp");
    m.array([
        "STR_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    m.pick("skills", &["skill_acrobatics", "skill_survival"]);
    m.pick("languages", &["goblin_tongue", "elvish_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    m.pick("style", &["defense"]);
    m.pick(
        "masteries",
        &["mastery_greatsword", "mastery_flail", "mastery_javelin"],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    // The kit's eight javelins are one line of attacks, not eight
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    let attacks: Vec<String> = rows(&sheet, "attacks").into_iter().map(|r| r.0).collect();
    assert_eq!(
        attacks
            .iter()
            .filter(|a| a.starts_with("Javelin"))
            .collect::<Vec<_>>(),
        ["Javelin ×8"],
        "{attacks:?}"
    );
    let done = m.finish();
    let pack = held(&done, "pack");
    assert!(pack.contains(&"chain_mail"), "{pack:?}");
    assert_eq!(pack.iter().filter(|p| **p == "javelin").count(), 8);
    assert_eq!(held(&done, "armour"), ["chain_shirt"]);
}

/// Gear can be bought several of one, each paid for: two coils of rope
/// (A human QA pass, 38, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn gear_is_bought_several_of_one() {
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["fighter"]);
    m.origin(
        "human",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    let before = m.gold();
    m.pick("gear", &["rope", "rope"]);
    let rope = m
        .options("gear")
        .into_iter()
        .find(|o| o.0 == "rope")
        .unwrap();
    assert!(rope.2.is_none(), "{rope:?}");
    let view = draft::options(&m.game, &m.draft, "gear", None, Some("rope"), 1).unwrap();
    let rope = view.options.iter().find(|o| o.id == "rope").unwrap();
    assert_eq!(rope.count, Some(2));
    // A fighter's 155 and 50 in place of the soldier's kit, less two ropes
    assert_eq!(before, "205 gp");
    assert_eq!(m.gold(), "203 gp");

    // A potion of healing is adventuring gear, at 50 gp (SRD 5.2.1,
    // Adventuring Gear); the greater ones are found, not bought
    let gear = m.options("gear");
    let potion = gear.iter().find(|o| o.0 == "potion_of_healing");
    assert_eq!(
        potion.and_then(|o| o.1.as_deref()),
        Some("50 gp"),
        "{gear:?}"
    );
    assert!(!gear.iter().any(|o| o.0 == "potion_of_healing_greater"));
    m.pick("gear", &["rope", "rope", "potion_of_healing"]);
    assert_eq!(m.gold(), "153 gp");
    let done = draft::finish_unchecked(&m.game, &m.draft).unwrap();
    assert!(held(&done, "pack").contains(&"potion_of_healing"));
}

/// Every item of SRD 5.2.1's Adventuring Gear table is for sale as a character
/// is made, in a group to find it by, and what is bought is in the pack.
#[test]
fn the_whole_gear_table_is_for_sale() {
    let mut m = a_wizard();
    let sold = m.ids("gear");
    let csv = std::fs::read_to_string(private("systems/fifth/items/gear.csv")).unwrap();
    let mut rows = 0;
    for line in csv.lines().filter(|l| l.contains(',')) {
        let id = line.split(',').next().unwrap();
        // A row's own line, not the header's or a later paragraph's
        if id != "id" && id.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            assert!(sold.contains(&id.to_string()), "{id} is not for sale");
            rows += 1;
        }
    }
    assert_eq!(rows, 63);
    m.pick("gear", &["backpack", "oil", "oil", "hooded_lantern"]);
    let done = draft::finish_unchecked(&m.game, &m.draft).unwrap();
    let pack = held(&done, "pack");
    assert_eq!(pack.iter().filter(|i| **i == "oil").count(), 2, "{pack:?}");
    assert!(pack.contains(&"hooded_lantern"), "{pack:?}");
}

/// A Sage's kit gives 8 sheets of Parchment, as SRD 5.2.1's Sage does, not
/// the 10 sheets Parchment is sold in, which an Acolyte's kit gives. (A Sage
/// who takes a wizard's kit as well has two Quarterstaffs and two Robes, as
/// the SRD's two kits give both; either may be gold in its place.)
#[test]
fn a_sage_has_eight_sheets_of_parchment_and_an_acolyte_ten() {
    let m = a_wizard();
    assert!(!m.ids("gear").contains(&"parchment_8".to_string()));
    assert!(m.ids("gear").contains(&"parchment".to_string()));
    let done = m.finish();
    let pack = held(&done, "pack");
    assert!(pack.contains(&"parchment_8"), "{pack:?}");
    assert!(!pack.contains(&"parchment"), "{pack:?}");

    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let done = m.finish();
    let pack = held(&done, "pack");
    assert!(pack.contains(&"parchment"), "{pack:?}");
    assert!(!pack.contains(&"parchment_8"), "{pack:?}");
}

/// Weapon Mastery is offered by SRD 5.2.1's Barbarian, Fighter, Paladin,
/// Ranger and Rogue alone, so a weapon's card in the maker says its
/// mastery only to them: a Wizard's quarterstaff has Topple, but a Wizard
/// has no use of it. A weapon with no mastery says none.
#[test]
fn a_weapon_card_says_its_mastery_only_to_a_class_which_has_it() {
    let mastery_on = |m: &Maker, id: &str| {
        let page = draft::options(&m.game, &m.draft, "weapon", None, Some(id), 1).unwrap();
        let o = page.options.into_iter().find(|o| o.id == id).unwrap();
        serde_json::to_string(&o.card).unwrap().contains("Mastery")
    };
    for (class, has) in [
        ("fighter", true),
        ("rogue", true),
        ("wizard", false),
        ("cleric", false),
    ] {
        let mut m = Maker::new("Bob", 1);
        m.pick("class", &[class]);
        assert_eq!(mastery_on(&m, "quarterstaff"), has, "{class}");
    }
}

#[test]
fn a_masterys_search_matches_its_weapons_name() {
    let mut m = Maker::new("Nim", 3);
    m.pick("class", &["rogue"]);
    let found = |q: &str| -> Vec<String> {
        draft::options(&m.game, &m.draft, "masteries", None, Some(q), 1)
            .unwrap()
            .options
            .into_iter()
            .map(|o| o.id)
            .collect()
    };
    assert_eq!(found("shortsword"), ["mastery_shortsword"]);
    assert_eq!(found("short"), ["mastery_shortbow", "mastery_shortsword"]);
}

/// A weapon the class is not trained with says so on its card in the Weapon
/// step, as the Armour step does of armour: SRD 5.2.1's Weapon Proficiencies,
/// for each class (the maker's recording, 2026-12-15).
#[test]
fn a_weapon_the_class_is_not_trained_with_says_so() {
    // Simple for all; all martial for these; martial light for a monk;
    // martial finesse or light for a rogue; no martial for the rest
    let martial: [(&str, &str); 12] = [
        ("barbarian", "all"),
        ("bard", "none"),
        ("cleric", "none"),
        ("druid", "none"),
        ("fighter", "all"),
        ("monk", "light"),
        ("paladin", "all"),
        ("ranger", "all"),
        ("rogue", "finesse or light"),
        ("sorcerer", "none"),
        ("warlock", "none"),
        ("wizard", "none"),
    ];
    for (class, trained) in martial {
        let mut m = Maker::new("Ines", 2);
        m.pick("class", &[class]);
        let mut said = Vec::new();
        let mut n = 1;
        loop {
            let page = draft::options(&m.game, &m.draft, "weapon", None, None, n).unwrap();
            for o in page.options {
                let card = o.card.unwrap();
                let get = |path: &str| {
                    card.parts.iter().find_map(|p| match p {
                        PartModel::Row { path: x, value, .. } if x == path => {
                            Some(value.text.clone())
                        }
                        _ => None,
                    })
                };
                let properties = get("card/properties").unwrap_or_default();
                let martial = o.group.as_deref() == Some("Martial");
                let expected_untrained = martial
                    && match trained {
                        "all" => false,
                        "light" => !properties.contains("light"),
                        "finesse or light" => {
                            !properties.contains("light") && !properties.contains("finesse")
                        }
                        _ => true,
                    };
                let word = get("card/training");
                assert_eq!(
                    word.is_some(),
                    expected_untrained,
                    "{class}: {} ({properties}): {word:?}",
                    o.id
                );
                if let Some(word) = word {
                    said.push(word);
                }
            }
            if n >= page.pages {
                break;
            }
            n += 1;
        }
        if trained == "all" {
            assert!(said.is_empty(), "{class}: {said:?}");
        } else {
            assert!(!said.is_empty(), "{class} is untrained with some");
            assert!(said[0].contains("are not trained with it"), "{said:?}");
        }
    }
}

/// A rogue's kit has a Dagger and a Shortsword: with the Shortsword in hand
/// the Weapon step says the kit's Shortsword is there, not that the Dagger is
/// not, and Review is told what was chosen in place of the Dagger (the
/// maker's recording, 2026-12-15).
#[test]
fn a_kit_weapon_swapped_for_another_of_the_kit_is_said_as_a_swap() {
    let mut m = made_as("rogue");
    m.pick("class_kit", &["rogue_kit"]);
    let step = |m: &Maker| {
        draft::view(&m.game, &m.draft)
            .unwrap()
            .steps
            .into_iter()
            .find(|s| s.id == "weapon")
            .unwrap()
    };
    assert!(
        m.short("weapon")
            .contains("Your kit's Dagger is chosen and in your hand")
    );
    assert!(step(&m).taken_off.is_empty() && step(&m).taken_for.is_empty());
    m.pick("weapon", &["shortsword"]);
    let hand = m.short("weapon");
    assert!(
        hand.contains("Your kit's Shortsword is chosen and in your hand"),
        "{hand}"
    );
    assert_eq!(step(&m).taken_off, ["Dagger"]);
    assert_eq!(step(&m).taken_for, ["Shortsword"]);
    // Nothing in its place when none is chosen
    m.pick("weapon", &[]);
    assert_eq!(step(&m).taken_off, ["Dagger"]);
    assert!(step(&m).taken_for.is_empty());
}
