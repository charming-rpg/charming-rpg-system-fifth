//! An area of effect and a wall (SRD 5.2.1, Area of Effect): "If all straight
//! lines extending from the point of origin to a location in the area of
//! effect are blocked, that location isn't included in the area of effect. To
//! block a line, an obstruction must provide Total Cover."

use super::*;

/// The crypt with everyone but Brannoc and Tamsin in the far corner. A wall
/// runs from (9, 0) to (9, 3): Tamsin is at (8, 1), on its near side, and
/// Brannoc at (9, 1), on its far side. Each has Hit Points to spare.
fn beside_a_wall() -> (Game<MemoryStorage>, EntityId, EntityId) {
    let mut game = crypt(1);
    for (n, name) in [
        "wren", "ilse", "novice", "goblin_1", "goblin_2", "skeleton", "zombie",
    ]
    .into_iter()
    .enumerate()
    {
        let who = id(&game, name);
        stand(&mut game, who, i64::try_from(n).unwrap(), 9);
    }
    let (near, far) = (id(&game, "tamsin"), id(&game, "brannoc"));
    stand(&mut game, near, 8, 1);
    stand(&mut game, far, 9, 1);
    for who in [near, far] {
        set_level(&mut game, who, "HP_MAX", 200);
        set_level(&mut game, who, "HP", 200);
    }
    (game, near, far)
}

/// Uses a monster's area at a place, and gives whom the map says it catches
/// and whom it hurts, of the two.
fn struck(
    monster: &str,
    from: (i64, i64),
    action: &str,
    label: &str,
    at: (i64, i64),
) -> [(bool, bool); 2] {
    let (mut game, near, far) = beside_a_wall();
    let foe = bring(&mut game, monster, from.0, from.1);
    let mut given = offer(&game, foe, action, label);
    let point = Point::whole(at.0, at.1).unwrap();
    let shown = game
        .area_for(foe, action, point, Viewer::gm(Some(foe)), &given)
        .unwrap()
        .unwrap();
    let area = Input::Area {
        area: point,
        shape: None,
        version: None,
    };
    given.insert("area".to_string(), area);
    accepted(take(&mut game, foe, action, given));
    [near, far].map(|who| {
        (
            shown.entities.iter().any(|e| e.id == who),
            number(&game, who, "HP") < 200,
        )
    })
}

/// A Fireball catches who is on its own side of a wall and not who is past
/// it, and the map says so first. Below the wall's end it catches both.
#[test]
fn a_fireball_is_stopped_by_a_wall() {
    let cast = |at| {
        struck(
            "mage",
            (4, 1),
            "mage_spellcasting_fireball",
            "Cast Fireball at level 4 (DC 14,",
            at,
        )
    };
    assert_eq!(cast((7, 1)), [(true, true), (false, false)]);
    assert_eq!(cast((9, 4)), [(true, true), (true, true)]);
}

/// A dragon's breath starts at the dragon, and a wall stops it.
#[test]
fn a_breath_is_stopped_by_a_wall() {
    let breath = struck(
        "red_dragon_wyrmling",
        (7, 1),
        "red_dragon_wyrmling_fire_breath",
        "Fire Breath (DC 13 DEX)",
        (9, 1),
    );
    assert_eq!(breath, [(true, true), (false, false)]);
}

/// Thunderwave's Cube starts at its caster's side, so a wall through the Cube
/// spares who is past it and not who is before it, though its middle is past
/// the wall.
#[test]
fn a_thunderwave_is_stopped_from_its_casters_side() {
    let wave = struck(
        "druid_npc",
        (7, 1),
        "druid_npc_spellcasting_thunderwave",
        "Cast Thunderwave",
        (8, 1),
    );
    assert_eq!(wave.map(|(_, hurt)| hurt), [true, false]);
}
