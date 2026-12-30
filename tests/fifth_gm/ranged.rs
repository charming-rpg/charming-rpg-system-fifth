//! Attacks from afar, and their disadvantage.

use super::*;

/// The disadvantage a ranged attack's d20 had, from its roll.
fn attack_disadvantage(game: &Game<MemoryStorage>) -> u32 {
    last_roll(game, "attack")
        .flags
        .get("disadvantage")
        .copied()
        .unwrap_or(0)
}

/// Ranged Attacks in Close Combat (SRD 5.2.1): a spell attack within 5
/// feet of a foe who can see the caster and is not Incapacitated has
/// Disadvantage, and not otherwise.
#[test]
fn a_ranged_spell_attack_next_to_a_foe_has_disadvantage() {
    // Ilse, and the zombie beside her, then in reach of her but not beside
    let bolt = |near: bool, with: Option<&str>, blindsight: i64| {
        let mut game = crypt(1);
        let ilse = id(&game, "ilse");
        let zombie = id(&game, "zombie");
        set_level(&mut game, zombie, "BLINDSIGHT_BASE", blindsight);
        stand(&mut game, ilse, 4, 4);
        stand(&mut game, zombie, if near { 5 } else { 7 }, 4);
        if let Some(status) = with {
            start(&mut game, zombie, status);
        }
        let given = offer(&game, ilse, "ray_of_frost", "Ray of Frost at Zombie");
        accepted(take(&mut game, ilse, "ray_of_frost", given));
        attack_disadvantage(&game)
    };
    assert_eq!(bolt(true, None, 0), 1);
    assert_eq!(bolt(false, None, 0), 0);
    // One who cannot see her, or cannot act, does not trouble her
    assert_eq!(bolt(true, Some("blinded"), 0), 0);
    assert_eq!(bolt(true, Some("incapacitated"), 0), 0);
    // One who is Blinded and has Blindsight can see her
    assert_eq!(bolt(true, Some("blinded"), 10), 1);
}

/// The same for a ranged weapon, but not for a thrown one within 5 feet,
/// which is a melee attack.
#[test]
fn a_ranged_weapon_next_to_a_foe_has_disadvantage_but_a_thrown_one_does_not() {
    let shot = |weapon: &str, held: &str, near: bool| {
        let mut game = crypt(1);
        let wren = id(&game, "wren");
        let goblin = id(&game, "goblin_1");
        // Wren's sword to her pack, and the weapon into her hand
        let put = |game: &mut Game<MemoryStorage>, key: &str, holder: &str| {
            let it = id(game, key);
            let edit = Edit::Move {
                entity: it,
                to: wren,
                holder: Some(holder.into()),
            };
            game.edit(edit, None).unwrap();
        };
        put(&mut game, "wren_sword", "pack");
        put(&mut game, "wren_dagger", "pack");
        put(&mut game, weapon, held);
        stand(&mut game, wren, 4, 4);
        stand(&mut game, goblin, if near { 5 } else { 7 }, 4);
        let given = offer(&game, wren, "attack", "Attack Goblin");
        accepted(take(&mut game, wren, "attack", given));
        attack_disadvantage(&game)
    };
    assert_eq!(shot("wren_bow", "main_hand", true), 1);
    assert_eq!(shot("wren_bow", "main_hand", false), 0);
    // Her dagger, thrown from 5 feet away, is a melee attack
    assert_eq!(shot("wren_dagger", "main_hand", true), 0);
}

/// The Range weapon property (SRD 5.2.1): an attack beyond a weapon's normal
/// range, and within its long range, has Disadvantage. Wren's dagger is
/// thrown (20/60), so 25 feet away is beyond normal range, 15 feet is not,
/// and 5 feet is a melee attack.
#[test]
fn a_thrown_weapon_beyond_normal_range_has_disadvantage() {
    let throw = |squares: i64, status: Option<&str>| {
        let mut game = crypt(1);
        let wren = id(&game, "wren");
        let goblin = id(&game, "goblin_1");
        let sword = id(&game, "wren_sword");
        let edit = Edit::Move {
            entity: sword,
            to: wren,
            holder: Some("pack".into()),
        };
        game.edit(edit, None).unwrap();
        let dagger = id(&game, "wren_dagger");
        let edit = Edit::Move {
            entity: dagger,
            to: wren,
            holder: Some("main_hand".into()),
        };
        game.edit(edit, None).unwrap();
        stand(&mut game, wren, 2, 4);
        stand(&mut game, goblin, 2 + squares, 4);
        if let Some(status) = status {
            start(&mut game, goblin, status);
        }
        let given = offer(&game, wren, "attack", "Attack Goblin");
        accepted(take(&mut game, wren, "attack", given));
        let roll = last_roll(&game, "attack");
        let flag = |name: &str| roll.flags.get(name).copied().unwrap_or(0);
        (flag("disadvantage"), flag("advantage"), roll)
    };
    // 25 feet: beyond normal range, and Explain says why
    let (far, _, roll) = throw(5, None);
    assert_eq!(far, 1);
    assert!(roll.tags.iter().any(|t| t == "beyond_range"), "{roll:?}");
    // 15 feet, within normal range; 5 feet, a melee attack
    assert_eq!(throw(3, None).0, 0);
    assert_eq!(throw(1, None).0, 0);
    // Beyond normal range against a restrained foe: both flags, which cancel
    let (far, near, _) = throw(5, Some("restrained"));
    assert_eq!((far, near), (1, 1));
}

/// A weapon with the Thrown property can be thrown from either hand (SRD
/// 5.2.1): Wren, holding her sword and a dagger in the off hand, is offered
/// the throw at a goblin 25 feet away, with Disadvantage beyond the dagger's
/// normal range of 20, and not at one within 5 feet, where the sword serves.
#[test]
fn a_dagger_in_the_off_hand_is_thrown_at_a_foe_beyond_reach() {
    let throw = |squares: i64| {
        let mut game = crypt(1);
        let wren = id(&game, "wren");
        let goblin = id(&game, "goblin_1");
        let dagger = id(&game, "wren_dagger");
        let edit = Edit::Move {
            entity: dagger,
            to: wren,
            holder: Some("off_hand".into()),
        };
        game.edit(edit, None).unwrap();
        stand(&mut game, wren, 2, 4);
        stand(&mut game, goblin, 2 + squares, 4);
        let offered = labels(&game, wren, "throw_off_hand");
        (game, wren, offered)
    };
    let (mut game, wren, offered) = throw(5);
    assert!(
        offered.contains(&"Throw Dagger at Goblin warrior (+5)".to_string()),
        "{offered:?}"
    );
    let given = offer(
        &game,
        wren,
        "throw_off_hand",
        "Throw Dagger at Goblin warrior (",
    );
    accepted(take(&mut game, wren, "throw_off_hand", given));
    let roll = last_roll(&game, "attack");
    assert_eq!(roll.flags.get("disadvantage").copied().unwrap_or(0), 1);
    let (_, _, near) = throw(1);
    assert!(
        !near.contains(&"Throw Dagger at Goblin warrior (+5)".to_string()),
        "{near:?}"
    );
}

/// A monster's ranged attack has its own normal and long range: a wererat's
/// Hand Crossbow (30/120) has Disadvantage at 35 feet and not at 25.
#[test]
fn a_monsters_ranged_attack_beyond_normal_range_has_disadvantage() {
    let shoot = |squares: i64| {
        let mut game = crypt(1);
        let monster = bring(&mut game, "wererat", 3, 3);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 3 + squares, 3);
        let given = offer(
            &game,
            monster,
            "wererat_hand_crossbow",
            "Hand Crossbow Brannoc",
        );
        game.submit_as(Some(monster), "wererat_hand_crossbow", &given, Answerer::Gm)
            .unwrap();
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        attack_disadvantage(&game)
    };
    assert_eq!(shoot(7), 1);
    assert_eq!(shoot(5), 0);
}
