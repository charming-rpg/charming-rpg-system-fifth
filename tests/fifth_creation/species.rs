//! Species, backgrounds, and what each gives.

use super::*;

/// A background's origin feat is chosen as its step opens where it is the
/// only one, so it need not be clicked (One origin feat, chosen for you, in
/// BACKLOG.md); Magic Initiate, cast with an ability the player chooses,
/// still asks, and the default follows the background.
#[test]
fn a_backgrounds_only_feat_is_chosen_for_you() {
    let chosen = |m: &Maker| {
        let view = draft::view(&m.game, &m.draft).unwrap();
        let step = view.steps.into_iter().find(|s| s.id == "origin_feat");
        let wrong: Vec<String> = view
            .problems
            .into_iter()
            .filter(|p| p.step == "origin_feat")
            .map(|p| p.text)
            .collect();
        (step.and_then(|s| s.chosen).unwrap_or_default(), wrong)
    };
    let mut m = Maker::new("Hale", 1);
    m.pick("class", &["fighter"]);
    m.pick("species", &["dwarf"]);
    m.pick("background", &["soldier"]);
    assert_eq!(
        chosen(&m),
        (vec!["feat_savage_attacker".to_string()], vec![])
    );
    m.pick("background", &["acolyte"]);
    assert_eq!(chosen(&m), (vec![], vec!["Choose 1 more".to_string()]));
    m.pick("origin_feat", &["feat_mi_cleric_wis"]);
    assert_eq!(chosen(&m).0, ["feat_mi_cleric_wis"]);

    // Finished without the step clicked, the soldier's feat is held
    let mut m = Maker::new("Hale", 1);
    m.pick("class", &["fighter"]);
    m.pick("class_kit", &["class_gold"]);
    m.pick("species", &["dwarf"]);
    m.pick("background", &["soldier"]);
    m.give("background_scores", "STR_BG", Decimal::from_int(2).unwrap());
    m.give("background_scores", "CON_BG", Decimal::from_int(1).unwrap());
    m.pick("kit_choice", &["background_gold"]);
    m.array([
        "STR_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    m.pick("background_tool", &["dice_set"]);
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("skills", &["skill_perception", "skill_survival"]);
    m.pick("style", &["defense"]);
    m.pick(
        "masteries",
        &["mastery_longsword", "mastery_handaxe", "mastery_javelin"],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    assert_eq!(held(&m.finish(), "origin_feat"), ["feat_savage_attacker"]);
}

/// The sheet says what a species gives by its traits' names, not the
/// species' whole text, which for a goliath's six ancestries filled the
/// page (A human QA pass, 28, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn a_species_gives_its_traits_by_name() {
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["fighter"]);
    m.pick("species", &["goliath"]);
    m.pick("lineage", &["goliath_fire"]);
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    let gives = chips(&sheet, "character/chosen/species_gives");
    for trait_name in ["Large Form", "Powerful Build", "Fire's Burn"] {
        assert!(
            gives.iter().any(|g| g == trait_name),
            "{trait_name}: {gives:?}"
        );
    }
    assert!(gives.iter().all(|g| g.len() < 40), "{gives:?}");
}

/// Each species gives each trait SRD 5.2.1 names for it, a definition of its
/// own the sheet lists by name (see What Fifth covers in Fifth's PLAN.md): a Dragonborn's Draconic Ancestry
/// and Draconic Flight, which had none, and a gnome's lineage, whose text
/// ended on a colon. A Dragonborn sees in the dark to 60 feet, as the SRD
/// says, which its DARKVISION left empty.
#[test]
fn a_species_gives_each_trait_the_srd_names() {
    let traits: [(&str, &[&str]); 9] = [
        (
            "dragonborn",
            &[
                "Draconic Ancestry",
                "Breath Weapon",
                "Damage Resistance",
                "Darkvision",
                "Draconic Flight",
            ],
        ),
        (
            "dwarf",
            &[
                "Darkvision",
                "Dwarven Resilience",
                "Dwarven Toughness",
                "Stonecunning",
            ],
        ),
        (
            "elf",
            &[
                "Darkvision",
                "Elven Lineage",
                "Fey Ancestry",
                "Keen Senses",
                "Trance",
            ],
        ),
        (
            "gnome",
            &["Darkvision", "Gnomish Cunning", "Gnomish Lineage"],
        ),
        (
            "goliath",
            &["Giant Ancestry", "Powerful Build", "Large Form"],
        ),
        (
            "halfling",
            &["Brave", "Halfling Nimbleness", "Luck", "Naturally Stealthy"],
        ),
        ("human", &["Resourceful", "Skillful", "Versatile"]),
        (
            "orc",
            &["Adrenaline Rush", "Darkvision", "Relentless Endurance"],
        ),
        (
            "tiefling",
            &[
                "Darkvision",
                "Fiendish Legacy",
                "Otherworldly Presence",
                "Thaumaturgy",
            ],
        ),
    ];
    for (species, names) in traits {
        let mut m = Maker::new("Bob", 1);
        m.pick("class", &["fighter"]);
        m.pick("species", &[species]);
        let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
        let gives = chips(&sheet, "character/chosen/species_gives");
        for name in names {
            assert!(
                gives.iter().any(|g| g == name),
                "{species}: {name} in {gives:?}"
            );
        }
    }
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["fighter"]);
    m.pick("species", &["dragonborn"]);
    let dark = draft::explain(&m.game, &m.draft, "DARKVISION").unwrap();
    let charming_rpg_engine::explain::Explained::Derived { picks, .. } = &dark.start else {
        panic!("{dark:?}")
    };
    let by: Vec<&str> = picks.iter().map(|t| t.by.as_str()).collect();
    assert!(by.contains(&"60"), "{by:?}");
}
