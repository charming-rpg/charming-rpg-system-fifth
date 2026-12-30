//! Creatures of more than one square (SRD 5.2.1, Creature Size).

use super::*;

/// "Large 10 by 10 feet, 4 squares (2 by 2)": an ogre at the crypt's (5, 3)
/// covers (5, 3) to (6, 4), so one who stands next to any of its squares is
/// within its reach of 5 feet, and one a square further off is not.
#[test]
fn a_large_creature_reaches_from_each_of_its_squares() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let ogre = bring(&mut game, "ogre", 5, 3);
    let reached = |game: &mut Game<MemoryStorage>, x: i64, y: i64| {
        stand(game, brannoc, x, y);
        labels(game, brannoc, "attack")
            .iter()
            .any(|l| l.contains("ogre"))
    };
    for (x, y) in [(4, 2), (4, 5), (7, 3), (7, 5), (6, 5)] {
        assert!(reached(&mut game, x, y), "beside it at {x}, {y}");
    }
    for (x, y) in [(3, 3), (8, 4), (5, 6)] {
        assert!(!reached(&mut game, x, y), "apart from it at {x}, {y}");
    }
    assert_eq!(number(&game, ogre, "HP"), number(&game, ogre, "HP_MAX"));
}

/// Each size's squares, on a side: how far from its position, its north-west
/// square, one may stand to the east and still be beside it.
#[test]
fn each_size_covers_its_squares() {
    for (monster, wide) in [
        ("rat", 1),
        ("wolf", 1),
        ("ogre", 2),
        ("adult_red_dragon", 3),
        ("ancient_red_dragon", 4),
    ] {
        let mut game = crypt(1);
        let brannoc = id(&game, "brannoc");
        bring(&mut game, monster, 2, 3);
        let beside: Vec<i64> = (3..=8)
            .filter(|x| {
                stand(&mut game, brannoc, *x, 3);
                labels(&game, brannoc, "attack")
                    .iter()
                    .any(|l| l.contains(monster))
            })
            .collect();
        assert_eq!(beside.last(), Some(&(2 + wide)), "{monster}: {beside:?}");
    }
}

/// A Cone or a Line starts at the face of the space it is aimed from, and not
/// at the corner which is the creature's position: it covers as much of the
/// open crypt to the south-east as to the north-west.
#[test]
fn a_big_creatures_cones_and_lines_start_at_its_own_edge() {
    for (monster, action) in [
        ("winter_wolf", "winter_wolf_cold_breath"),
        ("young_brass_dragon", "young_brass_dragon_fire_breath"),
    ] {
        let mut game = crypt(1);
        let beast = bring(&mut game, monster, 7, 4);
        let covered = |x: i64, y: i64| {
            let option = game
                .actions_for(beast)
                .into_iter()
                .find(|o| o.action == action)
                .unwrap_or_else(|| panic!("no {action}"));
            let at = Point::whole(x, y).unwrap();
            let area = game
                .area_for(beast, action, at, Viewer::gm(Some(beast)), &option.inputs)
                .unwrap()
                .unwrap();
            assert_eq!(area.refused, None);
            area.cells.len()
        };
        // It covers (7, 4) to (8, 5)
        assert_eq!(covered(9, 4), covered(6, 4), "{monster}, east and west");
        assert_eq!(covered(7, 6), covered(7, 3), "{monster}, south and north");
        assert_eq!(covered(9, 6), covered(6, 3), "{monster}, by its corners");
    }
}

/// So a winter wolf's 15-foot Cone catches one three squares from its flank,
/// and none a square beyond.
#[test]
fn a_big_creatures_cone_is_as_long_from_its_flank() {
    for (x, caught) in [(11, true), (12, false)] {
        let mut game = crypt(1);
        let brannoc = id(&game, "brannoc");
        // It covers (7, 4) to (8, 5)
        let wolf = bring(&mut game, "winter_wolf", 7, 4);
        stand(&mut game, brannoc, x, 4);
        let action = "winter_wolf_cold_breath";
        let mut given = offer(&game, wolf, action, "Cold Breath");
        let area = Input::Area {
            area: Point::whole(9, 4).unwrap(),
            shape: None,
            version: None,
        };
        given.insert("area".to_string(), area);
        accepted(take(&mut game, wolf, action, given));
        let saved = game
            .event_log()
            .iter()
            .any(|l| l.starts_with("Brannoc") && l.contains(" against 12"));
        assert_eq!(saved, caught, "at {x}");
    }
}

/// A druid's space is its form's while it has it: one square, a bear's two by
/// two, and one again.
#[test]
fn a_wild_shapes_space_is_its_forms() {
    let mut game = crypt(1);
    let (tamsin, goblin) = (id(&game, "tamsin"), id(&game, "goblin_1"));
    stand(&mut game, tamsin, 5, 3);
    stand(&mut game, goblin, 7, 3);
    let beside = |game: &Game<MemoryStorage>| {
        labels(game, goblin, "attack")
            .iter()
            .any(|l| l.contains("Tamsin"))
    };
    assert!(!beside(&game));
    take_class(&mut game, tamsin, "druid", 8);
    set_level(&mut game, tamsin, "LEVEL", 8);
    let bear = offer(&game, tamsin, "wild_shape", "Wild Shape into Brown Bear");
    accepted(take(&mut game, tamsin, "wild_shape", bear));
    pass_time(&mut game);
    assert!(beside(&game), "as a bear, she fills the square between");
    let leave = offer(&game, tamsin, "leave_wild_shape", "Leave Wild Shape");
    accepted(take(&mut game, tamsin, "leave_wild_shape", leave));
    pass_time(&mut game);
    assert!(!beside(&game), "she is a square again");
}

/// A push goes straight back from the square one stands beside, and not from
/// the corner which is a big creature's position: a fire giant, Huge, from
/// (3, 3) to (5, 5), drives one at (6, 5) 15 feet due east.
#[test]
fn a_big_creature_pushes_straight_back_from_its_own_edge() {
    let (game, _) = monster_hits(
        "fire_giant",
        "fire_giant_hammer_throw",
        "Hammer Throw Brannoc",
        "brannoc",
        |g, _, who| {
            stand(g, who, 6, 5);
            set_level(g, who, "TEMP_HP", 500);
        },
    );
    let brannoc = id(&game, "brannoc");
    assert_eq!(game.world().position(brannoc), Point::whole(9, 5));
}
