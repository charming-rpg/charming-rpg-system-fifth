//! How long a fight in Fifth's crypt takes, stored in SQLite as the server
//! stores it: the party each beside a foe, the rules playing the foes, and
//! after every action and every turn's end, each seat asking for what its
//! page shows, as the page does on a notice, and the GM the forms of the
//! turn order and the tokens (see The GM's table on the page in docs/page/gm-screen.md),
//! each kept where nothing it read changed (see Pages kept in docs/engine/ticks.md). It
//! says where the time went,
//! and how long copying the world and finding an entity by key take, and
//! asserts nothing. It only means anything optimised, so it is ignored
//! otherwise:
//! `cargo test --release -p charming-rpg-storage --test fight_speed -- --nocapture`.
//!
//! To see which functions take the time, build it with frame pointers, in
//! a target directory of its own, and run it under `perf`:
//! `RUSTFLAGS="-C force-frame-pointers=yes" CARGO_TARGET_DIR=<dir> cargo test
//! --release -p charming-rpg-storage --test fight_speed --no-run`, then
//! `perf record --call-graph fp -- <the test binary it names> --nocapture`.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

use std::path::PathBuf;
use std::time::{Duration, Instant};

use charming_rpg_dsl::geometry::Point;
use charming_rpg_dsl::model::PlaceName;
use charming_rpg_engine::storage::{FixedClock, Storage, Undo};
use charming_rpg_engine::timeline::Answerer;
use charming_rpg_engine::world::{Edit, EntityId};
use charming_rpg_engine::{Game, Viewer};
use charming_rpg_storage::SqliteStorage;

const PARTY: [&str; 5] = ["brannoc", "wren", "ilse", "tamsin", "novice"];
const FOES: [&str; 4] = ["goblin_1", "goblin_2", "skeleton", "zombie"];
/// Where each of the party stands, beside a foe.
const BESIDE: [(i64, i64); 5] = [(6, 3), (6, 6), (8, 2), (11, 4), (12, 5)];
const TURNS: usize = 15;

fn private(dir: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(dir)
}

/// Time spent, by what was asked.
#[derive(Default)]
struct Spent {
    choosing: Duration,
    acting: Duration,
    ending_turns: Duration,
    summaries: Duration,
    actions: Duration,
    sheets: Duration,
    maps: Duration,
    forms: Duration,
    gm_forms: Duration,
    acted: usize,
    turns: usize,
    refreshes: usize,
}

impl Spent {
    fn timed<T>(into: &mut Duration, f: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let out = f();
        *into += start.elapsed();
        out
    }

    /// Each seat asks again for what its page shows, with the turn order's
    /// lines; and the GM the turn order's lines and each token's badge.
    fn refresh(
        &mut self,
        game: &Game<SqliteStorage>,
        party: &[EntityId],
        everyone: &[EntityId],
        map: EntityId,
    ) {
        for p in party {
            let viewer = Viewer::player(Some(*p));
            Self::timed(&mut self.summaries, || game.summary_for(Some(*p)));
            Self::timed(&mut self.actions, || game.actions_for(*p));
            Self::timed(&mut self.sheets, || {
                game.sheet_for("character", *p, None, viewer).unwrap()
            });
            Self::timed(&mut self.maps, || game.map_for(map, viewer).unwrap());
            Self::timed(&mut self.forms, || game.turn_forms(viewer));
            self.refreshes += 1;
        }
        let gm = Viewer::gm(None);
        Self::timed(&mut self.gm_forms, || {
            let lines = game.turn_forms(gm);
            let badges: Vec<_> = everyone
                .iter()
                .map(|id| {
                    let place = game.place_of(PlaceName::Token, *id, None, None, gm);
                    game.form_of(*id, place, gm)
                })
                .collect();
            (lines, badges)
        });
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "only means anything optimised")]
fn a_fight_in_the_crypt() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let start = Instant::now();
    let defs =
        charming_rpg_dsl::load_game(&private("systems/fifth"), &private("scenarios/fifth_crypt"))
            .unwrap_or_else(|f| panic!("{}", f.render()));
    let storage = SqliteStorage::create_file(&dir.join("crypt.db")).unwrap();
    let mut game = Game::create_seeded(defs, storage, Box::new(FixedClock(0)), 1).unwrap();
    // The crypt's GM is manual; the fight is timed with the rules playing
    // the foes' turns, as an automatic GM has them play, so their work is
    // in what is measured
    let mode = charming_rpg_dsl::model::GmMode::Auto;
    game.edit(Edit::Gm { mode }, None).unwrap();
    println!("loading and creating: {:?}", start.elapsed());

    let id = |g: &Game<SqliteStorage>, key: &str| g.world().by_key(key).unwrap().id;
    let party: Vec<EntityId> = PARTY.iter().map(|k| id(&game, k)).collect();
    let foes: Vec<EntityId> = FOES.iter().map(|k| id(&game, k)).collect();
    let map = id(&game, "crypt");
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
    everyone.extend(&foes);
    game.set_encounter(true, Some(everyone.clone())).unwrap();

    // Each of the party attacks a foe, or casts at one, if it can
    let foe_names = ["Goblin", "Skeleton", "Zombie"];
    let mut spent = Spent::default();
    let entries = game.timeline().unwrap().len();
    let start = Instant::now();
    for _ in 0..TURNS {
        let Some(who) = game.turn_of().first().copied() else {
            break;
        };
        if party.contains(&who) {
            let options = Spent::timed(&mut spent.choosing, || game.actions_for(who));
            let attack = options
                .into_iter()
                .find(|o| o.action != "help" && foe_names.iter().any(|n| o.label.contains(n)));
            if let Some(o) = attack {
                Spent::timed(&mut spent.acting, || {
                    game.submit_as(Some(who), &o.action, &o.inputs, Answerer::Player)
                        .unwrap()
                });
                spent.acted += 1;
                spent.refresh(&game, &party, &everyone, map);
            }
        }
        Spent::timed(&mut spent.ending_turns, || {
            game.end_turn(Some(who), Answerer::Gm).unwrap()
        });
        spent.turns += 1;
        spent.refresh(&game, &party, &everyone, map);
    }
    let fight = start.elapsed();
    println!(
        "the fight: {fight:?}, {} turns, {} actions, {} Timeline entries",
        spent.turns,
        spent.acted,
        game.timeline().unwrap().len() - entries
    );
    println!(
        "  the acting seat choosing {:?}, acting {:?}, ending turns (foes acting) {:?}",
        spent.choosing, spent.acting, spent.ending_turns
    );
    println!(
        "  {} seat refreshes: actions {:?}, sheets {:?}, maps {:?}, summaries {:?}, turn order lines {:?}",
        spent.refreshes, spent.actions, spent.sheets, spent.maps, spent.summaries, spent.forms
    );
    println!(
        "  the GM's turn order lines and tokens' badges, each refresh: {:?}",
        spent.gm_forms
    );
    // A page whose reads nothing changed is kept (see Pages kept in docs/engine/ticks.md)
    let pages = game.page_counts();
    println!("pages built {}, kept {}", pages.built, pages.kept);

    // What a different container for the world's entities would change
    let world = game.world().clone();
    let times = 200_u64;
    let start = Instant::now();
    for _ in 0..times {
        std::hint::black_box(world.clone());
    }
    println!(
        "copying the world, of {} entities: {:?}",
        world.entities.len(),
        start.elapsed() / u32::try_from(times).unwrap()
    );
    let start = Instant::now();
    for _ in 0..times {
        for key in PARTY.iter().chain(&FOES) {
            std::hint::black_box(world.by_key(key));
        }
    }
    println!(
        "finding an entity by key: {:?}",
        start.elapsed() / u32::try_from(times * 9).unwrap()
    );

    // What storing a tick costs: the world as it stands, with one entity
    // changed each time, committed to a file of its own as a tick is
    let mut storage = SqliteStorage::create_file(&dir.join("commits.db")).unwrap();
    storage.create(game.definition(), &world, &[]).unwrap();
    let mut changing = world.clone();
    let start = Instant::now();
    for n in 0..times {
        *changing.tick = n;
        storage
            .commit_tick(&changing, &[], Undo::Keep(n + 1, &world))
            .unwrap();
    }
    println!(
        "storing a tick, of {} entities: {:?}",
        world.entities.len(),
        start.elapsed() / u32::try_from(times).unwrap()
    );
}
