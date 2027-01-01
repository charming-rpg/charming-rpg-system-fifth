//! The spells which charm one creature (SRD 5.2.1): what ends them, and when
//! the save against them has Advantage.

use super::*;
use charming_rpg_dsl::model::GameDefinition;
use std::sync::LazyLock;

/// Lyra, a bard of the 17th level with these spells and a slot of each level,
/// in a seat of her own. Her game is read once, and made afresh for each seed.
fn lyra_charming(seed: u64) -> (Game<MemoryStorage>, EntityId) {
    static DEFS: LazyLock<GameDefinition> = LazyLock::new(|| {
        let lyra = r#"
entity "lyra" {
  type       = character
  name       = "Lyra"
  location   = crypt
  at         = point(4, 3)
  LEVEL      = 17
  BARD_LEVEL = 17
  CHA_BASE   = 16
  SLOTS      = [1, 1, 1, 1, 1, 1, 1, 1, 1]
  abilities  = [charm_person, charm_monster, dominate_beast, dominate_monster, dominate_person]
}
"#;
        crypt_defs_with(lyra, ("crypt", "crypt"), "lyra_charming")
    });
    let game = Game::create_seeded(
        DEFS.clone(),
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap();
    let lyra = id(&game, "lyra");
    (game, lyra)
}

/// Brings a creature beside Wren, with hit points to spare.
fn sturdy(game: &mut Game<MemoryStorage>, definition: &str) -> EntityId {
    let wren = id(game, "wren");
    stand(game, wren, 7, 3);
    let it = bring(game, definition, 6, 3);
    set_level(game, it, "HP_MAX", 500);
    set_level(game, it, "HP", 500);
    it
}

/// Lyra casts a spell on one creature, with a slot of this level.
fn cast_on(game: &mut Game<MemoryStorage>, lyra: EntityId, spell: &str, level: i64, on: EntityId) {
    let action = format!("cast_{spell}");
    let mut cast = offer(game, lyra, &action, "");
    cast.insert("level".to_string(), Input::of(&Value::whole(level)));
    cast.insert("targets".to_string(), Input::List(vec![Input::Entity(on)]));
    accepted(take(game, lyra, &action, cast));
}

/// Strikes until a blow lands.
fn hit(game: &mut Game<MemoryStorage>, who: EntityId, name: &str, on: EntityId) {
    let hp = number(game, on, "HP");
    for _ in 0..40 {
        set_level(game, who, "ACTIONS", 1);
        strike(game, who, name);
        if number(game, on, "HP") < hp {
            return;
        }
    }
    panic!("{name} was never hit");
}

/// Dominate Beast, Monster and Person (SRD 5.2.1): "Whenever the target takes
/// damage, it repeats the save, ending the spell on itself on a success." Each
/// save is one against being Charmed, and at the caster's DC.
#[test]
fn a_dominated_creature_saves_again_each_time_it_is_hurt() {
    for (spell, level, name) in [
        ("dominate_beast", 4, "wolf"),
        ("dominate_monster", 8, "goblin_boss"),
        ("dominate_person", 5, "bandit"),
    ] {
        let (mut held, mut freed) = (0, 0);
        for seed in 1..=60 {
            let (mut game, lyra) = lyra_charming(seed);
            let (wren, it) = (id(&game, "wren"), sturdy(&mut game, name));
            cast_on(&mut game, lyra, spell, level, it);
            let first = last_roll(&game, "wis_save");
            assert!(first.tags.iter().any(|t| t == "vs_charmed"), "{spell}");
            assert_eq!(has(&game, it, "charmed"), !first.succeeded.unwrap());
            assert_eq!(has(&game, it, "dominated"), !first.succeeded.unwrap());
            if first.succeeded.unwrap() {
                continue;
            }
            let saves = wis_saves(&game).len();
            hit(&mut game, wren, name, it);
            assert_eq!(wis_saves(&game).len(), saves + 1, "{spell}, seed {seed}");
            let again = last_roll(&game, "wis_save");
            assert!(again.tags.iter().any(|t| t == "vs_charmed"), "{spell}");
            let free = again.succeeded.unwrap();
            assert_eq!(has(&game, it, "charmed"), !free, "{spell}, seed {seed}");
            assert_eq!(has(&game, it, "dominated"), !free, "{spell}, seed {seed}");
            if free {
                freed += 1;
            } else {
                held += 1;
            }
            if held > 0 && freed > 0 {
                break;
            }
        }
        assert!(held > 0 && freed > 0, "{spell}: {held} held, {freed} freed");
    }
}

/// The spell lasts as its caster concentrates, and ends with the condition it
/// gives, as when it is taken away: one does not outlast the other.
#[test]
fn a_dominations_charm_ends_with_it_and_it_with_the_charm() {
    for ends in ["concentration", "charm"] {
        let done = (1..=60).any(|seed| {
            let (mut game, lyra) = lyra_charming(seed);
            let it = sturdy(&mut game, "bandit");
            cast_on(&mut game, lyra, "dominate_person", 5, it);
            if !has(&game, it, "dominated") {
                return false;
            }
            if ends == "concentration" {
                accepted(game.advance_time_sure(9).unwrap());
                assert!(has(&game, it, "charmed"));
                accepted(game.advance_time_sure(1).unwrap());
            } else {
                let end = Edit::EndStatus {
                    entity: it,
                    status: "charmed".into(),
                };
                game.edit(end, None).unwrap();
            }
            assert!(!has(&game, it, "charmed"), "{ends}");
            assert!(!has(&game, it, "dominated"), "{ends}");
            true
        });
        assert!(done, "the bandit always saved");
    }
}

/// Charm Person and Charm Monster (SRD 5.2.1): the target is Charmed "until the
/// spell ends or until you or your allies damage it". A blow from a goblin,
/// who is no ally of Lyra's, leaves a neutral bandit Charmed. One from Wren, or
/// Lyra's own, ends it.
#[test]
fn a_charm_ends_as_its_caster_or_an_ally_hurts_the_charmed() {
    for (spell, level, by) in [
        ("charm_person", 1, "wren"),
        ("charm_monster", 4, "wren"),
        ("charm_person", 1, "lyra"),
    ] {
        let done = (1..=60).any(|seed| {
            let (mut game, lyra) = lyra_charming(seed);
            let it = sturdy(&mut game, "bandit");
            let neutral = Edit::Set {
                entity: it,
                attribute: "SIDE".into(),
                value: Value::String("neutral".into()),
            };
            game.edit(neutral, None).unwrap();
            cast_on(&mut game, lyra, spell, level, it);
            let save = last_roll(&game, "wis_save");
            assert!(save.tags.iter().any(|t| t == "vs_charmed"), "{spell}");
            if save.succeeded.unwrap() {
                return false;
            }
            let goblin = id(&game, "goblin_1");
            stand(&mut game, goblin, 6, 2);
            hit(&mut game, goblin, "bandit", it);
            assert!(has(&game, it, "charmed"), "{spell}: no ally of hers");
            let who = id(&game, by);
            stand(&mut game, who, 5, 3);
            hit(&mut game, who, "bandit", it);
            assert!(!has(&game, it, "charmed"), "{spell}, hurt by {by}");
            assert!(!has(&game, it, "spell_charmed"), "{spell}, hurt by {by}");
            true
        });
        assert!(done, "{spell}: the bandit always saved");
    }
}

/// Each of the spells which charm one creature (SRD 5.2.1) gives Advantage on
/// its save "if you or your allies are fighting it", and only then.
#[test]
fn a_creature_being_fought_saves_with_advantage_against_a_charm() {
    for (spell, level, name) in [
        ("charm_person", 1, "bandit"),
        ("charm_monster", 4, "wolf"),
        ("dominate_beast", 4, "wolf"),
        ("dominate_monster", 8, "wolf"),
        ("dominate_person", 5, "bandit"),
    ] {
        for (side, fight, dice) in [
            ("monsters", false, "1d20"),
            ("monsters", true, "2d20kh1"),
            ("neutral", true, "1d20"),
        ] {
            let (mut game, lyra) = lyra_charming(1);
            let it = sturdy(&mut game, name);
            let on_side = Edit::Set {
                entity: it,
                attribute: "SIDE".into(),
                value: Value::String(side.into()),
            };
            game.edit(on_side, None).unwrap();
            if fight {
                accepted(game.set_encounter(true, Some(vec![lyra, it])).unwrap());
                for _ in 0..4 {
                    if game.turn_of().contains(&lyra) {
                        break;
                    }
                    next_turn(&mut game);
                }
                assert!(game.turn_of().contains(&lyra));
            }
            cast_on(&mut game, lyra, spell, level, it);
            let save = last_roll(&game, "wis_save");
            assert_eq!(save.notation, dice, "{spell}, {side}, in a fight: {fight}");
        }
    }
}

/// Dominate Beast, Monster and Person (SRD 5.2.1): "Your Concentration can last
/// longer with a spell slot of level" one above, 10 minutes, two above, 1 hour,
/// or three and more, 8 hours; Dominate Monster's hour is 8 with the 9th.
#[test]
fn a_higher_slot_dominates_for_longer() {
    for (spell, name, lasts) in [
        (
            "dominate_beast",
            "wolf",
            vec![(4, 10), (5, 100), (6, 600), (7, 4800), (9, 4800)],
        ),
        ("dominate_monster", "wolf", vec![(8, 600), (9, 4800)]),
        (
            "dominate_person",
            "bandit",
            vec![(5, 10), (6, 100), (7, 600), (8, 4800), (9, 4800)],
        ),
    ] {
        for (level, rounds) in lasts {
            let done = (1..=60).any(|seed| {
                let (mut game, lyra) = lyra_charming(seed);
                let it = sturdy(&mut game, name);
                cast_on(&mut game, lyra, spell, level, it);
                if !has(&game, it, "dominated") {
                    return false;
                }
                accepted(game.advance_time_sure(rounds - 1).unwrap());
                assert!(has(&game, it, "dominated"), "{spell} at {level}: too short");
                accepted(game.advance_time_sure(1).unwrap());
                assert!(!has(&game, it, "dominated"), "{spell} at {level}: too long");
                true
            });
            assert!(done, "{spell} at {level}: the {name} always saved");
        }
    }
}
