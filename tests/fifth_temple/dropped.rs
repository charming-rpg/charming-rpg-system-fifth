//! Things thrown, dropped and picked up.

use super::*;

/// A thrown weapon leaves the hand and lands at the target's cell, hit or
/// miss, and another of its kind is drawn in its place; with none left no
/// throw is offered. Picked up again, it can be thrown (SRD 5.2.1, Thrown:
/// "you can draw that weapon as part of the attack").
#[test]
fn a_thrown_dagger_lands_by_the_target_and_is_picked_up_again() {
    let mut game = temple();
    let (wren, guard) = (id(&game, "wren"), id(&game, "temple_guard_1"));
    put(&mut game, wren, "temple", 11, 10);
    assert_eq!(held_in(&game, wren, "off_hand"), ["dagger"]);
    assert_eq!(
        held_in(&game, wren, "pack")
            .iter()
            .filter(|d| *d == "dagger")
            .count(),
        1
    );
    // The first throw draws the dagger in her pack to the hand
    let throw = offer(
        &game,
        wren,
        "throw_off_hand",
        &format!("Throw Dagger at {}", "Temple guard"),
    );
    accepted(take(&mut game, wren, "throw_off_hand", throw));
    pass_time(&mut game);
    assert_eq!(lying(&game, "dagger"), [(13, 10)]);
    assert_eq!(held_in(&game, wren, "off_hand"), ["dagger"]);
    // The second leaves her none
    let throw = offer(
        &game,
        wren,
        "throw_off_hand",
        "Throw Dagger at Temple guard",
    );
    accepted(take(&mut game, wren, "throw_off_hand", throw));
    pass_time(&mut game);
    assert_eq!(lying(&game, "dagger"), [(13, 10), (13, 10)]);
    assert!(held_in(&game, wren, "off_hand").is_empty());
    assert!(labels(&game, wren, "throw_off_hand").is_empty());
    // She walks over and picks one up, and can throw it again
    let _ = guard;
    put(&mut game, wren, "temple", 12, 10);
    let pick = offer(&game, wren, "pick_up", "Pick up Dagger");
    accepted(take(&mut game, wren, "pick_up", pick));
    assert_eq!(lying(&game, "dagger"), [(13, 10)]);
    let wield = offer(&game, wren, "wield", "Wield Dagger");
    accepted(take(&mut game, wren, "wield", wield));
    put(&mut game, wren, "temple", 11, 10);
    assert!(!labels(&game, wren, "attack").is_empty());
}

/// A monster drops what it holds or carries, and a character picks it up.
#[test]
fn a_creature_drops_an_item_and_a_character_picks_it_up() {
    let mut game = temple();
    let (wren, guard) = (id(&game, "wren"), id(&game, "temple_guard_1"));
    // Give the guard something to drop: Wren's dagger from her pack
    let dagger = game
        .world()
        .entities
        .into_iter()
        .find(|e| {
            e.definition.as_deref() == Some("dagger")
                && e.location
                    .as_ref()
                    .is_some_and(|l| l.parent() == wren && l.holder() == Some("pack"))
        })
        .unwrap()
        .id;
    game.edit(
        Edit::Move {
            entity: dagger,
            to: guard,
            holder: Some("pack".into()),
        },
        None,
    )
    .unwrap();
    put(&mut game, wren, "temple", 12, 10);
    let drop = offer(&game, guard, "drop", "Drop Dagger");
    accepted(take(&mut game, guard, "drop", drop));
    assert_eq!(lying(&game, "dagger"), [(13, 10)]);
    let pick = offer(&game, wren, "pick_up", "Pick up Dagger");
    accepted(take(&mut game, wren, "pick_up", pick));
    assert!(lying(&game, "dagger").is_empty());
}

/// A weapon dropped or picked up between the attacks of an Attack action
/// costs no object interaction, one to each attack made (SRD 5.2.1, Attack:
/// "You can either equip or unequip one weapon when you make an attack as
/// part of this action... Unequipping a weapon includes... dropping it");
/// before the attack it takes the turn's one, and a second the Utilize
/// action.
#[test]
fn a_weapon_dropped_or_picked_up_in_an_attack_costs_no_interaction() {
    let mut game = temple();
    let wren = id(&game, "wren");
    put(&mut game, wren, "temple", 12, 10);
    accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
    // Before an attack, a drop is the turn's free interaction
    assert!(labels(&game, wren, "drop").contains(&"Drop Dagger".to_string()));
    let attack = offer(&game, wren, "attack", "Attack Temple guard");
    accepted(take(&mut game, wren, "attack", attack));
    // After it, dropping a weapon is part of the attack
    let drop = offer(&game, wren, "drop", "Drop Dagger (as part of the attack)");
    accepted(take(&mut game, wren, "drop", drop));
    assert_eq!(number(&game, wren, "INTERACTIONS"), 1);
    assert_eq!(number(&game, wren, "WEAPON_SWAPS"), 1);
    // One to an attack: a second, with no attack between, costs as before
    assert!(
        labels(&game, wren, "drop")
            .iter()
            .all(|l| !l.contains("as part of the attack"))
    );
    assert!(
        labels(&game, wren, "pick_up")
            .iter()
            .all(|l| !l.contains("as part of the attack"))
    );
}

/// A fight wants wielding, to ready a bow (SRD 5.2.1, Attack: equipping a
/// weapon is part of the action), so Wield is not housekeeping, which the
/// page folds out of a fight's list; and Hide says what the rules ask of
/// where it is taken (Hide [Action]: Heavily Obscured, or Three-Quarters or
/// Total Cover), which the GM judges.
#[test]
fn wielding_is_not_folded_away_in_a_fight_and_hide_says_what_it_needs() {
    let mut game = temple();
    let wren = id(&game, "wren");
    put(&mut game, wren, "temple", 12, 10);
    accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
    let wields: Vec<_> = game
        .actions_for(wren)
        .into_iter()
        .filter(|o| o.action == "wield")
        .collect();
    assert!(wields.iter().any(|o| o.label == "Wield Shortbow"));
    assert!(wields.iter().all(|o| !o.housekeeping));
    let hide = labels(&game, wren, "hide");
    assert_eq!(hide, ["Hide (needs cover or heavy obscurity)"]);
}
