//! Spells learnt, prepared, replaced, and had from more than one source.

use super::*;

fn a_warlock() -> Maker {
    a_warlock_with("armor_of_shadows")
}

/// A 1st level warlock whose one invocation is the one given.
fn a_warlock_with(invocation: &str) -> Maker {
    let mut m = Maker::new("Vex", 1);
    m.pick("class", &["warlock"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "CHA_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "STR_BASE",
    ]);
    m.pick("skills", &["skill_arcana", "skill_deception"]);
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    m.pick("invocations", &[invocation]);
    for (step, n) in [("cantrips", 2), ("known_spells", 2)] {
        let ids: Vec<String> = m.ids(step).into_iter().take(n).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        m.pick(step, &ids);
    }
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m
}

impl Maker {
    /// How many a step takes, as the level review says: at least and at most.
    fn counts(&self, step: &str) -> (u64, u64) {
        let view = draft::view(&self.game, &self.draft).unwrap();
        let step = view.steps.into_iter().find(|s| s.id == step).unwrap();
        (step.min.unwrap(), step.max.unwrap())
    }

    /// Chooses the first options of every step of the level which still
    /// has choices to make, and is not one the test chose: the least each
    /// takes.
    fn fill(&mut self, besides: &[&str]) {
        loop {
            let view = draft::view(&self.game, &self.draft).unwrap();
            let Some(step) = view.steps.iter().find(|s| {
                s.id != "review"
                    && !besides.contains(&s.id.as_str())
                    && !s.unfinished.is_empty()
                    && s.kind == draft::StepViewKind::Choose
            }) else {
                return;
            };
            let n = step.min.unwrap() as usize;
            let id = step.id.clone();
            let ids: Vec<String> = self
                .options(&id)
                .into_iter()
                .filter(|o| o.2.is_none())
                .map(|o| o.0)
                .take(n)
                .collect();
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            self.pick(&id, &ids);
        }
    }
}

/// The spells and cantrips of a finished character, as it lists them.
fn learnt(done: &Finished, kind: &str) -> Vec<String> {
    let mut spells: Vec<String> = held(done, kind).into_iter().map(String::from).collect();
    spells.sort_unstable();
    spells
}

/// A bard's, a sorcerer's and a warlock's Changing Your Prepared Spells (SRD
/// 5.2.1): "Whenever you gain a Bard level, you can replace one spell on
/// your list with another Bard spell for which you have spell slots", and
/// likewise a Sorcerer's and a Warlock's, and of a cantrip ("Whenever you
/// gain a Sorcerer level, you can replace one of your cantrips from this
/// feature with another Sorcerer cantrip of your choice"). The level review
/// asks which to forget, then takes one more in its place, so the list is
/// as long as the table says. A level which forgets none adds the table's
/// number, and a wizard's level has no such step: it changes prepared spells
/// after a Long Rest.
#[test]
fn a_bard_a_sorcerer_and_a_warlock_replace_a_spell_and_a_cantrip_on_gaining_a_level() {
    #[allow(clippy::type_complexity)]
    let classes: [(&str, Maker, &[(&str, &[&str])]); 3] = [
        ("bard", a_bard(), &[("hp_method", &["average_hp"])]),
        (
            "sorcerer",
            a_sorcerer(),
            &[
                ("metamagic", &["quickened_spell", "heightened_spell"]),
                ("hp_method", &["average_hp"]),
            ],
        ),
        ("warlock", a_warlock(), &[("hp_method", &["average_hp"])]),
    ];
    for (class, m, picks) in classes {
        let first = m.finish();
        let before_spells = learnt(&first, "spell");
        let before_cantrips = learnt(&first, "cantrip");
        let new_level = |picks: &[(&str, &[&str])]| {
            let mut level = Maker {
                game: m.game.clone(),
                draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
            };
            level.pick("class", &[class]);
            for (step, chosen) in picks {
                level.pick(step, chosen);
            }
            level
        };

        // Skipped, as "can" allows: the level adds what the table says
        let mut level = new_level(picks);
        assert!(
            level.steps().contains(&"replace_spell".to_string()),
            "{class}"
        );
        assert!(
            level.steps().contains(&"replace_cantrip".to_string()),
            "{class}"
        );
        let (adds, _) = level.counts("known_spells");
        assert_eq!(level.counts("known_spells"), (adds, adds), "{class}");
        level.fill(&[]);
        assert!(
            level.problems().is_empty(),
            "{class}: {:?}",
            level.problems()
        );
        let done = draft::finish(&m.game, &level.draft).unwrap();
        assert_eq!(
            learnt(&done, "spell").len(),
            before_spells.len() + adds as usize,
            "{class}"
        );
        assert_eq!(number(&done, "SPELL_CHANGES"), "0", "{class}");

        // Replaced: what it offers to forget is what she learnt, and the
        // spell goes, one more taking its place
        let mut level = new_level(picks);
        let sorted = |mut ids: Vec<String>| {
            ids.sort_unstable();
            ids
        };
        assert_eq!(sorted(level.ids("replace_spell")), before_spells, "{class}");
        assert_eq!(
            sorted(level.ids("replace_cantrip")),
            before_cantrips,
            "{class}"
        );
        let (forgets, takes) = (before_spells[0].clone(), before_cantrips[0].clone());
        level.pick("replace_spell", &[&forgets]);
        level.pick("replace_cantrip", &[&takes]);
        assert_eq!(
            level.counts("known_spells"),
            (adds + 1, adds + 1),
            "{class}"
        );
        assert!(
            level.short("known_spells").contains("in place of"),
            "{class}"
        );
        assert!(
            !level.problems().is_empty(),
            "{class}: the replacement is still to choose"
        );
        // One cannot forget two, nor what is not hers
        assert!(
            level
                .try_pick("replace_spell", &[&before_spells[0], &before_spells[1]])
                .is_err()
        );
        assert!(level.try_pick("replace_spell", &["fireball"]).is_err());
        // What she forgot cannot be taken back as its replacement, which
        // would be forgetting nothing
        for (step, gone) in [("known_spells", &forgets), ("cantrips", &takes)] {
            let again = level
                .options(step)
                .into_iter()
                .find(|o| o.0 == *gone)
                .unwrap();
            assert!(again.2.unwrap().contains("forgot"), "{class}");
            assert!(level.try_pick(step, &[gone]).is_err(), "{class}");
        }
        level.fill(&[]);
        assert!(
            level.problems().is_empty(),
            "{class}: {:?}",
            level.problems()
        );
        let done = draft::finish(&m.game, &level.draft).unwrap();
        let spells = learnt(&done, "spell");
        assert_eq!(
            spells.len(),
            before_spells.len() + adds as usize + 1 - 1,
            "{class}"
        );
        assert!(!spells.contains(&forgets), "{class}: {spells:?}");
        assert!(
            learnt(&done, "cantrip").iter().all(|c| *c != takes),
            "{class}"
        );
        assert_eq!(
            learnt(&done, "cantrip").len(),
            before_cantrips.len(),
            "{class}: one cantrip replaced, none added at 2nd level"
        );
        // The list is as long as the table says, and all of it prepared
        assert_eq!(prepared(&m, &done), spells.len(), "{class}");
        assert_eq!(number(&done, "SPELL_CHANGES"), "0", "{class}");
    }

    // Creating her at the first level is free: nothing to forget there
    let m = a_sorcerer();
    assert!(!m.steps().contains(&"replace_spell".to_string()));
    assert_eq!(number(&m.finish(), "SPELL_CHANGES"), "0");

    // A wizard's level has neither step
    let m = a_wizard();
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["wizard"]);
    assert!(!level.steps().contains(&"replace_spell".to_string()));
    assert!(!level.steps().contains(&"replace_cantrip".to_string()));
}

/// The same, gained in a world: the level's change forgets the spell on the
/// Timeline, and the spell which takes its place is prepared, as the table
/// says. A character made in a library gains its levels the same way, as the
/// level is worked out on the character either way.
#[test]
fn a_level_gained_in_a_world_forgets_the_replaced_spell_on_the_timeline() {
    let m = a_sorcerer();
    let done = m.finish();
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("novice").unwrap();
    world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(&m.draft),
            &[],
        )
        .unwrap();
    let spells_of = |world: &Game<MemoryStorage>| -> Vec<(String, bool)> {
        let mut spells: Vec<(String, bool)> = world
            .abilities_of(seat, Viewer::gm(None))
            .into_iter()
            .filter(|a| a.kind == "spell")
            .map(|a| (a.name, a.ready))
            .collect();
        spells.sort();
        spells
    };
    let had = spells_of(&world);
    assert_eq!(had.len(), 2, "{had:?}");
    assert!(had.iter().all(|s| s.1), "{had:?}");

    let made_from = world.seat_choices(seat).unwrap().made_from.clone();
    let game = world.definition().clone();
    let mut level = Maker {
        game: game.clone(),
        draft: edit::start_level(&game, &made_from, "novice", "Ilse", Some("crypt")).unwrap(),
    };
    level.pick("class", &["sorcerer"]);
    level.pick("metamagic", &["quickened_spell", "heightened_spell"]);
    level.pick("hp_method", &["average_hp"]);
    let forgets = level.ids("replace_spell")[0].clone();
    level.pick("replace_spell", &[&forgets]);
    level.fill(&[]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let change = edit::change(&game, &level.draft, &world.current_character(seat)).unwrap();
    assert!(change.can_apply(), "{change:?}");
    let applied = edit::AppliedEdit {
        at: 0,
        world: Some("crypt".into()),
        change,
    };
    let rolls = edit::rolled(&level.draft);
    let out = world
        .apply_character_edit(
            seat,
            "Level".into(),
            applied,
            edit::made_from(&level.draft),
            &rolls,
        )
        .unwrap();
    assert!(
        matches!(out, charming_rpg_engine::Outcome::Accepted { .. }),
        "{out:?}"
    );

    // Four spells for 2nd level, all prepared, and the forgotten one gone
    let now = spells_of(&world);
    assert_eq!(now.len(), 4, "{now:?}");
    assert!(now.iter().all(|s| s.1), "{now:?}");
    let name = |id: &str| draft::definition_name(&game, id);
    assert!(!now.iter().any(|s| s.0 == name(&forgets)), "{now:?}");
    let lost = world
        .timeline()
        .unwrap()
        .iter()
        .filter(|e| format!("{:?}", e.kind).starts_with("AbilityLost"))
        .count();
    assert_eq!(lost, 1);
    assert_eq!(
        world.current_character(seat).attributes["SPELL_CHANGES"],
        Value::whole(0)
    );
}

/// Seats a made character in The Crypt, gains a level of its class as the
/// GM approves it on the page, with these picks, and gives the spells the
/// character has afterwards, with whether each is ready.
fn spells_after_a_level_in_a_world(
    m: &Maker,
    class: &str,
    picks: &[(&str, &[&str])],
) -> Vec<(String, bool)> {
    let done = m.finish();
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("novice").unwrap();
    world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(&m.draft),
            &[],
        )
        .unwrap();
    let made_from = world.seat_choices(seat).unwrap().made_from.clone();
    let game = world.definition().clone();
    let mut level = Maker {
        game: game.clone(),
        draft: edit::start_level(&game, &made_from, "novice", "Ilse", Some("crypt")).unwrap(),
    };
    level.pick("class", &[class]);
    level.pick("hp_method", &["average_hp"]);
    for (step, chosen) in picks {
        level.pick(step, chosen);
    }
    level.fill(&[]);
    assert!(
        level.problems().is_empty(),
        "{:?} in {:?}",
        level.problems(),
        level.steps()
    );
    let change = edit::change(&game, &level.draft, &world.current_character(seat)).unwrap();
    assert!(change.can_apply(), "{change:?}");
    let applied = edit::AppliedEdit {
        at: 0,
        world: Some("crypt".into()),
        change,
    };
    let rolls = edit::rolled(&level.draft);
    let out = world
        .apply_character_edit(
            seat,
            "Level".into(),
            applied,
            edit::made_from(&level.draft),
            &rolls,
        )
        .unwrap();
    assert!(
        matches!(out, charming_rpg_engine::Outcome::Accepted { .. }),
        "{out:?}"
    );
    let mut spells: Vec<(String, bool)> = world
        .abilities_of(seat, Viewer::gm(None))
        .into_iter()
        .filter(|a| a.kind == "spell")
        .map(|a| (a.name, a.ready))
        .collect();
    spells.sort();
    spells
}

/// What a level's Prepared spells step chose is what is prepared once the
/// level is gained in a world, for a cleric, a druid and a wizard (SRD 5.2.1,
/// Changing Your Prepared Spells: the number prepared is the class table's,
/// and which are is the player's choice), not the first spells learnt.
#[test]
fn a_level_gained_in_a_world_prepares_what_the_step_chose() {
    let ready = |spells: &[(String, bool)]| -> Vec<String> {
        spells.iter().filter(|s| s.1).map(|s| s.0.clone()).collect()
    };
    let cleric = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let before = spells_after_a_level_in_a_world(&cleric, "cleric", &[("prepared", &["command"])]);
    let now = ready(&before);
    assert!(now.contains(&"Command".to_string()), "{now:?}");
    // Not the whole list, only as many as the table prepares
    assert!(
        before.iter().any(|s| !s.1),
        "a cleric knows more than it prepares: {before:?}"
    );
    let first = before.iter().filter(|s| s.1).count();
    let other = spells_after_a_level_in_a_world(&cleric, "cleric", &[("prepared", &["sanctuary"])]);
    let now = ready(&other);
    assert!(now.contains(&"Sanctuary".to_string()), "{now:?}");
    assert!(!now.contains(&"Command".to_string()), "{now:?}");
    assert_eq!(other.iter().filter(|s| s.1).count(), first);

    let mut druid = a_druid("magician");
    druid.pick("cantrips", &["druidcraft", "produce_flame", "guidance"]);
    druid.pick(
        "prepared",
        &[
            "animal_friendship",
            "cure_wounds",
            "faerie_fire",
            "thunderwave",
        ],
    );
    let spells = spells_after_a_level_in_a_world(&druid, "druid", &[("prepared", &["entangle"])]);
    let now = ready(&spells);
    assert!(now.contains(&"Entangle".to_string()), "{now:?}");
    assert_eq!(now.len(), 5, "{now:?}");
    assert!(now.contains(&"Thunderwave".to_string()), "{now:?}");

    // A wizard prepares one of the spells already in the book, not one of
    // the two it copies at the level
    let wizard = a_wizard();
    let spells = spells_after_a_level_in_a_world(
        &wizard,
        "wizard",
        &[
            ("spellbook", &["detect_magic", "comprehend_languages"]),
            ("scholar", &["skill_nature"]),
            ("prepared", &["feather_fall"]),
        ],
    );
    let now = ready(&spells);
    assert!(now.contains(&"Feather Fall".to_string()), "{now:?}");
    assert!(!now.contains(&"Detect Magic".to_string()), "{now:?}");
    assert!(
        !now.contains(&"Comprehend Languages".to_string()),
        "{now:?}"
    );
    assert!(now.contains(&"Magic Missile".to_string()), "{now:?}");
}

/// A skill or language an earlier step chose is had already at a later one,
/// as what the background gives is, and the other way about; and what a
/// step chose is not refused for being had (the Crypt's play-test in the
/// workshop). A spell is not: from another source, it is another spell.
#[test]
fn a_step_does_not_offer_again_what_another_step_chose() {
    // A human fighter's class skills, again at Skillful and Skilled
    let mut m = Maker::new("Brannoc", 1);
    m.pick("class", &["fighter"]);
    m.origin(
        "human",
        "soldier",
        ["DEX_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.pick("size", &["size_medium"]);
    m.pick("versatile", &["feat_skilled"]);
    m.pick("skills", &["skill_perception", "skill_survival"]);
    assert_eq!(
        unavailable(&m, "skillful", "skill_perception").as_deref(),
        Some("You have Perception already.")
    );
    assert_eq!(
        unavailable(&m, "skillful", "skill_athletics").as_deref(),
        Some("You have Athletics already.")
    );
    assert_eq!(unavailable(&m, "skills", "skill_perception"), None);
    m.pick("skillful", &["skill_insight"]);
    assert_eq!(unavailable(&m, "skillful", "skill_insight"), None);
    assert_eq!(
        unavailable(&m, "skills", "skill_insight").as_deref(),
        Some("You have Insight already.")
    );
    for skill in ["skill_insight", "skill_perception", "skill_survival"] {
        assert!(unavailable(&m, "skilled", skill).is_some(), "{skill}");
    }
    m.pick(
        "skilled",
        &["skill_arcana", "skill_history", "skill_stealth"],
    );
    assert!(
        !m.problems().iter().any(|p| p.contains("already")),
        "{:?}",
        m.problems()
    );

    // A rogue's languages, again at Thieves' Cant
    let mut m = Maker::new("Wren", 3);
    m.pick("class", &["rogue"]);
    m.origin(
        "human",
        "criminal",
        ["DEX_BG", "INT_BG"],
        "feat_alert",
        true,
    );
    m.pick("languages", &["elvish_tongue", "halfling_tongue"]);
    assert_eq!(
        unavailable(&m, "rogue_language", "elvish_tongue").as_deref(),
        Some("You know Elvish already.")
    );
    assert_eq!(unavailable(&m, "languages", "elvish_tongue"), None);
    m.pick("rogue_language", &["dwarvish_tongue"]);
    assert_eq!(unavailable(&m, "rogue_language", "dwarvish_tongue"), None);

    // A high elf wizard's cantrips, from her class and her lineage, are not
    // offered again by Magic Initiate, nor are the ones it chose by her
    // class: a cantrip has no once-a-day casting to gain. A spell from
    // another source is still a second spell
    let mut m = Maker::new("Ilse", 5);
    m.pick("class", &["wizard"]);
    m.origin(
        "elf",
        "sage",
        ["INT_BG", "CON_BG"],
        "feat_mi_wizard_int",
        true,
    );
    m.pick("lineage", &["high_elf"]);
    m.pick("origin_casting", &["casting_intelligence"]);
    assert!(!m.ids("cantrips").contains(&"prestidigitation".to_string()));
    m.pick("cantrips", &["fire_bolt", "ray_of_frost", "light"]);
    for cantrip in ["fire_bolt", "light", "prestidigitation"] {
        assert!(
            !m.ids("initiate_cantrips").contains(&cantrip.to_string()),
            "{cantrip}"
        );
    }
    assert!(
        m.ids("initiate_cantrips")
            .contains(&"mage_hand".to_string())
    );
    m.pick("initiate_cantrips", &["mage_hand", "minor_illusion"]);
    assert!(
        !m.problems().iter().any(|p| p.contains("already")),
        "{:?}",
        m.problems()
    );
}

/// A wizard's levels ask for what they add: the spells to prepare, which
/// may be among those learnt before and not prepared, and an Evoker's two
/// free Evocation spells; and the sheet shows the slots of each level.
#[test]
fn a_wizard_prepares_what_a_level_adds_and_an_evoker_copies_two_free_spells() {
    let m = a_wizard();
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &m.draft).unwrap(),
    };
    level.pick("class", &["wizard"]);
    level.pick("hp_method", &["average_hp"]);
    assert!(level.steps().contains(&"prepared".to_string()));
    assert!(!level.steps().contains(&"evocation_savant".to_string()));
    level.pick("spellbook", &["detect_magic", "comprehend_languages"]);
    level.pick("scholar", &["skill_nature"]);
    // One more: of the book, and not one prepared already
    let offered = level.ids("prepared");
    assert!(offered.contains(&"feather_fall".to_string()), "{offered:?}");
    assert!(offered.contains(&"detect_magic".to_string()), "{offered:?}");
    assert!(
        !offered.contains(&"magic_missile".to_string()),
        "{offered:?}"
    );
    level.pick("prepared", &["feather_fall"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let two = edit::made_from(&level.draft);
    let second = draft::finish(&m.game, &two).unwrap();
    // Five chosen and one always prepared come first, in order
    let spells = held(&second, "spell");
    assert!(spells[..6].contains(&"feather_fall"), "{spells:?}");
    assert!(!spells[..6].contains(&"detect_magic"), "{spells:?}");

    // 3rd: an Evoker, with its two free spells of the school, and one more
    // prepared
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &two).unwrap(),
    };
    level.pick("class", &["wizard"]);
    assert!(!level.steps().contains(&"evocation_savant".to_string()));
    level.pick("subclass", &["evoker"]);
    assert!(level.steps().contains(&"evocation_savant".to_string()));
    level.pick("spellbook", &["misty_step", "hold_person"]);
    let free = level.ids("evocation_savant");
    assert!(free.contains(&"scorching_ray".to_string()), "{free:?}");
    assert!(free.contains(&"shatter".to_string()), "{free:?}");
    assert!(!free.contains(&"magic_missile".to_string()), "{free:?}");
    assert!(!free.contains(&"misty_step".to_string()), "{free:?}");
    assert!(!free.contains(&"fireball".to_string()), "{free:?}");
    level.pick("evocation_savant", &["scorching_ray", "shatter"]);
    level.pick("prepared", &["misty_step"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let three = edit::made_from(&level.draft);
    let third = draft::finish(&m.game, &three).unwrap();
    let spells = held(&third, "spell");
    for has in ["scorching_ray", "shatter", "misty_step", "feather_fall"] {
        assert!(spells.contains(&has), "{has} not in {spells:?}");
    }
    assert!(spells[..7].contains(&"misty_step"), "{spells:?}");
    assert_eq!(number(&third, "XP"), "900");
    assert_eq!(number(&second, "XP"), "300");

    // The sheet in the maker shows 1st level slots above 1st level
    let sheet = draft::sheet(&m.game, &three, Some("spells"), true).unwrap();
    let tracks: Vec<String> = parts(&sheet)
        .into_iter()
        .filter_map(|p| match p {
            PartModel::Track { label, .. } => Some(label.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(tracks, ["1st level slots", "2nd level slots"], "{tracks:?}");
}

/// A cleric knows every cleric spell, and none is prepared until the
/// player prepares it: the draft does not guess which by the order they
/// were learnt, so the Spells line, the Casting box and the Prepared spells
/// step agree (A seventh play, 1, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn a_clerics_spells_are_prepared_only_once_chosen() {
    let mut m = Maker::new("Bramble", 5);
    m.pick("class", &["cleric"]);
    m.origin(
        "elf",
        "acolyte",
        ["INT_BG", "CHA_BG"],
        "feat_mi_cleric_wis",
        true,
    );
    m.pick("lineage", &["wood_elf"]);
    m.pick("keen_senses", &["skill_perception"]);
    m.array([
        "WIS_BASE", "STR_BASE", "CON_BASE", "INT_BASE", "CHA_BASE", "DEX_BASE",
    ]);
    let sheet = draft::sheet(&m.game, &m.draft, Some("spells"), false).unwrap();
    assert_eq!(stat(&sheet, "spells/casting/prepared"), "4");
    let ready: Vec<String> = abilities_on(&sheet, "spells/known/spells")
        .into_iter()
        .filter(|(_, r)| *r)
        .map(|(n, _)| n)
        .collect();
    assert!(ready.is_empty(), "{ready:?}");
    assert_eq!(abilities_on(&sheet, "spells/known/spells").len(), 15);
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    assert_eq!(
        row(&sheet, "attacks", "Spells"),
        "0 of 4 prepared, 2 slots: cast from Spells"
    );
    m.pick(
        "prepared",
        &["bless", "cure_wounds", "healing_word", "guiding_bolt"],
    );
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    assert_eq!(
        row(&sheet, "attacks", "Spells"),
        "4 of 4 prepared, 2 slots: cast from Spells"
    );
}

/// A rogue prepares no spells by a table, and a Magic Initiate spell is
/// always prepared (SRD 5.2.1): seated, it is ready, and the rogue is not
/// offered to prepare it, with "has 0 prepared already".
#[test]
fn a_rogues_magic_initiate_spell_is_ready_and_not_offered_to_prepare() {
    let mut m = Maker::new("Ilyra", 9);
    m.pick("class", &["rogue"]);
    m.origin(
        "elf",
        "sage",
        ["CON_BG", "INT_BG"],
        "feat_mi_wizard_int",
        false,
    );
    m.pick("lineage", &["high_elf"]);
    m.pick("origin_casting", &["casting_intelligence"]);
    m.pick("keen_senses", &["skill_perception"]);
    m.pick(
        "initiate_cantrips",
        &[
            &m.ids("initiate_cantrips")[0].clone(),
            &m.ids("initiate_cantrips")[1].clone(),
        ],
    );
    m.pick("initiate_spell", &["detect_magic"]);
    m.array([
        "DEX_BASE", "CON_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE", "STR_BASE",
    ]);
    m.pick("languages", &["goblin_tongue", "elvish_tongue"]);
    m.pick(
        "skills",
        &[
            "skill_acrobatics",
            "skill_insight",
            "skill_deception",
            "skill_investigation",
        ],
    );
    m.pick("expertise", &["skill_arcana", "skill_acrobatics"]);
    m.pick("masteries", &["mastery_shortsword", "mastery_shortbow"]);
    m.pick("rogue_language", &["undercommon_tongue"]);
    m.pick("weapon", &["shortsword"]);
    m.pick("more_weapons", &["shortbow", "dagger"]);
    m.pick("armour", &["studded_leather"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("novice").unwrap();
    world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(&m.draft),
            &[],
        )
        .unwrap();
    let spells: Vec<(String, bool)> = world
        .abilities_of(seat, Viewer::gm(None))
        .into_iter()
        .filter(|a| a.kind == "spell")
        .map(|a| (a.name, a.ready))
        .collect();
    assert_eq!(spells, [("Detect Magic".to_string(), true)]);
    assert!(
        world
            .actions_for(seat)
            .iter()
            .all(|o| o.action != "prepare_spell")
    );
}

/// A step offering spells of several levels lists them by level, cantrips
/// first and then the 1st, 2nd and on, as the SRD's lists are read: a
/// wizard's spellbook at 3rd level, a cleric's prepared spells at 5th, and a
/// bard's spells at 3rd, not by name alone.
#[test]
fn a_step_offering_spells_of_several_levels_lists_them_by_level() {
    let m = a_wizard();
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &m.draft).unwrap(),
    };
    level.pick("class", &["wizard"]);
    level.pick("hp_method", &["average_hp"]);
    level.pick("spellbook", &["detect_magic", "comprehend_languages"]);
    level.pick("scholar", &["skill_nature"]);
    level.pick("prepared", &["feather_fall"]);
    let two = edit::made_from(&level.draft);
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &two).unwrap(),
    };
    level.pick("class", &["wizard"]);
    // 3rd level wizards copy 1st and 2nd level spells
    assert!(level.ids("spellbook").len() > 12);
    assert_eq!(level.groups_met("spellbook"), ["1st level", "2nd level"]);
    let book = level.grouped("spellbook");
    let first_2nd = book
        .iter()
        .position(|(_, g)| g.as_deref() == Some("2nd level"))
        .unwrap();
    assert!(
        book[first_2nd..]
            .iter()
            .all(|(_, g)| g.as_deref() == Some("2nd level")),
        "{book:?}"
    );

    // A cleric prepares from 1st to 3rd level spells at 5th
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let two = gain_level(
        &m,
        &m.draft,
        &[("class", &["cleric"]), ("hp_method", &["average_hp"])],
    );
    let three = gain_level(&m, &two, &[("class", &["cleric"]), ("subclass", &["life"])]);
    let four = gain_level(
        &m,
        &three,
        &[
            ("class", &["cleric"]),
            ("cantrips", &["mending"]),
            ("feat", &["asi_wis_cha"]),
        ],
    );
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &four).unwrap(),
    };
    level.pick("class", &["cleric"]);
    assert_eq!(
        level.groups_met("prepared"),
        ["1st level", "2nd level", "3rd level"]
    );

    // A bard learns spells of its list at 3rd: 1st and 2nd level
    let mut m = Maker::new("Wyn", 1);
    m.pick("class", &["bard"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "CHA_BASE", "DEX_BASE", "CON_BASE", "WIS_BASE", "INT_BASE", "STR_BASE",
    ]);
    m.pick(
        "skills",
        &["skill_performance", "skill_persuasion", "skill_insight"],
    );
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    m.pick("class_tools", &["lute", "lyre", "flute"]);
    m.pick("cantrips", &["vicious_mockery", "light"]);
    m.pick(
        "known_spells",
        &["healing_word", "dissonant_whispers", "sleep", "heroism"],
    );
    let two = gain_level(
        &m,
        &m.draft,
        &[
            ("class", &["bard"]),
            ("expertise", &["skill_performance", "skill_persuasion"]),
            ("hp_method", &["average_hp"]),
            ("known_spells", &["thunderwave"]),
        ],
    );
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &two).unwrap(),
    };
    level.pick("class", &["bard"]);
    assert_eq!(level.groups_met("known_spells"), ["1st level", "2nd level"]);
}

/// Magic Initiate (Druid) and (Wizard), taken by a human fighter's
/// Versatile, as SRD 5.2.1's feat has it: "two cantrips of your choice from
/// the Cleric, Druid, or Wizard spell list", and a 1st level spell from the
/// same list, which "you can cast ... once without a spell slot". The steps
/// offer the chosen list's spells, say its name in capitals, and the spell
/// is cast once with no slot.
#[test]
fn versatiles_magic_initiate_druid_and_wizard_cast_their_spell_once_without_a_slot() {
    for (feat, list, cantrips, spell, other_list_spell, action) in [
        (
            "feat_mi_druid_wis",
            "Druid",
            ["druidcraft", "poison_spray"],
            "goodberry",
            "mage_armor",
            "cast_goodberry",
        ),
        (
            "feat_mi_wizard_int",
            "Wizard",
            ["mage_hand", "light"],
            "mage_armor",
            "goodberry",
            "mage_armor",
        ),
    ] {
        let mut m = Maker::new("Wren", 7);
        m.pick("class", &["fighter"]);
        m.origin(
            "human",
            "soldier",
            ["DEX_BG", "CON_BG"],
            "feat_savage_attacker",
            false,
        );
        m.pick("size", &["size_medium"]);
        assert!(m.ids("versatile").contains(&feat.to_string()), "{feat}");
        m.pick("versatile", &[feat]);
        assert!(
            m.short("versatile_cantrips")
                .contains(&format!("{list} cantrips")),
            "{}",
            m.short("versatile_cantrips")
        );
        let offered = m.ids("versatile_cantrips");
        assert!(offered.contains(&cantrips[0].to_string()), "{offered:?}");
        m.pick("versatile_cantrips", &cantrips);
        let offered = m.ids("versatile_spell");
        assert!(offered.contains(&spell.to_string()), "{offered:?}");
        assert!(
            !offered.contains(&other_list_spell.to_string()),
            "{offered:?}"
        );
        m.pick("versatile_spell", &[spell]);
        m.pick("skillful", &["skill_arcana"]);
        m.pick("background_tool", &["dice_set"]);
        m.array([
            "DEX_BASE", "CON_BASE", "WIS_BASE", "INT_BASE", "STR_BASE", "CHA_BASE",
        ]);
        m.pick("weapon", &["shortsword"]);
        m.pick("off_hand", &["dagger"]);
        m.pick("more_weapons", &["shortbow"]);
        m.pick("style", &["archery"]);
        m.pick(
            "masteries",
            &["mastery_longsword", "mastery_handaxe", "mastery_javelin"],
        );
        m.pick("armour", &[]);
        m.pick("skills", &["skill_perception", "skill_survival"]);
        m.pick("languages", &["goblin_tongue", "elvish_tongue"]);
        assert!(m.problems().is_empty(), "{feat}: {:?}", m.problems());
        let done = m.finish();
        let defs =
            support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
        let mut world =
            Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1)
                .unwrap();
        let seat = world.by_key("novice").unwrap();
        world
            .seat_character(
                seat,
                &done.name,
                &done.attributes,
                &done.items,
                Some(&m.draft),
                &[],
            )
            .unwrap();
        // Offered with no slot, as there are no slots to spend, and cast
        // once: it spends the feat's use, so the feat's use is spent
        let cast = |world: &Game<MemoryStorage>| {
            world
                .actions_for(seat)
                .into_iter()
                .filter(|o| o.action == action)
                .collect::<Vec<_>>()
        };
        let offered = cast(&world);
        assert_eq!(offered.len(), 1, "{feat}: {offered:?}");
        assert!(offered[0].label.contains(list), "{}", offered[0].label);
        // The level is 0 for a cast with no slot, where the spell asks
        let mut given = offered[0].inputs.clone();
        if action == "mage_armor" {
            given.insert(
                "level".to_string(),
                charming_rpg_engine::world::Input::of(&Value::whole(0)),
            );
        }
        let outcome = world
            .submit_as(
                Some(seat),
                action,
                &given,
                charming_rpg_engine::timeline::Answerer::Player,
            )
            .unwrap();
        assert!(
            matches!(outcome, charming_rpg_engine::Outcome::Accepted { .. }),
            "{feat}: {outcome:?}"
        );
        // It spent the feat's use of that list, and no slot (it has none)
        assert_eq!(
            world.attribute(seat, "INITIATE_USED").unwrap(),
            Value::List(vec![Value::String(format!(
                "magic_initiate_{}",
                list.to_lowercase()
            ))]),
            "{feat}"
        );
    }
}

/// A level gained in a class, the steps given chosen, and the least which
/// each other step takes.
fn level_gained(m: &Maker, made: &Draft, class: &str, picks: &[(&str, &[&str])]) -> Draft {
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, made, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &[class]);
    for (step, chosen) in picks {
        level.pick(step, chosen);
    }
    level.fill(&[]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    edit::made_from(&level.draft)
}

/// A paladin's Blessed Warrior and a ranger's Druidic Warrior (SRD 5.2.1,
/// Fighting Style): two Cleric or Druid cantrips in place of a style, as the
/// class's own spells, one of which is replaced at each level after. Each is
/// offered to its own class alone.
#[test]
fn a_paladin_and_a_ranger_may_take_cantrips_for_a_style() {
    for (class, style, other, list, recommended, abilities, skills) in [
        (
            "paladin",
            "blessed_warrior",
            "druidic_warrior",
            "cleric",
            ["guidance", "sacred_flame"],
            [
                "STR_BASE", "CHA_BASE", "CON_BASE", "WIS_BASE", "DEX_BASE", "INT_BASE",
            ],
            vec!["skill_insight", "skill_religion"],
        ),
        (
            "ranger",
            "druidic_warrior",
            "blessed_warrior",
            "druid",
            ["guidance", "starry_wisp"],
            [
                "DEX_BASE", "WIS_BASE", "CON_BASE", "STR_BASE", "CHA_BASE", "INT_BASE",
            ],
            vec!["skill_insight", "skill_nature", "skill_stealth"],
        ),
    ] {
        let mut m = Maker::new("Ilse", 1);
        m.pick("class", &[class]);
        m.origin(
            "dwarf",
            "soldier",
            ["STR_BG", "CON_BG"],
            "feat_savage_attacker",
            false,
        );
        m.array(abilities);
        m.pick("skills", &skills);
        m.fill(&[]);
        assert!(m.problems().is_empty(), "{class}: {:?}", m.problems());

        let mut two = Maker {
            game: m.game.clone(),
            draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
        };
        two.pick("class", &[class]);
        let styles = two.ids("style");
        assert!(styles.contains(&style.to_string()), "{class}: {styles:?}");
        assert!(!styles.contains(&other.to_string()), "{class}: {styles:?}");
        // A style which is a feat asks for no cantrips
        two.pick("style", &["defense"]);
        assert!(!two.steps().contains(&"cantrips".to_string()), "{class}");
        two.pick("style", &[style]);
        assert_eq!(two.counts("cantrips"), (2, 2), "{class}");
        assert!(
            !two.steps().contains(&"replace_cantrip".to_string()),
            "{class}: none to replace yet"
        );
        let offered = two.ids("cantrips");
        assert!(
            !offered.contains(&"fire_bolt".to_string()),
            "{class}: the {list}'s list alone, {offered:?}"
        );
        two.pick("cantrips", &recommended);
        two.fill(&[]);
        assert!(two.problems().is_empty(), "{class}: {:?}", two.problems());
        let done = draft::finish(&m.game, &edit::made_from(&two.draft)).unwrap();
        let known = held(&done, "cantrip");
        for cantrip in recommended {
            assert!(known.contains(&cantrip), "{class}: {known:?}");
        }

        // The 3rd level: one of them replaced, from the same list
        let mut three = Maker {
            game: m.game.clone(),
            draft: draft::new_level(&m.game, &edit::made_from(&two.draft)).unwrap(),
        };
        three.pick("class", &[class]);
        let mut forget = three.ids("replace_cantrip");
        forget.sort_unstable();
        assert_eq!(forget, recommended, "{class}");
        assert!(!three.steps().contains(&"cantrips".to_string()), "{class}");
        three.pick("replace_cantrip", &["guidance"]);
        assert_eq!(three.counts("cantrips"), (1, 1), "{class}");
        assert!(
            !three.ids("cantrips").contains(&"fire_bolt".to_string()),
            "{class}"
        );
    }
}

/// A cleric and a druid replace one cantrip on gaining a level (SRD 5.2.1,
/// Cleric, Level 1: Spellcasting: "Whenever you gain a Cleric level, you can
/// replace one of your cantrips with another cantrip of your choice from the
/// Cleric spell list", and as much of a Druid's), but no spell: they prepare
/// those after a Long Rest. The cantrips a feat gave are not theirs to
/// replace, and what was forgotten cannot be chosen back.
#[test]
fn a_cleric_and_a_druid_replace_a_cantrip_on_gaining_a_level() {
    let mut druid = a_druid("magician");
    druid.pick("cantrips", &["druidcraft", "produce_flame", "guidance"]);
    druid.pick(
        "prepared",
        &[
            "animal_friendship",
            "cure_wounds",
            "faerie_fire",
            "thunderwave",
        ],
    );
    assert!(druid.problems().is_empty(), "{:?}", druid.problems());
    let cleric = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    for (class, m, own) in [
        ("cleric", cleric, ["guidance", "light", "sacred_flame"]),
        ("druid", druid, ["druidcraft", "guidance", "produce_flame"]),
    ] {
        let first = m.finish();
        let before = learnt(&first, "cantrip");
        let mut level = Maker {
            game: m.game.clone(),
            draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
        };
        level.pick("class", &[class]);
        assert!(
            level.steps().contains(&"replace_cantrip".to_string()),
            "{class}"
        );
        assert!(
            !level.steps().contains(&"replace_spell".to_string()),
            "{class}: a spell is prepared after a Long Rest"
        );
        // Only the class's own cantrips are offered to forget
        let mut offered = level.ids("replace_cantrip");
        offered.sort_unstable();
        assert_eq!(offered, own, "{class}");

        // Skipped, as "can" allows: the level adds none at 2nd level
        let mut skipped = Maker {
            game: m.game.clone(),
            draft: level.draft.clone(),
        };
        skipped.fill(&[]);
        assert!(
            skipped.problems().is_empty(),
            "{class}: {:?}",
            skipped.problems()
        );
        assert!(
            !skipped.steps().contains(&"cantrips".to_string()),
            "{class}"
        );
        let done = draft::finish(&m.game, &skipped.draft).unwrap();
        assert_eq!(learnt(&done, "cantrip"), before, "{class}");

        // Replaced: one goes, and one more is chosen in its place, from the
        // class's list
        let forgets = "guidance";
        level.pick("replace_cantrip", &[forgets]);
        assert_eq!(level.counts("cantrips"), (1, 1), "{class}");
        assert!(
            !level.problems().is_empty(),
            "{class}: the replacement is still to choose"
        );
        let again = level
            .options("cantrips")
            .into_iter()
            .find(|o| o.0 == forgets)
            .unwrap();
        assert!(again.2.unwrap().contains("forgot"), "{class}");
        assert!(level.try_pick("cantrips", &[forgets]).is_err(), "{class}");
        assert!(
            level.try_pick("cantrips", &["fire_bolt"]).is_err(),
            "{class}: not on its list"
        );
        let takes = if class == "cleric" {
            "mending"
        } else {
            "shillelagh"
        };
        level.pick("cantrips", &[takes]);
        level.fill(&[]);
        assert!(
            level.problems().is_empty(),
            "{class}: {:?}",
            level.problems()
        );
        let done = draft::finish(&m.game, &level.draft).unwrap();
        let now = learnt(&done, "cantrip");
        assert_eq!(now.len(), before.len(), "{class}: {now:?}");
        assert!(!now.contains(&forgets.to_string()), "{class}: {now:?}");
        assert!(now.contains(&takes.to_string()), "{class}: {now:?}");
    }
}

/// A warlock replaces one invocation on gaining a level (SRD 5.2.1,
/// Warlock, Eldritch Invocations: "Whenever you gain a Warlock level, you
/// can replace one of your invocations with another one for which you
/// qualify. You can't replace an invocation if it's a prerequisite for
/// another invocation that you have.").
#[test]
fn a_warlock_replaces_an_invocation_unless_another_needs_it() {
    let m = a_warlock_with("pact_of_the_blade");
    let first = m.finish();
    assert_eq!(held(&first, "invocation"), ["pact_of_the_blade"]);

    // 2nd level: nothing needs the Pact of the Blade yet, so it can go, and
    // one more is chosen in its place on top of the two the table adds
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["warlock"]);
    level.pick("hp_method", &["average_hp"]);
    assert_eq!(level.ids("replace_invocation"), ["pact_of_the_blade"]);
    assert_eq!(level.counts("invocations"), (2, 2));
    level.pick("replace_invocation", &["pact_of_the_blade"]);
    assert_eq!(level.counts("invocations"), (3, 3));
    assert!(level.short("invocations").contains("in place of"));
    let again = level
        .options("invocations")
        .into_iter()
        .find(|o| o.0 == "pact_of_the_blade")
        .unwrap();
    assert!(again.2.unwrap().contains("forgot"));
    assert!(
        level
            .try_pick(
                "invocations",
                &["pact_of_the_blade", "devils_sight", "eldritch_mind"]
            )
            .is_err()
    );
    level.pick(
        "invocations",
        &["pact_of_the_tome", "devils_sight", "eldritch_mind"],
    );
    level.fill(&[]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let done = draft::finish(&m.game, &level.draft).unwrap();
    let mut had = held(&done, "invocation");
    had.sort_unstable();
    assert_eq!(had, ["devils_sight", "eldritch_mind", "pact_of_the_tome"]);

    // Skipped: the level adds what the table says, and nothing is lost
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["warlock"]);
    level.pick("hp_method", &["average_hp"]);
    assert_eq!(level.counts("invocations"), (2, 2));

    // To 5th level, with the Pact of the Blade kept and Thirsting Blade, which
    // needs it, taken at 5th: 3rd and 4th add none
    let mut made = level_gained(
        &m,
        &m.draft,
        "warlock",
        &[
            ("hp_method", &["average_hp"]),
            ("invocations", &["devils_sight", "eldritch_mind"]),
        ],
    );
    for _ in 3..=4 {
        made = level_gained(&m, &made, "warlock", &[]);
    }
    made = level_gained(
        &m,
        &made,
        "warlock",
        &[("invocations", &["thirsting_blade", "fiendish_vigor"])],
    );
    let five = draft::finish(&m.game, &made).unwrap();
    assert!(held(&five, "invocation").contains(&"thirsting_blade"));

    // 6th level: the Pact of the Blade is a prerequisite of Thirsting Blade,
    // so it cannot be replaced, nor can it be chosen to forget; the others
    // can
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &made, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["warlock"]);
    let mut offered = level.ids("replace_invocation");
    offered.sort_unstable();
    assert_eq!(
        offered,
        [
            "devils_sight",
            "eldritch_mind",
            "fiendish_vigor",
            "thirsting_blade"
        ]
    );
    assert!(
        level
            .try_pick("replace_invocation", &["pact_of_the_blade"])
            .is_err()
    );
    // Nothing is added at 6th level, so skipping adds none
    assert!(!level.steps().contains(&"invocations".to_string()));
    // Thirsting Blade needs the pact but nothing needs it, so it may go, and
    // the Pact of the Blade stays
    level.pick("replace_invocation", &["thirsting_blade"]);
    assert_eq!(level.counts("invocations"), (1, 1));
    level.pick("invocations", &["misty_visions"]);
    level.fill(&[]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let done = draft::finish(&m.game, &level.draft).unwrap();
    let had = held(&done, "invocation");
    assert_eq!(had.len(), 5, "{had:?}");
    assert!(had.contains(&"pact_of_the_blade"), "{had:?}");
    assert!(had.contains(&"misty_visions"), "{had:?}");
    assert!(!had.contains(&"thirsting_blade"), "{had:?}");
}

/// A level 1 cleric with Magic Initiate (Cleric) of `feat`, taking `spell`
/// with it, and `prepared` of the class's own, seated in a world.
fn a_cleric_with_the_feat(
    feat: &str,
    spell: &str,
    prepared: &[&str],
) -> (Game<MemoryStorage>, charming_rpg_engine::world::EntityId) {
    let mut m = Maker::new("Ilse", 5);
    m.pick("class", &["cleric"]);
    m.origin("elf", "acolyte", ["INT_BG", "CHA_BG"], feat, true);
    m.pick("lineage", &["high_elf"]);
    m.pick("origin_casting", &["casting_intelligence"]);
    m.pick("keen_senses", &["skill_perception"]);
    m.array([
        "WIS_BASE", "STR_BASE", "CON_BASE", "CHA_BASE", "DEX_BASE", "INT_BASE",
    ]);
    m.pick("divine_order", &["protector"]);
    m.pick("prepared", prepared);
    m.pick("languages", &["dwarvish_tongue", "draconic_tongue"]);
    m.pick("skills", &["skill_medicine", "skill_history"]);
    m.pick("cantrips", &["sacred_flame", "guidance", "light"]);
    m.pick("initiate_cantrips", &["thaumaturgy", "spare_the_dying"]);
    m.pick("initiate_spell", &[spell]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("novice").unwrap();
    world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(&m.draft),
            &[],
        )
        .unwrap();
    (world, seat)
}

fn spell_labels(
    world: &Game<MemoryStorage>,
    seat: charming_rpg_engine::world::EntityId,
    action: &str,
) -> Vec<String> {
    world
        .actions_for(seat)
        .into_iter()
        .filter(|o| o.action == action)
        .map(|o| o.label)
        .collect()
}

/// A feat's copy of a spell the class prepares too, cast with the same
/// ability, is offered only for what differs: its cast without a slot, which
/// says its cost, and not its slot casts, which are the class's (SRD 5.2.1,
/// Magic Initiate: "once without a spell slot ... You can also cast the spell
/// using any spell slots you have"). Bless uses no ability, so any would do.
#[test]
fn a_feats_copy_of_a_spell_the_class_prepares_offers_only_its_free_cast() {
    let (mut world, seat) = a_cleric_with_the_feat(
        "feat_mi_cleric_wis",
        "bless",
        &["bless", "cure_wounds", "guiding_bolt", "healing_word"],
    );
    let free =
        "Bless with no slot (Magic Initiate (Cleric), with Wisdom, 1 left until a Long Rest)";
    let mut now = spell_labels(&world, seat, "bless");
    now.sort();
    assert_eq!(now, ["Bless", free]);
    // Spent, its entry goes, and the class's remain
    let spent = charming_rpg_engine::world::Edit::Set {
        entity: seat,
        attribute: "INITIATE_USED".into(),
        value: Value::List(vec![Value::String("magic_initiate_cleric".into())]),
    };
    world.edit(spent, None).unwrap();
    let left = spell_labels(&world, seat, "bless");
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(!left[0].contains("no slot"), "{left:?}");
}

/// Where the feat's ability is not the class's, the two copies differ in DC
/// and both are offered, each with its DC, and the ability where it is the
/// second's; a spell with no DC merges, as Bless does.
#[test]
fn a_feats_copy_with_another_ability_is_offered_beside_the_classes_with_its_dc() {
    let (world, seat) = a_cleric_with_the_feat(
        "feat_mi_cleric_int",
        "command",
        &["command", "cure_wounds", "guiding_bolt", "healing_word"],
    );
    let labels = spell_labels(&world, seat, "command");
    // Wisdom 15 (+2), Intelligence 10 (0), with Proficiency +2
    let class = "Command (DC 12)".to_string();
    let feat = "Command (DC 10, Intelligence)".to_string();
    assert!(labels.contains(&class), "{labels:?}");
    assert!(labels.contains(&feat), "{labels:?}");
    assert!(
        labels
            .iter()
            .any(|l| l.starts_with("Command with no slot (DC 10, Intelligence)")),
        "{labels:?}"
    );
    // Its slot casts are its own as the ability differs: none left out
    assert_eq!(labels.len(), 3, "{labels:?}");
}

/// SRD 5.2.1, Cleric (Preparing Spells): "If another Cleric feature gives you
/// spells that you always have prepared, those spells don't count against
/// the number of spells you can prepare". A cleric who prepared Bless and
/// Cure Wounds, and takes the Life Domain at 3rd level, which gives them,
/// has its own copies freed: they go, the number they took is prepared again
/// of others, and the class is not offered the domain's spells.
#[test]
fn a_subclass_which_gives_a_spell_prepared_frees_the_classes_copy_of_it() {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let two = gain_level(
        &m,
        &m.draft,
        &[("class", &["cleric"]), ("hp_method", &["average_hp"])],
    );
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &two).unwrap(),
    };
    level.pick("class", &["cleric"]);
    assert!(!level.steps().contains(&"free_spells".to_string()));
    level.pick("subclass", &["life"]);
    // Offered the two of the class's it prepared which the domain gives
    assert_eq!(level.ids("free_spells"), ["bless", "cure_wounds"]);
    assert_eq!(level.short("prepared"), "Choose 1 more to prepare.");
    level.pick("free_spells", &["bless", "cure_wounds"]);
    // The level adds one, and the two freed are chosen again, of others
    assert_eq!(level.short("prepared"), "Choose 3 more to prepare.");
    let offered = level.ids("prepared");
    for domain in ["bless", "cure_wounds", "aid", "lesser_restoration"] {
        assert!(
            !offered.contains(&domain.to_string()),
            "{domain} in {offered:?}"
        );
    }
    level.pick("prepared", &["sanctuary", "command", "bane"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let three = edit::made_from(&level.draft);
    let done = draft::finish(&m.game, &three).unwrap();
    let spells = held(&done, "spell");
    // Bless and Cure Wounds are no longer the class's: the domain gives them
    // when the character takes a seat
    for domain in ["bless", "cure_wounds"] {
        assert!(!spells.contains(&domain), "{spells:?}");
    }
    // The four it prepared at 1st, less the two, and three more: its table's six
    // by choice, with the domain's four besides
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("novice").unwrap();
    world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(&three),
            &[],
        )
        .unwrap();
    let ready: Vec<String> = world
        .abilities_of(seat, Viewer::gm(None))
        .into_iter()
        .filter(|a| a.kind == "spell" && a.ready)
        .map(|a| a.name)
        .collect();
    // 6 by the table (Guiding Bolt, Healing Word, Sanctuary, Command, Bane,
    // and Shield of Faith, the feat's, is besides), 4 of the domain's
    for name in [
        "Aid",
        "Bless",
        "Cure Wounds",
        "Lesser Restoration",
        "Guiding Bolt",
        "Healing Word",
        "Sanctuary",
        "Command",
        "Bane",
    ] {
        assert!(ready.contains(&name.to_string()), "{name} in {ready:?}");
    }
    assert_eq!(
        ready.iter().filter(|n| *n == "Bless").count(),
        1,
        "{ready:?}"
    );
}

/// Rowan, a 2nd level druid with Magic Initiate (Wizard), whose Fire Bolt
/// the arid land gives too, and Fog Cloud prepared as a druid's, which the
/// polar land does: made, and gaining the 2nd level.
fn a_druid_of_two() -> (Maker, Draft) {
    let mut m = Maker::new("Rowan", 3);
    m.pick("class", &["druid"]);
    m.origin(
        "human",
        "sage",
        ["WIS_BG", "INT_BG"],
        "feat_mi_wizard_wis",
        false,
    );
    m.array([
        "WIS_BASE", "CON_BASE", "DEX_BASE", "INT_BASE", "STR_BASE", "CHA_BASE",
    ]);
    m.pick("size", &["size_medium"]);
    m.pick("versatile", &["feat_savage_attacker"]);
    m.pick("skillful", &["skill_stealth"]);
    m.pick("skills", &["skill_nature", "skill_perception"]);
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("primal_order", &["magician"]);
    m.pick("cantrips", &["druidcraft", "produce_flame", "guidance"]);
    m.pick("initiate_cantrips", &["fire_bolt", "light"]);
    m.pick("initiate_spell", &["magic_missile"]);
    m.pick(
        "prepared",
        &[
            "animal_friendship",
            "cure_wounds",
            "faerie_fire",
            "thunderwave",
        ],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let two = gain_level(
        &m,
        &m.draft,
        &[
            ("class", &["druid"]),
            ("hp_method", &["average_hp"]),
            ("prepared", &["fog_cloud"]),
        ],
    );
    (m, two)
}

/// A finished character seated in a world of The Crypt, as the novice.
fn seated(m: &Maker, made: &Draft) -> (Game<MemoryStorage>, EntityId) {
    let done = draft::finish(&m.game, made).unwrap();
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("novice").unwrap();
    world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(made),
            &[],
        )
        .unwrap();
    (world, seat)
}

/// How many of a seated character's spells and cantrips of a name are
/// prepared.
fn ready_named(world: &Game<MemoryStorage>, seat: EntityId, name: &str) -> usize {
    world
        .abilities_of(seat, Viewer::gm(None))
        .into_iter()
        .filter(|a| (a.kind == "spell" || a.kind == "cantrip") && a.ready && a.name == name)
        .count()
}

/// How many of a seated character's spells and cantrips of a name it has,
/// prepared or not.
fn known_named(world: &Game<MemoryStorage>, seat: EntityId, name: &str) -> usize {
    world
        .abilities_of(seat, Viewer::gm(None))
        .into_iter()
        .filter(|a| (a.kind == "spell" || a.kind == "cantrip") && a.name == name)
        .count()
}

/// Chooses a land by Choose a land, as its player.
fn choose_land(
    world: &mut Game<MemoryStorage>,
    seat: EntityId,
    land: &str,
) -> charming_rpg_engine::Outcome {
    let options = world.actions_for(seat);
    let option = options
        .iter()
        .find(|o| {
            o.action == "choose_land"
                && o.inputs
                    .get("land")
                    .is_some_and(|v| format!("{v:?}").contains(land))
        })
        .unwrap_or_else(|| panic!("{:?}", options.iter().map(|o| &o.label).collect::<Vec<_>>()));
    world
        .submit_as(
            Some(seat),
            "choose_land",
            &option.inputs,
            charming_rpg_engine::timeline::Answerer::Player,
        )
        .unwrap()
}

/// What Choose a land offers for a land, if anything.
fn land_offered(
    world: &Game<MemoryStorage>,
    seat: EntityId,
    land: &str,
) -> Option<charming_rpg_engine::ActionOption> {
    world
        .actions_for(seat)
        .into_iter()
        .find(|o| o.action == "choose_land" && format!("{:?}", o.inputs).contains(land))
}

/// A Circle of the Land druid's spells depend on the land chosen (SRD 5.2.1,
/// Circle of the Land, Circle Spells: "you have the spells listed for your
/// Druid level and lower prepared"), and are the circle's, always prepared,
/// as a subclass's spells are: a land's from 3rd level, chosen as the level
/// is gained, those of another land when it is chosen again after a Long
/// Rest, and a spell the character held already, a cantrip from Magic
/// Initiate or a spell the class prepared, is held once and not offered
/// again.
#[test]
fn a_circle_of_the_land_druids_spells_follow_the_land_and_are_held_once() {
    let (m, two) = a_druid_of_two();
    let three = gain_level(
        &m,
        &two,
        &[
            ("class", &["druid"]),
            ("subclass", &["circle_of_the_land"]),
            ("land", &["arid_land"]),
            ("prepared", &["entangle"]),
        ],
    );
    let (mut world, seat) = seated(&m, &three);
    let ready = |world: &Game<MemoryStorage>, name: &str| ready_named(world, seat, name);
    // The arid land's, chosen as the level was gained: Blur and Burning
    // Hands, and Fire Bolt once though Magic Initiate gave it too; Fireball
    // waits for the 5th level
    for name in ["Blur", "Burning Hands"] {
        assert_eq!(ready(&world, name), 1, "{name}");
    }
    // A cantrip from two sources is two abilities, and one to cast
    assert_eq!(ready(&world, "Fire Bolt"), 2);
    assert_eq!(ready(&world, "Fireball"), 0);
    let fire_bolt: Vec<String> = world
        .actions_for(seat)
        .into_iter()
        .filter(|o| o.action == "fire_bolt")
        .map(|o| o.label)
        .collect();
    let once: std::collections::BTreeSet<&String> = fire_bolt.iter().collect();
    assert_eq!(once.len(), fire_bolt.len(), "{fire_bolt:?}");
    assert!(!fire_bolt.is_empty());
    // Not another land until a Long Rest
    assert!(land_offered(&world, seat, "polar").is_none_or(|o| o.unavailable.is_some()));
    long_rest(&mut world, seat);
    // The polar land's now, and the arid's gone, Fire Bolt too, while Magic
    // Initiate's copy of it stays; Fog Cloud, which the druid prepared, is
    // the circle's now and is offered once, not asked for again by Prepare
    accepted(choose_land(&mut world, seat, "polar"));
    assert_eq!(ready(&world, "Blur"), 0);
    for name in ["Ray of Frost", "Hold Person"] {
        assert_eq!(ready(&world, name), 1, "{name}");
    }
    assert_eq!(ready(&world, "Fire Bolt"), 1);
    // Fog Cloud, which the druid prepared, is the circle's now too: the class's
    // copy is wasted, and Prepare does not offer it again once it is put away
    assert_eq!(ready(&world, "Fog Cloud"), 2);
    let labels = |world: &Game<MemoryStorage>| -> Vec<(String, String)> {
        world
            .actions_for(seat)
            .into_iter()
            .map(|o| (o.action, o.label))
            .collect()
    };
    let (unprepare, inputs) = {
        let options = world.actions_for(seat);
        let option = options
            .iter()
            .find(|o| o.label == "Unprepare Fog Cloud")
            .unwrap_or_else(|| panic!("{:?}", labels(&world)));
        (option.action.clone(), option.inputs.clone())
    };
    accepted(
        world
            .submit_as(
                Some(seat),
                &unprepare,
                &inputs,
                charming_rpg_engine::timeline::Answerer::Player,
            )
            .unwrap(),
    );
    assert_eq!(ready(&world, "Fog Cloud"), 1);
    assert!(
        !labels(&world).iter().any(|(_, l)| l == "Prepare Fog Cloud"),
        "{:?}",
        labels(&world)
    );
    // Hold Person, which the circle gives, is no more offered to prepare
    assert!(
        !labels(&world)
            .iter()
            .any(|(_, l)| l == "Prepare Hold Person")
    );
}

/// A Circle of the Land druid chooses their first land as they gain the
/// level which gives the circle, a step of the level (SRD 5.2.1, Circle of
/// the Land Spells: "Whenever you finish a Long Rest, choose one type of
/// land"), and another only after a Long Rest. A spell the druid prepared
/// which the land gives is the circle's then, always prepared, so the level
/// asks for another in its place, as a Life cleric's does, rather than
/// leaving it to Unprepare; and the druid's own copy of it comes back,
/// unprepared, once another land is chosen, as a druid may prepare any
/// spell of their list.
#[test]
fn a_circle_of_the_land_druid_chooses_a_land_as_they_take_the_circle() {
    let (m, two) = a_druid_of_two();
    // Seated at 2nd level, Fog Cloud prepared, and gaining the 3rd in the
    // world, as the page does
    let (mut world, seat) = seated(&m, &two);
    assert_eq!(ready_named(&world, seat, "Fog Cloud"), 1);
    let made_from = world.seat_choices(seat).unwrap().made_from.clone();
    let game = world.definition().clone();
    let mut level = Maker {
        game: game.clone(),
        draft: edit::start_level(&game, &made_from, "novice", "Rowan", Some("crypt")).unwrap(),
    };
    level.pick("class", &["druid"]);
    assert!(
        !level.steps().contains(&"land".to_string()),
        "no circle yet"
    );
    level.pick("subclass", &["circle_of_the_land"]);
    assert!(level.steps().contains(&"land".to_string()));
    assert_eq!(
        level.ids("land"),
        ["arid_land", "polar_land", "temperate_land", "tropical_land"]
    );
    assert!(level.short("land").contains("After each Long Rest"));
    // Not chosen, the level cannot be kept
    let view = draft::view(&level.game, &level.draft).unwrap();
    let land = view.steps.iter().find(|s| s.id == "land").unwrap();
    assert!(!land.unfinished.is_empty(), "{:?}", level.problems());
    // Polar: Fog Cloud, prepared at the 2nd level, is the circle's now, so
    // the level puts the druid's copy away and asks for one more
    assert!(!level.steps().contains(&"free_spells".to_string()));
    level.pick("land", &["polar_land"]);
    assert!(level.steps().contains(&"free_spells".to_string()));
    let freed = level.ids("free_spells");
    assert_eq!(freed.len(), 1, "{freed:?}");
    level.pick("free_spells", &[freed[0].as_str()]);
    assert_eq!(level.counts("prepared"), (2, 2));
    let offered = level.ids("prepared");
    for spell in ["hold_person", "fog_cloud"] {
        assert!(
            !offered.contains(&spell.to_string()),
            "{spell}: {offered:?}"
        );
    }
    level.pick("prepared", &["entangle", "goodberry"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let change = edit::change(&game, &level.draft, &world.current_character(seat)).unwrap();
    assert!(change.can_apply(), "{change:?}");
    let applied = edit::AppliedEdit {
        at: 0,
        world: Some("crypt".into()),
        change,
    };
    let rolls = edit::rolled(&level.draft);
    accepted(
        world
            .apply_character_edit(
                seat,
                "Level".into(),
                applied,
                edit::made_from(&level.draft),
                &rolls,
            )
            .unwrap(),
    );
    let three = world.seat_choices(seat).unwrap().made_from.clone();
    let done = draft::finish(&game, &three).unwrap();
    assert_eq!(held(&done, "land"), ["polar_land"]);
    // The land, said on the sheet's Features page
    let sheet = draft::finished_sheet(&game, &done, Some("features")).unwrap();
    assert!(
        parts(&sheet)
            .iter()
            .any(|p| format!("{p:?}").contains("Polar")),
        "no land on the sheet"
    );
    // The character the level makes prepares the two chosen in Fog Cloud's
    // place
    let sheet = draft::finished_sheet(&game, &done, Some("spells")).unwrap();
    let spells = abilities_on(&sheet, "spells/known/spells");
    for name in ["Entangle", "Goodberry"] {
        assert!(
            spells.contains(&(name.to_string(), true)),
            "{name}: {spells:?}"
        );
    }

    // In the world, the polar land's, Fog Cloud prepared once, as the
    // circle's; the druid's own copy of it put away, and of Hold Person not
    // learnt, as the circle gives them
    for name in ["Fog Cloud", "Hold Person", "Ray of Frost"] {
        assert_eq!(ready_named(&world, seat, name), 1, "{name}");
        assert_eq!(known_named(&world, seat, name), 1, "{name}");
    }
    // Chosen with the level, so Choose a land waits for a Long Rest
    for land in ["arid", "polar"] {
        assert!(
            land_offered(&world, seat, land).is_none_or(|o| o.unavailable.is_some()),
            "{land}"
        );
    }
    let labels = |world: &Game<MemoryStorage>| -> Vec<String> {
        world
            .actions_for(seat)
            .into_iter()
            .map(|o| o.label)
            .collect()
    };
    assert!(!labels(&world).contains(&"Prepare Fog Cloud".to_string()));
    long_rest(&mut world, seat);
    assert!(land_offered(&world, seat, "polar").is_none_or(|o| o.unavailable.is_some()));
    accepted(choose_land(&mut world, seat, "arid"));
    assert_eq!(ready_named(&world, seat, "Blur"), 1);
    // The druid's own Fog Cloud and Hold Person are theirs to prepare again,
    // as a druid knows the whole list
    for name in ["Fog Cloud", "Hold Person"] {
        assert_eq!(ready_named(&world, seat, name), 0, "{name}");
        assert_eq!(known_named(&world, seat, name), 1, "{name}");
    }
    assert!(
        labels(&world).contains(&"Prepare Fog Cloud".to_string()),
        "{:?}",
        labels(&world)
    );
}

/// Agonizing Blast, Repelling Blast, Eldritch Spear and Lessons of the First
/// Ones are Repeatable (SRD 5.2.1): "Each time you do so, choose a different
/// eligible cantrip", or Origin feat. Each is offered once for each the
/// warlock knows, and a warlock who has one twice takes a seat, which halted,
/// "Vex already has Repelling Blast".
#[test]
fn a_repeatable_invocation_is_taken_once_for_each_cantrip() {
    let mut m = a_warlock();
    m.pick("cantrips", &["eldritch_blast", "poison_spray"]);
    let gained = |made: &Draft| {
        let mut level = Maker {
            game: m.game.clone(),
            draft: edit::start_level(&m.game, made, "ilse", "Ilse", None).unwrap(),
        };
        level.pick("class", &["warlock"]);
        level
    };
    let level = gained(&m.draft);
    let blasts = |level: &Maker| -> Vec<String> {
        let mut ids: Vec<String> = level.ids("invocations");
        ids.retain(|i| i.contains("blast") || i.contains("spear") || i.contains("lessons"));
        ids.sort();
        ids
    };
    // For the cantrips known, not for Chill Touch
    assert_eq!(
        blasts(&level),
        [
            "agonizing_blast",
            "agonizing_blast_poison_spray",
            "eldritch_spear",
            "eldritch_spear_poison_spray",
            "lessons_of_the_first_ones_alert",
            "lessons_of_the_first_ones_magic_initiate",
            "lessons_of_the_first_ones_savage_attacker",
            "lessons_of_the_first_ones_skilled",
            "repelling_blast",
            "repelling_blast_poison_spray",
        ]
    );
    let mut made = level_gained(
        &m,
        &m.draft,
        "warlock",
        &[
            ("hp_method", &["average_hp"]),
            ("invocations", &["repelling_blast", "agonizing_blast"]),
        ],
    );
    for _ in 3..=4 {
        made = level_gained(&m, &made, "warlock", &[]);
    }
    // At 5th level those had are not offered, and the same for another
    // cantrip are
    let offered = blasts(&gained(&made));
    assert!(!offered.contains(&"repelling_blast".to_string()));
    assert!(offered.contains(&"repelling_blast_poison_spray".to_string()));
    made = level_gained(
        &m,
        &made,
        "warlock",
        &[(
            "invocations",
            &[
                "repelling_blast_poison_spray",
                "agonizing_blast_poison_spray",
            ],
        )],
    );
    let five = draft::finish(&m.game, &made).unwrap();
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("novice").unwrap();
    let outcome = world
        .seat_character(seat, "Vex", &five.attributes, &five.items, Some(&made), &[])
        .unwrap();
    assert!(
        matches!(outcome, charming_rpg_engine::Outcome::Accepted { .. }),
        "{outcome:?}"
    );
}
