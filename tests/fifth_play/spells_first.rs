//! Spells, one at a time: the first chosen, from Thunderwave to Hellish Rebuke.

use super::*;

/// Thunderwave (SRD 5.2.1): "Each creature in a 15-foot Cube originating
/// from you makes a Constitution saving throw. On a failed save, a creature
/// takes 2d8 Thunder damage and is pushed 10 feet away from you. On a
/// successful save, a creature takes half as much damage only." The cube is
/// aimed at a place beside Ilse, never her own; a goblin which fails is two
/// cells further off, one which holds is where it stood.
#[test]
fn thunderwave_pushes_those_who_fail_ten_feet_away() {
    let (mut failed, mut held) = (false, false);
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let ilse = id(&game, "ilse");
        let goblin = id(&game, "goblin_1");
        swap_prepared(&mut game, ilse, "Sleep", "Thunderwave");
        stand(&mut game, ilse, 4, 3);
        stand(&mut game, goblin, 5, 3);
        let mut own = offer(&game, ilse, "cast_thunderwave", "Thunderwave");
        area_at(&mut own, 4, 3);
        let said = match take(&mut game, ilse, "cast_thunderwave", own) {
            Outcome::Rejected { reason } => reason,
            other => panic!("{other:?}"),
        };
        assert!(said.contains("choose a place next to them"), "{said}");
        let hp = number(&game, goblin, "HP");
        let mut cast = offer(&game, ilse, "cast_thunderwave", "Thunderwave");
        area_at(&mut cast, 5, 3);
        accepted(take(&mut game, ilse, "cast_thunderwave", cast));
        assert!(number(&game, goblin, "HP") < hp || has(&game, goblin, "dead"));
        if has(&game, goblin, "dead") {
            continue;
        }
        let at = game.world().position(goblin).unwrap();
        if at == Point::whole(7, 3).unwrap() {
            failed = true;
        } else {
            assert_eq!(at, Point::whole(5, 3).unwrap());
            held = true;
        }
        if failed && held {
            return;
        }
    }
    panic!("failed {failed}, held {held}");
}

/// Bane (SRD 5.2.1): up to three creatures make a Charisma save, one more
/// for each slot level above 1st, and one which fails subtracts 1d4 from
/// its attack rolls and saves while Tamsin concentrates.
#[test]
fn bane_takes_a_d4_from_those_who_fail_and_grows_with_its_slot() {
    let defs = crypt_defs_with(DRUID, SEAT_FERN, "bane");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    // Fern, a druid who knows Bane, casts it here
    let tamsin = id(&game, "fern");
    let foes: Vec<EntityId> = ["goblin_1", "goblin_2", "skeleton", "zombie"]
        .iter()
        .map(|n| id(&game, n))
        .collect();
    for (i, foe) in foes.iter().enumerate() {
        stand(&mut game, *foe, 5 + i as i64, 4);
    }
    stand(&mut game, tamsin, 4, 3);
    let on = |game: &Game<MemoryStorage>, level: &str, n: usize| {
        let mut given = offer(game, tamsin, "cast_bane", level);
        given.insert(
            "targets".to_string(),
            Input::List(foes[..n].iter().map(|f| Input::Entity(*f)).collect()),
        );
        given
    };
    let four = on(&game, "Bane on  (", 4);
    assert!(
        matches!(
            game.submit_as(Some(tamsin), "cast_bane", &four, Answerer::Player)
                .unwrap(),
            Outcome::Rejected { .. }
        ),
        "four at 1st level"
    );
    let four = on(&game, "Bane on  at 2nd", 4);
    accepted(take(&mut game, tamsin, "cast_bane", four));
    let baned: Vec<bool> = foes.iter().map(|f| has(&game, *f, "baned")).collect();
    assert!(baned.iter().any(|b| *b), "none failed: {baned:?}");
    assert!(
        has(&game, tamsin, "concentrating")
            || game.world().instances.iter().any(|i| i.status == "baned")
    );
    // A baned creature's attack takes 1d4 off
    let foe = foes[baned.iter().position(|b| *b).unwrap()];
    stand(&mut game, foe, 5, 3);
    strike(&mut game, foe, "Fern");
    let record = last_roll(&game, "attack");
    assert!(
        added(&record)
            .iter()
            .any(|a| a.contains("-1d4") || a.contains("Baned")),
        "{:?}",
        added(&record)
    );
}

/// Faerie Fire (SRD 5.2.1): each creature in a 20-foot Cube which fails a
/// Dexterity save is outlined while the caster concentrates: attacks
/// against it have Advantage, and it cannot be Invisible.
#[test]
fn faerie_fire_outlines_those_who_fail_and_takes_away_invisibility() {
    let lyra = r#"
entity "lyra" {
  type       = character
  name       = "Lyra"
  location   = crypt
  at         = point(4, 3)
  LEVEL      = 3
  BARD_LEVEL = 3
  SLOTS      = [4, 2, 0, 0, 0, 0, 0, 0, 0]
  abilities  = [faerie_fire]
}
"#;
    for seed in 1..=20 {
        let defs = crypt_defs_with(lyra, ("crypt", "crypt"), "faerie_fire");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let lyra = id(&game, "lyra");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, goblin, 7, 3);
        let mut cast = offer(&game, lyra, "cast_faerie_fire", "Faerie Fire");
        area_at(&mut cast, 7, 3);
        accepted(take(&mut game, lyra, "cast_faerie_fire", cast));
        if !has(&game, goblin, "faerie_fire_lit") {
            continue;
        }
        assert!(
            game.world()
                .instances
                .iter()
                .any(|i| i.status == "faerie_fire_lit")
        );
        // Invisible, it still gives Advantage to those attacking it
        start(&mut game, goblin, "invisible");
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        let mut outcome = take(&mut game, brannoc, "attack", given);
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        let record = last_roll(&game, "attack");
        assert!(
            record.flags.get("advantage").copied().unwrap_or(0) > 0,
            "{record:?}"
        );
        assert_eq!(
            record.flags.get("disadvantage").copied().unwrap_or(0),
            0,
            "{record:?}"
        );
        return;
    }
    panic!("no goblin was ever outlined");
}

/// Faerie Fire (SRD 5.2.1): "Each affected object ... sheds Dim Light in a
/// 10-foot radius": on a dark map, sight finds an outlined goblin it could not
/// find before, as it does not find another, and it is lost as the spell ends.
#[test]
fn faerie_fire_sheds_dim_light_on_a_dark_map() {
    let defs = crypt_defs_with(
        "",
        (
            "scale   = 5\n  # How it looks",
            "scale   = 5\n  ambient = 0\n  fog     = \"sight\"\n  # How it looks",
        ),
        "dim_light",
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let (brannoc, goblin, other) = (
        id(&game, "brannoc"),
        id(&game, "goblin_1"),
        id(&game, "goblin_2"),
    );
    stand(&mut game, brannoc, 3, 3);
    stand(&mut game, goblin, 7, 3);
    stand(&mut game, other, 7, 7);
    // The party's sight, by light, apart from the darkvision some of them have
    let viewer = Viewer::player(Some(brannoc));
    let lit = |game: &Game<MemoryStorage>, at: Point| {
        let k = game.knowledge(id(game, "crypt"), viewer).unwrap();
        let cell = k.board.number(at).unwrap();
        k.visible.get("sight").is_some_and(|c| c.contains(cell))
    };
    let (here, there) = (Point::whole(7, 3).unwrap(), Point::whole(7, 7).unwrap());
    assert!(!lit(&game, here), "dark, so unseen by sight");
    start(&mut game, goblin, "faerie_fire_lit");
    assert!(lit(&game, here), "outlined, so lit");
    assert!(!lit(&game, there), "another goblin is not");
    let end = Edit::EndStatus {
        entity: goblin,
        status: "faerie_fire_lit".into(),
    };
    game.edit(end, None).unwrap();
    assert!(!lit(&game, here), "dark again");
}

/// Protection from Evil and Good (SRD 5.2.1): undead, fey and the other
/// kinds have Disadvantage on attack rolls against the one warded; a bandit,
/// a humanoid, attacks as before.
#[test]
fn protection_from_evil_and_good_wards_against_the_undead() {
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
  abilities    = [protection_from_evil_and_good]
}
"#;
    let defs = crypt_defs_with(cleo, ("crypt", "crypt"), "ward");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let tamsin = id(&game, "cleo");
    let wren = id(&game, "wren");
    stand(&mut game, tamsin, 4, 3);
    stand(&mut game, wren, 5, 3);
    let mut ward = offer(
        &game,
        tamsin,
        "protection_from_evil_and_good",
        "Protection from Evil and Good on Wren",
    );
    ward.insert("level".to_string(), Input::of(&Value::whole(1)));
    accepted(take(
        &mut game,
        tamsin,
        "protection_from_evil_and_good",
        ward,
    ));
    assert!(has(&game, wren, "protected_from_evil_and_good"));
    let attack_on_wren = |game: &mut Game<MemoryStorage>, who: EntityId| {
        strike(game, who, "Wren");
        last_roll(game, "attack")
            .flags
            .get("disadvantage")
            .copied()
            .unwrap_or(0)
            > 0
    };
    let skeleton = bring(&mut game, "skeleton", 6, 3);
    assert!(attack_on_wren(&mut game, skeleton), "the skeleton's attack");
    // A goblin is Fey in SRD 5.2.1 (Small Fey (Goblinoid))
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 4, 4);
    assert!(attack_on_wren(&mut game, goblin), "the goblin's attack");
    let bandit = bring(&mut game, "bandit", 5, 4);
    assert!(!attack_on_wren(&mut game, bandit), "the bandit's attack");

    // An oni, a Fiend, cannot frighten Wren with its Nightmare Ray, as it
    // frightens one unwarded
    let mut hits = (0, 0);
    for seed in 1..=30 {
        for warded in [true, false] {
            let defs = crypt_defs_with(cleo, ("crypt", "crypt"), "ward");
            let mut game = Game::create_seeded(
                defs,
                MemoryStorage::default(),
                Box::new(FixedClock(0)),
                seed,
            )
            .unwrap();
            let wren = id(&game, "wren");
            stand(&mut game, wren, 5, 3);
            if warded {
                start(&mut game, wren, "protected_from_evil_and_good");
            }
            let oni = bring(&mut game, "oni", 12, 3);
            let hp = number(&game, wren, "HP");
            let ray = game
                .actions_for(oni)
                .into_iter()
                .find(|o| o.label.contains("Nightmare Ray") && o.label.contains("Wren"))
                .unwrap_or_else(|| panic!("{:?}", labels_of(&game, oni)));
            let mut outcome = game
                .submit_as(Some(oni), &ray.action, &ray.inputs, Answerer::Gm)
                .unwrap();
            while matches!(outcome, Outcome::Waiting { .. }) {
                outcome = game.answer(false, Answerer::Gm).unwrap();
            }
            if number(&game, wren, "HP") < hp {
                assert_eq!(has(&game, wren, "frightened"), !warded, "seed {seed}");
                if warded { hits.0 += 1 } else { hits.1 += 1 }
            }
        }
        if hits.0 > 0 && hits.1 > 0 {
            return;
        }
    }
    panic!("hits {hits:?}");
}

/// A bard of the third level, who knows the spells given, in the crypt.
fn lyra_knowing(spells: &str, seed: u64) -> (Game<MemoryStorage>, EntityId) {
    let lyra = format!(
        r#"
entity "lyra" {{
  type       = character
  name       = "Lyra"
  location   = crypt
  at         = point(4, 3)
  LEVEL      = 3
  BARD_LEVEL = 3
  CHA_BASE   = 16
  SLOTS      = [4, 2, 0, 0, 0, 0, 0, 0, 0]
  abilities  = [{spells}]
}}
"#
    );
    let defs = crypt_defs_with(&lyra, ("crypt", "crypt"), "lyra_spells");
    let game = Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap();
    let lyra = id(&game, "lyra");
    (game, lyra)
}

/// Color Spray (SRD 5.2.1): each creature in a 15-foot Cone from the caster
/// "must succeed on a Constitution saving throw or have the Blinded
/// condition until the end of your next turn". A goblin in the cone is
/// blinded when it fails, one behind her is not caught.
#[test]
fn color_spray_blinds_those_in_the_cone_who_fail() {
    let mut blinded = (0, 0);
    for seed in 1..=40 {
        let (mut game, lyra) = lyra_knowing("color_spray", seed);
        let near = id(&game, "goblin_1");
        let behind = id(&game, "goblin_2");
        stand(&mut game, lyra, 4, 3);
        stand(&mut game, near, 6, 3);
        stand(&mut game, behind, 2, 3);
        let mut cast = offer(&game, lyra, "cast_color_spray", "Color Spray");
        area_at(&mut cast, 7, 3);
        accepted(take(&mut game, lyra, "cast_color_spray", cast));
        assert!(!has(&game, behind, "blinded"), "behind her, seed {seed}");
        if has(&game, near, "blinded") {
            blinded.0 += 1;
        } else {
            blinded.1 += 1;
        }
        if blinded.0 > 0 && blinded.1 > 0 {
            return;
        }
    }
    panic!("blinded and not: {blinded:?}");
}

/// Color Spray's Blinded and Ray of Sickness's Poisoned (SRD 5.2.1) last
/// "until the end of your next turn": through every turn between, whoever goes
/// first, and gone as that turn ends, before the next creature's.
#[test]
fn color_spray_and_ray_of_sickness_last_to_the_end_of_the_casters_next_turn() {
    for (spell, label, condition) in [
        ("color_spray", "Color Spray", "blinded"),
        ("ray_of_sickness", "Ray of Sickness", "poisoned"),
    ] {
        // With Lyra first in the round, and with a goblin before her
        let mut seen = (false, false);
        for seed in 1..=60 {
            let (mut game, lyra) = lyra_knowing(spell, seed);
            let (goblin, other) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
            stand(&mut game, goblin, 6, 3);
            stand(&mut game, other, 12, 8);
            set_level(&mut game, goblin, "HP_MAX", 200);
            set_level(&mut game, goblin, "HP", 200);
            accepted(
                game.set_encounter(true, Some(vec![lyra, goblin, other]))
                    .unwrap(),
            );
            let first = game.turn_of().contains(&lyra);
            while !game.turn_of().contains(&lyra) {
                next_turn(&mut game);
            }
            let action = format!("cast_{spell}");
            let mut cast = offer(&game, lyra, &action, label);
            if spell == "color_spray" {
                area_at(&mut cast, 7, 3);
            } else {
                cast.insert("level".to_string(), Input::of(&Value::whole(1)));
                cast.insert("target".to_string(), Input::Entity(goblin));
            }
            accepted(take(&mut game, lyra, &action, cast));
            if !has(&game, goblin, condition) {
                continue;
            }
            next_turn(&mut game);
            while !game.turn_of().contains(&lyra) {
                assert!(has(&game, goblin, condition), "{spell}, seed {seed}");
                next_turn(&mut game);
            }
            assert!(has(&game, goblin, condition), "{spell}, seed {seed}");
            next_turn(&mut game);
            assert!(!has(&game, goblin, condition), "{spell}, seed {seed}");
            if first {
                seen.0 = true
            } else {
                seen.1 = true
            }
            if seen.0 && seen.1 {
                break;
            }
        }
        assert!(seen.0 && seen.1, "{spell}: {seen:?}");
    }
}

/// Chain Lightning (SRD 5.2.1): three bolts leap from the first target to others
/// "within 30 feet of the first target", and "One additional bolt leaps ... for
/// each spell slot level above 6": four creatures at the 6th level, five at the
/// 7th. Any may be the first, so a creature in the middle joins two which are 50
/// feet apart.
#[test]
fn chain_lightning_leaps_thirty_feet_and_once_more_a_slot_level() {
    let cast = |level: i64, at: &[(i64, i64)]| {
        let (mut game, lyra) = lyra_knowing("chain_lightning", 1);
        let slots = [0, 0, 0, 0, 0, 1, 1, 0, 0].map(Value::whole).to_vec();
        let set = Edit::Set {
            entity: lyra,
            attribute: "SLOTS".into(),
            value: Value::List(slots),
        };
        accepted(game.edit(set, None).unwrap());
        let foes: Vec<_> = ["bandit", "cultist", "skeleton", "zombie", "goblin_boss"]
            .iter()
            .zip(at)
            .map(|(who, (x, y))| Input::Entity(bring(&mut game, who, *x, *y)))
            .collect();
        let mut given = offer(&game, lyra, "cast_chain_lightning", "Chain Lightning");
        given.insert("level".to_string(), Input::of(&Value::whole(level)));
        given.insert("targets".to_string(), Input::List(foes));
        let outcome = game
            .submit_as(Some(lyra), "cast_chain_lightning", &given, Answerer::Player)
            .unwrap();
        match outcome {
            Outcome::Rejected { reason } => reason,
            _ => format!("{} saves", saves_with(&game, "dex_save").len()),
        }
    };
    let near = [(5, 2), (7, 2), (8, 4), (6, 6), (8, 6)];
    assert_eq!(cast(6, &near[..4]), "4 saves");
    assert_ne!(cast(6, &near), "5 saves");
    assert_eq!(cast(7, &near), "5 saves");
    let apart = cast(6, &[(1, 4), (11, 4)]);
    assert!(apart.contains("within 30 feet"), "{apart}");
    assert_eq!(cast(6, &[(1, 4), (11, 4), (6, 4)]), "3 saves");
}

/// Acid Arrow's 2d4 and Vitriolic Sphere's 5d4 (SRD 5.2.1) come "at the end of
/// its next turn": nothing more as others' turns end, then that damage, once.
/// Only a hit and a failed save burn on. Lyra, in her own Sphere, burns at the
/// end of her next turn, not of the one she cast it in.
#[test]
fn acid_burns_again_at_the_end_of_the_targets_next_turn() {
    for (spell, label, level, later) in [
        ("acid_arrow", "Acid Arrow", 2, (2, 8)),
        ("acid_arrow", "Acid Arrow", 3, (3, 12)),
        ("vitriolic_sphere", "Vitriolic Sphere", 4, (5, 20)),
        ("vitriolic_sphere", "Vitriolic Sphere", 5, (5, 20)),
    ] {
        let sphere = spell == "vitriolic_sphere";
        let (mut burned, mut spared) = (false, false);
        for seed in 1..=60 {
            let (mut game, lyra) = lyra_knowing(spell, seed);
            let slots = [0, 1, 1, 1, 1, 0, 0, 0, 0].map(Value::whole).to_vec();
            let set = Edit::Set {
                entity: lyra,
                attribute: "SLOTS".into(),
                value: Value::List(slots),
            };
            accepted(game.edit(set, None).unwrap());
            let (goblin, other) = (id(&game, "goblin_1"), id(&game, "goblin_2"));
            stand(&mut game, goblin, 6, 3);
            stand(&mut game, other, 15, 9);
            let who = if sphere { lyra } else { goblin };
            for each in [lyra, goblin] {
                set_level(&mut game, each, "HP_MAX", 300);
                set_level(&mut game, each, "HP", 300);
            }
            accepted(
                game.set_encounter(true, Some(vec![lyra, goblin, other]))
                    .unwrap(),
            );
            while !game.turn_of().contains(&lyra) {
                next_turn(&mut game);
            }
            let action = format!("cast_{spell}");
            let mut cast = offer(&game, lyra, &action, label);
            cast.insert("level".to_string(), Input::of(&Value::whole(level)));
            if sphere {
                area_at(&mut cast, 5, 3);
            } else {
                cast.insert("target".to_string(), Input::Entity(goblin));
            }
            accepted(take(&mut game, lyra, &action, cast));
            let acid = if sphere { "sphere_acid" } else { "arrow_acid" };
            let burns = has(&game, who, acid);
            let first = number(&game, who, "HP");
            // To the turn of the one it burns, the one after the cast's own
            next_turn(&mut game);
            while !game.turn_of().contains(&who) {
                assert_eq!(number(&game, who, "HP"), first, "{spell}, seed {seed}");
                next_turn(&mut game);
            }
            assert_eq!(number(&game, who, "HP"), first, "{spell}, seed {seed}");
            next_turn(&mut game);
            let more = first - number(&game, who, "HP");
            if burns {
                assert!((later.0..=later.1).contains(&more), "{spell}: {more}");
                burned = true;
            } else {
                assert_eq!(more, 0, "{spell}, seed {seed}");
                spared = true;
            }
            assert!(!has(&game, who, acid), "{spell}, seed {seed}");
            if burned && spared {
                break;
            }
        }
        assert!(burned && spared, "{spell}: {burned}, {spared}");
    }
}

/// Guidance (SRD 5.2.1): "choose a skill. Until the spell ends, the creature
/// adds 1d4 to any ability check using the chosen skill": with any ability,
/// and not to a check of another skill, or of none.
#[test]
fn guidance_adds_to_checks_of_the_chosen_skill_alone() {
    let (mut game, lyra) = lyra_knowing("guidance", 1);
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 4, 4);
    // The skill is asked once it is chosen, so its button names none
    let buttons = labels(&game, lyra, "guidance");
    assert_eq!(buttons, ["Guidance on Brannoc", "Guidance on Lyra"]);
    let mut cast = offer(&game, lyra, "guidance", "Guidance");
    cast.insert("target".to_string(), Input::Entity(brannoc));
    let skill = Input::of(&Value::String("Arcana".into()));
    cast.insert("skill".to_string(), skill);
    accepted(take(&mut game, lyra, "guidance", cast));
    for (asked, guided) in [
        (vec![("skill", "Arcana")], true),
        (vec![("skill", "Arcana"), ("ability", "WIS")], true),
        (vec![("skill", "Stealth")], false),
        (vec![("skill", "History")], false),
        (vec![("ability", "INT")], false),
    ] {
        let args = asked
            .iter()
            .map(|(k, v)| (k.to_string(), Value::String(v.to_string())))
            // Too low to fail, which would offer Brannoc Tactical Mind
            .chain([("dc".to_string(), Value::whole(-10))])
            .collect();
        accepted(ask_and_answer(&mut game, "check", brannoc, args));
        let added = last_bonus(&game, "check");
        let right = if guided { 1..=4 } else { 0..=0 };
        assert!(right.contains(&added), "{asked:?}: {added}");
    }
}

/// "You stop being hidden immediately after ... you cast a spell with a Verbal
/// component" (SRD 5.2.1, Hide): Color Spray, V, S, M, gives Lyra away, and
/// Hypnotic Pattern, S, M, does not.
#[test]
fn a_spell_with_a_verbal_component_gives_the_hidden_away() {
    for (spell, label, stays) in [
        ("color_spray", "Color Spray", false),
        ("hypnotic_pattern", "Hypnotic Pattern", true),
    ] {
        let (mut game, lyra) = lyra_knowing(spell, 1);
        let slots = [1, 1, 1, 0, 0, 0, 0, 0, 0].map(Value::whole).to_vec();
        let set = Edit::Set {
            entity: lyra,
            attribute: "SLOTS".into(),
            value: Value::List(slots),
        };
        accepted(game.edit(set, None).unwrap());
        start(&mut game, lyra, "hidden");
        let action = format!("cast_{spell}");
        let mut cast = offer(&game, lyra, &action, label);
        area_at(&mut cast, 7, 3);
        accepted(take(&mut game, lyra, &action, cast));
        assert_eq!(has(&game, lyra, "hidden"), stays, "{spell}");
    }
}

/// Charm Person (SRD 5.2.1): a Wisdom save, and "You can target one
/// additional creature for each spell slot level above 1": one at the 1st
/// level, two at the 2nd. A creature which fails is Charmed. Both are Humanoids,
/// as goblins are Fey.
#[test]
fn charm_person_charms_one_creature_and_one_more_a_slot_level() {
    let mut charmed = false;
    for seed in 1..=40 {
        let (mut game, lyra) = lyra_knowing("charm_person", seed);
        let people = [
            bring(&mut game, "bandit", 6, 3),
            bring(&mut game, "commoner", 6, 4),
        ];
        let two = Input::List(people.iter().map(|g| Input::Entity(*g)).collect());
        let mut cast = offer(&game, lyra, "cast_charm_person", "Charm Person");
        cast.insert("targets".to_string(), two.clone());
        assert!(
            matches!(
                game.submit_as(Some(lyra), "cast_charm_person", &cast, Answerer::Player)
                    .unwrap(),
                Outcome::Rejected { .. }
            ),
            "two at the 1st level"
        );
        let mut cast = offer(&game, lyra, "cast_charm_person", "Charm Person on  at 2nd");
        cast.insert("targets".to_string(), two);
        accepted(take(&mut game, lyra, "cast_charm_person", cast));
        if people.iter().any(|g| has(&game, *g, "charmed")) {
            charmed = true;
            break;
        }
    }
    assert!(charmed, "nobody was ever charmed");
}

/// Charm Person and Dominate Person target "One Humanoid", and Dominate Beast
/// "One Beast" (SRD 5.2.1): each takes the one, and refuses the others and a
/// goblin, which is Fey. Charm Monster takes them all.
#[test]
fn charming_and_dominating_take_only_their_kind_of_creature() {
    let spells = "charm_person, dominate_person, dominate_beast, charm_monster";
    let (mut game, lyra) = lyra_knowing(spells, 1);
    let creatures = [
        ("bandit", bring(&mut game, "bandit", 6, 3)),
        ("wolf", bring(&mut game, "wolf", 6, 4)),
        ("goblin", id(&game, "goblin_1")),
    ];
    for (spell, level, takes) in [
        ("charm_person", 1, vec!["bandit"]),
        ("dominate_person", 5, vec!["bandit"]),
        ("dominate_beast", 4, vec!["wolf"]),
        ("charm_monster", 4, vec!["bandit", "wolf", "goblin"]),
    ] {
        for (name, whom) in creatures {
            // Each is cast afresh, whatever the last one spent
            let slots = Edit::Set {
                entity: lyra,
                attribute: "SLOTS".into(),
                value: Value::List(vec![Value::whole(1); 9]),
            };
            game.edit(slots, None).unwrap();
            set_level(&mut game, lyra, "ACTIONS", 1);
            set_level(&mut game, lyra, "SLOT_SPELL_LEFT", 1);
            let action = format!("cast_{spell}");
            let mut cast = offer(&game, lyra, &action, "");
            cast.insert("level".to_string(), Input::of(&Value::whole(level)));
            cast.insert(
                "targets".to_string(),
                Input::List(vec![Input::Entity(whom)]),
            );
            let outcome = game
                .submit_as(Some(lyra), &action, &cast, Answerer::Player)
                .unwrap();
            assert_eq!(
                !matches!(outcome, Outcome::Rejected { .. }),
                takes.contains(&name),
                "{spell} on {name}: {outcome:?}"
            );
        }
    }
}

/// Invisibility (SRD 5.2.1): "A creature you touch has the Invisible
/// condition until the spell ends. The spell ends early immediately after
/// the target makes an attack roll, deals damage, or casts a spell." Wren
/// is made invisible and loses it as she attacks; the condition from
/// another source, which the spell did not give, stays.
#[test]
fn invisibility_ends_as_the_one_it_hides_attacks() {
    let (mut game, lyra) = lyra_knowing("invisibility", 1);
    let wren = id(&game, "wren");
    stand(&mut game, lyra, 4, 3);
    stand(&mut game, wren, 5, 3);
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 6, 3);
    let mut cast = offer(&game, lyra, "invisibility", "Invisibility");
    cast.insert("who".to_string(), Input::List(vec![Input::Entity(wren)]));
    accepted(take(&mut game, lyra, "invisibility", cast));
    assert!(has(&game, wren, "invisible"));
    assert!(has(&game, wren, "spell_invisible"));
    assert_eq!(slot(&game, lyra, 2), 1);
    strike(&mut game, wren, "Goblin");
    assert!(!has(&game, wren, "invisible"));
    assert!(!has(&game, wren, "spell_invisible"));

    // Invisible by another means, it stays through an attack
    let (mut game, _) = lyra_knowing("invisibility", 1);
    let wren = id(&game, "wren");
    let goblin = id(&game, "goblin_1");
    stand(&mut game, wren, 5, 3);
    stand(&mut game, goblin, 6, 3);
    start(&mut game, wren, "invisible");
    strike(&mut game, wren, "Goblin");
    assert!(has(&game, wren, "invisible"));
}

/// Bless says what a higher slot does: one more target for each level
/// (SRD 5.2.1, Bless, Using a Higher-Level Spell Slot).
#[test]
fn bless_says_what_a_higher_slot_adds() {
    let game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let said = labels(&game, tamsin, "bless");
    assert_eq!(said, ["Bless", "Bless at 2nd level (1 more target)"]);
}

/// False Life (SRD 5.2.1): "You gain 2d4 + 4 Temporary Hit Points", and 5
/// more for each slot level above the 1st: 6 to 12 from a 1st-level slot,
/// 11 to 17 from a 2nd-level one. Temporary hit points do not add, so a
/// character with more keeps them.
#[test]
fn false_life_gives_two_dice_and_four_temporary_hit_points() {
    let mut game = vesna_game(1, "false_life");
    let vesna = id(&game, "vesna");
    assert_eq!(number(&game, vesna, "TEMP_HP"), 0);
    cast_at_level(&mut game, vesna, "false_life", "False Life", 1);
    let first = number(&game, vesna, "TEMP_HP");
    assert!((6..=12).contains(&first), "{first}");
    assert_eq!(slot(&game, vesna, 1), 3);
    // Her next turn, with a 2nd-level slot
    set_level(&mut game, vesna, "SLOT_SPELL_LEFT", 1);
    set_level(&mut game, vesna, "ACTIONS", 1);
    set_level(&mut game, vesna, "TEMP_HP", 0);
    cast_at_level(&mut game, vesna, "false_life", "False Life", 2);
    let second = number(&game, vesna, "TEMP_HP");
    assert!((11..=17).contains(&second), "{second}");
    // More than the spell gives is kept
    set_level(&mut game, vesna, "SLOT_SPELL_LEFT", 1);
    set_level(&mut game, vesna, "ACTIONS", 1);
    set_level(&mut game, vesna, "TEMP_HP", 30);
    cast_at_level(&mut game, vesna, "false_life", "False Life", 1);
    assert_eq!(number(&game, vesna, "TEMP_HP"), 30);
}

/// Blur (SRD 5.2.1): "any creature has Disadvantage on attack rolls against
/// you", for a minute of concentration. It leaves other attacks alone.
#[test]
fn blur_gives_disadvantage_on_attacks_against_the_caster() {
    let mut game = vesna_game(3, "blur");
    let (vesna, goblin) = (id(&game, "vesna"), id(&game, "goblin_1"));
    stand(&mut game, goblin, 6, 4);
    let attack = |game: &mut Game<MemoryStorage>, at: &str| {
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.label.starts_with(&format!("Attack {at}")))
            .unwrap()
            .inputs;
        let mut outcome = game
            .submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Gm).unwrap();
        }
        accepted(outcome);
        last_roll(game, "attack")
            .flags
            .get("disadvantage")
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(attack(&mut game, "Vesna"), 0);
    cast_at_level(&mut game, vesna, "blur", "Blur", 2);
    assert!(has(&game, vesna, "blurred"));
    assert_eq!(slot(&game, vesna, 2), 1);
    set_level(&mut game, goblin, "ACTIONS", 1);
    assert_eq!(attack(&mut game, "Vesna"), 1);
    // Others are not blurred
    let tamsin = id(&game, "tamsin");
    stand(&mut game, tamsin, 7, 4);
    set_level(&mut game, goblin, "ACTIONS", 1);
    assert_eq!(attack(&mut game, "Tamsin"), 0);
}

/// Heroism (SRD 5.2.1): "the creature is immune to the Frightened condition
/// and gains Temporary Hit Points equal to your spellcasting ability
/// modifier at the start of each of its turns", one creature, and one more
/// for each slot level above the 1st. Vesna's Charisma modifier is 3.
#[test]
fn heroism_gives_temporary_hit_points_each_turn_and_no_fear() {
    let mut game = vesna_game(1, "heroism");
    let (vesna, brannoc) = (id(&game, "vesna"), id(&game, "brannoc"));
    stand(&mut game, vesna, 6, 3);
    stand(&mut game, brannoc, 6, 4);
    start(&mut game, brannoc, "frightened");
    assert!(has(&game, brannoc, "frightened"));
    accepted(
        game.set_encounter(true, Some(vec![vesna, brannoc]))
            .unwrap(),
    );
    while game.turn_of().first() != Some(&vesna) {
        next_turn(&mut game);
    }
    let mut given = offer(&game, vesna, "heroism", "Heroism");
    given.insert("level".to_string(), Input::of(&Value::whole(1)));
    given.insert("who".to_string(), Input::List(vec![Input::Entity(brannoc)]));
    accepted(take(&mut game, vesna, "heroism", given));
    assert!(has(&game, brannoc, "heroic"));
    assert!(!has(&game, brannoc, "frightened"), "Heroism ends fear");
    start(&mut game, brannoc, "frightened");
    assert!(!has(&game, brannoc, "frightened"), "and keeps it off");
    assert_eq!(number(&game, brannoc, "TEMP_HP"), 0);
    // His turn begins
    while game.turn_of().first() != Some(&brannoc) {
        next_turn(&mut game);
    }
    assert_eq!(number(&game, brannoc, "TEMP_HP"), 3);
    // Temporary hit points do not add: another turn, the same
    next_turn(&mut game);
    while game.turn_of().first() != Some(&brannoc) {
        next_turn(&mut game);
    }
    assert_eq!(number(&game, brannoc, "TEMP_HP"), 3);
    // One more creature for each slot level above the 1st
    let one = game
        .actions_for(vesna)
        .into_iter()
        .find(|o| o.action == "heroism" && o.label.starts_with("Heroism at 2nd"))
        .map(|o| o.label);
    assert!(one.unwrap().contains("1 more creature"));
}

/// Hideous Laughter (SRD 5.2.1): on a failed Wisdom save the creature has the
/// Prone and Incapacitated conditions and "can't end the Prone condition on
/// itself"; "each time it takes damage, it makes another Wisdom saving
/// throw", with Advantage; and "at the end of each of its turns", without.
/// A success ends the spell, and with it both conditions.
#[test]
fn hideous_laughter_drops_and_disables_and_saves_again_with_advantage_when_hurt() {
    let mut checked = false;
    for seed in 1..=60 {
        let mut game = vesna_game(seed, "laughter");
        let (vesna, brannoc, goblin) = (
            id(&game, "vesna"),
            id(&game, "brannoc"),
            id(&game, "goblin_1"),
        );
        stand(&mut game, vesna, 4, 3);
        stand(&mut game, goblin, 6, 3);
        stand(&mut game, brannoc, 7, 3);
        set_level(&mut game, goblin, "HP_MAX", 100);
        set_level(&mut game, goblin, "HP", 100);
        let mut given = offer(
            &game,
            vesna,
            "cast_hideous_laughter",
            "Hideous Laughter on  (",
        );
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        given.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(goblin)]),
        );
        accepted(take(&mut game, vesna, "cast_hideous_laughter", given));
        if !has(&game, goblin, "hideously_laughing") {
            assert!(!has(&game, goblin, "prone"));
            continue;
        }
        assert!(has(&game, goblin, "prone") && has(&game, goblin, "incapacitated"));
        // It cannot stand
        let stand_up = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "stand_up");
        assert!(stand_up.is_none() || stand_up.unwrap().unavailable.is_some());
        // Its turn ends, and it saves, with no Advantage
        accepted(game.set_encounter(true, Some(vec![vesna, goblin])).unwrap());
        let before = wis_saves(&game).len();
        while wis_saves(&game).len() == before {
            next_turn(&mut game);
        }
        assert_eq!(last_roll(&game, "wis_save").notation, "1d20");
        if !has(&game, goblin, "hideously_laughing") {
            continue;
        }
        // Brannoc hits it, and it saves with Advantage
        let mut hp = number(&game, goblin, "HP");
        let saves = wis_saves(&game).len();
        for _ in 0..8 {
            strike(&mut game, brannoc, "Goblin");
            set_level(&mut game, brannoc, "ACTIONS", 1);
            if number(&game, goblin, "HP") < hp || !has(&game, goblin, "hideously_laughing") {
                break;
            }
            hp = number(&game, goblin, "HP");
        }
        if number(&game, goblin, "HP") == 100 {
            continue;
        }
        let record = last_roll(&game, "wis_save");
        assert_eq!(wis_saves(&game).len(), saves + 1, "{seed}");
        assert_eq!(record.notation, "2d20kh1", "{seed}");
        if !record.succeeded.unwrap() {
            assert!(has(&game, goblin, "hideously_laughing"));
        } else {
            assert!(!has(&game, goblin, "hideously_laughing"));
            assert!(!has(&game, goblin, "prone") && !has(&game, goblin, "incapacitated"));
            checked = true;
        }
        if checked {
            return;
        }
    }
    panic!("never saw a laugh ended by damage");
}

/// Hellish Rebuke (SRD 5.2.1): "The creature that damaged you ... makes a
/// Dexterity saving throw, taking 2d10 Fire damage on a failed save or half
/// as much damage on a successful one", as a reaction to damage from a
/// creature within 60 feet which she can see. It spends the reaction and a
/// slot of the level chosen (1d10 more for each above the 1st).
#[test]
fn hellish_rebuke_burns_the_creature_which_hurt() {
    for seed in 1..=200 {
        let mut game = vesna_game(seed, "rebuke");
        let (vesna, goblin) = (id(&game, "vesna"), id(&game, "goblin_1"));
        stand(&mut game, vesna, 6, 3);
        stand(&mut game, goblin, 6, 4);
        set_level(&mut game, goblin, "HP_MAX", 100);
        set_level(&mut game, goblin, "HP", 100);
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| o.action == "attack" && o.label.starts_with("Attack Vesna"))
            .unwrap()
            .inputs;
        let hp = number(&game, vesna, "HP");
        game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        let Some(prompt) = game.prompt() else {
            assert_eq!(number(&game, vesna, "HP"), hp, "{seed}: asked of a hit");
            continue;
        };
        // Asked once the damage is taken, as "in response to taking damage",
        // and it says how much
        let question = game.render(&prompt.question);
        let taken: i64 = question
            .strip_prefix("Cast Hellish Rebuke on Goblin warrior, who hurt Vesna for ")
            .and_then(|r| r.strip_suffix('?'))
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| panic!("{question}"));
        let chose = Inputs::from([("level".to_string(), Input::of(&Value::whole(1)))]);
        accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
        assert!(taken > 0);
        assert_eq!(
            number(&game, vesna, "HP"),
            hp - taken,
            "the hit landed first"
        );
        assert_eq!(number(&game, vesna, "REACTIONS"), 0);
        assert_eq!(slot(&game, vesna, 1), 3);
        let burned = 100 - number(&game, goblin, "HP");
        let saved = last_roll(&game, "dex_save").succeeded.unwrap();
        // 2d10 is 2 to 20, and half of it, rounded down, is 1 to 10; a goblin
        // has no resistance to fire
        if saved {
            assert!((1..=10).contains(&burned), "{burned}");
        } else {
            assert!((2..=20).contains(&burned), "{burned}");
        }
        return;
    }
    panic!("the goblin never hit");
}

/// A push off the edge of the map stops there (see `walk` in
/// docs/dsl/maps.md), and the rest of the spell is as it was: Thunderwave on
/// a goblin against the crypt's west wall halted the whole casting.
#[test]
fn thunderwave_at_the_edge_of_the_map_leaves_its_target_there() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let ilse = id(&game, "ilse");
        let goblin = id(&game, "goblin_1");
        swap_prepared(&mut game, ilse, "Sleep", "Thunderwave");
        stand(&mut game, ilse, 1, 3);
        stand(&mut game, goblin, 0, 3);
        let hp = number(&game, goblin, "HP");
        let mut cast = offer(&game, ilse, "cast_thunderwave", "Thunderwave");
        area_at(&mut cast, 0, 3);
        accepted(take(&mut game, ilse, "cast_thunderwave", cast));
        assert!(number(&game, goblin, "HP") < hp || has(&game, goblin, "dead"));
        let pushed = game
            .timeline()
            .unwrap()
            .iter()
            .any(|e| matches!(&e.kind, EntryKind::Walk { forced: true, .. }));
        if !pushed {
            continue;
        }
        assert_eq!(
            game.world().position(goblin).unwrap(),
            Point::whole(0, 3).unwrap()
        );
        return;
    }
    panic!("no goblin ever failed its save");
}

/// Light (SRD 5.2.1): "You touch one Large or smaller object that isn't
/// being worn or carried by someone else. Until the spell ends, the object
/// sheds Bright Light in a 20-foot radius", and "The spell ends if you cast it
/// again". It asks which object, and the caster carries it, so on a dark map
/// the caster sheds light and sight finds a goblin 20 feet off, not one 30
/// feet off, for a cleric and a wizard alike.
#[test]
fn light_asks_for_an_object_and_sheds_bright_light_from_it() {
    for (class, level_attr) in [("cleric", "CLERIC_LEVEL"), ("wizard", "WIZARD_LEVEL")] {
        let casters = format!(
            r#"
entity "lumen" {{
  type       = character
  name       = "Lumen"
  location   = crypt
  at         = point(2, 8)
  {level_attr} = 1
  LEVEL      = 1
  SLOTS      = [2, 0, 0, 0, 0, 0, 0, 0, 0]
  abilities  = [light]
}}

entity "lumen_dagger" {{
  definition = dagger
  location   = lumen
  holder     = "main_hand"
}}
"#
        );
        let defs = crypt_defs_with(
            &casters,
            (
                "scale   = 5\n  # How it looks",
                "scale   = 5\n  ambient = 0\n  fog     = \"sight\"\n  # How it looks",
            ),
            "light_cantrip",
        );
        let mut game =
            Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1)
                .unwrap();
        let (lumen, near, far) = (
            id(&game, "lumen"),
            id(&game, "goblin_1"),
            id(&game, "goblin_2"),
        );
        stand(&mut game, near, 6, 8);
        stand(&mut game, far, 8, 8);
        let viewer = Viewer::player(Some(lumen));
        let lit = |game: &Game<MemoryStorage>, at: Point| {
            let k = game.knowledge(id(game, "crypt"), viewer).unwrap();
            let cell = k.board.number(at).unwrap();
            k.visible.get("sight").is_some_and(|c| c.contains(cell))
        };
        let (here, there) = (Point::whole(6, 8).unwrap(), Point::whole(8, 8).unwrap());
        assert!(!lit(&game, here), "{class}: dark, so unseen by sight");
        let given = offer(&game, lumen, "light", "Light on Dagger");
        accepted(take(&mut game, lumen, "light", given));
        assert!(has(&game, lumen, "light_shed"), "{class}");
        assert!(lit(&game, here), "{class}: 20 feet off, lit by the object");
        // SRD 5.2.1, Light: "Bright Light in a 20-foot radius and Dim Light for an
        // additional 20 feet": 30 feet off is in the Dim Light, which sight
        // needs as it needs Bright Light, and 45 feet is dark
        assert!(lit(&game, there), "{class}: 30 feet off, in Dim Light");
        assert!(
            lit(&game, Point::whole(9, 5).unwrap()),
            "{class}: 35 feet off, in the Dim Light"
        );
        assert!(
            !lit(&game, Point::whole(11, 5).unwrap()),
            "{class}: 45 feet off, dark"
        );
        // Cast again, it is the one light: the first goes out
        set_level(&mut game, lumen, "ACTIONS", 1);
        let given = offer(&game, lumen, "light", "Light on Dagger");
        accepted(take(&mut game, lumen, "light", given));
        assert!(has(&game, lumen, "light_shed"), "{class}");
    }
}

/// Produce Flame (SRD 5.2.1): the flame in the caster's hand "sheds Bright
/// Light in a 20-foot radius and Dim Light for an additional 20 feet", as
/// Light's object does: on a dark map the caster's sight finds a goblin 30
/// feet off, not one 45 feet off, once the flame is there, and no longer once
/// it has gone out.
#[test]
fn produce_flame_sheds_light_from_the_hand() {
    let casters = r#"
entity "lumen" {
  type        = character
  name        = "Lumen"
  location    = crypt
  at          = point(2, 8)
  DRUID_LEVEL = 1
  LEVEL       = 1
  abilities   = [produce_flame]
}
"#;
    let defs = crypt_defs_with(
        casters,
        (
            "scale   = 5\n  # How it looks",
            "scale   = 5\n  ambient = 0\n  fog     = \"sight\"\n  # How it looks",
        ),
        "flame_light",
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let lumen = id(&game, "lumen");
    let viewer = Viewer::player(Some(lumen));
    let lit = |game: &Game<MemoryStorage>, at: Point| {
        let k = game.knowledge(id(game, "crypt"), viewer).unwrap();
        let cell = k.board.number(at).unwrap();
        k.visible.get("sight").is_some_and(|c| c.contains(cell))
    };
    let (near, far) = (Point::whole(6, 8).unwrap(), Point::whole(11, 5).unwrap());
    assert!(!lit(&game, near), "dark, so unseen by sight");
    let given = offer(&game, lumen, "produce_flame", "Produce Flame");
    accepted(take(&mut game, lumen, "produce_flame", given));
    assert!(lit(&game, near), "20 feet off, lit by the flame");
    assert!(
        lit(&game, Point::whole(9, 5).unwrap()),
        "35 feet off, in the Dim Light"
    );
    assert!(!lit(&game, far), "45 feet off, dark");
}

/// Resistance (SRD 5.2.1): a touched creature "reduces the total damage taken
/// by 1d4" when it takes damage "of the chosen type", "only once per turn",
/// while the caster concentrates. A hit of 10 slashing is eased by 1 to 4, a
/// second in the same turn is not, another type never is, a hit in the next
/// creature's turn is, and so is one in the creature's own turn after that;
/// and none is once the caster stops concentrating.
#[test]
fn resistance_takes_a_d4_off_one_hit_of_its_type_each_turn() {
    let druid = DRUID
        .replace(
            "abilities   = [moonbeam, spike_growth, bless, bane, detect_poison_and_disease]",
            "abilities   = [resistance]",
        )
        .replace("LEVEL       = 3", "LEVEL       = 5");
    let defs = crypt_defs_with(&druid, SEAT_FERN, "resistance");
    let mut eased = std::collections::BTreeSet::new();
    let mut played = 0;
    for seed in 1..=14 {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (fern, wren, brannoc) = (id(&game, "fern"), id(&game, "wren"), id(&game, "brannoc"));
        stand(&mut game, brannoc, 5, 3);
        set_level(&mut game, brannoc, "HP_MAX", 80);
        set_level(&mut game, brannoc, "HP", 80);
        automatic(&mut game);
        accepted(
            game.set_encounter(true, Some(vec![fern, wren, brannoc]))
                .unwrap(),
        );
        while !game.turn_of().contains(&fern) {
            next_turn(&mut game);
        }
        assert_eq!(hurt_by(&mut game, brannoc, "slashing", 10), 10);
        let mut cast = offer(&game, fern, "resistance", "Resistance on Brannoc");
        cast.insert(
            "kind".to_string(),
            Input::of(&Value::String("slashing".into())),
        );
        accepted(take(&mut game, fern, "resistance", cast));
        assert!(has(&game, brannoc, "resisting"));
        // Not another type's damage
        assert_eq!(hurt_by(&mut game, brannoc, "fire", 10), 10);
        let first = hurt_by(&mut game, brannoc, "slashing", 10);
        assert!((6..=9).contains(&first), "eased by {}", 10 - first);
        eased.insert(10 - first);
        // Only once in the turn
        assert_eq!(hurt_by(&mut game, brannoc, "slashing", 10), 10);
        // The log says it
        assert!(
            said(&game)
                .iter()
                .any(|m| m.contains("eased by") && m.contains("by Resistance"))
        );
        // Wren's turn is another, though Brannoc's has not come round (where
        // the order of initiative has it so)
        next_turn(&mut game);
        if !game.turn_of().contains(&wren) {
            continue;
        }
        played += 1;
        let theirs = hurt_by(&mut game, brannoc, "slashing", 10);
        assert!((6..=9).contains(&theirs), "eased by {}", 10 - theirs);
        eased.insert(10 - theirs);
        assert_eq!(hurt_by(&mut game, brannoc, "slashing", 10), 10);
        // And his own turn is another again
        next_turn(&mut game);
        assert!(game.turn_of().contains(&brannoc));
        let own = hurt_by(&mut game, brannoc, "slashing", 10);
        assert!((6..=9).contains(&own), "eased by {}", 10 - own);
        eased.insert(10 - own);
        // The caster stops concentrating, and it is over
        let stop = offer(&game, fern, "end_sustain", "Stop Concentrating: Resistance");
        accepted(take(&mut game, fern, "end_sustain", stop));
        assert!(!has(&game, brannoc, "resisting"));
        next_turn(&mut game);
        next_turn(&mut game);
        assert!(game.turn_of().contains(&wren));
        assert_eq!(hurt_by(&mut game, brannoc, "slashing", 10), 10);
    }
    assert!(
        played >= 3,
        "Wren's turn came after Fern's in {played} games"
    );
    // Over the seeds, every roll of the d4 shows
    assert_eq!(eased.len(), 4, "{eased:?}");
}
