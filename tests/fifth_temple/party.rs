//! The party as it was written, and its sheets.

use super::*;

/// Each class with Weapon Mastery says its own: how many kinds, and which
/// weapons (SRD 5.2.1, each class's Level 1: Weapon Mastery), and the sheet
/// says which weapons the character has mastered.
#[test]
fn each_class_has_its_own_weapon_mastery_text_and_the_sheet_lists_them() {
    let game = temple();
    let mastery = |game: &Game<MemoryStorage>, who: EntityId| -> Vec<String> {
        game.abilities_of(who, Viewer::gm(None))
            .into_iter()
            .filter(|a| a.name == "Weapon Mastery")
            .map(|a| a.description)
            .collect()
    };
    // Wren, a rogue: two kinds, with Daggers and Shortbows, not the Fighter's
    let wren = id(&game, "wren");
    let text = mastery(&game, wren).join("\n");
    assert!(text.contains("two kinds of weapons"), "{text}");
    assert!(text.contains("Daggers and Shortbows"), "{text}");
    assert!(!text.contains("Fighter"), "{text}");
    // Brannoc, a fighter: three kinds, by the Fighter's table
    let brannoc = id(&game, "brannoc");
    let text = mastery(&game, brannoc).join("\n");
    assert!(text.contains("three kinds"), "{text}");
    assert!(text.contains("Fighter Features"), "{text}");
    // The other classes, taken by Ilse, say theirs
    for (class, says, not) in [
        ("barbarian", "Simple or Martial Melee weapons", "Fighter"),
        ("paladin", "Longswords and Javelins", "Features table"),
        ("ranger", "Longbows and Shortswords", "Features table"),
    ] {
        let mut other = temple();
        let ilse = id(&other, "ilse");
        take_class(&mut other, ilse, class, 1);
        let all = mastery(&other, ilse).join("\n");
        assert!(all.contains(says), "{class}: {all}");
        assert!(!all.contains(not), "{class}: {all}");
    }
    // The sheet names the weapons Wren has mastered, and what each gives
    let sheet = game
        .sheet_for("character", wren, None, Viewer::gm(None))
        .unwrap();
    let chips: Vec<String> = sheet
        .columns
        .iter()
        .flat_map(|c| &c.groups)
        .flat_map(|g| &g.parts)
        .filter_map(|p| match p {
            PartModel::Chips { path, chips, .. } if path.ends_with("/masteries") => {
                Some(chips.iter().map(|c| c.text.clone()))
            }
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(chips, ["Shortsword: Vex", "Shortbow: Vex"]);
}

/// A phone stacks a sheet's columns in the order written, so what a player
/// asks first, "how hurt am I?", is at the top of the first: Statuses,
/// Health and Armour come before Equipped and the abilities, which were
/// 3.5 screens above them on a phone (B 7 of 2026-12-13).
#[test]
fn the_character_sheet_begins_with_how_hurt_the_character_is() {
    let game = temple();
    let tamsin = id(&game, "tamsin");
    let sheet = game
        .sheet_for("character", tamsin, None, Viewer::player(Some(tamsin)))
        .unwrap();
    let order: Vec<&str> = sheet
        .columns
        .iter()
        .flat_map(|c| &c.groups)
        .map(|g| g.name.as_str())
        .collect();
    let at = |name: &str| order.iter().position(|n| *n == name).unwrap();
    for first in ["who", "life", "fight"] {
        for later in ["equipped", "abilities"] {
            assert!(at(first) < at(later), "{first} after {later}: {order:?}");
        }
    }
    // And they are in the first column, not only before the rest
    let first_column: Vec<&str> = sheet.columns[0]
        .groups
        .iter()
        .map(|g| g.name.as_str())
        .collect();
    assert!(
        first_column.contains(&"life") && first_column.contains(&"fight"),
        "{first_column:?}"
    );
}

/// Wren has a rogue's kit, so she can pick the cage's lock with her own
/// tools.
#[test]
fn wren_has_a_rogues_kit_and_skills() {
    let mut game = temple();
    let wren = id(&game, "wren");
    put(&mut game, wren, "temple", 4, 6);
    assert_eq!(
        labels(&game, wren, "pick_lock"),
        ["Pick the lock of The bone cage (DC 12)"]
    );
    let packed: Vec<String> = game
        .world()
        .entities
        .into_iter()
        .filter(|e| e.location.as_ref().is_some_and(|l| l.parent() == wren))
        .filter_map(|e| e.definition.clone())
        .collect();
    assert!(packed.contains(&"arrows".to_string()), "{packed:?}");
}

/// The sheet shows a character's statuses on its first page, as the GM
/// starts them by hand: Brannoc grappled and restrained.
#[test]
fn the_sheet_shows_statuses() {
    let mut game = temple();
    let brannoc = id(&game, "brannoc");
    start(&mut game, brannoc, "grappled");
    start(&mut game, brannoc, "restrained");
    let sheet = game
        .sheet_for("character", brannoc, None, Viewer::player(Some(brannoc)))
        .unwrap();
    let shown = format!("{sheet:?}");
    assert!(shown.contains("Grappled"), "{shown:.600}");
    assert!(shown.contains("Restrained"), "{shown:.600}");
}

/// The inventory page sets apart what Wren carries, what the party holds
/// in its treasure, and what its pack animal carries: a mule bought in the
/// village, brought over to the party, which Wren loads with the eggs and
/// takes them back from.
#[test]
fn the_party_treasure_and_a_mule_are_on_the_inventory_page() {
    let mut game = temple();
    let [wren, treasure] = ["wren", "treasure"].map(|k| id(&game, k));
    let gift = |what: &str| {
        BTreeMap::from([(
            "item".to_string(),
            Value::block(charming_rpg_dsl::model::BlockKind::Definition, what),
        )])
    };
    accepted(
        game.run_command("give_item", &[treasure], gift("jade_fish"))
            .unwrap(),
    );
    accepted(
        game.run_command("give_item", &[wren], gift("sesks_eggs"))
            .unwrap(),
    );
    stand(&mut game, wren, 22, 33);
    let made = Edit::Create {
        description: None,
        key: Some("mule".into()),
        name: "Mule".into(),
        entity_type: None,
        definition: Some("mule".into()),
        location: Some(id(&game, "fen")),
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let mule = id(&game, "mule");
    stand(&mut game, mule, 23, 33);
    let party = BTreeMap::from([("side".to_string(), Value::String("party".into()))]);
    accepted(game.run_command("change_side", &[mule], party).unwrap());

    let mut given = offer(&game, wren, "give", "Give something to Mule");
    let eggs = game
        .world()
        .entities
        .into_iter()
        .find(|e| e.definition.as_deref() == Some("sesks_eggs"))
        .unwrap()
        .id;
    given.insert("item".to_string(), Input::Entity(eggs));
    accepted(take(&mut game, wren, "give", given));

    let page = |game: &Game<MemoryStorage>| {
        format!(
            "{:?}",
            game.sheet_for(
                "character",
                wren,
                Some("inventory"),
                Viewer::player(Some(wren))
            )
            .unwrap()
        )
    };
    let shown = page(&game);
    assert!(shown.contains("The party's treasure"), "{shown:.500}");
    // Its own gold is on the page too, told apart from the party's
    assert!(shown.contains("Gold carried"), "{shown:.500}");
    assert!(shown.contains("A jade fish"), "{shown:.500}");
    assert!(
        shown.contains("Carried by the party's animals"),
        "{shown:.500}"
    );
    assert!(shown.contains("Sesk's clutch of eggs"), "{shown:.500}");

    let mut back = offer(&game, wren, "take_from_animal", "Take something from Mule");
    back.insert("item".to_string(), Input::Entity(eggs));
    accepted(take(&mut game, wren, "take_from_animal", back));
    let holder = game.world().entity(eggs).unwrap().location.clone().unwrap();
    assert_eq!(holder.parent(), wren);
}

/// The parts of `who`'s sheet which say a value, by path: a stat's or a
/// row's text, a track's "value/max", a line of text's.
fn shown(game: &Game<MemoryStorage>, who: EntityId, sheet: &str) -> BTreeMap<String, String> {
    fn walk(parts: &[PartModel], out: &mut BTreeMap<String, String>) {
        for p in parts {
            match p {
                PartModel::Card { parts, .. } => walk(parts, out),
                PartModel::Stat { path, value, .. }
                | PartModel::Row { path, value, .. }
                | PartModel::Text { path, value, .. } => {
                    out.insert(path.clone(), value.text.clone());
                }
                PartModel::Track {
                    path, value, max, ..
                } => {
                    out.insert(path.clone(), format!("{}/{}", value.text, max.text));
                }
                _ => {}
            }
        }
    }
    let model = game.sheet_for(sheet, who, None, Viewer::gm(None)).unwrap();
    let mut out = BTreeMap::new();
    for g in model.columns.iter().flat_map(|c| &c.groups) {
        walk(&g.parts, &mut out);
    }
    out
}

/// A character's sheet as The Drowned Temple's party had it when each was
/// written out by hand: the stat block's and the character page's values,
/// its levels, and what it holds in each slot and container named.
struct Expected {
    who: &'static str,
    line: &'static str,
    scores: [&'static str; 6],
    ac: &'static str,
    hp: &'static str,
    hit_dice: &'static str,
    saves: &'static str,
    skills: &'static str,
    gold: &'static str,
    class_level: (&'static str, i64),
    held: &'static [(&'static str, &'static [&'static str])],
}

fn assert_made(game: &Game<MemoryStorage>, e: &Expected) {
    let who = id(game, e.who);
    let block = shown(game, who, "stat_block");
    let page = shown(game, who, "character");
    let at = |shown: &BTreeMap<String, String>, path: &str| {
        shown
            .get(path)
            .unwrap_or_else(|| panic!("{}: no {path} in {shown:?}", e.who))
            .clone()
    };
    assert_eq!(at(&page, "character/who/line"), e.line, "{}", e.who);
    for (ability, score) in ["STR", "DEX", "CON", "INT", "WIS", "CHA"]
        .iter()
        .zip(e.scores)
    {
        let path = format!("stat_block/abilities/{ability}");
        assert_eq!(at(&block, &path), score, "{}'s {ability}", e.who);
    }
    assert_eq!(at(&block, "stat_block/defences/ac"), e.ac, "{}", e.who);
    assert_eq!(at(&block, "stat_block/defences/hp"), e.hp, "{}", e.who);
    assert_eq!(
        at(&page, "character/life/hit_dice"),
        e.hit_dice,
        "{}",
        e.who
    );
    assert_eq!(at(&block, "stat_block/details/saves"), e.saves, "{}", e.who);
    assert_eq!(
        at(&block, "stat_block/details/skills"),
        e.skills,
        "{}",
        e.who
    );
    assert_eq!(at(&page, "character/equipped/gold"), e.gold, "{}", e.who);
    assert_eq!(number(game, who, "LEVEL"), 3, "{}", e.who);
    assert_eq!(
        number(game, who, e.class_level.0),
        e.class_level.1,
        "{}",
        e.who
    );
    for (holder, defs) in e.held {
        let mut want: Vec<String> = defs.iter().map(|d| d.to_string()).collect();
        want.sort();
        assert_eq!(held_in(game, who, holder), want, "{}'s {holder}", e.who);
    }
}

/// The party is written as the choices Fifth's character maker made each by, at
/// 1st level and two more by the advancement (see Characters made by choices in
/// DSL.md), and each one's sheet is as it was when written out by hand: scores,
/// armour class, hit points, saves, skills, gold, levels, and what each holds.
/// Where the two differ, it is the rules':
///
/// * Wren took the criminal's 50 gp in place of its kit, and the rogue's
///   kit, as written, so she has the rogue's leather armour, second
///   dagger, quiver and burglar's pack too, and 13 gp, not 8, after her
///   studded leather. Thieves' Cant gives a language more, Undercommon,
///   and the rogue's and criminal's thieves' tools are had once, so
///   another, a disguise kit, is chosen in their place
/// * Spells are prepared as the character maker prepares them at 1st
///   level, and the rest as far as the table allows, in the order learnt:
///   the advancement asks for none, so Ilse's Misty Step and Scorching Ray
///   and Tamsin's Spiritual Weapon and Hold Person are not prepared
/// * Magic Initiate's spell is the feat's, always prepared, besides those
///   the class prepares, so each caster has one more ready. Ilse's Shield
///   is not in her spellbook, which has Thunderwave in its place. A
///   cleric learns every cleric spell, so Tamsin's Command is had twice,
///   once from each, and her domain's Bless and Cure Wounds twice too,
///   learnt at 1st level before she took the Life Domain
#[test]
fn the_party_is_made_by_its_choices_as_it_was_written() {
    let game = temple();
    for e in [
        Expected {
            who: "brannoc",
            line: "Human · Fighter 3 · Soldier",
            scores: ["17", "14", "16", "10", "13", "12"],
            ac: "19",
            hp: "31/31",
            hit_dice: "3d10",
            saves: "Strength +5, Constitution +5",
            skills: "Acrobatics +4, Athletics +5, History +2, Insight +3, Intimidation +3, Medicine +3, Perception +3, Survival +3",
            gold: "8 gp",
            class_level: ("FIGHTER_LEVEL", 3),
            held: &[
                ("classes", &["fighter"]),
                ("subclasses", &["champion"]),
                ("style", &["defense"]),
                ("species", &["human"]),
                ("background", &["soldier"]),
                ("origin_feat", &["feat_savage_attacker"]),
                ("versatile_feat", &["feat_skilled"]),
                ("languages", &["dwarvish_tongue", "orc_tongue"]),
                ("tools", &["dice_set"]),
                (
                    "masteries",
                    &["mastery_greatsword", "mastery_javelin", "mastery_longsword"],
                ),
                ("main_hand", &["longsword_plus_1"]),
                ("armour", &["chain_mail"]),
                ("shield", &["shield"]),
                (
                    "pack",
                    &[
                        "arrows",
                        "dungeoneers_pack",
                        "flail",
                        "greatsword",
                        "healers_kit",
                        "javelin",
                        "javelin",
                        "javelin",
                        "javelin",
                        "javelin",
                        "javelin",
                        "javelin",
                        "javelin",
                        "potion_of_healing",
                        "quiver",
                        "shortbow",
                        "spear",
                        "travelers_clothes",
                    ],
                ),
            ],
        },
        Expected {
            who: "wren",
            line: "Halfling · Rogue 3 · Criminal",
            scores: ["8", "17", "14", "12", "13", "11"],
            ac: "15",
            hp: "24/24",
            hit_dice: "3d8",
            saves: "Dexterity +5, Intelligence +3",
            skills: "Acrobatics +5, Deception +2, Investigation +3, Perception +5, Sleight of Hand +5, Stealth +7",
            // 8 when written by hand
            gold: "13 gp",
            class_level: ("ROGUE_LEVEL", 3),
            held: &[
                ("classes", &["rogue"]),
                ("subclasses", &["thief"]),
                ("species", &["halfling"]),
                ("background", &["criminal"]),
                ("origin_feat", &["feat_alert"]),
                // Undercommon is Thieves' Cant's language more
                (
                    "languages",
                    &["elvish_tongue", "halfling_tongue", "undercommon_tongue"],
                ),
                // Chosen in place of the thieves' tools had twice
                ("tools", &["disguise_kit"]),
                ("masteries", &["mastery_shortbow", "mastery_shortsword"]),
                ("main_hand", &["shortsword"]),
                ("off_hand", &["dagger"]),
                ("armour", &["studded_leather"]),
                ("boots", &["boots_of_elvenkind"]),
                // The rogue's kit's leather, dagger, quiver and burglar's
                // pack are more than was written by hand
                (
                    "pack",
                    &[
                        "arrows",
                        "burglars_pack",
                        "dagger",
                        "leather",
                        "quiver",
                        "shortbow",
                        "thieves_tools",
                    ],
                ),
            ],
        },
        Expected {
            who: "ilse",
            line: "High elf · Wizard 3 · Sage",
            scores: ["8", "14", "14", "17", "12", "10"],
            ac: "12",
            hp: "20/20",
            hit_dice: "3d6",
            saves: "Intelligence +5, Wisdom +3",
            skills: "Arcana +7, History +5, Investigation +5, Perception +3, Religion +5",
            gold: "55 gp",
            class_level: ("WIZARD_LEVEL", 3),
            held: &[
                ("classes", &["wizard"]),
                ("subclasses", &["evoker"]),
                ("species", &["elf"]),
                ("lineage", &["high_elf"]),
                ("origin_casting", &["casting_intelligence"]),
                ("background", &["sage"]),
                ("origin_feat", &["feat_mi_wizard_int"]),
                ("languages", &["draconic_tongue", "elvish_tongue"]),
                ("main_hand", &["quarterstaff"]),
                ("focus", &["wand_of_magic_missiles"]),
                (
                    "pack",
                    &["dagger", "dagger", "robe", "scholars_pack", "spellbook"],
                ),
            ],
        },
        Expected {
            who: "tamsin",
            line: "Dwarf · Cleric 3 · Acolyte",
            scores: ["14", "10", "16", "10", "17", "12"],
            ac: "19",
            hp: "30/30",
            hit_dice: "3d8",
            saves: "Wisdom +6, Charisma +4",
            skills: "Insight +5, Medicine +5, Persuasion +3, Religion +2",
            gold: "18 gp",
            class_level: ("CLERIC_LEVEL", 3),
            held: &[
                ("classes", &["cleric"]),
                ("subclasses", &["life"]),
                ("species", &["dwarf"]),
                ("background", &["acolyte"]),
                ("origin_feat", &["feat_mi_cleric_wis"]),
                ("languages", &["dwarvish_tongue", "giant_tongue"]),
                ("main_hand", &["mace"]),
                ("armour", &["chain_mail"]),
                ("shield", &["shield"]),
                ("cloak", &["cloak_of_protection"]),
                (
                    "pack",
                    &[
                        "book",
                        "calligraphers_supplies",
                        "explorers_pack",
                        "holy_symbol",
                        "parchment",
                        "robe",
                    ],
                ),
            ],
        },
    ] {
        assert_made(&game, &e);
    }
}

/// Ilse's spellbook, by her choices: six at 1st level, two at each level
/// after, and Evocation Savant's two evocations, written beside them, as
/// the advancement does not ask for them. Magic Initiate's Shield is the
/// feat's, not the book's. Detect Magic is there twice, as her lineage gives
/// it at 3rd level besides the book's. Her cantrips: three of her class, Magic
/// Initiate's two and her lineage's.
#[test]
fn ilse_has_a_spellbook_of_twelve_and_magic_initiates_shield() {
    let game = temple();
    let ilse = id(&game, "ilse");
    let (spells, ready) = known(&game, ilse, "spell");
    assert_eq!(
        spells,
        [
            "Burning Hands",
            "Comprehend Languages",
            "Detect Magic",
            "Detect Magic",
            "Feather Fall",
            "Mage Armor",
            "Magic Missile",
            "Misty Step",
            "Scorching Ray",
            "Shatter",
            "Shield",
            "Sleep",
            "Thunderwave",
            "Web",
        ]
    );
    // By hand: Magic Missile, Shield, Burning Hands, Sleep, Misty Step and
    // Scorching Ray
    assert_eq!(
        ready,
        [
            "Burning Hands",
            "Detect Magic",
            "Detect Magic",
            "Feather Fall",
            "Mage Armor",
            "Magic Missile",
            "Shield",
            "Sleep",
        ]
    );
    let (cantrips, _) = known(&game, ilse, "cantrip");
    assert_eq!(
        cantrips,
        [
            "Fire Bolt",
            "Light",
            "Mage Hand",
            "Minor Illusion",
            "Prestidigitation",
            "Ray of Frost",
        ]
    );
    let held: Vec<String> = game
        .abilities_of(ilse, Viewer::gm(None))
        .into_iter()
        .map(|a| a.name)
        .collect();
    for has in [
        "Scholar",
        "Evocation Savant",
        "Potent Cantrip",
        "Magic Initiate",
    ] {
        assert!(held.contains(&has.to_string()), "{has} not in {held:?}");
    }
}

/// Tamsin knows every cleric spell of 1st and 2nd level, and her domain's
/// four always prepared, with six of her own prepared and Magic
/// Initiate's Command. Her own Bless went when the domain gave hers, and
/// she prepared two others; Cure Wounds, known and not prepared, is had
/// twice, and Command is too (see the party's test above).
#[test]
fn tamsin_knows_every_cleric_spell_and_her_domains() {
    let game = temple();
    let tamsin = id(&game, "tamsin");
    let spells = abilities(&game, tamsin, "spell");
    // 32 by hand, less her own Bless, which her domain's replaced
    assert_eq!(spells.len(), 34, "{spells:?}");
    let ready = |name: &str| spells.iter().filter(|(n, r)| n == name && *r).count();
    for domain in ["Aid", "Bless", "Cure Wounds", "Lesser Restoration"] {
        assert!(ready(domain) >= 1, "{domain} in {spells:?}");
    }
    for own in [
        "Healing Word",
        "Guiding Bolt",
        "Shield of Faith",
        "Sanctuary",
        "Command",
    ] {
        assert_eq!(ready(own), 1, "{own} in {spells:?}");
    }
    let (cantrips, _) = known(&game, tamsin, "cantrip");
    assert_eq!(
        cantrips,
        [
            "Guidance",
            "Light",
            "Sacred Flame",
            "Spare the Dying",
            "Thaumaturgy",
        ]
    );
    let held: Vec<String> = game
        .abilities_of(tamsin, Viewer::gm(None))
        .into_iter()
        .map(|a| a.name)
        .collect();
    for has in [
        "Protector",
        "Disciple of Life",
        "Preserve Life",
        "Channel Divinity",
    ] {
        assert!(held.contains(&has.to_string()), "{has} not in {held:?}");
    }
}
