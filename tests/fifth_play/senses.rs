//! Blindsight, Tremorsense and Truesight (SRD 5.2.1, Rules Glossary): who has
//! them, and what is seen by them which sight alone would not see.

use super::*;

/// The Blindsight, Tremorsense and Truesight of the SRD's stat blocks which
/// have any, in feet, by the row of `monsters.csv`. The Half-Dragon, a
/// definition of its own, has Blindsight 10 ft. as well.
const SENSES: [(&str, i64, i64, i64); 100] = [
    ("adult_black_dragon", 60, 0, 0),
    ("adult_blue_dragon", 60, 0, 0),
    ("adult_brass_dragon", 60, 0, 0),
    ("adult_bronze_dragon", 60, 0, 0),
    ("adult_copper_dragon", 60, 0, 0),
    ("adult_gold_dragon", 60, 0, 0),
    ("adult_green_dragon", 60, 0, 0),
    ("adult_red_dragon", 60, 0, 0),
    ("adult_silver_dragon", 60, 0, 0),
    ("adult_white_dragon", 60, 0, 0),
    ("ancient_black_dragon", 60, 0, 0),
    ("ancient_blue_dragon", 60, 0, 0),
    ("ancient_brass_dragon", 60, 0, 0),
    ("ancient_bronze_dragon", 60, 0, 0),
    ("ancient_copper_dragon", 60, 0, 0),
    ("ancient_gold_dragon", 60, 0, 0),
    ("ancient_green_dragon", 60, 0, 0),
    ("ancient_red_dragon", 60, 0, 0),
    ("ancient_silver_dragon", 60, 0, 0),
    ("ancient_white_dragon", 60, 0, 0),
    ("animated_armor", 60, 0, 0),
    ("animated_flying_sword", 60, 0, 0),
    ("animated_rug_of_smothering", 60, 0, 0),
    ("ankheg", 0, 60, 0),
    ("balor", 0, 0, 120),
    ("bat", 60, 0, 0),
    ("black_dragon_wyrmling", 10, 0, 0),
    ("black_pudding", 60, 0, 0),
    ("blue_dragon_wyrmling", 10, 0, 0),
    ("brass_dragon_wyrmling", 10, 0, 0),
    ("bronze_dragon_wyrmling", 10, 0, 0),
    ("bulette", 0, 120, 0),
    ("constrictor_snake", 10, 0, 0),
    ("copper_dragon_wyrmling", 10, 0, 0),
    ("couatl", 0, 0, 120),
    ("crab", 30, 0, 0),
    ("darkmantle", 60, 0, 0),
    ("earth_elemental", 0, 60, 0),
    ("erinyes", 0, 0, 120),
    ("flying_snake", 10, 0, 0),
    ("gelatinous_cube", 60, 0, 0),
    ("giant_bat", 120, 0, 0),
    ("giant_centipede", 30, 0, 0),
    ("giant_constrictor_snake", 10, 0, 0),
    ("giant_crab", 30, 0, 0),
    ("giant_fire_beetle", 30, 0, 0),
    ("giant_scorpion", 60, 0, 0),
    ("giant_shark", 60, 0, 0),
    ("giant_venomous_snake", 10, 0, 0),
    ("giant_wolf_spider", 10, 0, 0),
    ("glabrezu", 0, 0, 120),
    ("gold_dragon_wyrmling", 10, 0, 0),
    ("gray_ooze", 60, 0, 0),
    ("green_dragon_wyrmling", 10, 0, 0),
    ("grimlock", 30, 0, 0),
    ("hunter_shark", 60, 0, 0),
    ("ice_devil", 120, 0, 0),
    ("killer_whale", 120, 0, 0),
    ("kraken", 0, 0, 120),
    ("lich", 0, 0, 120),
    ("marilith", 0, 0, 120),
    ("mummy_lord", 0, 0, 60),
    ("nalfeshnee", 0, 0, 120),
    ("ochre_jelly", 60, 0, 0),
    ("pit_fiend", 0, 0, 120),
    ("planetar", 0, 0, 120),
    ("pseudodragon", 10, 0, 0),
    ("purple_worm", 30, 60, 0),
    ("rakshasa", 0, 0, 60),
    ("red_dragon_wyrmling", 10, 0, 0),
    ("reef_shark", 30, 0, 0),
    ("remorhaz", 0, 60, 0),
    ("scorpion", 10, 0, 0),
    ("shambling_mound", 60, 0, 0),
    ("shield_guardian", 10, 0, 0),
    ("shrieker_fungus", 30, 0, 0),
    ("silver_dragon_wyrmling", 10, 0, 0),
    ("solar", 0, 0, 120),
    ("sphinx_of_lore", 0, 0, 120),
    ("sphinx_of_valor", 0, 0, 120),
    ("storm_giant", 0, 0, 30),
    ("swarm_of_bats", 60, 0, 0),
    ("swarm_of_crawling_claws", 30, 0, 0),
    ("swarm_of_insects", 30, 0, 0),
    ("swarm_of_venomous_snakes", 10, 0, 0),
    ("tarrasque", 120, 0, 0),
    ("venomous_snake", 10, 0, 0),
    ("violet_fungus", 30, 0, 0),
    ("white_dragon_wyrmling", 10, 0, 0),
    ("xorn", 0, 60, 0),
    ("young_black_dragon", 30, 0, 0),
    ("young_blue_dragon", 30, 0, 0),
    ("young_brass_dragon", 30, 0, 0),
    ("young_bronze_dragon", 30, 0, 0),
    ("young_copper_dragon", 30, 0, 0),
    ("young_gold_dragon", 30, 0, 0),
    ("young_green_dragon", 30, 0, 0),
    ("young_red_dragon", 30, 0, 0),
    ("young_silver_dragon", 30, 0, 0),
    ("young_white_dragon", 30, 0, 0),
];

/// Each monster's senses are its stat block's, and no other monster has any.
#[test]
fn the_monster_rows_give_the_srds_senses() {
    let feet = |cell: Option<&String>| -> i64 {
        cell.filter(|c| !c.is_empty())
            .map_or(0, |c| c.parse().unwrap())
    };
    let given: std::collections::BTreeSet<_> = csv_table("monsters/monsters.csv")
        .into_iter()
        .map(|r| {
            (
                r["id"].clone(),
                feet(r.get("BLINDSIGHT_BASE")),
                feet(r.get("TREMORSENSE_BASE")),
                feet(r.get("TRUESIGHT_BASE")),
            )
        })
        .filter(|(_, blind, tremor, truth)| blind + tremor + truth > 0)
        .collect();
    let printed = SENSES
        .iter()
        .map(|(id, blind, tremor, truth)| (id.to_string(), *blind, *tremor, *truth))
        .collect();
    assert_eq!(given, printed);
}

/// A stat block's Senses line is the SRD's: a Purple Worm's "Blindsight 30
/// ft., Tremorsense 60 ft.; Passive Perception 9".
#[test]
fn a_stat_block_says_its_senses() {
    for (monster, senses) in [
        (
            "purple_worm",
            "Blindsight 30 ft., Tremorsense 60 ft.; Passive Perception 9",
        ),
        ("lich", "Truesight 120 ft.; Passive Perception 19"),
        ("vrock", "\"Darkvision 120 ft.; Passive Perception 11"),
        (
            "half_dragon",
            "Blindsight 10 ft., Darkvision 60 ft.; Passive Perception 15",
        ),
        ("commoner", "\"Passive Perception 10"),
    ] {
        let mut game = crypt(1);
        let beast = bring(&mut game, monster, 7, 4);
        let sheet = game
            .sheet_for("stat_block", beast, None, Viewer::gm(None))
            .unwrap();
        let shown = format!("{sheet:?}");
        assert!(shown.contains(senses), "{monster}: {shown}");
    }
}

/// A ranger's Feral Senses (SRD 5.2.1): "Blindsight with a range of 30 feet",
/// at the 18th level.
#[test]
fn feral_senses_give_a_ranger_blindsight() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, brannoc, "ranger", 17);
    assert_eq!(number(&game, brannoc, "BLINDSIGHT"), 0);
    set_level(&mut game, brannoc, "RANGER_LEVEL", 18);
    assert_eq!(number(&game, brannoc, "BLINDSIGHT"), 30);
}

/// Boon of Truesight (SRD 5.2.1): "You have Truesight with a range of 60 feet."
#[test]
fn the_boon_of_truesight_gives_truesight() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    assert_eq!(number(&game, brannoc, "TRUESIGHT"), 0);
    hold(&mut game, brannoc, "boon_truesight_wis", "feats");
    assert_eq!(number(&game, brannoc, "TRUESIGHT"), 60);
}

/// A druid in a beast's shape has the beast's senses.
#[test]
fn a_druid_in_a_snakes_shape_has_its_blindsight() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "druid", 4);
    assert_eq!(number(&game, tamsin, "BLINDSIGHT"), 0);
    let shape = offer(
        &game,
        tamsin,
        "wild_shape",
        "Wild Shape into Constrictor Snake",
    );
    accepted(take(&mut game, tamsin, "wild_shape", shape));
    pass_time(&mut game);
    assert_eq!(number(&game, tamsin, "BLINDSIGHT"), 10);
}

/// The advantage and disadvantage of an attack roll `who` makes at a target.
fn attack(game: &mut Game<MemoryStorage>, who: EntityId, at: &str) -> (u32, u32) {
    set_level(game, who, "ACTIONS", 1);
    let given = offer(game, who, "attack", &format!("Attack {at}"));
    let mut outcome = game
        .submit_as(Some(who), "attack", &given, Answerer::Gm)
        .unwrap();
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(false, Answerer::Gm).unwrap();
    }
    accepted(outcome);
    let roll = last_roll(game, "attack");
    let flag = |name: &str| roll.flags.get(name).copied().unwrap_or(0);
    (flag("advantage"), flag("disadvantage"))
}

/// Vesna with a goblin beside her, each with hit points to spare.
fn beside_vesna(seed: u64) -> (Game<MemoryStorage>, EntityId, EntityId) {
    let mut game = vesna_game(seed, "senses");
    let (vesna, goblin) = (id(&game, "vesna"), id(&game, "goblin_1"));
    stand(&mut game, vesna, 6, 3);
    stand(&mut game, goblin, 6, 4);
    set_level(&mut game, vesna, "HP_MAX", 500);
    set_level(&mut game, vesna, "HP", 500);
    set_level(&mut game, goblin, "HP_MAX", 500);
    set_level(&mut game, goblin, "HP", 500);
    (game, vesna, goblin)
}

/// Blur (SRD 5.2.1): "An attacker is immune to this effect if it perceives you
/// with Blindsight or Truesight": not one whose sense does not reach.
#[test]
fn blur_does_not_trouble_blindsight_or_truesight() {
    for (sense, feet, disadvantage) in [
        ("BLINDSIGHT_BASE", 0, 1),
        ("BLINDSIGHT_BASE", 10, 0),
        ("TRUESIGHT_BASE", 60, 0),
        ("TREMORSENSE_BASE", 60, 1),
    ] {
        let (mut game, vesna, goblin) = beside_vesna(3);
        start(&mut game, vesna, "blurred");
        set_level(&mut game, goblin, sense, feet);
        let rolled = attack(&mut game, goblin, "Vesna");
        assert_eq!(rolled, (0, disadvantage), "{sense} {feet}");
    }
}

/// Invisible (SRD 5.2.1): "Attack rolls against you have Disadvantage, and
/// your attack rolls have Advantage. If a creature can somehow see you, you
/// don't gain this benefit against that creature."
#[test]
fn an_invisible_creature_is_seen_by_blindsight_and_truesight() {
    for (sense, seen) in [
        (None, false),
        (Some("BLINDSIGHT_BASE"), true),
        (Some("TRUESIGHT_BASE"), true),
        (Some("TREMORSENSE_BASE"), false),
    ] {
        let hidden = u32::from(!seen);
        // One with the sense attacks the Invisible
        let (mut game, vesna, goblin) = beside_vesna(3);
        start(&mut game, vesna, "invisible");
        if let Some(sense) = sense {
            set_level(&mut game, goblin, sense, 60);
        }
        assert_eq!(attack(&mut game, goblin, "Vesna"), (0, hidden), "{sense:?}");
        // The Invisible attacks one with the sense
        let (mut game, vesna, goblin) = beside_vesna(3);
        start(&mut game, goblin, "invisible");
        if let Some(sense) = sense {
            set_level(&mut game, vesna, sense, 60);
        }
        assert_eq!(attack(&mut game, goblin, "Vesna"), (hidden, 0), "{sense:?}");
    }
}

/// Mirror Image (SRD 5.2.1): "A creature is unaffected by this spell if it has
/// the Blinded condition, Blindsight, or Truesight."
#[test]
fn mirror_image_does_not_fool_blindsight_or_truesight() {
    for (sense, fooled) in [
        ("BLINDSIGHT_BASE", false),
        ("TRUESIGHT_BASE", false),
        ("TREMORSENSE_BASE", true),
    ] {
        let (mut game, vesna, goblin) = beside_vesna(5);
        set_level(&mut game, vesna, "IMAGES", 3);
        set_level(&mut game, goblin, sense, 10);
        let mut hits = 0;
        for _ in 0..12 {
            attack(&mut game, goblin, "Vesna");
            hits += i32::from(number(&game, vesna, "HP") < 500);
            set_level(&mut game, vesna, "HP", 500);
        }
        assert!(hits > 0, "{sense}: it never hit");
        assert_eq!(number(&game, vesna, "IMAGES") < 3, fooled, "{sense}");
    }
}

/// On a dark map a character finds what is in range of its Blindsight, or its
/// Truesight, and nothing past it. Tremorsense "doesn't count as a form of
/// sight", and shows nothing.
#[test]
fn blindsight_and_truesight_find_what_is_in_the_dark() {
    let defs = crypt_defs_with(
        "",
        (
            "scale   = 5\n  # How it looks",
            "scale   = 5\n  ambient = 0\n  fog     = \"sight\"\n  # How it looks",
        ),
        "dark_senses",
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 3, 3);
    let finds = |game: &Game<MemoryStorage>, sense: &str, x: i64| {
        let k = game
            .knowledge(id(game, "crypt"), Viewer::player(Some(brannoc)))
            .unwrap();
        let cell = k.board.number(Point::whole(x, 3).unwrap()).unwrap();
        k.visible.get(sense).is_some_and(|c| c.contains(cell))
    };
    for sense in ["blindsight", "truesight"] {
        assert!(!finds(&game, sense, 5), "{sense}");
        set_level(
            &mut game,
            brannoc,
            &format!("{}_BASE", sense.to_uppercase()),
            10,
        );
        assert!(finds(&game, sense, 5), "{sense}: 10 feet away");
        assert!(!finds(&game, sense, 6), "{sense}: 15 feet away");
    }
}
