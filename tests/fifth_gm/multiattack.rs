//! Multiattacks, as data and as the rules make them.

use super::*;

/// The rows of a CSV file of the game system, quoted cells with commas and
/// lines in them whole: a row for each, its cells by the header's column.
fn csv_table(file: &str) -> Vec<BTreeMap<String, String>> {
    let text = std::fs::read_to_string(private("systems/fifth").join(file)).unwrap();
    let mut rows: Vec<Vec<String>> = vec![];
    let (mut row, mut cell, mut quoted) = (vec![], String::new(), false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            ('"', _) => quoted = !quoted,
            (',', false) => row.push(std::mem::take(&mut cell)),
            ('\n', false) => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            (c, _) => cell.push(c),
        }
    }
    let header = rows.remove(0);
    rows.into_iter()
        .map(|r| header.iter().cloned().zip(r).collect())
        .collect()
}

/// A monster's Multiattack is data (SRD 5.2.1, Monsters: a stat block's
/// Multiattack): each of the 172 monsters of monsters.csv which makes two or
/// more attacks has a way of making them, naming only attacks and powers it
/// has, and its first way adds up to the number the monster counts.
#[test]
fn every_multiattack_is_data_which_adds_up() {
    let monsters = csv_table("monsters/monsters.csv");
    let options = csv_table("monsters/monster_multiattacks.csv");
    let steps = csv_table("monsters/monster_multiattack_steps.csv");
    // What each power or spell may stand in place of, by id
    let mut replaces: Vec<(String, u32)> = vec![];
    for file in [
        "monsters/monster_powers.csv",
        "monsters/monster_recharges.csv",
        "monsters/monster_area_recharges.csv",
        "monsters/monster_spell_powers.csv",
    ] {
        for row in csv_table(file) {
            if let Some(n) = row.get("REPLACES_ATTACK").and_then(|n| n.parse().ok()) {
                replaces.push((row["id"].clone(), n));
            }
        }
    }
    let mut counted = 0;
    for monster in &monsters {
        let key = &monster["id"];
        let count: u32 = monster["MULTIATTACK"].parse().unwrap_or(0);
        let own: Vec<&str> = monster["ABILITIES"].split(';').collect();
        let ways: Vec<_> = options.iter().filter(|o| &o["MONSTER"] == key).collect();
        if count < 2 {
            assert!(ways.is_empty(), "{key} has no Multiattack, but ways of one");
            continue;
        }
        counted += 1;
        assert!(!ways.is_empty(), "{key} makes {count} attacks, in no way");
        for (n, way) in ways.iter().enumerate() {
            assert_eq!(way["OPTION"], (n + 1).to_string(), "{key}'s ways in order");
            let its: Vec<_> = steps.iter().filter(|s| s["OPTION"] == way["id"]).collect();
            assert!(!its.is_empty(), "{} has no steps", way["id"]);
            let mut attacks = 0;
            for (i, step) in its.iter().enumerate() {
                assert_eq!(
                    step["STEP"],
                    (i + 1).to_string(),
                    "{}'s steps in order",
                    way["id"]
                );
                assert!(
                    ["attack", "use", "replace"].contains(&step["KIND"].as_str()),
                    "{}: {}",
                    step["id"],
                    step["KIND"]
                );
                for named in step["ATTACKS"].split(';') {
                    assert!(
                        own.contains(&named),
                        "{key} has no {named} ({})",
                        step["id"]
                    );
                }
                let times: u32 = step["COUNT"].parse().unwrap();
                if step["KIND"] == "attack" {
                    attacks += times;
                }
                // A power in place of an attack is marked as one, by the
                // power or by the spells it casts
                if step["KIND"] == "replace" {
                    for named in step["ATTACKS"].split(';') {
                        let spells = format!("{named}_");
                        assert!(
                            replaces
                                .iter()
                                .any(|(id, n)| (id == named || id.starts_with(&spells))
                                    && *n >= times),
                            "{named} does not stand in place of {times} attacks"
                        );
                    }
                }
            }
            if n == 0 {
                assert_eq!(attacks, count, "{key}'s first way adds up to its count");
            }
        }
    }
    assert_eq!(counted, 172);
}

/// What the rules' attacks of one turn of a monster were, in order: the
/// attack each said, of the log, as the monster took its turn, with the party
/// given hit points enough to stand them, Brannoc `apart` squares away.
fn attacks_made(monster: &str, apart: i64) -> Vec<String> {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let beast = bring(&mut game, monster, 3, 4);
    for who in ["brannoc", "wren", "ilse", "tamsin", "novice"] {
        let hardy = Edit::Set {
            entity: id(&game, who),
            attribute: "TEMP_HP".into(),
            value: Value::whole(9000),
        };
        game.edit(hardy, None).unwrap();
    }
    stand(&mut game, brannoc, 3 + apart, 4);
    let rules = Edit::RulesPlay {
        entity: beast,
        on: true,
    };
    accepted(game.edit(rules, None).unwrap());
    accepted(
        game.set_encounter(true, Some(vec![brannoc, beast]))
            .unwrap(),
    );
    // The attacks said in the monster's first turn
    let said = |game: &Game<MemoryStorage>| -> Vec<String> {
        let log = game.event_log();
        let turn = format!("{monster}'s turn.");
        let Some(from) = log.iter().position(|l| *l == turn) else {
            return vec![];
        };
        log[from..]
            .iter()
            .skip(1)
            .take_while(|l| !l.ends_with("'s turn."))
            .filter_map(|l| {
                let (_, rest) = l.split_once(" attacks ")?;
                let (_, rest) = rest.split_once(" with ")?;
                Some(rest.split_once(": ")?.0.to_string())
            })
            .collect()
    };
    for _ in 0..6 {
        if !said(&game).is_empty() {
            break;
        }
        if game.time_request().is_some() {
            game.approve_time_sure().unwrap();
        } else {
            game.end_turn(None, Answerer::Gm).unwrap();
        }
    }
    said(&game)
}

/// A monster whose turn the rules take makes the attacks its Multiattack
/// lists (SRD 5.2.1, Monsters: Multiattack), in the order the stat block
/// gives them and each said: two of one attack, a Bite and two Claws, and
/// the dragon which may cast in place of an attack, whose casting the rules
/// do not make, so it makes its three.
#[test]
fn the_rules_make_a_monsters_multiattack() {
    assert_eq!(attacks_made("owlbear", 1), ["Rend", "Rend"]);
    assert_eq!(attacks_made("otyugh", 1), ["Bite", "Tentacle", "Tentacle"]);
    assert_eq!(attacks_made("giant_scorpion", 1), ["Claw", "Claw", "Sting"]);
    assert_eq!(
        attacks_made("adult_red_dragon", 1),
        ["Rend", "Rend", "Rend"]
    );
    assert_eq!(attacks_made("ghoul", 1), ["Bite", "Bite"]);
    // One attack where its stat block has no Multiattack
    assert_eq!(attacks_made("giant_rat", 1), ["Bite"]);
}

/// Where a Multiattack has ways, the first the monster can make: a barbed
/// devil's Claws and Tail beside a foe, its two Hurl Flame from afar; an
/// attack counted from a choice of two, such as an assassin's, is the first
/// of them in reach, the Shortsword beside a foe, the Light Crossbow
/// from afar.
#[test]
fn the_rules_make_the_first_way_of_a_multiattack_they_can() {
    assert_eq!(attacks_made("barbed_devil", 1), ["Claws", "Tail"]);
    assert_eq!(
        attacks_made("barbed_devil", 4),
        ["Hurl Flame", "Hurl Flame"]
    );
    assert_eq!(attacks_made("assassin", 1), ["Shortsword"; 3]);
    assert_eq!(attacks_made("assassin", 4), ["Light Crossbow"; 3]);
}

/// A Multiattack with a power the GM plays, as a chain devil's use of
/// Conjure Infernal Chain beside its two Chain attacks, is made by the rules
/// as its attacks alone, for the GM to say the rest.
#[test]
fn the_rules_make_the_attacks_of_a_multiattack_which_uses_a_power() {
    assert_eq!(attacks_made("chain_devil", 1), ["Chain", "Chain"]);
}

/// The GM's Multiattack for a monster is each way its stat block gives, by
/// the attacks it makes, not a count: a medusa's two Claws and Snake Hair, or
/// three Poison Ray. Taking one gives the attacks of that way and no more.
#[test]
fn the_gms_multiattack_offers_each_way_by_its_attacks() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let medusa = bring(&mut game, "medusa", 3, 4);
    stand(&mut game, brannoc, 4, 4);
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    accepted(
        game.set_encounter(true, Some(vec![brannoc, medusa]))
            .unwrap(),
    );
    if !game.turn_of().contains(&medusa) {
        accepted(game.end_turn(Some(brannoc), Answerer::Player).unwrap());
    }
    assert_eq!(
        labels_of(&game, medusa, "medusa_multiattack"),
        [
            "Multiattack (2 Claw, Snake Hair)",
            "Multiattack (3 Poison Ray)"
        ]
    );
    let second = offer(
        &game,
        medusa,
        "medusa_multiattack_2",
        "Multiattack (3 Poison Ray)",
    );
    accepted(take(&mut game, medusa, "medusa_multiattack_2", second));
    assert_eq!(number(&game, medusa, "ATTACKS_LEFT"), 3);
    let said = game.event_log();
    assert!(
        said.iter().any(|l| l.ends_with(" makes 3 Poison Ray.")),
        "{said:?}"
    );
    // With one taken, none is offered again
    assert!(labels_of(&game, medusa, "medusa_multiattack").is_empty());
}

/// A monster made in the workshop leaves cells of its attacks empty, which
/// are the attack's own defaults (a reach of 5 feet, no bonus action): its
/// attacks are still offered, named by the stat block, with a foe in reach,
/// before and after Multiattack. The rules read the attack, not the raw row.
#[test]
fn a_workshop_monsters_attacks_with_empty_cells_are_offered() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fifth_crypt_empty_cells");
    std::fs::create_dir_all(&dir).unwrap();
    let scenario =
        std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
    let added = r#"
table "monsters_added" {
  adds_to = table.monsters
  source  = "monsters.csv"
}

table "monster_attacks_added" {
  adds_to = table.monster_attacks
  source  = "monster_attacks.csv"
}
"#;
    std::fs::write(dir.join("scenario.charmrpg"), scenario + added).unwrap();
    // Rows with every column of the game's own, and most cells empty
    let header_of = |file: &str| {
        let text = std::fs::read_to_string(private(&format!("systems/fifth/{file}"))).unwrap();
        text.lines().next().unwrap().to_string()
    };
    let row = |header: &str, cells: &[(&str, &str)]| {
        header
            .split(',')
            .map(|c| cells.iter().find(|(k, _)| k == &c).map_or("", |(_, v)| v))
            .collect::<Vec<_>>()
            .join(",")
    };
    let header = header_of("monsters/monster_attacks.csv");
    let bite = row(
        &header,
        &[
            ("id", "reed_bite"),
            ("ATTACK", "reed_bite"),
            ("name", "Reed bite"),
            ("BONUS", "4"),
            ("MELEE", "true"),
            ("DICE_COUNT", "1"),
            ("DICE_SIDES", "6"),
            ("PLUS", "2"),
            ("DAMAGE_TYPE", "piercing"),
            ("description", "Bites."),
        ],
    );
    let spear = row(
        &header,
        &[
            ("id", "reed_spear"),
            ("ATTACK", "reed_spear"),
            ("name", "Reed spear"),
            ("BONUS", "4"),
            ("MELEE", "true"),
            ("RANGED", "true"),
            ("RANGE", "20"),
            ("LONG_RANGE", "60"),
            ("DICE_COUNT", "1"),
            ("DICE_SIDES", "6"),
            ("PLUS", "2"),
            ("DAMAGE_TYPE", "piercing"),
            ("description", "Stabs."),
        ],
    );
    let monster_header = header_of("monsters/monsters.csv");
    let kin = row(
        &monster_header,
        &[
            ("id", "reed_kin"),
            ("name", "Reed-kin"),
            ("KIND", "humanoid"),
            ("CR", "1/2"),
            ("XP_VALUE", "100"),
            ("HP", "22"),
            ("HP_MAX", "22"),
            ("NATURAL_AC", "13"),
            ("MULTIATTACK", "2"),
            ("ABILITIES", "reed_bite;reed_spear"),
            ("description", "A reed-kin."),
        ],
    );
    std::fs::write(
        dir.join("monsters.csv"),
        format!("{monster_header}\n{kin}\n"),
    )
    .unwrap();
    std::fs::write(
        dir.join("monster_attacks.csv"),
        format!("{header}\n{bite}\n{spear}\n"),
    )
    .unwrap();
    let defs = charming_rpg_dsl::load_game(&private("systems/fifth"), &dir)
        .unwrap_or_else(|f| panic!("{}", f.render()));
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let brannoc = id(&game, "brannoc");
    let kin = bring(&mut game, "reed_kin", 3, 4);
    stand(&mut game, brannoc, 4, 4);
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    accepted(game.set_encounter(true, Some(vec![brannoc, kin])).unwrap());
    if !game.turn_of().contains(&kin) {
        accepted(game.end_turn(Some(brannoc), Answerer::Player).unwrap());
    }
    assert_eq!(labels(&game, kin, "reed_bite"), ["Reed bite Brannoc (+4)"]);
    assert_eq!(
        labels(&game, kin, "reed_spear")[0],
        "Reed spear Brannoc (+4)"
    );
    let multi = offer(&game, kin, "multiattack_count", "Multiattack (2 attacks)");
    accepted(take(&mut game, kin, "multiattack_count", multi));
    let bite = offer(
        &game,
        kin,
        "reed_bite",
        "Reed bite Brannoc (+4, 2 attacks left)",
    );
    accepted(take(&mut game, kin, "reed_bite", bite));
    let spear = offer(
        &game,
        kin,
        "reed_spear",
        "Reed spear Brannoc (+4, 1 attack left)",
    );
    accepted(take(&mut game, kin, "reed_spear", spear));
    assert_eq!(number(&game, kin, "ATTACKS_LEFT"), 0);
}
