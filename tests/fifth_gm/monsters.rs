//! What monsters do: traits, riders, grips and curses.

use super::*;

/// A brown bear's Multiattack, from monsters.csv, on its turn: the action
/// gives two attacks, Bite and Claw, each with the stat block's +5, and
/// then it has none left.
#[test]
fn a_bear_makes_two_attacks_by_multiattack() {
    let mut game = crypt(1);
    let bear = bring(&mut game, "brown_bear", 3, 4);
    let brannoc = id(&game, "brannoc");
    // The GM plays the bear's turn
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    accepted(game.set_encounter(true, Some(vec![brannoc, bear])).unwrap());
    if !game.turn_of().contains(&bear) {
        accepted(game.end_turn(Some(brannoc), Answerer::Player).unwrap());
    }
    // Without Multiattack, one attack takes the action
    assert!(labels(&game, bear, "brown_bear_bite").contains(&"Bite Brannoc (+5)".to_string()));
    let multi = offer(
        &game,
        bear,
        "brown_bear_multiattack_1",
        "Multiattack (Bite, Claw)",
    );
    accepted(take(&mut game, bear, "brown_bear_multiattack_1", multi));
    assert_eq!(number(&game, bear, "ATTACKS_LEFT"), 2);
    let bite = offer(
        &game,
        bear,
        "brown_bear_bite",
        "Bite Brannoc (+5, 2 attacks left)",
    );
    accepted(take(&mut game, bear, "brown_bear_bite", bite));
    let claw = offer(
        &game,
        bear,
        "brown_bear_claw",
        "Claw Brannoc (+5, 1 attack left)",
    );
    accepted(take(&mut game, bear, "brown_bear_claw", claw));
    assert_eq!(number(&game, bear, "ATTACKS_LEFT"), 0);
    let attacks = game
        .timeline().unwrap()
        .iter()
        .filter(|e| matches!(&e.kind, EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "attack")))
        .count();
    assert_eq!(attacks, 2);
    // No action and no attacks left
    let again = offer(&game, bear, "brown_bear_bite", "Bite Brannoc");
    assert!(!matches!(
        take(&mut game, bear, "brown_bear_bite", again),
        Outcome::Accepted { .. }
    ));
}

/// A red dragon wyrmling's Fire Breath, from monster_area_recharges.csv: a
/// 15-foot cone, each creature in it saving with Dexterity against 13, and
/// once breathed, it is not offered again until it recharges.
#[test]
fn a_wyrmling_breathes_fire_in_a_cone() {
    let mut game = crypt(1);
    let wyrmling = bring(&mut game, "red_dragon_wyrmling", 3, 4);
    let mut given = offer(
        &game,
        wyrmling,
        "red_dragon_wyrmling_fire_breath",
        "Fire Breath (DC 13 DEX)",
    );
    given.insert(
        "area".to_string(),
        Input::Area {
            area: Point::whole(1, 4).unwrap(),
            shape: None,
            version: None,
        },
    );
    accepted(take(
        &mut game,
        wyrmling,
        "red_dragon_wyrmling_fire_breath",
        given,
    ));
    assert!(!saves_with(&game, "dex_save").is_empty(), "nobody saved");
    let burnt = ["brannoc", "tamsin"]
        .iter()
        .any(|k| number(&game, id(&game, k), "HP") < number(&game, id(&game, k), "HP_MAX"));
    assert!(burnt, "nobody was burnt");
    let spent = game
        .actions_for(wyrmling)
        .into_iter()
        .find(|o| o.action == "red_dragon_wyrmling_fire_breath")
        .and_then(|o| o.unavailable);
    assert_eq!(spent.as_deref(), Some("Fire Breath has no uses left"));
}

/// The environment and the GM's dangers (environment.charmrpg, hazards.charmrpg): a
/// 30-foot fall deals 3d6 and leaves Brannoc prone; half cover adds 2 to his
/// AC; Serpent Venom, a row of poisons.csv, is a DC 11 Constitution save;
/// and crafting spends half an item's price.
#[test]
fn falls_cover_poisons_and_crafting() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let hp = number(&game, brannoc, "HP");
    let fall = BTreeMap::from([("feet".to_string(), Value::whole(30))]);
    accepted(game.run_command("fall", &[brannoc], fall).unwrap());
    assert!((3..=18).contains(&(hp - number(&game, brannoc, "HP"))));
    assert!(has(&game, brannoc, "prone"));

    let ac = number(&game, brannoc, "AC");
    let half = BTreeMap::from([("cover".to_string(), Value::String("half".into()))]);
    accepted(game.run_command("take_cover", &[brannoc], half).unwrap());
    assert_eq!(number(&game, brannoc, "AC"), ac + 2);
    let none = BTreeMap::from([("cover".to_string(), Value::String("none".into()))]);
    accepted(game.run_command("take_cover", &[brannoc], none).unwrap());
    assert_eq!(number(&game, brannoc, "AC"), ac);

    accepted(
        game.run_command("serpent_venom", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(saves_with(&game, "vs_poisoned").len(), 1);

    let gold = Edit::Set {
        entity: brannoc,
        attribute: "GOLD".into(),
        value: Value::whole(40),
    };
    game.edit(gold, None).unwrap();
    let crossbow = BTreeMap::from([
        ("item".to_string(), Value::String("a heavy crossbow".into())),
        ("price".to_string(), Value::whole(50)),
    ]);
    accepted(game.run_command("craft", &[brannoc], crossbow).unwrap());
    assert_eq!(number(&game, brannoc, "GOLD"), 15);
}

/// Monsters' traits (monster_traits.charmrpg): Magic Resistance, advantage on a
/// save against Shatter; Pack Tactics, advantage beside an ally; Flyby, no
/// opportunity attack, where a kobold leaving draws one.
#[test]
fn magic_resistance_pack_tactics_and_flyby() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    let devil = bring(&mut game, "bearded_devil", 7, 4);
    swap_prepared(&mut game, ilse, "Burning Hands", "Shatter");
    let mut given = offer(&game, ilse, "cast_shatter", "Shatter");
    given.insert(
        "area".to_string(),
        Input::Area {
            area: Point::whole(7, 4).unwrap(),
            shape: None,
            version: None,
        },
    );
    accepted(take(&mut game, ilse, "cast_shatter", given));
    let devil_save = game.timeline().unwrap().iter().find_map(|e| match &e.kind {
        EntryKind::Roll { record, .. }
            if e.target == Some(devil) && record.tags.iter().any(|t| t == "vs_spell") =>
        {
            Some(record.flags.get("advantage").copied().unwrap_or(0) > 0)
        }
        _ => None,
    });
    assert_eq!(devil_save, Some(true));

    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 6, 3);
    let kobold = bring(&mut game, "kobold_warrior", 6, 2);
    let given = game
        .actions_for(kobold)
        .into_iter()
        .find(|o| {
            o.action.starts_with("kobold_warrior_")
                && o.inputs.get("target") == Some(&Input::Entity(brannoc))
        })
        .unwrap();
    accepted(
        game.submit_as(Some(kobold), &given.action, &given.inputs, Answerer::Gm)
            .unwrap(),
    );
    assert_eq!(saves_with(&game, "attack").last(), Some(&true));

    // Leaving Brannoc's reach: the kobold draws an opportunity attack, the
    // owl, with Flyby, does not
    let leave = |game: &mut Game<MemoryStorage>, who: EntityId| {
        let route = Input::Path {
            path: vec![Point::whole(6, 1).unwrap(), Point::whole(6, 0).unwrap()],
            version: None,
        };
        let given = Inputs::from([("route".to_string(), route)]);
        game.submit_as(Some(who), "walk", &given, Answerer::Gm)
            .unwrap();
        let asked = game.prompt().is_some();
        if asked {
            game.answer(false, Answerer::Player).unwrap();
        }
        asked
    };
    assert!(leave(&mut game, kobold));
    let owl = bring(&mut game, "giant_owl", 6, 2);
    assert!(!leave(&mut game, owl));
}

/// Regeneration: a troll's hit points come back, 15, as its turn starts.
#[test]
fn a_troll_regenerates_as_its_turn_starts() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let troll = bring(&mut game, "troll", 12, 8);
    set_level(&mut game, troll, "HP", 50);
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    accepted(
        game.set_encounter(true, Some(vec![brannoc, troll]))
            .unwrap(),
    );
    for _ in 0..2 {
        if game.turn_of().contains(&troll) {
            break;
        }
        let ender = game.turn_of()[0];
        let by = if ender == troll {
            Answerer::Gm
        } else {
            Answerer::Player
        };
        accepted(game.end_turn(Some(ender), by).unwrap());
    }
    assert!(game.turn_of().contains(&troll));
    assert_eq!(number(&game, troll, "HP"), 65);
}

/// A fight between Brannoc and a troll, or its like, on Brannoc's turn.
fn against_a_troll(which: &str) -> (Game<MemoryStorage>, EntityId, EntityId) {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 11, 8);
    let troll = bring(&mut game, which, 12, 8);
    accepted(
        game.set_encounter(true, Some(vec![brannoc, troll]))
            .unwrap(),
    );
    accepted(game.turn_now(brannoc).unwrap());
    (game, brannoc, troll)
}

/// Harm of one kind, by the GM: more than the troll has, if `dice` is so.
fn harm(game: &mut Game<MemoryStorage>, who: EntityId, dice: &str, kind: &str) {
    let blow = BTreeMap::from([
        ("dice".to_string(), Value::String(dice.into())),
        ("kind".to_string(), Value::String(kind.into())),
    ]);
    accepted(game.run_command("deal_damage", &[who], blow).unwrap());
}

/// Ends the turn, by the GM.
fn next_turn(game: &mut Game<MemoryStorage>) {
    let ender = game.turn_of()[0];
    accepted(game.end_turn(Some(ender), Answerer::Gm).unwrap());
}

/// Regeneration (SRD 5.2.1, Troll): "The troll dies only if it starts its turn
/// with 0 Hit Points and doesn't regenerate." One a sword drops is down, can
/// still be struck, and has 15 Hit Points as its turn starts; a Troll Limb,
/// 5. A blow of more than its maximum past 0 does not kill it either.
#[test]
fn a_troll_a_sword_drops_rises_again() {
    for (which, dice, back) in [
        ("troll", "94", 15),
        ("troll", "300", 15),
        ("troll_limb", "14", 5),
    ] {
        let (mut game, brannoc, troll) = against_a_troll(which);
        harm(&mut game, troll, dice, "slashing");
        assert_eq!(number(&game, troll, "HP"), 0, "{which}");
        assert!(!has(&game, troll, "dead"), "{which} by {dice}");
        assert!(has(&game, troll, "unconscious"), "{which}");
        assert!(!labels(&game, brannoc, "attack").is_empty(), "{which}");
        next_turn(&mut game);
        assert!(game.turn_of().contains(&troll));
        assert_eq!(number(&game, troll, "HP"), back, "{which}");
        assert!(!has(&game, troll, "unconscious"), "{which}");
        assert!(has(&game, troll, "prone"), "{which}");
    }
}

/// "If the troll takes Acid or Fire damage, this trait doesn't function on the
/// troll's next turn": dropped by fire, or burned once it is down, it dies as
/// its turn starts, and not before.
#[test]
fn a_troll_which_is_burned_dies_as_its_turn_starts() {
    for blows in [
        &[("94", "fire")][..],
        &[("94", "slashing"), ("1", "acid")],
        &[("5", "fire"), ("94", "slashing")],
    ] {
        let (mut game, brannoc, troll) = against_a_troll("troll");
        for (dice, kind) in blows {
            harm(&mut game, troll, dice, kind);
        }
        assert!(!has(&game, troll, "dead"), "{blows:?}");
        next_turn(&mut game);
        assert_eq!(number(&game, troll, "HP"), 0, "{blows:?}");
        assert!(has(&game, troll, "dead"), "{blows:?}");
        assert!(labels(&game, brannoc, "attack").is_empty(), "{blows:?}");
        // The fight goes on from there
        accepted(game.end_turn(None, Answerer::Gm).unwrap());
        accepted(game.approve_time_sure().unwrap());
        assert!(game.turn_of().contains(&brannoc), "{blows:?}");
    }
}

/// Burned and still standing, a troll misses one turn's regeneration, and has
/// the next.
#[test]
fn fire_stops_a_trolls_regeneration_for_one_turn() {
    let (mut game, _, troll) = against_a_troll("troll");
    harm(&mut game, troll, "40", "fire");
    assert_eq!(number(&game, troll, "HP"), 54);
    next_turn(&mut game);
    assert_eq!(number(&game, troll, "HP"), 54);
    next_turn(&mut game);
    // The next round, which the GM lets begin
    accepted(game.approve_time_sure().unwrap());
    next_turn(&mut game);
    assert!(game.turn_of().contains(&troll));
    assert_eq!(number(&game, troll, "HP"), 69);
}

/// An oni regenerates "if it has at least 1 Hit Point": it dies at 0, and
/// fire does not stop it.
#[test]
fn an_oni_dies_at_nothing_and_fire_does_not_stop_it() {
    let (mut game, _, oni) = against_a_troll("oni");
    harm(&mut game, oni, "40", "fire");
    let hurt = number(&game, oni, "HP");
    next_turn(&mut game);
    assert_eq!(number(&game, oni, "HP"), hurt + 10);
    harm(&mut game, oni, "300", "slashing");
    assert!(has(&game, oni, "dead"));
}

/// A superior potion of healing heals 8d4 + 8. A magma mephit's Death Burst
/// asks Brannoc, beside it, for a Dexterity save as it dies. A salamander's
/// Fire Aura burns him at the end of its turn.
#[test]
fn potions_death_burst_and_fire_aura() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let potion = Edit::Create {
        description: None,
        key: Some("superior".into()),
        name: "Superior potion".into(),
        entity_type: None,
        definition: Some("potion_of_healing_superior".into()),
        location: None,
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(potion, None).unwrap();
    let it = id(&game, "superior");
    let into = Edit::Move {
        entity: it,
        to: brannoc,
        holder: Some("pack".into()),
    };
    game.edit(into, None).unwrap();
    set_level(&mut game, brannoc, "HP", 1);
    let given = offer(&game, brannoc, "drink_potion", "Use Superior potion");
    let given = Inputs::from([
        ("potion".to_string(), given["potion"].clone()),
        ("drinker".to_string(), Input::Entity(brannoc)),
    ]);
    accepted(take(&mut game, brannoc, "drink_potion", given));
    let healed = number(&game, brannoc, "HP") - 1;
    assert!(
        (16..=40).contains(&healed)
            || number(&game, brannoc, "HP") == number(&game, brannoc, "HP_MAX"),
        "{healed}"
    );

    let mut game = crypt(1);
    let mephit = bring(&mut game, "magma_mephit", 3, 4);
    let blow = BTreeMap::from([
        ("dice".to_string(), Value::String("10d10".into())),
        ("kind".to_string(), Value::String("force".into())),
    ]);
    accepted(game.run_command("deal_damage", &[mephit], blow).unwrap());
    assert!(has(&game, mephit, "dead"));
    // Brannoc, beside it; Tamsin is 10 feet away
    assert_eq!(saves_with(&game, "dex_save").len(), 1);

    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let salamander = bring(&mut game, "salamander", 3, 4);
    let hp = number(&game, brannoc, "HP");
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    accepted(
        game.set_encounter(true, Some(vec![brannoc, salamander]))
            .unwrap(),
    );
    for _ in 0..3 {
        let who = game.turn_of()[0];
        let by = if who == salamander {
            Answerer::Gm
        } else {
            Answerer::Player
        };
        accepted(game.end_turn(Some(who), by).unwrap());
        if number(&game, brannoc, "HP") < hp {
            return;
        }
    }
    panic!("the salamander's aura never burnt Brannoc");
}

/// Legendary Resistance (SRD 5.2.1): an aboleth, three a day, turns a
/// failed save into a success, by the rules as nobody plays it, three times
/// and then no more; a new day gives them back (see Changing a roll in
/// DSL.md).
#[test]
fn legendary_resistance_turns_three_failed_saves_a_day() {
    let mut game = crypt(1);
    let aboleth = bring(&mut game, "aboleth", 8, 8);
    assert_eq!(number(&game, aboleth, "LEGENDARY_RESISTANCE"), 3);
    let save = |game: &mut Game<MemoryStorage>| {
        let args = BTreeMap::from([
            ("ability".to_string(), Value::String("STR".into())),
            ("dc".to_string(), Value::whole(60)),
        ]);
        accepted(ask_and_answer(game, "save", aboleth, args));
        game.timeline()
            .unwrap()
            .iter()
            .rev()
            .find_map(|e| match &e.kind {
                charming_rpg_engine::timeline::EntryKind::Roll { record, .. } => record.succeeded,
                _ => None,
            })
            .unwrap()
    };
    // No save reaches DC 60, so each succeeds only by Legendary Resistance
    for _ in 0..3 {
        assert!(save(&mut game));
    }
    assert_eq!(number(&game, aboleth, "LEGENDARY_RESISTED"), 3);
    assert!(!save(&mut game));
    accepted(
        game.run_command("new_day", &[aboleth], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(number(&game, aboleth, "LEGENDARY_RESISTED"), 0);
    assert!(save(&mut game));
}

/// The `hurt` events since the Timeline had `before` entries.
fn hurts_since(game: &Game<MemoryStorage>, before: usize) -> usize {
    game.timeline().unwrap()[before..]
        .iter()
        .filter(|e| matches!(&e.kind, EntryKind::Event { event, .. } if event == "hurt"))
        .count()
}

/// One hit of two damage types is one hit (see A roll's parts in docs/dsl/rolls.md): an assassin's
/// shortsword, piercing and poison, is one roll of two parts, taken as one
/// `damaged` event and heard as one `hurt`.
#[test]
fn a_blade_of_two_damage_types_is_one_hit() {
    let (game, before) = monster_hits(
        "assassin",
        "assassin_shortsword",
        "Shortsword Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let taken = damage_taken(&game);
    assert_eq!(taken.len(), 1, "{taken:?}");
    assert!(
        taken[0].contains("roll_tag.piercing") && taken[0].contains("roll_tag.poison"),
        "{taken:?}"
    );
    assert_eq!(hurts_since(&game, before), 1);
    let brannoc = id(&game, "brannoc");
    let hp_max = number(&game, brannoc, "HP_MAX");
    assert_eq!(hp_max - number(&game, brannoc, "HP"), hit_total(&taken[0]));
}

/// A hit on a creature at 0 Hit Points fails a death save, and a critical
/// hit two (SRD 5.2.1), as the GM deals it.
#[test]
fn a_critical_hit_at_0_hit_points_fails_two_death_saves() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let down = Edit::Set {
        entity: wren,
        attribute: "HP".into(),
        value: Value::whole(0),
    };
    game.edit(down, None).unwrap();
    start(&mut game, wren, "unconscious");
    let blow = |critical: bool| {
        BTreeMap::from([
            ("dice".to_string(), Value::String("1d4".into())),
            ("kind".to_string(), Value::String("slashing".into())),
            ("critical".to_string(), Value::Bool(critical)),
        ])
    };
    accepted(
        game.run_command("deal_damage", &[wren], blow(false))
            .unwrap(),
    );
    assert_eq!(number(&game, wren, "DEATH_FAILURES"), 1);
    accepted(
        game.run_command("deal_damage", &[wren], blow(true))
            .unwrap(),
    );
    assert_eq!(number(&game, wren, "DEATH_FAILURES"), 3);
    assert!(has(&game, wren, "dead"));
}

/// Wren at 0 Hit Points, with two failed saves and a success, whom Tamsin
/// makes Stable by a DC 10 Medicine check, from the first seed which passes.
fn wren_made_stable() -> (Game<MemoryStorage>, EntityId) {
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let (wren, tamsin) = (id(&game, "wren"), id(&game, "tamsin"));
        stand(&mut game, tamsin, 3, 3);
        stand(&mut game, wren, 4, 3);
        set_level(&mut game, wren, "HP", 0);
        start(&mut game, wren, "unconscious");
        set_level(&mut game, wren, "DEATH_SUCCESSES", 1);
        set_level(&mut game, wren, "DEATH_FAILURES", 2);
        let tend = offer(&game, tamsin, "stabilise", "Stabilise Wren");
        accepted(take(&mut game, tamsin, "stabilise", tend));
        if game.event_log().iter().any(|l| l == "Wren is stable.") {
            return (game, wren);
        }
    }
    panic!("Tamsin never stabilised her");
}

/// Stable (SRD 5.2.1, Stabilizing a Character): "The number of both is reset to
/// zero when you ... become Stable", and "If the creature takes damage, it
/// stops being Stable and starts making Death Saving Throws again". Wren, with
/// two failures, is made Stable, is hurt, and has one failure and a save to
/// make.
#[test]
fn damage_ends_being_stable_and_the_death_saves_start_again() {
    let (mut game, wren) = wren_made_stable();
    let goblin = id(&game, "goblin_1");
    let counts = |game: &Game<MemoryStorage>| {
        ["DEATH_SUCCESSES", "DEATH_FAILURES"].map(|a| number(game, wren, a))
    };
    assert!(has(&game, wren, "unconscious"));
    assert_eq!(counts(&game), [0, 0]);
    // No save on her turn while she is Stable
    until_turn_of(&mut game, wren, goblin);
    assert_eq!(counts(&game), [0, 0]);
    assert_eq!(number(&game, wren, "HP"), 0);
    let blow = BTreeMap::from([
        ("dice".to_string(), Value::String("1".into())),
        ("kind".to_string(), Value::String("slashing".into())),
    ]);
    accepted(game.run_command("deal_damage", &[wren], blow).unwrap());
    assert!(!has(&game, wren, "stable"));
    assert!(!has(&game, wren, "dead"));
    assert_eq!(counts(&game), [0, 1]);
    // On to the goblin's turn, and hers again
    for _ in 0..3 {
        match game.turn_of().first() {
            Some(whose) => accepted(game.end_turn(Some(*whose), Answerer::Gm).unwrap()),
            None => accepted(game.approve_time_sure().unwrap()),
        }
        if game.turn_of().contains(&wren) {
            break;
        }
    }
    assert!(game.turn_of().contains(&wren));
    assert!(
        counts(&game) != [0, 1] || number(&game, wren, "HP") > 0,
        "no death save"
    );
}

/// "When you regain any Hit Points", she is Stable no more.
#[test]
fn healing_ends_being_stable() {
    let (mut game, wren) = wren_made_stable();
    let four = BTreeMap::from([("dice".to_string(), Value::String("4".into()))]);
    accepted(game.run_command("heal", &[wren], four).unwrap());
    assert_eq!(number(&game, wren, "HP"), 4);
    assert!(!has(&game, wren, "stable"));
    assert!(!has(&game, wren, "unconscious"));
}

/// A character at 0 Hit Points cannot act, as every action is unavailable
/// for the one reason, but the rules still make their death save as their
/// turn starts: `acts` is for actions and reactions, not rules or turns
/// (see Who cannot act in docs/dsl/entity-types.md).
#[test]
fn one_at_0_hit_points_cannot_act_but_still_makes_a_death_save() {
    let mut game = crypt(1);
    let (wren, goblin) = (id(&game, "wren"), id(&game, "goblin_1"));
    let down = Edit::Set {
        entity: wren,
        attribute: "HP".into(),
        value: Value::whole(0),
    };
    game.edit(down, None).unwrap();
    start(&mut game, wren, "unconscious");
    let actions = game.actions_for(wren);
    assert!(!actions.is_empty());
    for o in &actions {
        assert_eq!(
            o.unavailable.as_deref(),
            Some("Wren cannot act now: Unconscious."),
            "{}",
            o.action
        );
    }
    until_turn_of(&mut game, wren, goblin);
    let saved = number(&game, wren, "DEATH_SUCCESSES") + number(&game, wren, "DEATH_FAILURES");
    assert!(saved > 0 || number(&game, wren, "HP") > 0, "no death save");
}

/// A death save is a saving throw (SRD 5.2.1), so what changes one counts:
/// with five levels of Exhaustion, 10 less, a 10 to 19 on the die fails, and
/// with Bless a 6 to 9 may succeed.
#[test]
fn a_death_save_counts_what_changes_a_save() {
    for (exhaustion, blessed) in [(5, false), (0, true)] {
        let turned = (1..=40).any(|seed| {
            let mut game = crypt(seed);
            let (wren, goblin) = (id(&game, "wren"), id(&game, "goblin_1"));
            for _ in 0..exhaustion {
                let none = BTreeMap::new();
                accepted(game.run_command("exhaust", &[wren], none).unwrap());
            }
            if blessed {
                start(&mut game, wren, "blessed");
            }
            set_level(&mut game, wren, "HP", 0);
            start(&mut game, wren, "unconscious");
            until_turn_of(&mut game, wren, goblin);
            let roll = last_roll(&game, "death_save");
            let natural: i64 = roll.natural.to_string().parse().unwrap();
            let total: i64 = roll.total.to_string().parse().unwrap();
            if !(2..20).contains(&natural) {
                return false;
            }
            let succeeded = i64::from(total >= 10);
            assert_eq!(number(&game, wren, "DEATH_SUCCESSES"), succeeded, "{seed}");
            assert_eq!(
                number(&game, wren, "DEATH_FAILURES"),
                1 - succeeded,
                "{seed}"
            );
            // One which the bare die would have had the other way
            (natural >= 10) != (total >= 10)
        });
        assert!(turned, "exhaustion {exhaustion}, blessed {blessed}");
    }
}

/// Undead Fortitude (SRD 5.2.1) does not stand up from a critical hit: a
/// paralyzed zombie, hit from beside it, falls with no save. Any other hit
/// gives it its save.
#[test]
fn undead_fortitude_falls_to_a_critical_hit() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let zombie = id(&game, "zombie");
        let low = Edit::Set {
            entity: zombie,
            attribute: "HP".into(),
            value: Value::whole(1),
        };
        game.edit(low, None).unwrap();
        start(&mut game, zombie, "paralyzed");
        stand(&mut game, brannoc, 13, 5);
        let given = offer(&game, brannoc, "attack", "Attack Zombie");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        accepted(take(&mut game, brannoc, "attack", given));
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        let Some(hit) = damage_taken(&game).pop() else {
            continue; // a miss
        };
        assert!(hit.contains("crit = true"), "{hit}");
        assert!(has(&game, zombie, "dead"));
        assert!(saves_with(&game, "con_save").is_empty());

        // A blow which is not critical gives it its save
        let mut game = crypt(seed);
        let blow = BTreeMap::from([
            ("dice".to_string(), Value::String("1d4".into())),
            ("kind".to_string(), Value::String("slashing".into())),
        ]);
        let low = Edit::Set {
            entity: zombie,
            attribute: "HP".into(),
            value: Value::whole(1),
        };
        game.edit(low, None).unwrap();
        accepted(game.run_command("deal_damage", &[zombie], blow).unwrap());
        assert_eq!(saves_with(&game, "con_save").len(), 1);
        return;
    }
    panic!("Brannoc never hit");
}

/// Why a status the GM tries to start is refused, if it is.
fn refused_start(game: &mut Game<MemoryStorage>, who: EntityId, status: &str) -> Option<String> {
    let edit = Edit::StartStatus {
        until: None,
        entity: who,
        status: status.into(),
        lasts: None,
        anyway: false,
        source: None,
    };
    match game.edit(edit, None).unwrap() {
        Outcome::Halted { reason } => Some(reason),
        _ => None,
    }
}

/// A creature's condition immunities, from its stat block, refuse those
/// conditions however they would start, and Petrified keeps Poisoned off
/// (see Immunity in docs/dsl/statuses.md).
#[test]
fn a_skeleton_cannot_be_poisoned_or_exhausted_nor_a_petrified_goblin_poisoned() {
    let mut game = crypt(1);
    let (skeleton, goblin) = (id(&game, "skeleton"), id(&game, "goblin_1"));
    let said = refused_start(&mut game, skeleton, "poisoned").unwrap();
    assert!(
        said.starts_with("Skeleton is immune to Poisoned."),
        "{said}"
    );
    assert!(!has(&game, skeleton, "poisoned"));
    // The GM's command to exhaust it says why first.
    let outcome = game
        .run_command("exhaust", &[skeleton], BTreeMap::new())
        .unwrap();
    assert!(matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
    assert!(!has(&game, skeleton, "exhaustion"));
    let skipped = game
        .timeline()
        .unwrap()
        .iter()
        .find(|e| matches!(e.kind, EntryKind::CommandSkipped { .. }))
        .map(|e| serde_json::to_string(&e.kind).unwrap())
        .unwrap();
    assert!(skipped.contains("is immune to exhaustion"), "{skipped}");

    start(&mut game, goblin, "petrified");
    let said = refused_start(&mut game, goblin, "poisoned").unwrap();
    assert!(
        said.contains("is Petrified, which keeps off Poisoned."),
        "{said}"
    );
    assert!(!has(&game, goblin, "poisoned"));
}

/// A monster's rider which SRD 5.2.1 states plainly is applied by the hit,
/// not left to the GM: an assassin's shortsword poisons until the start of
/// the assassin's next turn.
#[test]
fn a_hit_applies_its_riders_condition() {
    let (game, before) = monster_hits(
        "assassin",
        "assassin_shortsword",
        "Shortsword Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let brannoc = id(&game, "brannoc");
    assert!(has(&game, brannoc, "poisoned"));
    assert!(has(&game, brannoc, "rider_to_source_start"));
    let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
    assert!(
        !log.iter().any(|l| l.contains("The GM applies it")),
        "{log:?}"
    );
}

/// A crocodile's bite grapples a Medium target and restrains it until the
/// grapple ends, and escaping is against the bite's own DC 12.
#[test]
fn a_crocodiles_bite_grapples_and_restrains() {
    let (game, _) = monster_hits(
        "crocodile",
        "crocodile_bite",
        "Bite Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let brannoc = id(&game, "brannoc");
    assert!(has(&game, brannoc, "grappled"));
    assert!(has(&game, brannoc, "restrained"));
    assert_eq!(number(&game, id(&game, "crocodile"), "GRAPPLE_ESCAPE"), 12);
}

/// A grapple's range is its attack's reach (SRD 5.2.1, Grappling): a giant
/// octopus holds Brannoc from 10 feet away as rounds pass, and not from 15.
#[test]
fn a_grapple_reaches_as_far_as_the_attack_which_made_it() {
    let (mut game, _) = monster_hits(
        "giant_octopus",
        "giant_octopus_tentacles",
        "Tentacles Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let (brannoc, octopus) = (id(&game, "brannoc"), id(&game, "giant_octopus"));
    assert!(has(&game, brannoc, "grappled"));
    stand(&mut game, octopus, 10, 4);
    for (x, held) in [(8, true), (7, false)] {
        stand(&mut game, brannoc, x, 4);
        game.advance_time(1).unwrap();
        assert_eq!(has(&game, brannoc, "grappled"), held, "from {x}");
    }
}

/// Damage SRD 5.2.1 gives beside the hit's own is rolled with it, not left
/// in its words: a cultist's sickle's flat 1 Necrotic and a mimic's bite's
/// 1d8 Acid.
#[test]
fn a_hits_other_damage_is_rolled() {
    for (monster, action, label, kind) in [
        (
            "cultist",
            "cultist_ritual_sickle",
            "Ritual Sickle Brannoc",
            "roll_tag.necrotic",
        ),
        ("mimic", "mimic_bite", "Bite Brannoc", "roll_tag.acid"),
    ] {
        let (game, _) = monster_hits(monster, action, label, "brannoc", |_, _, _| {});
        let taken = damage_taken(&game);
        assert!(
            taken.iter().any(|t| t.contains(kind)),
            "{monster}: {taken:?}"
        );
    }
}

/// The dice of the damage roll of the last hit.
fn damage_dice(game: &Game<MemoryStorage>, before: usize) -> String {
    game.timeline().unwrap()[before..]
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. }
                if record.tags.iter().any(|t| t.ends_with("attack_damage")) =>
            {
                Some(record.notation.clone())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no damage roll"))
}

/// Damage SRD 5.2.1 gives on what the hit knows is rolled by the rules:
/// a goblin boss's extra 1d4 with Advantage (against one Prone), a swarm's
/// fewer dice once it is Bloodied, a blood hawk's more on a Bloodied
/// target, and a mimic's more on one it grapples.
#[test]
fn other_damage_counts_on_what_the_hit_knows() {
    let half = |game: &mut Game<MemoryStorage>, who: EntityId| {
        let max = number(game, who, "HP_MAX");
        let set = Edit::Set {
            entity: who,
            attribute: "HP".into(),
            value: Value::whole(max / 2),
        };
        accepted(game.edit(set, None).unwrap());
    };
    let dice = |monster: &str,
                action: &str,
                label: &str,
                ready: &dyn Fn(&mut Game<MemoryStorage>, EntityId, EntityId)| {
        let (game, before) = monster_hits(monster, action, label, "brannoc", ready);
        damage_dice(&game, before)
    };
    let plain = dice(
        "goblin_boss",
        "goblin_boss_scimitar",
        "Scimitar Brannoc",
        &|_, _, _| {},
    );
    assert!(!plain.contains("d4"), "{plain}");
    let prone = dice(
        "goblin_boss",
        "goblin_boss_scimitar",
        "Scimitar Brannoc",
        &|g, _, who| start(g, who, "prone"),
    );
    assert!(prone.contains("d4"), "{prone}");
    assert!(
        dice(
            "swarm_of_rats",
            "swarm_of_rats_bites",
            "Bites Brannoc",
            &|_, _, _| {}
        )
        .starts_with("2d4")
    );
    assert!(
        dice(
            "swarm_of_rats",
            "swarm_of_rats_bites",
            "Bites Brannoc",
            &|g, m, _| half(g, m)
        )
        .starts_with("1d4")
    );
    assert!(
        dice(
            "blood_hawk",
            "blood_hawk_beak",
            "Beak Brannoc",
            &|_, _, _| {}
        )
        .starts_with("1d4")
    );
    assert!(
        dice(
            "blood_hawk",
            "blood_hawk_beak",
            "Beak Brannoc",
            &|g, _, who| half(g, who)
        )
        .starts_with("1d8")
    );
    let grabbed = dice("mimic", "mimic_bite", "Bite Brannoc", &|g, mimic, who| {
        for _ in 0..40 {
            if has(g, who, "grappled") {
                return;
            }
            let given = offer(g, mimic, "mimic_pseudopod", "Pseudopod Brannoc");
            g.submit_as(Some(mimic), "mimic_pseudopod", &given, Answerer::Gm)
                .unwrap();
            while g.prompt().is_some() {
                accepted(g.answer(false, Answerer::Player).unwrap());
            }
            pass_time(g);
        }
        panic!("never grappled");
    });
    assert!(grabbed.starts_with("2d8"), "{grabbed}");
}

/// A hit's push or pull is the rules': a satyr's Hooves push a Medium
/// target 10 feet straight away, and a merrow's Harpoon pulls one 15 feet
/// straight towards it, or until beside it, neither left to the GM.
#[test]
fn a_hit_pushes_or_pulls_its_target() {
    let (game, before) = monster_hits(
        "satyr",
        "satyr_hooves",
        "Hooves Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let brannoc = id(&game, "brannoc");
    assert_eq!(game.world().position(brannoc), Point::whole(6, 3));
    let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
    assert!(
        !log.iter().any(|l| l.contains("The GM applies it")),
        "{log:?}"
    );
    let (game, _) = monster_hits(
        "merrow",
        "merrow_harpoon",
        "Harpoon Brannoc",
        "brannoc",
        |g, _, who| {
            stand(g, who, 7, 3);
        },
    );
    // The merrow is Large, from (3, 3) to (4, 4)
    assert_eq!(game.world().position(brannoc), Point::whole(5, 3));
}

/// A charge is the rules': a boar which runs 20 feet straight at Brannoc
/// before its Gore knocks Brannoc prone and deals an extra 1d6, and one which
/// stood still, or ran less than 20 feet, does neither. Row 2 is clear of
/// the crypt's goblin.
#[test]
fn a_boars_charge_knocks_prone_after_20_feet() {
    let run = |from: i64| {
        move |game: &mut Game<MemoryStorage>, boar: EntityId, brannoc: EntityId| {
            stand(game, brannoc, 8, 2);
            stand(game, boar, from, 2);
            let path = (from + 1..=7)
                .map(|x| Point::whole(x, 2).unwrap())
                .collect();
            let route = Input::Path {
                path,
                version: None,
            };
            let given = Inputs::from([("route".to_string(), route)]);
            accepted(
                game.submit_as(Some(boar), "walk", &given, Answerer::Gm)
                    .unwrap(),
            );
        }
    };
    let (game, before) = monster_hits("boar", "boar_gore", "Gore Brannoc", "brannoc", run(3));
    let brannoc = id(&game, "brannoc");
    assert!(has(&game, brannoc, "prone"));
    let dice = damage_dice(&game, before);
    assert_eq!(dice.matches("d6").count(), 2, "{dice}");
    let (game, before) = monster_hits("boar", "boar_gore", "Gore Brannoc", "brannoc", run(4));
    assert!(!has(&game, brannoc, "prone"));
    assert_eq!(damage_dice(&game, before).matches("d6").count(), 1);
    let (game, _) = monster_hits("boar", "boar_gore", "Gore Brannoc", "brannoc", |_, _, _| {});
    assert!(!has(&game, brannoc, "prone"));
}

/// A hit's short status is the rules': an ettin's Morningstar staggers its
/// target, a worg's Bite lays it open, and a pirate captain's Rapier
/// presses the captain's own next attack. An ice devil's Ice Spear freezes
/// its target, and the GM applies the rest, that it can move or act, not
/// both.
#[test]
fn a_hit_gives_its_short_status() {
    for (monster, action, label, status, on_target) in [
        (
            "ettin",
            "ettin_morningstar",
            "Morningstar Brannoc",
            "rider_sapped",
            true,
        ),
        ("worg", "worg_bite", "Bite Brannoc", "rider_marked", true),
        (
            "pirate_captain",
            "pirate_captain_rapier",
            "Rapier Brannoc",
            "rider_pressed",
            false,
        ),
        (
            "ice_devil",
            "ice_devil_ice_spear",
            "Ice Spear Brannoc",
            "rider_frozen",
            true,
        ),
    ] {
        let (game, before) = monster_hits(monster, action, label, "brannoc", |_, _, _| {});
        let who = if on_target {
            id(&game, "brannoc")
        } else {
            id(&game, monster)
        };
        assert!(has(&game, who, status), "{monster}");
        let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
        let rest = log.iter().any(|l| l.contains("The GM applies the rest."));
        assert_eq!(rest, monster == "ice_devil", "{log:?}");
        if monster == "ice_devil" {
            assert_eq!(number(&game, who, "BONUS_ACTIONS"), 0);
            assert_eq!(number(&game, who, "REACTIONS"), 0);
        }
        assert!(
            !log.iter().any(|l| l.contains("The GM applies it.")),
            "{log:?}"
        );
    }
}

/// Burning (SRD 5.2.1): a fire elemental's Burn sets Brannoc alight, he
/// takes 1d4 Fire as his turn starts, and rolling on the ground, Prone,
/// puts it out.
#[test]
fn a_fire_elementals_burn_sets_alight_and_rolling_puts_it_out() {
    let (game, _) = monster_hits(
        "fire_elemental",
        "fire_elemental_burn",
        "Burn Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    assert!(has(&game, id(&game, "brannoc"), "burning"));
    let mut game = crypt(1);
    let [brannoc, goblin] = ["brannoc", "goblin_1"].map(|k| id(&game, k));
    start(&mut game, brannoc, "burning");
    let before = game.timeline().unwrap().len();
    until_turn_of(&mut game, brannoc, goblin);
    let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
    assert!(
        log.iter().any(|l| l.starts_with("Brannoc burns: ")),
        "{log:?}"
    );
    let roll = offer(&game, brannoc, "put_out_fire", "Roll on the ground");
    accepted(take(&mut game, brannoc, "put_out_fire", roll));
    assert!(!has(&game, brannoc, "burning"));
    assert!(has(&game, brannoc, "prone"));
}

/// A stirge's Proboscis attaches it, so it makes no other Proboscis
/// attack, and drinks as its turn starts, until Brannoc pulls it off.
#[test]
fn a_stirge_attaches_drinks_and_is_pulled_off() {
    let (mut game, _) = monster_hits(
        "stirge",
        "stirge_proboscis",
        "Proboscis Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let [brannoc, stirge] = ["brannoc", "stirge"].map(|k| id(&game, k));
    assert!(has(&game, brannoc, "stirge_attached"));
    let again = game
        .actions_for(stirge)
        .into_iter()
        .find(|o| o.action == "stirge_proboscis")
        .unwrap();
    assert_eq!(
        again.unavailable.as_deref(),
        Some("stirge is already holding on to someone.")
    );
    let before = game.timeline().unwrap().len();
    until_turn_of(&mut game, stirge, brannoc);
    let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
    assert!(
        log.iter()
            .any(|l| l.starts_with("stirge drinks from Brannoc: ")),
        "{log:?}"
    );
    let pull = offer(&game, brannoc, "pull_off", "Pull stirge off Brannoc");
    game.submit_as(Some(brannoc), "pull_off", &pull, Answerer::Gm)
        .unwrap();
    assert!(!has(&game, brannoc, "stirge_attached"));
}

/// Can't regain Hit Points: a bearded devil's Beard stops healing with its
/// poison, and so does a pit fiend's Bite after a failed save, which also
/// poisons until it is thrown off.
#[test]
fn a_devils_poison_stops_healing() {
    let (mut game, _) = monster_hits(
        "bearded_devil",
        "bearded_devil_beard",
        "Beard Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let brannoc = id(&game, "brannoc");
    assert!(has(&game, brannoc, "unhealing"));
    assert!(!healed(&mut game, brannoc));
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let fiend = bring(&mut game, "pit_fiend", 3, 3);
        stand(&mut game, brannoc, 5, 3);
        let given = offer(&game, fiend, "pit_fiend_bite", "Bite Brannoc");
        game.submit_as(Some(fiend), "pit_fiend_bite", &given, Answerer::Gm)
            .unwrap();
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        if has(&game, brannoc, "fiendish_poison") {
            assert!(has(&game, brannoc, "poisoned"));
            assert!(!healed(&mut game, brannoc));
            return;
        }
    }
    panic!("the pit fiend's poison never took");
}

/// A bearded devil's Infernal Glaive leaves an infernal wound on a failed
/// save, which healing closes, and which a Medicine check can stanch.
#[test]
fn an_infernal_wound_bleeds_until_healed_or_stanched() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let devil = bring(&mut game, "bearded_devil", 3, 3);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 5, 3);
        let given = offer(
            &game,
            devil,
            "bearded_devil_infernal_glaive",
            "Infernal Glaive Brannoc",
        );
        game.submit_as(
            Some(devil),
            "bearded_devil_infernal_glaive",
            &given,
            Answerer::Gm,
        )
        .unwrap();
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        if has(&game, brannoc, "infernal_wound") {
            assert!(
                labels(&game, brannoc, "stanch_wound")
                    .iter()
                    .any(|l| l == "Stanch Brannoc's wound")
            );
            assert!(healed(&mut game, brannoc));
            assert!(!has(&game, brannoc, "infernal_wound"));
            return;
        }
    }
    panic!("the wound never took");
}

/// A cockatrice's Petrifying Bite restrains on a failed save; at the end
/// of Wren's next turn Wren saves again, and is freed or Petrified.
#[test]
fn a_cockatrices_bite_restrains_then_petrifies_or_frees() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=60 {
        let mut game = crypt(seed);
        let cockatrice = bring(&mut game, "cockatrice", 3, 3);
        let wren = id(&game, "wren");
        stand(&mut game, wren, 4, 3);
        let given = offer(
            &game,
            cockatrice,
            "cockatrice_petrifying_bite",
            "Petrifying Bite Wren",
        );
        game.submit_as(
            Some(cockatrice),
            "cockatrice_petrifying_bite",
            &given,
            Answerer::Gm,
        )
        .unwrap();
        if !has(&game, wren, "petrifying") {
            continue;
        }
        assert!(has(&game, wren, "restrained"));
        until_turn_of(&mut game, wren, cockatrice);
        accepted(game.end_turn(Some(wren), Answerer::Gm).unwrap());
        assert!(!has(&game, wren, "petrifying"));
        assert!(!has(&game, wren, "restrained"));
        seen.insert(has(&game, wren, "petrified"));
        if seen.len() == 2 {
            return;
        }
    }
    panic!("{seen:?}");
}

/// A homunculus's Bite poisons on a failed save until the end of its next
/// turn, and failed by 5 or more for a minute, Unconscious, until Wren
/// takes damage.
#[test]
fn a_homunculus_poisons_and_a_deep_failure_knocks_out() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=80 {
        let mut game = crypt(seed);
        let homunculus = bring(&mut game, "homunculus", 3, 3);
        let wren = id(&game, "wren");
        stand(&mut game, wren, 4, 3);
        start(&mut game, wren, "prone");
        let given = offer(&game, homunculus, "homunculus_bite", "Bite Wren");
        game.submit_as(Some(homunculus), "homunculus_bite", &given, Answerer::Gm)
            .unwrap();
        if has(&game, wren, "venom_brief") {
            assert!(has(&game, wren, "poisoned"));
            assert!(!has(&game, wren, "unconscious"));
            assert!(!has(&game, wren, "venom_deep"));
            seen.insert("brief");
        } else if has(&game, wren, "venom_deep") {
            assert!(has(&game, wren, "poisoned"));
            assert!(has(&game, wren, "unconscious"));
            assert!(!has(&game, wren, "venom_brief"));
            let one = BTreeMap::from([
                ("dice".to_string(), Value::String("1".into())),
                ("kind".to_string(), Value::String("bludgeoning".into())),
            ]);
            accepted(game.run_command("deal_damage", &[wren], one).unwrap());
            assert!(!has(&game, wren, "unconscious"));
            assert!(has(&game, wren, "poisoned"));
            seen.insert("deep");
        }
        if seen.len() == 2 {
            return;
        }
    }
    panic!("{seen:?}");
}

/// A gray ooze's Pseudopod wears Brannoc's armour down, 1 from the AC it
/// gives; armour worn down to AC 10 is gone; magic armour, with a bonus,
/// is not worn down; and with none on, the hit is only a hit.
#[test]
fn a_gray_ooze_wears_armour_down() {
    let (game, _) = monster_hits(
        "gray_ooze",
        "gray_ooze_pseudopod",
        "Pseudopod Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let brannoc = id(&game, "brannoc");
    let armour = match game.attribute(brannoc, "armour").unwrap() {
        Value::Entity(e) => e,
        other => panic!("{other:?}"),
    };
    assert_eq!(number(&game, armour, "WORN"), 1);
    let (game, _) = monster_hits(
        "gray_ooze",
        "gray_ooze_pseudopod",
        "Pseudopod Brannoc",
        "brannoc",
        |g, _, who| {
            let armour = match g.attribute(who, "armour").unwrap() {
                Value::Entity(e) => e,
                other => panic!("{other:?}"),
            };
            let base = number(g, armour, "BASE_AC");
            let worn = Edit::Set {
                entity: armour,
                attribute: "WORN".into(),
                value: Value::whole(base - 11),
            };
            accepted(g.edit(worn, None).unwrap());
        },
    );
    assert_eq!(game.attribute(brannoc, "armour").unwrap(), Value::Null);
    let magic = |g: &mut Game<MemoryStorage>, _: EntityId, who: EntityId| {
        let bonus = Edit::Set {
            entity: worn_armour(g, who),
            attribute: "BONUS".into(),
            value: Value::whole(1),
        };
        accepted(g.edit(bonus, None).unwrap());
    };
    let (game, _) = monster_hits(
        "gray_ooze",
        "gray_ooze_pseudopod",
        "Pseudopod Brannoc",
        "brannoc",
        magic,
    );
    assert_eq!(number(&game, worn_armour(&game, brannoc), "WORN"), 0);
    // With none on, the hit is a hit, and nothing more
    let (game, _) = monster_hits(
        "gray_ooze",
        "gray_ooze_pseudopod",
        "Pseudopod Brannoc",
        "brannoc",
        |g, _, who| {
            let off = Edit::Move {
                entity: worn_armour(g, who),
                to: id(g, "crypt"),
                holder: None,
            };
            accepted(g.edit(off, None).unwrap());
        },
    );
    assert_eq!(game.attribute(brannoc, "armour").unwrap(), Value::Null);
}

/// A black pudding's Dissolving Pseudopod wears Brannoc's armour down as a
/// gray ooze's does, and an ochre jelly's Pseudopod, acid and no more, does
/// not.
#[test]
fn a_black_pudding_wears_armour_down_and_an_ochre_jelly_does_not() {
    let (game, _) = monster_hits(
        "black_pudding",
        "black_pudding_dissolving_pseudopod",
        "Dissolving Pseudopod Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let brannoc = id(&game, "brannoc");
    assert_eq!(number(&game, worn_armour(&game, brannoc), "WORN"), 1);
    let (game, _) = monster_hits(
        "ochre_jelly",
        "ochre_jelly_pseudopod",
        "Pseudopod Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    assert_eq!(number(&game, worn_armour(&game, brannoc), "WORN"), 0);
}

/// What a creature wears as armour.
fn worn_armour(game: &Game<MemoryStorage>, who: EntityId) -> EntityId {
    match game.attribute(who, "armour").unwrap() {
        Value::Entity(e) => e,
        other => panic!("{other:?}"),
    }
}

/// A specter's Life Drain lowers Brannoc's Hit Point maximum by the damage
/// he takes, which a Long Rest gives back; a clay golem's Slam by its Acid
/// damage alone.
#[test]
fn life_drain_lowers_the_maximum_until_a_long_rest() {
    let full = |g: &mut Game<MemoryStorage>, _: EntityId, who: EntityId| {
        let max = number(g, who, "HP_MAX");
        set_level(g, who, "HP", max);
    };
    let (mut game, before) = monster_hits(
        "specter",
        "specter_life_drain",
        "Life Drain Brannoc",
        "brannoc",
        full,
    );
    let brannoc = id(&game, "brannoc");
    let max = number(&game, brannoc, "HP_MAX");
    let lost = number(&game, brannoc, "HP_LOST");
    assert_eq!(
        lost,
        max - number(&game, brannoc, "HP"),
        "{:?}",
        game.event_log_after(game.timeline().unwrap()[before].id - 1)
    );
    assert!(lost > 0);
    accepted(
        game.run_command("long_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert_eq!(number(&game, brannoc, "HP_LOST"), 0);
    assert_eq!(number(&game, brannoc, "HP"), max);
    let (game, _) = monster_hits(
        "clay_golem",
        "clay_golem_slam",
        "Slam Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let lost = number(&game, brannoc, "HP_LOST");
    let taken = max - number(&game, brannoc, "HP");
    assert!(lost > 0 && lost < taken, "{lost} of {taken}");
}

/// A creature dies if its Hit Point maximum reaches 0 (SRD 5.2.1): a
/// specter's Life Drain takes Brannoc's last.
#[test]
fn a_maximum_drained_to_0_is_death() {
    let (game, _) = monster_hits(
        "specter",
        "specter_life_drain",
        "Life Drain Brannoc",
        "brannoc",
        |g, _, who| {
            let max = number(g, who, "HP_MAX");
            set_level(g, who, "HP_LOST", max - 1);
        },
    );
    assert!(has(&game, id(&game, "brannoc"), "dead"));
}

/// A death dog's Bite, failed, poisons, keeps the lost maximum through a
/// Long Rest, and asks a save every 24 hours.
#[test]
fn a_death_dogs_sickness_asks_a_save_each_day() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let dog = bring(&mut game, "death_dog", 3, 3);
        let wren = id(&game, "wren");
        stand(&mut game, wren, 4, 3);
        start(&mut game, wren, "prone");
        let given = offer(&game, dog, "death_dog_bite", "Bite Wren");
        game.submit_as(Some(dog), "death_dog_bite", &given, Answerer::Gm)
            .unwrap();
        if !has(&game, wren, "death_dog_sickness") {
            continue;
        }
        assert!(has(&game, wren, "poisoned"));
        let lost = Edit::Set {
            entity: wren,
            attribute: "HP_LOST".into(),
            value: Value::whole(2),
        };
        accepted(game.edit(lost, None).unwrap());
        accepted(
            game.run_command("long_rest", &[wren], BTreeMap::new())
                .unwrap(),
        );
        pass_time(&mut game);
        assert_eq!(number(&game, wren, "HP_LOST"), 2);
        let before = game.timeline().unwrap().len();
        accepted(game.advance_time_sure(7200).unwrap());
        accepted(game.advance_time_sure(7200).unwrap());
        let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
        assert!(
            log.iter()
                .any(|l| l.contains("death dog's sickness") || l.contains("sickens")),
            "{log:?}"
        );
        return;
    }
    panic!("the sickness never took");
}

/// Dwarven Resilience (SRD 5.2.1): "You also have Advantage on saving throws
/// you make to avoid or end the Poisoned condition", which is what the save
/// against a venomous bite avoids: Tamsin, a dwarf, has it, and Brannoc, a
/// human, does not. A ghoul's Claw paralyzes, so neither has it there.
#[test]
fn a_dwarf_saves_against_a_venomous_bite_with_advantage() {
    for (monster, action, attack, dwarf) in [
        ("homunculus", "homunculus_bite", "Bite", "2d20kh1"),
        ("death_dog", "death_dog_bite", "Bite", "2d20kh1"),
        ("pit_fiend", "pit_fiend_bite", "Bite", "2d20kh1"),
        ("ghoul", "ghoul_claw", "Claw", "1d20"),
    ] {
        for (who, name, dice) in [("tamsin", "Tamsin", dwarf), ("brannoc", "Brannoc", "1d20")] {
            let (game, _) = monster_hits(
                monster,
                action,
                &format!("{attack} {name}"),
                who,
                |_, _, _| {},
            );
            let save = last_roll(&game, "con_save");
            assert_eq!(save.notation, dice, "{name} against a {monster}");
        }
    }
}

/// A rakshasa's Cursed Touch takes a rest's benefit away.
#[test]
fn a_rakshasas_curse_gives_no_rest() {
    let (mut game, _) = monster_hits(
        "rakshasa",
        "rakshasa_cursed_touch",
        "Cursed Touch Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let brannoc = id(&game, "brannoc");
    assert!(has(&game, brannoc, "rakshasa_curse"));
    let hp = number(&game, brannoc, "HP");
    accepted(
        game.run_command("long_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert_eq!(number(&game, brannoc, "HP"), hp);
    assert!(
        game.event_log()
            .iter()
            .any(|l| l.ends_with("The curse gives no rest."))
    );
}

/// A shadow's Draining Swipe takes 1d4 from Brannoc's Strength, and he
/// dies if it reaches 0.
#[test]
fn a_shadow_drains_strength_to_death() {
    let (game, _) = monster_hits(
        "shadow",
        "shadow_draining_swipe",
        "Draining Swipe Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let brannoc = id(&game, "brannoc");
    let lost = number(&game, brannoc, "STR_LOST");
    assert!((1..=4).contains(&lost), "{lost}");
    let (game, _) = monster_hits(
        "shadow",
        "shadow_draining_swipe",
        "Draining Swipe Brannoc",
        "brannoc",
        |g, _, who| {
            let strength = number(g, who, "STR");
            set_level(g, who, "STR_LOST", strength - 1);
        },
    );
    assert!(has(&game, brannoc, "dead"));
}

/// A werewolf's Bite curses a Humanoid who fails the save, who then, at 0
/// Hit Points, has 10 instead and becomes the GM's; one who saves is
/// spared that werewolf's curse for 24 hours.
#[test]
fn a_werewolfs_bite_curses_or_spares() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=60 {
        let mut game = crypt(seed);
        let wolf = bring(&mut game, "werewolf", 3, 3);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 4, 3);
        start(&mut game, brannoc, "prone");
        let given = offer(&game, wolf, "werewolf_bite", "Bite Brannoc");
        game.submit_as(Some(wolf), "werewolf_bite", &given, Answerer::Gm)
            .unwrap();
        if has(&game, brannoc, "lycanthropy") {
            let lots = BTreeMap::from([
                (
                    "dice".to_string(),
                    Value::String(format!("{}", number(&game, brannoc, "HP") + 1)),
                ),
                ("kind".to_string(), Value::String("bludgeoning".into())),
            ]);
            accepted(game.run_command("deal_damage", &[brannoc], lots).unwrap());
            assert_eq!(number(&game, brannoc, "HP"), 10);
            assert!(
                game.event_log()
                    .iter()
                    .any(|l| l.contains("the curse takes it"))
            );
            seen.insert("cursed");
        } else if has(&game, brannoc, "lycanthropy_warded") {
            let before = game.timeline().unwrap().len();
            let given = offer(&game, wolf, "werewolf_bite", "Bite Brannoc");
            game.submit_as(Some(wolf), "werewolf_bite", &given, Answerer::Gm)
                .unwrap();
            let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
            assert!(
                !log.iter()
                    .any(|l| l.starts_with("Brannoc resists") || l.starts_with("Brannoc fails")),
                "{log:?}"
            );
            assert!(!has(&game, brannoc, "lycanthropy"));
            seen.insert("spared");
        }
        if seen.len() == 2 {
            return;
        }
    }
    panic!("{seen:?}");
}

/// A phase spider's Bite which takes Brannoc to 0 Hit Points leaves him
/// Stable, and Poisoned and Paralyzed for an hour; one which does not, only
/// hurts.
#[test]
fn a_phase_spiders_venom_stills_at_0() {
    let (game, _) = monster_hits(
        "phase_spider",
        "phase_spider_bite",
        "Bite Brannoc",
        "brannoc",
        |g, _, who| {
            set_level(g, who, "HP", 1);
        },
    );
    let brannoc = id(&game, "brannoc");
    assert_eq!(number(&game, brannoc, "HP"), 0);
    for status in ["stable", "stilled", "poisoned", "paralyzed"] {
        assert!(has(&game, brannoc, status), "{status}");
    }
    assert!(!has(&game, brannoc, "dead"));
    let (game, _) = monster_hits(
        "phase_spider",
        "phase_spider_bite",
        "Bite Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    assert!(!has(&game, brannoc, "stilled"));
    assert!(!has(&game, brannoc, "stilling_venom"));
}

/// A cloaker's Attach blinds Brannoc, and the damage the cloaker takes is
/// halved and taken by Brannoc too, until the cloaker lets go.
#[test]
fn a_cloaker_attaches_and_shares_its_damage() {
    let (mut game, _) = monster_hits(
        "cloaker",
        "cloaker_attach",
        "Attach Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let [brannoc, cloaker] = ["brannoc", "cloaker"].map(|k| id(&game, k));
    assert!(has(&game, brannoc, "cloaker_attached"));
    assert!(has(&game, brannoc, "blinded"));
    assert!(has(&game, cloaker, "sheltering"));
    assert!(
        labels(&game, brannoc, "pull_off")
            .iter()
            .any(|l| l == "Pull cloaker off Brannoc")
    );
    let [cloaker_hp, brannoc_hp] = [cloaker, brannoc].map(|e| number(&game, e, "HP"));
    let ten = BTreeMap::from([
        ("dice".to_string(), Value::String("10".into())),
        ("kind".to_string(), Value::String("fire".into())),
    ]);
    accepted(game.run_command("deal_damage", &[cloaker], ten).unwrap());
    assert_eq!(number(&game, cloaker, "HP"), cloaker_hp - 5);
    assert_eq!(number(&game, brannoc, "HP"), brannoc_hp - 5);
    // Halved, and then by Resistance: 20, 10, 5
    resist(&mut game, cloaker, "cold");
    assert_eq!(hurt_by(&mut game, cloaker, "cold", 20), 5);
    let go = offer(&game, cloaker, "let_go", "Let go of Brannoc");
    game.submit_as(Some(cloaker), "let_go", &go, Answerer::Gm)
        .unwrap();
    assert!(!has(&game, brannoc, "cloaker_attached"));
    assert!(!has(&game, brannoc, "blinded"));
    assert!(!has(&game, cloaker, "sheltering"));
}

/// Order of Application (SRD 5.2.1): "adjustments such as bonuses,
/// penalties, or multipliers are applied first; Resistance is applied second;
/// and Vulnerability is applied third", with its example: 28 Fire damage, 5
/// taken off by an aura, on a creature with Resistance to all damage and
/// Vulnerability to Fire, is 23, then 11, then 22. Stone's Endurance takes the
/// 5 off here. Then each other adjustment, on a creature with Resistance.
#[test]
fn what_changes_damage_counts_before_resistance() {
    let mut game = crypt(1);
    let treant = bring(&mut game, "treant", 3, 3);
    start(&mut game, treant, "petrified");
    set_level(&mut game, treant, "ENDURE_BY", 5);
    assert_eq!(hurt_by(&mut game, treant, "fire", 28), 22);

    let cloaker = bring(&mut game, "cloaker", 6, 3);
    resist(&mut game, cloaker, "slashing");
    // Deflect Attacks: 15 - 5 = 10, then 5
    set_level(&mut game, cloaker, "DEFLECT_BY", 5);
    assert_eq!(hurt_by(&mut game, cloaker, "slashing", 15), 5);
    // Uncanny Dodge halves 21 to 10, then Resistance to 5
    start(&mut game, cloaker, "dodging_uncannily");
    assert_eq!(hurt_by(&mut game, cloaker, "slashing", 21), 5);
    // Resistance, the spell: 10 - 1d4, then half, rounded down
    let kind = Edit::Set {
        entity: cloaker,
        attribute: "RESISTANCE_KIND".into(),
        value: Value::String("slashing".into()),
    };
    accepted(game.edit(kind, None).unwrap());
    let lost = hurt_by(&mut game, cloaker, "slashing", 10);
    let eased: i64 = game
        .timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.notation == "1d4" => {
                Some(record.total.to_string().parse().unwrap())
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(lost, (10 - eased) / 2);
}

/// What is taken off a hit of two types comes off the one Brannoc has no
/// Resistance to first: the rules do not say which, and it is worth more to
/// him. A hell hound's Bite is Piercing, which he resists, and 1d6 Fire, all
/// of which goes before the rest of 7 comes off the Piercing.
#[test]
fn what_is_taken_off_a_hit_comes_off_what_is_not_resisted_first() {
    let (game, _) = monster_hits(
        "hell_hound",
        "hell_hound_bite",
        "Bite Brannoc",
        "brannoc",
        |g, _, who| {
            resist(g, who, "piercing");
            set_level(g, who, "ENDURE_BY", 7);
        },
    );
    let brannoc = id(&game, "brannoc");
    let bite = last_roll(&game, "damage");
    let of = |kind: &str| -> i64 {
        let parts = bite
            .parts
            .iter()
            .filter(|p| p.tags.iter().any(|t| t == kind));
        parts
            .map(|p| p.total.to_string().parse::<i64>().unwrap())
            .sum()
    };
    let (piercing, fire) = (of("piercing"), of("fire"));
    assert!(piercing > 0 && fire > 0, "{bite:?}");
    let off_piercing = 7 - fire;
    let taken = std::cmp::max(0, piercing - off_piercing) / 2;
    assert_eq!(
        number(&game, brannoc, "HP_MAX") - number(&game, brannoc, "HP"),
        taken,
        "{piercing} piercing, {fire} fire"
    );
}

/// Gives a creature Resistance to a damage type, as Protection from Energy
/// keeps it.
fn resist(game: &mut Game<MemoryStorage>, who: EntityId, kind: &str) {
    let set = Edit::Set {
        entity: who,
        attribute: "SPELL_RESIST".into(),
        value: Value::List(vec![Value::String(kind.into())]),
    };
    accepted(game.edit(set, None).unwrap());
}

/// A darkmantle's Crush with Advantage, on Brannoc Prone, attaches and
/// covers him, Blinded.
#[test]
fn a_darkmantle_attaches_and_covers_with_advantage() {
    let (game, _) = monster_hits(
        "darkmantle",
        "darkmantle_crush",
        "Crush Brannoc",
        "brannoc",
        |g, _, who| start(g, who, "prone"),
    );
    let brannoc = id(&game, "brannoc");
    for status in ["darkmantle_attached", "darkmantle_covering", "blinded"] {
        assert!(has(&game, brannoc, status), "{status}");
    }
}

/// Without Advantage on the attack roll, a darkmantle's Crush attaches and
/// does not cover (SRD 5.2.1): Brannoc standing is not Blinded.
#[test]
fn a_darkmantle_without_advantage_attaches_and_does_not_cover() {
    let (game, _) = monster_hits(
        "darkmantle",
        "darkmantle_crush",
        "Crush Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let brannoc = id(&game, "brannoc");
    assert!(has(&game, brannoc, "darkmantle_attached"));
    for status in ["darkmantle_covering", "blinded"] {
        assert!(!has(&game, brannoc, status), "{status}");
    }
}

/// An animated rug's Smother grapples a Medium target in place of damage,
/// Blinded and Restrained, and smothers it as its turns start.
#[test]
fn a_rug_smothers_in_place_of_damage() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let rug = bring(&mut game, "animated_rug_of_smothering", 3, 3);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 4, 3);
        start(&mut game, brannoc, "prone");
        let hp = number(&game, brannoc, "HP");
        let given = offer(
            &game,
            rug,
            "animated_rug_of_smothering_smother",
            "Smother Brannoc",
        );
        game.submit_as(
            Some(rug),
            "animated_rug_of_smothering_smother",
            &given,
            Answerer::Gm,
        )
        .unwrap();
        if !has(&game, brannoc, "rug_smothering") {
            continue;
        }
        for status in ["grappled", "restrained", "blinded"] {
            assert!(has(&game, brannoc, status), "{status}");
        }
        assert_eq!(number(&game, brannoc, "HP"), hp);
        let before = game.timeline().unwrap().len();
        until_turn_of(&mut game, brannoc, rug);
        let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
        assert!(
            log.iter().any(|l| l.contains("smothers Brannoc")),
            "{log:?}"
        );
        return;
    }
    panic!("the rug never smothered");
}

/// A half-dragon is a kind of its own: the GM chooses its Draconic Origin,
/// Fire to begin with, and its Claw's 2d6 is of that type, which it
/// resists, and its Dragon's Breath is played.
#[test]
fn a_half_dragons_claw_is_of_its_chosen_origin() {
    let (game, _) = monster_hits(
        "half_dragon",
        "half_dragon_claw",
        "Claw Brannoc",
        "brannoc",
        |g, dragon, _| {
            assert_eq!(
                g.attribute(dragon, "DRACONIC_ORIGIN").unwrap(),
                Value::String("fire".into())
            );
            let cold = Edit::Set {
                entity: dragon,
                attribute: "DRACONIC_ORIGIN".into(),
                value: Value::String("cold".into()),
            };
            accepted(g.edit(cold, None).unwrap());
        },
    );
    let taken = damage_taken(&game);
    assert!(
        taken.iter().any(|t| t.contains("roll_tag.cold")),
        "{taken:?}"
    );
    let dragon = id(&game, "half_dragon");
    match game.attribute(dragon, "RESIST").unwrap() {
        Value::List(r) => assert!(r.contains(&Value::String("cold".into())), "{r:?}"),
        other => panic!("{other:?}"),
    }
    assert!(
        labels(&game, dragon, "half_dragon_dragons_breath")
            .iter()
            .any(|l| l == "Dragon's Breath (DC 14 DEX)"),
        "{:?}",
        labels(&game, dragon, "half_dragon_dragons_breath")
    );
}

/// A mimic is a kind of its own: its Bite has Advantage on one its
/// Pseudopod grapples, and checks to escape that grapple have
/// Disadvantage.
#[test]
fn a_mimics_grip_helps_its_bite_and_hinders_escape() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let mimic = bring(&mut game, "mimic", 3, 3);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 4, 3);
        let given = offer(&game, mimic, "mimic_pseudopod", "Pseudopod Brannoc");
        game.submit_as(Some(mimic), "mimic_pseudopod", &given, Answerer::Gm)
            .unwrap();
        pass_time(&mut game);
        if !has(&game, brannoc, "grappled") {
            continue;
        }
        assert!(has(&game, brannoc, "mimic_adhered"));
        let bite = offer(&game, mimic, "mimic_bite", "Bite Brannoc");
        game.submit_as(Some(mimic), "mimic_bite", &bite, Answerer::Gm)
            .unwrap();
        pass_time(&mut game);
        assert_eq!(last_roll(&game, "attack").notation, "2d20kh1");
        let escape = offer(&game, brannoc, "escape_grapple", "Escape the grapple");
        accepted(take(&mut game, brannoc, "escape_grapple", escape));
        // Brannoc's own Advantage on Athletics may cancel it, as the rules have it
        let check = last_roll(&game, "check");
        assert_eq!(
            check.flags.get("disadvantage"),
            Some(&1),
            "{:?}",
            check.flags
        );
        return;
    }
    panic!("the mimic never grappled");
}

/// A rider SRD 5.2.1 states plainly is the hit's to apply: an otyugh's
/// bite poisons, and a swarm of crawling claws knocks a Medium target
/// prone, neither left to the GM.
#[test]
fn an_otyugh_poisons_and_crawling_claws_knock_prone() {
    for (monster, action, label, status) in [
        ("otyugh", "otyugh_bite", "Bite Brannoc", "poisoned"),
        (
            "swarm_of_crawling_claws",
            "swarm_of_crawling_claws_swarm_of_grasping_hands",
            "Swarm of Grasping Hands Brannoc",
            "prone",
        ),
    ] {
        let (game, before) = monster_hits(monster, action, label, "brannoc", |_, _, _| {});
        assert!(has(&game, id(&game, "brannoc"), status), "{monster}");
        let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
        assert!(
            !log.iter().any(|l| l.contains("The GM applies it")),
            "{log:?}"
        );
    }
}

/// A wererat shoots its Hand Crossbow, an attack of its own, not words in
/// its Scratch's rider.
#[test]
fn a_wererat_shoots_its_hand_crossbow() {
    let (game, before) = monster_hits(
        "wererat",
        "wererat_hand_crossbow",
        "Hand Crossbow Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let log = game.event_log_after(game.timeline().unwrap()[before].id - 1);
    assert!(
        log.iter().any(|l| l.contains("with Hand Crossbow")),
        "{log:?}"
    );
    assert!(
        damage_taken(&game)
            .iter()
            .any(|t| t.contains("roll_tag.piercing"))
    );
}

/// A ghoul's claw paralyses after a failed Constitution save of DC 10, and
/// never an elf; across seeds both a save and a failure are seen.
#[test]
fn a_ghouls_claw_paralyses_on_a_failed_save() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let ghoul = bring(&mut game, "ghoul", 3, 3);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 4, 3);
        let given = offer(&game, ghoul, "ghoul_claw", "Claw Brannoc");
        game.submit_as(Some(ghoul), "ghoul_claw", &given, Answerer::Gm)
            .unwrap();
        let log = game.event_log();
        let Some(said) = log
            .iter()
            .find(|l| l.starts_with("Brannoc resists") || l.starts_with("Brannoc fails"))
        else {
            continue;
        };
        let failed = said.starts_with("Brannoc fails");
        assert_eq!(has(&game, brannoc, "paralyzed"), failed, "{log:?}");
        assert_eq!(has(&game, brannoc, "rider_to_target_end"), failed);
        seen.insert(failed);
        if seen.len() == 2 {
            return;
        }
    }
    panic!("{seen:?}");
}

/// A monster whose turn the rules take says its attack as a character's
/// does: the total against the target's AC, then whether it hit.
#[test]
fn a_monsters_attack_by_the_rules_says_its_numbers() {
    let mut game = crypt(1);
    let [brannoc, goblin] = ["brannoc", "goblin_1"].map(|k| id(&game, k));
    stand(&mut game, goblin, 3, 4);
    let rules = Edit::RulesPlay {
        entity: goblin,
        on: true,
    };
    accepted(game.edit(rules, None).unwrap());
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    let said = |game: &Game<MemoryStorage>| {
        game.event_log()
            .into_iter()
            .find(|l| l.contains(" attacks Brannoc: "))
    };
    for _ in 0..4 {
        if said(&game).is_some() {
            break;
        }
        if game.time_request().is_some() {
            game.approve_time_sure().unwrap();
        } else {
            game.end_turn(None, Answerer::Gm).unwrap();
        }
    }
    let said = said(&game).unwrap_or_else(|| panic!("{:?}", game.event_log()));
    let ac = number(&game, brannoc, "AC");
    assert!(said.contains(&format!(" against AC {ac}. ")), "{said}");
    assert!(said.contains(" (d20 "), "{said}");
    assert!(
        said.ends_with("A hit.") || said.ends_with("A miss.") || said.ends_with("A critical hit!"),
        "{said}"
    );
}

/// A monster with no weapon in hand attacks with its own attacks when the
/// rules take its turn, in reach or on arriving (SRD 5.2.1, Monsters: a stat
/// block's Actions), where it once stood idle; one with a weapon (the
/// goblin, above) still uses it.
#[test]
fn a_monster_with_no_weapon_attacks_with_its_own_attacks_by_the_rules() {
    for (monster, apart, attack) in [
        ("ghoul", 1, "Bite"),
        ("giant_rat", 1, "Bite"),
        ("ghoul", 4, "Bite"),
    ] {
        let mut game = crypt(1);
        let brannoc = id(&game, "brannoc");
        let beast = bring(&mut game, monster, 3, 4);
        let hand = |game: &Game<MemoryStorage>| {
            game.world()
                .entities
                .into_iter()
                .filter(|e| {
                    e.location
                        .as_ref()
                        .is_some_and(|l| l.parent() == beast && l.holder() == Some("main_hand"))
                })
                .count()
        };
        assert_eq!(hand(&game), 0, "{monster} holds no weapon");
        stand(&mut game, brannoc, 3 + apart, 4);
        accepted(
            game.edit(
                Edit::RulesPlay {
                    entity: beast,
                    on: true,
                },
                None,
            )
            .unwrap(),
        );
        accepted(
            game.set_encounter(true, Some(vec![brannoc, beast]))
                .unwrap(),
        );
        let said = |game: &Game<MemoryStorage>| {
            game.event_log()
                .into_iter()
                .find(|l| l.contains(" attacks ") && l.contains(&format!(" with {attack}: ")))
        };
        for _ in 0..6 {
            if said(&game).is_some() {
                break;
            }
            if game.time_request().is_some() {
                game.approve_time_sure().unwrap();
            } else {
                game.end_turn(None, Answerer::Gm).unwrap();
            }
        }
        let said = said(&game).unwrap_or_else(|| panic!("{monster}: {:?}", game.event_log()));
        assert!(said.contains(" against AC "), "{said}");
        assert!(said.starts_with(monster), "{said}");
    }
}

/// Parry (SRD 5.2.1, Bandit Captain: "The captain is hit by a melee attack
/// roll while holding a weapon. Response: The captain adds 2 to its AC
/// against that attack, possibly causing it to miss."): a reaction the rules
/// take for a monster nobody plays, as for one the GM runs by hand. It
/// spends her reaction, adds 2 to her AC for that attack alone, and so
/// turns some hits into misses; she has one a round.
#[test]
fn a_bandit_captain_parries_the_melee_hit_on_her() {
    let (mut parried, mut turned) = (0, 0);
    for seed in 1..=60 {
        let mut game = crypt(seed);
        let (brannoc, captain) = (
            id(&game, "brannoc"),
            bring(&mut game, "bandit_captain", 7, 3),
        );
        stand(&mut game, brannoc, 6, 3);
        assert_eq!(number(&game, captain, "AC"), 15);
        let given = offer(&game, brannoc, "attack", "Attack bandit_captain");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        let before = damage_taken(&game).len();
        take(&mut game, brannoc, "attack", given);
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        let said = game.event_log();
        if !said.iter().any(|l| l.contains("Bandit Captain parries"))
            && !said.iter().any(|l| l.contains("bandit_captain parries"))
        {
            continue;
        }
        parried += 1;
        // Spent, and over: her AC is her own again
        assert_eq!(number(&game, captain, "REACTIONS"), 0);
        assert!(!has(&game, captain, "parrying"));
        assert_eq!(number(&game, captain, "AC"), 15);
        if damage_taken(&game).len() == before {
            turned += 1;
        }
    }
    assert!(parried > 0, "she never parried");
    assert!(turned > 0, "no parry turned a hit into a miss");
}

/// A mage's Protective Magic casts Shield (SRD 5.2.1, Mage: "casts
/// Counterspell or Shield in response to the spell's trigger"; Shield:
/// "+5 bonus to AC, including against the triggering attack"), a reaction
/// the rules take for a monster nobody plays. It spends her reaction and
/// one of the power's three uses, gives +5 AC, and turns some hits into
/// misses. A mage of AC 15 with it is hit as a creature of AC 20 is.
#[test]
fn a_mages_protective_magic_casts_shield_on_the_hit_against_it() {
    let (mut shielded, mut turned) = (0, 0);
    for seed in 1..=80 {
        let mut game = crypt(seed);
        let (brannoc, mage) = (id(&game, "brannoc"), bring(&mut game, "mage", 7, 3));
        stand(&mut game, brannoc, 6, 3);
        let ac = number(&game, mage, "AC");
        let given = offer(&game, brannoc, "attack", "Attack mage");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        let before = damage_taken(&game).len();
        take(&mut game, brannoc, "attack", given);
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        if !has(&game, mage, "shielded") {
            assert_eq!(number(&game, mage, "REACTIONS"), 1);
            continue;
        }
        shielded += 1;
        assert_eq!(number(&game, mage, "AC"), ac + 5);
        assert_eq!(number(&game, mage, "REACTIONS"), 0);
        let left = game
            .abilities_of(mage, Viewer::gm(None))
            .into_iter()
            .find(|a| a.name == "Protective Magic")
            .and_then(|a| a.uses_left);
        assert_eq!(left, Some(2), "one of three uses is spent");
        if damage_taken(&game).len() == before {
            turned += 1;
        }
    }
    assert!(shielded > 0, "she never cast Shield");
    assert!(turned > 0, "no Shield turned a hit into a miss");
}

/// Undead Fortitude (SRD 5.2.1): a zombie dropped to 0 by a blow which is
/// not Radiant or critical makes a Constitution save, DC 5 plus the damage.
/// On a success it stays at 1 hit point and is not dead; on a failure, or
/// whatever the save, against Radiant damage, it dies.
#[test]
fn undead_fortitude_keeps_a_zombie_at_one_hit_point_or_lets_it_fall() {
    let blow = |dice: &str, kind: &str| {
        BTreeMap::from([
            ("dice".to_string(), Value::String(dice.into())),
            ("kind".to_string(), Value::String(kind.into())),
        ])
    };
    let hurt = |seed: u64, dice: &str, kind: &str| {
        let mut game = crypt(seed);
        let zombie = id(&game, "zombie");
        let low = Edit::Set {
            entity: zombie,
            attribute: "HP".into(),
            value: Value::whole(1),
        };
        game.edit(low, None).unwrap();
        accepted(
            game.run_command("deal_damage", &[zombie], blow(dice, kind))
                .unwrap(),
        );
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        let log = game.event_log();
        (
            number(&game, zombie, "HP"),
            has(&game, zombie, "dead"),
            saves_with(&game, "con_save"),
            log,
        )
    };
    let (mut stood, mut fell) = (false, false);
    for seed in 1..=40 {
        // A blow of 1 or 2: DC 6 or 7, which most rolls on the d20 meet
        let (hp, dead, saves, log) = hurt(seed, "1d2", "slashing");
        assert_eq!(saves.len(), 1, "seed {seed}");
        if dead {
            fell = true;
        } else {
            assert_eq!(hp, 1, "seed {seed} {log:?}");
            assert!(!log.iter().any(|l| l.contains("dies")), "{log:?}");
            stood = true;
        }
        // Radiant damage allows no save
        let (_, dead, saves, _) = hurt(seed, "1d2", "radiant");
        assert!(saves.is_empty(), "seed {seed}");
        assert!(dead, "seed {seed}");
    }
    assert!(stood && fell, "stood {stood}, fell {fell}");
}

/// Undead Fortitude (SRD 5.2.1) is the ogre zombie's too: dropped to 0 by a
/// blow which is not Radiant or critical, it makes a Constitution save, DC 5
/// plus the damage. On a success it stays at 1 hit point and is not dead; on
/// a failure, or whatever the save, against Radiant damage, it dies.
#[test]
fn undead_fortitude_keeps_an_ogre_zombie_at_one_hit_point_or_lets_it_fall() {
    let hurt = |seed: u64, dice: &str, kind: &str| {
        let mut game = crypt(seed);
        let ogre = bring(&mut game, "ogre_zombie", 14, 5);
        let low = Edit::Set {
            entity: ogre,
            attribute: "HP".into(),
            value: Value::whole(1),
        };
        game.edit(low, None).unwrap();
        let blow = BTreeMap::from([
            ("dice".to_string(), Value::String(dice.into())),
            ("kind".to_string(), Value::String(kind.into())),
        ]);
        accepted(game.run_command("deal_damage", &[ogre], blow).unwrap());
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        (
            number(&game, ogre, "HP"),
            has(&game, ogre, "dead"),
            saves_with(&game, "con_save"),
            game.event_log(),
        )
    };
    let (mut stood, mut fell) = (false, false);
    for seed in 1..=40 {
        // A blow of 1 or 2: DC 6 or 7, which most rolls on the d20 meet
        let (hp, dead, saves, log) = hurt(seed, "1d2", "slashing");
        assert_eq!(saves.len(), 1, "seed {seed}");
        if dead {
            fell = true;
        } else {
            assert_eq!(hp, 1, "seed {seed} {log:?}");
            assert!(!log.iter().any(|l| l.contains("dies")), "{log:?}");
            stood = true;
        }
        // Radiant damage allows no save
        let (_, dead, saves, _) = hurt(seed, "1d2", "radiant");
        assert!(saves.is_empty(), "seed {seed}");
        assert!(dead, "seed {seed}");
    }
    assert!(stood && fell, "stood {stood}, fell {fell}");
}

/// ... but not from a critical hit: a paralyzed ogre zombie, hit from beside
/// it, falls with no save.
#[test]
fn undead_fortitude_falls_to_a_critical_hit_on_an_ogre_zombie() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let ogre = bring(&mut game, "ogre_zombie", 14, 5);
        let low = Edit::Set {
            entity: ogre,
            attribute: "HP".into(),
            value: Value::whole(1),
        };
        game.edit(low, None).unwrap();
        start(&mut game, ogre, "paralyzed");
        stand(&mut game, brannoc, 13, 5);
        let given = offer(&game, brannoc, "attack", "Attack ogre_zombie");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        accepted(take(&mut game, brannoc, "attack", given));
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        let Some(hit) = damage_taken(&game).pop() else {
            continue; // a miss
        };
        assert!(hit.contains("crit = true"), "{hit}");
        assert!(has(&game, ogre, "dead"));
        assert!(saves_with(&game, "con_save").is_empty());
        return;
    }
    panic!("Brannoc never hit");
}

/// The Initiative of each stat block of monsters.csv whose printed modifier
/// is not its Dexterity's (SRD 5.2.1, Monsters A-Z and Animals).
const INITIATIVE: [(&str, i64); 108] = [
    ("aboleth", 7),
    ("adult_black_dragon", 12),
    ("adult_blue_dragon", 10),
    ("adult_brass_dragon", 10),
    ("adult_bronze_dragon", 10),
    ("adult_copper_dragon", 11),
    ("adult_gold_dragon", 14),
    ("adult_green_dragon", 11),
    ("adult_red_dragon", 12),
    ("adult_silver_dragon", 10),
    ("adult_white_dragon", 10),
    ("ancient_black_dragon", 16),
    ("ancient_blue_dragon", 14),
    ("ancient_brass_dragon", 12),
    ("ancient_bronze_dragon", 14),
    ("ancient_copper_dragon", 15),
    ("ancient_gold_dragon", 16),
    ("ancient_green_dragon", 15),
    ("ancient_red_dragon", 14),
    ("ancient_silver_dragon", 14),
    ("ancient_white_dragon", 12),
    ("animated_armor", 2),
    ("animated_flying_sword", 4),
    ("animated_rug_of_smothering", 4),
    ("archmage", 7),
    ("assassin", 10),
    ("balor", 14),
    ("black_dragon_wyrmling", 4),
    ("blue_dragon_wyrmling", 2),
    ("bone_devil", 7),
    ("brass_dragon_wyrmling", 2),
    ("bronze_dragon_wyrmling", 2),
    ("chain_devil", 5),
    ("clay_golem", 3),
    ("cloaker", 5),
    ("cloud_giant", 4),
    ("copper_dragon_wyrmling", 3),
    ("darkmantle", 3),
    ("dragon_turtle", 6),
    ("erinyes", 7),
    ("fire_giant", 3),
    ("frost_giant", 2),
    ("gargoyle", 2),
    ("giant_ape", 5),
    ("giant_elk", 6),
    ("giant_shark", 3),
    ("glabrezu", 6),
    ("gladiator", 5),
    ("gold_dragon_wyrmling", 4),
    ("green_dragon_wyrmling", 3),
    ("guard_captain", 4),
    ("hezrou", 6),
    ("hill_giant", 2),
    ("hobgoblin_captain", 4),
    ("hobgoblin_warrior", 3),
    ("horned_devil", 7),
    ("hydra", 4),
    ("ice_devil", 7),
    ("invisible_stalker", 7),
    ("iron_golem", 9),
    ("kraken", 14),
    ("lich", 17),
    ("mammoth", 2),
    ("marilith", 10),
    ("medusa", 6),
    ("mummy_lord", 10),
    ("nalfeshnee", 5),
    ("night_hag", 5),
    ("pirate", 5),
    ("pirate_captain", 7),
    ("pit_fiend", 14),
    ("planetar", 10),
    ("purple_worm", 3),
    ("rakshasa", 8),
    ("red_dragon_wyrmling", 2),
    ("remorhaz", 5),
    ("roc", 8),
    ("roper", 5),
    ("silver_dragon_wyrmling", 2),
    ("solar", 20),
    ("sphinx_of_lore", 10),
    ("sphinx_of_valor", 12),
    ("spy", 4),
    ("stone_giant", 5),
    ("stone_golem", 3),
    ("storm_giant", 7),
    ("tarrasque", 18),
    ("treant", 3),
    ("tyrannosaurus_rex", 3),
    ("unicorn", 8),
    ("vampire", 14),
    ("vampire_familiar", 5),
    ("warrior_veteran", 3),
    ("werebear", 3),
    ("wereboar", 2),
    ("werewolf", 4),
    ("white_dragon_wyrmling", 2),
    ("wight", 4),
    ("young_black_dragon", 5),
    ("young_blue_dragon", 4),
    ("young_brass_dragon", 3),
    ("young_bronze_dragon", 3),
    ("young_copper_dragon", 4),
    ("young_gold_dragon", 6),
    ("young_green_dragon", 4),
    ("young_red_dragon", 4),
    ("young_silver_dragon", 4),
    ("young_white_dragon", 3),
];

/// "Use the modifier when you roll to determine a monster's Initiative. A
/// monster's Initiative modifier is typically equal to its Dexterity
/// modifier, but some monsters have additional modifiers" (SRD 5.2.1). The
/// table gives what is added, and an empty cell is Dexterity alone.
#[test]
fn the_table_gives_what_each_initiative_adds_to_dexterity() {
    let path = private("systems/fifth/monsters/monsters.csv");
    let text = std::fs::read_to_string(path).unwrap();
    // Its rows, whose quoted cells hold commas and new lines
    let (mut rows, mut cell, mut quoted) = (vec![vec![]], String::new(), false);
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => rows.last_mut().unwrap().push(std::mem::take(&mut cell)),
            '\n' if !quoted => {
                rows.last_mut().unwrap().push(std::mem::take(&mut cell));
                rows.push(vec![]);
            }
            _ => cell.push(c),
        }
    }
    let head = rows.remove(0);
    let at = |name: &str| head.iter().position(|c| c == name).unwrap();
    let (dex, added) = (at("DEX_BASE"), at("INITIATIVE_BONUS"));
    let mut given: Vec<(String, i64)> = rows
        .iter()
        .filter(|r| r.len() == head.len() && !r[added].is_empty())
        .map(|r| {
            let score: i64 = r[dex].parse().unwrap();
            let added: i64 = r[added].parse().unwrap();
            (r[0].clone(), (score - 10).div_euclid(2) + added)
        })
        .collect();
    given.sort();
    let wanted: Vec<(String, i64)> = INITIATIVE
        .iter()
        .map(|(id, n)| ((*id).to_string(), *n))
        .collect();
    assert_eq!(given, wanted);
    assert_eq!(rows.iter().filter(|r| r.len() == head.len()).count(), 328);
}

/// Each rolls it, and its sheet shows the same: the aboleth's 7, where its
/// Dexterity is -1, the half-dragon's and the mimic's, which are not in the
/// table, and a wolf's Dexterity.
#[test]
fn a_monster_rolls_its_stat_blocks_initiative() {
    for (monster, bonus) in [
        ("aboleth", 7),
        ("tarrasque", 18),
        ("half_dragon", 5),
        ("mimic", 3),
        ("wolf", 2),
        ("ogre", -1),
    ] {
        let mut game = crypt(1);
        let foe = bring(&mut game, monster, 7, 4);
        accepted(game.set_encounter(true, Some(vec![foe])).unwrap());
        assert_eq!(last_bonus(&game, "initiative"), bonus, "{monster}");
        let sheet = game
            .sheet_for("stat_block", foe, None, Viewer::gm(None))
            .unwrap();
        let shown = format!("{sheet:?}");
        let sign = if bonus < 0 { '\u{2212}' } else { '+' };
        let (_, after) = shown.split_once("label: \"Initiative\"").unwrap();
        let value: String = after.chars().take(120).collect();
        assert!(
            value.contains(&format!("{sign}{}", bonus.abs()))
                || value.contains(&format!("\"{bonus}\"")),
            "{monster}: {value}"
        );
    }
}

/// A young white dragon's saves (SRD 5.2.1, its stat block): its Dexterity
/// and Wisdom add its Proficiency Bonus of 3, and its Intelligence of 6 does
/// not.
#[test]
fn a_young_white_dragon_is_no_scholar() {
    let mut game = crypt(1);
    let dragon = bring(&mut game, "young_white_dragon", 7, 4);
    let saves = ["STR", "DEX", "CON", "INT", "WIS", "CHA"]
        .map(|ability| number(&game, dragon, &format!("{ability}_SAVE")));
    assert_eq!(saves, [4, 3, 4, -2, 3, 1]);
}

/// An attack which recharges (SRD 5.2.1, Recharge X-Y: "a monster can use the
/// stat block part once. At the start of each of the monster's turns, roll
/// 1d6"): the Minotaur of Baphomet's Gore (5-6) and the ape's Rock (6). Once
/// made, it is made again only after a roll
/// which gives it back.
#[test]
fn an_attack_which_recharges_is_made_once_until_it_does() {
    for (monster, action, needs) in [
        ("minotaur_of_baphomet", "minotaur_of_baphomet_gore", 5),
        ("ape", "ape_rock", 6),
    ] {
        let mut back = Vec::new();
        for seed in 1..=16 {
            let mut game = crypt(seed);
            let brannoc = id(&game, "brannoc");
            let beast = bring(&mut game, monster, 3, 3);
            stand(&mut game, brannoc, 5, 3);
            set_level(&mut game, brannoc, "HP_MAX", 500);
            set_level(&mut game, brannoc, "HP", 500);
            let why = |game: &Game<MemoryStorage>| {
                game.actions_for(beast)
                    .into_iter()
                    .find(|o| o.action == action)
                    .unwrap_or_else(|| panic!("no {action}"))
                    .unavailable
            };
            assert_eq!(why(&game), None);
            let given = offer(&game, beast, action, "");
            game.submit_as(Some(beast), action, &given, Answerer::Gm)
                .unwrap();
            while game.prompt().is_some() {
                accepted(game.answer(false, Answerer::Player).unwrap());
            }
            set_level(&mut game, beast, "ACTIONS", 1);
            let spent = why(&game).unwrap_or_default();
            assert!(spent.ends_with("has no uses left"), "{action}: {spent}");
            until_turn_of(&mut game, beast, brannoc);
            let rolled = game
                .timeline()
                .unwrap()
                .iter()
                .find_map(|e| match &e.kind {
                    EntryKind::Roll { name, record, .. } if name == "recharge" => {
                        record.natural.to_int()
                    }
                    _ => None,
                })
                .expect("no recharge roll");
            assert_eq!(why(&game).is_none(), rolled >= needs, "{action}: {rolled}");
            back.push(rolled >= needs);
            if back.contains(&true) && back.contains(&false) {
                break;
            }
        }
        assert!(back.contains(&true) && back.contains(&false), "{back:?}");
    }
}
