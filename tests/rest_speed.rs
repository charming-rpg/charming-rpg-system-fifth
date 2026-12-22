//! How long a Long Rest in Fifth's crypt takes to pass, a tick for each of
//! its 4,800 rounds, in memory and stored in SQLite as the server stores
//! it, for one of the party and for all five. It prints the times, and
//! asserts nothing. And The Drowned Temple's party, resting together on a
//! manual GM's approval, as in the session of 2026-12-03 (see What the
//! performance data of a session found, in BACKLOG.md), its world kept in
//! the target directory, as `/tmp` may be held in memory, where writing to
//! the disc costs nothing. It only means anything optimised, so it is
//! ignored otherwise, and each is passed both ways, a quiet stretch in one
//! step and each unit run, which is what a stretch with rules firing in it
//! costs. The Temple's is passed a third way, each unit run, in parts of
//! 50 ms, as the API server passes it while the world is read (see Time
//! passing in docs/engine/time.md), which says what the parts cost and how long a
//! read waits at most:
//! `cargo test --release -p charming-rpg-storage --test rest_speed -- --nocapture`.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use charming_rpg_engine::storage::{FixedClock, MemoryStorage, Storage};
use charming_rpg_engine::world::Edit;
use charming_rpg_engine::{Game, Outcome};
use charming_rpg_storage::SqliteStorage;

const PARTY: [&str; 5] = ["brannoc", "wren", "ilse", "tamsin", "novice"];

fn private(dir: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(dir)
}

fn rest<S: Storage>(what: &str, storage: S, jumping: bool) {
    let defs =
        charming_rpg_dsl::load_game(&private("systems/fifth"), &private("scenarios/fifth_crypt"))
            .unwrap_or_else(|f| panic!("{}", f.render()));
    let mut game = Game::create_seeded(defs, storage, Box::new(FixedClock(0)), 1).unwrap();
    // The crypt's GM is manual; an automatic one passes the rest as asked
    let mode = charming_rpg_dsl::model::GmMode::Auto;
    game.edit(Edit::Gm { mode }, None).unwrap();
    game.set_jumping(jumping);
    let who: Vec<_> = PARTY
        .iter()
        .map(|k| game.world().by_key(k).unwrap().id)
        .collect();
    for (n, id) in who.iter().enumerate() {
        let start = Instant::now();
        let outcome = game
            .run_command("long_rest", &[*id], BTreeMap::new())
            .unwrap();
        assert!(matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
        println!(
            "{what}: Long Rest {} of the party, now {} rounds: {:?}, {} Timeline entries so far",
            n + 1,
            game.world().time.now,
            start.elapsed(),
            game.timeline().unwrap().len()
        );
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "only means anything optimised")]
fn a_long_rest_in_the_crypt() {
    for (how, jumping) in [("passed in one step", true), ("each unit run", false)] {
        rest(
            &format!("in memory, {how}"),
            MemoryStorage::default(),
            jumping,
        );
        let tmp = tempfile::tempdir().unwrap();
        rest(
            &format!("on disc, {how}"),
            SqliteStorage::create_file(&tmp.path().join("crypt.db")).unwrap(),
            jumping,
        );
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "only means anything optimised")]
fn a_long_rest_in_the_temple() {
    for (how, jumping) in [("passed in one step", true), ("each unit run", false)] {
        temple_rest(how, jumping, false);
    }
    temple_rest("each unit run, in parts of 50 ms", false, true);
}

fn temple_rest(how: &str, jumping: bool, parts: bool) {
    let tmp = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let defs = charming_rpg_dsl::load_game(
        &private("systems/fifth"),
        &private("scenarios/fifth_temple"),
    )
    .unwrap_or_else(|f| panic!("{}", f.render()));
    let storage = SqliteStorage::create_file(&tmp.path().join("temple.db")).unwrap();
    let mut game = Game::create_seeded(defs, storage, Box::new(FixedClock(0)), 1).unwrap();
    game.set_jumping(jumping);
    game.set_parts(parts);
    let party: Vec<_> = ["brannoc", "wren", "ilse", "tamsin"]
        .iter()
        .map(|k| game.world().by_key(k).unwrap().id)
        .collect();
    let outcome = game
        .run_command("long_rest", &party, BTreeMap::new())
        .unwrap();
    assert!(matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
    let asked = game.time_request().unwrap().amount;
    let (tick, now) = (game.world().tick, game.world().time.now);
    let start = Instant::now();
    let mut outcome = game.approve_time().unwrap();
    // A part ends after 50 ms, as it does once a request waits to read
    let mut longest = std::time::Duration::ZERO;
    let mut count = 0;
    while game.passing().is_some() {
        let part = Instant::now();
        let mut more = || part.elapsed() < std::time::Duration::from_millis(50);
        outcome = game.pass_part(&mut more).unwrap();
        longest = longest.max(part.elapsed());
        count += 1;
    }
    let took = start.elapsed();
    assert!(matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
    if parts {
        println!("The Drowned Temple, {how}: {count} parts, the longest {longest:?}");
    }
    assert_eq!(game.world().time.now - now, asked);
    let ticks = game.world().tick - tick;
    println!(
        "The Drowned Temple, on disc, {how}: a Long Rest of {asked} rounds, {ticks} ticks, approved by the GM: {took:?}, {:?} a tick, {} Timeline entries",
        took / u32::try_from(ticks).unwrap(),
        game.timeline().unwrap().len()
    );
}
