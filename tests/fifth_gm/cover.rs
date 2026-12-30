//! Total Cover (SRD 5.2.1, Cover): a target behind it "can't be targeted
//! directly", by a monster the rules play, by one the GM plays, or by a
//! character.

use super::*;

/// A game of the crypt with everyone out of the way but Brannoc at (9, 1),
/// and a monster at (8, 1): beside him, with the wall which runs from (9, 0)
/// to (9, 3) between them.
fn either_side_of_a_wall(monster: &str) -> (Game<MemoryStorage>, EntityId, EntityId) {
    let mut game = crypt(1);
    for (n, name) in [
        "wren", "ilse", "tamsin", "novice", "goblin_1", "goblin_2", "skeleton", "zombie",
    ]
    .into_iter()
    .enumerate()
    {
        let who = id(&game, name);
        accepted(
            game.edit(
                Edit::Set {
                    entity: who,
                    attribute: "SIDE".into(),
                    value: Value::String("neutral".into()),
                },
                None,
            )
            .unwrap(),
        );
        stand(&mut game, who, i64::try_from(n).unwrap(), 9);
    }
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 9, 1);
    let foe = bring(&mut game, monster, 8, 1);
    (game, brannoc, foe)
}

/// Whether `who` is offered an action whose label starts so. Each of a
/// monster's attacks is an action of its own name.
fn offered(game: &Game<MemoryStorage>, who: EntityId, label: &str) -> bool {
    game.actions_for(who)
        .iter()
        .any(|o| o.label.starts_with(label))
}

/// What the Log says from the start of `foe`'s turn, which the rules take.
fn turn_of_the_rules(game: &mut Game<MemoryStorage>, who: EntityId, foe: EntityId) -> Vec<String> {
    accepted(game.set_encounter(true, Some(vec![who, foe])).unwrap());
    if !game.turn_of().contains(&who) {
        accepted(game.end_turn(Some(foe), Answerer::Gm).unwrap());
    }
    automatic(game);
    let before = game.timeline().unwrap().len();
    accepted(game.end_turn(Some(who), Answerer::Player).unwrap());
    pass_time(game);
    let entries = &game.timeline().unwrap()[before..];
    assert!(
        !entries
            .iter()
            .any(|e| matches!(e.kind, EntryKind::Halted { .. })),
        "a tick halted"
    );
    entries
        .iter()
        .filter(|e| matches!(e.kind, EntryKind::Message { .. }))
        .map(|e| game.entry_text(e, false))
        .collect()
}

/// A wolf 5 feet from Brannoc through a wall walks round its end before it
/// bites. It bit him through the wall, as only the distance was asked.
#[test]
fn a_monster_the_rules_play_walks_round_a_wall_to_attack() {
    let (mut game, brannoc, wolf) = either_side_of_a_wall("wolf");
    let said = turn_of_the_rules(&mut game, brannoc, wolf);
    let at = |words: &str| said.iter().position(|m| m.contains(words));
    let closes = at("closes in").unwrap_or_else(|| panic!("{said:?}"));
    let bites = at("attacks Brannoc").unwrap_or_else(|| panic!("{said:?}"));
    assert!(closes < bites, "{said:?}");
    assert_ne!(
        game.world().position(wolf),
        Some(Point::whole(8, 1).unwrap())
    );
}

/// An attack the GM or a player makes is offered no target through a wall
/// either, whether by reach or by range, and is once nothing is between.
#[test]
fn no_attack_is_offered_through_a_wall() {
    for (monster, attack) in [
        ("wolf", "Bite Brannoc"),
        ("goblin_warrior", "Shortbow Brannoc"),
    ] {
        let (mut game, brannoc, foe) = either_side_of_a_wall(monster);
        let brannocs = [
            format!("Attack {monster}"),
            format!("Unarmed strike on {monster}"),
        ];
        assert!(!offered(&game, foe, attack), "{monster}");
        for his in &brannocs {
            assert!(!offered(&game, brannoc, his), "{his}");
        }
        // Below the end of the wall
        stand(&mut game, brannoc, 9, 4);
        stand(&mut game, foe, 8, 4);
        assert!(offered(&game, foe, attack), "{monster}");
        for his in &brannocs {
            assert!(offered(&game, brannoc, his), "{his}");
        }
    }
}

/// Fog hides a target and is no cover (SRD 5.2.1, Unseen Attackers and
/// Targets: Disadvantage, not no attack): each can still attack in it.
#[test]
fn fog_is_no_cover() {
    let (mut game, brannoc, wolf) = either_side_of_a_wall("wolf");
    stand(&mut game, brannoc, 9, 5);
    stand(&mut game, wolf, 8, 5);
    let fog = bring(&mut game, "fog_cloud_sphere", 8, 5);
    let set = Edit::Set {
        entity: fog,
        attribute: "LEVEL".into(),
        value: Value::whole(1),
    };
    accepted(game.edit(set, None).unwrap());
    assert!(offered(&game, wolf, "Bite Brannoc"));
    assert!(offered(&game, brannoc, "Attack wolf"));
}

/// Bars are no Total Cover, as they can be seen and struck through, and a
/// slab across a stair is. A monster shut behind it, with a foe on the other
/// side and no way round, stands where it is, and its turn goes on.
#[test]
fn bars_are_attacked_through_and_a_shut_door_is_not() {
    let mut game = Game::create_seeded(
        support::load_cached(
            &private("systems/fifth"),
            &private("scenarios/fifth_temple"),
        ),
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        1,
    )
    .unwrap();
    let [temple, wren, hssik] = ["temple", "wren", "marsh_kin_1"].map(|k| id(&game, k));
    let place = |game: &mut Game<MemoryStorage>, who, x, y| {
        let edit = Edit::Place {
            entity: who,
            map: Some(temple),
            at: Point::whole(x, y).unwrap(),
            facing: None,
        };
        game.edit(edit, None).unwrap();
    };
    let names = |game: &Game<MemoryStorage>| -> Vec<String> {
        game.actions_for(hssik)
            .into_iter()
            .map(|o| o.label)
            .collect()
    };
    let attacks = |game: &Game<MemoryStorage>| names(game).iter().any(|l| l.contains("Wren (+"));
    // The bars of the bone cage, from (3, 6) to (3, 7)
    place(&mut game, wren, 3, 6);
    place(&mut game, hssik, 2, 6);
    assert!(attacks(&game), "{:?}", names(&game));
    // The slab over the stair, from (13, 7) to (16, 7)
    place(&mut game, wren, 14, 6);
    place(&mut game, hssik, 14, 7);
    assert!(!attacks(&game), "{:?}", names(&game));
    let said = turn_of_the_rules(&mut game, wren, hssik);
    assert!(
        said.iter().any(|m| m.contains("has no way to a foe")),
        "{said:?}"
    );
    assert!(!said.iter().any(|m| m.contains("attacks Wren")), "{said:?}");
    assert_eq!(
        game.world().position(hssik),
        Some(Point::whole(14, 7).unwrap())
    );
}
