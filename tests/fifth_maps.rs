//! Fifth on the map (SRD 5.2.1): zones, hazards and walls a spell leaves,
//! cast by a row of spell_places.csv, spell_hazards.csv or
//! spell_hazard_walls.csv, or by an action of their own, and moving (see
//! Zones in docs/dsl/maps.md).

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;
use fifth::*;

/// Mira, a wizard who knows these spells, in a seat of her own, in a copy
/// of the crypt.
const SUMMONER: &str = r#"
entity "mira" {
  type         = character
  name         = "Mira"
  location     = crypt
  at           = point(4, 3)
  INT_BASE     = 16
  LEVEL        = 11
  WIZARD_LEVEL = 11
  SLOTS        = [4, 3, 3, 3, 2, 1, 0, 0, 0]
  abilities    = [black_tentacles, grease, guardian_of_faith, gust_of_wind, ice_storm, silence, stinking_cloud, wall_of_thorns, web]
}
"#;

/// The crypt with Mira in it, written once: the tests run at the same time,
/// and one must not read the file while another writes it.
fn mira_dir() -> &'static PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fifth_crypt_hazards");
        std::fs::create_dir_all(&dir).unwrap();
        let scenario =
            std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
        let seats = (
            "players            = [brannoc, wren, ilse, tamsin, novice]",
            "players            = [brannoc, wren, ilse, tamsin, novice, mira]",
        );
        assert!(scenario.contains(seats.0));
        let scenario = scenario.replacen(seats.0, seats.1, 1);
        std::fs::write(dir.join("scenario.charmrpg"), scenario + SUMMONER).unwrap();
        dir
    })
}

fn mira_crypt(seed: u64) -> Game<MemoryStorage> {
    let defs = support::load_cached(&private("systems/fifth"), mira_dir());
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

/// Casts a spell: its option by label, each input chosen by the label of
/// its option, then a point on the map, and for a wall the point it ends.
fn cast(
    game: &mut Game<MemoryStorage>,
    who: EntityId,
    action: &str,
    label: &str,
    choices: &[&str],
    at: (i64, i64),
    then: Option<(i64, i64)>,
) {
    let option = game
        .actions_for(who)
        .into_iter()
        .find(|o| o.action == action && o.label.starts_with(label))
        .unwrap_or_else(|| panic!("no {action} {label}"));
    let mut inputs: Inputs = option.inputs;
    for choice in choices {
        let next = game
            .choosing(who, action, &inputs, Answerer::Player)
            .unwrap()
            .next
            .unwrap();
        let picked = next
            .options
            .iter()
            .find(|o| o.label == *choice)
            .unwrap_or_else(|| {
                panic!(
                    "no {choice} for {}: {:?}",
                    next.name,
                    next.options.iter().map(|o| &o.label).collect::<Vec<_>>()
                )
            });
        inputs.insert(next.name.clone(), picked.input.clone());
    }
    place(game, who, action, &mut inputs, at);
    if let Some(end) = then {
        place(game, who, action, &mut inputs, end);
    }
    accepted(
        game.submit_as(Some(who), action, &inputs, Answerer::Player)
            .unwrap(),
    );
}

/// The next input, which is a point on the map.
fn place(
    game: &Game<MemoryStorage>,
    who: EntityId,
    action: &str,
    inputs: &mut Inputs,
    at: (i64, i64),
) {
    let there = game
        .choosing(who, action, inputs, Answerer::Player)
        .unwrap()
        .next
        .unwrap();
    inputs.insert(
        there.name,
        Input::Point {
            point: Point::whole(at.0, at.1).unwrap(),
            version: None,
        },
    );
}

fn fired(game: &Game<MemoryStorage>, name: &str) -> Vec<EntityId> {
    game.timeline()
        .unwrap()
        .iter()
        .filter(|e| matches!(&e.kind, EntryKind::ZoneFired { name: n, .. } if n == name))
        .filter_map(|e| e.target)
        .collect()
}

/// Mira with a gust of wind blowing from (1, 3) towards `at`, on a seed: the
/// caster stands in the first column, so the Line's 60 feet are on the map.
fn gusting(seed: u64, at: (i64, i64)) -> Game<MemoryStorage> {
    let mut game = mira_crypt(seed);
    let mira = id(&game, "mira");
    stand(&mut game, mira, 1, 3);
    cast(
        &mut game,
        mira,
        "cast_gust_of_wind",
        "Gust of Wind",
        &[],
        at,
        None,
    );
    game
}

fn gust_of(game: &Game<MemoryStorage>) -> EntityId {
    game.world()
        .things()
        .find(|e| e.definition.as_deref() == Some("gust_of_wind_area"))
        .map(|e| e.id)
        .expect("a gust of wind")
}

/// Gust of Wind (SRD 5.2.1): "A Line of strong wind 60 feet long and 10 feet
/// wide blasts from you in a direction you choose for the duration. Each
/// creature in the Line must succeed on a Strength saving throw or be pushed
/// 15 feet away from you in a direction following the Line." Aimed along the
/// row of the first goblin, it reaches that goblin and not the one two rows
/// down, nor its caster; a goblin which fails is 15 feet further from her.
#[test]
fn gust_of_wind_saves_and_pushes_those_in_its_line() {
    let mut pushed = false;
    for seed in 1..=30 {
        let game = gusting(seed, (7, 3));
        let (first, second) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
        let mira = id(&game, "mira");
        let reached = fired(&game, "hazard.appearing_and_ending");
        assert!(reached.contains(&first), "{reached:?}");
        assert!(!reached.contains(&second), "{reached:?}");
        assert!(!reached.contains(&mira), "{reached:?}");
        let at = game.world().position(first).unwrap();
        if at == Point::whole(10, 3).unwrap() {
            pushed = true;
        } else {
            assert_eq!(at, Point::whole(7, 3).unwrap(), "seed {seed}");
        }
        assert_eq!(
            game.world().position(second).unwrap(),
            Point::whole(7, 6).unwrap()
        );
    }
    assert!(pushed, "no goblin failed in 30 seeds");
}

/// "Any creature in the Line must spend 2 feet of movement for every 1 foot
/// it moves when moving closer to you." A goblin in the Line pays 10 feet for
/// a step towards the caster and 5 for one away from her.
#[test]
fn gust_of_wind_costs_double_to_move_towards_the_caster() {
    let mut game = gusting(1, (7, 3));
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 9, 3);
    accepted(game.set_encounter(true, Some(vec![goblin])).unwrap());
    let walk = |game: &mut Game<MemoryStorage>, x: i64| {
        game.edit(
            Edit::Set {
                entity: goblin,
                attribute: "MOVE_LEFT".into(),
                value: Value::whole(30),
            },
            None,
        )
        .unwrap();
        let route = Input::Path {
            path: vec![Point::whole(x, 3).unwrap()],
            version: None,
        };
        accepted(
            game.submit_as(
                Some(goblin),
                "walk",
                &Inputs::from([("route".to_string(), route)]),
                Answerer::Gm,
            )
            .unwrap(),
        );
        game.attribute(goblin, "MOVE_LEFT").unwrap()
    };
    assert_eq!(walk(&mut game, 8), Value::whole(20), "towards her");
    assert_eq!(walk(&mut game, 9), Value::whole(25), "away from her");
}

/// "As a Bonus Action on your later turns, you can change the direction in
/// which the Line blasts from you." Not on the turn it was cast; on the next,
/// the Line follows the point chosen, and a goblin in it as it ends its turn
/// makes the save.
#[test]
fn gust_of_wind_is_turned_by_a_bonus_action_on_a_later_turn() {
    let mut game = gusting(1, (7, 3));
    let mira = id(&game, "mira");
    assert!(
        !labels(&game, mira, "turn_gust_of_wind").contains(&"Turn the gust of wind".to_string()),
        "turned on the turn it was cast"
    );
    game.advance_time(1).unwrap();
    let mut turn = offer(&game, mira, "turn_gust_of_wind", "Turn the gust of wind");
    turn.insert(
        "towards".to_string(),
        Input::Point {
            point: Point::whole(1, 9).unwrap(),
            version: None,
        },
    );
    accepted(take(&mut game, mira, "turn_gust_of_wind", turn));
    let gust = gust_of(&game);
    // 60 feet is 12 cells, straight down the column
    assert_eq!(game.attribute(gust, "AIM_X").unwrap(), Value::whole(0));
    assert_eq!(game.attribute(gust, "AIM_Y").unwrap(), Value::whole(12));
}

/// Black Tentacles: a 20-foot square beside the goblins, whom it reaches as
/// it appears; it is Difficult Terrain.
#[test]
fn black_tentacles_seize_who_is_there_as_they_appear() {
    let mut game = mira_crypt(1);
    let mira = id(&game, "mira");
    let (first, second) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
    cast(
        &mut game,
        mira,
        "cast_black_tentacles",
        "Black Tentacles",
        &[],
        (7, 4),
        None,
    );
    let seized = fired(&game, "hazard.as_it_comes");
    assert!(
        seized.contains(&first) && seized.contains(&second),
        "{seized:?}"
    );
    assert!(!seized.contains(&mira));
}

/// A goblin which walks into the area of Mira's spell, from seed 1, until it
/// holds one fast: the game, Mira and the goblin.
fn held_by(action: &str, label: &str) -> (Game<MemoryStorage>, EntityId, EntityId) {
    for seed in 1..=40 {
        let mut game = mira_crypt(seed);
        let (mira, goblin) = (id(&game, "mira"), id(&game, "goblin_1"));
        let other = id(&game, "goblin_2");
        stand(&mut game, other, 1, 8);
        // Enough to outlive the tentacles
        set_level(&mut game, goblin, "HP_MAX", 500);
        set_level(&mut game, goblin, "HP", 500);
        stand(&mut game, goblin, 10, 3);
        cast(&mut game, mira, action, label, &[], (7, 4), None);
        walk_to(&mut game, goblin, (9, 3));
        if has(&game, goblin, "restrained") {
            return (game, mira, goblin);
        }
    }
    panic!("{label} never held the goblin");
}

/// What restrains by Web or Black Tentacles (SRD 5.2.1) ends with the spell:
/// "while in the webs or until it breaks free", and "until the spell ends".
/// Only the webs let go of one who is out of them.
#[test]
fn webs_and_tentacles_hold_no_longer_than_they_last() {
    for (action, label, outside) in [
        ("cast_web", "Web", false),
        ("cast_black_tentacles", "Black Tentacles", true),
    ] {
        let (mut game, mira, goblin) = held_by(action, label);
        let stop = offer(&game, mira, "end_sustain", "Stop Concentrating");
        accepted(take(&mut game, mira, "end_sustain", stop));
        assert!(!has(&game, goblin, "restrained"), "{label} has ended");
        assert!(!has(&game, goblin, "hazard_held"), "{label} has ended");

        let (mut game, _, goblin) = held_by(action, label);
        stand(&mut game, goblin, 1, 3);
        game.advance_time(1).unwrap();
        assert_eq!(has(&game, goblin, "restrained"), outside, "out of {label}");
    }
}

/// "A creature Restrained by the webs can take an action to make a Strength
/// (Athletics) check against your spell save DC" (SRD 5.2.1, Web), and so for
/// Black Tentacles: a success frees it, and a failure does not.
#[test]
fn a_creature_breaks_free_of_webs_and_tentacles_by_athletics() {
    for (action, label) in [
        ("cast_web", "Web"),
        ("cast_black_tentacles", "Black Tentacles"),
    ] {
        let (mut game, mira, goblin) = held_by(action, label);
        // Her spell save DC, which the spell shows as it is cast
        let cast_label = labels(&game, mira, action).remove(0);
        let dc = cast_label.split("(DC ").nth(1).unwrap();
        let dc: i64 = dc.split(')').next().unwrap().parse().unwrap();
        let words = format!("Break free of {label} (Athletics, DC {dc})");
        let mut freed = false;
        for _ in 0..60 {
            set_level(&mut game, goblin, "ACTIONS", 1);
            let pull = offer(&game, goblin, "break_from_area", &words);
            accepted(
                game.submit_as(Some(goblin), "break_from_area", &pull, Answerer::Gm)
                    .unwrap(),
            );
            let said = game.event_log();
            let said = said.iter().rfind(|l| l.contains("strains against"));
            let said = said.unwrap();
            assert!(said.contains(&format!("against {dc}.")), "{said}");
            freed = said.ends_with("It gives way.");
            assert_eq!(has(&game, goblin, "restrained"), !freed, "{said}");
            if freed {
                break;
            }
        }
        assert!(freed, "{label}: never free");
        assert!(labels(&game, goblin, "break_from_area").is_empty());
    }
}

/// A step by the walk action, as the GM answers for it, onto a point on
/// the map: into a hazard, which it then reaches as one who enters.
fn walk_to(game: &mut Game<MemoryStorage>, who: EntityId, to: (i64, i64)) {
    let route = Input::Path {
        path: vec![Point::whole(to.0, to.1).unwrap()],
        version: None,
    };
    accepted(
        game.submit_as(
            Some(who),
            "walk",
            &Inputs::from([("route".to_string(), route)]),
            Answerer::Gm,
        )
        .unwrap(),
    );
}

/// Guardian of Faith (SRD 5.2.1): "Any enemy that moves to a space within 10
/// feet of the guardian for the first time on a turn ... makes a Dexterity
/// saving throw". A goblin which comes near it saves, and Brannoc, who is
/// Mira's ally, does not. Grease, which says "creature", reaches both.
#[test]
fn guardian_of_faith_reaches_its_casters_enemies_and_not_her_allies() {
    let mut game = mira_crypt(1);
    let mira = id(&game, "mira");
    let (goblin, brannoc) = (id(&game, "goblin_1"), id(&game, "brannoc"));
    cast(
        &mut game,
        mira,
        "cast_guardian_of_faith",
        "Guardian of Faith",
        &[],
        (8, 4),
        None,
    );
    stand(&mut game, goblin, 8, 7);
    stand(&mut game, brannoc, 5, 4);
    walk_to(&mut game, goblin, (8, 6));
    walk_to(&mut game, brannoc, (6, 4));
    let near = fired(&game, "hazard.entering_or_starting");
    assert!(near.contains(&goblin), "{near:?}");
    assert!(!near.contains(&brannoc), "{near:?}");
    assert!(!near.contains(&mira), "{near:?}");
}

/// "The guardian vanishes when it has dealt a total of 60 damage" (SRD 5.2.1):
/// a goblin with Hit Points to spare comes near it turn after turn, 20 damage
/// on a failed save and 10 on a success, until it has taken 60, or 70 where the
/// last blow goes past it. Against one Immune to Radiant damage it stays.
#[test]
fn a_guardian_of_faith_vanishes_when_it_has_dealt_sixty_damage() {
    let guardians = |game: &Game<MemoryStorage>| {
        let things = game.world().things();
        things
            .filter(|e| e.definition.as_deref() == Some("guardian_of_faith_area"))
            .count()
    };
    for immune in [false, true] {
        let mut game = mira_crypt(1);
        let (mira, goblin) = (id(&game, "mira"), id(&game, "goblin_1"));
        let other = id(&game, "goblin_2");
        stand(&mut game, other, 1, 8);
        stand(&mut game, goblin, 8, 7);
        set_level(&mut game, goblin, "HP_MAX", 500);
        set_level(&mut game, goblin, "HP", 500);
        if immune {
            let set = Edit::Set {
                entity: goblin,
                attribute: "IMMUNE_BASE".into(),
                value: Value::List(vec![Value::String("radiant".into())]),
            };
            accepted(game.edit(set, None).unwrap());
        }
        let action = "cast_guardian_of_faith";
        cast(
            &mut game,
            mira,
            action,
            "Guardian of Faith",
            &[],
            (8, 4),
            None,
        );
        for _ in 0..8 {
            let lost = 500 - number(&game, goblin, "HP");
            assert_eq!(guardians(&game), usize::from(lost < 60), "{lost} dealt");
            stand(&mut game, goblin, 8, 7);
            game.advance_time(1).unwrap();
            walk_to(&mut game, goblin, (8, 6));
        }
        let lost = 500 - number(&game, goblin, "HP");
        if immune {
            assert_eq!((lost, guardians(&game)), (0, 1));
        } else {
            assert!(lost == 60 || lost == 70, "{lost}");
            let said = game.event_log();
            let gone = format!("Guardian of Faith has dealt {lost} damage, and vanishes.");
            assert!(said.contains(&gone), "{said:?}");
        }
    }
}

/// Stinking Cloud (SRD 5.2.1): a creature which fails as its turn starts there
/// has "the Poisoned condition until the end of the current turn", and "can't
/// take an action or a Bonus Action". It can still move. One which holds its
/// breath acts as ever, and so does a skeleton, Immune to being Poisoned.
#[test]
fn a_creature_sick_in_a_stinking_cloud_takes_no_action_that_turn() {
    let (mut sick, mut well) = (false, false);
    for (seed, immune) in (1..=40).map(|s| (s, false)).chain([(1, true), (2, true)]) {
        if sick && well && !immune {
            continue;
        }
        let mut game = mira_crypt(seed);
        let mira = id(&game, "mira");
        // A skeleton is Immune to being Poisoned
        let foe = if immune {
            bring(&mut game, "skeleton", 8, 5)
        } else {
            id(&game, "goblin_1")
        };
        stand(&mut game, foe, 8, 5);
        let action = "cast_stinking_cloud";
        cast(&mut game, mira, action, "Stinking Cloud", &[], (8, 4), None);
        accepted(game.set_encounter(true, Some(vec![mira, foe])).unwrap());
        for _ in 0..2 {
            if !game.turn_of().contains(&foe) {
                let whose = game.turn_of()[0];
                accepted(game.end_turn(Some(whose), Answerer::Gm).unwrap());
            }
        }
        assert!(game.turn_of().contains(&foe), "seed {seed}");
        let left = (
            number(&game, foe, "ACTIONS"),
            number(&game, foe, "BONUS_ACTIONS"),
        );
        assert!(number(&game, foe, "SPEED") > 0);
        if has(&game, foe, "poisoned") {
            assert!(!immune);
            assert_eq!(left, (0, 0), "seed {seed}");
            accepted(game.end_turn(Some(foe), Answerer::Gm).unwrap());
            assert!(!has(&game, foe, "poisoned"), "seed {seed}");
            sick = true;
        } else {
            assert_eq!(left, (1, 1), "seed {seed}");
            well = true;
        }
    }
    assert!(sick && well, "sick {sick}, well {well}");
}

/// A hazard which does not name enemies reaches Mira's ally as it does a
/// goblin: Grease's save, as one enters it.
#[test]
fn a_hazard_which_says_creature_reaches_the_casters_allies_too() {
    let mut game = mira_crypt(1);
    let mira = id(&game, "mira");
    let (goblin, brannoc) = (id(&game, "goblin_1"), id(&game, "brannoc"));
    stand(&mut game, goblin, 12, 10);
    stand(&mut game, brannoc, 12, 11);
    cast(&mut game, mira, "cast_grease", "Grease", &[], (9, 4), None);
    stand(&mut game, goblin, 9, 6);
    stand(&mut game, brannoc, 11, 4);
    walk_to(&mut game, goblin, (9, 5));
    walk_to(&mut game, brannoc, (10, 4));
    let slipped = fired(&game, "hazard.as_it_comes");
    assert!(
        slipped.contains(&goblin) && slipped.contains(&brannoc),
        "{slipped:?}"
    );
}

/// Grease lasts its minute with no concentration, so a spell which needs
/// concentration leaves it there.
#[test]
fn grease_needs_no_concentration() {
    let mut game = mira_crypt(1);
    let mira = id(&game, "mira");
    cast(&mut game, mira, "cast_grease", "Grease", &[], (7, 3), None);
    let grease = |g: &Game<MemoryStorage>| {
        g.world()
            .things()
            .any(|e| e.definition.as_deref() == Some("grease_area"))
    };
    assert!(grease(&game));
    game.advance_time(1).unwrap();
    cast(
        &mut game,
        mira,
        "cast_black_tentacles",
        "Black Tentacles",
        &[],
        (12, 6),
        None,
    );
    assert!(grease(&game));
}

/// Silence: those in it are deafened while they stay, and no longer once
/// it ends.
#[test]
fn silence_deafens_who_is_inside() {
    let mut game = mira_crypt(1);
    let mira = id(&game, "mira");
    let goblin = id(&game, "goblin_1");
    cast(
        &mut game,
        mira,
        "cast_silence",
        "Silence",
        &[],
        (8, 3),
        None,
    );
    assert!(has(&game, goblin, "deafened"));
    let stop = game
        .actions_for(mira)
        .into_iter()
        .find(|o| o.label.starts_with("Stop Concentrating: Silence"))
        .unwrap();
    accepted(
        game.submit_as(Some(mira), &stop.action, &stop.inputs, Answerer::Player)
            .unwrap(),
    );
    assert!(!has(&game, goblin, "deafened"));
}

/// Wall of Thorns: a barrier along its line, which the goblins beside it
/// meet as it appears.
#[test]
fn a_wall_of_thorns_runs_along_its_line_and_tears_who_is_beside_it() {
    let mut game = mira_crypt(1);
    let mira = id(&game, "mira");
    let (first, second) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
    cast(
        &mut game,
        mira,
        "cast_wall_of_thorns",
        "Wall of Thorns",
        &[],
        (8, 1),
        Some((8, 8)),
    );
    let torn = fired(&game, "hazard.as_it_comes");
    assert!(torn.contains(&first) && torn.contains(&second), "{torn:?}");
    let crypt_map = id(&game, "crypt");
    let wall = game
        .world()
        .things()
        .find(|e| e.definition.as_deref() == Some("wall_of_thorns_wall"))
        .map(|e| e.id)
        .unwrap();
    assert!(game.world().maps[&crypt_map].barriers.contains_key(&wall));
}

/// Wall of Thorns (SRD 5.2.1) deals Piercing damage "when the wall appears",
/// and Slashing to one which enters it or ends its turn there. A goblin which
/// walks through spends 15 feet more than over open ground, as "for every 1
/// foot ... 4 feet" of a wall 5 feet thick comes to, and is cut once.
#[test]
fn a_wall_of_thorns_pierces_as_it_appears_and_slashes_after() {
    let mut game = mira_crypt(1);
    let (mira, near) = (id(&game, "mira"), id(&game, "goblin_1"));
    let walker = id(&game, "goblin_2");
    for each in [near, walker] {
        set_level(&mut game, each, "HP_MAX", 500);
        set_level(&mut game, each, "HP", 500);
    }
    stand(&mut game, near, 8, 2);
    stand(&mut game, walker, 10, 5);
    let action = "cast_wall_of_thorns";
    let ends = ((8, 1), Some((8, 8)));
    cast(
        &mut game,
        mira,
        action,
        "Wall of Thorns",
        &[],
        ends.0,
        ends.1,
    );
    let kinds = |game: &Game<MemoryStorage>| -> Vec<String> {
        game.timeline()
            .unwrap()
            .iter()
            .filter_map(|e| match &e.kind {
                EntryKind::Event { event, args, .. } if event == "spell_save" => {
                    Some(args.join(", "))
                }
                _ => None,
            })
            .map(|p| {
                let has = |k: &str| p.contains(k);
                assert!(has("piercing") != has("slashing"), "{p}");
                let kind = if has("piercing") {
                    "piercing"
                } else {
                    "slashing"
                };
                kind.to_string()
            })
            .collect()
    };
    let first = kinds(&game);
    assert!(
        !first.is_empty() && first.iter().all(|k| k == "piercing"),
        "{first:?}"
    );
    let (had, seen) = (number(&game, near, "HP"), first.len());
    accepted(game.set_encounter(true, Some(vec![near, walker])).unwrap());
    // The one beside it ends its turn there
    while !game.turn_of().contains(&near) {
        let whose = game.turn_of()[0];
        accepted(game.end_turn(Some(whose), Answerer::Gm).unwrap());
    }
    accepted(game.end_turn(Some(near), Answerer::Gm).unwrap());
    let after = kinds(&game);
    assert!(after.len() > seen && number(&game, near, "HP") < had);
    assert!(after[seen..].iter().all(|k| k == "slashing"), "{after:?}");
    // The other walks through to the far side, 20 feet over open ground
    set_level(&mut game, walker, "MOVE_LEFT", 40);
    let seen = after.len();
    for x in [9, 8, 7, 6] {
        walk_to(&mut game, walker, (x, 5));
    }
    assert_eq!(40 - number(&game, walker, "MOVE_LEFT"), 20 + 15);
    let through = kinds(&game);
    assert!(through[seen..] == ["slashing"], "once a turn: {through:?}");
}

/// Moonbeam (SRD 5.2.1) leaves a beam on the map: a goblin in it saves as
/// it appears, one it is moved onto saves too, and it goes when Fern's
/// concentration does (see Zones in docs/dsl/maps.md).
#[test]
fn moonbeam_burns_who_it_reaches_until_concentration_ends() {
    let defs = crypt_defs_with(DRUID, SEAT_FERN, "druid");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let fern = id(&game, "fern");
    let (first, second) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
    let mut cast = offer(&game, fern, "cast_moonbeam", "Moonbeam");
    cast.insert(
        "there".to_string(),
        Input::Point {
            point: Point::whole(7, 3).unwrap(),
            version: None,
        },
    );
    accepted(take(&mut game, fern, "cast_moonbeam", cast));
    let burnt = |g: &Game<MemoryStorage>| -> Vec<EntityId> {
        g.timeline().unwrap()
            .iter()
            .filter(|e| matches!(&e.kind, EntryKind::ZoneFired { name, .. } if name == "moonbeam_light.burn"))
            .filter_map(|e| e.target)
            .collect()
    };
    assert_eq!(burnt(&game), [first]);
    let saves = |g: &Game<MemoryStorage>| {
        g.timeline()
            .unwrap()
            .iter()
            .filter(|e| matches!(&e.kind, EntryKind::RuleRun { rule, .. } if rule == "spell_save"))
            .count()
    };
    assert_eq!(saves(&game), 1);

    // Moved onto the other goblin, who stood still.
    let mut to = offer(&game, fern, "move_moonbeam", "Move the moonbeam");
    to.insert(
        "to".to_string(),
        Input::Point {
            point: Point::whole(7, 6).unwrap(),
            version: None,
        },
    );
    game.advance_time(1).unwrap();
    accepted(take(&mut game, fern, "move_moonbeam", to));
    assert_eq!(burnt(&game), [first, second]);

    // Fern stops concentrating, and the beam goes.
    let beams = |g: &Game<MemoryStorage>| {
        g.world()
            .things()
            .filter(|e| e.definition.as_deref() == Some("moonbeam_beam"))
            .count()
    };
    assert_eq!(beams(&game), 1);
    let stop = offer(&game, fern, "end_sustain", "Stop Concentrating: Moonbeam");
    accepted(take(&mut game, fern, "end_sustain", stop));
    assert_eq!(beams(&game), 0);
}

/// Moving around Other Creatures (SRD 5.2.1): "you can pass through the space of
/// ... a creature that has the Incapacitated condition, a Tiny creature, or a
/// creature that is two sizes larger or smaller than you", and no other foe's;
/// a halfling through that of one "a size larger" (Halfling Nimbleness). Nobody
/// stops there.
#[test]
fn a_creature_moves_through_a_foe_two_sizes_off_tiny_or_incapacitated() {
    // Where a walk of two cells through a foe one cell off ends
    let through = |foe: &str, nimble: bool, status: Option<&str>, steps: i64| {
        let walker = format!(
            r#"
entity "walker" {{
  type      = character
  name      = "Walker"
  location  = crypt
  at        = point(2, 7)
  abilities = [{}]
}}
"#,
            if nimble { "halfling_nimbleness" } else { "" }
        );
        let seat = (
            "players            = [brannoc,",
            "players            = [walker, brannoc,",
        );
        let defs = crypt_defs_with(&walker, seat, "walker");
        let mut game =
            Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1)
                .unwrap();
        let walker = id(&game, "walker");
        for other in ["goblin_1", "goblin_2"] {
            let other = id(&game, other);
            stand(&mut game, other, 12, 8);
        }
        let foe = bring(&mut game, foe, 3, 7);
        if let Some(status) = status {
            start(&mut game, foe, status);
        }
        let path = (3..3 + steps).map(|x| Point::whole(x, 7).unwrap());
        let path = Input::Path {
            path: path.collect(),
            version: None,
        };
        let given = Inputs::from([("route".to_string(), path)]);
        let _ = take(&mut game, walker, "walk", given);
        game.world().position(walker).unwrap() == Point::whole(2 + steps, 7).unwrap()
    };
    // The walker is Medium: a goblin is Small, an ogre Large, a rat Tiny
    assert!(!through("goblin_warrior", false, None, 2));
    assert!(through("goblin_warrior", false, Some("incapacitated"), 2));
    assert!(through("rat", false, None, 2));
    assert!(!through("ogre", false, None, 3));
    assert!(through("ogre", true, None, 3), "nimble");
    assert!(!through("goblin_warrior", true, None, 2), "it is smaller");
    assert!(through("hill_giant", false, None, 4), "Huge, two sizes up");
    assert!(
        !through("rat", false, None, 1),
        "and stops in no such space"
    );
}

/// Spike Growth (SRD 5.2.1) makes the ground difficult and sharp: a goblin
/// taking a step into it pays 10 feet for 5, and takes 2d4 piercing.
#[test]
fn spike_growth_hurts_each_step_and_is_difficult_ground() {
    let defs = crypt_defs_with(DRUID, SEAT_FERN, "spikes");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let fern = id(&game, "fern");
    let goblin = id(&game, "goblin_1");
    let mut cast = offer(&game, fern, "cast_spike_growth", "Spike Growth");
    cast.insert(
        "there".to_string(),
        Input::Point {
            point: Point::whole(10, 3).unwrap(),
            version: None,
        },
    );
    accepted(take(&mut game, fern, "cast_spike_growth", cast));
    // In a fight, where a walk is paid for by the foot: out of one it is not
    accepted(game.set_encounter(true, Some(vec![goblin])).unwrap());
    game.edit(
        Edit::Set {
            entity: goblin,
            attribute: "MOVE_LEFT".into(),
            value: Value::whole(30),
        },
        None,
    )
    .unwrap();
    let route = Input::Path {
        path: vec![Point::whole(8, 3).unwrap()],
        version: None,
    };
    let walked = game
        .submit_as(
            Some(goblin),
            "walk",
            &Inputs::from([("route".to_string(), route)]),
            Answerer::Gm,
        )
        .unwrap();
    accepted(walked);
    assert_eq!(
        game.attribute(goblin, "MOVE_LEFT").unwrap(),
        Value::whole(20)
    );
    let spiked = game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::ZoneFired { name, .. } if name == "spike_growth_ground.spikes")
            && e.target == Some(goblin)
    });
    assert!(spiked);
}

/// Wall of Fire (SRD 5.2.1) runs between two points: the goblins in it save
/// as it appears ("each creature in its area"), it is a barrier on the map while Pyra concentrates,
/// and it goes, line and all, when she stops (see Zones in docs/dsl/maps.md).
#[test]
fn wall_of_fire_runs_along_its_line_and_flares_on_those_in_it() {
    let defs = crypt_defs_with(WALLER, SEAT_PYRA, "waller");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let pyra = id(&game, "pyra");
    let (first, second) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
    let point = |x, y| Input::Point {
        point: Point::whole(x, y).unwrap(),
        version: None,
    };
    let mut cast = offer(&game, pyra, "cast_wall_of_fire", "Wall of Fire");
    cast.insert("from".to_string(), point(7, 1));
    cast.insert("to".to_string(), point(7, 8));
    cast.insert(
        "side".to_string(),
        Input::List(vec![Input::of(&Value::whole(1))]),
    );
    accepted(take(&mut game, pyra, "cast_wall_of_fire", cast));
    let flared: Vec<EntityId> = game
        .timeline().unwrap()
        .iter()
        .filter(|e| matches!(&e.kind, EntryKind::ZoneFired { name, .. } if name == "wall_of_fire_wall.flare"))
        .filter_map(|e| e.target)
        .collect();
    assert_eq!(flared, [first, second]);
    let crypt = id(&game, "crypt");
    let wall = game
        .world()
        .things()
        .find(|e| e.definition.as_deref() == Some("wall_of_fire_wall"))
        .map(|e| e.id)
        .unwrap();
    assert!(game.world().maps[&crypt].barriers.contains_key(&wall));

    let stop = offer(
        &game,
        pyra,
        "end_sustain",
        "Stop Concentrating: Wall of Fire",
    );
    accepted(take(&mut game, pyra, "end_sustain", stop));
    assert!(game.world().entity(wall).is_none());
    assert!(!game.world().maps[&crypt].barriers.contains_key(&wall));
}

/// "One side of the wall, selected by you when you cast this spell, deals 5d8
/// Fire damage to each creature that ends its turn within 10 feet of that side
/// or inside the wall. A creature takes the same damage when it enters the wall
/// for the first time on a turn ... The other side of the wall deals no damage"
/// (SRD 5.2.1). A wall down the map from (8, 1), with each side burning in turn.
#[test]
fn a_wall_of_fire_burns_on_the_side_its_caster_chose() {
    let defs = crypt_defs_with(WALLER, SEAT_PYRA, "waller");
    for (side, name) in [(1, "West"), (-1, "East")] {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            1,
        )
        .unwrap();
        let pyra = id(&game, "pyra");
        let (west, east) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
        for (each, x) in [(west, 6), (east, 10)] {
            stand(&mut game, each, x, 5);
            set_level(&mut game, each, "HP_MAX", 900);
            set_level(&mut game, each, "HP", 900);
        }
        let point = |x, y| Input::Point {
            point: Point::whole(x, y).unwrap(),
            version: None,
        };
        let action = "cast_wall_of_fire";
        let mut cast = offer(&game, pyra, action, "Wall of Fire");
        cast.insert("from".to_string(), point(8, 1));
        cast.insert("to".to_string(), point(8, 8));
        let sides = game
            .choosing(pyra, action, &cast, Answerer::Player)
            .unwrap()
            .next
            .unwrap();
        let chosen = Input::of(&Value::whole(side));
        let option = sides.options.iter().find(|o| o.label == name).unwrap();
        assert_eq!(format!("{:?}", option.input), format!("{chosen:?}"));
        cast.insert("side".to_string(), Input::List(vec![chosen]));
        accepted(take(&mut game, pyra, action, cast));

        let hp = |game: &Game<MemoryStorage>, who| number(game, who, "HP");
        assert_eq!((hp(&game, west), hp(&game, east)), (900, 900), "{name}");
        accepted(game.set_encounter(true, Some(vec![west, east])).unwrap());
        let burning = if name == "West" { west } else { east };
        let next = |game: &mut Game<MemoryStorage>| match game.turn_of().first() {
            Some(whose) => accepted(game.end_turn(Some(*whose), Answerer::Gm).unwrap()),
            None => accepted(game.approve_time_sure().unwrap()),
        };
        for _ in 0..2 {
            next(&mut game);
        }
        for each in [west, east] {
            assert_eq!(hp(&game, each) < 900, each == burning, "{name}");
        }
        // The one on the safe side steps up to the wall, and into it, and on
        // through: burned once, as it enters
        let safe = if burning == west { east } else { west };
        while !game.turn_of().contains(&safe) {
            next(&mut game);
        }
        let way = if safe == east { [9, 8, 7] } else { [7, 8, 9] };
        set_level(&mut game, safe, "MOVE_LEFT", 30);
        walk_to(&mut game, safe, (way[0], 5));
        assert_eq!(hp(&game, safe), 900, "{name}");
        walk_to(&mut game, safe, (way[1], 5));
        let burned = hp(&game, safe);
        assert!(burned < 900, "{name}");
        walk_to(&mut game, safe, (way[2], 5));
        assert_eq!(hp(&game, safe), burned, "{name}");
    }
}

/// Wall of Fire (SRD 5.2.1) is "up to 60 feet long": its end is a point
/// within 60 feet of its start, so the map lights only those cells once the
/// start is chosen, and an end beyond them is refused, saying why (see
/// Inputs from a client in docs/dsl/actions.md).
#[test]
fn a_walls_end_is_lit_and_judged_from_its_start() {
    let defs = crypt_defs_with(WALLER, SEAT_PYRA, "waller");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let pyra = id(&game, "pyra");
    let at = |x, y| Point::whole(x, y).unwrap();
    let point = |x, y| Input::Point {
        point: at(x, y),
        version: None,
    };
    let cast = offer(&game, pyra, "cast_wall_of_fire", "Wall of Fire");
    let lit = |given: &Inputs| -> Vec<Point> {
        game.choices(pyra, "cast_wall_of_fire", Viewer::gm(Some(pyra)), given)
            .unwrap()
            .unwrap()
    };
    // Its start can be anywhere within 120 feet, so 65 feet off is lit
    assert!(lit(&cast).contains(&at(13, 0)));
    let mut started = cast;
    started.insert("from".to_string(), point(0, 0));
    let ends = lit(&started);
    assert!(
        ends.contains(&at(12, 0)) && !ends.contains(&at(13, 0)),
        "{ends:?}"
    );
    // Taken, an end too far is refused, and one in reach is cast
    let mut far = started.clone();
    far.insert("to".to_string(), point(13, 0));
    far.insert(
        "side".to_string(),
        Input::List(vec![Input::of(&Value::whole(1))]),
    );
    let said = match take(&mut game, pyra, "cast_wall_of_fire", far) {
        Outcome::Rejected { reason } => reason,
        other => panic!("{other:?}"),
    };
    assert!(said.contains("further than 60"), "{said}");
    let mut near = started;
    near.insert("to".to_string(), point(12, 0));
    near.insert(
        "side".to_string(),
        Input::List(vec![Input::of(&Value::whole(1))]),
    );
    accepted(take(&mut game, pyra, "cast_wall_of_fire", near));
}

/// Spirit Guardians (SRD 5.2.1) is a zone around its caster: the goblins
/// within 15 feet save as it appears and are slowed while among the
/// spirits; the party is spared; and it all ends with concentration (see
/// Zones in docs/dsl/maps.md).
#[test]
fn spirit_guardians_smite_and_slow_foes_around_the_cleric() {
    let defs = crypt_defs_with(GUARDIAN, SEAT_OSWIN, "guardian");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let oswin = id(&game, "oswin");
    let (first, second) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
    let speed = |g: &Game<MemoryStorage>, who| g.attribute(who, "SPEED").unwrap();
    // Among the spirits, Speed is halved.
    let brannoc = id(&game, "brannoc");
    let walking = speed(&game, brannoc);
    start(&mut game, brannoc, "spirit_slowed");
    let Value::Number(halved) = speed(&game, brannoc) else {
        panic!()
    };
    let Value::Number(whole) = walking else {
        panic!()
    };
    assert_eq!(
        halved.checked_mul(charming_rpg_dsl::decimal::Decimal::from_int(2).unwrap()),
        Some(whole)
    );
    game.edit(
        Edit::EndStatus {
            entity: brannoc,
            status: "spirit_slowed".into(),
        },
        None,
    )
    .unwrap();
    let cast = offer(&game, oswin, "spirit_guardians", "Spirit Guardians");
    accepted(take(&mut game, oswin, "spirit_guardians", cast));
    let smitten: Vec<EntityId> = game
        .timeline().unwrap()
        .iter()
        .filter(|e| matches!(&e.kind, EntryKind::ZoneFired { name, .. } if name == "spirit_guardians.smite"))
        .filter_map(|e| e.target)
        .collect();
    assert!(
        smitten.contains(&first) && smitten.contains(&second),
        "{smitten:?}"
    );
    let party = ["brannoc", "wren", "ilse", "tamsin", "novice"].map(|k| id(&game, k));
    assert!(smitten.iter().all(|e| !party.contains(e) && *e != oswin));
    assert!(has(&game, first, "spirit_slowed"));

    let stop = offer(
        &game,
        oswin,
        "end_sustain",
        "Stop Concentrating: Spirit Guardians",
    );
    accepted(take(&mut game, oswin, "end_sustain", stop));
    assert!(!has(&game, first, "spirit_slowed"));
    assert!(!has(&game, second, "spirit_slowed"));
}

/// Shoving away moves the target a square further off.
#[test]
fn a_shove_pushes_a_square_away() {
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, brannoc, 6, 3);
        let given = unarmed(&game, brannoc, "Goblin", "Shove away");
        accepted(take(&mut game, brannoc, "unarmed_strike", given));
        let at = game.world().entity(goblin).unwrap().location.clone();
        let moved = format!("{at:?}");
        if moved.contains("x: Decimal(7000)") {
            continue; // it held
        }
        assert!(moved.contains("x: Decimal(8000)"), "{moved}");
        return;
    }
    panic!("no goblin was ever pushed");
}

/// Where something stands.
fn at(game: &Game<MemoryStorage>, who: EntityId) -> Point {
    game.world().position(who).unwrap()
}

fn cell(x: i64, y: i64) -> Point {
    Point::whole(x, y).unwrap()
}

/// How the last walk ended: its steps, and why it stopped, if it did.
fn walk_ended(game: &Game<MemoryStorage>) -> Option<(u64, Option<String>)> {
    game.timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::WalkEnded { steps, stopped } => Some((*steps, stopped.clone())),
            _ => None,
        })
}

/// Opportunity attacks taken, by whom.
fn opportunity_attacks(game: &Game<MemoryStorage>) -> Vec<Option<EntityId>> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Reaction {
                reaction,
                yes: true,
                ..
            } if reaction == "opportunity_attack" => Some(e.target),
            _ => None,
        })
        .collect()
}

/// A shove into another creature stops beside it: the goblin cannot stand
/// where the other goblin stands.
#[test]
fn a_shove_into_another_creature_stops_beside_it() {
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let (goblin, other) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
        stand(&mut game, brannoc, 6, 3);
        stand(&mut game, goblin, 7, 3);
        stand(&mut game, other, 8, 3);
        let given = unarmed(&game, brannoc, "Goblin", "Shove away");
        accepted(take(&mut game, brannoc, "unarmed_strike", given));
        let Some(ended) = walk_ended(&game) else {
            continue; // it held
        };
        assert_eq!(ended, (0, Some("blocked".to_string())));
        assert_eq!(at(&game, goblin), cell(7, 3));
        return;
    }
    panic!("no goblin was ever pushed");
}

/// Push (SRD 5.2.1 Weapon Mastery): a hit drives the goblin 10 feet straight
/// back, a step at a time, and another goblin behind it stops it.
#[test]
fn a_push_mastery_drives_a_goblin_back_until_something_stops_it() {
    for behind in [None, Some((9, 3))] {
        let pushed = (1..=30).find_map(|seed| {
            let mut game = crypt(seed);
            let brannoc = id(&game, "brannoc");
            let (goblin, other) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
            let mastery = id(&game, "brannoc_mastery_longsword");
            let push = Edit::Set {
                entity: mastery,
                attribute: "PROPERTY".into(),
                value: Value::String("Push".into()),
            };
            game.edit(push, None).unwrap();
            // Enough to live through the hit
            set_level(&mut game, goblin, "HP_MAX", 60);
            set_level(&mut game, goblin, "HP", 60);
            stand(&mut game, brannoc, 6, 3);
            stand(&mut game, goblin, 7, 3);
            match behind {
                Some((x, y)) => stand(&mut game, other, x, y),
                None => stand(&mut game, other, 7, 8),
            }
            let given = offer(&game, brannoc, "attack", "Attack Goblin");
            let given = Inputs::from([("target".to_string(), given["target"].clone())]);
            accepted(take(&mut game, brannoc, "attack", given));
            walk_ended(&game).map(|ended| (ended, at(&game, goblin)))
        });
        let (ended, there) = pushed.expect("Brannoc never hit");
        if behind.is_some() {
            assert_eq!(ended, (1, Some("blocked".to_string())));
            assert_eq!(there, cell(8, 3));
        } else {
            assert_eq!(ended, (2, None));
            assert_eq!(there, cell(9, 3));
        }
    }
}

/// Open Hand Technique's Push (SRD 5.2.1): a Strength save, or pushed 15
/// feet.
#[test]
fn open_hand_technique_pushes_15_feet() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let tamsin = id(&game, "tamsin");
        let goblin = id(&game, "goblin_1");
        take_class(&mut game, tamsin, "monk", 3);
        hold(&mut game, tamsin, "open_hand", "subclasses");
        set_level(&mut game, goblin, "HP_MAX", 60);
        set_level(&mut game, goblin, "HP", 60);
        stand(&mut game, tamsin, 6, 3);
        stand(&mut game, goblin, 7, 3);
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
        let push = next.options.iter().find(|o| o.label == "Push").unwrap();
        flurry.insert("technique".into(), Input::List(vec![push.input.clone()]));
        accepted(take(&mut game, tamsin, "flurry_of_blows", flurry));
        let Some(ended) = walk_ended(&game) else {
            continue; // a miss, or it held
        };
        assert_eq!(ended, (3, None));
        assert_eq!(at(&game, goblin), cell(10, 3));
        return;
    }
    panic!("the goblin was never pushed");
}

/// Turn Undead (SRD 5.2.1): a turned zombie takes the Dash on its turn, as
/// far from the cleric as it can go, and those beside it may strike as it
/// leaves.
#[test]
fn a_turned_zombie_flees_and_provokes_as_it_goes() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        automatic(&mut game);
        let tamsin = id(&game, "tamsin");
        let brannoc = id(&game, "brannoc");
        let zombie = id(&game, "zombie");
        set_level(&mut game, tamsin, "CLERIC_LEVEL", 2);
        stand(&mut game, zombie, 6, 3);
        stand(&mut game, tamsin, 5, 3);
        stand(&mut game, brannoc, 6, 4);
        let mut turn = offer(&game, tamsin, "turn_undead", "Turn Undead");
        turn.insert(
            "undead".to_string(),
            Input::List(vec![Input::Entity(zombie)]),
        );
        accepted(take(&mut game, tamsin, "turn_undead", turn));
        if !has(&game, zombie, "turned") {
            continue; // it saved
        }
        accepted(
            game.set_encounter(true, Some(vec![tamsin, zombie]))
                .unwrap(),
        );
        // The zombie's turn comes, and Brannoc is asked as it leaves his reach
        for _ in 0..2 {
            if game.prompt().is_some() {
                break;
            }
            let whose = game.turn_of()[0];
            game.end_turn(Some(whose), Answerer::Gm).unwrap();
        }
        assert!(game.prompt().is_some(), "no opportunity attack offered");
        // Brannoc and Tamsin, each beside it, may strike as it leaves
        while game.prompt().is_some() {
            game.answer(true, Answerer::Player).unwrap();
        }
        let struck = opportunity_attacks(&game);
        assert!(
            struck.contains(&Some(brannoc)) && struck.contains(&Some(tamsin)),
            "{struck:?}"
        );
        let gone = at(&game, zombie);
        let start = cell(6, 3);
        assert_ne!(gone, start, "it did not move");
        // Further from Tamsin than it was, by at most twice its Speed
        let away = |p: Point| {
            (p.x.to_int().unwrap() - 5)
                .abs()
                .max((p.y.to_int().unwrap() - 3).abs())
        };
        assert!(away(gone) > away(start), "{gone:?}");
        return;
    }
    panic!("the zombie always saved");
}

/// Move costs no part of the turn out of a fight, so the game keeps it in sight, as the list
/// would fold it under Other (see `in_sight` in docs/dsl/actions.md).
#[test]
fn move_is_kept_in_sight_where_it_costs_no_part_of_the_turn() {
    let game = crypt(1);
    let wren = id(&game, "wren");
    let walk = game
        .actions_for(wren)
        .into_iter()
        .find(|o| o.action == "walk")
        .expect("Wren has Move");
    assert!(walk.in_sight, "{walk:?}");
}

/// Withdraw (SRD 5.2.1 Cunning Strike): after a Sneak Attack, Wren may
/// move half her Speed, and the goblin she leaves takes no opportunity
/// attack.
#[test]
fn withdraw_moves_half_the_speed_without_provoking() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        set_level(&mut game, wren, "ROGUE_LEVEL", 5);
        set_level(&mut game, goblin, "HP_MAX", 60);
        set_level(&mut game, goblin, "HP", 60);
        stand(&mut game, goblin, 7, 3);
        stand(&mut game, wren, 6, 3);
        stand(&mut game, brannoc, 8, 3);
        let withdraw = offer(&game, wren, "cunning_strike", "Cunning Strike: Withdraw");
        accepted(take(&mut game, wren, "cunning_strike", withdraw));
        let given = game
            .actions_for(wren)
            .into_iter()
            .find(|o| o.action == "attack" && o.inputs["target"] == Input::Entity(goblin))
            .unwrap()
            .inputs;
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, wren, "attack", given);
        if !has(&game, wren, "withdrawing") {
            continue; // a miss
        }
        assert!(
            labels(&game, wren, "withdraw")
                .iter()
                .any(|l| l.starts_with("Withdraw ("))
        );
        let route = Input::Path {
            path: vec![cell(5, 3), cell(4, 3)],
            version: None,
        };
        let given = Inputs::from([("route".to_string(), route)]);
        accepted(take(&mut game, wren, "withdraw", given));
        assert_eq!(at(&game, wren), cell(4, 3));
        assert!(opportunity_attacks(&game).is_empty());
        assert!(!has(&game, wren, "withdrawing"));
        return;
    }
    panic!("Wren never hit");
}

/// Instinctive Pounce (SRD 5.2.1, Barbarian 7th level): entering a Rage
/// gives a move of half the Speed, offered until it is taken.
#[test]
fn instinctive_pounce_moves_with_the_rage() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, brannoc, "barbarian", 7);
    let mail = id(&game, "brannoc_mail");
    game.edit(Edit::Remove { entity: mail }, None).unwrap();
    stand(&mut game, brannoc, 3, 5);
    let rage = offer(&game, brannoc, "rage", "Rage");
    accepted(take(&mut game, brannoc, "rage", rage));
    assert!(has(&game, brannoc, "pouncing"));
    let route = Input::Path {
        path: vec![cell(4, 5), cell(5, 5)],
        version: None,
    };
    let given = Inputs::from([("route".to_string(), route)]);
    accepted(take(&mut game, brannoc, "pounce", given));
    assert_eq!(at(&game, brannoc), cell(5, 5));
    assert!(!has(&game, brannoc, "pouncing"));
    assert!(labels(&game, brannoc, "pounce").is_empty());
}

/// Ice Storm (SRD 5.2.1): each creature in a 20-foot circle saves, taking
/// 2d10 bludgeoning and 4d6 cold, half on a success: one roll of two types,
/// each creature taking both as one hit (see A roll's parts in docs/dsl/rolls.md).
#[test]
fn ice_storm_deals_two_types_as_one_hit() {
    let mut game = mira_crypt(3);
    let mira = id(&game, "mira");
    let mut given = game
        .actions_for(mira)
        .into_iter()
        .find(|o| o.action == "cast_ice_storm" && o.label.starts_with("Ice Storm (DC"))
        .unwrap()
        .inputs;
    given.insert(
        "area".to_string(),
        Input::Area {
            area: Point::whole(9, 4).unwrap(),
            shape: None,
            version: None,
        },
    );
    accepted(
        game.submit_as(Some(mira), "cast_ice_storm", &given, Answerer::Player)
            .unwrap(),
    );
    let roll = game
        .timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "damage") => {
                Some(record.clone())
            }
            _ => None,
        })
        .unwrap();
    let dice: Vec<(&str, &[String])> = roll
        .parts
        .iter()
        .map(|p| (p.dice.as_str(), p.tags.as_slice()))
        .collect();
    assert_eq!(dice[0], ("2d10", &["bludgeoning".to_string()][..]));
    assert_eq!(dice[2], ("4d6", &["cold".to_string()][..]));
    // The goblins, the skeleton and the zombie, each one hit of both types
    let hits: Vec<String> = game
        .timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Event { event, args, .. } if event == "damaged" => Some(args.join(" ")),
            _ => None,
        })
        .collect();
    assert_eq!(hits.len(), 4, "{hits:?}");
    for h in &hits {
        assert!(
            h.contains("roll_tag.bludgeoning") && h.contains("roll_tag.cold"),
            "{h}"
        );
    }
}
