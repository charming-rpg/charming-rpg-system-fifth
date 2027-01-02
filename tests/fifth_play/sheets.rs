//! What the sheet, the cards and the log say.

use super::*;

/// A check's line in the Log says its working: the total, the d20 and what
/// was added, "14 (d20 11 +3) against 12", for a failure as for a success.
#[test]
fn a_checks_line_says_the_die_and_what_was_added() {
    let (mut won, mut lost) = (0, 0);
    for seed in 1..=12 {
        for dc in [5, 30] {
            let mut game = crypt(seed);
            let ilse = id(&game, "ilse");
            let args = BTreeMap::from([
                ("skill".to_string(), Value::String("Arcana".into())),
                ("dc".to_string(), Value::whole(dc)),
            ]);
            accepted(ask_and_answer(&mut game, "check", ilse, args));
            let log = game.event_log();
            let said = log
                .iter()
                .find(|l| l.starts_with("Ilse tries Arcana: "))
                .unwrap_or_else(|| panic!("{log:?}"));
            // "Ilse tries Arcana: 14 (d20 11 +3) against 5, a success."
            let rest = said.strip_prefix("Ilse tries Arcana: ").unwrap();
            let (total, rest) = rest.split_once(" (d20 ").unwrap();
            let (working, rest) = rest.split_once(") against ").unwrap();
            assert_eq!(
                rest,
                format!(
                    "{dc}, {}.",
                    if total.parse::<i64>().unwrap() >= dc {
                        "a success"
                    } else {
                        "a failure"
                    }
                ),
                "{said}"
            );
            let mut parts = working.split(' ');
            let die: i64 = parts.next().unwrap().parse().unwrap();
            let added: i64 = parts.next().map_or(0, |a| a.parse().unwrap());
            assert!(parts.next().is_none(), "{said}");
            assert_eq!(die + added, total.parse::<i64>().unwrap(), "{said}");
            assert_eq!(
                die.to_string(),
                last_roll(&game, "check").natural.to_string(),
                "{said}"
            );
            if rest.ends_with("a success.") {
                won += 1;
            } else {
                lost += 1;
            }
        }
    }
    assert!(won > 0 && lost > 0, "{won} {lost}");
}

/// With disadvantage the line says both dice and which was kept.
#[test]
fn a_checks_line_says_both_dice_with_disadvantage() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    start(&mut game, ilse, "poisoned");
    let args = BTreeMap::from([
        ("skill".to_string(), Value::String("Arcana".into())),
        ("dc".to_string(), Value::whole(12)),
    ]);
    accepted(ask_and_answer(&mut game, "check", ilse, args));
    let log = game.event_log();
    let said = log
        .iter()
        .find(|l| l.starts_with("Ilse tries Arcana: "))
        .unwrap_or_else(|| panic!("{log:?}"));
    assert!(said.contains(" (d20 ") && said.contains(" and "), "{said}");
    assert!(said.contains(" kept"), "{said}");
}

/// Hit points are held between 0 and their maximum, however they change.
#[test]
fn hit_points_stay_between_0_and_their_maximum() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let most = number(&game, wren, "HP_MAX");
    let heal = BTreeMap::from([("plus".to_string(), Value::whole(1000))]);
    accepted(game.run_command("heal", &[wren], heal).unwrap());
    assert_eq!(number(&game, wren, "HP"), most);
    let harm = BTreeMap::from([
        ("plus".to_string(), Value::whole(most + 3)),
        ("kind".to_string(), Value::String("fire".into())),
    ]);
    accepted(game.run_command("deal_damage", &[wren], harm).unwrap());
    assert_eq!(number(&game, wren, "HP"), 0);
}

/// Wren, with Alert, shows Initiative as she rolls it: her Dexterity and
/// her Proficiency Bonus, +5, not her Dexterity alone.
#[test]
fn the_sheet_shows_initiative_with_alert() {
    let game = crypt(1);
    let wren = id(&game, "wren");
    let sheet = game
        .sheet_for("character", wren, None, Viewer::gm(None))
        .unwrap();
    let shown = format!("{sheet:?}");
    let at = shown
        .find("label: \"Initiative\"")
        .expect("an Initiative stat");
    let rest = &shown[at..];
    let text = rest[rest.find("text: \"").unwrap() + 7..]
        .split('"')
        .next()
        .unwrap();
    assert_eq!(text, "+5", "{rest:.300}");
}

/// The sheet says the experience, near the level, and what the next level
/// needs (SRD 5.2.1, Character Advancement): a player whose ending gave 200
/// XP finds it there, not only in the GM's edit of values.
#[test]
fn the_sheet_shows_experience_and_what_the_next_level_needs() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let give = Edit::Set {
        entity: wren,
        attribute: "XP".into(),
        value: Value::whole(200),
    };
    game.edit(give, None).unwrap();
    let text = |game: &Game<MemoryStorage>| {
        let sheet = game
            .sheet_for("character", wren, None, Viewer::player(Some(wren)))
            .unwrap();
        let shown = format!("{sheet:?}");
        let at = shown
            .find("label: \"Experience\"")
            .expect("an Experience row");
        let rest = &shown[at..];
        rest[rest.find("text: \"").unwrap() + 7..]
            .split('"')
            .next()
            .unwrap()
            .to_string()
    };
    // Wren is 3rd level, and 4th needs 2,700 (levels.csv)
    assert_eq!(text(&game), "200 XP, 2700 for level 4");
    // At 20th level there is no next
    let top = Edit::Set {
        entity: wren,
        attribute: "LEVEL".into(),
        value: Value::whole(20),
    };
    game.edit(top, None).unwrap();
    assert_eq!(text(&game), "200 XP");
}

/// Preparing spells and attuning to an item take a rest (SRD 5.2.1 changes
/// prepared spells on a Long Rest and attunes during a Short Rest), so they
/// are not offered in an Encounter.
#[test]
fn preparing_spells_and_attuning_are_not_offered_in_an_encounter() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    let made = Edit::Create {
        description: None,
        key: Some("cloak_of_protection".into()),
        name: "cloak".into(),
        entity_type: None,
        definition: Some("cloak_of_protection".into()),
        location: None,
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let cloak = id(&game, "cloak_of_protection");
    let into = Edit::Move {
        entity: cloak,
        to: ilse,
        holder: Some("cloak".into()),
    };
    game.edit(into, None).unwrap();
    assert!(!labels(&game, ilse, "unprepare_spell").is_empty());
    assert!(!labels(&game, ilse, "attune").is_empty());
    let goblin = id(&game, "goblin_1");
    accepted(game.set_encounter(true, Some(vec![ilse, goblin])).unwrap());
    for action in ["unprepare_spell", "prepare_spell", "attune"] {
        assert!(labels(&game, ilse, action).is_empty(), "{action}");
    }
}

/// A magic item's card heads its text with its category and rarity, so the
/// hand-written ones have a rarity too (SRD 5.2.1, Magic Items).
#[test]
fn the_hand_written_magic_items_have_their_rarity() {
    let mut game = crypt(1);
    for (key, rarity) in [
        ("cloak_of_protection", "uncommon"),
        ("boots_of_elvenkind", "uncommon"),
        ("wand_of_magic_missiles", "uncommon"),
        ("potion_of_healing", "common"),
        ("potion_of_healing_greater", "uncommon"),
        ("potion_of_healing_superior", "rare"),
        ("potion_of_healing_supreme", "very rare"),
    ] {
        let made = Edit::Create {
            description: None,
            key: Some(key.into()),
            name: key.into(),
            entity_type: None,
            definition: Some(key.into()),
            location: None,
            holder: None,
            values: BTreeMap::new(),
        };
        game.edit(made, None).unwrap();
        let item = id(&game, key);
        let got = game.attribute(item, "RARITY").unwrap();
        assert!(
            matches!(&got, Value::String(t) if t == rarity),
            "{key}: {got:?}"
        );
    }
}

/// The Crypt's Ilse is a whole 3rd-level high elf wizard, made by the
/// maker's choices (SRD 5.2.1, Wizard): three cantrips of her class, a
/// spellbook of six spells and two more for each level after the first,
/// and an Evoker's two free evocations beside them; a background, with its
/// Magic Initiate; and her kit, a spellbook and a pack, and gold.
#[test]
fn the_crypts_ilse_is_a_whole_wizard() {
    let game = crypt(1);
    let ilse = id(&game, "ilse");
    let held = |holder: &str| -> Vec<String> {
        let mut found: Vec<String> = game
            .world()
            .entities
            .into_iter()
            .filter(|e| {
                e.location
                    .as_ref()
                    .is_some_and(|l| l.parent() == ilse && l.holder() == Some(holder))
            })
            .filter_map(|e| e.definition.clone())
            .collect();
        found.sort();
        found
    };
    assert_eq!(held("background"), ["sage"]);
    // Ten by her levels, two of Evocation Savant's beside them, and Magic
    // Initiate's Shield, which is the feat's and not the book's
    let known = |kind: &str| -> Vec<String> {
        let mut names: Vec<String> = game
            .abilities_of(ilse, Viewer::gm(None))
            .into_iter()
            .filter(|a| a.kind == kind)
            .map(|a| a.name)
            .collect();
        names.sort();
        names
    };
    let spells = known("spell");
    // Thirteen of her own, and Detect Magic again from her lineage at 3rd level
    assert_eq!(spells.len(), 14, "{spells:?}");
    for printed in [
        "Magic Missile",
        "Burning Hands",
        "Sleep",
        "Misty Step",
        "Hold Person",
        "Scorching Ray",
        "Shatter",
        "Shield",
    ] {
        assert!(
            spells.contains(&printed.to_string()),
            "{printed}: {spells:?}"
        );
    }
    // Three cantrips of the class, Magic Initiate's two, and her lineage's
    let cantrips = known("cantrip");
    assert_eq!(cantrips.len(), 6, "{cantrips:?}");
    assert!(cantrips.contains(&"Ray of Frost".to_string()));
    let pack = held("pack");
    for kept in ["spellbook", "scholars_pack", "robe"] {
        assert!(
            pack.iter().any(|d| d.as_str() == kept),
            "{kept} in {pack:?}"
        );
    }
    assert!(number(&game, ilse, "GOLD") > 0);
    // Her scores are as they were printed, her background's raise inside them
    assert_eq!(number(&game, ilse, "INT"), 17);
    assert_eq!(number(&game, ilse, "CON"), 14);
    assert_eq!(number(&game, ilse, "HP_MAX"), 20);
}

/// A Potion of Healing weighs half a pound (SRD 5.2.1, Adventuring Gear).
#[test]
fn a_potion_weighs_half_a_pound() {
    let game = crypt(1);
    let potion = id(&game, "brannoc_potion");
    let weight = game.attribute(potion, "WEIGHT").unwrap();
    assert!(
        matches!(&weight, Value::Number(n) if n.to_string() == "0.5"),
        "{weight:?}"
    );
}

/// A hit's own damage, its dice and what its ability adds, is said as one
/// number of its type: a goblin's scimitar, 1d6 + 2, as "7 slashing", not
/// "5 slashing, 2 slashing", which reads as two hits.
#[test]
fn a_hits_own_damage_is_said_as_one_number() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, brannoc, 6, 3);
        let given = game
            .actions_for(goblin)
            .into_iter()
            .find(|o| {
                o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(brannoc))
            })
            .unwrap()
            .inputs;
        let hp = number(&game, brannoc, "HP");
        game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
            .unwrap();
        while game.prompt().is_some() {
            game.answer(false, Answerer::Player).unwrap();
        }
        let lost = hp - number(&game, brannoc, "HP");
        if lost == 0 {
            continue;
        }
        let said = said(&game);
        assert!(
            said.contains(&format!(
                "Brannoc takes {lost} damage from {lost} slashing."
            )),
            "{said:?}"
        );
        return;
    }
    panic!("the goblin never hit");
}

/// An area spell's range is on the spell, for the sheet, and in its
/// pattern's row, where the engine reads where its area may be placed with
/// only `self` (see An area's range reading the spell, in BACKLOG.md): the
/// two must say the same
#[test]
fn an_area_spells_range_is_the_same_on_the_spell_and_its_row() {
    let mut spells = plain_rows("spells/spells.csv");
    spells.extend(plain_rows("spells/cantrips.csv"));
    let areas = plain_rows("spells/spell_save_areas.csv");
    assert!(!areas.is_empty());
    for row in &areas {
        let spell = spells
            .iter()
            .find(|s| s["id"] == row["SPELL"])
            .unwrap_or_else(|| panic!("no spell {}", row["SPELL"]));
        assert_eq!(
            spell["RANGE"], row["RANGE"],
            "{}'s range differs between spells and spell_save_areas.csv",
            row["SPELL"]
        );
    }
}

/// Damage ends Sleep's first stage as it ends the second: "The spell ends on
/// a target if it takes damage" (SRD 5.2.1).
#[test]
fn damage_ends_a_drowsy_creatures_sleep() {
    let mut game = crypt(1);
    let goblin = id(&game, "goblin_1");
    start(&mut game, goblin, "drowsy");
    assert!(has(&game, goblin, "drowsy"));
    let given = BTreeMap::from([
        ("dice".to_string(), Value::String("".into())),
        ("plus".to_string(), Value::whole(1)),
        ("kind".to_string(), Value::String("slashing".into())),
    ]);
    accepted(game.run_command("deal_damage", &[goblin], given).unwrap());
    assert!(!has(&game, goblin, "drowsy"));
}

/// Second Wind cannot be taken with no use left (SRD 5.2.1: twice a rest).
#[test]
fn second_wind_is_not_offered_with_no_use_left() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    for _ in 0..2 {
        let hurt = Edit::Set {
            entity: brannoc,
            attribute: "HP".into(),
            value: Value::whole(5),
        };
        game.edit(hurt, None).unwrap();
        let given = offer(&game, brannoc, "second_wind", "Second Wind");
        accepted(take(&mut game, brannoc, "second_wind", given));
        game.advance_time(1).unwrap();
    }
    let listed: Vec<_> = game
        .actions_for(brannoc)
        .into_iter()
        .filter(|o| o.action == "second_wind" && o.unavailable.is_none())
        .collect();
    assert!(listed.is_empty(), "{listed:?}");
    // Listed at all, it says why it cannot be taken
    let said = game
        .actions_for(brannoc)
        .into_iter()
        .find(|o| o.action == "second_wind")
        .and_then(|o| o.unavailable);
    assert!(
        said.as_ref().is_some_and(|s| s.contains("no uses left")),
        "{said:?}"
    );
}

/// Help is not offered for the dead: Brannoc, beside Tamsin, may help her,
/// and may not once she is dead.
#[test]
fn help_is_not_offered_for_the_dead() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let tamsin = id(&game, "tamsin");
    let helps = |game: &Game<MemoryStorage>| {
        labels(game, brannoc, "help")
            .iter()
            .filter(|l| l.contains("Tamsin"))
            .count()
    };
    assert_eq!(helps(&game), 1, "{:?}", labels(&game, brannoc, "help"));
    start(&mut game, tamsin, "dead");
    assert_eq!(helps(&game), 0);
}

/// What the packs weigh and cost, from SRD 5.2.1's Adventuring Gear table.
#[test]
fn packs_weigh_what_the_srd_says() {
    let mut game = crypt(1);
    for (key, weight, cost) in [
        ("burglars_pack", "42", "16"),
        ("diplomats_pack", "39", "39"),
        ("dungeoneers_pack", "55", "12"),
        ("entertainers_pack", "58.5", "40"),
        ("explorers_pack", "55", "10"),
        ("priests_pack", "29", "33"),
        ("scholars_pack", "22", "40"),
    ] {
        let item = made_from(&mut game, key);
        for (attribute, expected) in [("WEIGHT", weight), ("COST", cost)] {
            let got = game.attribute(item, attribute).unwrap();
            assert!(
                matches!(&got, Value::Number(n) if n.to_string() == expected),
                "{key} {attribute}: {got:?}"
            );
        }
    }
}

/// Each pack unpacks into what SRD 5.2.1 says it contains, which weighs what
/// its Adventuring Gear table says the pack does, and the pack is gone. Not in a
/// fight.
#[test]
fn a_pack_unpacks_into_its_contents() {
    for (key, things, (kind, many)) in [
        ("burglars_pack", 30, ("candle", 10)),
        ("diplomats_pack", 27, ("ink_pen", 5)),
        ("dungeoneers_pack", 28, ("torch", 10)),
        ("entertainers_pack", 27, ("costume", 3)),
        ("explorers_pack", 27, ("rations", 10)),
        ("priests_pack", 13, ("holy_water", 1)),
        ("scholars_pack", 17, ("oil", 10)),
    ] {
        let mut game = crypt(1);
        let brannoc = id(&game, "brannoc");
        let made_of = |game: &Game<MemoryStorage>, definition: &str| -> Vec<EntityId> {
            (game.world().entities.into_iter())
                .filter(|e| e.definition.as_deref() == Some(definition))
                .map(|e| e.id)
                .collect()
        };
        let all = |game: &Game<MemoryStorage>| game.world().entities.len();
        let item = Value::block(charming_rpg_dsl::model::BlockKind::Definition, key);
        accepted(
            game.run_command("give_item", &[brannoc], [("item".into(), item)].into())
                .unwrap(),
        );
        // The one just given, as Ilse has a Scholar's Pack of her own
        let pack = made_of(&game, key).into_iter().max().unwrap();
        let weight = |game: &Game<MemoryStorage>, item: EntityId| {
            let Value::Number(n) = game.attribute(item, "WEIGHT").unwrap() else {
                panic!("{key}: a weight is a number");
            };
            n.thousandths()
        };
        let packed = weight(&game, pack);
        let had: std::collections::BTreeSet<_> =
            game.world().entities.iter().map(|e| e.id).collect();
        let had_kind = made_of(&game, kind).len();

        let unpack = offer(&game, brannoc, "unpack", "Unpack ");
        accepted(take(&mut game, brannoc, "unpack", unpack));
        assert!(!made_of(&game, key).contains(&pack), "{key}");
        assert_eq!(all(&game), had.len() - 1 + things, "{key}");
        assert_eq!(made_of(&game, kind).len(), had_kind + many, "{key}");
        let now: Vec<EntityId> = (game.world().entities.iter())
            .map(|e| e.id)
            .filter(|e| !had.contains(e))
            .collect();
        let unpacked: i64 = now.iter().map(|e| weight(&game, *e)).sum();
        assert_eq!(unpacked, packed, "{key}");
    }
}

/// A pack is not unpacked in a fight.
#[test]
fn a_pack_stays_packed_in_a_fight() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let item = Value::block(
        charming_rpg_dsl::model::BlockKind::Definition,
        "explorers_pack",
    );
    accepted(
        game.run_command("give_item", &[brannoc], [("item".into(), item)].into())
            .unwrap(),
    );
    assert_eq!(labels(&game, brannoc, "unpack").len(), 1);
    let goblin = id(&game, "goblin_1");
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    assert!(labels(&game, brannoc, "unpack").is_empty());
}

/// What gear weighs and costs, from SRD 5.2.1's Adventuring Gear, Arcane
/// Focuses, Druidic Focuses and Holy Symbols tables: in pounds and gp, a part of
/// either too.
#[test]
fn gear_weighs_and_costs_what_the_srd_says() {
    let mut game = crypt(1);
    for (key, weight, cost) in [
        ("acid", "1", "25"),
        ("antitoxin", "0", "50"),
        ("backpack", "5", "2"),
        ("basket", "2", "0.4"),
        ("candle", "0", "0.01"),
        ("flask", "1", "0.02"),
        ("focus_staff", "4", "5"),
        ("holy_reliquary", "2", "5"),
        ("lamp", "1", "0.5"),
        ("mirror", "0.5", "5"),
        ("oil", "1", "0.1"),
        ("pole", "7", "0.05"),
        ("sack", "0.5", "0.01"),
        ("spyglass", "1", "1000"),
        ("waterskin", "5", "0.2"),
        ("yew_wand", "1", "10"),
    ] {
        let item = made_from(&mut game, key);
        for (attribute, expected) in [("WEIGHT", weight), ("COST", cost)] {
            let got = game.attribute(item, attribute).unwrap();
            assert!(
                matches!(&got, Value::Number(n) if n.to_string() == expected),
                "{key} {attribute}: {got:?}"
            );
        }
    }
}

/// A magic item costs what SRD 5.2.1's Magic Item Rarities and Values table
/// gives for its rarity, halved for a consumable other than a Spell Scroll,
/// which costs 30 GP, as a cantrip's does (see Where Fifth differs from the SRD in PLAN.md).
#[test]
fn magic_items_cost_by_rarity() {
    let mut game = crypt(1);
    for (key, cost) in [
        ("amulet_of_health", "4000"),
        ("potion_of_climbing", "50"),
        ("potion_of_flying", "20000"),
        ("dust_of_disappearance", "200"),
        ("hat_of_many_spells", "40000"),
        ("spell_scroll", "30"),
    ] {
        let item = made_from(&mut game, key);
        let got = game.attribute(item, "COST").unwrap();
        assert!(
            matches!(&got, Value::Number(n) if n.to_string() == cost),
            "{key}: {got:?}"
        );
    }
}

/// No magic item costs 0 but an artifact, which is priceless (SRD 5.2.1,
/// Magic Item Rarities and Values); one of varying rarity, a Spell Scroll
/// among them, costs what its least costly kind does.
#[test]
fn no_magic_item_but_the_scroll_and_the_artifact_costs_nothing() {
    let mut game = crypt(1);
    let mut keys = vec![
        "cloak_of_protection".to_string(),
        "boots_of_elvenkind".to_string(),
        "wand_of_magic_missiles".to_string(),
        "potion_of_healing_greater".to_string(),
        "potion_of_healing_superior".to_string(),
        "potion_of_healing_supreme".to_string(),
    ];
    for file in [
        "items/magic_items.csv",
        "items/magic_weapons.csv",
        "items/magic_armour.csv",
    ] {
        // A description over several lines leaves lines which are no row
        keys.extend(
            plain_rows(file)
                .into_iter()
                .map(|row| row["id"].clone())
                .filter(|key| {
                    !key.is_empty()
                        && key
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                }),
        );
    }
    let mut free = vec![];
    for key in keys {
        let item = made_from(&mut game, &key);
        let got = game.attribute(item, "COST").unwrap();
        if matches!(&got, Value::Number(n) if n.to_string() == "0") {
            free.push(key);
        }
    }
    free.sort();
    assert_eq!(free, ["dragon_orb"]);
    for (key, cost) in [
        ("belt_of_giant_strength", "4000"),
        ("potion_of_giant_strength", "200"),
        ("magic_ammunition", "20"),
        ("potion_of_healing_superior", "2000"),
    ] {
        let item = made_from(&mut game, key);
        let got = game.attribute(item, "COST").unwrap();
        assert!(
            matches!(&got, Value::Number(n) if n.to_string() == cost),
            "{key}: {got:?}"
        );
    }
}

/// An entity made from a definition, to read what it gives.
fn made_from(game: &mut Game<MemoryStorage>, definition: &str) -> EntityId {
    let made = Edit::Create {
        description: None,
        key: Some(format!("made_{definition}")),
        name: definition.into(),
        entity_type: None,
        definition: Some(definition.into()),
        location: None,
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    id(game, &format!("made_{definition}"))
}

/// An item reads as SRD 5.2.1 sets it out, by Fifth's cards and pages
/// (Fifth's fields in Fifth's PLAN.md): a magic item's line, its charges and what
/// returns them, its table laid out; a weapon's damage and mastery; armour's
/// class, Strength and Stealth; and a curse said to the GM alone.
#[test]
fn an_item_reads_as_the_srd_sets_it_out() {
    fn shown(
        game: &Game<MemoryStorage>,
        sheet: &str,
        e: EntityId,
        viewer: Viewer,
    ) -> BTreeMap<String, String> {
        let model = game.sheet_for(sheet, e, None, viewer).unwrap();
        let mut out = BTreeMap::new();
        for p in model
            .columns
            .iter()
            .flat_map(|c| &c.groups)
            .flat_map(|g| &g.parts)
        {
            match p {
                charming_rpg_engine::sheet::PartModel::Row { path, value, .. }
                | charming_rpg_engine::sheet::PartModel::Text { path, value, .. } => {
                    out.insert(path.clone(), value.text.clone());
                }
                _ => {}
            }
        }
        out
    }
    let mut game = crypt(1);
    let make = |game: &mut Game<MemoryStorage>, definition: &str| -> EntityId {
        let made = Edit::Create {
            description: None,
            key: Some(format!("test_{definition}")),
            name: definition.into(),
            entity_type: None,
            definition: Some(definition.into()),
            location: None,
            holder: None,
            values: BTreeMap::new(),
        };
        game.edit(made, None).unwrap();
        id(game, &format!("test_{definition}"))
    };
    // The hand-written Wand of Magic Missiles is headed a Wand, as SRD 5.2.1 has it
    let wand = make(&mut game, "wand_of_magic_missiles");
    let wand = shown(&game, "item", wand, Viewer::gm(None));
    assert_eq!(wand["about/about/line"], "*Wand, Uncommon*");
    let staff = make(&mut game, "staff_of_healing");
    let staff = shown(&game, "magic_item", staff, Viewer::gm(None));
    assert_eq!(
        staff["about/about/line"],
        "*Staff, Rare (Requires Attunement by a bard, cleric or druid)*"
    );
    assert_eq!(staff["about/about/charges"], "10");
    assert_eq!(
        staff["about/about/regains"],
        "1d6 + 4 expended charges daily at dawn"
    );
    assert!(
        staff["about/about/about"].contains("| Spell | Charge Cost |\n|---|---|"),
        "{staff:?}"
    );

    let sword = make(&mut game, "longsword");
    let sword = shown(&game, "weapon", sword, Viewer::gm(None));
    assert_eq!(sword["about/about/damage"], "1d8 slashing");
    assert_eq!(sword["about/about/mastery"], "Sap");
    assert!(
        !sword.contains_key("about/about/line"),
        "a mundane weapon has no line: {sword:?}"
    );
    // Its properties as the SRD's weapon table writes them, its cost in
    // coins, and no text, as a mundane weapon's says only what these do
    assert_eq!(sword["about/about/properties"], "versatile (1d10)");
    assert_eq!(sword["about/about/cost"], "15 gp");
    assert!(!sword.contains_key("about/about/about"), "{sword:?}");

    let mail = make(&mut game, "chain_mail");
    let mail = shown(&game, "armour", mail, Viewer::gm(None));
    assert_eq!(mail["about/about/kind"], "Heavy armour");
    assert_eq!(mail["about/about/ac"], "16");
    assert_eq!(mail["about/about/strength"], "13");
    assert_eq!(mail["about/about/stealth"], "Disadvantage");

    let cursed = make(&mut game, "armor_of_vulnerability_padded");
    let brannoc = id(&game, "brannoc");
    let to_gm = shown(&game, "armour", cursed, Viewer::gm(None));
    assert_eq!(
        to_gm["about/about/line"],
        "*Armour, Rare (Requires Attunement)*"
    );
    assert_eq!(to_gm["about/about/cursed"], "Yes");
    let to_player = shown(&game, "armour", cursed, Viewer::player(Some(brannoc)));
    assert!(
        !to_player.contains_key("about/about/cursed"),
        "{to_player:?}"
    );
}

/// Aid's hit points, given as its status starts, are said in the Log: whose
/// rose, by how much, and from what.
#[test]
fn aids_hit_points_are_said_in_the_log() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    let given = offer(&game, tamsin, "aid", "Aid");
    accepted(take(&mut game, tamsin, "aid", given));
    assert!(has(&game, brannoc, "aided"));
    let said = "Brannoc's hit points and maximum rise by 5 from Aid.";
    let log = game.event_log();
    assert!(log.iter().any(|l| l == said), "{said}: {log:?}");
}

/// Healing with no roll is said in the Log as a rolled heal is: who healed
/// whom, and by how much, in the game's words, not only that hit points
/// "went from 1 to 11".
#[test]
fn lay_on_hands_says_who_healed_whom_by_how_much() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let brannoc = id(&game, "brannoc");
    take_class(&mut game, tamsin, "paladin", 6);
    let hurt = Edit::Set {
        entity: brannoc,
        attribute: "HP".into(),
        value: Value::whole(1),
    };
    game.edit(hurt, None).unwrap();
    stand(&mut game, tamsin, 2, 5);
    let mut given = offer(&game, tamsin, "lay_on_hands", "Lay On Hands on Brannoc");
    given.insert("cure".to_string(), Input::of(&Value::String(String::new())));
    given.insert("amount".to_string(), Input::of(&Value::whole(10)));
    accepted(take(&mut game, tamsin, "lay_on_hands", given));
    let log = game.event_log();
    let said = "Tamsin lays hands on Brannoc, who regains 10 hit points.";
    assert!(log.iter().any(|l| l == said), "{log:?}");
}

/// Every attack's line in the Log says the d20 and what was added, as a
/// check's does: "Brannoc attacks Goblin warrior: 14 (d20 11 +3) against AC
/// 15. A miss." A weapon attack, a spell attack and a monk's strikes alike.
#[test]
fn an_attacks_line_says_the_die_and_what_was_added() {
    // The working of the first line with `needle` in it: the total, then
    // the die and what was added, which sum to it
    let check = |game: &Game<MemoryStorage>, needle: &str, roll_name: &str, count: usize| {
        let log = game.event_log();
        let line = log
            .iter()
            .rev()
            .find(|l| l.contains(needle))
            .unwrap_or_else(|| panic!("{needle}: {log:?}"));
        let mut rest = line.split(": ").skip(1).collect::<Vec<_>>().join(": ");
        // Flurry says each strike, "...: 14 (d20 11 +3), a hit; then ..."
        let mut dice = vec![];
        while let Some((total, tail)) = rest.split_once(" (d20 ") {
            let total: i64 = total.rsplit(' ').next().unwrap().parse().unwrap();
            let (working, tail) = tail.split_once(')').unwrap();
            let mut parts = working.split(' ');
            let die: i64 = parts.next().unwrap().parse().unwrap();
            let added: i64 = parts.next().map_or(0, |a| a.parse().unwrap());
            assert_eq!(die + added, total, "{line}");
            dice.push(die);
            rest = tail.to_string();
        }
        assert_eq!(dice.len(), count, "{line}");
        let rolled: Vec<i64> = game
            .timeline()
            .unwrap()
            .iter()
            .filter_map(|e| match &e.kind {
                EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == roll_name) => {
                    Some(record.natural.to_string().parse::<i64>().unwrap())
                }
                _ => None,
            })
            .collect();
        assert!(
            rolled.ends_with(&dice),
            "{line}: dice {dice:?} of {rolled:?}"
        );
        line.clone()
    };

    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let place = Edit::Place {
        entity: brannoc,
        map: None,
        at: Point::whole(6, 3).unwrap(),
        facing: None,
    };
    game.edit(place, None).unwrap();
    let given = offer(&game, brannoc, "attack", "Attack Goblin");
    let given = Inputs::from([("target".to_string(), given["target"].clone())]);
    accepted(take(&mut game, brannoc, "attack", given));
    let line = check(&game, "Brannoc attacks Goblin", "attack", 1);
    assert!(line.contains(") against AC "), "{line}");

    let mut game = crypt(1);
    let wren = id(&game, "wren");
    take_class(&mut game, wren, "monk", 2);
    stand(&mut game, wren, 6, 3);
    let strike = offer(
        &game,
        wren,
        "martial_arts_strike",
        "Martial Arts: strike Goblin",
    );
    accepted(take(&mut game, wren, "martial_arts_strike", strike));
    let line = check(&game, "Wren strikes Goblin", "attack", 1);
    assert!(line.contains(") against AC "), "{line}");
    assert!(
        line.ends_with("A hit.") || line.ends_with("A miss."),
        "{line}"
    );
    game.advance_time(1).unwrap();
    let flurry = offer(&game, wren, "flurry_of_blows", "Flurry of Blows on Goblin");
    accepted(take(&mut game, wren, "flurry_of_blows", flurry));
    let line = check(&game, "Wren strikes twice", "attack", 2);
    assert!(line.contains("), a "), "{line}");
    // A cantrip's attack says its die and what was added the same way
    let defs = crypt_defs_with(SORCERER, SEAT_SABLE, "seeking");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let sable = id(&game, "sable");
    let bolt = offer(&game, sable, "fire_bolt", "Fire Bolt at Goblin");
    take(&mut game, sable, "fire_bolt", bolt);
    while game.prompt().is_some() {
        game.answer(false, Answerer::Player).unwrap();
    }
    let line = check(&game, "Sable hurls fire", "attack", 1);
    assert!(
        line.ends_with("A hit.") || line.ends_with("A miss."),
        "{line}"
    );

    // Heightened Focus (10th level) says its third strike as the first two
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    take_class(&mut game, wren, "monk", 10);
    stand(&mut game, wren, 6, 3);
    let flurry = offer(&game, wren, "flurry_of_blows", "Flurry of Blows on Goblin");
    take(&mut game, wren, "flurry_of_blows", flurry);
    // Each hit asks about Stunning Strike
    while game.prompt().is_some() {
        game.answer(false, Answerer::Player).unwrap();
    }
    let line = check(&game, "Wren strikes three times", "attack", 3);
    assert!(line.contains("), a "), "{line}");
}
