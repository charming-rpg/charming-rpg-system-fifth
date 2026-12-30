//! Opportunity Attacks (SRD 5.2.1, Playing the Game: Making an Opportunity
//! Attack): "when a creature that you can see leaves your reach", with a
//! weapon, a monster's own melee attack, or an Unarmed Strike.

use super::*;

/// Each Opportunity Attack made: who made it, with which reaction, and who
/// said so.
fn made(game: &Game<MemoryStorage>) -> Vec<(EntityId, String, Answerer)> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Reaction {
                reaction,
                yes: true,
                by,
                ..
            } if reaction.starts_with("opportunity") => {
                Some((e.target.unwrap(), reaction.clone(), *by))
            }
            _ => None,
        })
        .collect()
}

/// Walks a creature along cells, by the GM, as far as a Prompt if there is one.
fn walk(game: &mut Game<MemoryStorage>, who: EntityId, cells: &[(i64, i64)]) {
    let route = Input::Path {
        path: cells
            .iter()
            .map(|&(x, y)| Point::whole(x, y).unwrap())
            .collect(),
        version: None,
    };
    let given = Inputs::from([("route".to_string(), route)]);
    let outcome = game
        .submit_as(Some(who), "walk", &given, Answerer::Gm)
        .unwrap();
    assert!(
        matches!(outcome, Outcome::Accepted { .. } | Outcome::Waiting { .. }),
        "{outcome:?}"
    );
}

/// The crypt with the goblins and the dead against the far wall, Brannoc at
/// (6, 3) and a monster in his row, out of a fight.
fn against(monster: &str, x: i64) -> (Game<MemoryStorage>, EntityId, EntityId) {
    against_seeded(monster, x, 1)
}

fn against_seeded(monster: &str, x: i64, seed: u64) -> (Game<MemoryStorage>, EntityId, EntityId) {
    let mut game = crypt(seed);
    for (y, key) in (5..).zip(["goblin_1", "goblin_2", "skeleton", "zombie"]) {
        let far = id(&game, key);
        stand(&mut game, far, 15, y);
    }
    let brannoc = id(&game, "brannoc");
    // Enough to walk away from whatever hits him
    set_level(&mut game, brannoc, "HP_MAX", 200);
    set_level(&mut game, brannoc, "HP", 200);
    stand(&mut game, brannoc, 6, 3);
    let foe = bring(&mut game, monster, x, 3);
    (game, brannoc, foe)
}

fn fight(game: &mut Game<MemoryStorage>, brannoc: EntityId, foe: EntityId) {
    accepted(game.set_encounter(true, Some(vec![brannoc, foe])).unwrap());
    accepted(game.turn_now(brannoc).unwrap());
}

/// The tags of the attack rolls made by one creature.
fn attack_tags(game: &Game<MemoryStorage>, who: EntityId) -> Vec<Vec<String>> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { record, .. }
                if e.target == Some(who) && record.tags.iter().any(|t| t == "attack") =>
            {
                Some(record.tags.iter().map(ToString::to_string).collect())
            }
            _ => None,
        })
        .collect()
}

/// A wolf has no weapon: it bites, once, as Brannoc walks out of its reach.
#[test]
fn a_wolf_bites_as_its_foe_leaves_its_reach() {
    let (mut game, brannoc, wolf) = against("wolf", 7);
    fight(&mut game, brannoc, wolf);
    walk(&mut game, brannoc, &[(5, 3), (4, 3), (3, 3)]);
    assert_eq!(
        made(&game),
        [(wolf, "opportunity_attack_own".into(), Answerer::Rules)]
    );
    assert_eq!(attack_tags(&game, wolf).len(), 1);
    assert_eq!(number(&game, wolf, "REACTIONS"), 0);
    // Its action, and its Multiattack, are its own turn's
    assert_eq!(number(&game, wolf, "ACTIONS"), 1);
}

/// What stops one: Disengage, no Reaction left, being Addled, charmed by the
/// one who leaves, or not seeing them, as Blinded or as they are Invisible.
#[test]
fn a_wolf_does_not_bite_one_it_may_not() {
    for why in [
        "disengaged",
        "invisible",
        "blinded",
        "addled",
        "incapacitated",
        "no reaction",
    ] {
        let (mut game, brannoc, wolf) = against("wolf", 7);
        fight(&mut game, brannoc, wolf);
        match why {
            "disengaged" | "invisible" => start(&mut game, brannoc, why),
            "no reaction" => set_level(&mut game, wolf, "REACTIONS", 0),
            _ => start(&mut game, wolf, why),
        }
        walk(&mut game, brannoc, &[(5, 3), (4, 3)]);
        assert_eq!(made(&game), [], "{why}");
    }
}

/// "A creature that you can see": by Blindsight, one who is Invisible, and
/// though the wolf is Blinded; by Truesight, one who is Invisible, but not
/// while it is Blinded.
#[test]
fn a_wolf_bites_one_it_sees_by_blindsight_or_truesight() {
    for (sense, blinded, bites) in [
        ("BLINDSIGHT_BASE", false, true),
        ("BLINDSIGHT_BASE", true, true),
        ("TRUESIGHT_BASE", false, true),
        ("TRUESIGHT_BASE", true, false),
        ("TREMORSENSE_BASE", false, false),
    ] {
        let (mut game, brannoc, wolf) = against("wolf", 7);
        fight(&mut game, brannoc, wolf);
        start(&mut game, brannoc, "invisible");
        if blinded {
            start(&mut game, wolf, "blinded");
        }
        set_level(&mut game, wolf, sense, 60);
        walk(&mut game, brannoc, &[(5, 3), (4, 3)]);
        assert_eq!(made(&game).len(), usize::from(bites), "{sense} {blinded}");
    }
}

/// Out of a fight, a creature nobody plays lets those who pass it go: every
/// monster is on the side "monsters", a commoner in a market too.
#[test]
fn a_creature_nobody_plays_strikes_only_in_a_fight() {
    for monster in ["commoner", "riding_horse"] {
        let (mut game, brannoc, _) = against(monster, 7);
        walk(&mut game, brannoc, &[(5, 3), (4, 3)]);
        assert_eq!(made(&game), [], "{monster}");
    }
}

/// A creature's reach is that of its longest melee attack: an otyugh, whose
/// Bite reaches 5 feet and whose Tentacle 10, strikes as 10 feet are left,
/// with the Tentacle, and not at 5.
#[test]
fn a_long_reach_is_left_at_its_end() {
    let (mut game, brannoc, otyugh) = against("otyugh", 7);
    fight(&mut game, brannoc, otyugh);
    walk(&mut game, brannoc, &[(5, 3)]);
    assert_eq!(made(&game), []);
    walk(&mut game, brannoc, &[(4, 3)]);
    assert_eq!(
        made(&game),
        [(otyugh, "opportunity_attack_own".into(), Answerer::Rules)]
    );
    assert!(
        messages(&game).iter().any(|m| m.contains("Tentacle")),
        "{:?}",
        messages(&game)
    );
}

/// "One melee attack": a guard's spear, which can be thrown, is not, though
/// the one who leaves is a step away as it is rolled.
#[test]
fn a_guards_spear_is_a_melee_attack() {
    let (mut game, brannoc, guard) = against("guard", 7);
    fight(&mut game, brannoc, guard);
    walk(&mut game, brannoc, &[(5, 3), (4, 3)]);
    let tags = attack_tags(&game, guard);
    assert_eq!(tags.len(), 1);
    assert!(tags[0].contains(&"melee".to_string()), "{tags:?}");
    assert!(!tags[0].contains(&"ranged".to_string()), "{tags:?}");
}

/// The same of a weapon in hand: a dagger stays there.
#[test]
fn a_dagger_is_not_thrown_at_one_who_leaves() {
    let (mut game, brannoc, wolf) = against("wolf", 7);
    let wren = id(&game, "wren");
    let (sword, dagger) = (id(&game, "wren_sword"), id(&game, "wren_dagger"));
    accepted(game.edit(Edit::Remove { entity: sword }, None).unwrap());
    let wield = Edit::Move {
        entity: dagger,
        to: wren,
        holder: Some("main_hand".into()),
    };
    accepted(game.edit(wield, None).unwrap());
    stand(&mut game, brannoc, 1, 1);
    stand(&mut game, wren, 6, 3);
    walk(&mut game, wolf, &[(8, 3), (9, 3)]);
    assert!(game.prompt().is_some(), "Wren was not asked");
    game.answer(true, Answerer::Player).unwrap();
    let tags = attack_tags(&game, wren);
    assert_eq!(tags.len(), 1);
    assert!(!tags[0].contains(&"ranged".to_string()), "{tags:?}");
    let holds = game.attribute(wren, "main_hand").unwrap();
    assert_eq!(holds, Value::Entity(dagger), "the dagger left her hand");
}

/// With no melee weapon in hand, a character makes an Unarmed Strike.
#[test]
fn an_empty_handed_monk_strikes_one_who_leaves() {
    let (mut game, brannoc, wolf) = against("wolf", 7);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "monk", 3);
    let mace = id(&game, "tamsin_mace");
    accepted(game.edit(Edit::Remove { entity: mace }, None).unwrap());
    stand(&mut game, brannoc, 1, 1);
    stand(&mut game, tamsin, 6, 3);
    walk(&mut game, wolf, &[(8, 3), (9, 3)]);
    assert!(game.prompt().is_some(), "Tamsin was not asked");
    game.answer(true, Answerer::Player).unwrap();
    assert_eq!(
        made(&game),
        [(tamsin, "opportunity_strike".into(), Answerer::Player)]
    );
    assert_eq!(attack_tags(&game, tamsin).len(), 1);
}

/// Agile, as the rat's and the deer's, is Flyby's by another name: neither
/// provokes one.
#[test]
fn an_agile_rat_provokes_none() {
    for (monster, asked) in [("rat", false), ("wolf", true)] {
        let (mut game, _, foe) = against(monster, 7);
        walk(&mut game, foe, &[(8, 3), (9, 3)]);
        assert_eq!(game.prompt().is_some(), asked, "{monster}");
    }
}

/// A charge is "straight toward the target immediately before the hit": a
/// boar which ran 20 feet at Brannoc on its own turn, and gores him as he
/// walks off on his, does its 1d6 and not the charge's too.
#[test]
fn a_run_on_its_own_turn_is_no_charge_on_anothers() {
    let mut hits = 0;
    for seed in 1..=20 {
        let (mut game, brannoc, boar) = against_seeded("boar", 11, seed);
        fight(&mut game, brannoc, boar);
        accepted(game.turn_now(boar).unwrap());
        walk(&mut game, boar, &[(10, 3), (9, 3), (8, 3), (7, 3)]);
        accepted(game.turn_now(brannoc).unwrap());
        walk(&mut game, brannoc, &[(5, 3)]);
        assert_eq!(made(&game).len(), 1);
        let dice = damage_dice(&game);
        if !dice.is_empty() {
            hits += 1;
            assert_eq!(dice.len(), 1, "{dice:?}");
        }
    }
    assert!(hits > 0, "the boar never hit");
}

/// A druid in Wild Shape strikes with the beast's attack, as it has no hand
/// for the mace its own form holds.
#[test]
fn a_druid_in_wild_shape_bites() {
    let (mut game, brannoc, wolf) = against("wolf", 7);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "druid", 4);
    let shape = offer(&game, tamsin, "wild_shape", "Wild Shape into Wolf");
    accepted(take(&mut game, tamsin, "wild_shape", shape));
    pass_time(&mut game);
    stand(&mut game, brannoc, 1, 1);
    stand(&mut game, tamsin, 6, 3);
    walk(&mut game, wolf, &[(8, 3), (9, 3)]);
    let asked = game.summary().prompt.expect("Tamsin was not asked");
    assert_eq!(asked.inputs.len(), 1);
    assert_eq!(asked.inputs[0].options.len(), 1);
    let chose = Inputs::from([(
        asked.inputs[0].name.clone(),
        asked.inputs[0].options[0].input.clone(),
    )]);
    accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
    assert_eq!(
        made(&game),
        [(tamsin, "opportunity_attack_own".into(), Answerer::Player)]
    );
    assert!(
        messages(&game).iter().any(|m| m.contains("with Bite")),
        "{:?}",
        messages(&game)
    );
}

/// What a hit does beside its damage is said, and what of it the GM applies
/// is for the GM alone to read, as on the monster's own turn.
#[test]
fn what_the_gm_applies_is_not_said_to_players() {
    for seed in 1..=20 {
        let (mut game, brannoc, foe) = against_seeded("mummy", 7, seed);
        fight(&mut game, brannoc, foe);
        walk(&mut game, brannoc, &[(5, 3), (4, 3)]);
        let gm = game.event_log_after_for(0, Viewer::gm(None));
        if !gm
            .iter()
            .any(|l| l.contains("as it leaves") && l.contains("A hit."))
        {
            continue;
        }
        assert!(
            gm.iter().any(|l| l.contains("The GM applies the rest.")),
            "{gm:?}"
        );
        let player = game.event_log_after_for(0, Viewer::player(Some(brannoc)));
        assert!(
            !player.iter().any(|l| l.contains("GM applies")),
            "{player:?}"
        );
        assert!(player.iter().any(|l| l.contains("A hit.")), "{player:?}");
        return;
    }
    panic!("it never hit");
}

/// An attack which recharges is spent by an Opportunity Attack as by an
/// action. A Minotaur of Baphomet with its Gore alone strikes with it once,
/// and then, until it recharges, with an Unarmed Strike.
#[test]
fn an_opportunity_attack_spends_one_which_recharges() {
    let (mut game, brannoc, minotaur) = against("minotaur_of_baphomet", 7);
    let glaive = game
        .world()
        .entities
        .iter()
        .find(|e| e.definition.as_deref() == Some("minotaur_of_baphomet_abyssal_glaive"))
        .unwrap()
        .id;
    let sheathed = Edit::Set {
        entity: glaive,
        attribute: "MELEE".into(),
        value: Value::Bool(false),
    };
    game.edit(sheathed, None).unwrap();
    fight(&mut game, brannoc, minotaur);
    for _ in 0..2 {
        stand(&mut game, brannoc, 6, 3);
        set_level(&mut game, minotaur, "REACTIONS", 1);
        walk(&mut game, brannoc, &[(5, 3), (4, 3)]);
    }
    let with: Vec<String> = made(&game).into_iter().map(|(_, with, _)| with).collect();
    assert_eq!(with, ["opportunity_attack_own", "opportunity_strike"]);
}
