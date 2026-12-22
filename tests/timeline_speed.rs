//! What a long Timeline costs a world: The Drowned Temple's party taking
//! Long Rests together, each unit of time run, so its rules fire, until the
//! Timeline is long, then the world opened again as the API server opens
//! it, and its readers timed. It prints the size of the file, the time to
//! open it, the memory the open world holds, and each reader's time, and
//! asserts nothing. The world is kept in the target directory between runs,
//! by the number of rests, as making it takes some seconds a rest. It only
//! means anything optimised, so it is ignored otherwise:
//! `CHARMING_TIMELINE_RESTS=10 cargo test --release -p charming-rpg-storage --test timeline_speed -- --nocapture`.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use charming_rpg_engine::storage::FixedClock;
use charming_rpg_engine::{Game, Outcome, Viewer};
use charming_rpg_storage::SqliteStorage;

/// What the process holds in memory, from `/proc/self/status`, in kB.
fn resident() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("VmRSS:"))
                .and_then(|v| v.trim().trim_end_matches("kB").trim().parse().ok())
        })
        .unwrap_or(0)
}

fn megabytes(bytes: u64) -> String {
    format!("{}.{} MB", bytes / 1_000_000, bytes % 1_000_000 / 100_000)
}

fn private(dir: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(dir)
}

const PARTY: [&str; 4] = ["brannoc", "wren", "ilse", "tamsin"];

/// The Temple's world after `rests` Long Rests of the party, made once.
fn world(rests: u32) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("timeline_speed");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("temple-{rests}.db"));
    if path.exists() {
        return path;
    }
    let making = dir.join(format!("temple-{rests}.making.db"));
    let _ = std::fs::remove_file(&making);
    let defs = charming_rpg_dsl::load_game(
        &private("systems/fifth"),
        &private("scenarios/fifth_temple"),
    )
    .unwrap_or_else(|f| panic!("{}", f.render()));
    let storage = SqliteStorage::create_file(&making).unwrap();
    let mut game = Game::create_seeded(defs, storage, Box::new(FixedClock(0)), 1).unwrap();
    game.set_jumping(false);
    let party: Vec<_> = PARTY
        .iter()
        .map(|k| game.world().by_key(k).unwrap().id)
        .collect();
    for n in 0..rests {
        let start = Instant::now();
        let before = game.timeline().unwrap().len();
        let outcome = game
            .run_command("long_rest", &party, BTreeMap::new())
            .unwrap();
        assert!(matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
        let outcome = game.approve_time().unwrap();
        assert!(matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
        println!(
            "making: Long Rest {}: {:?}, {} entries, {} in all",
            n + 1,
            start.elapsed(),
            game.timeline().unwrap().len() - before,
            game.timeline().unwrap().len()
        );
    }
    drop(game);
    std::fs::rename(&making, &path).unwrap();
    path
}

/// The time this thread has run, from `/proc/thread-self/schedstat`, which
/// other work on a busy machine changes less than the time which passes.
fn cpu() -> Duration {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse().ok())
        .map_or(Duration::ZERO, Duration::from_nanos)
}

fn timed<T>(what: &str, f: impl FnOnce() -> T) -> T {
    let (start, ran) = (Instant::now(), cpu());
    let out = f();
    println!("  {what}: {:?}, {:?} running", start.elapsed(), cpu() - ran);
    out
}

/// The best of five, for a reader quick enough to be noise once.
fn best<T>(what: &str, mut f: impl FnMut() -> T) {
    let mut best = Duration::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        std::hint::black_box(f());
        best = best.min(start.elapsed());
    }
    println!("  {what}: {best:?}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "only means anything optimised")]
fn a_long_timeline() {
    if let Ok(path) = std::env::var("CHARMING_TIMELINE_OPEN") {
        opened(Path::new(&path));
        return;
    }
    let rests: u32 = std::env::var("CHARMING_TIMELINE_RESTS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(10);
    let path = world(rests);
    let bytes = std::fs::metadata(&path).unwrap().len();
    println!(
        "The Drowned Temple after {rests} Long Rests: {} on disc",
        megabytes(bytes)
    );
    // A copy, so opening it, which records a resume, leaves the kept world
    // as it was, opened in a process of its own, so its memory is its own
    let copy = path.with_extension("open.db");
    std::fs::copy(&path, &copy).unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "a_long_timeline",
            "--nocapture",
            "--include-ignored",
        ])
        .env("CHARMING_TIMELINE_OPEN", &copy)
        .status()
        .unwrap();
    assert!(status.success());
    std::fs::remove_file(&copy).unwrap();
}

fn opened(path: &Path) {
    let before = resident();
    let mut game = timed("open (SqliteStorage::open_file and Game::resume)", || {
        let storage = SqliteStorage::open_file(path).unwrap();
        Game::resume(storage, Box::new(FixedClock(0))).unwrap()
    });
    println!(
        "  resident after opening: {} more, {} Timeline entries",
        megabytes((resident() - before) * 1000),
        game.timeline().unwrap().len()
    );
    let last = game.timeline().unwrap().last().unwrap().id;
    let gm = Viewer::gm(None);
    let brannoc = game.world().by_key("brannoc").unwrap().id;
    let player = Viewer::player(Some(brannoc));
    best(
        "the log's newest page, for the GM (event_log_page_for)",
        || game.event_log_page_for(0, gm, 100, true),
    );
    best("the log's newest page, for a player", || {
        game.event_log_page_for(0, player, 100, true)
    });
    best("the log's first page, for a player", || {
        game.event_log_page_for(0, player, 100, false)
    });
    best(
        "the whole Event Log since the restart, for a player",
        || game.event_log_since_restart_for(player),
    );
    best("the Timeline after the last 100 (?after=)", || {
        game.timeline_after(last - 100).unwrap().len()
    });
    best("HP's history, which reads back to the start", || {
        game.history(brannoc, "HP", gm, None)
    });
    best("Brannoc's journal, for a player", || {
        game.journal(brannoc, player, Some(50))
    });
    best("who played this session (session_players)", || {
        game.session_players()
    });
    best("actions refused out of turn", || game.refused_out_of_turn());
    best("the whole Timeline as JSON (?after=0)", || {
        serde_json::to_string(&*game.timeline_after(0).unwrap())
            .unwrap()
            .len()
    });
    best("what the rules did (rules_did)", || {
        game.rules_did(gm).unwrap()
    });
    best("what can be undone (undoable)", || game.undoable().unwrap());
    best("the summary", || game.summary_as(gm));
    best("Brannoc's actions", || game.actions_for(brannoc));
    // A tick after a long Timeline: does anything a tick reads grow with it?
    timed("a Short Rest of the party, each unit run", || {
        game.set_jumping(false);
        let party: Vec<_> = PARTY
            .iter()
            .map(|k| game.world().by_key(k).unwrap().id)
            .collect();
        let outcome = game
            .run_command("short_rest", &party, BTreeMap::new())
            .unwrap();
        assert!(matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
        if game.time_request().is_some() {
            game.approve_time().unwrap();
        }
    });
    println!(
        "  resident at the end: {} more",
        megabytes((resident() - before) * 1000)
    );
}
