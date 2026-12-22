//! The road from Millford across the fens.

use super::*;

/// The Greywater Fens, the region round the hollow: the GM brings the party
/// onto it at Millford, which they know of, and not the hollow, which they
/// find by travelling; they go into Millford and come out on its hex, and
/// the hollow's site leads to the fen.
#[test]
fn the_party_sets_out_from_millford_across_the_greywater_fens() {
    let mut game = temple();
    let (greywater, millford, fen) = (
        game.by_key("greywater").unwrap(),
        game.by_key("millford").unwrap(),
        game.by_key("fen").unwrap(),
    );
    let brannoc = game.by_key("brannoc").unwrap();
    accepted(
        game.edit(
            Edit::Bring {
                map: greywater,
                leave_out: Vec::new(),
            },
            None,
        )
        .unwrap(),
    );
    assert_eq!(map_of(&game, brannoc), greywater);
    let seen = game
        .map_for(
            greywater,
            charming_rpg_engine::Viewer::player(Some(brannoc)),
        )
        .unwrap()
        .unwrap();
    let names: Vec<&str> = seen.sites.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["millford"]);
    assert_eq!(seen.sites[0].label, "Millford");
    // Travel, not Move, on a region
    assert_eq!(labels(&game, brannoc, "travel"), ["Travel (normal)"]);
    assert!(labels(&game, brannoc, "walk").is_empty());
    // Brought together onto Millford's hex, as a hex is miles across
    let at = game.world().position(brannoc).unwrap();
    for who in ["wren", "ilse", "tamsin"] {
        let id = game.by_key(who).unwrap();
        assert_eq!(game.world().position(id), Some(at), "{who}");
    }
    // Into Millford, all four, and out onto its hex
    let went = game
        .go_in(greywater, "millford", Some(brannoc), Answerer::Player)
        .unwrap();
    accepted(went);
    let tamsin = game.by_key("tamsin").unwrap();
    assert_eq!(map_of(&game, brannoc), millford);
    assert_eq!(map_of(&game, tamsin), millford);
    assert_ne!(
        game.world().position(tamsin),
        game.world().position(brannoc),
        "one to a square in Millford"
    );
    accepted(game.come_out(brannoc, Answerer::Player).unwrap());
    assert_eq!(map_of(&game, brannoc), greywater);
    assert_eq!(game.world().position(brannoc), Some(at));
    // The hollow's site leads to the fen
    let gm = game
        .map_for(greywater, charming_rpg_engine::Viewer::gm(None))
        .unwrap()
        .unwrap();
    let hollow = gm.sites.iter().find(|s| s.name == "hollow").unwrap();
    assert_eq!(hollow.to, Some(fen));
    assert_eq!(hollow.known, Some(false));
}

/// The road from Millford runs through the forest, each hex beside the
/// last, so a fast pace holds there, 4 miles an hour, where the forest
/// alone allows a normal one (SRD 5.2.1, Travel Terrain, Good Roads).
#[test]
fn the_greywater_road_keeps_a_fast_pace_through_the_forest() {
    let mut game = temple();
    let greywater = game.by_key("greywater").unwrap();
    let brannoc = game.by_key("brannoc").unwrap();
    let place = Edit::Place {
        entity: brannoc,
        map: Some(greywater),
        at: Point::whole(2, 4).unwrap(),
        facing: None,
    };
    accepted(game.edit(place, None).unwrap());
    let sight = Edit::Set {
        entity: greywater,
        attribute: "SIGHT_MILES".into(),
        value: Value::whole(60),
    };
    accepted(game.edit(sight, None).unwrap());
    let fast = Inputs::from([(
        "pace".to_string(),
        Input::Value {
            value: Value::String("fast".into()),
        },
    )]);
    accepted(take(&mut game, brannoc, "set_pace", fast));
    let route = |cells: &[(i64, i64)]| {
        let path = cells
            .iter()
            .map(|(x, y)| Point::whole(*x, *y).unwrap())
            .collect();
        Inputs::from([(
            "route".to_string(),
            Input::Path {
                path,
                version: None,
            },
        )])
    };
    // Three 3-mile hexes of forest and road, 45 minutes each
    accepted(take(
        &mut game,
        brannoc,
        "travel",
        route(&[(3, 3), (4, 2), (5, 1)]),
    ));
    assert_eq!(game.time_request().unwrap().amount, 3 * 450);
}

/// The hills in the north-west of the Greywater Fens hold a fast pace to a
/// normal one, 3 miles an hour, as the grassland beside them does not
/// (SRD 5.2.1, Travel Terrain: Hill, Normal).
#[test]
fn the_greywater_hills_hold_a_fast_pace_to_a_normal_one() {
    let mut game = temple();
    let greywater = game.by_key("greywater").unwrap();
    let brannoc = game.by_key("brannoc").unwrap();
    let place = Edit::Place {
        entity: brannoc,
        map: Some(greywater),
        at: Point::whole(1, 4).unwrap(),
        facing: None,
    };
    accepted(game.edit(place, None).unwrap());
    let sight = Edit::Set {
        entity: greywater,
        attribute: "SIGHT_MILES".into(),
        value: Value::whole(60),
    };
    accepted(game.edit(sight, None).unwrap());
    let fast = Inputs::from([(
        "pace".to_string(),
        Input::Value {
            value: Value::String("fast".into()),
        },
    )]);
    accepted(take(&mut game, brannoc, "set_pace", fast));
    let route = |cells: &[(i64, i64)]| {
        let path = cells
            .iter()
            .map(|(x, y)| Point::whole(*x, *y).unwrap())
            .collect();
        Inputs::from([(
            "route".to_string(),
            Input::Path {
                path,
                version: None,
            },
        )])
    };
    // A hex of grassland at 4 miles an hour, 45 minutes, then two of
    // hills at 3, an hour each
    accepted(take(
        &mut game,
        brannoc,
        "travel",
        route(&[(1, 3), (1, 2), (1, 1)]),
    ));
    assert_eq!(game.time_request().unwrap().amount, 450 + 2 * 600);
}
