//! Paladin's Smite and Favored Enemy: "You always have the ... spell
//! prepared" (SRD 5.2.1).

use super::*;
use charming_rpg_engine::timeline::Answerer;

/// A 1st level character of `class`, a dwarf soldier, with these scores in
/// order from the standard array, choosing `spells` among its first.
fn a_first_level(class: &str, scores: [&str; 6], skills: &[&str], spells: &[&str]) -> Maker {
    let mut m = Maker::new("Ilse", 1);
    m.pick("class", &[class]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array(scores);
    m.pick("skills", skills);
    for (step, n) in [("languages", 2), ("background_tool", 1), ("masteries", 2)] {
        let ids: Vec<String> = m.ids(step).into_iter().take(n).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        m.pick(step, &ids);
    }
    if class == "fighter" {
        m.pick("style", &["defense"]);
        let third = m.ids("masteries");
        let chosen = m.ids_chosen("masteries");
        let more = third.iter().find(|i| !chosen.contains(i)).unwrap().clone();
        m.pick("masteries", &[&chosen[0], &chosen[1], &more]);
    } else {
        m.pick("known_spells", spells);
    }
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m
}

fn a_paladin(spells: &[&str]) -> Maker {
    a_first_level(
        "paladin",
        [
            "STR_BASE", "CHA_BASE", "CON_BASE", "WIS_BASE", "DEX_BASE", "INT_BASE",
        ],
        &["skill_insight", "skill_religion"],
        spells,
    )
}

/// A level of `class` begun, on the character as `made` has it.
fn start(m: &Maker, made: &Draft, class: &str) -> Maker {
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, made).unwrap(),
    };
    level.pick("class", &[class]);
    level
}

/// What the finished character learnt of a spell.
fn learnt(done: &Finished, spell: &str) -> usize {
    done.items.iter().filter(|i| i.definition == spell).count()
}

fn seated(made: &Draft) -> (Game<MemoryStorage>, EntityId) {
    let done = draft::finish(&fifth(), made).unwrap_or_else(|e| panic!("{e}"));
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

/// What a sheet's Spells line says of those prepared, without the slots.
fn counted(sheet: &SheetModel) -> String {
    row(sheet, "attacks", "Spells")
        .split(", ")
        .filter(|p| p.contains("prepared"))
        .map(|p| p.split(':').next().unwrap())
        .collect::<Vec<_>>()
        .join(", ")
}

fn prepared_line(world: &Game<MemoryStorage>, seat: EntityId) -> String {
    counted(
        &world
            .sheet_for("character", seat, Some("character"), Viewer::gm(None))
            .unwrap(),
    )
}

/// The same, on the sheet beside the maker's steps.
fn made_line(m: &Maker) -> String {
    counted(&draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap())
}

fn copies(world: &Game<MemoryStorage>, seat: EntityId, label: &str) -> usize {
    let sheet = world
        .sheet_for("character", seat, Some("spells"), Viewer::gm(None))
        .unwrap();
    abilities(&sheet)
        .into_iter()
        .flat_map(|(_, names)| names)
        .filter(|n| n == label)
        .count()
}

/// What may be prepared or unprepared after a Long Rest.
fn offered(world: &mut Game<MemoryStorage>, seat: EntityId, action: &str) -> Vec<String> {
    let set = charming_rpg_engine::world::Edit::Set {
        entity: seat,
        attribute: "SPELL_CHANGES".into(),
        value: Value::whole(1),
    };
    world.edit(set, None).unwrap();
    world
        .actions_for(seat)
        .into_iter()
        .filter(|o| o.action == action && o.unavailable.is_none())
        .map(|o| o.label)
        .collect()
}

/// Paladin's Smite (level 2): a paladin who chose Divine Smite at 1st level
/// may change it for another in the level to 2nd: the feature gives it,
/// outside the number prepared.
#[test]
fn a_paladin_who_chose_divine_smite_may_change_it_at_2nd_level() {
    // At 1st level it is the paladin's to choose, and counts
    let m = a_paladin(&["divine_smite", "bless"]);
    let (world, seat) = seated(&m.draft);
    assert_eq!(prepared_line(&world, seat), "2 of 2 prepared");

    let mut two = start(&m, &m.draft, "paladin");
    assert!(!two.steps().contains(&"free_spells".to_string()));
    assert_eq!(two.ids("feature_spells"), ["divine_smite"]);
    two.pick("feature_spells", &["divine_smite"]);
    let offers = two.ids("known_spells");
    assert!(!offers.contains(&"divine_smite".to_string()), "{offers:?}");
    two.pick("style", &["defense"]);
    two.pick("known_spells", &["command", "cure_wounds"]);
    two.pick("hp_method", &["average_hp"]);
    assert!(two.problems().is_empty(), "{:?}", two.problems());

    let (mut world, seat) = seated(&edit::made_from(&two.draft));
    assert_eq!(
        prepared_line(&world, seat),
        "3 of 3 prepared, 1 always prepared"
    );
    assert_eq!(copies(&world, seat, "Divine Smite"), 1);
    let put_away = offered(&mut world, seat, "unprepare_spell");
    assert!(
        put_away.contains(&"Unprepare Bless".to_string()),
        "{put_away:?}"
    );
    assert!(
        !put_away.iter().any(|l| l.contains("Divine Smite")),
        "{put_away:?}"
    );
    take(&mut world, seat, "Unprepare Bless");
    let back = offered(&mut world, seat, "prepare_spell");
    assert_eq!(back, ["Prepare Bless"]);
}

/// Nothing makes them: they may have both. The one they chose counts among
/// those they prepare, and the one given does not.
#[test]
fn a_paladin_who_chose_divine_smite_may_keep_both() {
    let m = a_paladin(&["divine_smite", "bless"]);
    let mut two = start(&m, &m.draft, "paladin");
    two.pick("style", &["defense"]);
    // One more, as the table gives, with none in place of Divine Smite
    two.pick("known_spells", &["command"]);
    two.pick("hp_method", &["average_hp"]);
    assert!(two.problems().is_empty(), "{:?}", two.problems());

    let (mut world, seat) = seated(&edit::made_from(&two.draft));
    assert_eq!(
        prepared_line(&world, seat),
        "3 of 3 prepared, 1 always prepared"
    );
    assert_eq!(copies(&world, seat, "Divine Smite"), 2);

    // After a Long Rest theirs is put away as any they chose, once: the one
    // given is not offered. It may come back, as Bless may
    let smites = |labels: Vec<String>| labels.iter().filter(|l| l.contains("Divine Smite")).count();
    assert_eq!(smites(offered(&mut world, seat, "unprepare_spell")), 1);
    assert_eq!(smites(offered(&mut world, seat, "prepare_spell")), 0);
    take(&mut world, seat, "Unprepare Divine Smite");
    assert_eq!(
        prepared_line(&world, seat),
        "2 of 3 prepared, 1 always prepared"
    );
    assert_eq!(smites(offered(&mut world, seat, "unprepare_spell")), 0);
    take(&mut world, seat, "Prepare Divine Smite");
    assert_eq!(
        prepared_line(&world, seat),
        "3 of 3 prepared, 1 always prepared"
    );
}

/// Takes the one action offered with this label.
fn take(world: &mut Game<MemoryStorage>, seat: EntityId, label: &str) {
    let given: Vec<_> = world
        .actions_for(seat)
        .into_iter()
        .filter(|o| o.label == label && o.unavailable.is_none())
        .collect();
    assert_eq!(given.len(), 1, "{label}");
    accepted(world.submit_as(
        Some(seat),
        &given[0].action,
        &given[0].inputs,
        Answerer::Player,
    ));
}

fn accepted(outcome: Result<charming_rpg_engine::Outcome, charming_rpg_engine::GameError>) {
    let outcome = outcome.unwrap();
    assert!(
        matches!(outcome, charming_rpg_engine::Outcome::Accepted { .. }),
        "{outcome:?}"
    );
}

/// One who did not choose it is asked nothing about it, and is not offered
/// it with the level.
#[test]
fn a_paladin_is_given_divine_smite_at_2nd_level() {
    let m = a_paladin(&["command", "bless"]);
    let mut two = start(&m, &m.draft, "paladin");
    assert!(!two.steps().contains(&"feature_spells".to_string()));
    let offers = two.ids("known_spells");
    assert!(!offers.contains(&"divine_smite".to_string()), "{offers:?}");
    two.pick("style", &["defense"]);
    two.pick("known_spells", &["cure_wounds"]);
    two.pick("hp_method", &["average_hp"]);
    assert!(two.problems().is_empty(), "{:?}", two.problems());
    let done = draft::finish(&m.game, &edit::made_from(&two.draft)).unwrap();
    assert_eq!(learnt(&done, "divine_smite"), 0);
    let (world, seat) = seated(&edit::made_from(&two.draft));
    assert_eq!(
        prepared_line(&world, seat),
        "3 of 3 prepared, 1 always prepared"
    );
    assert_eq!(copies(&world, seat, "Divine Smite"), 1);
}

/// Favored Enemy (level 1): a ranger is made with Hunter's Mark, chooses its
/// two others, and is not offered it, then or at a later level.
#[test]
fn a_ranger_has_hunters_mark_beside_the_two_it_chooses() {
    let scores = [
        "DEX_BASE", "WIS_BASE", "CON_BASE", "STR_BASE", "CHA_BASE", "INT_BASE",
    ];
    let skills = ["skill_insight", "skill_nature", "skill_stealth"];
    let m = a_first_level("ranger", scores, &skills, &["cure_wounds", "longstrider"]);
    let offers = m.ids("known_spells");
    assert!(!offers.contains(&"hunters_mark".to_string()), "{offers:?}");
    let (world, seat) = seated(&m.draft);
    assert_eq!(
        prepared_line(&world, seat),
        "2 of 2 prepared, 1 always prepared"
    );
    assert_eq!(copies(&world, seat, "Hunter’s Mark"), 1);
    // The sheet beside the maker's steps counts as the finished one does
    assert_eq!(made_line(&m), "2 of 2 prepared, 1 always prepared");
    let two = start(&m, &m.draft, "ranger");
    let offers = two.ids("known_spells");
    assert!(!offers.contains(&"hunters_mark".to_string()), "{offers:?}");
    assert!(!two.steps().contains(&"feature_spells".to_string()));
}

/// A class taken later gives it as a first class does.
#[test]
fn a_fighter_who_takes_ranger_is_given_hunters_mark() {
    let scores = [
        "DEX_BASE", "STR_BASE", "WIS_BASE", "CON_BASE", "CHA_BASE", "INT_BASE",
    ];
    let skills = ["skill_insight", "skill_perception"];
    let m = a_first_level("fighter", scores, &skills, &[]);
    let mut level = start(&m, &m.draft, "ranger");
    let skill = level.ids("class_skill").remove(0);
    level.pick("class_skill", &[&skill]);
    let offers = level.ids("known_spells");
    assert!(!offers.contains(&"hunters_mark".to_string()), "{offers:?}");
    level.pick("known_spells", &[&offers[0], &offers[1]]);
    level.pick("hp_method", &["average_hp"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let (world, seat) = seated(&edit::made_from(&level.draft));
    assert_eq!(
        prepared_line(&world, seat),
        "2 of 2 prepared, 1 always prepared"
    );
    assert_eq!(copies(&world, seat, "Hunter’s Mark"), 1);
}

/// A paladin in a world who chose Divine Smite and is given its level by the
/// GM's edit has both too, and theirs counts among those they prepare.
#[test]
fn a_paladin_levelled_by_the_gm_has_both() {
    let m = a_paladin(&["divine_smite", "bless"]);
    let (mut world, seat) = seated(&m.draft);
    let set = charming_rpg_engine::world::Edit::Set {
        entity: seat,
        attribute: "PALADIN_LEVEL".into(),
        value: Value::whole(2),
    };
    world.edit(set, None).unwrap();
    assert_eq!(copies(&world, seat, "Divine Smite"), 2);
    assert_eq!(
        prepared_line(&world, seat),
        "2 of 3 prepared, 1 always prepared"
    );
}

/// Another class is given neither, and asked nothing.
#[test]
fn a_cleric_is_given_neither() {
    let m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "CHA_BASE", "DEX_BASE", "INT_BASE",
    ]);
    let two = start(&m, &m.draft, "cleric");
    assert!(!two.steps().contains(&"feature_spells".to_string()));
    let (world, seat) = seated(&m.draft);
    assert_eq!(copies(&world, seat, "Divine Smite"), 0);
    assert_eq!(copies(&world, seat, "Hunter’s Mark"), 0);
    assert_eq!(
        prepared_line(&world, seat),
        "4 of 4 prepared, 1 always prepared"
    );
}

/// The level gained in a world, as the GM approves it, by a paladin who
/// changes the one they chose: it goes as the feature's arrives.
#[test]
fn a_seated_paladin_changes_divine_smite_as_the_level_gives_it() {
    let m = a_paladin(&["divine_smite", "bless"]);
    let (mut world, seat) = seated(&m.draft);
    let amount = [("amount".to_string(), Value::whole(300))].into();
    accepted(world.run_command("award_xp", &[seat], amount));
    let made_from = world.seat_choices(seat).unwrap().made_from.clone();
    let game = world.definition().clone();
    let mut level = Maker {
        game: game.clone(),
        draft: edit::start_level(&game, &made_from, "novice", "Ilse", Some("crypt")).unwrap(),
    };
    level.pick("class", &["paladin"]);
    level.pick("style", &["defense"]);
    level.pick("feature_spells", &["divine_smite"]);
    level.pick("known_spells", &["command", "cure_wounds"]);
    level.pick("hp_method", &["average_hp"]);
    let change = edit::change(&game, &level.draft, &world.current_character(seat)).unwrap();
    assert!(change.can_apply(), "{change:?}");
    let applied = edit::AppliedEdit {
        at: 0,
        world: Some("crypt".into()),
        change,
    };
    let rolls = edit::rolled(&level.draft);
    accepted(world.apply_character_edit(
        seat,
        "Level".into(),
        applied,
        edit::made_from(&level.draft),
        &rolls,
    ));
    assert_eq!(copies(&world, seat, "Divine Smite"), 1);
    assert_eq!(
        prepared_line(&world, seat),
        "3 of 3 prepared, 1 always prepared"
    );
}

/// A level begun by a character already made to one, as `start` begins the
/// second, with the subclass it chooses.
fn start_with(m: &Maker, made: &Draft, class: &str, subclass: &str) -> Maker {
    let mut level = start(m, made, class);
    level.pick("subclass", &[subclass]);
    level
}

/// Whether the level asks about spells the subclass gives.
fn asks(level: &Maker) -> bool {
    level.steps().contains(&"free_spells".to_string())
}

/// A subclass takes none of the spells a character chose (SRD 5.2.1: "those
/// spells don't count against the number of spells you can prepare"). A
/// cleric who prepared Bless and Cure Wounds and takes the Life Domain, which
/// gives them, may have both, and is not asked again at the next level.
#[test]
fn a_life_cleric_may_keep_the_spells_the_domain_gives() {
    let m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "CHA_BASE", "DEX_BASE", "INT_BASE",
    ]);
    let two = gain_level(
        &m,
        &m.draft,
        &[("class", &["cleric"]), ("hp_method", &["average_hp"])],
    );
    let mut three = start_with(&m, &two, "cleric", "life");
    assert_eq!(three.ids("free_spells"), ["bless", "cure_wounds"]);
    // None chosen: one more to prepare, as the table gives
    assert_eq!(three.short("prepared"), "Choose 1 more to prepare.");
    three.pick("prepared", &["sanctuary"]);
    assert!(three.problems().is_empty(), "{:?}", three.problems());
    let three = edit::made_from(&three.draft);

    let (mut world, seat) = seated(&three);
    // The domain's four, the feat's one, and a high elf's Detect Magic
    assert_eq!(
        prepared_line(&world, seat),
        "6 of 6 prepared, 6 always prepared"
    );
    assert_eq!(copies(&world, seat, "Bless"), 2);
    // Theirs may be put away after a Long Rest, and the domain's may not
    let away = offered(&mut world, seat, "unprepare_spell");
    assert_eq!(away.iter().filter(|l| *l == "Unprepare Bless").count(), 1);

    assert!(!asks(&start(&m, &three, "cleric")));
}

/// The spells a Life cleric gains after 3rd level, two at each of 5th, 7th
/// and 9th (SRD 5.2.1, Life Domain Spells).
const LATER_DOMAIN_SPELLS: [&str; 6] = [
    "Mass Healing Word",
    "Revivify",
    "Aura of Life",
    "Death Ward",
    "Greater Restoration",
    "Mass Cure Wounds",
];

/// The choices of a level's steps, as `gain_level` takes them.
type Choices<'a> = &'a [(&'a str, &'a [&'a str])];

/// "When you reach a Cleric level specified in the Life Domain Spells table,
/// you thereafter always have the listed spells prepared" (SRD 5.2.1). Each is
/// held once, as the domain's, and takes none of those the cleric prepares.
#[test]
fn a_life_cleric_gains_the_domains_spells_at_5th_7th_and_9th() {
    let m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "CHA_BASE", "DEX_BASE", "INT_BASE",
    ]);
    // What each level chooses, how many of the six it has, and its count
    let levels: [(Choices, usize, &str); 8] = [
        (&[("hp_method", &["average_hp"])], 0, "5 of 5"),
        (&[("subclass", &["life"])], 0, "6 of 6"),
        (
            &[("cantrips", &["mending"]), ("feat", &["asi_wis_cha"])],
            0,
            "7 of 7",
        ),
        (&[], 2, "9 of 9"),
        (&[], 2, "10 of 10"),
        (&[], 4, "11 of 11"),
        (&[("feat", &["asi_str_dex"])], 4, "12 of 12"),
        (&[], 6, "14 of 14"),
    ];
    let mut made = m.draft.clone();
    for (n, (choices, later, prepared)) in levels.into_iter().enumerate() {
        let level = n + 2;
        let mut steps: Vec<(&str, &[&str])> = vec![("class", &["cleric"])];
        steps.extend(choices);
        made = gain_level(&m, &made, &steps);
        if level < 4 {
            continue;
        }
        let (world, seat) = seated(&made);
        for (i, spell) in LATER_DOMAIN_SPELLS.iter().enumerate() {
            let wanted = usize::from(i < later);
            assert_eq!(copies(&world, seat, spell), wanted, "{spell} at {level}");
        }
        // Beside the domain's: the four of 3rd level, the feat's and the elf's
        let always = later + 4 + if level < 5 { 2 } else { 3 };
        assert_eq!(
            prepared_line(&world, seat),
            format!("{prepared} prepared, {always} always prepared"),
            "at {level}"
        );
    }
}

/// A Life cleric already made has them as their level says, with no level
/// gained again: what a subclass grants is read from the level.
#[test]
fn a_life_cleric_already_past_5th_has_the_domains_spells() {
    let m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "CHA_BASE", "DEX_BASE", "INT_BASE",
    ]);
    let cleric: (&str, &[&str]) = ("class", &["cleric"]);
    let two = gain_level(&m, &m.draft, &[cleric, ("hp_method", &["average_hp"])]);
    let three = gain_level(&m, &two, &[cleric, ("subclass", &["life"])]);
    let (mut world, seat) = seated(&three);
    for (level, gained) in [(4, 0), (5, 2), (6, 2), (7, 4), (8, 4), (9, 6)] {
        let set = charming_rpg_engine::world::Edit::Set {
            entity: seat,
            attribute: "CLERIC_LEVEL".into(),
            value: Value::whole(level),
        };
        world.edit(set, None).unwrap();
        let had = LATER_DOMAIN_SPELLS
            .iter()
            .filter(|s| copies(&world, seat, s) == 1)
            .count();
        assert_eq!(had, gained, "at {level}");
    }
}

/// Every spell a subclass gives always prepared, at the level SRD 5.2.1's
/// table for it says, and no other. A druid's lands have a table of their own.
#[test]
fn each_subclass_gives_the_spells_of_its_table() {
    let read = |file: &str| {
        let path = private("systems/fifth").join(file);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let spells = read("spells/spells.csv");
    let is_spell = |id: &str| {
        let start = format!("{id},");
        spells.lines().any(|l| l.starts_with(&start))
    };
    let tables: [(&str, &[(&str, &str)]); 4] = [
        (
            "life",
            &[
                ("3", "aid;bless;cure_wounds;lesser_restoration"),
                ("5", "mass_healing_word;revivify"),
                ("7", "aura_of_life;death_ward"),
                ("9", "greater_restoration;mass_cure_wounds"),
            ],
        ),
        (
            "devotion",
            &[
                ("3", "protection_from_evil_and_good;shield_of_faith"),
                ("5", "aid;zone_of_truth"),
                ("9", "beacon_of_hope;dispel_magic"),
                ("13", "freedom_of_movement;guardian_of_faith"),
                ("17", "commune;flame_strike"),
            ],
        ),
        (
            "draconic_sorcery",
            &[
                ("3", "alter_self;chromatic_orb;command;dragons_breath"),
                ("5", "fear;fly"),
                ("7", "arcane_eye;charm_monster"),
                ("9", "legend_lore;summon_dragon"),
            ],
        ),
        (
            "fiend",
            &[
                ("3", "burning_hands;command;scorching_ray;suggestion"),
                ("5", "fireball;stinking_cloud"),
                ("7", "fire_shield;wall_of_fire"),
                ("9", "geas;insect_plague"),
            ],
        ),
    ];
    for (subclass, wanted) in tables {
        let table = read(&format!("classes/{subclass}.csv"));
        let given: Vec<(String, String)> = table
            .lines()
            .skip(1)
            .filter_map(|row| {
                let (level, features) = row.split_once(',')?;
                let mut ids: Vec<&str> = features.split(';').filter(|f| is_spell(f)).collect();
                ids.sort_unstable();
                (!ids.is_empty()).then(|| (level.to_string(), ids.join(";")))
            })
            .collect();
        let wanted: Vec<(String, String)> = wanted
            .iter()
            .map(|(level, ids)| (level.to_string(), ids.to_string()))
            .collect();
        assert_eq!(given, wanted, "{subclass}");
    }
}

/// A sorcerer's own Chromatic Orb, which Draconic Sorcery gives, is kept too: the
/// level asks for no more than its table gives.
#[test]
fn a_draconic_sorcerer_may_keep_chromatic_orb() {
    let scores = [
        "CHA_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "STR_BASE", "INT_BASE",
    ];
    let mut m = Maker::new("Ilse", 1);
    m.pick("class", &["sorcerer"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array(scores);
    let skills: Vec<String> = m.ids("skills").into_iter().take(2).collect();
    m.pick("skills", &[&skills[0], &skills[1]]);
    for (step, n) in [("languages", 2), ("background_tool", 1), ("cantrips", 4)] {
        let ids: Vec<String> = m.ids(step).into_iter().take(n).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        m.pick(step, &ids);
    }
    m.pick("known_spells", &["chromatic_orb", "sleep"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let two = gain_level(
        &m,
        &m.draft,
        &[
            ("class", &["sorcerer"]),
            ("metamagic", &["quickened_spell", "heightened_spell"]),
            ("known_spells", &["shield_spell", "grease"]),
            ("hp_method", &["average_hp"]),
        ],
    );
    let mut three = start_with(&m, &two, "sorcerer", "draconic_sorcery");
    assert_eq!(three.ids("free_spells"), ["chromatic_orb"]);
    let more = three.ids("known_spells");
    assert!(!more.contains(&"chromatic_orb".to_string()), "{more:?}");
    three.pick("known_spells", &[&more[0], &more[1]]);
    assert!(three.problems().is_empty(), "{:?}", three.problems());
    let (world, seat) = seated(&edit::made_from(&three.draft));
    assert_eq!(
        prepared_line(&world, seat),
        "6 of 6 prepared, 4 always prepared"
    );
    assert_eq!(copies(&world, seat, "Chromatic Orb"), 2);
}

/// A paladin of Devotion who keeps Shield of Faith and puts theirs away
/// after a Long Rest may prepare it again: it is one they chose.
#[test]
fn a_devotion_paladin_may_keep_shield_of_faith_and_prepare_it_again() {
    let m = a_paladin(&["shield_of_faith", "bless"]);
    let two = gain_level(
        &m,
        &m.draft,
        &[
            ("class", &["paladin"]),
            ("style", &["defense"]),
            ("known_spells", &["command"]),
            ("hp_method", &["average_hp"]),
        ],
    );
    let mut three = start_with(&m, &two, "paladin", "devotion");
    assert_eq!(three.ids("free_spells"), ["shield_of_faith"]);
    three.pick("known_spells", &["cure_wounds"]);
    assert!(three.problems().is_empty(), "{:?}", three.problems());
    let (mut world, seat) = seated(&edit::made_from(&three.draft));
    let both = "4 of 4 prepared, 3 always prepared";
    assert_eq!(prepared_line(&world, seat), both);
    offered(&mut world, seat, "unprepare_spell");
    take(&mut world, seat, "Unprepare Shield of Faith");
    take(&mut world, seat, "Prepare Shield of Faith");
    assert_eq!(prepared_line(&world, seat), both);
}

/// A Long Rest for `seat`, whole, as the table has it.
fn rests(world: &mut Game<MemoryStorage>, seat: EntityId) {
    accepted(world.run_command("long_rest", &[seat], BTreeMap::new()));
    if world.time_request().is_some() {
        accepted(world.approve_time_sure());
    }
}

/// The spells which may be replaced now by a new one of the class's list.
fn replaceable(world: &Game<MemoryStorage>, seat: EntityId) -> Vec<String> {
    let mut labels: Vec<String> = world
        .actions_for(seat)
        .into_iter()
        .filter(|o| o.action == "replace_class_spell" && o.unavailable.is_none())
        .map(|o| o.label)
        .collect();
    labels.sort_unstable();
    labels
}

/// Replaces the spell `label` offers with `new`: whether the rules let them.
fn replaces(world: &mut Game<MemoryStorage>, seat: EntityId, label: &str, new: &str) -> bool {
    let offer = world
        .actions_for(seat)
        .into_iter()
        .find(|o| o.label == label)
        .unwrap_or_else(|| panic!("no {label}: {:?}", replaceable(world, seat)));
    let mut given = offer.inputs;
    let wanted = Value::block(charming_rpg_dsl::model::BlockKind::Definition, new);
    given.insert("new".into(), charming_rpg_engine::world::Input::of(&wanted));
    let outcome = world
        .submit_as(Some(seat), "replace_class_spell", &given, Answerer::Player)
        .unwrap();
    matches!(outcome, charming_rpg_engine::Outcome::Accepted { .. })
}

/// "Whenever you finish a Long Rest, you can replace one spell on your list
/// with another Paladin spell for which you have spell slots" (SRD 5.2.1,
/// Paladin). A paladin knows only what they prepare, so the new one is from the
/// class's list. The Divine Smite they chose is one to replace, and the one the
/// class gives is not.
#[test]
fn a_paladin_replaces_a_prepared_spell_with_a_new_one_after_a_long_rest() {
    let m = a_paladin(&["divine_smite", "bless"]);
    let mut two = start(&m, &m.draft, "paladin");
    two.pick("style", &["defense"]);
    two.pick("known_spells", &["command"]);
    two.pick("hp_method", &["average_hp"]);
    let (mut world, seat) = seated(&edit::made_from(&two.draft));
    // Not before a rest
    assert!(replaceable(&world, seat).is_empty());

    rests(&mut world, seat);
    let smite = "Paladin spells: replace Divine Smite";
    assert_eq!(
        replaceable(&world, seat),
        [
            "Paladin spells: replace Bless",
            "Paladin spells: replace Command",
            smite
        ]
    );
    // Not one they have, one of a level they have no slots for, nor one of
    // another class
    for not in ["bless", "divine_smite", "aid", "magic_missile"] {
        assert!(!replaces(&mut world, seat, smite, not), "{not}");
    }
    assert!(replaces(&mut world, seat, smite, "shield_of_faith"));
    assert_eq!(
        prepared_line(&world, seat),
        "3 of 3 prepared, 1 always prepared"
    );
    assert_eq!(copies(&world, seat, "Divine Smite"), 1);
    assert_eq!(copies(&world, seat, "Shield of Faith"), 1);

    // One for each rest, by this or by Unprepare
    assert!(replaceable(&world, seat).is_empty());
    let away = world.actions_for(seat).into_iter();
    let away = away
        .filter(|o| o.label == "Unprepare Bless")
        .map(|o| o.inputs);
    for given in away.collect::<Vec<_>>() {
        let outcome = world.submit_as(Some(seat), "unprepare_spell", &given, Answerer::Player);
        assert!(
            !matches!(
                outcome.unwrap(),
                charming_rpg_engine::Outcome::Accepted { .. }
            ),
            "a second change"
        );
    }
}

/// A spell put away first is the one to replace, as the rest changes one; and
/// a change made by Unprepare and Prepare is the rest's.
#[test]
fn a_paladin_who_put_a_spell_away_replaces_that_one() {
    let m = a_paladin(&["command", "bless"]);
    let (mut world, seat) = seated(&m.draft);
    rests(&mut world, seat);
    take(&mut world, seat, "Unprepare Bless");
    assert_eq!(prepared_line(&world, seat), "1 of 2 prepared");
    let bless = "Paladin spells: replace Bless";
    assert_eq!(replaceable(&world, seat), [bless]);
    assert!(replaces(&mut world, seat, bless, "heroism"));
    assert_eq!(prepared_line(&world, seat), "2 of 2 prepared");
    assert_eq!(copies(&world, seat, "Bless"), 0);
    assert!(replaceable(&world, seat).is_empty());

    let (mut world, seat) = seated(&m.draft);
    rests(&mut world, seat);
    take(&mut world, seat, "Unprepare Bless");
    take(&mut world, seat, "Prepare Bless");
    assert!(replaceable(&world, seat).is_empty());
}

/// A ranger's, the same, but not the Hunter's Mark Favored Enemy gives; and a
/// fight ends the chance.
#[test]
fn a_ranger_replaces_a_prepared_spell_but_not_hunters_mark() {
    let scores = [
        "DEX_BASE", "WIS_BASE", "CON_BASE", "STR_BASE", "CHA_BASE", "INT_BASE",
    ];
    let skills = ["skill_insight", "skill_nature", "skill_stealth"];
    let m = a_first_level("ranger", scores, &skills, &["cure_wounds", "longstrider"]);
    let (mut world, seat) = seated(&m.draft);
    rests(&mut world, seat);
    let cure = "Ranger spells: replace Cure Wounds";
    assert_eq!(
        replaceable(&world, seat),
        [cure, "Ranger spells: replace Longstrider"]
    );
    assert!(!replaces(&mut world, seat, cure, "hunters_mark"));
    assert!(replaces(&mut world, seat, cure, "goodberry"));
    assert_eq!(
        prepared_line(&world, seat),
        "2 of 2 prepared, 1 always prepared"
    );

    let (mut world, seat) = seated(&m.draft);
    rests(&mut world, seat);
    let goblin = world.by_key("goblin_1").unwrap();
    accepted(world.set_encounter(true, Some(vec![seat, goblin])));
    assert!(replaceable(&world, seat).is_empty());
    accepted(world.set_encounter(false, None));
    assert!(replaceable(&world, seat).is_empty());
}
