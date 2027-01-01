//! Fifth's GM and monsters: monsters the GM or the rules run, the GM's
//! edits and commands, how hard a fight is, and spells the GM applies (see
//! What is not yet built in PLAN.md in systems/fifth).

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;
use fifth::*;

// Its tests, by what they are of; what several use is below
#[path = "fifth_gm/area_walls.rs"]
mod area_walls;
#[path = "fifth_gm/casting.rs"]
mod casting;
#[path = "fifth_gm/checks.rs"]
mod checks;
#[path = "fifth_gm/confusion.rs"]
mod confusion;
#[path = "fifth_gm/cover.rs"]
mod cover;
#[path = "fifth_gm/fights.rs"]
mod fights;
#[path = "fifth_gm/items.rs"]
mod items;
#[path = "fifth_gm/languages.rs"]
mod languages;
#[path = "fifth_gm/lines.rs"]
mod lines;
#[path = "fifth_gm/monsters.rs"]
mod monsters;
#[path = "fifth_gm/multiattack.rs"]
mod multiattack;
#[path = "fifth_gm/opportunity.rs"]
mod opportunity;
#[path = "fifth_gm/ranged.rs"]
mod ranged;
#[path = "fifth_gm/sizes.rs"]
mod sizes;

/// A monster brought beside `target` attacks it, from seed 1, until it
/// hits, with `ready` making each game ready first. The game of the hit, and
/// the length of the Timeline before the attack.
fn monster_hits(
    attacker: &str,
    action: &str,
    label: &str,
    target: &str,
    ready: impl Fn(&mut Game<MemoryStorage>, EntityId, EntityId),
) -> (Game<MemoryStorage>, usize) {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let monster = bring(&mut game, attacker, 3, 3);
        let who = id(&game, target);
        stand(&mut game, who, 4, 3);
        ready(&mut game, monster, who);
        let given = offer(&game, monster, action, label);
        let before = game.timeline().unwrap().len();
        game.submit_as(Some(monster), action, &given, Answerer::Gm)
            .unwrap();
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        let hit = game.timeline().unwrap()[before..]
            .iter()
            .any(|e| matches!(&e.kind, EntryKind::Event { event, .. } if event == "damaged"));
        if hit {
            return (game, before);
        }
    }
    panic!("{attacker} never hit");
}

/// Turns go on, in a fight of the two, until `who`'s starts.
fn until_turn_of(game: &mut Game<MemoryStorage>, who: EntityId, other: EntityId) {
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    accepted(game.set_encounter(true, Some(vec![who, other])).unwrap());
    for _ in 0..2 {
        if game.turn_of().contains(&who) {
            return;
        }
        let ender = game.turn_of()[0];
        accepted(game.end_turn(Some(ender), Answerer::Gm).unwrap());
    }
    assert!(game.turn_of().contains(&who));
}

/// Gives Brannoc a few Hit Points, by the GM's Heal, from one less than his
/// most: whether they came back.
fn healed(game: &mut Game<MemoryStorage>, brannoc: EntityId) -> bool {
    let max = number(game, brannoc, "HP_MAX");
    let hurt = Edit::Set {
        entity: brannoc,
        attribute: "HP".into(),
        value: Value::whole(max - 1),
    };
    accepted(game.edit(hurt, None).unwrap());
    let one = BTreeMap::from([("dice".to_string(), Value::String("1".into()))]);
    accepted(game.run_command("heal", &[brannoc], one).unwrap());
    number(game, brannoc, "HP") == max
}

/// What the Log says, each message in words, in order.
fn messages(game: &Game<MemoryStorage>) -> Vec<String> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Message { message } => Some(game.render(message)),
            _ => None,
        })
        .collect()
}

/// An item's damage types for Resistance, as text.
fn resists(game: &Game<MemoryStorage>, item: EntityId) -> Vec<String> {
    match game.attribute(item, "RESISTS").unwrap() {
        Value::List(items) => items
            .into_iter()
            .map(|v| match v {
                Value::String(s) => s,
                other => panic!("{other:?}"),
            })
            .collect(),
        other => panic!("{other:?}"),
    }
}

/// The labels of a creature's actions whose names start so.
fn labels_of(game: &Game<MemoryStorage>, who: EntityId, prefix: &str) -> Vec<String> {
    game.actions_for(who)
        .into_iter()
        .filter(|o| o.action.starts_with(prefix))
        .map(|o| o.label)
        .collect()
}
