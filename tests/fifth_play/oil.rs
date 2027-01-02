//! Oil, thrown at a creature and poured on the ground.

use super::*;

fn burn(game: &mut Game<MemoryStorage>, who: EntityId, amount: i64, kind: &str) {
    let blow = BTreeMap::from([
        ("dice".to_string(), Value::String(amount.to_string())),
        ("kind".to_string(), Value::String(kind.into())),
    ]);
    accepted(game.run_command("deal_damage", &[who], blow).unwrap());
}

fn hit_points(game: &mut Game<MemoryStorage>, who: EntityId) {
    for attribute in ["HP_MAX", "HP"] {
        let set = Edit::Set {
            entity: who,
            attribute: attribute.into(),
            value: Value::whole(40),
        };
        game.edit(set, None).unwrap();
    }
}

/// Wren, with what is named, beside a goblin with Hit Points to lose.
fn ready(seed: u64, things: &[&str]) -> (Game<MemoryStorage>, EntityId, EntityId) {
    let mut game = crypt(seed);
    let (wren, goblin) = (id(&game, "wren"), id(&game, "goblin_1"));
    for thing in things {
        give(&mut game, wren, thing);
    }
    stand(&mut game, wren, 5, 3);
    hit_points(&mut game, goblin);
    (game, wren, goblin)
}

/// Pours the flask out on a cell, and sets it alight.
fn pour(game: &mut Game<MemoryStorage>, who: EntityId, x: i64, y: i64) {
    let mut given = offer(game, who, "pour_oil", "Pour out");
    given.insert(
        "there".to_string(),
        Input::Point {
            point: Point::whole(x, y).unwrap(),
            version: None,
        },
    );
    accepted(take(game, who, "pour_oil", given));
}

/// Thrown, it covers a creature which fails its save: the next Fire damage in
/// the minute is 5 more, once, and other damage is not.
#[test]
fn oil_thrown_adds_5_to_the_next_fire() {
    let (mut covered, mut dodged) = (0, 0);
    for seed in 1..=12 {
        let (mut game, wren, goblin) = ready(seed, &["oil"]);
        let mut given = offer(&game, wren, "throw_gear", "Throw Oil ");
        given.insert("target".to_string(), Input::Entity(goblin));
        accepted(take(&mut game, wren, "throw_gear", given));
        assert_eq!(made_of(&game, "oil"), 0, "{seed}");
        assert_eq!(number(&game, goblin, "HP"), 40, "{seed}");
        if !has(&game, goblin, "oiled") {
            dodged += 1;
            continue;
        }
        covered += 1;
        burn(&mut game, goblin, 3, "cold");
        assert_eq!(number(&game, goblin, "HP"), 37, "{seed}");
        burn(&mut game, goblin, 3, "fire");
        assert_eq!(number(&game, goblin, "HP"), 29, "{seed}");
        burn(&mut game, goblin, 3, "fire");
        assert_eq!(number(&game, goblin, "HP"), 26, "{seed}: burnt away");
    }
    assert!(covered > 0 && dodged > 0, "{covered} {dodged}");
}

/// It dries after a minute.
#[test]
fn oil_dries_after_a_minute() {
    let (mut game, wren, goblin) = ready(1, &["oil"]);
    for seed in 1..=12 {
        (game, _, _) = ready(seed, &["oil"]);
        let mut given = offer(&game, wren, "throw_gear", "Throw Oil ");
        given.insert("target".to_string(), Input::Entity(goblin));
        accepted(take(&mut game, wren, "throw_gear", given));
        if has(&game, goblin, "oiled") {
            break;
        }
    }
    accepted(game.advance_time_sure(9).unwrap());
    assert!(has(&game, goblin, "oiled"));
    accepted(game.advance_time_sure(1).unwrap());
    assert!(!has(&game, goblin, "oiled"));
    burn(&mut game, goblin, 3, "fire");
    assert_eq!(number(&game, goblin, "HP"), 37);
}

/// Poured and lit in a fight, it takes an action and a Bonus Action, burns
/// who ends a turn there for 5, leaves who stands beside it be, and is out 2
/// rounds later.
#[test]
fn oil_poured_and_lit_burns_who_ends_a_turn_in_it() {
    let (mut game, wren, goblin) = ready(1, &["oil", "tinderbox"]);
    let other = id(&game, "goblin_2");
    hit_points(&mut game, other);
    stand(&mut game, goblin, 6, 3);
    stand(&mut game, other, 7, 3);
    accepted(
        game.set_encounter(true, Some(vec![wren, goblin, other]))
            .unwrap(),
    );
    while !game.turn_of().contains(&wren) {
        next_turn(&mut game);
    }
    pour(&mut game, wren, 6, 3);
    assert_eq!(number(&game, wren, "ACTIONS"), 0);
    assert_eq!(made_of(&game, "oil"), 0);
    assert_eq!(made_of(&game, "oil_patch"), 1);
    let light = offer(&game, wren, "light_oil", "Set ");
    accepted(take(&mut game, wren, "light_oil", light));
    assert_eq!(number(&game, wren, "BONUS_ACTIONS"), 0);
    assert_eq!(made_of(&game, "oil_patch"), 0);
    assert_eq!(number(&game, goblin, "HP"), 40, "not as it is lit");

    let mut ended = 0;
    while made_of(&game, "burning_oil") > 0 {
        let whose = game.turn_of().contains(&goblin);
        let before = number(&game, goblin, "HP");
        next_turn(&mut game);
        let lost = before - number(&game, goblin, "HP");
        assert_eq!(lost, if whose { 5 } else { 0 });
        ended += i64::from(whose);
    }
    assert!((1..=2).contains(&ended), "{ended} of its turns");
    assert_eq!(number(&game, other, "HP"), 40, "beside it");
}

/// Oil poured and not lit does nothing, and is not lit without a Tinderbox.
#[test]
fn oil_poured_wants_a_tinderbox() {
    let (mut game, wren, _) = ready(1, &["oil"]);
    pour(&mut game, wren, 6, 3);
    let refused = |game: &Game<MemoryStorage>| {
        (game.actions_for(wren).into_iter())
            .find(|o| o.action == "light_oil")
            .and_then(|o| o.unavailable)
    };
    assert!(refused(&game).is_some_and(|r| r.contains("Tinderbox")));
    give(&mut game, wren, "tinderbox");
    assert_eq!(refused(&game), None);
}

/// One who walks into the burning oil takes 5.
#[test]
fn walking_into_burning_oil_burns() {
    let (mut game, wren, _) = ready(1, &["oil", "tinderbox"]);
    hit_points(&mut game, wren);
    stand(&mut game, wren, 3, 7);
    pour(&mut game, wren, 4, 7);
    let light = offer(&game, wren, "light_oil", "Set ");
    accepted(take(&mut game, wren, "light_oil", light));
    assert_eq!(number(&game, wren, "HP"), 40);
    let route = Input::Path {
        path: vec![Point::whole(4, 7).unwrap()],
        version: None,
    };
    accepted(take(
        &mut game,
        wren,
        "walk",
        Inputs::from([("route".to_string(), route)]),
    ));
    assert_eq!(number(&game, wren, "HP"), 35);
}
