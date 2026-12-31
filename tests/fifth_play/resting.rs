//! Rests, and what they give back: Hit Dice, slots, uses and prepared spells.

use super::*;

/// A hit die is spent on its size: a rogue's d8, healing the roll and
/// Constitution, and one fewer left.
#[test]
fn a_hit_die_is_spent_by_its_size() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let hurt = Edit::Set {
        entity: wren,
        attribute: "HP".into(),
        value: Value::whole(5),
    };
    game.edit(hurt, None).unwrap();
    assert!(labels(&game, wren, "spend_hit_die").is_empty(), "no rest");
    start(&mut game, wren, "short_rested");
    assert_eq!(
        labels(&game, wren, "spend_hit_die"),
        ["Spend a hit die (d8 + 2)"]
    );
    let given = offer(&game, wren, "spend_hit_die", "Spend a hit die (d8");
    accepted(take(&mut game, wren, "spend_hit_die", given));
    assert_eq!(number(&game, wren, "HIT_D8"), 2);
    let healed = number(&game, wren, "HP") - 5;
    assert!((3..=10).contains(&healed), "{healed}");
}

/// "A Long Rest takes at least 8 hours", "A Short Rest takes 1 hour" (SRD
/// 5.2.1, Rest): 4,800 and 600 rounds of 6 seconds, asked for at length on
/// purpose, so an automatic GM passes them whole, where it stops at 100 for
/// an action asked for by mistake.
#[test]
fn a_rest_passes_its_hours_under_an_automatic_gm() {
    let mut game = crypt(1);
    automatic(&mut game);
    let brannoc = id(&game, "brannoc");
    let spent = Edit::Set {
        entity: brannoc,
        attribute: "HIT_D10".into(),
        value: Value::whole(0),
    };
    game.edit(spent, None).unwrap();
    for (rest, rounds) in [("short_rest", 600), ("long_rest", 4800)] {
        let before = game.world().time.now;
        accepted(game.run_command(rest, &[brannoc], BTreeMap::new()).unwrap());
        assert_eq!(game.world().time.now - before, rounds, "{rest}");
        assert!(game.time_request().is_none(), "{rest}");
    }
    assert_eq!(
        number(&game, brannoc, "HIT_D10"),
        number(&game, brannoc, "LEVEL"),
        "the Long Rest gave the dice back"
    );
    assert!(
        !game
            .timeline()
            .unwrap()
            .iter()
            .any(|e| matches!(e.kind, EntryKind::Halted { .. })),
        "nothing halted"
    );
}

/// A manual GM is asked for the same time, and approves 4,800 rounds without
/// being sure, as it was asked for on purpose.
#[test]
fn a_long_rest_waits_for_a_manual_gm_who_need_not_be_sure() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    accepted(
        game.run_command("long_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    let request = game.time_request().unwrap();
    assert_eq!((request.amount, request.long), (4800, true));
    let before = game.world().time.now;
    accepted(game.approve_time().unwrap());
    assert_eq!(game.world().time.now - before, 4800);
}

/// Exhaustion (SRD 5.2.1), one status of six stacks: 2 from each d20 test
/// and 5 feet of speed for each level, a long rest takes one away, and gives
/// back every hit die, and the sixth level is death.
#[test]
fn a_long_rest_takes_away_one_level_of_exhaustion() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let speed = number(&game, brannoc, "SPEED");
    let exhaust = |game: &mut Game<MemoryStorage>| {
        accepted(
            game.run_command("exhaust", &[brannoc], BTreeMap::new())
                .unwrap(),
        );
    };
    for _ in 0..3 {
        exhaust(&mut game);
    }
    assert_eq!(stacks(&game, brannoc, "exhaustion"), 3);
    assert_eq!(number(&game, brannoc, "SPEED"), speed - 15);
    let spent = Edit::Set {
        entity: brannoc,
        attribute: "HIT_D10".into(),
        value: Value::whole(0),
    };
    game.edit(spent, None).unwrap();

    let rest = |game: &mut Game<MemoryStorage>| {
        accepted(
            game.run_command("long_rest", &[brannoc], BTreeMap::new())
                .unwrap(),
        );
        pass_time(game);
    };
    rest(&mut game);
    assert_eq!(stacks(&game, brannoc, "exhaustion"), 2);
    assert_eq!(number(&game, brannoc, "SPEED"), speed - 10);
    // A fighter's: d10s, one a level
    assert_eq!(
        number(&game, brannoc, "HIT_D10"),
        number(&game, brannoc, "LEVEL")
    );
    rest(&mut game);
    rest(&mut game);
    assert!(!has(&game, brannoc, "exhaustion"));
    assert_eq!(number(&game, brannoc, "SPEED"), speed);

    // Six levels: death
    for _ in 0..6 {
        exhaust(&mut game);
    }
    assert!(has(&game, brannoc, "dead"));
}

/// "A Short Rest ... When you finish the rest, you gain the following
/// benefits: Spend Hit Point Dice" (SRD 5.2.1): a hit die is spent at the
/// rest's end, not at any time, for a rogue, a fighter and a sorcerer alike.
#[test]
fn hit_dice_are_spent_at_the_end_of_a_short_rest() {
    for (who, die) in [
        ("wren", "HIT_D8"),
        ("brannoc", "HIT_D10"),
        ("ilse", "HIT_D6"),
    ] {
        let mut game = crypt(1);
        let who = id(&game, who);
        set_level(&mut game, who, "HP", 1);
        assert!(
            labels(&game, who, "spend_hit_die").is_empty(),
            "offered with no rest"
        );
        accepted(
            game.run_command("short_rest", &[who], BTreeMap::new())
                .unwrap(),
        );
        assert!(
            labels(&game, who, "spend_hit_die").is_empty(),
            "offered while the hour waited"
        );
        pass_time(&mut game);
        let dice = number(&game, who, die);
        let hp = number(&game, who, "HP");
        let given = offer(&game, who, "spend_hit_die", "Spend a hit die");
        accepted(take(&mut game, who, "spend_hit_die", given));
        assert_eq!(number(&game, who, die), dice - 1);
        assert!(number(&game, who, "HP") > hp);
        // Not for long: ten minutes on, the window is shut
        pass_time(&mut game);
        accepted(game.advance_time_sure(100).unwrap());
        assert!(labels(&game, who, "spend_hit_die").is_empty(), "shut");
    }
}

/// A rest's benefits come when it ends (SRD 5.2.1, Long Rest: "When you
/// finish the rest, you gain the following benefits"): a rest the GM holds
/// gives nothing, and what has a duration runs out over the hours first.
#[test]
fn a_long_rests_benefits_come_at_its_end() {
    for (name, die) in [
        ("brannoc", "HIT_D10"),
        ("wren", "HIT_D8"),
        ("ilse", "HIT_D6"),
    ] {
        let mut game = crypt(1);
        let who = id(&game, name);
        let max = number(&game, who, "HP_MAX");
        set_level(&mut game, who, "HP", 1);
        set_level(&mut game, who, die, 0);
        let bless = Edit::StartStatus {
            until: None,
            entity: who,
            status: "blessed".into(),
            lasts: Some(100),
            anyway: false,
            source: None,
        };
        game.edit(bless, None).unwrap();
        accepted(
            game.run_command("long_rest", &[who], BTreeMap::new())
                .unwrap(),
        );
        assert_eq!(number(&game, who, "HP"), 1, "{name}: healed at once");
        assert_eq!(number(&game, who, die), 0, "{name}: dice at once");
        // Held: nothing yet
        accepted(game.hold_time().unwrap());
        assert_eq!(number(&game, who, "HP"), 1, "{name}: held");
        // Asked again and passed: the benefits, once, and no request left
        accepted(
            game.run_command("long_rest", &[who], BTreeMap::new())
                .unwrap(),
        );
        let before = game.world().time.now;
        pass_time(&mut game);
        assert_eq!(game.world().time.now - before, 4800);
        assert_eq!(number(&game, who, "HP"), max, "{name}");
        assert!(number(&game, who, die) > 0, "{name}");
        assert!(!has(&game, who, "blessed"), "{name}: ran out first");
        assert!(game.time_request().is_none(), "asked for more");
    }
}

/// The whole party resting in one command asks for the night once, and
/// gets it once.
#[test]
fn a_party_rests_for_one_night() {
    let mut game = crypt(1);
    let party: Vec<_> = ["brannoc", "wren", "ilse", "tamsin"]
        .iter()
        .map(|n| id(&game, n))
        .collect();
    for who in &party {
        set_level(&mut game, *who, "HP", 1);
    }
    accepted(
        game.run_command("long_rest", &party, BTreeMap::new())
            .unwrap(),
    );
    let before = game.world().time.now;
    pass_time(&mut game);
    assert_eq!(game.world().time.now - before, 4800);
    assert!(game.time_request().is_none());
    for who in &party {
        assert_eq!(number(&game, *who, "HP"), number(&game, *who, "HP_MAX"));
    }
}

/// As the second session starts the GM is asked "Did the party rest since last
/// time?", with Long Rest and Short Rest for answers (SRD 5.2.1, Short Rest and
/// Long Rest). The first is asked nothing, as "since last time" means nothing
/// then, and nothing runs unasked: the answer runs the game's own command for
/// those ticked, which ask for the hours, so a rest the GM holds gives nothing.
#[test]
fn a_second_session_asks_whether_the_party_rested_and_the_answer_rests_those_ticked() {
    let mut game = crypt(1);
    let (brannoc, wren, ilse) = (id(&game, "brannoc"), id(&game, "wren"), id(&game, "ilse"));
    for who in [brannoc, wren, ilse] {
        set_level(&mut game, who, "HP", 1);
    }
    assert!(game.session_questions().is_empty(), "the first asks none");
    accepted(game.start_session().unwrap());
    accepted(game.end_session(&[brannoc, wren, ilse]).unwrap());

    let asked = game.session_questions();
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert_eq!(asked[0].text, "Did the party rest since last time?");
    let answers: Vec<(&str, &str)> = asked[0]
        .answers
        .iter()
        .map(|a| (a.label.as_str(), a.command.as_str()))
        .collect();
    assert_eq!(
        answers,
        [("Long Rest", "long_rest"), ("Short Rest", "short_rest")]
    );

    // Started: nothing is run unasked, and none is asked while it is played
    accepted(game.start_session().unwrap());
    assert!(game.time_request().is_none());
    assert!(game.session_questions().is_empty());
    assert_eq!(number(&game, brannoc, "HP"), 1);

    // The GM answers Long Rest, with Ilse unticked: the hours are asked for
    // once, and the benefits come as they pass, for those ticked alone
    accepted(
        game.run_command("long_rest", &[brannoc, wren], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(game.time_request().unwrap().amount, 4800);
    pass_time(&mut game);
    for who in [brannoc, wren] {
        assert_eq!(number(&game, who, "HP"), number(&game, who, "HP_MAX"));
    }
    assert_eq!(number(&game, ilse, "HP"), 1, "not ticked, not rested");
}

/// A player asks the GM for a rest, which the GM passes.
#[test]
fn a_player_asks_for_a_rest() {
    for name in ["wren", "ilse"] {
        let mut game = crypt(1);
        let who = id(&game, name);
        set_level(&mut game, who, "HP", 1);
        for (action, hours) in [("ask_short_rest", 600), ("ask_long_rest", 4800)] {
            let given = offer(&game, who, action, "Take a");
            accepted(take(&mut game, who, action, given));
            let request = game.time_request().unwrap();
            assert_eq!((request.amount, request.long), (hours, true));
            assert_eq!(number(&game, who, "HP"), 1, "before the hours");
            pass_time(&mut game);
        }
        assert_eq!(number(&game, who, "HP"), number(&game, who, "HP_MAX"));
    }
}

/// "After you finish a Long Rest, you must wait at least 16 hours before
/// starting another one" (SRD 5.2.1, Long Rest): a player's ask is not
/// offered until then, saying how long is left; the GM's command may still
/// start one, and says it is sooner than the rules allow.
#[test]
fn a_second_long_rest_waits_sixteen_hours() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let ask = |game: &Game<MemoryStorage>| {
        game.actions_for(wren)
            .into_iter()
            .find(|o| o.action == "ask_long_rest")
            .unwrap()
    };
    assert!(ask(&game).unavailable.is_none(), "none finished yet");
    accepted(
        game.run_command("long_rest", &[wren], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    // Finished: 16 hours to wait
    let reason = ask(&game).unavailable.expect("too soon");
    assert!(reason.contains("16 hours"), "{reason}");
    assert!(reason.contains("16 more hours"), "{reason}");
    // 15 hours and 59 minutes later: still 1 hour (rounded up)
    let ended = number(&game, wren, "LONG_REST_ENDED");
    assert_eq!(ended, i64::try_from(*game.world().time.now).unwrap());
    set_level(&mut game, wren, "LONG_REST_ENDED", ended - 9599);
    let reason = ask(&game).unavailable.expect("still too soon");
    assert!(reason.contains("1 more hour before"), "{reason}");
    // The GM's own command is not held: it starts the rest, and says it is
    // sooner than the rules allow (the GM can override anything)
    let started = game.event_log().len();
    accepted(
        game.run_command("long_rest", &[wren], BTreeMap::new())
            .unwrap(),
    );
    let said: Vec<String> = game.event_log().into_iter().skip(started).collect();
    assert!(
        said.iter()
            .any(|l| l.contains("Wren starts a Long Rest: 8 hours.")
                && l.contains("sooner than the rules allow")),
        "{said:?}"
    );
    assert!(has(&game, wren, "resting_long"));
    pass_time(&mut game);
    // Sixteen hours on, the ask is offered again, and the command says nothing
    // of it
    let ended = number(&game, wren, "LONG_REST_ENDED");
    set_level(&mut game, wren, "LONG_REST_ENDED", ended - 9600);
    assert!(ask(&game).unavailable.is_none());
    let before = game.event_log().len();
    accepted(
        game.run_command("long_rest", &[wren], BTreeMap::new())
            .unwrap(),
    );
    let said: Vec<String> = game.event_log().into_iter().skip(before).collect();
    assert!(
        said.iter()
            .any(|l| l.contains("Wren starts a Long Rest: 8 hours.") && !l.contains("sooner")),
        "{said:?}"
    );
}

/// A rest's dialog says, from the game's own words, what it takes and gives,
/// and the Hit Point Dice each has to spend (SRD 5.2.1, Short Rest), and a
/// Long Rest's how long its character must still wait.
#[test]
fn a_rests_dialog_says_what_it_takes_gives_and_the_dice_to_spend() {
    let mut game = crypt(1);
    let (wren, brannoc) = (id(&game, "wren"), id(&game, "brannoc"));
    let offer = |game: &Game<MemoryStorage>, name: &str| {
        game.commands()
            .into_iter()
            .find(|c| c.command == name)
            .unwrap()
    };
    let short = offer(&game, "short_rest");
    assert!(short.help.as_deref().unwrap().contains("takes 1 hour"));
    assert!(short.help.as_deref().unwrap().contains("Hit Point Dice"));
    assert!(
        offer(&game, "long_rest")
            .help
            .as_deref()
            .unwrap()
            .contains("takes 8 hours")
    );
    let notes = game.command_notes(&[brannoc, wren]);
    let lines: Vec<&str> = notes["short_rest"]
        .iter()
        .map(|n| n.text.as_str())
        .collect();
    assert_eq!(lines.len(), 2);
    assert!(
        lines.iter().all(|l| l.contains("Hit Point Dice to spend")),
        "{lines:?}"
    );
    // Nothing to wait for before a first Long Rest, then the hours left
    assert_eq!(
        notes["long_rest"]
            .iter()
            .map(|n| n.text.as_str())
            .collect::<Vec<_>>(),
        ["", ""]
    );
    accepted(
        game.run_command("long_rest", &[wren], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    let again = game.command_notes(&[wren]);
    assert_eq!(again["long_rest"][0].text, "must wait 16 more hours");
}

/// Puts a prepared spell away or takes one up, if the rules let the character:
/// whether they did.
fn prepare_change(
    game: &mut Game<MemoryStorage>,
    who: EntityId,
    action: &str,
    label: &str,
) -> bool {
    let Some(given) = game
        .actions_for(who)
        .into_iter()
        .find(|o| o.action == action && o.label.starts_with(label))
        .map(|o| o.inputs)
    else {
        return false;
    };
    matches!(take(game, who, action, given), Outcome::Accepted { .. })
}

/// A fight, begun and ended.
fn a_fight(game: &mut Game<MemoryStorage>, who: EntityId) {
    let goblin = id(game, "goblin_1");
    accepted(game.set_encounter(true, Some(vec![who, goblin])).unwrap());
    accepted(game.set_encounter(false, None).unwrap());
}

/// A wizard and a cleric change any of their prepared spells on finishing a
/// Long Rest, and not before, nor after a fight (SRD 5.2.1, Preparing Spells:
/// "Finish a Long Rest, Any"). Prepare and Unprepare were free out of a
/// fight.
#[test]
fn a_wizard_and_a_cleric_change_prepared_spells_after_a_long_rest() {
    for (name, first, second) in [
        ("ilse", "Unprepare Burning Hands", "Unprepare Sleep"),
        ("tamsin", "Unprepare Healing Word", "Unprepare Guiding Bolt"),
    ] {
        let mut game = crypt(1);
        let who = id(&game, name);
        // Not yet: the character was made, and has not rested
        assert!(
            !prepare_change(&mut game, who, "unprepare_spell", first),
            "{name}"
        );
        assert!(
            labels(&game, who, "prepare_spell").is_empty()
                || !prepare_change(&mut game, who, "prepare_spell", "Prepare"),
            "{name}"
        );
        long_rest(&mut game, who);
        // Any number of them, and others in place
        assert!(
            prepare_change(&mut game, who, "unprepare_spell", first),
            "{name}"
        );
        assert!(
            prepare_change(&mut game, who, "unprepare_spell", second),
            "{name}"
        );
        assert!(
            prepare_change(&mut game, who, "prepare_spell", "Prepare"),
            "{name}"
        );
        assert!(
            prepare_change(&mut game, who, "prepare_spell", "Prepare"),
            "{name}"
        );
        // A fight ends the chance, until the next rest
        a_fight(&mut game, who);
        assert!(
            !prepare_change(&mut game, who, "unprepare_spell", first),
            "{name}"
        );
        long_rest(&mut game, who);
        assert!(
            prepare_change(&mut game, who, "unprepare_spell", first),
            "{name}"
        );
    }
}

/// A paladin changes one prepared spell after a Long Rest (SRD 5.2.1,
/// Preparing Spells: "Finish a Long Rest, One"); a bard, a sorcerer and a
/// warlock change one on gaining a level.
#[test]
fn a_paladin_changes_one_prepared_spell_after_a_long_rest_and_a_bard_on_gaining_a_level() {
    let game_of = paladin("divine_favor, bless, cure_wounds", "prepare_paladin");
    let mut game = game_of(1);
    let brannoc = id(&game, "brannoc");
    assert!(!prepare_change(
        &mut game,
        brannoc,
        "unprepare_spell",
        "Unprepare Bless"
    ));
    long_rest(&mut game, brannoc);
    assert!(prepare_change(
        &mut game,
        brannoc,
        "unprepare_spell",
        "Unprepare Bless"
    ));
    // One only: no second goes before the first is replaced
    assert!(!prepare_change(
        &mut game,
        brannoc,
        "unprepare_spell",
        "Unprepare Cure Wounds"
    ));
    assert!(prepare_change(
        &mut game,
        brannoc,
        "prepare_spell",
        "Prepare"
    ));
    assert!(!prepare_change(
        &mut game,
        brannoc,
        "unprepare_spell",
        "Unprepare Cure Wounds"
    ));

    // A bard changes one spell on gaining a level (SRD 5.2.1, Changing Your
    // Prepared Spells: "Whenever you gain a Bard level, you can replace one
    // spell on your list"), in the level review, which forgets it and learns
    // another (see fifth_creation.rs): so out of a fight she prepares and
    // puts away none, whatever else happens
    let lyra = r#"
entity "lyra" {
  type       = character
  name       = "Lyra"
  location   = crypt
  at         = point(4, 3)
  LEVEL      = 3
  BARD_LEVEL = 3
  SLOTS      = [4, 2, 0, 0, 0, 0, 0, 0, 0]
  abilities  = [healing_word, faerie_fire, sleep, cure_wounds, bless, shield_spell]
}

entity "lyra_class" {
  definition = bard
  location   = lyra
  holder     = "classes"
}
"#;
    let defs = crypt_defs_with(lyra, ("crypt", "crypt"), "prepare_bard");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let lyra = id(&game, "lyra");
    assert!(!prepare_change(
        &mut game,
        lyra,
        "unprepare_spell",
        "Unprepare Sleep"
    ));
    // A long rest gives a bard none, as it gives a wizard any
    long_rest(&mut game, lyra);
    assert!(!prepare_change(
        &mut game,
        lyra,
        "unprepare_spell",
        "Unprepare Sleep"
    ));
    assert_eq!(number(&game, lyra, "SPELL_CHANGES"), 0);
}

/// A scenario's paladin, whose spells say no class they came from, replaces
/// one with another of the paladin's list after each Long Rest, but not after a
/// fight, and a multiclass one replaces no spell of the other class.
#[test]
fn a_scenarios_paladin_replaces_a_prepared_spell_after_each_long_rest() {
    let serah = r#"
entity "serah" {
  type          = character
  name          = "Serah"
  location      = crypt
  at            = point(4, 3)
  LEVEL         = 5
  PALADIN_LEVEL = 2
  WIZARD_LEVEL  = 3
  SLOTS         = [4, 3, 0, 0, 0, 0, 0, 0, 0]
  abilities     = [bless, command, cure_wounds, magic_missile, sleep]
}

entity "serah_paladin" {
  definition = paladin
  location   = serah
  holder     = "classes"
}

entity "serah_wizard" {
  definition = wizard
  location   = serah
  holder     = "classes"
}
"#;
    let defs = crypt_defs_with(serah, ("crypt", "crypt"), "replace_paladin");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let serah = id(&game, "serah");
    let action = "replace_class_spell";
    assert!(labels(&game, serah, action).is_empty());
    long_rest(&mut game, serah);
    let mut offered = labels(&game, serah, action);
    offered.sort_unstable();
    assert_eq!(
        offered,
        [
            "Paladin spells: replace Bless",
            "Paladin spells: replace Command",
            "Paladin spells: replace Cure Wounds",
        ]
    );
    accepted(replace_cantrip(
        &mut game,
        serah,
        action,
        "Paladin spells: replace Bless",
        "heroism",
    ));
    // The player reads which spell went, though they know it no longer
    let log = game.event_log_since_restart_for(charming_rpg_engine::Viewer::player(Some(serah)));
    let line = "Serah prepares Heroism in place of Bless.".to_string();
    assert!(log.contains(&line), "{log:?}");
    // Ready at once, and the rest's one paladin spell, though a wizard
    // may change any of theirs
    let ready = labels(&game, serah, "unprepare_spell");
    assert!(ready.contains(&"Unprepare Heroism".into()), "{ready:?}");
    assert!(!ready.contains(&"Unprepare Bless".into()), "{ready:?}");
    assert!(labels(&game, serah, action).is_empty());

    long_rest(&mut game, serah);
    assert_eq!(labels(&game, serah, action).len(), 3);
    a_fight(&mut game, serah);
    assert!(labels(&game, serah, action).is_empty());
    assert_eq!(number(&game, serah, "PALADIN_SPELL_CHANGE"), 0);
}

/// Memorize Spell (SRD 5.2.1, Wizard level 5): after a Short Rest, a wizard
/// replaces one prepared level 1+ spell with another from the spellbook,
/// once for each rest. A wizard below level 5, and another class, are not
/// offered it.
#[test]
fn memorize_spell_swaps_a_prepared_spell_after_a_short_rest() {
    let mut game = crypt(1);
    let (ilse, tamsin) = (id(&game, "ilse"), id(&game, "tamsin"));
    // Below level 5: not offered after a Short Rest
    start(&mut game, ilse, "short_rested");
    assert!(labels(&game, ilse, "memorize_spell").is_empty());
    set_level(&mut game, ilse, "WIZARD_LEVEL", 5);
    set_level(&mut game, ilse, "LEVEL", 5);
    assert!(!labels(&game, ilse, "memorize_spell").is_empty());
    // Another class is not offered it
    start(&mut game, tamsin, "short_rested");
    assert!(labels(&game, tamsin, "memorize_spell").is_empty());
    // With every spell of the book prepared there is none to take up, so
    // Sleep is put away first, which is free
    after_a_long_rest(&mut game, ilse);
    let away = offer(&game, ilse, "unprepare_spell", "Unprepare Sleep");
    accepted(take(&mut game, ilse, "unprepare_spell", away));
    let mut swap = offer(
        &game,
        ilse,
        "memorize_spell",
        "Memorize Spell: put away Magic Missile",
    );
    let sleep = offer(&game, ilse, "prepare_spell", "Prepare Sleep");
    swap.insert("new".to_string(), sleep["spell"].clone());
    accepted(take(&mut game, ilse, "memorize_spell", swap));
    assert!(!labels(&game, ilse, "prepare_spell").is_empty());
    assert!(labels(&game, ilse, "unprepare_spell").contains(&"Unprepare Sleep".to_string()));
    assert!(
        !labels(&game, ilse, "unprepare_spell").contains(&"Unprepare Magic Missile".to_string())
    );
    assert!(labels(&game, ilse, "prepare_spell").contains(&"Prepare Magic Missile".to_string()));
    assert!(has(&game, ilse, "memorized"));
    // Once for each rest
    assert!(labels(&game, ilse, "memorize_spell").is_empty());
    // And not in a fight
    let goblin = id(&game, "goblin_1");
    accepted(game.set_encounter(true, Some(vec![ilse, goblin])).unwrap());
    assert!(labels(&game, ilse, "memorize_spell").is_empty());
}

/// The cantrips `who` knows, each with what it came from, by the key of the
/// class, lineage or feat that gave it, as `(cantrip, source)`, in order.
fn cantrips_of(game: &Game<MemoryStorage>, who: EntityId) -> Vec<(String, String)> {
    let world = game.world();
    let mut known: Vec<(String, String)> = world
        .abilities
        .iter()
        .filter(|k| k.holder == who)
        .filter(|k| {
            world
                .entity(k.id)
                .is_some_and(|e| e.entity_type == "cantrip")
        })
        .map(|k| {
            let source = k
                .source
                .and_then(|s| world.entity(s))
                .and_then(|e| e.definition.clone())
                .unwrap_or_default();
            (k.ability.clone(), source)
        })
        .collect();
    known.sort_unstable();
    known
}

/// What `who` replaces a cantrip with: the option of `action` which puts
/// away the one named, and learns `new`.
fn replace_cantrip(
    game: &mut Game<MemoryStorage>,
    who: EntityId,
    action: &str,
    old: &str,
    new: &str,
) -> Outcome {
    let mut given = offer(game, who, action, old);
    let wanted = Value::block(charming_rpg_dsl::model::BlockKind::Definition, new);
    given.insert("new".to_string(), Input::of(&wanted));
    take(game, who, action, given)
}

/// The Event Log as a character's player reads it, where what they can no
/// longer see is "Something".
fn players_log(game: &Game<MemoryStorage>, who: EntityId) -> Vec<String> {
    game.event_log_since_restart_for(charming_rpg_engine::Viewer::player(Some(who)))
}

/// Wizard's Cantrips (SRD 5.2.1, Wizard): "Whenever you finish a Long Rest,
/// you can replace one of your cantrips from this feature with another
/// Wizard cantrip of your choice." Only the cantrips she took as a wizard
/// are offered to put away, and any cantrip of the wizard's list she does not
/// know from that feature to learn. Not before a Long Rest is finished, nor
/// again until the next.
#[test]
fn a_wizard_replaces_one_wizard_cantrip_after_a_long_rest() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    let before = cantrips_of(&game, ilse);
    assert!(before.contains(&pair("fire_bolt", "wizard")), "{before:?}");
    assert!(
        before.contains(&pair("mage_hand", "feat_mi_wizard_int")),
        "{before:?}"
    );
    // Not yet: she was made, and has not rested
    let reason = rejected(replace_cantrip(
        &mut game,
        ilse,
        "replace_wizard_cantrip",
        "Wizard's Cantrips: replace Fire Bolt",
        "acid_splash",
    ));
    assert!(reason.contains("Long Rest"), "{reason}");
    assert_eq!(cantrips_of(&game, ilse), before);

    long_rest(&mut game, ilse);
    // The three she took as a wizard are offered, not the feat's, nor the
    // lineage's
    let mut offered: Vec<String> = labels(&game, ilse, "replace_wizard_cantrip");
    offered.sort_unstable();
    assert_eq!(
        offered,
        [
            "Wizard's Cantrips: replace Fire Bolt",
            "Wizard's Cantrips: replace Light",
            "Wizard's Cantrips: replace Ray of Frost",
        ]
    );
    let old = "Wizard's Cantrips: replace Fire Bolt";
    let action = "replace_wizard_cantrip";
    // The new one is a cantrip of the wizard's list she does not know from
    // the feature: not a cleric's, not one she has, not another kind of spell
    for (new, why) in [
        ("sacred_flame", "a cleric's"),
        ("light", "known already"),
        ("fire_bolt", "the one put away"),
        ("magic_missile", "a spell"),
    ] {
        let reason = rejected(replace_cantrip(&mut game, ilse, action, old, new));
        assert!(reason.contains("new"), "{why}: {reason}");
        assert_eq!(cantrips_of(&game, ilse), before, "{why}");
    }
    accepted(replace_cantrip(&mut game, ilse, action, old, "acid_splash"));
    let line = "Ilse replaces the cantrip Fire Bolt with Acid Splash, from the wizard's list.";
    let log = players_log(&game, ilse);
    assert!(log.iter().any(|l| l == line), "{log:?}");
    let after = cantrips_of(&game, ilse);
    assert!(!after.contains(&pair("fire_bolt", "wizard")), "{after:?}");
    assert!(after.contains(&pair("acid_splash", "wizard")), "{after:?}");
    assert_eq!(after.len(), before.len());
    // What the feat and the lineage gave stays
    assert!(
        after.contains(&pair("mage_hand", "feat_mi_wizard_int")),
        "{after:?}"
    );
    assert!(
        after.contains(&pair("prestidigitation", "high_elf")),
        "{after:?}"
    );
    // The choice is on the Timeline, with the action
    let chosen = game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::Action { action, inputs }
        if action == "replace_wizard_cantrip"
            && inputs.get("new") == Some(&Input::of(&Value::block(
                charming_rpg_dsl::model::BlockKind::Definition,
                "acid_splash",
            ))))
    });
    assert!(chosen, "the Timeline has the choice");

    // Once for each Long Rest
    let reason = rejected(replace_cantrip(
        &mut game,
        ilse,
        action,
        "Wizard's Cantrips: replace Light",
        "chill_touch",
    ));
    assert!(reason.contains("Long Rest"), "{reason}");
    long_rest(&mut game, ilse);
    accepted(replace_cantrip(
        &mut game,
        ilse,
        action,
        "Wizard's Cantrips: replace Acid Splash",
        "fire_bolt",
    ));
    assert!(cantrips_of(&game, ilse).contains(&pair("fire_bolt", "wizard")));
}

/// A fight ends the chance, as it does for prepared spells, and a cleric,
/// who is no wizard, is offered neither this nor a High Elf's.
#[test]
fn a_fight_ends_the_chance_to_replace_a_cantrip_and_a_cleric_has_none() {
    let mut game = crypt(1);
    let (ilse, tamsin) = (id(&game, "ilse"), id(&game, "tamsin"));
    long_rest(&mut game, ilse);
    long_rest(&mut game, tamsin);
    assert!(!labels(&game, ilse, "replace_wizard_cantrip").is_empty());
    assert_eq!(number(&game, tamsin, "WIZARD_CANTRIP_CHANGE"), 0);
    assert_eq!(number(&game, tamsin, "LINEAGE_CANTRIP_CHANGE"), 0);
    for action in ["replace_wizard_cantrip", "replace_lineage_cantrip"] {
        assert!(labels(&game, tamsin, action).is_empty(), "{action}");
    }
    a_fight(&mut game, ilse);
    assert_eq!(number(&game, ilse, "WIZARD_CANTRIP_CHANGE"), 0);
    assert_eq!(number(&game, ilse, "LINEAGE_CANTRIP_CHANGE"), 0);
    let reason = rejected(replace_cantrip(
        &mut game,
        ilse,
        "replace_wizard_cantrip",
        "Wizard's Cantrips: replace Fire Bolt",
        "acid_splash",
    ));
    assert!(reason.contains("Long Rest"), "{reason}");
}

/// A druid, who replaces a cantrip on gaining a level, is offered neither
/// replacement after a Long Rest.
#[test]
fn a_druid_replaces_no_cantrip_after_a_long_rest() {
    let rowan = r#"
entity "rowan" {
  type         = character
  name         = "Rowan"
  location     = crypt
  at           = point(4, 3)
  LEVEL        = 3
  DRUID_LEVEL  = 3
  SLOTS        = [4, 2, 0, 0, 0, 0, 0, 0, 0]
  abilities    = [druidcraft, guidance, produce_flame, cure_wounds]
}

entity "rowan_class" {
  definition = druid
  location   = rowan
  holder     = "classes"
}
"#;
    let defs = crypt_defs_with(rowan, ("crypt", "crypt"), "druid_cantrips");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let rowan = id(&game, "rowan");
    long_rest(&mut game, rowan);
    for action in ["replace_wizard_cantrip", "replace_lineage_cantrip"] {
        assert!(labels(&game, rowan, action).is_empty(), "{action}");
    }
    assert_eq!(number(&game, rowan, "WIZARD_CANTRIP_CHANGE"), 0);
    assert_eq!(number(&game, rowan, "LINEAGE_CANTRIP_CHANGE"), 0);
}

/// A High Elf's cantrip (SRD 5.2.1, Elf): "You know the Prestidigitation
/// cantrip. Whenever you finish a Long Rest, you can replace that cantrip with
/// a different cantrip from the Wizard spell list." Not before a Long Rest,
/// once for each, and the wizard's own cantrips are the wizard's to replace,
/// a rest's worth each.
#[test]
fn a_high_elf_replaces_the_cantrip_her_lineage_gave_after_a_long_rest() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    let action = "replace_lineage_cantrip";
    let old = "High Elf: replace Prestidigitation";
    let before = cantrips_of(&game, ilse);
    let reason = rejected(replace_cantrip(&mut game, ilse, action, old, "acid_splash"));
    assert!(reason.contains("Long Rest"), "{reason}");

    long_rest(&mut game, ilse);
    assert_eq!(labels(&game, ilse, action), [old]);
    // A different cantrip of the wizard's list: not the one she puts away,
    // not a cleric's
    for new in ["prestidigitation", "sacred_flame"] {
        rejected(replace_cantrip(&mut game, ilse, action, old, new));
        assert_eq!(cantrips_of(&game, ilse), before, "{new}");
    }
    accepted(replace_cantrip(&mut game, ilse, action, old, "acid_splash"));
    let line =
        "Ilse replaces the cantrip Prestidigitation with Acid Splash, from the wizard's list.";
    let log = players_log(&game, ilse);
    assert!(log.iter().any(|l| l == line), "{log:?}");
    let after = cantrips_of(&game, ilse);
    assert!(
        !after.contains(&pair("prestidigitation", "high_elf")),
        "{after:?}"
    );
    assert!(
        after.contains(&pair("acid_splash", "high_elf")),
        "{after:?}"
    );
    assert_eq!(after.len(), before.len());
    // The wizard's are still hers to replace, once
    assert!(after.contains(&pair("fire_bolt", "wizard")), "{after:?}");
    assert!(!labels(&game, ilse, "replace_wizard_cantrip").is_empty());
    // Once for each Long Rest
    let reason = rejected(replace_cantrip(
        &mut game,
        ilse,
        action,
        "High Elf: replace Acid Splash",
        "chill_touch",
    ));
    assert!(reason.contains("Long Rest"), "{reason}");

    // After the next, the one she chose is the one to replace
    long_rest(&mut game, ilse);
    assert_eq!(
        labels(&game, ilse, action),
        ["High Elf: replace Acid Splash"]
    );
    accepted(replace_cantrip(
        &mut game,
        ilse,
        action,
        "High Elf: replace Acid Splash",
        "prestidigitation",
    ));
    let again = cantrips_of(&game, ilse);
    assert!(
        !again.contains(&pair("acid_splash", "high_elf")),
        "{again:?}"
    );
    assert!(
        again.contains(&pair("prestidigitation", "high_elf")),
        "{again:?}"
    );
    assert_eq!(again.len(), before.len());
}

/// What a Short Rest's end gives (SRD 5.2.1, Short Rest: "When you finish the
/// rest, you gain the following benefits: Spend Hit Point Dice ...") is part
/// of the rest: no round of the GM's to approve for each die, and kept in
/// sight, not folded under Other, for a fighter, a rogue and a wizard alike.
#[test]
fn a_short_rests_benefits_are_in_sight_and_cost_no_time() {
    for (who, die) in [
        ("wren", "HIT_D8"),
        ("brannoc", "HIT_D10"),
        ("ilse", "HIT_D6"),
    ] {
        let mut game = crypt(1);
        let who = id(&game, who);
        set_level(&mut game, who, "HP", 1);
        start(&mut game, who, "short_rested");
        let spend = game
            .actions_for(who)
            .into_iter()
            .find(|o| o.action == "spend_hit_die")
            .expect("a hit die to spend");
        assert!(spend.in_sight, "{spend:?}");
        let dice = number(&game, who, die);
        let given = offer(&game, who, "spend_hit_die", "Spend a hit die");
        accepted(take(&mut game, who, "spend_hit_die", given));
        assert_eq!(number(&game, who, die), dice - 1);
        assert!(
            game.time_request().is_none(),
            "a hit die asked the GM for a round"
        );
    }
    // A wizard's Arcane Recovery and Memorize Spell are in sight too
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    set_level(&mut game, ilse, "WIZARD_LEVEL", 5);
    set_level(&mut game, ilse, "LEVEL", 5);
    let spent = Edit::Set {
        entity: ilse,
        attribute: "SLOTS".into(),
        value: Value::List(vec![Value::whole(0); 9]),
    };
    game.edit(spent, None).unwrap();
    start(&mut game, ilse, "short_rested");
    for action in ["arcane_recovery", "memorize_spell"] {
        let listed = game
            .actions_for(ilse)
            .into_iter()
            .find(|o| o.action == action)
            .unwrap_or_else(|| panic!("{action} offered"));
        assert!(listed.in_sight, "{action} folded under Other");
    }
}

/// Short Rest (SRD 5.2.1): "You regain Hit Points equal to the total (minimum
/// of 1 Hit Point)". Her Constitution takes 4 off, so a d8's 5 or less would
/// give 1 or nothing, or take some away.
#[test]
fn a_hit_die_gives_back_at_least_1_hit_point() {
    let mut least = 0;
    for seed in 1..=12 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        set_level(&mut game, wren, "CON_BASE", 1);
        assert_eq!(number(&game, wren, "CON_MOD"), -4);
        set_level(&mut game, wren, "HP", 5);
        start(&mut game, wren, "short_rested");
        let given = offer(&game, wren, "spend_hit_die", "Spend a hit die (d8");
        accepted(take(&mut game, wren, "spend_hit_die", given));
        let rolled = last_roll(&game, "healing").total.to_string();
        let healed = number(&game, wren, "HP") - 5;
        assert_eq!(healed, rolled.parse::<i64>().unwrap().max(1));
        least += i64::from(rolled.starts_with('-') || rolled == "0");
    }
    assert!(least > 0, "no roll came to less than 1");
}
