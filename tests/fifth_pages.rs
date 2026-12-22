//! Pages kept in Fifth (see Pages kept in docs/engine/ticks.md): a fight in the crypt,
//! and a walk through the Drowned Temple's fog, with every page each seat
//! and the GM have compared with the same page built afresh after each
//! action, turn and step.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;

use fifth::*;
use support::pages::compare;

const PARTY: [&str; 5] = ["brannoc", "wren", "ilse", "tamsin", "novice"];
const FOES: [&str; 4] = ["goblin_1", "goblin_2", "skeleton", "zombie"];
/// Where each of the party stands, beside a foe.
const BESIDE: [(i64, i64); 5] = [(6, 3), (6, 6), (8, 2), (11, 4), (12, 5)];

#[test]
fn a_fight_in_the_crypt_keeps_only_pages_which_cannot_have_changed() {
    let mut game = crypt(1);
    let mode = charming_rpg_dsl::model::GmMode::Auto;
    game.edit(Edit::Gm { mode }, None).unwrap();
    let party: Vec<EntityId> = PARTY.iter().map(|k| id(&game, k)).collect();
    for (p, (x, y)) in party.iter().zip(BESIDE) {
        let at = Point::whole(x, y).unwrap();
        let place = Edit::Place {
            entity: *p,
            map: None,
            at,
            facing: None,
        };
        game.edit(place, None).unwrap();
    }
    let mut everyone = party.clone();
    everyone.extend(FOES.iter().map(|k| id(&game, k)));
    game.set_encounter(true, Some(everyone)).unwrap();
    compare(&game, "the fight starting", "the crypt");
    let foes = ["Goblin", "Skeleton", "Zombie"];
    for turn in 0..10 {
        let Some(who) = game.turn_of().first().copied() else {
            break;
        };
        if party.contains(&who) {
            let attack = game
                .actions_for(who)
                .into_iter()
                .find(|o| o.action != "help" && foes.iter().any(|n| o.label.contains(n)));
            if let Some(o) = attack {
                game.submit_as(Some(who), &o.action, &o.inputs, Answerer::Player)
                    .unwrap();
                compare(&game, &format!("{} in turn {turn}", o.label), "the crypt");
            }
        }
        game.end_turn(Some(who), Answerer::Gm).unwrap();
        compare(&game, &format!("the end of turn {turn}"), "the crypt");
    }
    // Sheets of those who did nothing are kept across the turns
    assert!(game.page_counts().kept > 0, "{:?}", game.page_counts());
}

#[test]
fn a_walk_in_the_temples_fog_builds_again_what_each_seat_sees() {
    let defs = support::load_cached(
        &private("systems/fifth"),
        &private("scenarios/fifth_temple"),
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let wren = id(&game, "wren");
    let brannoc = id(&game, "brannoc");
    compare(&game, "starting", "the temple");
    for (step, (x, y)) in [(22, 33), (22, 30), (22, 27), (22, 24), (22, 21)]
        .into_iter()
        .enumerate()
    {
        for (who, dx) in [(wren, 0), (brannoc, 1)] {
            stand(&mut game, who, x + dx, y);
            compare(&game, &format!("step {step}"), "the temple");
        }
    }
    assert!(game.page_counts().kept > 0, "{:?}", game.page_counts());
}
