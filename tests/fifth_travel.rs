//! Fifth's Travel on a region (SRD 5.2.1, Travel Pace in Playing the Game,
//! and Travel Pace, Travel Terrain and Extended Travel in the Gameplay
//! Toolbox; see travel.charmrpg and Sites in docs/dsl/maps.md): the party crossing a hex map
//! together, each hex taking the hours its terrain allows at their pace, the
//! time asked of the GM once, and a forced march past 8 hours.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;
use fifth::*;

use charming_rpg_dsl::decimal::Decimal;
use charming_rpg_dsl::geometry::Point;
use charming_rpg_engine::Viewer;

/// A region of 6-mile hexes beside the crypt, with a swamp, a forest
/// crossed by a road, and a village, Millbrook, seven hexes along.
const FENS: &str = r#"
map "fens" {
  type        = region
  name        = "The Fens"
  grid        = "hex"
  orientation = "flat"
  columns     = 4
  rows        = 10
  scale       = 31680
  ambient     = 2
  fog         = "sight"

  terrain "swamp" {
    cells = [point(1, 3)]
  }
  terrain "forest" {
    cells = [point(1, 4), point(1, 5)]
  }
  terrain "road" {
    cells = [point(1, 5)]
  }
  site "millbrook" {
    at   = point(1, 8)
    to   = entity.crypt
    icon = "village"
  }
}
"#;

fn fens() -> Game<MemoryStorage> {
    let defs = crypt_defs_with(
        FENS,
        ("name    = \"The Crypt\"", "name    = \"The Crypt\""),
        "travel",
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 3).unwrap();
    let fens = game.by_key("fens").unwrap();
    for who in ["brannoc", "wren"] {
        let id = game.by_key(who).unwrap();
        let place = Edit::Place {
            entity: id,
            map: Some(fens),
            at: Point::whole(1, 1).unwrap(),
            facing: None,
        };
        accepted(game.edit(place, None).unwrap());
    }
    game
}

/// The fens as a party sees them on a clear day from a height: far enough
/// that a route of several hexes goes through land they have seen.
fn clear_fens() -> Game<MemoryStorage> {
    let mut game = fens();
    see_miles(&mut game, 60);
    game
}

fn see_miles(game: &mut Game<MemoryStorage>, miles: i64) {
    let fens = game.by_key("fens").unwrap();
    let set = Edit::Set {
        entity: fens,
        attribute: "SIGHT_MILES".into(),
        value: Value::whole(miles),
    };
    accepted(game.edit(set, None).unwrap());
}

fn cells(route: &[(i64, i64)]) -> Inputs {
    let path = route
        .iter()
        .map(|(x, y)| Point::whole(*x, *y).unwrap())
        .collect();
    let mut inputs = Inputs::new();
    inputs.insert(
        "route".into(),
        Input::Path {
            path,
            version: None,
        },
    );
    inputs
}

fn at(game: &Game<MemoryStorage>, who: EntityId) -> (Decimal, Decimal) {
    let p = game.world().position(who).unwrap();
    (p.x, p.y)
}

fn whole(x: i64, y: i64) -> (Decimal, Decimal) {
    let p = Point::whole(x, y).unwrap();
    (p.x, p.y)
}

#[test]
fn on_a_region_travel_is_offered_and_move_is_not() {
    let game = fens();
    let brannoc = game.by_key("brannoc").unwrap();
    assert_eq!(labels(&game, brannoc, "walk"), Vec::<String>::new());
    assert_eq!(labels(&game, brannoc, "travel"), ["Travel (normal)"]);
    // Its route's cost is time, said in the game's larger units
    let travel = game
        .actions_for(brannoc)
        .into_iter()
        .find(|o| o.action == "travel")
        .unwrap();
    assert_eq!(travel.wants["route"].counts.as_deref(), Some("time"));
    let larger = game.summary().time.unwrap().larger;
    let hour = larger.iter().find(|u| u.unit == "hour").unwrap();
    assert_eq!(hour.of, 600);
    // Each pace named, not the pace the party has three times over
    assert_eq!(
        labels(&game, brannoc, "set_pace"),
        ["Set a fast pace", "Set a normal pace", "Set a slow pace"]
    );
    // In the crypt, as before: Move, and no Travel
    let ilse = game.by_key("ilse").unwrap();
    assert_eq!(labels(&game, ilse, "walk"), ["Move"]);
    assert_eq!(labels(&game, ilse, "travel"), Vec::<String>::new());
}

#[test]
fn the_party_travels_together_at_the_pace_each_hex_allows() {
    let mut game = clear_fens();
    let (brannoc, wren) = (
        game.by_key("brannoc").unwrap(),
        game.by_key("wren").unwrap(),
    );
    // Open country at a normal pace, 3 miles an hour: 2 hours. A swamp's
    // fastest is slow, 2 miles an hour: 3 hours. A forest's is normal: 2
    // hours, and with a road, fast is allowed, but the pace is normal: 2
    accepted(take(
        &mut game,
        brannoc,
        "travel",
        cells(&[(1, 2), (1, 3), (1, 4), (1, 5)]),
    ));
    assert_eq!(at(&game, brannoc), whole(1, 5));
    assert_eq!(at(&game, wren), whole(1, 5), "Wren travels with him");
    let request = game.time_request().unwrap();
    assert_eq!(
        request.amount,
        600 * (2 + 3 + 2 + 2),
        "asked once, for both"
    );
    assert!(request.long, "asked as a rest is");
    assert!(has(&game, brannoc, "travelling") && has(&game, wren, "travelling"));
    pass_time(&mut game);
    assert_eq!(number(&game, wren, "TRAVEL_TODAY"), 600 * 9);
    assert_eq!(number(&game, wren, "TRAVEL_DONE"), 0);

    // A fast pace, set for the party: the road through the forest allows
    // it, 4 miles an hour, 1.5 hours, counted in whole rounds
    let pace = {
        let mut inputs = Inputs::new();
        inputs.insert(
            "pace".into(),
            Input::Value {
                value: Value::String("fast".into()),
            },
        );
        inputs
    };
    accepted(take(&mut game, brannoc, "set_pace", pace));
    assert_eq!(
        game.attribute(wren, "TRAVEL_PACE").unwrap(),
        Value::String("fast".into())
    );
    accepted(take(&mut game, brannoc, "travel", cells(&[(1, 4), (1, 5)])));
    assert_eq!(game.time_request().unwrap().amount, 1200 + 900);
}

#[test]
fn past_8_hours_of_a_day_each_traveller_saves_each_hour() {
    let mut game = clear_fens();
    let (brannoc, wren) = (
        game.by_key("brannoc").unwrap(),
        game.by_key("wren").unwrap(),
    );
    for who in [brannoc, wren] {
        let set = Edit::Set {
            entity: who,
            attribute: "TRAVEL_TODAY".into(),
            value: Value::whole(7 * 600),
        };
        accepted(game.edit(set, None).unwrap());
    }
    // 4 hours more: hours 8 to 11, and the 9th, 10th and 11th are past 8
    accepted(take(&mut game, brannoc, "travel", cells(&[(2, 1), (2, 2)])));
    let pushes = |game: &Game<MemoryStorage>| -> Vec<String> {
        game.timeline()
            .unwrap()
            .iter()
            .map(|e| game.entry_text(e, false))
            .filter(|t| t.contains("pushes on"))
            .collect()
    };
    // Not before the GM passes the time, as a rest's benefits wait for it
    assert_eq!(pushes(&game), Vec::<String>::new());
    pass_time(&mut game);
    let texts = pushes(&game);
    assert_eq!(texts.len(), 6, "{texts:#?}");
    assert!(
        texts
            .iter()
            .any(|t| t.contains("Wren pushes on into hour 11") && t.contains("against 13")),
        "{texts:#?}"
    );
    assert_eq!(number(&game, brannoc, "TRAVEL_TODAY"), 11 * 600);
    // A Long Rest ends the day's travel, and the pace's effects with it
    accepted(
        game.run_command("long_rest", &[brannoc], std::collections::BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert_eq!(number(&game, brannoc, "TRAVEL_TODAY"), 0);
    assert!(!has(&game, brannoc, "travelling"));
}

#[test]
fn a_village_is_found_as_the_party_comes_in_sight_of_it() {
    let mut game = fens();
    let brannoc = game.by_key("brannoc").unwrap();
    let fens = game.by_key("fens").unwrap();
    let sites = |game: &Game<MemoryStorage>| -> Vec<String> {
        let map = game
            .map_for(fens, Viewer::player(Some(brannoc)))
            .unwrap()
            .unwrap();
        map.sites.iter().map(|s| s.name.clone()).collect()
    };
    // 12 miles is two hexes: the village, seven along, is not seen, and a
    // route goes no further than land seen
    assert_eq!(sites(&game), Vec::<String>::new());
    let far = take(
        &mut game,
        brannoc,
        "travel",
        cells(&[(1, 2), (1, 3), (1, 4)]),
    );
    assert!(matches!(far, Outcome::Rejected { .. }), "{far:?}");
    accepted(take(&mut game, brannoc, "travel", cells(&[(1, 2), (1, 3)])));
    pass_time(&mut game);
    accepted(take(&mut game, brannoc, "travel", cells(&[(1, 4), (1, 5)])));
    pass_time(&mut game);
    assert_eq!(sites(&game), Vec::<String>::new());
    accepted(take(&mut game, brannoc, "travel", cells(&[(1, 6)])));
    assert_eq!(sites(&game), ["millbrook"]);
    // Narrower sight forgets nothing found
    see_miles(&mut game, 1);
    assert_eq!(sites(&game), ["millbrook"]);
}

/// Whether the last Stealth check had Disadvantage.
fn stealth_at_disadvantage(game: &Game<MemoryStorage>) -> bool {
    let record = last_roll(game, "stealth");
    record.flags.get("disadvantage").copied().unwrap_or(0) > 0
}

#[test]
fn a_pace_gives_its_effects_while_travelling() {
    let mut game = clear_fens();
    let (brannoc, wren) = (
        game.by_key("brannoc").unwrap(),
        game.by_key("wren").unwrap(),
    );
    let given = offer(&game, wren, "hide", "Hide");
    accepted(take(&mut game, wren, "hide", given));
    assert!(!stealth_at_disadvantage(&game), "not travelling yet");
    if has(&game, wren, "hidden") {
        let edit = Edit::EndStatus {
            entity: wren,
            status: "hidden".into(),
        };
        accepted(game.edit(edit, None).unwrap());
    }
    // At a normal pace, Stealth is at Disadvantage for each traveller
    accepted(take(&mut game, brannoc, "travel", cells(&[(1, 2)])));
    pass_time(&mut game);
    let given = offer(&game, wren, "hide", "Hide");
    accepted(take(&mut game, wren, "hide", given));
    assert!(stealth_at_disadvantage(&game));
}
