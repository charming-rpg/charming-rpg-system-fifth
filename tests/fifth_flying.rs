//! Fly, Spider Climb and Draconic Flight in Fifth, by SRD 5.2.1: a Fly Speed
//! and a Climb Speed, a height which a token carries and which `distance`
//! counts, one pool of movement for the speeds, and falling (see
//! flying.charmrpg and What is not yet built in PLAN.md in
//! systems/fifth).

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;
use fifth::*;

/// Drax, a level 5 dragonborn's wings, and Orla, who knows Fly and Spider
/// Climb, each in a seat of their own.
const ORLA: &str = r#"
entity "drax" {
  type       = character
  name       = "Drax"
  location   = crypt
  at         = point(4, 5)
  LEVEL      = 5
  abilities  = [draconic_flight]
}
entity "orla" {
  type       = character
  name       = "Orla"
  location   = crypt
  at         = point(6, 3)
  INT_BASE   = 16
  LEVEL      = 5
  WIZARD_LEVEL = 5
  SLOTS      = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities  = [fly, spider_climb]
}
"#;

const SEAT_ORLA: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, orla, drax]",
);

fn orla_game(seed: u64, name: &str) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(ORLA, SEAT_ORLA, name);
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

fn cast(game: &mut Game<MemoryStorage>, orla: EntityId, action: &str, label: &str, on: EntityId) {
    let mut given = offer(game, orla, action, label);
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    given.insert("who".to_string(), Input::List(vec![Input::Entity(on)]));
    accepted(take(game, orla, action, given));
}

/// Fly (SRD 5.2.1): "the target gains a Fly Speed of 60 feet and can hover".
#[test]
fn fly_gives_a_fly_speed_of_sixty_and_hover() {
    let mut game = orla_game(1, "fly");
    let (orla, brannoc) = (id(&game, "orla"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    assert_eq!(number(&game, brannoc, "FLY_SPEED"), 0);
    let speed = number(&game, brannoc, "SPEED");
    cast(&mut game, orla, "fly", "Fly", brannoc);
    assert!(has(&game, brannoc, "flying"));
    assert_eq!(number(&game, brannoc, "FLY_SPEED"), 60);
    assert_eq!(number(&game, brannoc, "HOVER"), 1);
    assert_eq!(number(&game, brannoc, "SPEED"), speed);
    assert_eq!(number(&game, brannoc, "TOP_SPEED"), 60);
}

/// The attacks `who` is offered, by the target's name.
fn attacks(game: &Game<MemoryStorage>, who: EntityId) -> Vec<String> {
    labels(game, who, "attack")
}

fn rise(game: &mut Game<MemoryStorage>, who: EntityId, to: i64) {
    let mut given = offer(game, who, "change_height", &format!("Rise to {to} feet"));
    given.insert("height".to_string(), Input::of(&Value::whole(to)));
    accepted(take(game, who, "change_height", given));
}

/// Spider Climb (SRD 5.2.1): "The target also gains a Climb Speed equal to
/// its Speed", which a Speed of 0 takes to 0 ("Changes to Your Speeds").
#[test]
fn spider_climb_gives_a_climb_speed_equal_to_speed_which_follows_it() {
    let mut game = orla_game(1, "climb");
    let (orla, brannoc) = (id(&game, "orla"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    assert!(labels(&game, brannoc, "climb").is_empty());
    cast(&mut game, orla, "spider_climb", "Spider Climb", brannoc);
    let speed = number(&game, brannoc, "SPEED");
    assert_eq!(number(&game, brannoc, "CLIMB_SPEED"), speed);
    assert_eq!(number(&game, brannoc, "FLY_SPEED"), 0);
    assert_eq!(labels(&game, brannoc, "climb"), ["Climb"]);
    // Restrained: a Speed of 0, and the Climb Speed with it
    start(&mut game, brannoc, "restrained");
    assert_eq!(number(&game, brannoc, "SPEED"), 0);
    assert_eq!(number(&game, brannoc, "CLIMB_SPEED"), 0);
    assert!(labels(&game, brannoc, "climb").is_empty());
}

/// Distance counts height, so a flyer 30 feet up is out of reach of a
/// sword, and a creature beside it, 5 feet up, is not.
#[test]
fn a_flyer_is_out_of_a_swords_reach_by_its_height() {
    let mut game = orla_game(1, "reach");
    let (orla, brannoc, goblin) = (
        id(&game, "orla"),
        id(&game, "brannoc"),
        id(&game, "goblin_1"),
    );
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, goblin, 6, 5);
    assert_eq!(
        attacks(&game, brannoc).len(),
        1,
        "{:?}",
        attacks(&game, brannoc)
    );
    cast(&mut game, orla, "fly", "Fly", brannoc);
    rise(&mut game, brannoc, 5);
    assert_eq!(attacks(&game, brannoc).len(), 1, "5 feet up is a cell away");
    rise(&mut game, brannoc, 30);
    assert_eq!(number(&game, brannoc, "HEIGHT"), 30);
    assert!(
        attacks(&game, brannoc).is_empty(),
        "{:?}",
        attacks(&game, brannoc)
    );
    // The way down is offered, and lands it
    let down = offer(&game, brannoc, "change_height", "Land");
    let mut given = down;
    given.insert("height".to_string(), Input::of(&Value::whole(0)));
    accepted(take(&mut game, brannoc, "change_height", given));
    assert_eq!(number(&game, brannoc, "HEIGHT"), 0);
    assert_eq!(attacks(&game, brannoc).len(), 1);
}

/// "While flying, you fall if you have the Incapacitated or Prone condition
/// or your Fly Speed is reduced to 0": when Fly ends, 1d6 for every 10 feet,
/// and Prone.
#[test]
fn a_flyer_falls_when_the_spell_ends_and_takes_the_fall() {
    let mut game = orla_game(1, "falls");
    let (orla, brannoc, wren) = (id(&game, "orla"), id(&game, "brannoc"), id(&game, "wren"));
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, wren, 5, 3);
    cast(&mut game, orla, "fly", "Fly", brannoc);
    rise(&mut game, brannoc, 30);
    let hp = number(&game, brannoc, "HP");
    // Another spell which needs concentration ends it
    set_level(&mut game, orla, "SLOT_SPELL_LEFT", 1);
    set_level(&mut game, orla, "ACTIONS", 1);
    cast(&mut game, orla, "spider_climb", "Spider Climb", wren);
    assert!(!has(&game, brannoc, "flying"));
    assert_eq!(number(&game, brannoc, "HEIGHT"), 0);
    assert!(has(&game, brannoc, "prone"));
    let lost = hp - number(&game, brannoc, "HP");
    assert!((3..=18).contains(&lost), "3d6: {lost}");
}

/// "You can stay aloft in those circumstances if you can hover": Fly's target
/// can, so Prone does not bring it down. (A flyer which cannot, Draconic
/// Flight's, falls: below.)
#[test]
fn a_flyer_which_can_hover_stays_aloft_though_prone() {
    let mut game = orla_game(1, "hover");
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 6, 4);
    start(&mut game, brannoc, "flying");
    set_level(&mut game, brannoc, "HEIGHT", 20);
    // Hovering: stays aloft though Prone
    start(&mut game, brannoc, "prone");
    assert_eq!(number(&game, brannoc, "HOVER"), 1);
    assert_eq!(number(&game, brannoc, "HEIGHT"), 20);
}

fn walk(
    game: &mut Game<MemoryStorage>,
    who: EntityId,
    action: &str,
    cells: &[(i64, i64)],
) -> Outcome {
    let path = cells
        .iter()
        .map(|(x, y)| Point::whole(*x, *y).unwrap())
        .collect();
    let given = Inputs::from([(
        "route".to_string(),
        Input::Path {
            path,
            version: None,
        },
    )]);
    take(game, who, action, given)
}

/// "If you have more than one speed, choose which one to use when you move;
/// you can switch between the speeds during your move. Whenever you switch,
/// subtract the distance already moved from the new speed": with a Speed of
/// 30 and a Fly Speed of 60, walk 10 and 20 more are left walking, 50 flying.
#[test]
fn each_speed_has_what_the_others_have_not_moved() {
    let mut game = orla_game(1, "pool");
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
    stand(&mut game, brannoc, 6, 4);
    start(&mut game, brannoc, "flying");
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    assert_eq!(number(&game, brannoc, "MOVE_LEFT"), 60);
    assert!(labels(&game, brannoc, "walk").contains(&"Move (30 feet left)".to_string()));
    assert!(labels(&game, brannoc, "fly_along").contains(&"Fly (60 feet left)".to_string()));
    // Fly 2 cells (10 feet): 50 left in the pool, 20 walking, 50 flying
    accepted(walk(&mut game, brannoc, "fly_along", &[(7, 4), (8, 4)]));
    assert_eq!(number(&game, brannoc, "MOVE_LEFT"), 50);
    assert!(labels(&game, brannoc, "walk").contains(&"Move (20 feet left)".to_string()));
    assert!(labels(&game, brannoc, "fly_along").contains(&"Fly (50 feet left)".to_string()));
    // Walking 15 more leaves 5 walking, and 35 flying
    accepted(walk(
        &mut game,
        brannoc,
        "walk",
        &[(9, 4), (10, 4), (11, 4)],
    ));
    assert_eq!(number(&game, brannoc, "MOVE_LEFT"), 35);
    assert!(labels(&game, brannoc, "walk").contains(&"Move (5 feet left)".to_string()));
    assert!(labels(&game, brannoc, "fly_along").contains(&"Fly (35 feet left)".to_string()));
    // A creature with no special speed moves as it did
    assert!(labels(&game, goblin, "walk")[0].starts_with("Move ("));
    assert_eq!(
        number(&game, goblin, "TOP_SPEED"),
        number(&game, goblin, "SPEED")
    );
}

/// A flyer is not stopped by the foe it flies over, a cell above it, and a
/// walker is.
#[test]
fn a_flyer_goes_over_a_foe_and_a_walker_is_stopped() {
    let mut game = orla_game(1, "over");
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, goblin, 8, 4);
    start(&mut game, brannoc, "flying");
    set_level(&mut game, brannoc, "HEIGHT", 10);
    // Along the row of the goblin, past it
    accepted(walk(
        &mut game,
        brannoc,
        "fly_along",
        &[(7, 4), (8, 4), (9, 4)],
    ));
    assert_eq!(
        game.world().position(brannoc),
        Some(Point::whole(9, 4).unwrap())
    );
    // Down to the ground, it is in the way of the goblin it came over
    set_level(&mut game, brannoc, "HEIGHT", 0);
    accepted(walk(&mut game, brannoc, "walk", &[(8, 4)]));
    assert_eq!(
        game.world().position(brannoc),
        Some(Point::whole(9, 4).unwrap()),
        "blocked"
    );
}

/// Draconic Flight (SRD 5.2.1): a Bonus Action, "a Fly Speed equal to your
/// Speed", once until a Long Rest; no Hover, so it falls when the wings go.
#[test]
fn draconic_wings_give_a_fly_speed_equal_to_speed_and_no_hover() {
    let mut game = orla_game(1, "wings");
    let drax = id(&game, "drax");
    assert!(labels(&game, drax, "draconic_flight").len() == 1);
    let given = offer(&game, drax, "draconic_flight", "Draconic Flight");
    accepted(take(&mut game, drax, "draconic_flight", given));
    assert!(has(&game, drax, "draconic_wings"));
    assert_eq!(
        number(&game, drax, "FLY_SPEED"),
        number(&game, drax, "SPEED")
    );
    assert_eq!(number(&game, drax, "HOVER"), 0);
    assert!(
        labels(&game, drax, "draconic_flight").is_empty(),
        "once a day, and the wings are out"
    );
    rise(&mut game, drax, 20);
    // Retracted, aloft: it falls
    let given = offer(&game, drax, "retract_wings", "Retract the wings");
    accepted(take(&mut game, drax, "retract_wings", given));
    assert_eq!(number(&game, drax, "HEIGHT"), 0);
    assert!(has(&game, drax, "prone"));
}

/// Fly cast in a fight raises the movement the target has left by what its
/// Fly Speed adds to the most it can go, and it goes down again with the spell.
#[test]
fn fly_cast_in_a_fight_adds_to_the_movement_left_and_takes_it_away_again() {
    let mut game = orla_game(1, "mid");
    let (orla, brannoc, goblin) = (
        id(&game, "orla"),
        id(&game, "brannoc"),
        id(&game, "goblin_1"),
    );
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, orla, 6, 3);
    accepted(
        game.set_encounter(true, Some(vec![orla, brannoc, goblin]))
            .unwrap(),
    );
    // On to Orla's turn
    for _ in 0..3 {
        match game.turn_of().first() {
            Some(whose) if *whose == orla => break,
            Some(whose) => accepted(game.end_turn(Some(*whose), Answerer::Gm).unwrap()),
            None => accepted(game.approve_time_sure().unwrap()),
        }
    }
    set_level(&mut game, brannoc, "MOVE_LEFT", 20);
    cast(&mut game, orla, "fly", "Fly", brannoc);
    assert_eq!(
        number(&game, brannoc, "MOVE_LEFT"),
        50,
        "20 left, and 30 more for the Fly Speed"
    );
    assert_eq!(number(&game, brannoc, "TOP_SPEED"), 60);
    set_level(&mut game, orla, "SLOT_SPELL_LEFT", 1);
    set_level(&mut game, orla, "ACTIONS", 1);
    cast(&mut game, orla, "spider_climb", "Spider Climb", orla);
    assert!(!has(&game, brannoc, "flying"));
    assert_eq!(
        number(&game, brannoc, "MOVE_LEFT"),
        30,
        "no more than its Speed"
    );
}

/// A monster's Fly and Climb Speed and Hover come from its stat block
/// (SRD 5.2.1, its "Speed" line), in `monsters.csv`: the rows which fly,
/// climb and hover are the SRD's, but for the five which are no row there
/// (a spell's summons and two magic items'), a Swarm of Insects' "Climb or
/// Fly 20 ft. (GM's choice)", which has both, and a Werebear's Climb, which is
/// "bear form only", which the row cannot say.
#[test]
fn the_monster_rows_give_the_srds_fly_and_climb_speeds_and_hover() {
    let rows = csv_table("monsters/monsters.csv");
    assert_eq!(rows.len(), 328);
    let column = |name: &str| rows.iter().filter(|r| r[name] != "0").count();
    assert_eq!(column("FLY_BASE"), 107);
    assert_eq!(column("CLIMB_BASE"), 51);
    assert_eq!(column("HOVER"), 16);
    let row = |id: &str| rows.iter().find(|r| r["id"] == id).expect(id);
    assert_eq!(row("giant_eagle")["FLY_BASE"], "80");
    assert_eq!(row("giant_eagle")["HOVER"], "0");
    assert_eq!(row("wraith")["FLY_BASE"], "60");
    assert_eq!(row("wraith")["HOVER"], "1");
    assert_eq!(row("giant_spider")["CLIMB_BASE"], "30");
    assert_eq!(row("young_copper_dragon")["FLY_BASE"], "80");
    assert_eq!(row("young_copper_dragon")["CLIMB_BASE"], "40");
    assert_eq!(row("storm_giant")["FLY_BASE"], "25");
    assert_eq!(row("storm_giant")["HOVER"], "1");
    assert_eq!(row("swarm_of_insects")["FLY_BASE"], "20");
    assert_eq!(row("swarm_of_insects")["CLIMB_BASE"], "20");
    assert_eq!(row("werebear")["CLIMB_BASE"], "0");
    assert_eq!(row("wolf")["FLY_BASE"], "0");
}

/// A monster's own Fly Speed plays as a character's does: it is offered to
/// rise and to fly, by its Fly Speed, and a Giant Eagle (Speed 10, Fly 80)
/// moves farther in the air.
#[test]
fn a_flying_monster_rises_and_flies_by_its_fly_speed() {
    let mut game = orla_game(1, "eagle");
    let eagle = bring(&mut game, "giant_eagle", 6, 4);
    assert_eq!(number(&game, eagle, "SPEED"), 10);
    assert_eq!(number(&game, eagle, "FLY_SPEED"), 80);
    assert_eq!(number(&game, eagle, "TOP_SPEED"), 80);
    assert_eq!(number(&game, eagle, "HEIGHT"), 0);
    rise(&mut game, eagle, 30);
    assert_eq!(number(&game, eagle, "HEIGHT"), 30);
    assert_eq!(labels(&game, eagle, "fly_along"), ["Fly"]);
    let there = walk(&mut game, eagle, "fly_along", &[(7, 4), (8, 4)]);
    accepted(there);
    assert_eq!(number(&game, eagle, "HEIGHT"), 30);
}

/// A monster with a Climb Speed climbs (Giant Spider: Climb 30 ft.).
#[test]
fn a_climbing_monster_is_offered_to_climb() {
    let mut game = orla_game(1, "spider");
    let spider = bring(&mut game, "giant_spider", 6, 4);
    assert_eq!(number(&game, spider, "CLIMB_SPEED"), 30);
    assert_eq!(labels(&game, spider, "climb"), ["Climb"]);
    rise(&mut game, spider, 10);
    assert_eq!(number(&game, spider, "HEIGHT"), 10);
}

/// "You fall if you have the Incapacitated or Prone condition ... You can
/// stay aloft in those circumstances if you can hover": a Giant Eagle, which
/// cannot, falls when it is knocked Prone; a Wraith, which hovers, does not;
/// a Giant Spider, which climbs, does not either.
#[test]
fn a_monster_knocked_prone_falls_unless_it_hovers() {
    let mut game = orla_game(1, "monster_fall");
    let eagle = bring(&mut game, "giant_eagle", 6, 4);
    let wraith = bring(&mut game, "wraith", 7, 4);
    let spider = bring(&mut game, "giant_spider", 8, 4);
    rise(&mut game, eagle, 30);
    rise(&mut game, wraith, 30);
    rise(&mut game, spider, 10);
    let hp = number(&game, eagle, "HP");
    // A creature may drop prone as it likes (a rule which fires on an
    // action, as the GM's own edit is taken as it is, and sets none off)
    for who in [eagle, wraith, spider] {
        let given = offer(&game, who, "drop_prone", "Drop prone");
        accepted(take(&mut game, who, "drop_prone", given));
    }
    assert_eq!(number(&game, eagle, "HEIGHT"), 0);
    assert!(number(&game, eagle, "HP") < hp, "3d6 from 30 feet");
    assert_eq!(number(&game, wraith, "HOVER"), 1);
    assert_eq!(number(&game, wraith, "HEIGHT"), 30);
    assert_eq!(number(&game, spider, "HEIGHT"), 10);
}

/// One which is Prone on the ground, and cannot hover, is not offered to fly
/// or to rise, as it would only fall.
#[test]
fn a_prone_flyer_on_the_ground_is_not_offered_to_rise() {
    let mut game = orla_game(1, "prone_ground");
    let eagle = bring(&mut game, "giant_eagle", 6, 4);
    let wraith = bring(&mut game, "wraith", 7, 4);
    for who in [eagle, wraith] {
        assert!(!labels(&game, who, "change_height").is_empty());
        let given = offer(&game, who, "drop_prone", "Drop prone");
        accepted(take(&mut game, who, "drop_prone", given));
    }
    assert!(labels(&game, eagle, "change_height").is_empty());
    assert!(labels(&game, eagle, "fly_along").is_empty());
    // A Wraith hovers, Prone or not
    assert!(!labels(&game, wraith, "change_height").is_empty());
}

/// The Swim and Burrow Speeds of SRD 5.2.1's stat blocks, each as its "Speed"
/// line gives it, 0 for none: every block with either.
const SWIM_AND_BURROW: [(&str, i64, i64); 80] = [
    ("aboleth", 40, 0),
    ("adult_black_dragon", 40, 0),
    ("adult_blue_dragon", 0, 30),
    ("adult_brass_dragon", 0, 30),
    ("adult_bronze_dragon", 40, 0),
    ("adult_gold_dragon", 40, 0),
    ("adult_green_dragon", 40, 0),
    ("adult_white_dragon", 40, 30),
    ("ancient_black_dragon", 40, 0),
    ("ancient_blue_dragon", 0, 40),
    ("ancient_brass_dragon", 0, 40),
    ("ancient_bronze_dragon", 40, 0),
    ("ancient_gold_dragon", 40, 0),
    ("ancient_green_dragon", 40, 0),
    ("ancient_white_dragon", 40, 40),
    ("ankheg", 0, 10),
    ("archelon", 80, 0),
    ("badger", 0, 5),
    ("black_bear", 30, 0),
    ("black_dragon_wyrmling", 30, 0),
    ("blue_dragon_wyrmling", 0, 15),
    ("brass_dragon_wyrmling", 0, 15),
    ("bronze_dragon_wyrmling", 30, 0),
    ("bulette", 0, 40),
    ("chuul", 30, 0),
    ("constrictor_snake", 30, 0),
    ("crab", 20, 0),
    ("crocodile", 30, 0),
    ("dragon_turtle", 50, 0),
    ("earth_elemental", 0, 30),
    ("flying_snake", 30, 0),
    ("frog", 20, 0),
    ("giant_badger", 0, 10),
    ("giant_constrictor_snake", 30, 0),
    ("giant_crab", 30, 0),
    ("giant_crocodile", 50, 0),
    ("giant_frog", 30, 0),
    ("giant_octopus", 60, 0),
    ("giant_seahorse", 40, 0),
    ("giant_shark", 60, 0),
    ("giant_toad", 30, 0),
    ("giant_venomous_snake", 40, 0),
    ("gibbering_mouther", 20, 0),
    ("gold_dragon_wyrmling", 30, 0),
    ("green_dragon_wyrmling", 30, 0),
    ("green_hag", 30, 0),
    ("guardian_naga", 40, 0),
    ("hippopotamus", 30, 0),
    ("hunter_shark", 40, 0),
    ("hydra", 40, 0),
    ("killer_whale", 60, 0),
    ("kraken", 120, 0),
    ("merfolk_skirmisher", 40, 0),
    ("merrow", 40, 0),
    ("octopus", 30, 0),
    ("piranha", 40, 0),
    ("plesiosaurus", 40, 0),
    ("polar_bear", 40, 0),
    ("purple_worm", 0, 50),
    ("reef_shark", 30, 0),
    ("remorhaz", 0, 30),
    ("sahuagin_warrior", 40, 0),
    ("sea_hag", 40, 0),
    ("seahorse", 20, 0),
    ("shambling_mound", 20, 0),
    ("storm_giant", 50, 0),
    ("swarm_of_piranhas", 40, 0),
    ("swarm_of_venomous_snakes", 30, 0),
    ("tarrasque", 0, 40),
    ("venomous_snake", 30, 0),
    ("water_elemental", 90, 0),
    ("white_dragon_wyrmling", 30, 15),
    ("xorn", 0, 20),
    ("young_black_dragon", 40, 0),
    ("young_blue_dragon", 0, 20),
    ("young_brass_dragon", 0, 20),
    ("young_bronze_dragon", 40, 0),
    ("young_gold_dragon", 40, 0),
    ("young_green_dragon", 40, 0),
    ("young_white_dragon", 40, 20),
];

/// A monster's Swim and Burrow Speeds are its stat block's, and a row whose
/// block has neither gives none.
#[test]
fn the_monster_rows_give_the_srds_swim_and_burrow_speeds() {
    let feet = |cell: Option<&String>| -> i64 {
        cell.filter(|c| !c.is_empty())
            .map_or(0, |c| c.parse().unwrap())
    };
    let given: std::collections::BTreeSet<_> = csv_table("monsters/monsters.csv")
        .into_iter()
        .map(|r| {
            (
                r["id"].clone(),
                feet(r.get("SWIM_BASE")),
                feet(r.get("BURROW_BASE")),
            )
        })
        .filter(|(_, swim, burrow)| *swim > 0 || *burrow > 0)
        .collect();
    let printed = SWIM_AND_BURROW
        .iter()
        .map(|(id, swim, burrow)| (id.to_string(), *swim, *burrow))
        .collect();
    assert_eq!(given, printed);
}

/// The GM sees them on the stat block, beside its Speed: a Giant Shark's
/// "Speed 5 ft., Swim 60 ft.". A wolf's says nothing of either. They follow
/// its Speed, as its other speeds do, and so are 0 while it is Restrained.
#[test]
fn a_stat_block_shows_its_swim_and_burrow_speeds() {
    for (monster, swim, burrow) in [
        ("giant_shark", 60, 0),
        ("giant_badger", 0, 10),
        ("purple_worm", 0, 50),
        ("wolf", 0, 0),
    ] {
        let mut game = orla_game(1, "speeds");
        let beast = bring(&mut game, monster, 7, 4);
        let sheet = |game: &Game<MemoryStorage>| {
            format!(
                "{:?}",
                game.sheet_for(
                    "stat_block",
                    beast,
                    None,
                    charming_rpg_engine::Viewer::gm(None)
                )
                .unwrap()
            )
        };
        for (attribute, label, feet) in [
            ("SWIM_SPEED", "Swim Speed", swim),
            ("BURROW_SPEED", "Burrow Speed", burrow),
        ] {
            assert_eq!(number(&game, beast, attribute), feet, "{monster}");
            let shown = sheet(&game);
            let after = shown.split_once(&format!("label: \"{label}\""));
            assert_eq!(after.is_some(), feet > 0, "{monster}: {label}");
            if let Some((_, after)) = after {
                let value: String = after.chars().take(120).collect();
                assert!(
                    value.contains(&format!("{feet} feet")),
                    "{monster}: {value}"
                );
            }
        }
        start(&mut game, beast, "restrained");
        assert_eq!(number(&game, beast, "SWIM_SPEED"), 0);
        assert_eq!(number(&game, beast, "BURROW_SPEED"), 0);
    }
}

/// A Swim Speed is no speed over the ground: a Giant Shark there goes as far as
/// its Speed, 5 feet, with no water by it to swim in.
#[test]
fn a_swim_speed_is_no_movement_over_the_ground() {
    let mut game = orla_game(1, "ashore");
    let (shark, goblin) = (bring(&mut game, "giant_shark", 7, 4), id(&game, "goblin_1"));
    accepted(game.set_encounter(true, Some(vec![shark, goblin])).unwrap());
    assert_eq!(labels(&game, shark, "walk"), ["Move (5 feet left)"]);
    assert!(labels(&game, shark, "swim").is_empty());
}

/// The crypt with deep water from wall to wall, columns 2 to 7 of it, and a
/// part of that which is rough too, rows 8 and 9.
fn flooded(name: &str) -> Game<MemoryStorage> {
    let water = (
        "  base      = \"flagstone\"\n",
        "  base      = \"flagstone\"\n\n  terrain \"deep_water\" {\n    cells = [rect(point(2, 0), point(7, 9))]\n  }\n  terrain \"difficult\" {\n    cells = [rect(point(2, 8), point(7, 9))]\n  }\n",
    );
    let defs = crypt_defs_with("", water, name);
    Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap()
}

/// Cells in a row, from one column to another.
fn along(row: i64, from: i64, to: i64) -> Vec<(i64, i64)> {
    (from..=to).map(|x| (x, row)).collect()
}

/// Swimming (SRD 5.2.1): "While you're swimming, each foot of movement costs 1
/// extra foot (2 extra feet in Difficult Terrain). You ignore this extra cost
/// if you have a Swim Speed and use it to swim." Of two with a Speed of 30, one
/// with a Swim Speed crosses 30 feet of deep water, and one without is out of
/// movement half way.
#[test]
fn a_swim_speed_crosses_deep_water_and_a_speed_goes_half_as_far() {
    let mut game = flooded("swim");
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
    stand(&mut game, goblin, 12, 2);
    stand(&mut game, brannoc, 1, 2);
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    assert_eq!(number(&game, brannoc, "SPEED"), 30);
    assert!(labels(&game, brannoc, "swim").is_empty(), "no Swim Speed");
    let far = walk(&mut game, brannoc, "walk", &along(2, 2, 5));
    assert!(matches!(far, Outcome::Rejected { .. }), "{far:?}");
    accepted(walk(&mut game, brannoc, "walk", &along(2, 2, 4)));
    assert_eq!(number(&game, brannoc, "MOVE_LEFT"), 0);

    // A ranger's Roving: a Swim Speed equal to its Speed
    let mut game = flooded("swim");
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
    take_class(&mut game, brannoc, "ranger", 5);
    set_level(&mut game, brannoc, "RANGER_LEVEL", 6);
    stand(&mut game, goblin, 12, 2);
    stand(&mut game, brannoc, 1, 2);
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    let speed = number(&game, brannoc, "SWIM_SPEED");
    assert_eq!(speed, number(&game, brannoc, "SPEED"));
    let left = |feet: i64| vec![format!("Swim ({feet} feet left)")];
    assert_eq!(labels(&game, brannoc, "swim"), left(speed));
    accepted(walk(&mut game, brannoc, "swim", &along(2, 2, 7)));
    assert_eq!(number(&game, brannoc, "MOVE_LEFT"), speed - 30);
}

/// A turn's movement is enough for the whole of a Swim Speed, though the Speed
/// is less: a Reef Shark (Speed 5, Swim 30) goes the length of the water.
#[test]
fn a_shark_swims_farther_than_its_speed_in_one_move() {
    let mut game = flooded("shark");
    let (shark, goblin) = (bring(&mut game, "reef_shark", 2, 2), id(&game, "goblin_1"));
    stand(&mut game, goblin, 12, 2);
    accepted(game.set_encounter(true, Some(vec![shark, goblin])).unwrap());
    accepted(walk(&mut game, shark, "swim", &along(2, 3, 7)));
    assert_eq!(labels(&game, shark, "swim"), ["Swim (5 feet left)"]);
    // All of its Speed is spent, so it cannot walk out as well
    assert!(labels(&game, shark, "walk").is_empty());
}

/// A Swim Speed is counted against the others, as each is, goes no farther
/// than the water, and pays for Difficult Terrain: a Crocodile (Speed 20, Swim
/// 30). Knocked Prone it only crawls, and what Dashes in the water does it by
/// its Swim Speed.
#[test]
fn a_crocodile_swims_by_its_swim_speed_and_leaves_the_water_by_its_speed() {
    let mut game = flooded("crocodile");
    let (crocodile, goblin) = (bring(&mut game, "crocodile", 3, 2), id(&game, "goblin_1"));
    stand(&mut game, goblin, 12, 2);
    accepted(
        game.set_encounter(true, Some(vec![crocodile, goblin]))
            .unwrap(),
    );
    assert_eq!(labels(&game, crocodile, "swim"), ["Swim (30 feet left)"]);
    assert_eq!(labels(&game, crocodile, "walk"), ["Move (20 feet left)"]);
    // Not onto the bank, two cells past the water's edge
    let ashore = walk(&mut game, crocodile, "swim", &along(2, 4, 9));
    assert!(matches!(ashore, Outcome::Rejected { .. }), "{ashore:?}");
    // 15 feet by water leaves 15 swimming and 5 walking
    accepted(walk(&mut game, crocodile, "swim", &along(2, 4, 6)));
    assert_eq!(labels(&game, crocodile, "swim"), ["Swim (15 feet left)"]);
    assert_eq!(labels(&game, crocodile, "walk"), ["Move (5 feet left)"]);
    // A Dash in the water adds the Swim Speed
    let dash = offer(&game, crocodile, "dash", "Dash");
    accepted(take(&mut game, crocodile, "dash", dash));
    assert_eq!(labels(&game, crocodile, "swim"), ["Swim (45 feet left)"]);

    // Rough water costs a swimmer 1 extra foot, and another without the speed
    stand(&mut game, crocodile, 2, 8);
    accepted(walk(&mut game, crocodile, "swim", &along(8, 3, 4)));
    assert_eq!(labels(&game, crocodile, "swim"), ["Swim (25 feet left)"]);
    accepted(walk(&mut game, crocodile, "walk", &along(8, 5, 5)));
    assert_eq!(labels(&game, crocodile, "swim"), ["Swim (10 feet left)"]);

    start(&mut game, crocodile, "prone");
    assert!(labels(&game, crocodile, "swim").is_empty());
}

/// Roving (SRD 5.2.1, Ranger): "You also have a Climb Speed and a Swim Speed
/// equal to your Speed."
#[test]
fn roving_gives_a_climb_speed_and_a_swim_speed() {
    let mut game = orla_game(1, "roving");
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, brannoc, "ranger", 5);
    assert_eq!(number(&game, brannoc, "CLIMB_SPEED"), 0);
    assert_eq!(number(&game, brannoc, "SWIM_SPEED"), 0);
    set_level(&mut game, brannoc, "RANGER_LEVEL", 6);
    let speed = number(&game, brannoc, "SPEED");
    assert!(speed > 0);
    assert_eq!(number(&game, brannoc, "CLIMB_SPEED"), speed);
    assert_eq!(number(&game, brannoc, "SWIM_SPEED"), speed);
    assert_eq!(number(&game, brannoc, "BURROW_SPEED"), 0);
}

/// A druid in a beast's shape has the beast's Swim Speed (SRD 5.2.1, Wild
/// Shape: "your game statistics are replaced by the Beast's stat block").
#[test]
fn a_druid_in_a_crocodiles_shape_has_its_swim_speed() {
    let mut game = orla_game(1, "crocodile");
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "druid", 4);
    assert_eq!(number(&game, tamsin, "SWIM_SPEED"), 0);
    let shape = offer(&game, tamsin, "wild_shape", "Wild Shape into Crocodile");
    accepted(take(&mut game, tamsin, "wild_shape", shape));
    pass_time(&mut game);
    assert_eq!(number(&game, tamsin, "SPEED"), 20);
    assert_eq!(number(&game, tamsin, "SWIM_SPEED"), 30);
}
