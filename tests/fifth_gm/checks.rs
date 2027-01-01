//! Checks and saves the GM asks for.

use super::*;

/// A group check (SRD 5.2.1): the GM asks the party and a goblin for
/// Stealth. The goblin, whom nobody plays, is answered by the rules at
/// once; Brannoc and Wren answer; Ilse's is withdrawn. Then the group
/// succeeds if at least half of those who answered did (see Asks in docs/dsl/asks.md).
#[test]
fn a_group_check_succeeds_if_half_succeed() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=12 {
        let mut game = crypt(seed);
        let [brannoc, wren, ilse, goblin] =
            ["brannoc", "wren", "ilse", "goblin_1"].map(|k| id(&game, k));
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String("Stealth".into())),
            ("dc".to_string(), Value::whole(13)),
        ]);
        accepted(
            game.ask("group_check", &[brannoc, wren, ilse, goblin], args)
                .unwrap(),
        );
        let open = game.open_asks(Viewer::gm(None));
        let waiting: Vec<EntityId> = open.iter().map(|o| o.entity).collect();
        assert_eq!(waiting, [brannoc, wren, ilse]);
        assert_eq!(open[0].question, "Stealth check, as a group, DC 13");
        let asked = open[0].asked;
        for who in [brannoc, wren] {
            let mut outcome = game
                .answer_ask(asked, who, &Inputs::new(), Answerer::Player)
                .unwrap();
            // A reaction offered on a failure, such as Tactical Mind, is
            // turned down
            while matches!(outcome, Outcome::Waiting { .. }) {
                outcome = game.answer(false, Answerer::Player).unwrap();
            }
            accepted(outcome);
        }
        let log = game.event_log();
        assert!(!log.iter().any(|l| l.starts_with("The group")), "{log:?}");
        accepted(game.withdraw_ask(asked, ilse).unwrap());

        let log = game.event_log();
        let passed = log
            .iter()
            .filter(|l| l.contains("tries Stealth") && l.ends_with("a success."))
            .count();
        let tried = log.iter().filter(|l| l.contains("tries Stealth")).count();
        assert_eq!(tried, 3, "{log:?}");
        let group = if passed * 2 >= 3 { "succeeds" } else { "fails" };
        let said = format!("The group {group} at Stealth ({passed} of 3).");
        assert_eq!(log.last(), Some(&said), "seed {seed}");
        seen.insert(group);
    }
    assert_eq!(seen.len(), 2, "{seen:?}");
}

/// A tool check (SRD 5.2.1, Tools): Wren, a criminal rogue trained with
/// thieves' tools and in Sleight of Hand, rolls with Advantage and adds her
/// Dexterity and Proficiency Bonus; Brannoc, trained with neither, rolls one
/// d20 and adds his Dexterity alone.
#[test]
fn a_tool_check_adds_proficiency_and_advantage_with_its_skill() {
    let mut game = crypt(1);
    let [brannoc, wren] = ["brannoc", "wren"].map(|k| id(&game, k));
    let args = BTreeMap::from([
        ("tool".to_string(), Value::String("Thieves' tools".into())),
        ("skill".to_string(), Value::String("Sleight of Hand".into())),
        ("dc".to_string(), Value::whole(12)),
    ]);
    accepted(game.ask("check", &[brannoc, wren], args).unwrap());
    let open = game.open_asks(Viewer::gm(None));
    assert_eq!(
        open[0].question,
        "Sleight of Hand with Thieves' tools check, DC 12"
    );
    let asked = open[0].asked;
    for who in [brannoc, wren] {
        let mut outcome = game
            .answer_ask(asked, who, &Inputs::new(), Answerer::Player)
            .unwrap();
        // Tactical Mind, offered on a failure, is turned down
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
    }
    let number = |v: Value| match v {
        Value::Number(n) => n,
        other => panic!("{other:?}"),
    };
    for (who, notation, trained) in [(brannoc, "1d20", false), (wren, "2d20kh1", true)] {
        let record = game
            .timeline()
            .unwrap()
            .iter()
            .find_map(|e| match &e.kind {
                EntryKind::Roll { record, .. }
                    if e.target == Some(who)
                        || e.actor == game.world().entity(who).unwrap().key.clone().unwrap() =>
                {
                    Some(record.clone())
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(record.notation, notation);
        let dex = number(game.attribute(who, "DEX_MOD").unwrap());
        let prof = number(game.attribute(who, "PROF").unwrap());
        let mut total = record.total.checked_add(dex).unwrap();
        if trained {
            total = total.checked_add(prof).unwrap();
        }
        let name = game.name(who);
        let said = format!("{name} tries Sleight of Hand with Thieves' tools: {total} (d20 ");
        assert!(
            game.event_log()
                .iter()
                .any(|l| l.starts_with(&said) && l.contains(") against 12")),
            "{said} in {:?}",
            game.event_log()
        );
    }
}

/// One Check (SRD 5.2.1, Ability Checks: every check is an ability check): the
/// GM asks for an ability alone, such as Strength to hold a door shut, which
/// adds the ability's modifier and no proficiency; a skill with another
/// ability than its own, "Strength (Intimidation)", which adds the skill's
/// proficiency to that ability; and a tool alone, which adds the Proficiency
/// Bonus for one trained with it, with no Advantage.
#[test]
fn one_check_asks_for_an_ability_alone_or_with_a_skill_or_a_tool() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let number = |v: Value| match v {
        Value::Number(n) => n,
        other => panic!("{other:?}"),
    };
    let ask = |game: &mut Game<MemoryStorage>, args: &[(&str, &str)]| {
        let mut args: BTreeMap<String, Value> = args
            .iter()
            .map(|(k, v)| (k.to_string(), Value::String((*v).into())))
            .collect();
        args.insert("dc".into(), Value::whole(5));
        accepted(game.ask("check", &[wren], args).unwrap());
        let open = game.open_asks(Viewer::gm(None));
        let asked = open.last().unwrap().asked;
        let question = open.last().unwrap().question.clone();
        let mut outcome = game
            .answer_ask(asked, wren, &Inputs::new(), Answerer::Player)
            .unwrap();
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        let record = game
            .timeline()
            .unwrap()
            .iter()
            .rev()
            .find_map(|e| match &e.kind {
                EntryKind::Roll { record, .. } => Some(record.clone()),
                _ => None,
            })
            .unwrap();
        (question, record)
    };
    let mod_of = |game: &Game<MemoryStorage>, a: &str| {
        number(game.attribute(wren, &format!("{a}_MOD")).unwrap())
    };
    let prof = number(game.attribute(wren, "PROF").unwrap());
    let said_total = |game: &Game<MemoryStorage>, from: &str| -> String {
        game.event_log()
            .iter()
            .rev()
            .find(|l| l.starts_with(from))
            .unwrap()
            .clone()
    };

    // Strength alone: the modifier only, one d20, no skill or tool
    let (question, record) = ask(&mut game, &[("ability", "STR")]);
    assert_eq!(question, "STR check, DC 5");
    assert_eq!(record.notation, "1d20");
    assert!(record.tags.iter().any(|t| t == "str_check"));
    let total = record.total.checked_add(mod_of(&game, "STR")).unwrap();
    let said = said_total(&game, "Wren tries STR: ");
    assert!(
        said.starts_with(&format!("Wren tries STR: {total} (d20 ")),
        "{said}"
    );

    // A skill with the GM's ability: Wren has expertise in Stealth, so the
    // Proficiency Bonus twice, here with Strength
    let (question, record) = ask(&mut game, &[("ability", "STR"), ("skill", "Stealth")]);
    assert_eq!(question, "STR (Stealth) check, DC 5");
    let total = record
        .total
        .checked_add(mod_of(&game, "STR"))
        .unwrap()
        .checked_add(prof)
        .unwrap()
        .checked_add(prof)
        .unwrap();
    let said = said_total(&game, "Wren tries STR (Stealth): ");
    assert!(
        said.starts_with(&format!("Wren tries STR (Stealth): {total} (d20 ")),
        "{said}"
    );

    // A tool alone, trained: Dexterity and the Proficiency Bonus, one d20
    let (question, record) = ask(&mut game, &[("tool", "Thieves' tools")]);
    assert_eq!(question, "Thieves' tools check, DC 5");
    assert_eq!(record.notation, "1d20");
    let total = record
        .total
        .checked_add(mod_of(&game, "DEX"))
        .unwrap()
        .checked_add(prof)
        .unwrap();
    let said = said_total(&game, "Wren tries Thieves' tools: ");
    assert!(
        said.starts_with(&format!("Wren tries Thieves' tools: {total} (d20 ")),
        "{said}"
    );
}

/// An ask for a check with no ability, skill or tool is refused, with what to
/// choose.
#[test]
fn a_check_with_nothing_chosen_is_refused() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let args = BTreeMap::from([("dc".to_string(), Value::whole(12))]);
    accepted(game.ask("check", &[wren], args).unwrap());
    // Nobody is asked: the ask is skipped, with its reason on the Timeline
    assert!(game.open_asks(Viewer::gm(None)).is_empty());
    let skipped = game.timeline().unwrap().iter().find_map(|e| match &e.kind {
        EntryKind::AskSkipped { reason, .. } => Some(game.render(reason)),
        _ => None,
    });
    assert_eq!(
        skipped.as_deref(),
        Some("Choose an ability, or a skill or a tool, for the check.")
    );
}

/// Incapacitated (SRD 5.2.1, Surprised): "If you're Incapacitated when you
/// roll Initiative, you have Disadvantage on the roll", by the condition and
/// by any which counts as it, such as Paralyzed; a creature which is not
/// rolls one d20.
#[test]
fn an_incapacitated_creature_rolls_initiative_with_disadvantage() {
    for (status, notation) in [
        (None, "1d20"),
        (Some("incapacitated"), "2d20kl1"),
        (Some("paralyzed"), "2d20kl1"),
    ] {
        let mut game = crypt(1);
        let [ilse, wren] = ["ilse", "wren"].map(|k| id(&game, k));
        if let Some(status) = status {
            start(&mut game, ilse, status);
        }
        accepted(game.set_encounter(true, Some(vec![ilse, wren])).unwrap());
        let rolled = |who: EntityId| {
            game.timeline()
                .unwrap()
                .iter()
                .find_map(|e| match &e.kind {
                    EntryKind::Roll { record, .. }
                        if e.target == Some(who)
                            && record.tags.iter().any(|t| t == "initiative") =>
                    {
                        Some(record.notation.clone())
                    }
                    _ => None,
                })
                .unwrap()
        };
        assert_eq!(rolled(ilse), notation, "{status:?}");
        // Wren, who is not, rolls one d20
        assert_eq!(rolled(wren), "1d20", "{status:?}");
    }
}

/// Initiative is "a Dexterity check" (SRD 5.2.1), so what changes a check or
/// any D20 Test changes it: Poisoned and Frightened give Disadvantage, and
/// Exhaustion takes 2 a level. It has nothing to fail, so a rogue's Stroke of
/// Luck does not ask about it.
#[test]
fn initiative_is_a_dexterity_check() {
    // What she adds with no condition, her Dexterity and her Alert
    let mut usual = None;
    for (status, levels, notation, less) in [
        (None, 0, "1d20", 0),
        (Some("poisoned"), 1, "2d20kl1", 0),
        (Some("frightened"), 1, "2d20kl1", 0),
        (Some("exhaustion"), 2, "1d20", 4),
    ] {
        let mut game = crypt(1);
        let [wren, ilse] = ["wren", "ilse"].map(|k| id(&game, k));
        set_level(&mut game, wren, "ROGUE_LEVEL", 20);
        for _ in 0..levels {
            start(&mut game, wren, status.unwrap());
        }
        accepted(game.set_encounter(true, Some(vec![wren, ilse])).unwrap());
        let timeline = game.timeline().unwrap();
        let record = timeline
            .iter()
            .find_map(|e| match &e.kind {
                EntryKind::Roll { record, .. }
                    if e.target == Some(wren) && record.tags.iter().any(|t| t == "initiative") =>
                {
                    Some(record)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(record.notation, notation, "{status:?}");
        let whole = |d: charming_rpg_dsl::decimal::Decimal| d.to_string().parse::<i64>().unwrap();
        let added = whole(record.total) - whole(record.natural);
        assert_eq!(added, *usual.get_or_insert(added) - less, "{status:?}");
        assert!(game.prompt().is_none(), "{status:?}");
    }
}

/// A player asked for a roll is told what it is for and what it must beat,
/// or that the GM keeps the DC to themselves, and with what the GM gave it
/// (SRD 5.2.1: the GM may call for Advantage or Disadvantage). A player's own
/// dice are asked for as many dice as the roll makes: two for Advantage
/// from the GM, and one for Disadvantage and Advantage together.
#[test]
fn a_check_says_its_dc_and_its_edge_and_asks_for_the_dice_it_makes() {
    let asked = |edge: &str, tell: bool| {
        let mut game = crypt(1);
        let wren = id(&game, "wren");
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String("Perception".into())),
            ("dc".to_string(), Value::whole(15)),
            ("edge".to_string(), Value::String(edge.into())),
            ("tell".to_string(), Value::Bool(tell)),
        ]);
        accepted(game.ask("check", &[wren], args).unwrap());
        let open = game.open_asks(Viewer::player(Some(wren)));
        let question = open[0].question.clone();
        let outcome = game
            .answer_ask_by_hand(open[0].asked, wren, &Inputs::new(), Answerer::Player)
            .unwrap();
        let Outcome::Waiting { question: waiting } = outcome else {
            panic!("{outcome:?}");
        };
        (question, waiting)
    };
    assert_eq!(
        asked("Normal", true),
        (
            "Perception check, DC 15".to_string(),
            "Waiting for Wren: Roll 1d20 for your check".to_string()
        )
    );
    assert_eq!(
        asked("Advantage", true),
        (
            "Perception check with Advantage, DC 15".to_string(),
            "Waiting for Wren: Roll 2d20 for your check".to_string()
        )
    );
    assert_eq!(
        asked("Disadvantage", false),
        (
            "Perception check with Disadvantage, the GM keeps the DC to themselves".to_string(),
            "Waiting for Wren: Roll 2d20 for your check".to_string()
        )
    );
}

/// Each kind of ask which rolls a d20 takes the edge: a save, a save against
/// a condition and a tool check, as a check does.
#[test]
fn a_save_and_a_tool_check_take_the_edge_too() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let dice = |game: &mut Game<MemoryStorage>, ask: &str, args: &[(&str, Value)]| {
        let args: BTreeMap<String, Value> = args
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect();
        accepted(game.ask(ask, &[wren], args).unwrap());
        let open = game.open_asks(Viewer::player(Some(wren)));
        let asked = open.last().unwrap().asked;
        let out = game
            .answer_ask_by_hand(asked, wren, &Inputs::new(), Answerer::Player)
            .unwrap();
        let Outcome::Waiting { question } = out else {
            panic!("{out:?}");
        };
        let id = game.prompt_id().unwrap();
        let mut out = game.roll_by_generator(id, Answerer::Player).unwrap();
        // A reaction offered on a failure, such as Tactical Mind, is turned down
        while matches!(out, Outcome::Waiting { .. }) {
            out = game.answer(false, Answerer::Player).unwrap();
        }
        question
    };
    let edge = |e: &str| ("edge", Value::String(e.into()));
    let dc = ("dc", Value::whole(12));
    let wis = ("ability", Value::String("WIS".into()));
    assert_eq!(
        dice(
            &mut game,
            "save",
            &[wis.clone(), dc.clone(), edge("Advantage")]
        ),
        "Waiting for Wren: Roll 2d20 for your save"
    );
    assert_eq!(
        dice(
            &mut game,
            "condition_save",
            &[
                wis,
                dc.clone(),
                edge("Disadvantage"),
                ("condition", Value::String("blinded".into()))
            ]
        ),
        "Waiting for Wren: Roll 2d20 for your save"
    );
    assert_eq!(
        dice(
            &mut game,
            "check",
            &[
                ("tool", Value::String("Thieves' tools".into())),
                dc,
                edge("Advantage")
            ]
        ),
        "Waiting for Wren: Roll 2d20 for your check"
    );
}
