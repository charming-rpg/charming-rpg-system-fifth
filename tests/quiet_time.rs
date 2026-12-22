//! A stretch of time with nothing in it passes in one step, and the world
//! and the Timeline are exactly as if each unit had been passed on its own
//! (see Time passing in docs/engine/time.md): The Crypt and The Drowned Temple at
//! rest, with a timed status ending inside the stretch, a creature drowsy
//! or grappled so rules fire, a scheduled event, and a rule which reads the
//! time.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;

use charming_rpg_engine::Game;
use fifth::*;

fn temple() -> Game<MemoryStorage> {
    let defs = support::load_cached(
        &private("systems/fifth"),
        &private("scenarios/fifth_temple"),
    );
    Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap()
}

fn timed(game: &mut Game<MemoryStorage>, who: EntityId, status: &str, lasts: u64) {
    let edit = Edit::StartStatus {
        until: None,
        entity: who,
        status: status.into(),
        lasts: Some(lasts),
        anyway: false,
        source: None,
    };
    game.edit(edit, None).unwrap();
}

/// Plays `play` on two worlds made by `make`, one passing each unit on its
/// own and one jumping what is quiet, and says the same world and
/// Timeline, and the same ticks to undo to, came of both. Gives how many
/// units the second jumped.
fn both_ways(
    make: impl Fn() -> Game<MemoryStorage>,
    play: impl Fn(&mut Game<MemoryStorage>),
) -> u64 {
    let mut each = make();
    each.set_jumping(false);
    play(&mut each);
    let mut jumped = make();
    play(&mut jumped);
    assert_eq!(each.units_jumped(), 0);
    assert_eq!(each.world(), jumped.world(), "the world");
    assert_eq!(
        each.timeline().unwrap(),
        jumped.timeline().unwrap(),
        "the Timeline"
    );
    let (kept_each, kept_jumped) = (each.undoable().unwrap(), jumped.undoable().unwrap());
    assert_eq!(kept_each, kept_jumped, "the ticks to undo to");
    // Undone to the middle of what is kept, a world made by a jump
    let tick = kept_each[kept_each.len() / 2].tick;
    accepted(each.undo(tick).unwrap());
    accepted(jumped.undo(tick).unwrap());
    assert_eq!(each.world(), jumped.world(), "the world undone to {tick}");
    assert_eq!(
        each.timeline().unwrap(),
        jumped.timeline().unwrap(),
        "the Timeline after"
    );
    jumped.units_jumped()
}

fn rest_crypt(game: &mut Game<MemoryStorage>, units: u64) {
    automatic(game);
    accepted(game.advance_time_sure(units).unwrap());
}

#[test]
fn a_quiet_crypt_passes_in_one_step() {
    let jumped = both_ways(|| crypt(1), |g| rest_crypt(g, 1000));
    assert!(jumped > 990, "{jumped}");
}

#[test]
fn a_long_rest_in_the_crypt_is_as_it_was_passed_a_unit_at_a_time() {
    let jumped = both_ways(
        || crypt(1),
        |g| {
            automatic(g);
            let who = id(g, "brannoc");
            accepted(g.run_command("long_rest", &[who], BTreeMap::new()).unwrap());
        },
    );
    assert!(jumped > 4700, "{jumped}");
}

#[test]
fn a_status_ends_at_the_unit_it_would_have() {
    for lasts in [1, 300, 1000, 1001] {
        let jumped = both_ways(
            || crypt(1),
            |g| {
                let brannoc = id(g, "brannoc");
                timed(g, brannoc, "blessed", lasts);
                timed(g, id(g, "wren"), "mage_armored", 480);
                rest_crypt(g, 1000);
                assert_eq!(has(g, brannoc, "blessed"), lasts > 1000);
            },
        );
        assert!(jumped > 900 - lasts.min(900) / 2, "{lasts}: {jumped}");
    }
}

#[test]
fn the_temple_rests_with_mage_armor_running_out() {
    let jumped = both_ways(temple, |g| {
        let ilse = id(g, "ilse");
        timed(g, ilse, "mage_armored", 480);
        timed(g, id(g, "brannoc"), "blessed", 10);
        rest_crypt(g, 700);
        assert!(!has(g, ilse, "mage_armored"));
    });
    assert!(jumped > 600, "{jumped}");
}

/// Ilse casts Sleep on the goblin, which saves each round, then rests.
fn sleep_then_rest(game: &mut Game<MemoryStorage>) {
    let ilse = id(game, "ilse");
    let mut given = offer(game, ilse, "sleep", "Sleep");
    given.insert("level".to_string(), Input::of(&Value::whole(1)));
    let area = Point::whole(7, 3).unwrap();
    let burst = Input::Area {
        area,
        shape: None,
        version: None,
    };
    given.insert("burst".to_string(), burst);
    accepted(take(game, ilse, "sleep", given));
    pass_time(game);
    rest_crypt(game, 300);
}

#[test]
fn rules_which_fire_for_a_while_are_run_and_then_the_rest_jumps() {
    // Sleep's drowsy and asleep goblin, and a grapple slipping, have rules
    // which run as the rounds pass, and some seeds fail the saves
    for seed in 1..=6 {
        let jumped = both_ways(|| crypt(seed), sleep_then_rest);
        assert!(jumped > 250, "seed {seed}: {jumped}");
    }
    let jumped = both_ways(
        || crypt(7),
        |g| {
            start(g, id(g, "goblin_1"), "grappled");
            rest_crypt(g, 300);
            assert!(!has(g, id(g, "goblin_1"), "grappled"));
        },
    );
    assert!(jumped > 250, "{jumped}");
}

const SMALL: &str = r#"
system "s" {
  name    = "S"
  version = "1"
  time {
    unit   = "round"
    event  = round_passes
    action = 1
  }
}
entity_type "being" {
  attribute "TIRED" {
    type    = number
    default = 0
  }
}
entity_type "place" {}
event "round_passes" {}
event "wake" {}
action "nap" {
  label = "Nap"
  actor = being
  effect "schedule" {
    event  = wake
    target = self
    after  = 700
  }
}
rule "woken" {
  applies_to = being
  on         = wake
  effect "set" {
    attribute = self.TIRED
    value     = time.now
  }
}
RULES
scenario "sc" {
  name   = "Sc"
  system = s
  player = hero
  gm     = "auto"
}
entity "home" {
  type = place
}
entity "hero" {
  type     = being
  name     = "Hero"
  location = home
}
"#;

fn small(rules: &str) -> Game<MemoryStorage> {
    support::world(&SMALL.replace("RULES", rules), 3)
}

#[test]
fn a_scheduled_event_fires_at_the_unit_it_would_have() {
    let play = |g: &mut Game<MemoryStorage>| {
        support::act(g, "nap");
        accepted(g.advance_time_sure(1500).unwrap());
        let hero = id(g, "hero");
        assert_eq!(number(g, hero, "TIRED"), 700);
    };
    let jumped = both_ways(|| small(""), play);
    assert!(jumped > 1400, "{jumped}");
}

#[test]
fn a_rule_which_reads_the_time_is_run_each_unit() {
    let rules = r#"
rule "stir" {
  applies_to = being
  on         = round_passes
  when       = time.now == 300
  effect "set" {
    attribute = self.TIRED
    value     = 5
  }
}
"#;
    let jumped = both_ways(
        || small(rules),
        |g| {
            support::act(g, "nap");
            accepted(g.advance_time_sure(1000).unwrap());
            assert_eq!(number(g, id(g, "hero"), "TIRED"), 700);
        },
    );
    assert_eq!(jumped, 0);
}

#[test]
fn the_temple_rests_in_parts_as_it_would_at_once() {
    // Quiet units are passed in one step within a part, and a part ends
    // after any unit (see Time passing in docs/engine/time.md)
    let rest = |g: &mut Game<MemoryStorage>| {
        timed(g, id(g, "ilse"), "mage_armored", 480);
        timed(g, id(g, "brannoc"), "blessed", 10);
        automatic(g);
        g.advance_time_sure(700).unwrap()
    };
    let mut once = temple();
    accepted(rest(&mut once));
    let mut parts = temple();
    parts.set_parts(true);
    let began = rest(&mut parts);
    assert!(
        matches!(began, Outcome::Passing { amount: 700, .. }),
        "{began:?}"
    );
    let mut count = 0;
    while parts.passing().is_some() {
        let mut units = 0;
        let mut more = || {
            units += 1;
            units < 3
        };
        parts.pass_part(&mut more).unwrap();
        count += 1;
    }
    assert!(count > 1, "{count}");
    assert_eq!(once.world(), parts.world(), "the world");
    assert_eq!(
        once.timeline().unwrap(),
        parts.timeline().unwrap(),
        "the Timeline"
    );
    assert_eq!(
        once.storage().kept,
        parts.storage().kept,
        "the worlds kept for undo"
    );
    assert_eq!(once.units_jumped(), parts.units_jumped());
}
