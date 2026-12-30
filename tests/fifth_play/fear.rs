//! Fear (SRD 5.2.1): what a creature drops, how it flees, and the save it
//! makes once it is out of its caster's sight.

use super::*;

/// Corvin, a sorcerer of the 5th level with Fear, in a seat of his own.
const CORVIN: &str = r#"
entity "corvin" {
  type         = character
  name         = "Corvin"
  location     = crypt
  at           = point(6, 3)
  CHA_BASE     = 20
  LEVEL        = 5
  SORCERER_LEVEL = 5
  SLOTS        = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities    = [fear]
}
"#;

const SEAT_CORVIN: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, corvin]",
);

fn corvin_game(seed: u64) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(CORVIN, SEAT_CORVIN, "fear");
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

/// Corvin casts Fear towards a cell.
fn cast_fear(game: &mut Game<MemoryStorage>, x: i64, y: i64) {
    let corvin = id(game, "corvin");
    let mut given = offer(game, corvin, "cast_fear", "Fear");
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    area_at(&mut given, x, y);
    accepted(take(game, corvin, "cast_fear", given));
}

/// A game in which `ready` has brought a creature, which has failed its save
/// against Fear, and it is about to have its first turn.
fn afraid(
    from: u64,
    ready: impl Fn(&mut Game<MemoryStorage>) -> EntityId,
) -> (u64, Game<MemoryStorage>, EntityId, EntityId) {
    for seed in from..from + 60 {
        let mut game = corvin_game(seed);
        let (corvin, foe) = (id(&game, "corvin"), ready(&mut game));
        cast_fear(&mut game, 6, 5);
        if has(&game, foe, "fear_terror") {
            assert!(has(&game, foe, "frightened"));
            return (seed, game, corvin, foe);
        }
    }
    panic!("never afraid");
}

/// Takes no opportunity attack on a creature which flees as its turn begins.
fn let_it_go(game: &mut Game<MemoryStorage>, mut outcome: Outcome) {
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(false, Answerer::Gm).unwrap();
    }
    accepted(outcome);
}

/// Ends the turn, or lets time pass where there is none.
fn on(game: &mut Game<MemoryStorage>) {
    let outcome = match game.turn_of().first() {
        Some(whose) => game.end_turn(Some(*whose), Answerer::Gm).unwrap(),
        None => game.approve_time_sure().unwrap(),
    };
    let_it_go(game, outcome);
}

/// Starts a fight between two.
fn fight(game: &mut Game<MemoryStorage>, corvin: EntityId, foe: EntityId) {
    let outcome = game.set_encounter(true, Some(vec![corvin, foe])).unwrap();
    let_it_go(game, outcome);
}

/// Goes on to a creature's own turn.
fn on_to(game: &mut Game<MemoryStorage>, who: EntityId) {
    let mut turns = 0;
    while game.turn_of().first() != Some(&who) {
        on(game);
        turns += 1;
        assert!(turns < 5, "its turn never came");
    }
}

/// Starts a fight between the two, and goes on to the creature's own turn.
fn to_its_turn(game: &mut Game<MemoryStorage>, corvin: EntityId, foe: EntityId) {
    fight(game, corvin, foe);
    on_to(game, foe);
}

/// The Wisdom saves of one creature: whether each had Advantage, and whether
/// it succeeded.
fn wisdom_saves(game: &Game<MemoryStorage>, who: EntityId) -> Vec<(bool, bool)> {
    game.timeline()
        .unwrap()
        .iter()
        .filter(|e| e.target == Some(who))
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "wis_save") => {
                let advantage = record.flags.get("advantage").copied().unwrap_or(0) > 0;
                Some((advantage, record.succeeded.unwrap()))
            }
            _ => None,
        })
        .collect()
}

fn cells_apart(game: &Game<MemoryStorage>, a: EntityId, b: EntityId) -> i64 {
    let (a, b) = (
        game.world().position(a).unwrap(),
        game.world().position(b).unwrap(),
    );
    let whole = |d: charming_rpg_dsl::decimal::Decimal| d.to_int().unwrap();
    (whole(a.x) - whole(b.x))
        .abs()
        .max((whole(a.y) - whole(b.y)).abs())
}

/// "A Frightened creature takes the Dash action and moves away from you by the
/// safest route on each of its turns": its movement and its action are spent,
/// and its Bonus Action is its own.
#[test]
fn a_creature_in_fear_flees_on_each_of_its_turns() {
    let (_, mut game, corvin, ogre) = afraid(1, |game| bring(game, "ogre", 6, 5));
    let before = cells_apart(&game, corvin, ogre);
    to_its_turn(&mut game, corvin, ogre);
    assert!(cells_apart(&game, corvin, ogre) > before);
    assert_eq!(number(&game, ogre, "ACTIONS"), 0);
    assert_eq!(number(&game, ogre, "MOVE_LEFT"), 0);
    assert_eq!(number(&game, ogre, "BONUS_ACTIONS"), 1);
    assert!(
        game.event_log()
            .iter()
            .any(|l| l.contains("flees from Corvin in fear")),
        "{:?}",
        game.event_log()
    );
    // Again on its next turn, from beside him: he follows it, so that it is in
    // his sight as its turn ends, and makes no save
    let at = game.world().position(ogre).unwrap();
    let beside = |d: charming_rpg_dsl::decimal::Decimal| d.to_int().unwrap();
    stand(&mut game, corvin, beside(at.x) - 1, beside(at.y));
    on(&mut game);
    assert!(!has(&game, ogre, "fear_fleeing"), "only its own turn");
    stand(&mut game, corvin, 6, 3);
    stand(&mut game, ogre, 6, 5);
    on_to(&mut game, ogre);
    assert!(cells_apart(&game, corvin, ogre) > 2);
}

/// "unless there is nowhere to move": in a corner, its turn is its own.
#[test]
fn a_cornered_creature_in_fear_keeps_its_action() {
    let (_, mut game, corvin, ogre) = afraid(1, |game| bring(game, "ogre", 6, 5));
    // Two steps at most, and each of them nearer to him
    set_level(&mut game, ogre, "SPEED_BASE", 5);
    stand(&mut game, corvin, 3, 3);
    stand(&mut game, ogre, 0, 0);
    to_its_turn(&mut game, corvin, ogre);
    assert_eq!(game.world().position(ogre), Point::whole(0, 0));
    assert!(!has(&game, ogre, "fear_fleeing"));
    assert_eq!(number(&game, ogre, "ACTIONS"), 1);
}

/// "If the creature ends its turn in a space where it doesn't have line of
/// sight to you, the creature makes a Wisdom saving throw. On a successful
/// save, the spell ends on that creature." In plain sight it makes none.
#[test]
fn a_creature_in_fear_saves_only_out_of_its_casters_sight() {
    let (mut ended, mut stayed) = (false, false);
    let mut from = 1;
    while !(ended && stayed) {
        assert!(from < 200, "ended {ended}, stayed {stayed}");
        let (seed, mut game, corvin, ogre) = afraid(from, |game| {
            let ogre = bring(game, "ogre", 6, 5);
            set_level(game, ogre, "WIS_BASE", 16);
            ogre
        });
        from = seed + 1;
        to_its_turn(&mut game, corvin, ogre);
        // In sight at the end of its turn: no save
        stand(&mut game, corvin, 8, 0);
        stand(&mut game, ogre, 8, 2);
        on(&mut game);
        assert_eq!(wisdom_saves(&game, ogre).len(), 1, "in plain sight");
        assert!(has(&game, ogre, "frightened"));
        on_to(&mut game, ogre);
        // Behind the wall between the two halves of the crypt
        stand(&mut game, corvin, 8, 0);
        stand(&mut game, ogre, 9, 0);
        on(&mut game);
        let saves = wisdom_saves(&game, ogre);
        assert_eq!(saves.len(), 2, "out of sight");
        assert_eq!(has(&game, ogre, "frightened"), !saves[1].1);
        assert_eq!(has(&game, ogre, "fear_terror"), !saves[1].1);
        if saves[1].1 {
            ended = true;
        } else {
            stayed = true;
        }
    }
}

/// A creature which fails the save must "drop whatever it is holding", on the
/// ground at its feet, though it cannot be Frightened, as a mummy cannot. One
/// which succeeds keeps it.
#[test]
fn fear_has_a_creature_drop_what_it_holds() {
    for (kind, frightened) in [("ogre", true), ("mummy", false)] {
        let (mut dropped, mut kept) = (false, false);
        for seed in 1..=60 {
            let mut game = corvin_game(seed);
            let foe = bring(&mut game, kind, 6, 5);
            hold(&mut game, foe, "spear", "main_hand");
            let spear = id(&game, "spear_held");
            cast_fear(&mut game, 6, 5);
            let place = game.world().entity(spear).unwrap().location.clone();
            let lies_in = place.as_ref().unwrap().parent();
            if wisdom_saves(&game, foe)[0].1 {
                assert_eq!(lies_in, foe, "{kind} keeps it");
                kept = true;
            } else {
                assert_eq!(lies_in, id(&game, "crypt"), "{kind} drops it");
                assert_eq!(game.world().position(spear), game.world().position(foe));
                assert_eq!(has(&game, foe, "frightened"), frightened);
                assert_eq!(has(&game, foe, "fear_terror"), frightened);
                dropped = true;
            }
            if dropped && kept {
                break;
            }
        }
        assert!(dropped && kept, "{kind}: dropped {dropped}, kept {kept}");
    }
}

/// Brave gives Advantage on saves "to avoid or end the Frightened condition":
/// Fear's first save, and the one out of sight.
#[test]
fn a_brave_halfling_has_advantage_on_each_of_fears_saves() {
    let (_, mut game, corvin, wren) = afraid(1, |game| {
        let wren = id(game, "wren");
        stand(game, wren, 6, 5);
        wren
    });
    to_its_turn(&mut game, corvin, wren);
    stand(&mut game, corvin, 8, 0);
    stand(&mut game, wren, 9, 0);
    on(&mut game);
    let advantage: Vec<bool> = wisdom_saves(&game, wren).iter().map(|s| s.0).collect();
    assert_eq!(advantage, [true, true]);
}

/// Under an automatic GM, the monsters' tactics leave the turn to the spell:
/// a wolf beside Corvin flees, and neither bites him nor comes back.
#[test]
fn a_monster_in_fear_does_not_attack_on_the_turn_the_rules_take() {
    let (_, mut game, corvin, wolf) = afraid(1, |game| bring(game, "wolf", 6, 4));
    fight(&mut game, corvin, wolf);
    // Round to Corvin's turn, with the wolf beside him, and then the wolf's,
    // which the rules take
    on_to(&mut game, corvin);
    stand(&mut game, corvin, 6, 3);
    stand(&mut game, wolf, 6, 4);
    automatic(&mut game);
    let before = game.event_log().len();
    on(&mut game);
    if !game.turn_of().contains(&corvin) {
        on(&mut game);
    }
    let log = game.event_log().split_off(before);
    let said = |words: &str| log.iter().any(|l| l.contains(words));
    assert!(said("flees from Corvin in fear"), "{log:?}");
    assert!(!said("closes in") && !said("wolf attacks"), "{log:?}");
    assert!(cells_apart(&game, corvin, wolf) > 1, "{log:?}");
}
