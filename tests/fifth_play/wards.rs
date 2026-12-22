//! Sanctuary, and what it asks of an attacker.

use super::*;

/// How many rolls with a tag the Timeline holds.
fn rolls_tagged(game: &Game<MemoryStorage>, tag: &str) -> usize {
    game.timeline()
        .unwrap()
        .iter()
        .filter(|e| match &e.kind {
            EntryKind::Roll { record, .. } => record.tags.iter().any(|t| t == tag),
            _ => false,
        })
        .count()
}

/// Sanctuary (SRD 5.2.1): "any creature who targets the warded creature with
/// an attack roll or a damaging spell must succeed on a Wisdom saving throw
/// or either choose a new target or lose the attack or spell." A goblin
/// attacking Wren saves first, against the caster's DC (8 + 2 + 3 = 13): one
/// which fails makes no attack roll, and Wren is unhurt; one which holds
/// attacks. "The spell ends if the warded creature makes an attack roll",
/// and a goblin's attacks on others are not asked.
#[test]
fn sanctuary_asks_an_attacker_to_save_and_a_failure_loses_the_attack() {
    let cleo = r#"
entity "cleo" {
  type         = character
  name         = "Cleo"
  location     = crypt
  at           = point(4, 3)
  WIS_BASE     = 16
  LEVEL        = 3
  CLERIC_LEVEL = 3
  SLOTS        = [4, 2, 0, 0, 0, 0, 0, 0, 0]
  abilities    = [sanctuary]
}
"#;
    let mut seen = (0, 0);
    for seed in 1..=60 {
        let defs = crypt_defs_with(cleo, ("crypt", "crypt"), "ward");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let cleo = id(&game, "cleo");
        let wren = id(&game, "wren");
        stand(&mut game, cleo, 4, 3);
        stand(&mut game, wren, 5, 3);
        let mut ward = offer(&game, cleo, "sanctuary", "Sanctuary on Wren");
        ward.insert("level".to_string(), Input::of(&Value::whole(1)));
        accepted(take(&mut game, cleo, "sanctuary", ward));
        assert!(has(&game, wren, "sanctuary"));
        assert_eq!(number(&game, cleo, "SANCTUARY_DC"), 13);
        let goblin = id(&game, "goblin_1");
        stand(&mut game, goblin, 5, 4);
        let (hp, attacks) = (number(&game, wren, "HP"), rolls_tagged(&game, "attack"));
        strike(&mut game, goblin, "Wren");
        let saves = rolls_tagged(&game, "wis_save");
        assert_eq!(saves, 1, "seed {seed}: the goblin saves once");
        let saved = last_roll(&game, "wis_save").succeeded.unwrap();
        if saved {
            seen.0 += 1;
            assert_eq!(rolls_tagged(&game, "attack"), attacks + 1, "seed {seed}");
        } else {
            seen.1 += 1;
            assert_eq!(rolls_tagged(&game, "attack"), attacks, "seed {seed}");
            assert_eq!(number(&game, wren, "HP"), hp, "seed {seed}");
            assert!(has(&game, wren, "sanctuary"));
            // Wren attacks the goblin, and Sanctuary ends, with no save asked
            strike(&mut game, wren, "Goblin");
            assert_eq!(rolls_tagged(&game, "wis_save"), 1, "seed {seed}");
            assert!(!has(&game, wren, "sanctuary"), "seed {seed}");
        }
        if seen.0 > 0 && seen.1 > 0 {
            return;
        }
    }
    panic!("saves held and failed: {seen:?}");
}

const WARD_CASTERS: &str = r#"
entity "cleo" {
  type         = character
  name         = "Cleo"
  location     = crypt
  at           = point(4, 3)
  WIS_BASE     = 16
  LEVEL        = 3
  CLERIC_LEVEL = 3
  SLOTS        = [4, 2, 0, 0, 0, 0, 0, 0, 0]
  abilities    = [sanctuary, cure_wounds]
}

entity "bella" {
  type         = character
  name         = "Bella"
  location     = crypt
  at           = point(4, 2)
  CHA_BASE     = 16
  LEVEL        = 3
  BARD_LEVEL   = 3
  SLOTS        = [4, 2, 0, 0, 0, 0, 0, 0, 0]
  abilities    = [vicious_mockery]
}
"#;

/// The first save of a spell which damages, aimed at a goblin Cleo warded
/// with Sanctuary: Bella's Wisdom save, against Cleo's DC of 13, comes first.
fn mock_a_warded_goblin(seed: u64) -> (Game<MemoryStorage>, EntityId) {
    let defs = crypt_defs_with(WARD_CASTERS, ("crypt", "crypt"), "ward_spell");
    let mut game = Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap();
    let (cleo, bella) = (id(&game, "cleo"), id(&game, "bella"));
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 5, 3);
    let mut ward = offer(&game, cleo, "sanctuary", "Sanctuary on Goblin");
    ward.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, cleo, "sanctuary", ward));
    assert!(has(&game, goblin, "sanctuary"));
    let mut mock = offer(&game, bella, "cast_vicious_mockery", "Vicious Mockery");
    mock.insert(
        "targets".to_string(),
        Input::List(vec![Input::Entity(goblin)]),
    );
    accepted(take(&mut game, bella, "cast_vicious_mockery", mock));
    (game, goblin)
}

/// Sanctuary (SRD 5.2.1): "any creature who targets the warded creature with
/// an attack roll or a damaging spell must succeed on a Wisdom saving throw
/// or either choose a new target or lose the attack or spell." Bella's Vicious
/// Mockery, which damages on a failed save, asks her save first, and is lost
/// on a goblin if she fails: it saves nothing, and is not hurt. One which
/// holds goes on as a spell does.
#[test]
fn sanctuary_asks_the_caster_of_a_damaging_spell_to_save_first() {
    let mut seen = (0, 0);
    for seed in 1..=80 {
        let (game, goblin) = mock_a_warded_goblin(seed);
        let saves = saves_with(&game, "wis_save");
        let said = game.event_log().join("\n");
        let ward_held = said.contains("Bella resists Sanctuary");
        assert!(said.contains("against 13"), "seed {seed}: {said}");
        if ward_held {
            seen.0 += 1;
            assert_eq!(saves.len(), 2, "seed {seed}: the goblin saves too");
            assert!(!said.contains("turns the attack aside"), "seed {seed}");
        } else {
            seen.1 += 1;
            assert_eq!(saves.len(), 1, "seed {seed}: the spell is lost: {said}");
            assert!(
                said.contains("Sanctuary turns the attack aside"),
                "seed {seed}"
            );
            assert_eq!(number(&game, goblin, "HP"), number(&game, goblin, "HP_MAX"));
        }
        // Casting a damaging spell ends only the caster's own ward
        if seen.0 > 0 && seen.1 > 0 {
            return;
        }
    }
    panic!("saves held and failed: {seen:?}");
}

/// "The spell ends if the warded creature ... casts a spell": Cleo, warded
/// as she casts Sanctuary on herself, keeps it until she casts another spell
/// with a slot, a Cure Wounds which rolls no attack and deals no damage.
#[test]
fn sanctuary_ends_as_the_warded_creature_casts_a_spell() {
    let defs = crypt_defs_with(WARD_CASTERS, ("crypt", "crypt"), "ward_cast");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let cleo = id(&game, "cleo");
    let mut ward = offer(&game, cleo, "sanctuary", "Sanctuary on Cleo");
    ward.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, cleo, "sanctuary", ward));
    assert!(
        has(&game, cleo, "sanctuary"),
        "the cast which wards is not the one which ends it"
    );
    set_level(&mut game, cleo, "SLOT_SPELL_LEFT", 1);
    let mut heal = offer(&game, cleo, "cure_wounds", "Cure Wounds on Cleo");
    heal.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, cleo, "cure_wounds", heal));
    assert!(!has(&game, cleo, "sanctuary"));
}

/// Sanctuary (SRD 5.2.1): "any creature who targets the warded creature with
/// ... a damaging spell must succeed on a Wisdom saving throw or either choose
/// a new target or lose the attack or spell". Zane's Magic Missile, its three
/// darts at a goblin Cleo warded, asks his save once, for the one creature
/// they target: on a failure the darts at it are lost.
#[test]
fn sanctuary_asks_the_caster_of_magic_missile_to_save() {
    let more = format!("{WARD_CASTERS}{COUNTER_PAIR}");
    let mut seen = (0, 0);
    for seed in 1..=80 {
        let defs = crypt_defs_with(&more, SEAT_COUNTER_PAIR, "ward_darts");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (cleo, zane, goblin) = (id(&game, "cleo"), id(&game, "zane"), id(&game, "goblin_1"));
        stand(&mut game, goblin, 5, 3);
        let mut ward = offer(&game, cleo, "sanctuary", "Sanctuary on Goblin");
        ward.insert("level".to_string(), Input::of(&Value::whole(1)));
        let mut outcome = take(&mut game, cleo, "sanctuary", ward);
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        let mut given = offer(&game, zane, "magic_missile", "Magic Missile");
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        let dart = Input::Entity(goblin);
        given.insert(
            "darts".to_string(),
            Input::List(vec![dart.clone(), dart.clone(), dart]),
        );
        let mut outcome = take(&mut game, zane, "magic_missile", given);
        // Cora, who knows Counterspell, lets it be
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        assert_eq!(saves_with(&game, "wis_save").len(), 1, "seed {seed}: once");
        let said = game.event_log().join("\n");
        if said.contains("Zane resists Sanctuary") {
            seen.0 += 1;
            assert!(number(&game, goblin, "HP") < number(&game, goblin, "HP_MAX"));
            assert!(said.contains("3 glowing darts strike"), "{said}");
        } else {
            seen.1 += 1;
            assert!(said.contains("Sanctuary turns the attack aside"), "{said}");
            assert_eq!(number(&game, goblin, "HP"), number(&game, goblin, "HP_MAX"));
            assert!(said.contains("No dart strikes"), "{said}");
        }
        if seen.0 > 0 && seen.1 > 0 {
            return;
        }
    }
    panic!("saves held and failed: {seen:?}");
}

/// Each creature such a spell targets is asked for, however many they are:
/// with a level 3 slot Zane's five darts go to five goblins, and the fifth,
/// the one Cleo warded, is not reached unasked.
#[test]
fn sanctuary_asks_for_the_fifth_target_too() {
    let more = format!("{WARD_CASTERS}{COUNTER_PAIR}");
    let mut seen = (0, 0);
    for seed in 1..=80 {
        let defs = crypt_defs_with(&more, SEAT_COUNTER_PAIR, "ward_fifth");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (cleo, zane, goblin) = (id(&game, "cleo"), id(&game, "zane"), id(&game, "goblin_1"));
        let mut darts: Vec<EntityId> = [(4, 4), (5, 4), (7, 4), (7, 3)]
            .into_iter()
            .map(|(x, y)| bring(&mut game, "goblin_warrior", x, y))
            .collect();
        darts.push(goblin);
        stand(&mut game, goblin, 5, 3);
        let mut ward = offer(&game, cleo, "sanctuary", "Sanctuary on Goblin");
        ward.insert("level".to_string(), Input::of(&Value::whole(1)));
        ward.insert("target".to_string(), Input::Entity(goblin));
        let mut outcome = take(&mut game, cleo, "sanctuary", ward);
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        assert!(has(&game, goblin, "sanctuary"));
        let mut given = offer(&game, zane, "magic_missile", "Magic Missile");
        given.insert("level".to_string(), Input::of(&Value::whole(3)));
        given.insert(
            "darts".to_string(),
            Input::List(darts.iter().copied().map(Input::Entity).collect()),
        );
        let mut outcome = take(&mut game, zane, "magic_missile", given);
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        assert_eq!(saves_with(&game, "wis_save").len(), 1, "seed {seed}: asked");
        let said = game.event_log().join("\n");
        let unhurt = number(&game, goblin, "HP") == number(&game, goblin, "HP_MAX");
        if said.contains("Zane resists Sanctuary") {
            seen.0 += 1;
            assert!(!unhurt);
            assert!(said.contains("5 glowing darts strike"), "{said}");
        } else {
            seen.1 += 1;
            assert!(unhurt);
            assert!(said.contains("4 glowing darts strike"), "{said}");
        }
        for other in &darts[..4] {
            assert!(number(&game, *other, "HP") < number(&game, *other, "HP_MAX"));
        }
        if seen.0 > 0 && seen.1 > 0 {
            return;
        }
    }
    panic!("saves held and failed: {seen:?}");
}

/// "The spell ends if the warded creature ... casts a spell": any spell, as
/// its casting begins. Cleo's Light, a cantrip which rolls nothing, ends her
/// own ward; so does a cultist fanatic's Light, a monster's casting left to
/// the GM, end the ward Cleo gives it.
#[test]
fn sanctuary_ends_as_the_warded_casts_a_cantrip_or_a_monster_casts() {
    let cleo = WARD_CASTERS.replacen(
        "abilities    = [sanctuary, cure_wounds]",
        "abilities    = [sanctuary, cure_wounds, dancing_lights]",
        1,
    );
    let defs = crypt_defs_with(&cleo, ("crypt", "crypt"), "ward_cantrip");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let cleo = id(&game, "cleo");
    let fanatic = bring(&mut game, "cultist_fanatic", 5, 3);
    let mut ward = offer(&game, cleo, "sanctuary", "Sanctuary on Cleo");
    ward.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, cleo, "sanctuary", ward));
    assert!(
        has(&game, cleo, "sanctuary"),
        "the cast which wards is not the one which ends it"
    );
    set_level(&mut game, cleo, "ACTIONS", 1);
    let light = offer(&game, cleo, "cast_dancing_lights", "Cast Dancing Lights");
    accepted(take(&mut game, cleo, "cast_dancing_lights", light));
    assert!(!has(&game, cleo, "sanctuary"));
    // A monster's own casting
    set_level(&mut game, cleo, "BONUS_ACTIONS", 1);
    set_level(&mut game, cleo, "SLOT_SPELL_LEFT", 1);
    let mut ward = offer(&game, cleo, "sanctuary", "Sanctuary on cultist_fanatic");
    ward.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(&mut game, cleo, "sanctuary", ward));
    assert!(has(&game, fanatic, "sanctuary"));
    let action = "cultist_fanatic_spellcasting_light";
    let given = offer(&game, fanatic, action, "Cast Light");
    accepted(
        game.submit_as(Some(fanatic), action, &given, Answerer::Gm)
            .unwrap(),
    );
    assert!(!has(&game, fanatic, "sanctuary"));
}

/// A spell cast as a reaction ends it too: Zane, warded, casts Shield
/// against a goblin's hit.
#[test]
fn sanctuary_ends_as_the_warded_casts_shield() {
    let pair = COUNTER_PAIR
        .replacen(SHIELD_PAIR.0, SHIELD_PAIR.1, 1)
        .replacen("abilities  = [counterspell]", "abilities  = [sanctuary]", 1)
        .replacen(
            "INT_BASE   = 16\n  LEVEL      = 5\n  WIZARD_LEVEL = 5",
            "WIS_BASE   = 16\n  LEVEL      = 5\n  CLERIC_LEVEL = 5",
            1,
        );
    for seed in 1..=300 {
        let defs = crypt_defs_with(&pair, SEAT_COUNTER_PAIR, "ward_shield");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (cora, zane, goblin) = (id(&game, "cora"), id(&game, "zane"), id(&game, "goblin_1"));
        stand(&mut game, goblin, 6, 5);
        let mut ward = offer(&game, cora, "sanctuary", "Sanctuary on Zane");
        ward.insert("level".to_string(), Input::of(&Value::whole(1)));
        accepted(take(&mut game, cora, "sanctuary", ward));
        assert!(has(&game, zane, "sanctuary"));
        // The goblin must hold its save to attack
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.label.starts_with("Attack Zane"))
            .unwrap()
            .inputs;
        game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        match game.prompt() {
            Some(p) if game.render(&p.question).starts_with("Cast Shield") => {}
            _ => continue,
        }
        let one = Inputs::from([("level".to_string(), Input::of(&Value::whole(1)))]);
        accepted(game.answer_with(true, &one, Answerer::Player).unwrap());
        assert!(has(&game, zane, "shielded"));
        assert!(!has(&game, zane, "sanctuary"));
        return;
    }
    panic!("the goblin never hit Zane");
}

/// The GM starts a status by hand with nobody it is from, and play goes on:
/// Sanctuary's save is then against the warded creature's own DC, and
/// against that of whoever the GM says it is from.
#[test]
fn sanctuary_started_by_hand_asks_its_save() {
    for from in [None, Some("ilse")] {
        let mut game = crypt(3);
        let wren = id(&game, "wren");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, wren, 5, 3);
        stand(&mut game, goblin, 5, 4);
        let source = from.map(|k| id(&game, k));
        let edit = Edit::StartStatus {
            until: None,
            entity: wren,
            status: "sanctuary".into(),
            lasts: None,
            anyway: false,
            source,
        };
        accepted(game.edit(edit, None).unwrap());
        let caster = source.unwrap_or(wren);
        let mods = ["INT_MOD", "WIS_MOD"].map(|m| number(&game, caster, m));
        let dc = 8 + number(&game, caster, "PROF") + mods[0].max(mods[1]);
        let given = offer(&game, goblin, "attack", "Attack Wren");
        let outcome = game
            .submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        assert!(!matches!(outcome, Outcome::Halted { .. }), "{outcome:?}");
        assert_eq!(rolls_tagged(&game, "wis_save"), 1);
        let said = game.event_log().join("\n");
        assert!(said.contains(&format!("against {dc}")), "{dc}: {said}");
    }
}
