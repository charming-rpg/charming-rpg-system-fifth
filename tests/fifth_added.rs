//! A scenario's own monster, spell and magic item, added as rows to Fifth's
//! tables, made by Fifth's own blocks and played as the game's own are (see
//! Rows a scenario adds to a table in MVP44.md).

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;

use std::path::PathBuf;

use charming_rpg_engine::Game;
use charming_rpg_engine::storage::{FixedClock, MemoryStorage};
use charming_rpg_engine::world::Value;
use fifth::{bring, crypt, labels, private};

/// A file's first row, and the row whose key is `key`, with its key and
/// name changed and `change` applied to its cells, by column.
fn copied_row(
    file: &str,
    key: &str,
    new_key: &str,
    new_name: &str,
    change: &[(&str, &str)],
) -> String {
    let text = std::fs::read_to_string(private(&format!("systems/fifth/{file}"))).unwrap();
    let header = text.lines().next().unwrap();
    let columns: Vec<&str> = header.split(',').collect();
    // A record may run over several lines, in a quoted cell (a laid-out text)
    let mut lines = text
        .lines()
        .skip_while(|l| !l.starts_with(&format!("{key},")));
    let mut row = lines.next().unwrap().to_string();
    while row.matches('"').count() % 2 == 1 {
        row.push('\n');
        row.push_str(lines.next().unwrap());
    }
    let row = row.as_str();
    // The cells up to a quoted one are plain, and changed by column
    let (plain, rest) = match row.find(",\"") {
        Some(i) => (&row[..i], &row[i..]),
        None => (row, ""),
    };
    let mut cells: Vec<String> = plain.split(',').map(String::from).collect();
    cells[0] = new_key.into();
    if let Some(name) = columns.iter().position(|c| *c == "name") {
        cells[name] = new_name.into();
    }
    for (column, value) in change {
        let i = columns.iter().position(|c| c == column).unwrap();
        cells[i] = (*value).into();
    }
    format!("{header}\n{}{rest}\n", cells.join(","))
}

/// The Crypt, with a scenario's own monster, magic item and spell beside it.
fn crypt_with_added() -> Game<MemoryStorage> {
    // One folder each, as the tests run at once
    static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir: PathBuf =
        std::env::temp_dir().join(format!("charming-fifth-added-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let scenario = private("scenarios/fifth_crypt/scenario.charmrpg");
    std::fs::copy(scenario, dir.join("scenario.charmrpg")).unwrap();
    std::fs::write(
        dir.join("added.charmrpg"),
        r#"# The Crypt's own monster, magic item and spell, made by Fifth's own blocks

# A ghoul which has fed well
table "crypt_monsters" {
  adds_to = table.monsters
  source  = "monsters.csv"
}

# A cloak which the crypt's dead wore
table "crypt_items" {
  adds_to = table.magic_items
  source  = "magic_items.csv"
}

# A spell the crypt's old priest knew
table "crypt_spells" {
  adds_to = table.spells
  source  = "spells.csv"
}

# How it is cast: an attack, as Acid Arrow is
table "crypt_spell_attacks" {
  adds_to = table.spell_attacks
  source  = "spell_attacks.csv"
}
"#,
    )
    .unwrap();
    let files = [
        (
            "monsters.csv",
            copied_row(
                "monsters/monsters.csv",
                "ghoul",
                "crypt_ghoul",
                "Crypt Ghoul",
                &[("HP", "30"), ("HP_MAX", "30")],
            ),
        ),
        (
            "magic_items.csv",
            copied_row(
                "items/magic_items.csv",
                "amulet_of_health",
                "crypt_amulet",
                "Crypt Amulet",
                &[],
            ),
        ),
        (
            "spells.csv",
            copied_row(
                "spells/spells.csv",
                "acid_arrow",
                "crypt_bolt",
                "Crypt Bolt",
                &[],
            ),
        ),
        (
            "spell_attacks.csv",
            copied_row(
                "spells/spell_attacks.csv",
                "cast_acid_arrow",
                "cast_crypt_bolt",
                "",
                &[("SPELL", "crypt_bolt")],
            ),
        ),
    ];
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    let defs = charming_rpg_dsl::load_game(&private("systems/fifth"), &dir)
        .unwrap_or_else(|f| panic!("{}", f.render()));
    let _ = std::fs::remove_dir_all(&dir);
    Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap()
}

#[test]
fn a_scenarios_own_monster_is_made_and_fights_as_the_books_do() {
    let mut game = crypt_with_added();
    let crypt_ghoul = bring(&mut game, "crypt_ghoul", 3, 4);
    assert_eq!(game.attribute(crypt_ghoul, "HP").unwrap(), Value::whole(30));
    // Its attacks are the Ghoul's, offered as a ghoul's are
    let mut plain = crypt(1);
    let ghoul = bring(&mut plain, "ghoul", 3, 4);
    let bites = labels(&game, crypt_ghoul, "ghoul_bite");
    assert!(!bites.is_empty());
    assert_eq!(bites, labels(&plain, ghoul, "ghoul_bite"));
    assert_eq!(
        labels(&game, crypt_ghoul, "ghoul_claw"),
        labels(&plain, ghoul, "ghoul_claw")
    );
}

#[test]
fn a_scenarios_own_spell_and_item_are_made_by_the_systems_blocks() {
    let game = crypt_with_added();
    let defs = game.definition();
    // The spell, and how it is cast, from two tables' rows
    let bolt = defs.definition("crypt_bolt").unwrap();
    assert_eq!(bolt.entity_type, "spell");
    let cast = defs
        .actions
        .iter()
        .find(|a| a.name == "cast_crypt_bolt")
        .unwrap();
    assert_eq!(cast.ability.as_deref(), Some("crypt_bolt"));
    // The item, as the book's amulet is
    let made = defs.definition("crypt_amulet").unwrap();
    let book = defs.definition("amulet_of_health").unwrap();
    assert_eq!(made.entity_type, book.entity_type);
    assert_eq!(made.values.len(), book.values.len());
}

#[test]
fn the_editor_offers_the_scenarios_own_with_the_books() {
    let game = crypt_with_added();
    let defs = game.definition();
    let graph = charming_rpg_dsl::graph::Graph::of(defs);
    let kinds = charming_rpg_dsl::design::kinds(defs, &graph);
    let kind = |id: &str| kinds.iter().find(|k| k.id == id).unwrap();
    // The Crypt's own are counted with the book's
    let book = charming_rpg_dsl::design::kinds(crypt(1).definition(), &graph);
    let book_count = |id: &str| book.iter().find(|k| k.id == id).unwrap().count;
    assert_eq!(kind("monsters").count, book_count("monsters") + 1);
    assert_eq!(kind("spells").count, book_count("spells") + 1);
    // A monster's form, from its table, its attributes and its stat block
    let monsters = kind("monsters");
    assert_eq!(monsters.label, "Monster");
    let sections: Vec<&str> = monsters.sections.iter().map(|s| s.label.as_str()).collect();
    // As its attributes say, every one of them, in the order of its file,
    // but for those few of the book's monsters fill, folded last: Legendary's
    // one, LEGENDARY_MAX, which only the legendary few set
    assert_eq!(
        sections,
        [
            "Basics",
            "Kind and challenge",
            "Defences",
            "Movement and senses",
            "Abilities",
            "Skills",
            "Actions",
            "Traits",
            "Seldom filled"
        ]
    );
    let seldom = monsters.sections.last().unwrap();
    assert!(seldom.folded);
    assert!(
        seldom.fields.contains(&"LEGENDARY_MAX".to_string()),
        "{:?}",
        seldom.fields
    );
    assert!(monsters.filters.contains(&"KIND".to_string()));
    assert_eq!(monsters.sheet.as_deref(), Some("monster"));
    // A spell is cast as one of these, each naming it in SPELL
    let parts: Vec<&str> = kind("spells")
        .parts
        .iter()
        .map(|p| p.table.as_str())
        .collect();
    for part in ["spell_attacks", "spell_save_areas", "spell_save_targets"] {
        assert!(parts.contains(&part), "{part} in {parts:?}");
    }
    assert!(kind("spells").parts.iter().all(|p| p.column == "SPELL"));
}

/// The Crypt, with the monster attacks of `csv` added to Fifth's.
fn crypt_with_attacks(csv: &str) -> Game<MemoryStorage> {
    static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir: PathBuf =
        std::env::temp_dir().join(format!("charming-fifth-attacks-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(
        private("scenarios/fifth_crypt/scenario.charmrpg"),
        dir.join("scenario.charmrpg"),
    )
    .unwrap();
    std::fs::write(
        dir.join("added.charmrpg"),
        "table \"crypt_attacks\" {\n  adds_to = table.monster_attacks\n  source  = \"monster_attacks.csv\"\n}\n",
    )
    .unwrap();
    std::fs::write(dir.join("monster_attacks.csv"), csv).unwrap();
    let defs = charming_rpg_dsl::load_game(&private("systems/fifth"), &dir)
        .unwrap_or_else(|f| panic!("{}", f.render()));
    let _ = std::fs::remove_dir_all(&dir);
    Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap()
}

/// A new monster attack has no Attack to type, and writes its own stat
/// block line from its numbers (SRD 5.2.1, Monsters): to hit, reach or
/// range, the damage rounded down, extra damage, and what else a hit does.
/// One with words of its own keeps them.
#[test]
fn a_new_monster_attack_needs_no_attack_column_and_writes_its_own_stat_block_line() {
    // Every column of Fifth's table is in the file, most empty
    let book =
        std::fs::read_to_string(private("systems/fifth/monsters/monster_attacks.csv")).unwrap();
    let header = book.lines().next().unwrap();
    let columns: Vec<&str> = header.split(',').collect();
    let row = |cells: &[(&str, &str)]| {
        let cell = |c: &str| {
            let text = cells.iter().find(|(n, _)| *n == c).map_or("", |(_, v)| *v);
            if text.contains(',') {
                format!("\"{text}\"")
            } else {
                text.to_string()
            }
        };
        columns
            .iter()
            .map(|c| cell(c))
            .collect::<Vec<_>>()
            .join(",")
    };
    let csv = [
        header.to_string(),
        row(&[
            ("id", "crypt_gnaw"),
            ("name", "Gnaw"),
            ("BONUS", "4"),
            ("MELEE", "true"),
            ("REACH", "5"),
            ("DICE_COUNT", "1"),
            ("DICE_SIDES", "6"),
            ("PLUS", "2"),
            ("DAMAGE_TYPE", "piercing"),
        ]),
        row(&[
            ("id", "crypt_spit"),
            ("name", "Spit"),
            ("BONUS", "5"),
            ("RANGED", "true"),
            ("RANGE", "30"),
            ("LONG_RANGE", "120"),
            ("DICE_COUNT", "2"),
            ("DICE_SIDES", "6"),
            ("PLUS", "-1"),
            ("DAMAGE_TYPE", "acid"),
            ("EXTRA_COUNT", "1"),
            ("EXTRA_SIDES", "4"),
            ("EXTRA_TYPE", "fire"),
            ("RIDER", "It is blinded until the end of its next turn."),
        ]),
        row(&[
            ("id", "crypt_nip"),
            ("name", "Nip"),
            ("MELEE", "true"),
            ("RANGED", "true"),
            ("REACH", "10"),
            ("RANGE", "20"),
            ("LONG_RANGE", "20"),
            ("PLUS", "1"),
            ("DAMAGE_TYPE", "slashing"),
        ]),
        row(&[
            ("id", "crypt_words"),
            ("name", "Words"),
            ("BONUS", "3"),
            ("MELEE", "true"),
            ("REACH", "5"),
            ("DICE_COUNT", "1"),
            ("DICE_SIDES", "8"),
            ("DAMAGE_TYPE", "cold"),
            ("description", "Its own words."),
        ]),
    ]
    .join("\n")
        + "\n";
    let mut game = crypt_with_attacks(&csv);
    let said = |game: &mut Game<MemoryStorage>, key: &str| {
        let it = bring(game, key, 3, 4);
        game.description(it)
    };
    assert_eq!(
        said(&mut game, "crypt_gnaw"),
        "Melee Attack Roll: +4, reach 5 ft. Hit: 5 (1d6 + 2) Piercing damage."
    );
    assert_eq!(
        said(&mut game, "crypt_spit"),
        "Ranged Attack Roll: +5, range 30/120 ft. Hit: 6 (2d6 − 1) Acid damage plus 2 (1d4) Fire damage. It is blinded until the end of its next turn."
    );
    assert_eq!(
        said(&mut game, "crypt_nip"),
        "Melee or Ranged Attack Roll: +0, reach 10 ft. or range 20 ft. Hit: 1 Slashing damage."
    );
    assert_eq!(said(&mut game, "crypt_words"), "Its own words.");
}

/// The Editor's list of Monster attacks tells the dozens named "Bite" apart
/// by the monster which has each, from the monsters' own lists of attacks.
#[test]
fn monster_attacks_of_one_name_are_told_apart_by_their_monster() {
    let game = crypt(1);
    let defs = game.definition();
    let graph = charming_rpg_dsl::graph::Graph::of(defs);
    let kinds = charming_rpg_dsl::design::kinds(defs, &graph);
    let attacks = kinds.iter().find(|k| k.id == "monster_attacks").unwrap();
    let entries = charming_rpg_dsl::design::entries(defs, &graph, attacks, &|_| false);
    let of = |key: &str| entries.iter().find(|e| e.key == key).unwrap().of.clone();
    assert_eq!(of("allosaurus_bite").as_deref(), Some("Allosaurus"));
    assert_eq!(of("ankheg_bite").as_deref(), Some("Ankheg"));
    // A name which no other attack has is left as it is
    let alone = entries
        .iter()
        .find(|e| e.name.is_some() && entries.iter().filter(|o| o.name == e.name).count() == 1)
        .unwrap();
    assert_eq!(alone.of, None, "{}", alone.key);
    // Every attack of a shared name says whose it is, or the game's own
    // lists do not have it once
    let shared: Vec<&str> = entries
        .iter()
        .filter(|e| e.of.is_none() && entries.iter().filter(|o| o.name == e.name).count() > 1)
        .map(|e| e.key.as_str())
        .collect();
    assert!(shared.len() < entries.len() / 10, "{shared:?}");
}
