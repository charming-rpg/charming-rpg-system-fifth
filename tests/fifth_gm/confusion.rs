//! Creatures which do not act as they choose: confused and frightened.

use super::*;

/// The rows Confusion's table chose, in order (see Random tables in docs/dsl/tables.md).
fn behaviours(game: &Game<MemoryStorage>) -> Vec<String> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } => record
                .table
                .as_ref()
                .filter(|t| t.table == "confusion_behaviours")
                .map(|t| t.key.clone()),
            _ => None,
        })
        .collect()
}

/// A glabrezu's Confusion (SRD 5.2.1): each creature in the 10-foot
/// Sphere which fails a Wisdom save against the stat block's 16 is
/// confused while the glabrezu concentrates, with no Bonus Action or
/// Reaction. At the start of each of its turns it rolls 1d10 on the
/// spell's table for what it does, and at the end of each it saves again,
/// against 16, ending it on a success. Seeds are tried until each row has
/// come up.
#[test]
fn a_glabrezus_confusion_rolls_each_turn_on_the_spells_table() {
    let mut seen = std::collections::BTreeSet::new();
    let mut confused = 0;
    for seed in 1..=120 {
        let mut game = crypt(seed);
        let glabrezu = bring(&mut game, "glabrezu", 10, 3);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 5, 3);
        let mut given = offer(
            &game,
            glabrezu,
            "glabrezu_spellcasting_confusion",
            "Cast Confusion (DC 16,",
        );
        given.insert(
            "area".to_string(),
            Input::Area {
                area: Point::whole(5, 3).unwrap(),
                shape: None,
                version: None,
            },
        );
        accepted(take(
            &mut game,
            glabrezu,
            "glabrezu_spellcasting_confusion",
            given,
        ));
        if !has(&game, brannoc, "confused") {
            continue;
        }
        assert_eq!(number(&game, brannoc, "CONFUSED_DC"), 16);
        assert_eq!(number(&game, brannoc, "BONUS_ACTIONS"), 0);
        assert_eq!(number(&game, brannoc, "REACTIONS"), 0);
        assert!(behaviours(&game).is_empty());

        // His turn starts: what he does is rolled on the table, and said
        until_turn_of(&mut game, brannoc, glabrezu);
        let rolled = behaviours(&game);
        assert_eq!(rolled.len(), 1, "{rolled:?}");
        let said = messages(&game);
        let turn = said
            .iter()
            .find(|m| m.starts_with("Brannoc is confused, and "))
            .unwrap_or_else(|| panic!("{said:?}"));
        let (wander, still) = (
            has(&game, brannoc, "confusion_wandering"),
            has(&game, brannoc, "confusion_still"),
        );
        match rolled[0].as_str() {
            "1" => {
                assert!(wander, "{turn}");
                assert!(
                    ["north", "east", "south", "west"]
                        .iter()
                        .any(|d| turn.ends_with(&format!("move, {d}."))),
                    "{turn}"
                );
                assert_eq!(number(&game, brannoc, "ACTIONS"), 0);
            }
            "2-6" => {
                assert!(still, "{turn}");
                assert_eq!(number(&game, brannoc, "ACTIONS"), 0);
                assert_eq!(number(&game, brannoc, "SPEED"), 0);
            }
            // Nobody but the glabrezu, 25 feet away, is near enough, so he
            // stands still
            "7-8" => {
                assert!(still, "{turn}");
                assert!(turn.contains("no creature is within its reach"), "{turn}");
            }
            _ => {
                assert!(!wander && !still, "{turn}");
                assert!(turn.ends_with("chooses its behaviour."), "{turn}");
            }
        }

        // His turn ends: he saves again, against the stat block's 16, and
        // what he did this turn is over
        accepted(game.end_turn(Some(brannoc), Answerer::Gm).unwrap());
        let said = messages(&game);
        let save = said
            .iter()
            .find(|m| m.starts_with("Brannoc ") && m.contains("the confusion:"))
            .unwrap_or_else(|| panic!("{said:?}"));
        assert!(save.ends_with("against 16."), "{save}");
        assert!(!has(&game, brannoc, "confusion_wandering"));
        assert!(!has(&game, brannoc, "confusion_still"));
        assert_eq!(
            has(&game, brannoc, "confused"),
            save.contains("is still in"),
            "{save}"
        );
        confused += 1;
        seen.insert(rolled[0].clone());
        if seen.len() == 4 {
            return;
        }
    }
    panic!("only {seen:?} of Confusion's rows came up, in {confused} turns");
}

/// A confused creature which lashes out makes one melee attack against a
/// random creature "within reach" (SRD 5.2.1, Confusion), its own reach, not
/// 5 feet: a troll, whose Rend reaches 10 feet, attacks Brannoc, 10 feet
/// off, the only creature in its reach (and no die is rolled for one).
#[test]
fn a_confused_creature_lashes_out_at_what_its_attack_reaches() {
    for seed in 1..=300 {
        let mut game = crypt(seed);
        let caster = bring(&mut game, "glabrezu", 14, 3);
        let victim = bring(&mut game, "troll", 5, 3);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 7, 3);
        for name in ["wren", "ilse", "tamsin", "novice", "goblin_1", "goblin_2"] {
            let who = id(&game, name);
            stand(&mut game, who, 1, 9);
        }
        let mut given = offer(
            &game,
            caster,
            "glabrezu_spellcasting_confusion",
            "Cast Confusion (DC 16,",
        );
        given.insert(
            "area".to_string(),
            Input::Area {
                area: Point::whole(5, 3).unwrap(),
                shape: None,
                version: None,
            },
        );
        accepted(take(
            &mut game,
            caster,
            "glabrezu_spellcasting_confusion",
            given,
        ));
        if !has(&game, victim, "confused") {
            continue;
        }
        until_turn_of(&mut game, victim, caster);
        if !has(&game, victim, "confusion_lashing") {
            continue;
        }
        let said = messages(&game);
        let turn = said
            .iter()
            .find(|m| m.contains(" is confused, and "))
            .unwrap_or_else(|| panic!("{said:?}"));
        assert!(
            turn.contains("takes the Attack action to make one melee attack against Brannoc"),
            "{turn}"
        );
        return;
    }
    panic!("never lashed out");
}

/// A spell kept up by concentration which gives a condition lasts its
/// minute, or a Dominate Monster's hour, as its row says: with no `LASTS`,
/// a black dragon's Fear and a silver dragon's Hold Monster halted as they
/// gave theirs.
#[test]
fn a_dragons_fear_and_hold_monster_last_their_minute() {
    let mut frightened = false;
    let mut held = false;
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 5, 3);
        let black = bring(&mut game, "adult_black_dragon", 8, 3);
        let mut given = offer(
            &game,
            black,
            "adult_black_dragon_spellcasting_fear",
            "Cast Fear (DC 17,",
        );
        given.insert(
            "area".to_string(),
            Input::Area {
                area: Point::whole(5, 3).unwrap(),
                shape: None,
                version: None,
            },
        );
        accepted(take(
            &mut game,
            black,
            "adult_black_dragon_spellcasting_fear",
            given,
        ));
        frightened |= has(&game, brannoc, "frightened");

        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let silver = bring(&mut game, "adult_silver_dragon", 8, 3);
        let mut given = offer(
            &game,
            silver,
            "adult_silver_dragon_spellcasting_hold_monster",
            "Cast Hold Monster on  (DC 19,",
        );
        given.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(brannoc)]),
        );
        accepted(take(
            &mut game,
            silver,
            "adult_silver_dragon_spellcasting_hold_monster",
            given,
        ));
        held |= has(&game, brannoc, "paralyzed");
        if frightened && held {
            return;
        }
    }
    panic!("frightened {frightened}, held {held}");
}
