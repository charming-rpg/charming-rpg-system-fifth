//! The Drowned Temple, the worked example of docs/SCENARIO_DESIGN.md: its
//! own marsh-kin, made by Fifth's blocks from the rows it adds, and the
//! door between the fen and the temple, which are two maps.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;

use charming_rpg_engine::sheet::PartModel;
use fifth::*;

// Its tests, by what they are of; what several use is below
#[path = "fifth_temple/command.rs"]
mod command;
#[path = "fifth_temple/dropped.rs"]
mod dropped;
#[path = "fifth_temple/fights.rs"]
mod fights;
#[path = "fifth_temple/log.rs"]
mod log;
#[path = "fifth_temple/party.rs"]
mod party;
#[path = "fifth_temple/places.rs"]
mod places;
#[path = "fifth_temple/spells.rs"]
mod spells;
#[path = "fifth_temple/traps.rs"]
mod traps;
#[path = "fifth_temple/travel.rs"]
mod travel;
#[path = "fifth_temple/treasure.rs"]
mod treasure;

fn temple() -> Game<MemoryStorage> {
    let defs = support::load_cached(
        &private("systems/fifth"),
        &private("scenarios/fifth_temple"),
    );
    Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap()
}

/// The map an entity is on.
fn map_of(game: &Game<MemoryStorage>, who: EntityId) -> EntityId {
    game.world()
        .entity(who)
        .unwrap()
        .location
        .as_ref()
        .unwrap()
        .parent()
}

/// Walks a character along a route, as its player.
fn walk(game: &mut Game<MemoryStorage>, who: EntityId, route: &[(i64, i64)]) {
    let path = route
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
    accepted(take(game, who, "walk", given));
}

/// Places `who` on `map` at a cell.
fn put(game: &mut Game<MemoryStorage>, who: EntityId, map: &str, x: i64, y: i64) {
    let place = Edit::Place {
        entity: who,
        map: Some(id(game, map)),
        at: Point::whole(x, y).unwrap(),
        facing: None,
    };
    game.edit(place, None).unwrap();
}

/// A route through cells, as an action's input.
fn route(cells: &[(i64, i64)]) -> Inputs {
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
}

/// What the players have been told, in order.
fn said(game: &Game<MemoryStorage>) -> String {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Message { .. } => Some(game.entry_text(e, false)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn set(game: &mut Game<MemoryStorage>, who: EntityId, attribute: &str, value: Value) {
    let set = Edit::Set {
        entity: who,
        attribute: attribute.into(),
        value,
    };
    accepted(game.edit(set, None).unwrap());
}

/// What `who` holds in a slot or container, by definition, in order.
fn held_in(game: &Game<MemoryStorage>, who: EntityId, holder: &str) -> Vec<String> {
    let mut held: Vec<String> = game
        .world()
        .entities
        .into_iter()
        .filter(|e| {
            e.location
                .as_ref()
                .is_some_and(|l| l.parent() == who && l.holder() == Some(holder))
        })
        .filter_map(|e| e.definition.clone())
        .collect();
    held.sort();
    held
}

/// The names of `who`'s abilities of a kind, and whether each is ready.
fn abilities(game: &Game<MemoryStorage>, who: EntityId, kind: &str) -> Vec<(String, bool)> {
    game.abilities_of(who, Viewer::gm(None))
        .into_iter()
        .filter(|a| a.kind == kind)
        .map(|a| (a.name, a.ready))
        .collect()
}

/// The names of `who`'s abilities of a kind, in order, and those ready.
fn known(game: &Game<MemoryStorage>, who: EntityId, kind: &str) -> (Vec<String>, Vec<String>) {
    let all = abilities(game, who, kind);
    let mut names: Vec<String> = all.iter().map(|a| a.0.clone()).collect();
    let mut ready: Vec<String> = all.into_iter().filter(|a| a.1).map(|a| a.0).collect();
    names.sort();
    ready.sort();
    (names, ready)
}

/// What the Log says, each message in words, in order.
fn log(game: &Game<MemoryStorage>) -> String {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Message { message } => Some(game.render(message)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn at(game: &Game<MemoryStorage>, who: EntityId) -> Point {
    game.world().position(who).unwrap()
}

/// The cells where items of a definition lie directly on a map.
fn lying(game: &Game<MemoryStorage>, definition: &str) -> Vec<(i64, i64)> {
    let mut cells: Vec<(i64, i64)> = game
        .world()
        .entities
        .into_iter()
        .filter(|e| e.definition.as_deref() == Some(definition))
        .filter_map(|e| {
            let at = e.location.as_ref()?.placement()?.at;
            Some((at.x.to_int()?, at.y.to_int()?))
        })
        .collect();
    cells.sort();
    cells
}
