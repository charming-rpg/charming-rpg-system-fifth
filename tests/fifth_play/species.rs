//! What a character's species, origin and feats give it.

use super::*;

/// Alert (SRD 5.2.1) adds the Proficiency Bonus to Initiative.
#[test]
fn alert_adds_proficiency_to_initiative() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let goblin = id(&game, "goblin_1");
    let feat = BTreeMap::from([("feat".to_string(), Value::String("Alert".into()))]);
    accepted(game.run_command("take_feat", &[brannoc], feat).unwrap());
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    let added: Vec<i64> = game
        .timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "initiative") => {
                Some(
                    (record.total.to_string().parse::<i64>().unwrap())
                        - record.natural.to_string().parse::<i64>().unwrap(),
                )
            }
            _ => None,
        })
        .collect();
    let expected = number(&game, brannoc, "DEX_MOD") + number(&game, brannoc, "PROF");
    assert!(added.contains(&expected), "{added:?}, not {expected}");
}

/// A dwarf has advantage on saves against being poisoned, from its trait's
/// roll modifier; a human has not.
#[test]
fn a_dwarf_saves_against_poison_with_advantage() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    accepted(
        game.run_command("malice", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(saves_with(&game, "vs_poisoned"), [true]);
    accepted(
        game.run_command("malice", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(saves_with(&game, "vs_poisoned"), [true, false]);
}

/// Savage Attacker: a hit's damage dice are rolled twice, once a turn.
#[test]
fn savage_attacker_rolls_damage_twice() {
    for seed in 1..=10 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        let place = Edit::Place {
            entity: brannoc,
            map: None,
            at: Point::whole(6, 3).unwrap(),
            facing: None,
        };
        game.edit(place, None).unwrap();
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        accepted(take(&mut game, brannoc, "attack", given));
        let rolls: Vec<(String, i64)> = game
            .timeline()
            .unwrap()
            .iter()
            .filter_map(|e| match &e.kind {
                EntryKind::Roll { name, record, .. } => {
                    Some((name.clone(), record.total.to_string().parse().unwrap()))
                }
                _ => None,
            })
            .collect();
        let made = |n: &str| rolls.iter().find(|(name, _)| name == n).map(|(_, t)| *t);
        let Some(damage) = made("damage") else {
            continue; // a miss
        };
        // The dice twice, then the damage roll, whose weapon part is the
        // better of them
        let (first, second) = (made("first").unwrap(), made("second").unwrap());
        assert_eq!(part_of(&game, "damage", "weapon"), first.max(second));
        assert_eq!(
            damage,
            first.max(second) + part_of(&game, "damage", "bonus"),
            "{rolls:?}"
        );
        let _ = goblin;
        return;
    }
    panic!("Brannoc never hit");
}

/// Relentless endurance: an orc dropped to 0 drops to 1 instead, once each
/// long rest.
#[test]
fn an_orc_will_not_fall_once() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let human = id(&game, "brannoc_species");
    game.edit(Edit::Remove { entity: human }, None).unwrap();
    let orc = Edit::Create {
        description: None,
        key: Some("brannoc_orc".into()),
        name: "Orc".into(),
        entity_type: None,
        definition: Some("orc".into()),
        location: Some(brannoc),
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(orc, None).unwrap();
    let orc = id(&game, "brannoc_orc");
    let slot = Edit::Move {
        entity: orc,
        to: brannoc,
        holder: Some("species".into()),
    };
    game.edit(slot, None).unwrap();
    // A blow from 1 hit point, too small to kill outright
    let blow = |game: &mut Game<MemoryStorage>| {
        let low = Edit::Set {
            entity: brannoc,
            attribute: "HP".into(),
            value: Value::whole(1),
        };
        game.edit(low, None).unwrap();
        let blow = BTreeMap::from([
            ("dice".to_string(), Value::String("2d6".into())),
            ("kind".to_string(), Value::String("bludgeoning".into())),
        ]);
        accepted(game.run_command("deal_damage", &[brannoc], blow).unwrap());
    };
    blow(&mut game);
    assert_eq!(number(&game, brannoc, "HP"), 1);
    assert!(!has(&game, brannoc, "unconscious"));
    blow(&mut game);
    assert_eq!(number(&game, brannoc, "HP"), 0);
    assert!(has(&game, brannoc, "unconscious"));
}

/// Heroic inspiration is offered when the character's own d20 test fails,
/// and spent on rolling it again.
#[test]
fn heroic_inspiration_rolls_a_failed_test_again() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        accepted(
            game.run_command("inspire", &[brannoc], BTreeMap::new())
                .unwrap(),
        );
        assert_eq!(number(&game, brannoc, "HEROIC_INSPIRATION"), 1);
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        take(&mut game, brannoc, "attack", given);
        if game.prompt().is_none() {
            continue; // a hit, so nothing to offer
        }
        accepted(game.answer(true, Answerer::Player).unwrap());
        assert_eq!(number(&game, brannoc, "HEROIC_INSPIRATION"), 0);
        return;
    }
    panic!("Brannoc never missed");
}

/// A human's Resourceful gives heroic inspiration after a long rest.
#[test]
fn a_human_wakes_inspired() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let wren = id(&game, "wren");
    for who in [brannoc, wren] {
        accepted(
            game.run_command("long_rest", &[who], BTreeMap::new())
                .unwrap(),
        );
        pass_time(&mut game);
    }
    assert_eq!(number(&game, brannoc, "HEROIC_INSPIRATION"), 1);
    assert_eq!(number(&game, wren, "HEROIC_INSPIRATION"), 0);
}
