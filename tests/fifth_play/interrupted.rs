//! Rests, attunement and rituals broken off.

use super::*;

/// SRD 5.2.1's Long Rest: "Taking any damage" interrupts it; "If you rested
/// at least 1 hour before the interruption, you gain the benefits of a
/// Short Rest", and "the rest requires 1 additional hour per interruption to
/// finish". Brannoc falls two hours in: a Short Rest's benefits, no Long
/// Rest's as its first end passes, and resumed by the GM, 7 hours more.
#[test]
fn damage_interrupts_a_long_rest_and_resuming_it_takes_an_hour_more() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    set_level(&mut game, brannoc, "HIT_D10", 0);
    let started = game.world().time.now;
    accepted(
        game.run_command("long_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    assert!(has(&game, brannoc, "resting_long"));
    accepted(game.advance_time_sure(1200).unwrap());
    let fall = BTreeMap::from([("feet".to_string(), Value::whole(10))]);
    accepted(game.run_command("fall", &[brannoc], fall).unwrap());
    assert!(!has(&game, brannoc, "resting_long"));
    assert!(
        has(&game, brannoc, "short_rested"),
        "a Short Rest's benefits"
    );
    let said = "Brannoc's Long Rest is interrupted by damage, after an hour or more: a Short Rest's benefits. The GM may resume it, an hour longer.";
    assert!(
        game.event_log().iter().any(|l| l == said),
        "{:?}",
        game.event_log()
    );
    // The end first scheduled passes, and gives nothing
    let ended = number(&game, brannoc, "LONG_REST_ENDED");
    accepted(game.advance_time_sure(3700).unwrap());
    assert!(game.world().time.now > started + 4800);
    assert_eq!(number(&game, brannoc, "LONG_REST_ENDED"), ended);
    assert_eq!(number(&game, brannoc, "HIT_D10"), 0);
    // Resumed: 8 hours and 1 more, less the 2 rested
    accepted(
        game.run_command("resume_long_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    assert!(
        game.event_log()
            .iter()
            .any(|l| l == "Brannoc resumes a Long Rest: 7 more hours."),
        "{:?}",
        game.event_log()
    );
    assert_eq!(game.time_request().unwrap().amount, 4200);
    accepted(game.approve_time().unwrap());
    assert_eq!(
        number(&game, brannoc, "HIT_D10"),
        number(&game, brannoc, "LEVEL")
    );
    assert!(!has(&game, brannoc, "resting_long"));
    let resumed = game.timeline().unwrap().iter().any(
        |e| matches!(&e.kind, EntryKind::Command { command, .. } if command == "resume_long_rest"),
    );
    assert!(resumed, "the GM's resuming is on the Timeline");
}

/// A spell which spends a slot, and Rolling Initiative, interrupt a Long
/// Rest too (SRD 5.2.1), with no Short Rest's benefits before an hour; the
/// GM may resume one without the hour, an interruption waived, and finish
/// one now, its benefits given at once.
#[test]
fn a_spell_or_a_fight_interrupts_a_long_rest_and_the_gm_may_finish_it() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    accepted(
        game.run_command("long_rest", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    accepted(game.advance_time_sure(300).unwrap());
    let slots = slot(&game, tamsin, 1);
    let mut cure = offer(&game, tamsin, "cure_wounds", "Cure Wounds");
    cure.insert("level".to_string(), Input::of(&Value::whole(1)));
    cure.insert("target".to_string(), Input::Entity(tamsin));
    accepted(take(&mut game, tamsin, "cure_wounds", cure));
    assert_eq!(slot(&game, tamsin, 1), slots - 1);
    assert!(!has(&game, tamsin, "resting_long"));
    assert!(!has(&game, tamsin, "short_rested"), "not an hour");
    let said =
        "Tamsin's Long Rest is interrupted by a spell. The GM may resume it, an hour longer.";
    assert!(
        game.event_log().iter().any(|l| l == said),
        "{:?}",
        game.event_log()
    );
    // Not an interruption after all: 8 hours less the 300 rounds rested
    let waived = BTreeMap::from([("hour".to_string(), Value::Bool(false))]);
    accepted(
        game.run_command("resume_long_rest", &[tamsin], waived)
            .unwrap(),
    );
    assert!(has(&game, tamsin, "resting_long"));
    assert_eq!(number(&game, tamsin, "REST_INTERRUPTIONS"), 0);
    assert_eq!(
        number(&game, tamsin, "REST_ENDS") - number(&game, tamsin, "REST_STARTED"),
        4500
    );
    // A fight starts
    accepted(game.set_encounter(true, Some(vec![tamsin])).unwrap());
    assert!(!has(&game, tamsin, "resting_long"));
    assert!(
        game.event_log()
            .iter()
            .any(|l| l.starts_with("Tamsin's Long Rest is interrupted by a fight")),
        "{:?}",
        game.event_log()
    );
    accepted(game.set_encounter(false, None).unwrap());
    // The GM finishes it now
    accepted(
        game.run_command("finish_long_rest", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(slot(&game, tamsin, 1), slots);
    assert_eq!(
        number(&game, tamsin, "LONG_REST_ENDED"),
        i64::try_from(*game.world().time.now).unwrap()
    );
    assert!(!has(&game, tamsin, "resting_long"));
}

/// What a rest which is broken off leaves behind: no request for time
/// waiting, and no end scheduled, so the same hours passing some other way
/// end in nothing (see `unschedule` in docs/dsl/effects.md).
fn nothing_waits(game: &Game<MemoryStorage>) {
    assert!(game.time_request().is_none(), "{:?}", game.time_request());
    assert!(
        game.world().time.queue.is_empty(),
        "{:?}",
        game.world().time.queue
    );
}

/// SRD 5.2.1's Long Rest: "Taking any damage" stops it. Its 8 hours are no
/// longer asked of the GM, and a fight's rounds, merged into the request as it
/// stopped, are asked as they were.
#[test]
fn a_long_rest_stopped_leaves_no_request_for_time_and_no_end() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    accepted(
        game.run_command("long_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(game.time_request().unwrap().amount, 4800);
    let fall = BTreeMap::from([("feet".to_string(), Value::whole(10))]);
    accepted(game.run_command("fall", &[brannoc], fall).unwrap());
    assert!(!has(&game, brannoc, "resting_long"));
    nothing_waits(&game);
    // The same hours passing some other way end in nothing
    let ended = number(&game, brannoc, "LONG_REST_ENDED");
    accepted(game.advance_time_sure(4800).unwrap());
    assert_eq!(number(&game, brannoc, "LONG_REST_ENDED"), ended);
}

/// The GM finishing a Long Rest, or a fight starting, leaves its 8 hours
/// no longer waiting either.
#[test]
fn a_long_rest_finished_or_broken_by_a_fight_withdraws_its_hours() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    accepted(
        game.run_command("long_rest", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    accepted(game.set_encounter(true, Some(vec![tamsin])).unwrap());
    assert!(!has(&game, tamsin, "resting_long"));
    let left = game.time_request();
    assert!(
        left.is_none_or(|r| r.amount < 4800),
        "the rest's 8 hours are not asked for: {left:?}"
    );
    accepted(game.set_encounter(false, None).unwrap());
    // Held by the GM, then finished by the GM
    let mut game = crypt(1);
    accepted(
        game.run_command("long_rest", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    accepted(game.hold_time().unwrap());
    accepted(
        game.run_command("finish_long_rest", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    nothing_waits(&game);
    assert!(!has(&game, tamsin, "resting_long"));
}

/// SRD 5.2.1's Short Rest: "A Short Rest is stopped by the following
/// interruptions: Rolling Initiative; Casting a spell other than a cantrip;
/// Taking any damage. An interrupted Short Rest confers no benefits."
#[test]
fn an_interrupted_short_rest_gives_nothing_and_asks_for_no_time() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    accepted(
        game.run_command("short_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    assert!(has(&game, brannoc, "resting_short"));
    let fall = BTreeMap::from([("feet".to_string(), Value::whole(10))]);
    accepted(game.run_command("fall", &[brannoc], fall).unwrap());
    assert!(!has(&game, brannoc, "resting_short"));
    nothing_waits(&game);
    let said =
        "Brannoc's hour of rest is interrupted by damage: it gives no benefits, and no attunement.";
    assert!(
        game.event_log().iter().any(|l| l == said),
        "{:?}",
        game.event_log()
    );
    // The hour passing some other way gives nothing
    accepted(game.advance_time_sure(600).unwrap());
    assert!(!has(&game, brannoc, "short_rested"));

    // Uninterrupted, it gives its benefits
    accepted(
        game.run_command("short_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    accepted(game.approve_time().unwrap());
    assert!(has(&game, brannoc, "short_rested"));
    assert!(!has(&game, brannoc, "resting_short"));
}

/// A fight starting and a spell with a slot interrupt a Short Rest too, and
/// so does the GM, for something else.
#[test]
fn a_fight_a_spell_or_the_gm_interrupts_a_short_rest() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let start = |game: &mut Game<MemoryStorage>| {
        accepted(
            game.run_command("short_rest", &[tamsin], BTreeMap::new())
                .unwrap(),
        );
        assert!(has(game, tamsin, "resting_short"));
    };
    start(&mut game);
    accepted(game.set_encounter(true, Some(vec![tamsin])).unwrap());
    assert!(!has(&game, tamsin, "resting_short"));
    assert!(
        game.event_log()
            .iter()
            .any(|l| l.contains("interrupted by a fight"))
    );
    accepted(game.set_encounter(false, None).unwrap());
    nothing_waits(&game);

    start(&mut game);
    let mut cure = offer(&game, tamsin, "cure_wounds", "Cure Wounds");
    cure.insert("level".to_string(), Input::of(&Value::whole(1)));
    cure.insert("target".to_string(), Input::Entity(tamsin));
    accepted(take(&mut game, tamsin, "cure_wounds", cure));
    assert!(!has(&game, tamsin, "resting_short"));
    assert!(
        game.event_log()
            .iter()
            .any(|l| l.contains("interrupted by a spell"))
    );
    // Only the spell's own round is asked for, not the hour
    assert!(game.time_request().is_none_or(|r| r.amount == 1 && !r.long));
    assert!(game.world().time.queue.is_empty());
    pass_time(&mut game);

    start(&mut game);
    accepted(
        game.run_command("interrupt_short_rest", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    assert!(!has(&game, tamsin, "resting_short"));
    nothing_waits(&game);
}

/// SRD 5.2.1's Attunement: "If the Short Rest is interrupted, the Attunement
/// attempt fails." The hour broken off, the same time passing some other way
/// does not attune.
#[test]
fn an_attunement_hour_broken_off_ends_in_nothing() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let made = Edit::Create {
        description: None,
        key: Some("amulet_of_health".into()),
        name: "amulet_of_health".into(),
        entity_type: None,
        definition: Some("amulet_of_health".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let given = offer(&game, brannoc, "put_on", "Put on amulet_of_health");
    accepted(take(&mut game, brannoc, "put_on", given));
    let given = offer(&game, brannoc, "attune", "Attune to amulet_of_health");
    take(&mut game, brannoc, "attune", given);
    assert!(has(&game, brannoc, "resting_short"));
    accepted(game.hold_time().unwrap());
    // The GM breaks it off, and then time passes by another way
    accepted(
        game.run_command("interrupt_short_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    nothing_waits(&game);
    accepted(game.advance_time_sure(600).unwrap());
    assert!(labels(&game, brannoc, "end_attunement").is_empty());
    assert!(!game.event_log().iter().any(|l| l.contains("is attuned to")));
    // Not interrupted, it attunes, and the hour is over
    let given = offer(&game, brannoc, "attune", "Attune to amulet_of_health");
    take(&mut game, brannoc, "attune", given);
    accepted(game.approve_time_sure().unwrap());
    assert!(!labels(&game, brannoc, "end_attunement").is_empty());
    assert!(!has(&game, brannoc, "resting_short"));
}

/// SRD 5.2.1's Longer Casting Times: "If your Concentration is broken, the
/// spell fails, but you don't expend a spell slot." A ritual broken off, by
/// the GM or by another spell needing concentration, ends in nothing when
/// its time passes some other way; unbroken, it takes effect.
#[test]
fn a_ritual_broken_off_ends_in_nothing() {
    let mut game = crypt(1);
    let tamsin = id(&game, "ilse");
    let ritual = labels(&game, tamsin, "detect_magic_ritual");
    assert!(!ritual.is_empty(), "no ritual offered to Ilse");
    let slots = slot(&game, tamsin, 1);
    let given = offer(&game, tamsin, "detect_magic_ritual", &ritual[0]);
    accepted(take(&mut game, tamsin, "detect_magic_ritual", given));
    assert!(has(&game, tamsin, "performing_ritual"));
    assert_eq!(game.time_request().unwrap().amount, 101);
    accepted(game.hold_time().unwrap());
    accepted(
        game.run_command("break_off_ritual", &[tamsin], BTreeMap::new())
            .unwrap(),
    );
    nothing_waits(&game);
    assert!(!has(&game, tamsin, "performing_ritual"));
    accepted(game.advance_time_sure(101).unwrap());
    assert!(!has(&game, tamsin, "detecting_magic"), "the spell fails");
    assert_eq!(slot(&game, tamsin, 1), slots, "no slot spent");

    // Unbroken, it takes effect as the ritual ends
    let given = offer(&game, tamsin, "detect_magic_ritual", &ritual[0]);
    accepted(take(&mut game, tamsin, "detect_magic_ritual", given));
    accepted(game.approve_time_sure().unwrap());
    assert!(has(&game, tamsin, "detecting_magic"));
    assert!(!has(&game, tamsin, "performing_ritual"));
}

/// A ritual needs the Magic action on each turn and Concentration (SRD 5.2.1,
/// Longer Casting Times), so one is performed at a time: while one is under
/// way no other is offered, Detect Magic's by a spell prepared and from the
/// spellbook too, and once it is broken off they are again.
#[test]
fn one_ritual_is_performed_at_a_time() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    after_a_long_rest(&mut game, ilse);
    let given = offer(&game, ilse, "unprepare_spell", "Unprepare Detect Magic");
    accepted(take(&mut game, ilse, "unprepare_spell", given));
    let rituals = |game: &Game<MemoryStorage>| -> Vec<String> {
        labels_of(game, ilse)
            .into_iter()
            .filter(|l| l.contains("(ritual"))
            .collect()
    };
    // Her lineage's, which is always prepared, and the book's
    let offered = rituals(&game);
    for action in ["detect_magic_ritual", "detect_magic_ritual_from_book"] {
        assert_eq!(labels(&game, ilse, action).len(), 1, "{action}");
        let given = offer(&game, ilse, action, "Detect Magic (ritual");
        accepted(take(&mut game, ilse, action, given));
        accepted(game.hold_time().unwrap());
        assert!(has(&game, ilse, "performing_ritual"));
        assert_eq!(rituals(&game), Vec::<String>::new(), "{action}");
        accepted(
            game.run_command("break_off_ritual", &[ilse], BTreeMap::new())
                .unwrap(),
        );
        assert_eq!(rituals(&game), offered, "{action}");
    }
}

/// Time passed in parts, as more than 10,000 rounds may not pass at once.
fn pass_rounds(game: &mut Game<MemoryStorage>, mut rounds: u64) {
    while rounds > 0 {
        let part = rounds.min(5000);
        accepted(game.advance_time_sure(part).unwrap());
        rounds -= part;
    }
}

/// A field 200 feet long, beside the crypt, written after the crypt's own.
const FIELD: &str = r#"
map "field" {
  type    = place
  name    = "The Field"
  grid    = "square"
  columns = 40
  rows    = 4
  scale   = 5
}
"#;

/// Brannoc, attuned to an amulet he sets down on the field beside him, and
/// the field's own map for it.
fn attuned_beside_an_amulet() -> (Game<MemoryStorage>, EntityId, EntityId) {
    let defs = crypt_defs_with(FIELD, ("crypt", "crypt"), "field");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    automatic(&mut game);
    let brannoc = id(&game, "brannoc");
    let made = Edit::Create {
        description: None,
        key: Some("amulet_of_health".into()),
        name: "amulet_of_health".into(),
        entity_type: None,
        definition: Some("amulet_of_health".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let given = offer(&game, brannoc, "put_on", "Put on amulet_of_health");
    accepted(take(&mut game, brannoc, "put_on", given));
    let given = offer(&game, brannoc, "attune", "Attune to amulet_of_health");
    accepted(take(&mut game, brannoc, "attune", given));
    let amulet = id(&game, "amulet_of_health");
    let field = id(&game, "field");
    for who in [amulet, brannoc] {
        let moved = Edit::Move {
            entity: who,
            to: field,
            holder: None,
        };
        accepted(game.edit(moved, None).unwrap());
    }
    on_the_field(&mut game, amulet, 2);
    on_the_field(&mut game, brannoc, 0);
    (game, brannoc, amulet)
}

/// Brannoc walks to a cell of the field, as his player does.
fn walks_to(game: &mut Game<MemoryStorage>, who: EntityId, x: i64) {
    let here = match game.attribute(who, "position").unwrap() {
        Value::Point(p) => p.x.thousandths() / 1000,
        other => panic!("{other:?}"),
    };
    let cells: Vec<i64> = if x >= here {
        (here + 1..=x).collect()
    } else {
        (x..here).rev().collect()
    };
    let path = cells.iter().map(|x| Point::whole(*x, 0).unwrap()).collect();
    let given = Inputs::from([(
        "route".to_string(),
        Input::Path {
            path,
            version: None,
        },
    )]);
    accepted(take(game, who, "walk", given));
}

fn on_the_field(game: &mut Game<MemoryStorage>, who: EntityId, x: i64) {
    let place = Edit::Place {
        entity: who,
        map: None,
        at: Point::whole(x, 0).unwrap(),
        facing: None,
    };
    accepted(game.edit(place, None).unwrap());
}

/// SRD 5.2.1's Ending Attunement: "if the item has been more than 100 feet
/// away for at least 24 hours". Brannoc walks 150 feet from the amulet: it
/// stays his for 24 hours, and not after; walking back before, or staying
/// within 100 feet, it stays.
#[test]
fn attunement_ends_when_the_item_is_far_for_a_day() {
    let (mut game, brannoc, amulet) = attuned_beside_an_amulet();
    walks_to(&mut game, brannoc, 32);
    assert!(attuned(&game, amulet), "attuned at first");
    pass_rounds(&mut game, 14399);
    assert!(attuned(&game, amulet), "not yet 24 hours");
    pass_rounds(&mut game, 1);
    assert!(!attuned(&game, amulet), "24 hours");
    assert!(
        game.event_log()
            .iter()
            .any(|l| l.contains("is no longer attuned to it")),
        "{:?}",
        game.event_log()
    );

    // Back near before the day is over: it stays, and nothing waits
    let (mut game, brannoc, amulet) = attuned_beside_an_amulet();
    walks_to(&mut game, brannoc, 32);
    pass_rounds(&mut game, 10000);
    walks_to(&mut game, brannoc, 3);
    pass_rounds(&mut game, 10000);
    assert!(attuned(&game, amulet), "near again, so the clock stopped");
    assert!(
        game.world()
            .time
            .queue
            .iter()
            .all(|s| s.event != "attunement_far_ends")
    );

    // Within 100 feet all along
    let (mut game, brannoc, amulet) = attuned_beside_an_amulet();
    walks_to(&mut game, brannoc, 20);
    pass_rounds(&mut game, 20000);
    assert!(attuned(&game, amulet));

    // Attuned to another before the day is over: Brannoc's clock is not theirs
    let (mut game, brannoc, amulet) = attuned_beside_an_amulet();
    walks_to(&mut game, brannoc, 32);
    pass_rounds(&mut game, 10000);
    let wren = id(&game, "wren");
    let set = Edit::Set {
        entity: amulet,
        attribute: "ATTUNED_TO".into(),
        value: Value::Entity(wren),
    };
    accepted(game.edit(set, None).unwrap());
    pass_rounds(&mut game, 5000);
    assert!(
        attuned(&game, amulet),
        "Brannoc's day ended, but the item is Wren's now"
    );
}

/// The queue holds the day an item is far for.
fn far_clock_runs(game: &Game<MemoryStorage>) -> bool {
    game.world()
        .time
        .queue
        .iter()
        .any(|s| s.event == "attunement_far_ends")
}

/// Ending Attunement: "if the item has been more than 100 feet away for at
/// least 24 hours". An item the GM moves to another map is far, as `in_range`
/// is false across maps. A GM's edit sets nothing off (see An edit sets
/// nothing off in docs/engine/gm.md), so the day is counted from the round
/// which passes after it, as every round reads the item as it is, and a GM who
/// brings it back before the day is over stops the count the same way.
#[test]
fn an_item_the_gm_moves_to_another_map_is_far_and_attunement_ends_in_a_day() {
    let (mut game, _brannoc, amulet) = attuned_beside_an_amulet();
    assert!(attuned(&game, amulet));
    let crypt = id(&game, "crypt");
    let moved = Edit::Move {
        entity: amulet,
        to: crypt,
        holder: None,
    };
    accepted(game.edit(moved, None).unwrap());
    assert!(!far_clock_runs(&game), "an edit sets nothing off");
    pass_rounds(&mut game, 1);
    assert!(far_clock_runs(&game), "counted from the next round");
    pass_rounds(&mut game, 14399);
    assert!(attuned(&game, amulet), "not yet 24 hours");
    pass_rounds(&mut game, 1);
    assert!(!attuned(&game, amulet), "24 hours");
    assert_eq!(game.attribute(amulet, "ATTUNED_TO").unwrap(), Value::Null);

    // The GM brings it back before the day is over: it stays, and the next
    // time it goes far, the day is counted again from the start
    let (mut game, _brannoc, amulet) = attuned_beside_an_amulet();
    let moved = Edit::Move {
        entity: amulet,
        to: id(&game, "crypt"),
        holder: None,
    };
    accepted(game.edit(moved, None).unwrap());
    pass_rounds(&mut game, 10000);
    let back = Edit::Move {
        entity: amulet,
        to: id(&game, "field"),
        holder: None,
    };
    accepted(game.edit(back, None).unwrap());
    on_the_field(&mut game, amulet, 2);
    pass_rounds(&mut game, 1);
    assert!(!far_clock_runs(&game), "near again, so the clock stopped");
    pass_rounds(&mut game, 10000);
    assert!(attuned(&game, amulet));
    let away = Edit::Move {
        entity: amulet,
        to: id(&game, "crypt"),
        holder: None,
    };
    accepted(game.edit(away, None).unwrap());
    pass_rounds(&mut game, 1 + 10000);
    assert!(attuned(&game, amulet), "a new day, not the one before");
    pass_rounds(&mut game, 4400);
    assert!(!attuned(&game, amulet));
}

/// How many days far are being counted, one for each item.
fn far_clocks(game: &Game<MemoryStorage>) -> usize {
    game.world()
        .time
        .queue
        .iter()
        .filter(|s| s.event == "attunement_far_ends")
        .count()
}

/// Each attuned item counts its own day. Brannoc is attuned to the amulet and
/// to a headband he wears; the GM takes both to another map, and gives the
/// headband back into his pack part-way through the day. The headband's count
/// stops and it stays his; the amulet's goes on, and ends at its own day.
#[test]
fn two_items_count_their_own_days_and_one_given_back_stays_attuned() {
    let (mut game, brannoc, amulet) = attuned_beside_an_amulet();
    let made = Edit::Create {
        description: None,
        key: Some("headband_of_intellect".into()),
        name: "headband_of_intellect".into(),
        entity_type: None,
        definition: Some("headband_of_intellect".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let headband = id(&game, "headband_of_intellect");
    let given = offer(&game, brannoc, "put_on", "Put on headband_of_intellect");
    accepted(take(&mut game, brannoc, "put_on", given));
    let given = offer(&game, brannoc, "attune", "Attune to headband_of_intellect");
    accepted(take(&mut game, brannoc, "attune", given));
    assert!(attuned(&game, amulet) && attuned(&game, headband));

    let crypt = id(&game, "crypt");
    for item in [amulet, headband] {
        let moved = Edit::Move {
            entity: item,
            to: crypt,
            holder: None,
        };
        accepted(game.edit(moved, None).unwrap());
    }
    pass_rounds(&mut game, 1);
    assert_eq!(far_clocks(&game), 2, "a day for each");
    pass_rounds(&mut game, 5000);

    // The GM gives the headband back, into Brannoc's pack
    let back = Edit::Move {
        entity: headband,
        to: brannoc,
        holder: Some("pack".into()),
    };
    accepted(game.edit(back, None).unwrap());
    pass_rounds(&mut game, 1);
    assert_eq!(
        far_clocks(&game),
        1,
        "the headband's day stopped, the amulet's not"
    );
    assert_eq!(game.attribute(headband, "FAR_CLOCK").unwrap(), Value::Null);
    assert_eq!(
        game.attribute(amulet, "FAR_CLOCK").unwrap(),
        Value::Entity(brannoc)
    );

    // The amulet's day ends as it would alone, 24 hours from the round after
    // it went; the headband, given back, stays
    pass_rounds(&mut game, 9398);
    assert!(attuned(&game, amulet), "not yet the amulet's 24 hours");
    pass_rounds(&mut game, 1);
    assert!(!attuned(&game, amulet), "the amulet's 24 hours");
    assert!(attuned(&game, headband), "given back before its day ended");
    assert_eq!(
        game.attribute(headband, "ATTUNED_TO").unwrap(),
        Value::Entity(brannoc)
    );
    pass_rounds(&mut game, 20000);
    assert!(attuned(&game, headband));
    assert_eq!(far_clocks(&game), 0);
}

/// The GM moving the creature, as a party is moved to another map, leaves its
/// item far as well.
#[test]
fn a_creature_the_gm_moves_to_another_map_leaves_its_item_far() {
    let (mut game, brannoc, amulet) = attuned_beside_an_amulet();
    let moved = Edit::Move {
        entity: brannoc,
        to: id(&game, "crypt"),
        holder: None,
    };
    accepted(game.edit(moved, None).unwrap());
    pass_rounds(&mut game, 1);
    assert!(far_clock_runs(&game));
    pass_rounds(&mut game, 14400);
    assert!(!attuned(&game, amulet), "24 hours");
}

/// An item the GM or a scenario made attuned by hand names no creature: it is
/// "its holder's" (see ATTUNED_TO in items.charmrpg), whoever holds it, so
/// there is no creature for the 24 hours far from it to count against. It
/// stays attuned, with no clock, until the GM ends it.
#[test]
fn an_item_made_attuned_by_hand_names_no_creature_and_keeps_no_clock() {
    let defs = crypt_defs_with(FIELD, ("crypt", "crypt"), "field_hand");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    automatic(&mut game);
    let brannoc = id(&game, "brannoc");
    let made = Edit::Create {
        description: None,
        key: Some("amulet_of_health".into()),
        name: "amulet_of_health".into(),
        entity_type: None,
        definition: Some("amulet_of_health".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let amulet = id(&game, "amulet_of_health");
    let set = Edit::Set {
        entity: amulet,
        attribute: "ATTUNED".into(),
        value: Value::Bool(true),
    };
    accepted(game.edit(set, None).unwrap());
    let field = id(&game, "field");
    for who in [amulet, brannoc] {
        let moved = Edit::Move {
            entity: who,
            to: field,
            holder: None,
        };
        accepted(game.edit(moved, None).unwrap());
    }
    on_the_field(&mut game, amulet, 2);
    on_the_field(&mut game, brannoc, 0);
    walks_to(&mut game, brannoc, 32);
    pass_rounds(&mut game, 20000);
    assert!(!far_clock_runs(&game));
    assert!(attuned(&game, amulet), "the GM's to end");
    assert_eq!(game.attribute(amulet, "ATTUNED_TO").unwrap(), Value::Null);
}
