//! Items given with a choice, potions and trinkets.

use super::*;

/// The items `definition` made in the world, by id.
fn made_of(game: &Game<MemoryStorage>, definition: &str) -> Vec<EntityId> {
    game.world()
        .entities
        .into_iter()
        .filter(|e| e.definition.as_deref() == Some(definition))
        .map(|e| e.id)
        .collect()
}

const RESISTANCE_TYPES: [&str; 10] = [
    "acid",
    "cold",
    "fire",
    "force",
    "lightning",
    "necrotic",
    "poison",
    "psychic",
    "radiant",
    "thunder",
];

/// SRD 5.2.1's Ring of Resistance: "The gemstone in the ring indicates the
/// type, which the GM chooses or determines randomly by rolling on the
/// following table", rolled as it is given, and Armor of Resistance
/// likewise, one roll for each; the GM rolls again, or chooses.
#[test]
fn a_ring_of_resistance_is_given_its_damage_type() {
    let mut game = crypt(4);
    let brannoc = id(&game, "brannoc");
    let give = |definition: &str, count: i64| {
        BTreeMap::from([
            (
                "item".to_string(),
                Value::block(charming_rpg_dsl::model::BlockKind::Definition, definition),
            ),
            ("count".to_string(), Value::whole(count)),
        ])
    };
    accepted(
        game.run_command("give_item", &[brannoc], give("ring_of_resistance", 1))
            .unwrap(),
    );
    let ring = made_of(&game, "ring_of_resistance")[0];
    let ty = resists(&game, ring);
    assert_eq!(ty.len(), 1, "{ty:?}");
    assert!(RESISTANCE_TYPES.contains(&ty[0].as_str()), "{ty:?}");
    let log = game.event_log_after_for(0, Viewer::gm(None));
    let said = log
        .iter()
        .find(|l| l.starts_with("Ring of Resistance's gemstone is "))
        .unwrap_or_else(|| panic!("{log:?}"));
    assert!(
        said.to_lowercase()
            .ends_with(&format!(": resistance to {} damage.", ty[0])),
        "{said}"
    );
    // The roll, on the table, is on the Timeline
    let timeline = game.timeline().unwrap();
    let roll = timeline
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } => record.table.clone(),
            _ => None,
        })
        .unwrap();
    assert_eq!(roll.table, "resistance_types");
    drop(timeline);

    // Armor of Resistance, two of it: a roll for each
    accepted(
        game.run_command(
            "give_item",
            &[brannoc],
            give("armor_of_resistance_plate", 2),
        )
        .unwrap(),
    );
    let plates = made_of(&game, "armor_of_resistance_plate");
    assert_eq!(plates.len(), 2);
    for plate in &plates {
        assert_eq!(resists(&game, *plate).len(), 1);
    }
    let log = game.event_log_after_for(0, Viewer::gm(None));
    assert_eq!(
        log.iter()
            .filter(|l| l.starts_with("Armor of Resistance (Plate armour) gives Resistance to "))
            .count(),
        2,
        "{log:?}"
    );
    // The ring is not rolled again for what came after it
    assert_eq!(resists(&game, ring), ty);

    // The GM chooses, or rolls again
    let fire = BTreeMap::from([("type".to_string(), Value::String("Fire".into()))]);
    accepted(
        game.run_command("choose_resistance", &[ring], fire)
            .unwrap(),
    );
    assert_eq!(resists(&game, ring), ["fire"]);
    accepted(
        game.run_command("roll_resistance", &[ring], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(resists(&game, ring).len(), 1);
    // Neither is for an item whose type is not chosen or rolled
    accepted(
        game.run_command("give_item", &[brannoc], give("potion_of_healing", 1))
            .unwrap(),
    );
    let potion = made_of(&game, "potion_of_healing")[0];
    game.run_command("roll_resistance", &[potion], BTreeMap::new())
        .unwrap();
    assert!(resists(&game, potion).is_empty());

    // Both tables are the GM's to roll
    let tables: Vec<String> = game.random_tables().into_iter().map(|t| t.label).collect();
    assert!(
        tables.contains(&"Damage type for Resistance".to_string()),
        "{tables:?}"
    );
    assert!(tables.contains(&"Trinkets".to_string()), "{tables:?}");
}

/// SRD 5.2.1's Dragon Scale Mail: "Resistance to one damage type determined
/// by the kind of dragon that provided the scales (see the accompanying
/// table)". The dragon is rolled as the mail is given, as a Ring of
/// Resistance's gemstone is, and the GM chooses or rolls again.
#[test]
fn dragon_scale_mail_is_given_its_dragons_damage_type() {
    let mut game = crypt(4);
    let brannoc = id(&game, "brannoc");
    let give = BTreeMap::from([
        (
            "item".to_string(),
            Value::block(
                charming_rpg_dsl::model::BlockKind::Definition,
                "dragon_scale_mail",
            ),
        ),
        ("count".to_string(), Value::whole(1)),
    ]);
    accepted(game.run_command("give_item", &[brannoc], give).unwrap());
    let mail = made_of(&game, "dragon_scale_mail")[0];
    let ty = resists(&game, mail);
    assert_eq!(ty.len(), 1, "{ty:?}");
    assert!(
        ["acid", "lightning", "fire", "poison", "cold"].contains(&ty[0].as_str()),
        "{ty:?}"
    );
    let log = game.event_log_after_for(0, Viewer::gm(None));
    assert!(
        log.iter().any(|l| l.starts_with("Dragon Scale Mail is of ")
            && l.ends_with(&format!("Resistance to {} damage.", capitalise(&ty[0])))),
        "{log:?}"
    );
    // The roll, on the table, is on the Timeline
    let timeline = game.timeline().unwrap();
    let roll = timeline
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } => record.table.clone(),
            _ => None,
        })
        .unwrap();
    assert_eq!(roll.table, "dragon_scale_kinds");
    drop(timeline);
    // The GM chooses a dragon: a silver's is Cold, a red's Fire
    for (dragon, expected) in [("Silver", "cold"), ("Red", "fire"), ("Black", "acid")] {
        let chosen = BTreeMap::from([("dragon".to_string(), Value::String(dragon.into()))]);
        accepted(
            game.run_command("choose_dragon_scales", &[mail], chosen)
                .unwrap(),
        );
        assert_eq!(resists(&game, mail), [expected], "{dragon}");
    }
    accepted(
        game.run_command("roll_dragon_scales", &[mail], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(resists(&game, mail).len(), 1);
    // Neither is for another item
    let ring = BTreeMap::from([
        (
            "item".to_string(),
            Value::block(
                charming_rpg_dsl::model::BlockKind::Definition,
                "ring_of_resistance",
            ),
        ),
        ("count".to_string(), Value::whole(1)),
    ]);
    accepted(game.run_command("give_item", &[brannoc], ring).unwrap());
    let ring = made_of(&game, "ring_of_resistance")[0];
    let before = resists(&game, ring);
    game.run_command("roll_dragon_scales", &[ring], BTreeMap::new())
        .unwrap();
    assert_eq!(resists(&game, ring), before);
    // The mail is not rolled for what is given after it
    assert_eq!(resists(&game, mail).len(), 1);
}

fn capitalise(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// SRD 5.2.1's Potion of Resistance: "When you drink this potion, you have
/// Resistance to one type of damage for 1 hour. The GM chooses the type or
/// determines it randomly", and a potion is drunk as a Bonus Action. The type
/// is rolled as it is given, the GM may choose it, and it is Resistance to
/// that type, for the hour, and then not.
#[test]
fn a_potion_of_resistance_gives_its_resistance_for_an_hour() {
    let mut game = crypt(4);
    let brannoc = id(&game, "brannoc");
    let resist = |game: &Game<MemoryStorage>| -> Vec<String> {
        match game.attribute(brannoc, "RESIST").unwrap() {
            Value::List(items) => items
                .into_iter()
                .map(|v| match v {
                    Value::String(s) => s,
                    other => panic!("{other:?}"),
                })
                .collect(),
            other => panic!("{other:?}"),
        }
    };
    let before = resist(&game);
    let give = BTreeMap::from([
        (
            "item".to_string(),
            Value::block(
                charming_rpg_dsl::model::BlockKind::Definition,
                "potion_of_resistance",
            ),
        ),
        ("count".to_string(), Value::whole(1)),
    ]);
    accepted(game.run_command("give_item", &[brannoc], give).unwrap());
    let potion = made_of(&game, "potion_of_resistance")[0];
    assert_eq!(resists(&game, potion).len(), 1, "rolled as it is given");
    // Carried, it gives nothing yet
    assert_eq!(resist(&game), before);
    // The GM chooses
    let force = BTreeMap::from([("type".to_string(), Value::String("Force".into()))]);
    accepted(
        game.run_command("choose_resistance", &[potion], force)
            .unwrap(),
    );
    let mut drink = offer(
        &game,
        brannoc,
        "drink_resistance_potion",
        "Use Potion of Resistance",
    );
    drink.insert("drinker".to_string(), Input::Entity(brannoc));
    let bonus = number(&game, brannoc, "BONUS_ACTIONS");
    accepted(take(&mut game, brannoc, "drink_resistance_potion", drink));
    assert_eq!(number(&game, brannoc, "BONUS_ACTIONS"), bonus - 1);
    assert!(
        resist(&game).iter().any(|r| r == "force"),
        "{:?}",
        resist(&game)
    );
    assert!(has(&game, brannoc, "resistant"));
    assert!(made_of(&game, "potion_of_resistance").is_empty(), "used up");
    // An hour later it has ended: a Short Rest is an hour
    accepted(
        game.run_command("short_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    pass_time(&mut game);
    assert!(!has(&game, brannoc, "resistant"));
    assert_eq!(resist(&game), before);
}

/// SRD 5.2.1's Trinkets, its d100 table whole: a character finds the one
/// its total chose.
#[test]
fn a_trinket_is_rolled_on_the_whole_table() {
    let mut game = crypt(2);
    let brannoc = id(&game, "brannoc");
    accepted(
        game.run_command("roll_trinket", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    let timeline = game.timeline().unwrap();
    let (total, row) = timeline
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } => Some((record.total, record.table.clone()?.said)),
            _ => None,
        })
        .unwrap();
    drop(timeline);
    let total = usize::try_from(total.to_int().unwrap()).unwrap();
    let csv = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("systems/fifth/tables/trinkets.csv"),
    )
    .unwrap();
    // The CSV's line for that total, after its header
    let line = csv.lines().nth(total).unwrap();
    assert!(
        line.trim_start_matches(|c: char| c.is_ascii_digit() || c == ',')
            .trim_matches('"')
            .starts_with(&row),
        "{line} for {total}: {row}"
    );
    let trinket = made_of(&game, "trinket")[0];
    assert_eq!(
        game.attribute(trinket, "WHAT").unwrap(),
        Value::String(row.clone())
    );
    let log = game.event_log_after_for(0, Viewer::gm(None));
    assert!(
        log.contains(&format!("Brannoc finds a trinket: {row}.")),
        "{log:?}"
    );
}

/// Each trinket of the table can be given by the GM, named by its number, so
/// the list to give from tells the hundred apart, and says what it is.
#[test]
fn the_gm_gives_the_trinket_they_choose() {
    let mut game = crypt(2);
    let brannoc = id(&game, "brannoc");
    let item = Value::block(charming_rpg_dsl::model::BlockKind::Definition, "trinket_17");
    accepted(
        game.run_command("give_item", &[brannoc], [("item".into(), item)].into())
            .unwrap(),
    );
    let trinket = made_of(&game, "trinket_17")[0];
    let log = game.event_log_after_for(0, Viewer::gm(None));
    assert!(log.iter().any(|l| l.contains("Trinket (17)")), "{log:?}");
    let csv = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("systems/fifth/tables/trinkets.csv"),
    )
    .unwrap();
    let Value::String(what) = game.attribute(trinket, "WHAT").unwrap() else {
        panic!("WHAT is text");
    };
    assert!(csv.lines().nth(17).unwrap().contains(&what), "{what}");
}

/// What the GM gives with Give item is said to the one who gets it, in the
/// Log which their Meanwhile reads (the Drowned Temple's table of 2026-12-20:
/// the eggs arrived with no word on the player's screen).
#[test]
fn an_item_the_gm_gives_is_said_to_the_one_who_gets_it() {
    let mut game = crypt(4);
    let brannoc = id(&game, "brannoc");
    let give = BTreeMap::from([
        (
            "item".to_string(),
            Value::block(
                charming_rpg_dsl::model::BlockKind::Definition,
                "potion_of_healing",
            ),
        ),
        ("count".to_string(), Value::whole(1)),
    ]);
    let before = game.summary().last_entry;
    accepted(game.run_command("give_item", &[brannoc], give).unwrap());
    let lines = game.event_log_after_for(before, Viewer::player(Some(brannoc)));
    assert!(
        lines.iter().any(|l| l == "Brannoc has Potion of Healing."),
        "{lines:?}"
    );
}
