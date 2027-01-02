//! Acid, Alchemist's Fire, Holy Water and a Net, thrown.

use super::*;

/// One of the thing in `who`'s pack, and the goblins' side a few feet off.
fn holding(seed: u64, thing: &str) -> (Game<MemoryStorage>, EntityId) {
    let mut game = crypt(seed);
    let wren = id(&game, "wren");
    let item = Value::block(charming_rpg_dsl::model::BlockKind::Definition, thing);
    accepted(
        game.run_command("give_item", &[wren], [("item".into(), item)].into())
            .unwrap(),
    );
    (game, wren)
}

fn made_of(game: &Game<MemoryStorage>, definition: &str) -> usize {
    (game.world().entities.iter())
        .filter(|e| e.definition.as_deref() == Some(definition))
        .count()
}

/// Throws it at the target.
fn hurl(game: &mut Game<MemoryStorage>, who: EntityId, thing: &str, at: EntityId) {
    let mut given = offer(game, who, "throw_gear", &format!("Throw {thing} "));
    given.insert("target".to_string(), Input::Entity(at));
    accepted(take(game, who, "throw_gear", given));
}

/// Throws it at the target, and says whether the target saved.
fn throw(game: &mut Game<MemoryStorage>, who: EntityId, thing: &str, at: EntityId) -> bool {
    hurl(game, who, thing, at);
    let log = said(game);
    let save = (log.iter().rev())
        .find(|l| l.contains(" saves: ") || l.contains(" fails: "))
        .unwrap_or_else(|| panic!("{log:?}"));
    save.contains(" saves: ")
}

/// Each on a save and on a failure, by as many seeds as show both: 2d6 acid,
/// 1d4 fire and burning, and nothing on a save. The flask is used up.
#[test]
fn a_flask_harms_on_a_failed_save_and_is_used_up() {
    for (key, name, dice) in [
        ("acid", "Acid", "2d6"),
        ("alchemists_fire", "Alchemist's fire", "1d4"),
    ] {
        let (mut saved, mut failed) = (0, 0);
        for seed in 1..=12 {
            let (mut game, wren) = holding(seed, key);
            let goblin = id(&game, "goblin_1");
            stand(&mut game, wren, 5, 3);
            let hp = number(&game, goblin, "HP");
            if throw(&mut game, wren, name, goblin) {
                saved += 1;
                assert_eq!(number(&game, goblin, "HP"), hp, "{key} {seed}");
                assert!(!has(&game, goblin, "burning"), "{key} {seed}");
            } else {
                failed += 1;
                assert!(number(&game, goblin, "HP") < hp, "{key} {seed}");
                assert!(damage_dice(&game).iter().any(|d| d.contains(dice)), "{key}");
                assert_eq!(has(&game, goblin, "burning"), key == "alchemists_fire");
            }
            assert_eq!(made_of(&game, key), 0, "{key} {seed}");
        }
        assert!(saved > 0 && failed > 0, "{key}: {saved} {failed}");
    }
}

/// Holy Water harms an undead creature, and not a goblin.
#[test]
fn holy_water_harms_only_a_fiend_or_an_undead() {
    for (foe, name, x, y, harmed) in [
        ("skeleton", "Skeleton", 10, 4, true),
        ("goblin_1", "Goblin", 5, 3, false),
    ] {
        let mut failed = 0;
        for seed in 1..=12 {
            let (mut game, wren) = holding(seed, "holy_water");
            let foe = id(&game, foe);
            stand(&mut game, wren, x, y);
            let hp = number(&game, foe, "HP");
            if !throw(&mut game, wren, "Holy water", foe) {
                failed += 1;
                assert_eq!(number(&game, foe, "HP") < hp, harmed, "{name} {seed}");
            }
        }
        assert!(failed > 0, "{name}");
    }
}

/// A net restrains until the creature escapes, lies where it is and can't be
/// picked up while it holds it.
#[test]
fn a_net_restrains_until_its_target_escapes() {
    let (mut caught, mut missed) = (0, 0);
    for seed in 1..=12 {
        let (mut game, wren) = holding(seed, "net");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, wren, 6, 3);
        if throw(&mut game, wren, "Net", goblin) {
            missed += 1;
            assert!(!has(&game, goblin, "restrained"), "{seed}");
            assert_eq!(labels(&game, wren, "pick_up").len(), 1, "{seed}");
            continue;
        }
        caught += 1;
        assert!(has(&game, goblin, "restrained"), "{seed}");
        assert!(labels(&game, wren, "pick_up").is_empty(), "{seed}");
        for _ in 0..40 {
            if !has(&game, goblin, "netted") {
                break;
            }
            let set = Edit::Set {
                entity: goblin,
                attribute: "ACTIONS".into(),
                value: Value::whole(1),
            };
            game.edit(set, None).unwrap();
            assert_eq!(labels(&game, goblin, "escape_net").len(), 1, "{seed}");
            let pull = offer(&game, goblin, "escape_net", "Escape the net");
            accepted(
                game.submit_as(Some(goblin), "escape_net", &pull, Answerer::Gm)
                    .unwrap(),
            );
        }
        assert!(!has(&game, goblin, "netted"), "{seed}");
        assert!(!has(&game, goblin, "restrained"), "{seed}");
        assert_eq!(labels(&game, wren, "pick_up").len(), 1, "{seed}");
    }
    assert!(caught > 0 && missed > 0, "{caught} {missed}");
}

/// A net is taken back from a creature which died in it.
#[test]
fn a_net_is_picked_up_from_the_dead() {
    let mut caught = 0;
    for seed in 1..=6 {
        let (mut game, wren) = holding(seed, "net");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, wren, 6, 3);
        if !throw(&mut game, wren, "Net", goblin) {
            caught += 1;
            assert!(labels(&game, wren, "pick_up").is_empty(), "{seed}");
            start(&mut game, goblin, "dead");
            assert!(
                labels(&game, wren, "pick_up")
                    .iter()
                    .any(|l| l.contains("Net")),
                "{seed}"
            );
        }
    }
    assert!(caught > 0);
}

/// One beside a netted friend may free them, and one further off may not.
#[test]
fn a_friend_within_5_feet_frees_the_netted() {
    let mut freed = 0;
    for seed in 1..=12 {
        let (mut game, wren) = holding(seed, "net");
        let goblin = id(&game, "goblin_1");
        let friend = id(&game, "goblin_2");
        stand(&mut game, wren, 6, 3);
        if throw(&mut game, wren, "Net", goblin) {
            continue;
        }
        assert!(labels(&game, friend, "escape_net").is_empty(), "{seed}");
        stand(&mut game, friend, 8, 3);
        let pull = offer(&game, friend, "escape_net", "Free Goblin");
        accepted(
            game.submit_as(Some(friend), "escape_net", &pull, Answerer::Gm)
                .unwrap(),
        );
        if !has(&game, goblin, "netted") {
            freed += 1;
            assert!(!has(&game, goblin, "restrained"), "{seed}");
        }
    }
    assert!(freed > 0);
}

/// A Huge creature is never held by a net.
#[test]
fn a_net_does_not_hold_a_huge_creature() {
    for seed in 1..=6 {
        let (mut game, wren) = holding(seed, "net");
        let ape = bring(&mut game, "giant_ape", 7, 5);
        stand(&mut game, wren, 6, 3);
        hurl(&mut game, wren, "Net", ape);
        assert!(!has(&game, ape, "restrained"), "{seed}");
    }
}

/// Throwing one takes the place of one attack: with Extra Attack there is
/// another to make, by a weapon or another flask, for the one action.
#[test]
fn throwing_gear_takes_the_place_of_one_attack() {
    for (class, left) in [(None, 0), (Some("fighter"), 1)] {
        let (mut game, wren) = holding(1, "acid");
        if let Some(class) = class {
            take_class(&mut game, wren, class, 5);
        }
        let goblin = id(&game, "goblin_1");
        stand(&mut game, wren, 5, 3);
        accepted(game.set_encounter(true, Some(vec![wren, goblin])).unwrap());
        while !game.turn_of().contains(&wren) {
            next_turn(&mut game);
        }
        throw(&mut game, wren, "Acid", goblin);
        assert_eq!(number(&game, wren, "ACTIONS"), 0);
        assert_eq!(number(&game, wren, "ATTACKS_LEFT"), left);
    }
}
