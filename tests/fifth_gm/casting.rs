//! Spells monsters and characters cast under the GM.

use super::*;

/// A spell the rules play for a character is played for a monster too, and
/// not left to the GM: every spell of a pattern's table, and Bless, Spirit
/// Guardians, Command, Cure Wounds, Healing Word, Hold Person, Misty Step,
/// Lesser Restoration, Magic Missile, Guiding Bolt, and the places of
/// spell_places.csv, is in a table of monster_spells.charmrpg, not monster_spells.csv,
/// and each of those rows names a spell of spells.csv and its pattern's row,
/// which the rules read by key in play, where `charming-rpg check` cannot.
#[test]
fn a_monster_casts_by_the_rules_each_spell_a_character_does() {
    let spells = plain_rows("spells/spells.csv");
    let spell = |key: &str| {
        spells
            .iter()
            .find(|s| s["id"] == key)
            .unwrap_or_else(|| panic!("no spell {key} in spells.csv"))
    };
    let pattern = |file: &str| -> Vec<String> {
        plain_rows(file)
            .into_iter()
            .map(|r| r["SPELL"].clone())
            .collect()
    };
    let monsters = plain_rows("monsters/monster_played_spells.csv");
    let guardians = plain_rows("monsters/monster_spirit_guardians.csv");
    for row in monsters.iter().chain(&guardians) {
        spell(&row["SPELL"]);
    }
    let of = |pattern: &str| -> Vec<&str> {
        monsters
            .iter()
            .filter(|r| r["PATTERN"] == pattern)
            .map(|r| r["SPELL"].as_str())
            .collect()
    };
    let by_hand = [
        ("bless", "bless"),
        ("sanctuary", "sanctuary"),
        ("invisibility", "invisibility"),
        ("command", "command"),
        ("heal", "cure_wounds"),
        ("heal", "healing_word"),
        ("hold_person", "hold_person"),
        ("ice_knife", "ice_knife"),
        ("misty_step", "misty_step"),
        ("lesser_restoration", "lesser_restoration"),
        ("dispel", "dispel_magic"),
        ("magic_missile", "magic_missile"),
        ("guiding_bolt", "guiding_bolt"),
        ("place", "moonbeam"),
        ("place", "darkness"),
        ("place", "fog_cloud"),
        ("spiritual_weapon", "spiritual_weapon"),
        ("scorching_ray", "scorching_ray"),
        ("sleep", "sleep"),
        ("fly", "fly"),
        ("wall", "wall_of_fire"),
        ("hazard", "insect_plague"),
        ("power_word_kill", "power_word_kill"),
        ("power_word_stun", "power_word_stun"),
    ];
    let mut played: Vec<String> = by_hand.iter().map(|(_, s)| s.to_string()).collect();
    played.push("spirit_guardians".to_string());
    assert!(guardians.iter().any(|r| r["SPELL"] == "spirit_guardians"));
    for (name, characters) in [
        ("attack", "spells/spell_attacks.csv"),
        ("save_target", "spells/spell_save_targets.csv"),
        ("save_area", "spells/spell_save_areas.csv"),
    ] {
        let theirs = pattern(characters);
        played.extend(theirs.iter().cloned());
        let spells = of(name);
        assert!(!spells.is_empty(), "{name}");
        for key in spells {
            assert!(
                theirs.iter().any(|s| s == key),
                "{key}, played as {name}, has no row in {characters}"
            );
        }
    }
    for (name, key) in by_hand {
        assert!(of(name).contains(&key), "{key} as {name}");
    }
    // Each is played by the action whose pattern it has: no pattern has none
    let text = std::fs::read_to_string(private("systems/fifth/monster_spells.charmrpg")).unwrap();
    for row in &monsters {
        let name = &row["PATTERN"];
        assert!(
            text.contains(&format!("each.PATTERN == \"{name}\"")),
            "no action plays the pattern {name}"
        );
    }
    let left: Vec<String> = plain_rows("monsters/monster_spells.csv")
        .into_iter()
        .filter(|r| played.contains(&r["SPELL"]))
        .map(|r| r["id"].clone())
        .collect();
    assert!(left.is_empty(), "left to the GM: {left:?}");
}

/// A mage's Invisibility, cast as a character's is (SRD 5.2.1): "A creature
/// you touch has the Invisible condition until the spell ends. The spell ends
/// early immediately after the target makes an attack roll", and another
/// source of the condition is left as it was.
#[test]
fn a_mages_invisibility_is_played_and_ends_as_it_attacks() {
    let mut game = crypt(1);
    let mage = bring(&mut game, "mage", 6, 4);
    let mut cast = offer(
        &game,
        mage,
        "mage_spellcasting_invisibility",
        "Cast Invisibility",
    );
    cast.insert("who".to_string(), Input::List(vec![Input::Entity(mage)]));
    accepted(take(
        &mut game,
        mage,
        "mage_spellcasting_invisibility",
        cast,
    ));
    assert!(has(&game, mage, "invisible"));
    assert!(has(&game, mage, "spell_invisible"));
    // Its attack ends the spell, with the condition it gave
    let wren = id(&game, "wren");
    stand(&mut game, wren, 7, 4);
    set_level(&mut game, mage, "ACTIONS", 1);
    let attack = game
        .actions_for(mage)
        .into_iter()
        .find(|o| o.unavailable.is_none() && o.label.starts_with("Unarmed strike on Wren"))
        .unwrap_or_else(|| panic!("{:?}", labels_of(&game, mage, "")));
    let mut given = attack.inputs.clone();
    given.insert("how".to_string(), Input::of(&Value::String("Punch".into())));
    let mut outcome = game
        .submit_as(Some(mage), &attack.action, &given, Answerer::Gm)
        .unwrap();
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(false, Answerer::Gm).unwrap();
    }
    assert!(!has(&game, mage, "spell_invisible"));
    assert!(!has(&game, mage, "invisible"));
}

/// A priest's Dispel Magic, played as a character's is (SRD 5.2.1): "Any
/// ongoing spell of level 3 or lower on the target ends." A mage's
/// Invisibility is a 2nd-level spell, so it goes, with the condition it gave.
#[test]
fn a_priests_dispel_magic_ends_a_spell_of_the_3rd_level_or_lower() {
    let mut game = crypt(1);
    let mage = bring(&mut game, "mage", 6, 4);
    let priest = bring(&mut game, "priest", 6, 5);
    let mut cast = offer(
        &game,
        mage,
        "mage_spellcasting_invisibility",
        "Cast Invisibility",
    );
    cast.insert("who".to_string(), Input::List(vec![Input::Entity(mage)]));
    accepted(take(
        &mut game,
        mage,
        "mage_spellcasting_invisibility",
        cast,
    ));
    assert!(has(&game, mage, "spell_invisible"));
    let name = game
        .actions_for(priest)
        .into_iter()
        .find(|o| o.label.starts_with("Cast Dispel Magic on mage"))
        .unwrap_or_else(|| panic!("{:?}", labels_of(&game, priest, "")));
    let outcome = take(&mut game, priest, &name.action, name.inputs);
    accepted(outcome);
    assert!(!has(&game, mage, "spell_invisible"));
    assert!(!has(&game, mage, "invisible"));
}

/// A stat block's Hold Person holds at the spell's own level, the 2nd, which a
/// priest's Dispel Magic reads, as it does a character's. A Frightened which
/// no spell gave, as a dragon's Frightful Presence, has no level, so the
/// priest leaves it be.
#[test]
fn a_priests_dispel_magic_ends_a_cultists_hold_person_and_leaves_a_fright() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let fanatic = bring(&mut game, "cultist_fanatic", 6, 4);
        let priest = bring(&mut game, "priest", 7, 4);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 6, 6);
        let mut cast = offer(
            &game,
            fanatic,
            "cultist_fanatic_spellcasting_hold_person",
            "Cast Hold Person (DC 12",
        );
        cast.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(brannoc)]),
        );
        accepted(take(
            &mut game,
            fanatic,
            "cultist_fanatic_spellcasting_hold_person",
            cast,
        ));
        if !has(&game, brannoc, "held") {
            continue;
        }
        start(&mut game, brannoc, "frightened");
        let name = game
            .actions_for(priest)
            .into_iter()
            .find(|o| o.label.starts_with("Cast Dispel Magic on Brannoc"))
            .unwrap_or_else(|| panic!("{:?}", labels_of(&game, priest, "")));
        accepted(take(&mut game, priest, &name.action, name.inputs));
        assert!(!has(&game, brannoc, "held"));
        assert!(!has(&game, brannoc, "paralyzed"));
        assert!(has(&game, brannoc, "frightened"));
        return;
    }
    panic!("Brannoc always saved");
}

/// A priest's Spirit Guardians, played as a character's is (SRD 5.2.1): the
/// spirits' zone around it, at its DC of 13, kept up by concentration, so
/// they go as it drops to 0 Hit Points, not 98 rounds after, as in the
/// session of 2026-12-05.
#[test]
fn a_priests_spirit_guardians_go_with_its_concentration() {
    let mut game = crypt(1);
    let priest = bring(&mut game, "priest", 6, 4);
    let cast = offer(
        &game,
        priest,
        "priest_spellcasting_spirit_guardians",
        "Cast Spirit Guardians (DC 13, 1/Day)",
    );
    accepted(take(
        &mut game,
        priest,
        "priest_spellcasting_spirit_guardians",
        cast,
    ));
    assert!(has(&game, priest, "spirit_guardians"));
    assert_eq!(number(&game, priest, "SPIRIT_DC"), 13);
    assert_eq!(number(&game, priest, "SPIRIT_DICE"), 3);
    assert!(
        messages(&game).contains(&"Protective spirits flit around priest.".to_string()),
        "{:?}",
        messages(&game)
    );
    let blow = BTreeMap::from([
        ("dice".to_string(), Value::String("10d10".into())),
        ("kind".to_string(), Value::String("force".into())),
    ]);
    accepted(game.run_command("deal_damage", &[priest], blow).unwrap());
    assert!(has(&game, priest, "dead"));
    assert!(!has(&game, priest, "spirit_guardians"));
}

/// A priest acolyte's Divine Aid casts Sanctuary as a character's is cast
/// (SRD 5.2.1): the creature warded, for a minute, with a save to make
/// before it attacks it, against the acolyte's DC of 12 (8, its Proficiency
/// Bonus 2 and its Wisdom modifier 2), which its stat block does not state.
#[test]
fn a_priest_acolytes_sanctuary_is_played_as_a_characters_is() {
    let mut game = crypt(1);
    let acolyte = bring(&mut game, "priest_acolyte", 6, 4);
    let mut ward = offer(
        &game,
        acolyte,
        "priest_acolyte_divine_aid_sanctuary",
        "Cast Sanctuary on",
    );
    ward.insert("target".to_string(), Input::Entity(acolyte));
    accepted(take(
        &mut game,
        acolyte,
        "priest_acolyte_divine_aid_sanctuary",
        ward,
    ));
    assert!(has(&game, acolyte, "sanctuary"));
    assert_eq!(number(&game, acolyte, "SANCTUARY_DC"), 12);
    // Brannoc's attack on it asks his Wisdom save first, against 12
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 5, 4);
    let given = offer(&game, brannoc, "attack", "Attack priest_acolyte");
    let given = Inputs::from([("target".to_string(), given["target"].clone())]);
    take(&mut game, brannoc, "attack", given);
    while game.prompt().is_some() {
        accepted(game.answer(false, Answerer::Player).unwrap());
    }
    let said = game.event_log().join("\n");
    assert!(said.contains("Sanctuary"), "{said}");
    assert!(said.contains("against 12"), "{said}");
}

/// A priest's Divine Aid casts Bless as a bonus action on up to three of its
/// side, kept up by concentration, and Healing Word on one, 2d4 and its
/// Wisdom modifier of 3 (SRD 5.2.1, Priest).
#[test]
fn a_priests_divine_aid_blesses_and_heals_by_the_rules() {
    let mut game = crypt(1);
    let priest = bring(&mut game, "priest", 6, 4);
    let goblin = id(&game, "goblin_1");
    let mut bless = offer(
        &game,
        priest,
        "priest_divine_aid_bless",
        "Cast Bless (DC 13, bonus action, 3/Day)",
    );
    bless.insert(
        "who".to_string(),
        Input::List(vec![Input::Entity(priest), Input::Entity(goblin)]),
    );
    accepted(take(&mut game, priest, "priest_divine_aid_bless", bless));
    assert!(has(&game, priest, "blessed") && has(&game, goblin, "blessed"));
    assert_eq!(number(&game, priest, "BONUS_ACTIONS"), 0);

    let hurt = Edit::Set {
        entity: goblin,
        attribute: "HP".into(),
        value: Value::whole(1),
    };
    game.edit(hurt, None).unwrap();
    let again = Edit::Set {
        entity: priest,
        attribute: "BONUS_ACTIONS".into(),
        value: Value::whole(1),
    };
    game.edit(again, None).unwrap();
    let heal = offer(
        &game,
        priest,
        "priest_divine_aid_healing_word",
        "Cast Healing Word on Goblin warrior (",
    );
    accepted(take(
        &mut game,
        priest,
        "priest_divine_aid_healing_word",
        heal,
    ));
    let healing = last_roll(&game, "healing");
    assert_eq!(healing.parts[0].dice, "2d4");
    assert_eq!(part_of(&game, "healing", "plus"), 3);
    assert!(number(&game, goblin, "HP") >= 6);
}

/// A mage's Fireball (level 4 version, SRD 5.2.1, Mage) is the pattern's:
/// every creature in the burst saves with Dexterity against the stat
/// block's DC of 14, for 9d6 fire damage, a die more than the 3rd level's.
#[test]
fn a_mages_fireball_is_played_by_the_area_pattern() {
    let mut game = crypt(1);
    let mage = bring(&mut game, "mage", 9, 4);
    let mut given = offer(
        &game,
        mage,
        "mage_spellcasting_fireball",
        "Cast Fireball at level 4 (DC 14,",
    );
    given.insert(
        "area".to_string(),
        Input::Area {
            area: Point::whole(2, 5).unwrap(),
            shape: None,
            version: None,
        },
    );
    accepted(take(&mut game, mage, "mage_spellcasting_fireball", given));
    assert_eq!(last_roll(&game, "damage").parts[0].dice, "9d6");
    let saves = saves_with(&game, "dex_save");
    assert!(saves.len() >= 3, "{saves:?}");
    assert!(
        messages(&game)
            .iter()
            .any(|m| m.ends_with("against 14.") && m.starts_with("Brannoc")),
        "{:?}",
        messages(&game)
    );
}

/// A mage in its own Fireball is caught as a character is, and the GM is
/// asked first.
#[test]
fn a_mage_in_its_own_fireball_is_caught() {
    let mut game = crypt(1);
    let mage = bring(&mut game, "mage", 9, 4);
    let before = number(&game, mage, "HP");
    let action = "mage_spellcasting_fireball";
    let mut given = offer(&game, mage, action, "Cast Fireball at level 4 (DC 14,");
    let at = Point::whole(9, 4).unwrap();
    let area = game
        .area_for(mage, action, at, Viewer::gm(Some(mage)), &given)
        .unwrap()
        .unwrap();
    let ask = area.ask.unwrap_or_default();
    assert!(
        ask.starts_with("mage, ") && ask.ends_with(" in the blast. Cast anyway?"),
        "{ask}"
    );
    let area = Input::Area {
        area: at,
        shape: None,
        version: None,
    };
    given.insert("area".to_string(), area);
    accepted(take(&mut game, mage, action, given));
    assert!(number(&game, mage, "HP") < before);
}

/// A druid's Thunderwave (SRD 5.2.1, Druid) is the area pattern's, as a
/// character's: a 15-foot Cube from the druid, a Constitution save against
/// the stat block's DC of 13, and one which fails pushed 10 feet away.
#[test]
fn a_druids_thunderwave_pushes_those_who_fail() {
    let (mut failed, mut held) = (false, false);
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let druid = bring(&mut game, "druid_npc", 4, 3);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 5, 3);
        let mut given = offer(
            &game,
            druid,
            "druid_npc_spellcasting_thunderwave",
            "Cast Thunderwave",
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
            druid,
            "druid_npc_spellcasting_thunderwave",
            given,
        ));
        let at = game.world().position(brannoc).unwrap();
        if saves_with(&game, "con_save").is_empty() {
            panic!("no save: {:?}", messages(&game));
        }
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

/// A green hag's Ray of Sickness (level 3 version) is a spell attack with
/// the stat block's +4, for 4d8 poison damage on a hit (2d8, and a die more
/// for each level above the 1st), and Poisoned.
#[test]
fn a_hags_ray_of_sickness_is_a_spell_attack_at_its_bonus() {
    for seed in 1..20 {
        let mut game = crypt(seed);
        let hag = bring(&mut game, "green_hag", 4, 4);
        let brannoc = id(&game, "brannoc");
        let given = offer(
            &game,
            hag,
            "green_hag_spellcasting_ray_of_sickness",
            "Cast Ray of Sickness at level 3 at Brannoc (DC 12, +4 to hit,",
        );
        accepted(take(
            &mut game,
            hag,
            "green_hag_spellcasting_ray_of_sickness",
            given,
        ));
        let said = messages(&game);
        let cast = said
            .iter()
            .find(|m| m.starts_with("green_hag casts Ray of Sickness at level 3 at Brannoc"))
            .unwrap_or_else(|| panic!("{said:?}"));
        // The d20 and the stat block's +4, as the Log says a roll
        assert!(cast.contains(" +4)"), "{cast}");
        if !cast.ends_with("A hit.") {
            continue;
        }
        assert_eq!(last_roll(&game, "damage").parts[0].dice, "4d8");
        assert!(has(&game, brannoc, "poisoned"));
        return;
    }
    panic!("the hag never hit");
}

/// A spell a monster casts which the GM applies, and which needs
/// concentration, starts it, as a character's does: a mage's Detect Magic
/// (its Fly was this test's until it was played, which starts concentration
/// by its own rules).
#[test]
fn a_monsters_spell_the_gm_applies_starts_its_concentration() {
    let mut game = crypt(1);
    let mage = bring(&mut game, "mage", 9, 4);
    let detect = offer(
        &game,
        mage,
        "mage_spellcasting_detect_magic",
        "Cast Detect Magic",
    );
    accepted(take(
        &mut game,
        mage,
        "mage_spellcasting_detect_magic",
        detect,
    ));
    assert!(has(&game, mage, "concentrating_on_spell"));
    let set = Edit::Set {
        entity: mage,
        attribute: "ACTIONS".into(),
        value: Value::whole(1),
    };
    game.edit(set, None).unwrap();
    let light = offer(&game, mage, "mage_spellcasting_light", "Cast Light");
    accepted(take(&mut game, mage, "mage_spellcasting_light", light));
    assert!(
        has(&game, mage, "concentrating_on_spell"),
        "Light needs none, and ends none"
    );
}

/// Tamsin with Command prepared, in place of Bless. Given with no class, it
/// is cast as its list's first class casts, a bard's Charisma: DC 11
const TAMSIN_COMMANDS: (&str, &str) = ("[bless, cure_wounds", "[command, cure_wounds");

/// Command (SRD 5.2.1), cast by Tamsin with a 2nd-level slot on two goblins:
/// each saves with Wisdom against her DC, and one which fails Halts on its
/// next turn, with no move, action or Bonus Action, until that turn ends.
/// Grovel knocks one Prone as well.
#[test]
fn command_halts_or_grovels_a_creature_which_fails_its_save() {
    let commander = || {
        let defs = crypt_defs_with("", TAMSIN_COMMANDS, "command");
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap()
    };
    let mut game = commander();
    let tamsin = id(&game, "tamsin");
    let goblins = ["goblin_1", "goblin_2"].map(|g| id(&game, g));
    // So the save fails
    for g in goblins {
        let set = Edit::Set {
            entity: g,
            attribute: "WIS_BASE".into(),
            value: Value::whole(1),
        };
        game.edit(set, None).unwrap();
    }
    let cast = |game: &mut Game<MemoryStorage>, word: &str| {
        let mut given = offer(game, tamsin, "command", "Command at 2nd level (DC 11)");
        given.insert(
            "targets".to_string(),
            Input::List(goblins.iter().map(|g| Input::Entity(*g)).collect()),
        );
        given.insert("word".to_string(), Input::of(&Value::String(word.into())));
        take(game, tamsin, "command", given)
    };
    accepted(cast(&mut game, "halt"));
    assert_eq!(slot(&game, tamsin, 2), 1);
    let said = messages(&game);
    assert!(
        said.contains(&"Tamsin casts Command at 2nd level: \"Halt!\"".to_string()),
        "{said:?}"
    );
    let failed: Vec<&EntityId> = goblins
        .iter()
        .filter(|g| has(&game, **g, "commanded_halt"))
        .collect();
    assert!(!failed.is_empty(), "{said:?}");
    for g in &failed {
        // The spell's level, for Dispel Magic
        assert_eq!(level_of(&game, **g, "commanded_halt"), Some(2));
        assert_eq!(number(&game, **g, "SPEED"), 0);
        assert_eq!(number(&game, **g, "ACTIONS"), 0);
        assert!(
            said.iter()
                .any(|m| m.contains("must Halt on its next turn")),
            "{said:?}"
        );
    }
    // Its next turn ends it
    let halted = *failed[0];
    accepted(
        game.set_encounter(true, Some(vec![tamsin, halted]))
            .unwrap(),
    );
    for _ in 0..3 {
        let now = game.turn_of();
        if !has(&game, halted, "commanded_halt") {
            break;
        }
        accepted(
            game.end_turn(now.first().copied(), Answerer::Player)
                .unwrap(),
        );
    }
    assert!(!has(&game, halted, "commanded_halt"));
    accepted(game.set_encounter(false, None).unwrap());

    // Grovel: Prone besides, which stays after the turn
    let mut game = commander();
    let set = Edit::Set {
        entity: goblins[0],
        attribute: "WIS_BASE".into(),
        value: Value::whole(1),
    };
    game.edit(set, None).unwrap();
    let mut given = offer(&game, tamsin, "command", "Command (DC 11)");
    given.insert(
        "targets".to_string(),
        Input::List(vec![Input::Entity(goblins[0])]),
    );
    given.insert(
        "word".to_string(),
        Input::of(&Value::String("grovel".into())),
    );
    accepted(take(&mut game, tamsin, "command", given));
    assert!(
        has(&game, goblins[0], "commanded_grovel"),
        "{:?}",
        messages(&game)
    );
    assert!(has(&game, goblins[0], "prone"));
    assert_eq!(number(&game, goblins[0], "ACTIONS"), 0);
}

/// A cult fanatic's Command (DC 12) is the same spell, from its stat block,
/// with no slot: Brannoc saves with Wisdom against 12.
#[test]
fn a_cult_fanatic_commands_by_its_dc() {
    let mut game = crypt(1);
    let fanatic = bring(&mut game, "cultist_fanatic", 4, 4);
    let brannoc = id(&game, "brannoc");
    let mut given = offer(
        &game,
        fanatic,
        "cultist_fanatic_spellcasting_command",
        "Cast Command on",
    );
    given.insert(
        "targets".to_string(),
        Input::List(vec![Input::Entity(brannoc)]),
    );
    given.insert("word".to_string(), Input::of(&Value::String("drop".into())));
    accepted(take(
        &mut game,
        fanatic,
        "cultist_fanatic_spellcasting_command",
        given,
    ));
    let said = messages(&game);
    assert!(
        said.iter()
            .any(|m| m.starts_with("Brannoc ") && m.ends_with("against 12.")
                || m.contains("against 12. Brannoc must Drop")),
        "{said:?}"
    );
    assert_eq!(saves_with(&game, "wis_save").len(), 1);
}

/// Ilse with Mind Spike in her spellbook, in place of Hold Person
const ILSE_MIND_SPIKE: (&str, &str) = ("[misty_step, hold_person]", "[misty_step, mind_spike]");

/// Mind Spike needs concentration, "Concentration, up to 1 hour" (SRD
/// 5.2.1), with no condition to hold it, so casting it starts it, as for a
/// spell the GM applies.
#[test]
fn mind_spike_starts_concentration_with_no_condition_to_hold() {
    let defs = crypt_defs_with("", ILSE_MIND_SPIKE, "mind_spike");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let ilse = id(&game, "ilse");
    let goblin = id(&game, "goblin_1");
    swap_prepared(&mut game, ilse, "Burning Hands", "Mind Spike");
    let mut given = offer(&game, ilse, "cast_mind_spike", "Mind Spike");
    given.insert("level".to_string(), Input::of(&Value::whole(2)));
    given.insert(
        "targets".to_string(),
        Input::List(vec![Input::Entity(goblin)]),
    );
    accepted(take(&mut game, ilse, "cast_mind_spike", given));
    assert!(has(&game, ilse, "concentrating_on_spell"));
}

/// SRD 5.2.1's Sacred Flame, Magic Missile, Command, Hold Person and Healing
/// Word say "a creature that you can see": a creature behind a wall is not a
/// target, though another of the party sees it and shares it.
#[test]
fn a_spell_which_needs_sight_is_not_aimed_through_a_wall() {
    let mut game = crypt(1);
    let (tamsin, brannoc) = (id(&game, "tamsin"), id(&game, "brannoc"));
    let captain = bring(&mut game, "bandit_captain", 12, 1);
    // The Crypt's wall at x = 9 runs from y = 0 to 3: Brannoc is beside the
    // captain, Tamsin behind the wall
    stand(&mut game, brannoc, 11, 1);
    stand(&mut game, tamsin, 6, 1);
    let aimed = |game: &Game<MemoryStorage>| {
        labels(game, tamsin, "sacred_flame")
            .iter()
            .any(|l| l.starts_with("Sacred Flame on bandit_captain"))
    };
    assert!(!aimed(&game), "behind the wall");
    // Past the gap she sees it herself
    stand(&mut game, tamsin, 6, 5);
    assert!(aimed(&game), "in the open");
    let _ = captain;
}

/// Fifth's system with one file of it changed, in a directory of the
/// target's own (with the themes and tile sets beside it), the rest linked
/// to the real ones.
fn fifth_with_file(file: &str, text: &str, name: &str) -> std::path::PathBuf {
    let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fifth_{name}"));
    let _ = std::fs::remove_dir_all(&root);
    let dir = root.join("systems/fifth");
    std::fs::create_dir_all(&dir).unwrap();
    for beside in ["themes", "tilesets"] {
        std::os::unix::fs::symlink(private(beside), root.join(beside)).unwrap();
    }
    // `file` is a path in the system's folder, such as "monsters/x.csv": the
    // folder it is in is made and linked entry by entry, the rest linked whole
    let (folder, name) = file.split_once('/').unwrap_or(("", file));
    let link = |from: &std::path::Path, to: &std::path::Path| {
        std::os::unix::fs::symlink(from, to).unwrap();
    };
    for entry in std::fs::read_dir(private("systems/fifth")).unwrap() {
        let entry = entry.unwrap();
        let from = entry.path();
        let to = dir.join(entry.file_name());
        if entry.file_name() == name && folder.is_empty() {
            std::fs::write(to, text).unwrap();
        } else if entry.file_name() == folder && !folder.is_empty() {
            std::fs::create_dir_all(&to).unwrap();
            for inner in std::fs::read_dir(&from).unwrap() {
                let inner = inner.unwrap();
                let inner_to = to.join(inner.file_name());
                if inner.file_name() == name {
                    std::fs::write(inner_to, text).unwrap();
                } else {
                    link(&inner.path(), &inner_to);
                }
            }
        } else {
            link(&from, &to);
        }
    }
    dir
}

/// The kinds of damage the spirits of a priest's Spirit Guardians dealt, as
/// the Timeline says.
fn spirit_kinds(game: &Game<MemoryStorage>) -> Vec<String> {
    let mut kinds = Vec::new();
    for e in game.timeline().unwrap().iter() {
        let text = format!("{:?}", e.kind);
        if !text.contains("zone_save") {
            continue;
        }
        for kind in ["radiant", "necrotic"] {
            if text.contains(&format!("kind = \\\"{kind}\\\""))
                && !kinds.contains(&kind.to_string())
            {
                kinds.push(kind.to_string());
            }
        }
    }
    kinds
}

fn priest_casts_guardians(game: &mut Game<MemoryStorage>) {
    let priest = bring(game, "priest", 6, 4);
    let brannoc = id(game, "brannoc");
    stand(game, brannoc, 6, 3);
    let cast = offer(
        game,
        priest,
        "priest_spellcasting_spirit_guardians",
        "Cast Spirit Guardians",
    );
    accepted(take(
        game,
        priest,
        "priest_spellcasting_spirit_guardians",
        cast,
    ));
}

/// A creature's Spirit Guardians deal Radiant damage if it is good or
/// neutral, Necrotic if evil (SRD 5.2.1, Spirit Guardians), and a monster's
/// alignment is its stat block's: the Priest, Neutral, deals radiant, and an
/// evil priest necrotic.
#[test]
fn a_monsters_spirit_guardians_are_necrotic_when_its_stat_block_is_evil() {
    let mut game = crypt(1);
    priest_casts_guardians(&mut game);
    assert_eq!(spirit_kinds(&game), ["radiant"]);

    let file = std::fs::read_to_string(private(
        "systems/fifth/monsters/monster_spirit_guardians.csv",
    ))
    .unwrap();
    assert!(file.contains(",13,0,false,"));
    let evil = fifth_with_file(
        "monsters/monster_spirit_guardians.csv",
        &file.replace(",13,0,false,", ",13,0,true,"),
        "evil_priest",
    );
    let defs = charming_rpg_dsl::load_game(&evil, &private("scenarios/fifth_crypt"))
        .unwrap_or_else(|f| panic!("{}", f.render()));
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    priest_casts_guardians(&mut game);
    assert_eq!(spirit_kinds(&game), ["necrotic"]);
}

/// `monster_casts` reads every table of the spells monsters cast, those with
/// a COVERS column. One left out would offer its spells twice, by the rules
/// and as the GM's, and cast them with no components for Slow to fail.
#[test]
fn monster_casts_reads_every_table_of_monsters_spells() {
    let mut tables = Vec::new();
    let mut body = String::new();
    for file in ["monster_spells.charmrpg", "monster_powers.charmrpg"] {
        let text = std::fs::read_to_string(private("systems/fifth").join(file)).unwrap();
        for block in text.split("\n}\n") {
            if let Some((_, table)) = block.split_once("\ntable \"")
                && table.contains("column \"COVERS\"")
            {
                tables.push(table.split('"').next().unwrap().to_string());
            }
            if let Some((_, function)) = block.split_once("\nfunction \"monster_casts\"") {
                body = function.to_string();
            }
        }
    }
    let mut read: Vec<String> = body
        .split("table.")
        .skip(1)
        .map(|t| {
            t.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect()
        })
        .collect();
    tables.sort();
    read.sort();
    assert!(!tables.is_empty());
    assert_eq!(read, tables);
}

/// Each monster which casts Spirit Guardians has EVIL as its stat block's
/// alignment says, which monsters.csv gives in its type line.
#[test]
fn each_monsters_spirit_guardians_say_whether_its_alignment_is_evil() {
    let monsters = std::fs::read_to_string(private("systems/fifth/monsters/monsters.csv")).unwrap();
    let guardians = plain_rows("monsters/monster_spirit_guardians.csv");
    assert!(!guardians.is_empty());
    for row in guardians {
        let power = &row["POWER"];
        let covers = &row["COVERS"];
        let line = monsters
            .lines()
            .find(|l| l.contains(&format!(";{covers};")) || l.contains(&format!(";{power}")))
            .unwrap_or_else(|| panic!("no monster casts {power}"));
        let alignment = line.rsplit(", ").next().unwrap().trim_end_matches('"');
        assert_eq!(
            row["EVIL"] == "true",
            alignment.contains("Evil"),
            "{power}: {alignment}"
        );
    }
}

/// A priest's Divine Aid is one pool of three a day (SRD 5.2.1, Priest:
/// "Divine Aid (3/Day). The priest casts Bless, Dispel Magic, Healing Word,
/// or Lesser Restoration"): any three casts of its four spells, not three of
/// each, and each says whose pool it is.
#[test]
fn a_priests_divine_aid_is_one_pool_of_three() {
    let mut game = crypt(1);
    let priest = bring(&mut game, "priest", 6, 4);
    let goblin = id(&game, "goblin_1");
    let bonus = |game: &mut Game<MemoryStorage>| {
        let again = Edit::Set {
            entity: priest,
            attribute: "BONUS_ACTIONS".into(),
            value: Value::whole(1),
        };
        game.edit(again, None).unwrap();
    };
    for action in [
        "priest_divine_aid_bless",
        "priest_divine_aid_healing_word",
        "priest_divine_aid_dispel_magic",
        "priest_divine_aid_lesser_restoration",
    ] {
        let said = labels(&game, priest, action);
        assert!(
            said.iter()
                .all(|l| l.ends_with("3/Day) from Divine Aid, one pool")),
            "{action}: {said:?}"
        );
    }
    let mut bless = offer(&game, priest, "priest_divine_aid_bless", "Cast Bless");
    bless.insert("who".to_string(), Input::List(vec![Input::Entity(goblin)]));
    accepted(take(&mut game, priest, "priest_divine_aid_bless", bless));
    bonus(&mut game);
    let heal = offer(
        &game,
        priest,
        "priest_divine_aid_healing_word",
        "Cast Healing Word",
    );
    accepted(take(
        &mut game,
        priest,
        "priest_divine_aid_healing_word",
        heal,
    ));
    bonus(&mut game);
    let dispel = offer(
        &game,
        priest,
        "priest_divine_aid_dispel_magic",
        "Cast Dispel Magic",
    );
    accepted(take(
        &mut game,
        priest,
        "priest_divine_aid_dispel_magic",
        dispel,
    ));
    // The three are spent, by whichever spells: Lesser Restoration, offered
    // as an ally beside it has a condition it ends, is refused
    bonus(&mut game);
    stand(&mut game, goblin, 6, 5);
    start(&mut game, goblin, "poisoned");
    let rest = offer(
        &game,
        priest,
        "priest_divine_aid_lesser_restoration",
        "Cast Lesser Restoration",
    );
    assert!(!matches!(
        take(
            &mut game,
            priest,
            "priest_divine_aid_lesser_restoration",
            rest
        ),
        Outcome::Accepted { .. }
    ));
}

/// A cultist fanatic's Hold Person, played as a character's is (SRD 5.2.1):
/// a Humanoid within 60 feet saves against the stat block's DC 12, and held,
/// is paralyzed while the fanatic concentrates, saving again against 12 as
/// each of its turns ends.
#[test]
fn a_cultist_fanatics_hold_person_holds_by_its_dc() {
    for seed in 1..=40 {
        let mut game = crypt(seed);
        let fanatic = bring(&mut game, "cultist_fanatic", 6, 4);
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 6, 6);
        let mut cast = offer(
            &game,
            fanatic,
            "cultist_fanatic_spellcasting_hold_person",
            "Cast Hold Person (DC 12",
        );
        cast.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(brannoc)]),
        );
        accepted(take(
            &mut game,
            fanatic,
            "cultist_fanatic_spellcasting_hold_person",
            cast,
        ));
        assert!(
            messages(&game)
                .iter()
                .any(|m| m == "cultist_fanatic speaks a word of binding at Brannoc."),
            "{:?}",
            messages(&game)
        );
        if !has(&game, brannoc, "held") {
            continue;
        }
        assert!(has(&game, brannoc, "paralyzed"));
        assert!(
            messages(&game)
                .iter()
                .any(|m| m.starts_with("Brannoc freezes") && m.ends_with("against 12.")),
            "{:?}",
            messages(&game)
        );
        // His turn ends, and he strains against the fanatic's DC
        accepted(
            game.set_encounter(true, Some(vec![brannoc, fanatic]))
                .unwrap(),
        );
        let before = saves_with(&game, "wis_save").len();
        while saves_with(&game, "wis_save").len() == before {
            let whose = game.turn_of()[0];
            accepted(game.end_turn(Some(whose), Answerer::Gm).unwrap());
        }
        let strained = messages(&game)
            .into_iter()
            .rev()
            .find(|m| m.starts_with("Brannoc strains against the spell"))
            .unwrap();
        let save = last_roll(&game, "wis_save");
        assert_eq!(
            save.succeeded.unwrap(),
            !has(&game, brannoc, "held"),
            "{strained}"
        );
        return;
    }
    panic!("Brannoc always held the save");
}

/// A druid's Moonbeam, played as a character's is: the beam at a point in
/// range, with the stat block's DC of 13, kept up by its concentration, which
/// it moves with a Magic action as a character does.
#[test]
fn a_druids_moonbeam_is_placed_and_moved() {
    let mut game = crypt(1);
    let druid = bring(&mut game, "druid_npc", 6, 4);
    let mut cast = offer(
        &game,
        druid,
        "druid_npc_spellcasting_moonbeam",
        "Cast Moonbeam (DC 13",
    );
    cast.insert(
        "there".to_string(),
        Input::Point {
            point: Point::whole(3, 3).unwrap(),
            version: None,
        },
    );
    accepted(take(
        &mut game,
        druid,
        "druid_npc_spellcasting_moonbeam",
        cast,
    ));
    let beam = game
        .world()
        .things()
        .find(|e| e.definition.as_deref() == Some("moonbeam_beam"))
        .map(|e| e.id)
        .expect("a moonbeam");
    assert_eq!(game.attribute(beam, "OWNER").unwrap(), Value::Entity(druid));
    assert_eq!(number(&game, beam, "DC"), 13);
    assert_eq!(number(&game, beam, "LEVEL"), 2);
    set_level(&mut game, druid, "ACTIONS", 1);
    let mut moved = offer(&game, druid, "move_moonbeam", "Move the moonbeam");
    moved.insert(
        "to".to_string(),
        Input::Point {
            point: Point::whole(4, 3).unwrap(),
            version: None,
        },
    );
    accepted(take(&mut game, druid, "move_moonbeam", moved));
}

/// A mage's Misty Step, a priest's Lesser Restoration, a night hag's Magic
/// Missile at the 4th level and a bronze dragon's Guiding Bolt at the 2nd,
/// each played as a character's is, with the stat block's numbers.
#[test]
fn monsters_cast_misty_step_lesser_restoration_magic_missile_and_guiding_bolt() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    // Misty Step: a Bonus Action, to an empty place within 30 feet
    let mage = bring(&mut game, "mage", 6, 4);
    let mut step = offer(&game, mage, "mage_misty_step_misty_step", "Cast Misty Step");
    step.insert(
        "there".to_string(),
        Input::Point {
            point: Point::whole(8, 4).unwrap(),
            version: None,
        },
    );
    accepted(take(&mut game, mage, "mage_misty_step_misty_step", step));
    assert_eq!(game.world().position(mage), Point::whole(8, 4));
    // Lesser Restoration: a goblin beside the priest is poisoned no more
    let priest = bring(&mut game, "priest", 2, 6);
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 2, 7);
    start(&mut game, goblin, "poisoned");
    let mut restore = offer(
        &game,
        priest,
        "priest_divine_aid_lesser_restoration",
        "Cast Lesser Restoration on Goblin warrior",
    );
    restore.insert(
        "condition".to_string(),
        Input::Value {
            value: Value::block(charming_rpg_dsl::model::BlockKind::Status, "poisoned"),
        },
    );
    accepted(take(
        &mut game,
        priest,
        "priest_divine_aid_lesser_restoration",
        restore,
    ));
    assert!(!has(&game, goblin, "poisoned"));
    // Magic Missile at the 4th level: six darts, each 1d4 + 1 force
    let hag = bring(&mut game, "night_hag", 9, 6);
    set_level(&mut game, wren, "HP_MAX", 100);
    set_level(&mut game, wren, "HP", 100);
    let mut darts = offer(
        &game,
        hag,
        "night_hag_spellcasting_magic_missile",
        "Cast Magic Missile at level 4",
    );
    darts.insert(
        "darts".to_string(),
        Input::List(vec![Input::Entity(wren); 6]),
    );
    accepted(take(
        &mut game,
        hag,
        "night_hag_spellcasting_magic_missile",
        darts,
    ));
    let lost = 100 - number(&game, wren, "HP");
    assert!((12..=30).contains(&lost), "{lost}");
    // Guiding Bolt at the 2nd level: +10 to hit, 5d6 radiant, and outlined
    let dragon = bring(&mut game, "adult_bronze_dragon", 12, 6);
    let mut hit = false;
    for _ in 0..20 {
        set_level(&mut game, dragon, "ACTIONS", 1);
        let bolt = offer(
            &game,
            dragon,
            "adult_bronze_dragon_spellcasting_guiding_bolt",
            "Cast Guiding Bolt at level 2 at Wren",
        );
        let hp = number(&game, wren, "HP");
        accepted(take(
            &mut game,
            dragon,
            "adult_bronze_dragon_spellcasting_guiding_bolt",
            bolt,
        ));
        let attack = last_roll(&game, "attack");
        assert_eq!(last_bonus(&game, "attack"), 10);
        if attack.succeeded == Some(true) {
            let lost = hp - number(&game, wren, "HP");
            assert!((5..=60).contains(&lost), "{lost}");
            assert!(has(&game, wren, "outlined"));
            hit = true;
            break;
        }
        set_level(&mut game, wren, "HP", 100);
    }
    assert!(hit, "the dragon never hit");
}

/// A cultist fanatic's Spiritual Weapon (SRD 5.2.1) is played as a
/// character's is, with the stat block's numbers: a bonus action, a force
/// floating within 60 feet for as long as it concentrates, and a bonus action
/// on its later turns to swing it at a creature within 5 feet of it, at +4 to
/// hit for 1d8 + 2 force (Wisdom 14).
#[test]
fn a_cultist_fanatics_spiritual_weapon_swings_at_its_numbers() {
    let mut game = crypt(1);
    let fanatic = bring(&mut game, "cultist_fanatic", 8, 4);
    let wren = id(&game, "wren");
    stand(&mut game, wren, 4, 4);
    set_level(&mut game, wren, "HP_MAX", 200);
    set_level(&mut game, wren, "HP", 200);
    let action = "cultist_fanatic_spiritual_weapon_spiritual_weapon";
    let mut cast = offer(
        &game,
        fanatic,
        action,
        "Cast Spiritual Weapon (DC 12, +4 to hit, bonus action, 2/Day)",
    );
    cast.insert(
        "there".to_string(),
        Input::Point {
            point: Point::whole(5, 4).unwrap(),
            version: None,
        },
    );
    accepted(take(&mut game, fanatic, action, cast));
    let weapons = |g: &Game<MemoryStorage>| {
        g.world()
            .entities
            .iter()
            .filter(|e| e.definition.as_deref() == Some("spiritual_weapon_token"))
            .count()
    };
    assert_eq!(weapons(&game), 1);
    assert_eq!(number(&game, fanatic, "BONUS_ACTIONS"), 0);
    let (mut hits, mut missed) = (0, 0);
    for _ in 0..30 {
        set_level(&mut game, fanatic, "BONUS_ACTIONS", 1);
        let hp = number(&game, wren, "HP");
        let swing = offer(
            &game,
            fanatic,
            "swing_spiritual_weapon",
            "Spiritual weapon strikes Wren",
        );
        accepted(take(&mut game, fanatic, "swing_spiritual_weapon", swing));
        assert_eq!(last_bonus(&game, "attack"), 4);
        let lost = hp - number(&game, wren, "HP");
        if lost > 0 {
            assert!((3..=18).contains(&lost), "{lost}");
            hits += 1;
        } else {
            missed += 1;
        }
    }
    assert!(hits > 0 && missed > 0, "{hits} hits, {missed} misses");
    // Further from it than it moves, 20 feet, and then reaches, there is no swing
    stand(&mut game, wren, 12, 6);
    set_level(&mut game, fanatic, "BONUS_ACTIONS", 1);
    let strikes = labels(&game, fanatic, "swing_spiritual_weapon");
    assert!(!strikes.iter().any(|l| l.contains("Wren")), "{strikes:?}");
}

/// "You can immediately make one melee spell attack against one creature within
/// 5 feet of the force" (SRD 5.2.1, Spiritual Weapon): a cultist fanatic's
/// strikes as it is cast, at the stat block's +4.
#[test]
fn a_cultist_fanatics_spiritual_weapon_strikes_as_it_is_cast() {
    let mut game = crypt(1);
    let fanatic = bring(&mut game, "cultist_fanatic", 8, 4);
    let wren = id(&game, "wren");
    stand(&mut game, wren, 4, 4);
    let action = "cultist_fanatic_spiritual_weapon_spiritual_weapon";
    let mut cast = offer(&game, fanatic, action, "Cast Spiritual Weapon");
    let point = Point::whole(5, 4).unwrap();
    let there = Input::Point {
        point,
        version: None,
    };
    cast.insert("there".to_string(), there);
    cast.insert("target".to_string(), Input::List(vec![Input::Entity(wren)]));
    accepted(take(&mut game, fanatic, action, cast));
    let said = game.event_log();
    assert!(
        said.iter()
            .any(|l| l.contains("The spiritual weapon swings at Wren")),
        "{said:?}"
    );
    assert_eq!(last_bonus(&game, "attack"), 4);
}

/// A red dragon's Scorching Ray (SRD 5.2.1, Scorching Ray: "three fiery
/// rays", "Make a ranged spell attack for each ray. On a hit, the target takes
/// 2d6 Fire damage", "one more ray for each slot level above 2"), played as a
/// character's is, with the stat block's numbers: an adult's three rays at
/// +12, and an ancient's "(level 3 version)" four at +15, each its own attack.
#[test]
fn a_red_dragons_scorching_ray_hurls_its_rays_at_its_bonus() {
    for (dragon, label, rays, bonus) in [
        ("adult_red_dragon", "Cast Scorching Ray", 3, 12),
        ("ancient_red_dragon", "Cast Scorching Ray at level 3", 4, 15),
    ] {
        let mut game = crypt(1);
        let wren = id(&game, "wren");
        stand(&mut game, wren, 7, 4);
        set_level(&mut game, wren, "HP_MAX", 500);
        set_level(&mut game, wren, "HP", 500);
        let them = bring(&mut game, dragon, 3, 4);
        let action = format!("{dragon}_spellcasting_scorching_ray");
        let mut given = offer(&game, them, &action, label);
        given.insert(
            "rays".to_string(),
            Input::List(vec![Input::Entity(wren); rays + 1]),
        );
        let refused = game
            .submit_as(Some(them), &action, &given, Answerer::Gm)
            .unwrap();
        assert!(
            !matches!(refused, Outcome::Accepted { .. }),
            "{dragon} hurled {} rays",
            rays + 1
        );
        let mut given = offer(&game, them, &action, label);
        given.insert(
            "rays".to_string(),
            Input::List(vec![Input::Entity(wren); rays]),
        );
        let before = game.timeline().unwrap().len();
        accepted(take(&mut game, them, &action, given));
        let attacks = game.timeline().unwrap()[before..]
            .iter()
            .filter(|e| {
                matches!(&e.kind, EntryKind::Roll { record, .. }
                    if record.tags.iter().any(|t| t == "attack"))
            })
            .count();
        assert_eq!(attacks, rays, "{dragon}");
        assert_eq!(last_bonus(&game, "attack"), bonus, "{dragon}");
        let lost = 500 - number(&game, wren, "HP");
        assert!((1..=rays as i64 * 24).contains(&lost), "{dragon}: {lost}");
    }
}

/// A couatl's and an oni's Sleep (SRD 5.2.1, Sleep: Wisdom save or
/// Incapacitated until the end of its next turn, then the save again or
/// Unconscious), played as a character's is, at the stat block's DC, 15 and
/// 13: the first save, and the second as the round passes, which says no DC,
/// so it is held to the DC by what it rolled, and one roll lands on each side.
#[test]
fn a_couatls_and_an_onis_sleep_put_a_foe_to_sleep_at_the_stat_blocks_dc() {
    for (monster, dc) in [("couatl", 15), ("oni", 13)] {
        let action = format!("{monster}_spellcasting_sleep");
        let (mut slept, mut near_miss, mut near_hold) = (false, false, false);
        for seed in 1..=300 {
            let mut game = crypt(seed);
            let wren = id(&game, "wren");
            stand(&mut game, wren, 8, 4);
            let caster = bring(&mut game, monster, 3, 4);
            let mut given = offer(&game, caster, &action, "Cast Sleep");
            given.insert(
                "burst".to_string(),
                Input::Area {
                    area: Point::whole(8, 4).unwrap(),
                    shape: None,
                    version: None,
                },
            );
            accepted(take(&mut game, caster, &action, given));
            let first = messages(&game)
                .into_iter()
                .find(|l| l.starts_with("Wren"))
                .unwrap_or_default();
            assert!(first.contains(&format!("against {dc}")), "{first}");
            if !has(&game, wren, "drowsy") {
                continue;
            }
            assert_eq!(level_of(&game, wren, "drowsy"), Some(1));
            // The round passes: the second save, at the same DC
            game.advance_time(1).unwrap();
            let line = messages(&game)
                .into_iter()
                .find(|l| l.starts_with("Wren shakes off") || l.starts_with("Wren falls asleep"))
                .unwrap();
            let total: i64 = line
                .split_once(": ")
                .unwrap()
                .1
                .split_once(' ')
                .unwrap()
                .0
                .parse()
                .unwrap();
            assert_eq!(
                line.contains("shakes off"),
                total >= dc,
                "{monster}: {line}"
            );
            near_miss |= total == dc - 1;
            near_hold |= total == dc;
            slept |= has(&game, wren, "asleep");
            if slept && near_miss && near_hold {
                break;
            }
        }
        assert!(slept, "{monster} never put Wren to sleep");
        assert!(near_miss && near_hold, "{monster}: {near_miss} {near_hold}");
    }
}

/// A mage's Fly (SRD 5.2.1, Fly: "You touch a willing creature. For the
/// duration, the target gains a Fly Speed of 60 feet and can hover"), played
/// as a character's is: cast on itself, it flies at 60 feet and can rise, and
/// it is the mage's one cast a day.
#[test]
fn a_mages_fly_gives_it_a_fly_speed_of_60_feet() {
    let mut game = crypt(1);
    let mage = bring(&mut game, "mage", 6, 4);
    assert_eq!(number(&game, mage, "FLY_SPEED"), 0);
    let mut given = offer(&game, mage, "mage_spellcasting_fly", "Cast Fly");
    given.insert("who".to_string(), Input::List(vec![Input::Entity(mage)]));
    accepted(take(&mut game, mage, "mage_spellcasting_fly", given));
    assert!(has(&game, mage, "flying"));
    assert_eq!(level_of(&game, mage, "flying"), Some(3));
    assert_eq!(number(&game, mage, "FLY_SPEED"), 60);
    // Its one use a day is spent
    set_level(&mut game, mage, "ACTIONS", 1);
    let spent = game
        .actions_for(mage)
        .into_iter()
        .find(|o| o.action == "mage_spellcasting_fly")
        .and_then(|o| o.unavailable);
    assert!(spent.is_some(), "Fly is cast again");
}

/// A dryad's Charm Monster (SRD 5.2.1, Charm Monster: a Wisdom save, the
/// target Charmed on a failure; the stat block: "lasts 24 hours"), played as
/// a character's is at the stat block's DC of 14, for 24 hours, 14,400
/// rounds, not the spell's hour.
#[test]
fn a_dryads_charm_monster_charms_a_foe_for_a_day_at_the_stat_blocks_dc() {
    for seed in 1..=60 {
        let mut game = crypt(seed);
        let (dryad, brannoc) = (bring(&mut game, "dryad", 3, 4), id(&game, "brannoc"));
        stand(&mut game, brannoc, 6, 4);
        let action = "dryad_spellcasting_charm_monster";
        let mut given = offer(&game, dryad, action, "Cast Charm Monster on");
        given.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(brannoc)]),
        );
        accepted(take(&mut game, dryad, action, given));
        let first = messages(&game)
            .into_iter()
            .find(|l| l.starts_with("Brannoc"))
            .unwrap_or_default();
        assert!(first.contains("against 14"), "{first}");
        if !has(&game, brannoc, "charmed") {
            continue;
        }
        accepted(game.advance_time_sure(1000).unwrap());
        assert!(
            has(&game, brannoc, "charmed"),
            "still charmed after an hour"
        );
        accepted(game.advance_time_sure(9000).unwrap());
        accepted(game.advance_time_sure(4500).unwrap());
        assert!(!has(&game, brannoc, "charmed"), "free after the day");
        return;
    }
    panic!("Brannoc always held the save");
}

/// A night hag's Phantasmal Killer, played as a character's is (SRD 5.2.1: 4d10
/// Psychic damage, Disadvantage on ability checks and attack rolls, and a
/// Wisdom save at the end of each of the target's turns, which ends it on a
/// success) at the stat block's DC 14, for a spell the same row serves.
#[test]
fn a_night_hags_phantasmal_killer_is_played_at_the_stat_blocks_dc() {
    for seed in 1..=60 {
        let mut game = crypt(seed);
        let (hag, brannoc) = (bring(&mut game, "night_hag", 3, 4), id(&game, "brannoc"));
        stand(&mut game, brannoc, 6, 4);
        set_level(&mut game, brannoc, "HP_MAX", 500);
        set_level(&mut game, brannoc, "HP", 500);
        let action = "night_hag_spellcasting_phantasmal_killer";
        let mut given = offer(&game, hag, action, "Cast Phantasmal Killer on");
        given.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(brannoc)]),
        );
        accepted(take(&mut game, hag, action, given));
        let first = messages(&game)
            .into_iter()
            .find(|l| l.starts_with("Brannoc"))
            .unwrap_or_default();
        assert!(first.contains("against 14"), "{first}");
        assert_eq!(last_roll(&game, "damage").notation, "4d10");
        if !has(&game, brannoc, "phantasmal_terror") {
            continue;
        }
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String("Athletics".into())),
            ("dc".to_string(), Value::whole(1)),
        ]);
        accepted(ask_and_answer(&mut game, "check", brannoc, args));
        assert_eq!(
            last_roll(&game, "check").flags.get("disadvantage").copied(),
            Some(1)
        );
        return;
    }
    panic!("Brannoc always held the save");
}

/// A lich's Finger of Death at its DC 20: 7d8 + 30 Necrotic damage, and a
/// Humanoid it kills is left to the GM to raise as the lich's Zombie, which a
/// monster cannot command in the rules.
#[test]
fn a_liches_finger_of_death_deals_its_damage_and_reminds_the_gm_of_the_zombie() {
    let mut game = crypt(1);
    let (lich, commoner) = (
        bring(&mut game, "lich", 3, 4),
        bring(&mut game, "commoner", 6, 4),
    );
    // On the party's side, so a foe of the lich
    let side = game.attribute(id(&game, "brannoc"), "SIDE").unwrap();
    game.edit(
        Edit::Set {
            entity: commoner,
            attribute: "SIDE".into(),
            value: side,
        },
        None,
    )
    .unwrap();
    let action = "lich_spellcasting_finger_of_death";
    let mut given = offer(&game, lich, action, "Cast Finger of Death on");
    given.insert(
        "targets".to_string(),
        Input::List(vec![Input::Entity(commoner)]),
    );
    accepted(take(&mut game, lich, action, given));
    assert_eq!(last_roll(&game, "damage").notation, "7d8");
    assert!(has(&game, commoner, "dead"), "{:?}", game.event_log());
    let reminded = game.timeline().unwrap().iter().any(|e| {
        matches!(&e.kind, EntryKind::Reminded { note } if note.contains("rises as a Zombie, which follows lich's verbal orders"))
    });
    assert!(reminded, "{:?}", game.event_log());
}

/// A lich's Power Word Kill and a glabrezu's Power Word Stun, played as a
/// character's are (SRD 5.2.1: "If the target has 100 Hit Points or fewer, it
/// dies"; "If the target has 150 Hit Points or fewer, it has the Stunned
/// condition"), with no save to begin with, at the stat blocks' DCs for the
/// Stunned target's own.
#[test]
fn a_liches_power_word_kill_and_a_glabrezus_power_word_stun_go_by_hit_points() {
    let word = |monster: &str, action: &str, label: &str, hit_points: i64| {
        let mut game = crypt(1);
        let (caster, brannoc) = (bring(&mut game, monster, 3, 4), id(&game, "brannoc"));
        stand(&mut game, brannoc, 6, 4);
        set_level(&mut game, brannoc, "HP_MAX", 300);
        set_level(&mut game, brannoc, "HP", hit_points);
        let given = offer(&game, caster, action, label);
        accepted(take(&mut game, caster, action, given));
        (game, brannoc)
    };
    let kill = "lich_spellcasting_power_word_kill";
    let (game, brannoc) = word("lich", kill, "Cast Power Word Kill on", 100);
    assert!(has(&game, brannoc, "dead"), "{:?}", game.event_log());
    assert_eq!(number(&game, brannoc, "HP"), 0);
    let (game, brannoc) = word("lich", kill, "Cast Power Word Kill on", 250);
    assert!(!has(&game, brannoc, "dead"));
    let hurt = 250 - number(&game, brannoc, "HP");
    let rolled: i64 = last_roll(&game, "damage")
        .total
        .to_string()
        .parse()
        .unwrap();
    assert_eq!(last_roll(&game, "damage").notation, "12d12");
    assert_eq!(hurt, rolled);

    let stun = "glabrezu_spellcasting_power_word_stun";
    let (game, brannoc) = word("glabrezu", stun, "Cast Power Word Stun on", 150);
    assert!(has(&game, brannoc, "stunned"), "{:?}", game.event_log());
    assert_eq!(number(&game, brannoc, "HP"), 150);
    let (game, brannoc) = word("glabrezu", stun, "Cast Power Word Stun on", 151);
    assert!(!has(&game, brannoc, "stunned"));
    assert_eq!(number(&game, brannoc, "SPEED"), 0, "Speed 0");
}

/// An efreeti's Wall of Fire and a mummy lord's Insect Plague, cast at the 7th
/// level of their version, played as a character's are, with the stat blocks'
/// DC 16 and 17: the wall of 8d8 (5d8, and 1d8 for each level above the 4th),
/// the swarm of 6d10 (4d10, and 1d10 for each level above the 5th).
#[test]
fn an_efreetis_wall_of_fire_and_a_mummy_lords_insect_plague_are_cast_at_their_level() {
    let mut game = crypt(1);
    let efreeti = bring(&mut game, "efreeti", 3, 4);
    let action = "efreeti_spellcasting_wall_of_fire";
    let mut given = offer(&game, efreeti, action, "Cast Wall of Fire");
    for (name, at) in [("from", (5, 2)), ("to", (5, 5))] {
        given.insert(
            name.to_string(),
            Input::Point {
                point: Point::whole(at.0, at.1).unwrap(),
                version: None,
            },
        );
    }
    given.insert(
        "side".to_string(),
        Input::List(vec![Input::of(&Value::whole(1))]),
    );
    accepted(take(&mut game, efreeti, action, given));
    let wall = game
        .world()
        .things()
        .find(|e| e.definition.as_deref() == Some("wall_of_fire_wall"))
        .map(|e| e.id)
        .expect("a wall of fire");
    assert_eq!(
        game.attribute(wall, "OWNER").unwrap(),
        Value::Entity(efreeti)
    );
    assert_eq!(number(&game, wall, "DC"), 16);
    assert_eq!(number(&game, wall, "LEVEL"), 7);

    let mut game = crypt(1);
    let lord = bring(&mut game, "mummy_lord", 3, 4);
    let action = "mummy_lord_spellcasting_insect_plague";
    let mut given = offer(&game, lord, action, "Cast Insect Plague");
    given.insert(
        "there".to_string(),
        Input::Point {
            point: Point::whole(8, 4).unwrap(),
            version: None,
        },
    );
    accepted(take(&mut game, lord, action, given));
    let swarm = game
        .world()
        .things()
        .find(|e| e.definition.as_deref() == Some("insect_plague_area"))
        .map(|e| e.id)
        .expect("a swarm of locusts");
    assert_eq!(game.attribute(swarm, "OWNER").unwrap(), Value::Entity(lord));
    assert_eq!(number(&game, swarm, "DC"), 17);
    assert_eq!(number(&game, swarm, "LEVEL"), 7);
    assert_eq!(number(&game, swarm, "DICE_COUNT"), 6);
    assert_eq!(number(&game, swarm, "DICE_SIDES"), 10);
}

/// An oni's Charm Person takes a Humanoid only too (SRD 5.2.1): Wren, and not
/// Wren as a Fey.
#[test]
fn an_onis_charm_person_takes_only_a_humanoid() {
    for (kind, takes) in [("humanoid", true), ("fey", false)] {
        let mut game = crypt(1);
        let wren = id(&game, "wren");
        stand(&mut game, wren, 5, 4);
        let oni = bring(&mut game, "oni", 3, 4);
        let set = Edit::Set {
            entity: wren,
            attribute: "KIND".into(),
            value: Value::List(vec![Value::String(kind.into())]),
        };
        game.edit(set, None).unwrap();
        let mut cast = offer(&game, oni, "oni_spellcasting_charm_person", "");
        cast.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(wren)]),
        );
        let outcome = game
            .submit_as(
                Some(oni),
                "oni_spellcasting_charm_person",
                &cast,
                Answerer::Gm,
            )
            .unwrap();
        assert_eq!(
            !matches!(outcome, Outcome::Rejected { .. }),
            takes,
            "{kind}: {outcome:?}"
        );
    }
}
