//! Attunement, and items worn, held and carried.

use super::*;

/// SRD 5.2.1's Attunement: "a creature must spend a Short Rest focused on
/// only that item", so it is attuned as the hour ends, not as it begins, and
/// the Log says so then.
#[test]
fn attunement_takes_effect_as_the_hour_ends() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let made = Edit::Create {
        description: None,
        key: Some("amulet_of_health".into()),
        name: "amulet_of_health".into(),
        entity_type: None,
        definition: Some("amulet_of_health".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    let con = number(&game, brannoc, "CON");
    let given = offer(&game, brannoc, "put_on", "Put on amulet_of_health");
    accepted(take(&mut game, brannoc, "put_on", given));
    let given = offer(&game, brannoc, "attune", "Attune to amulet_of_health");
    take(&mut game, brannoc, "attune", given);
    // The hour is asked for, and not yet spent
    assert!(game.time_request().is_some());
    assert_eq!(
        number(&game, brannoc, "CON"),
        con,
        "not attuned in the hour"
    );
    assert!(labels(&game, brannoc, "end_attunement").is_empty());
    let said = "Brannoc is attuned to amulet_of_health.";
    assert!(!game.event_log().iter().any(|l| l == said));
    accepted(game.approve_time_sure().unwrap());
    assert_eq!(number(&game, brannoc, "CON"), std::cmp::max(con, 19));
    assert!(!labels(&game, brannoc, "end_attunement").is_empty());
    let log = game.event_log();
    assert!(log.iter().any(|l| l == said), "{log:?}");
}

/// An hour's attunement passes under an automatic GM, which stopped it at
/// 100 rounds, saying only that it had stopped.
#[test]
fn attuning_passes_its_hour_under_an_automatic_gm() {
    let mut game = crypt(1);
    automatic(&mut game);
    let brannoc = id(&game, "brannoc");
    let made = Edit::Create {
        description: None,
        key: Some("amulet_of_health".into()),
        name: "amulet_of_health".into(),
        entity_type: None,
        definition: Some("amulet_of_health".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let given = offer(&game, brannoc, "put_on", "Put on amulet_of_health");
    accepted(take(&mut game, brannoc, "put_on", given));
    let before = game.world().time.now;
    let given = offer(&game, brannoc, "attune", "Attune to amulet_of_health");
    accepted(take(&mut game, brannoc, "attune", given));
    assert_eq!(game.world().time.now - before, 600);
    assert!(
        !labels(&game, brannoc, "end_attunement").is_empty(),
        "attuned"
    );
}

/// SRD 5.2.1's Ending Attunement: attunement ends "if another creature
/// attunes to the item". Brannoc attunes to an amulet and gives it to Wren,
/// who is offered it, though it is attuned: it is not one of her three, and
/// when her hour with it ends, it is hers, and Brannoc is told he is not
/// attuned to it.
#[test]
fn another_creature_attuning_ends_the_first_creatures_attunement() {
    let mut game = crypt(1);
    automatic(&mut game);
    let brannoc = id(&game, "brannoc");
    let wren = id(&game, "wren");
    let made = Edit::Create {
        description: None,
        key: Some("amulet_of_health".into()),
        name: "amulet_of_health".into(),
        entity_type: None,
        definition: Some("amulet_of_health".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let amulet = id(&game, "amulet_of_health");
    let given = offer(&game, brannoc, "put_on", "Put on amulet_of_health");
    accepted(take(&mut game, brannoc, "put_on", given));
    let given = offer(&game, brannoc, "attune", "Attune to amulet_of_health");
    accepted(take(&mut game, brannoc, "attune", given));
    assert_eq!(
        game.attribute(amulet, "ATTUNED_TO").unwrap(),
        Value::Entity(brannoc)
    );
    // Brannoc has it, attuned: nothing to attune to
    assert!(labels(&game, brannoc, "attune").is_empty());
    // He gives it to Wren
    let gave = Edit::Move {
        entity: amulet,
        to: wren,
        holder: Some("pack".into()),
    };
    accepted(game.edit(gave, None).unwrap());
    assert!(
        !labels(&game, wren, "attune").is_empty(),
        "attuned to another, so hers to attune to"
    );
    let given = offer(&game, wren, "attune", "Attune to amulet_of_health");
    accepted(take(&mut game, wren, "attune", given));
    assert_eq!(
        game.attribute(amulet, "ATTUNED_TO").unwrap(),
        Value::Entity(wren)
    );
    let log = game.event_log();
    assert!(
        log.iter()
            .any(|l| l
                == "Wren is attuned to amulet_of_health, which Brannoc is no longer attuned to."),
        "{log:?}"
    );
    // Hers now, as it was his: she cannot attune to it again
    assert!(labels(&game, wren, "attune").is_empty());
}

/// Puts an item of this definition in a creature's pack, and says which.
fn in_pack(game: &mut Game<MemoryStorage>, who: EntityId, definition: &str) -> EntityId {
    let made = Edit::Create {
        description: None,
        key: Some(definition.into()),
        name: definition.into(),
        entity_type: None,
        definition: Some(definition.into()),
        location: Some(who),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    id(game, definition)
}

/// Why a creature may not attune to an item now, or `None` if it may.
fn why_not_attune(game: &Game<MemoryStorage>, who: EntityId, item: &str) -> Option<String> {
    game.actions_for(who)
        .into_iter()
        .find(|o| o.action == "attune" && o.label == format!("Attune to {item}"))
        .unwrap_or_else(|| panic!("{item}: {:?}", labels(game, who, "attune")))
        .unavailable
}

/// SRD 5.2.1's Attunement Prerequisites: "If a magic item has a class
/// prerequisite, a creature must be a member of that class to attune to the
/// item", and a spellcaster is one who "can cast at least one spell using its
/// traits or features". Anyone could attune to anything.
#[test]
fn only_those_an_item_asks_for_attune_to_it() {
    let mut game = crypt(1);
    automatic(&mut game);
    let brannoc = id(&game, "brannoc");
    let ilse = id(&game, "ilse");
    let tamsin = id(&game, "tamsin");
    // A fighter, a wizard and a cleric
    for (item, fighter, wizard, cleric, who) in [
        ("wand_of_fireballs", false, true, true, "a spellcaster"),
        ("wand_of_the_war_mage", false, true, true, "a spellcaster"),
        ("hat_of_many_spells", false, true, false, "a wizard"),
        (
            "necklace_of_prayer_beads",
            false,
            false,
            true,
            "a cleric, druid or paladin",
        ),
        ("holy_avenger_longsword", false, false, false, "a paladin"),
        ("amulet_of_health", true, true, true, ""),
    ] {
        let made = in_pack(&mut game, brannoc, item);
        for (holder, may) in [(brannoc, fighter), (ilse, wizard), (tamsin, cleric)] {
            let given = Edit::Move {
                entity: made,
                to: holder,
                holder: Some("pack".into()),
            };
            game.edit(given, None).unwrap();
            let why = (!may).then(|| format!("Only {who} can attune to {item}."));
            assert_eq!(why_not_attune(&game, holder, item), why, "{item}");
        }
    }
}

/// SRD 5.2.1's Ending Attunement: "Your Attunement to an item ends if you no
/// longer satisfy the prerequisites for Attunement". A cleric of one level in
/// paladin attunes to a Holy Avenger, and the GM takes the level away, an edit,
/// which sets off no rule: she is attuned to it no longer, at once, and may
/// not attune again. Her amulet, which asks nothing, stays hers.
#[test]
fn attunement_ends_with_its_prerequisite() {
    let mut game = crypt(1);
    automatic(&mut game);
    let tamsin = id(&game, "tamsin");
    take_class(&mut game, tamsin, "paladin", 1);
    let sword = in_pack(&mut game, tamsin, "holy_avenger_longsword");
    let amulet = in_pack(&mut game, tamsin, "amulet_of_health");
    for item in ["holy_avenger_longsword", "amulet_of_health"] {
        let given = offer(&game, tamsin, "attune", &format!("Attune to {item}"));
        accepted(take(&mut game, tamsin, "attune", given));
    }
    for item in [sword, amulet] {
        assert_eq!(
            game.attribute(item, "ATTUNED_TO").unwrap(),
            Value::Entity(tamsin)
        );
    }
    set_level(&mut game, tamsin, "PALADIN_LEVEL", 0);
    let hers = labels(&game, tamsin, "end_attunement");
    assert!(
        hers.contains(&"End attunement to amulet_of_health".to_string()),
        "{hers:?}"
    );
    assert!(!hers.iter().any(|l| l.contains("holy_avenger")), "{hers:?}");
    assert_eq!(
        why_not_attune(&game, tamsin, "holy_avenger_longsword").as_deref(),
        Some("Only a paladin can attune to holy_avenger_longsword.")
    );
}

/// SRD 5.2.1's Dwarven Thrower: "Requires Attunement by a Dwarf or a Creature
/// Attuned to a Belt of Dwarvenkind", so it goes as the belt does.
#[test]
fn a_dwarven_thrower_asks_for_a_dwarf_or_the_belt() {
    let mut game = crypt(1);
    automatic(&mut game);
    let wren = id(&game, "wren");
    let thrower = in_pack(&mut game, wren, "dwarven_thrower");
    assert_eq!(
        why_not_attune(&game, wren, "dwarven_thrower").as_deref(),
        Some(
            "Only a dwarf or creature attuned to a Belt of Dwarvenkind can attune to dwarven_thrower."
        )
    );
    in_pack(&mut game, wren, "belt_of_dwarvenkind");
    for item in ["belt_of_dwarvenkind", "dwarven_thrower"] {
        let given = offer(&game, wren, "attune", &format!("Attune to {item}"));
        accepted(take(&mut game, wren, "attune", given));
    }
    assert_eq!(
        game.attribute(thrower, "ATTUNED_TO").unwrap(),
        Value::Entity(wren)
    );
    let given = offer(
        &game,
        wren,
        "end_attunement",
        "End attunement to belt_of_dwarvenkind",
    );
    accepted(take(&mut game, wren, "end_attunement", given));
    pass_time(&mut game);
    assert_eq!(game.attribute(thrower, "ATTUNED_TO").unwrap(), Value::Null);
    let said = "Wren is no longer attuned to dwarven_thrower, which only a dwarf or creature attuned to a Belt of Dwarvenkind can be.";
    let log = game.event_log();
    assert!(log.iter().any(|l| l == said), "{log:?}");
}

/// SRD 5.2.1's Attunement: a magic item gives its magic only to the creature
/// attuned to it. Brannoc attunes to a Cloak of Protection and gives it to
/// Wren, who puts it on: she has none of its bonus to Armor Class until she
/// attunes to it herself, and then Brannoc, who is no longer attuned, has
/// none either.
#[test]
fn an_item_attuned_to_another_gives_its_bearer_nothing() {
    let mut game = crypt(1);
    automatic(&mut game);
    let brannoc = id(&game, "brannoc");
    let wren = id(&game, "wren");
    let ac_brannoc = number(&game, brannoc, "AC");
    let ac_wren = number(&game, wren, "AC");
    let made = Edit::Create {
        description: None,
        key: Some("cloak_of_protection".into()),
        name: "cloak_of_protection".into(),
        entity_type: None,
        definition: Some("cloak_of_protection".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let cloak = id(&game, "cloak_of_protection");
    let given = offer(&game, brannoc, "put_on", "Put on cloak_of_protection");
    accepted(take(&mut game, brannoc, "put_on", given));
    assert_eq!(number(&game, brannoc, "AC"), ac_brannoc, "not yet attuned");
    let given = offer(&game, brannoc, "attune", "Attune to cloak_of_protection");
    accepted(take(&mut game, brannoc, "attune", given));
    assert_eq!(number(&game, brannoc, "AC"), ac_brannoc + 1);
    let gave = Edit::Move {
        entity: cloak,
        to: wren,
        holder: Some("pack".into()),
    };
    accepted(game.edit(gave, None).unwrap());
    let given = offer(&game, wren, "put_on", "Put on cloak_of_protection");
    accepted(take(&mut game, wren, "put_on", given));
    assert_eq!(number(&game, wren, "AC"), ac_wren, "attuned to Brannoc");
    let given = offer(&game, wren, "attune", "Attune to cloak_of_protection");
    accepted(take(&mut game, wren, "attune", given));
    assert_eq!(number(&game, wren, "AC"), ac_wren + 1);
}

/// An item of several kinds costs its least, and its card says "from": a
/// Belt of Giant Strength, from 4000 gp, and magic ammunition, from its least
/// costly; a Cloak of Protection has one cost, said plain.
#[test]
fn a_card_says_from_for_an_item_of_varying_rarity() {
    let game = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    // The card as a sheet draws it, with its cost, not as a picker's option
    let card = |key: &str| {
        let card = charming_rpg_engine::draft::definition_card(&game, key, "magic_item").unwrap();
        serde_json::to_string(&card).unwrap()
    };
    let belt = card("belt_of_giant_strength");
    assert!(belt.contains("from 4000 gp"), "{belt}");
    let ammunition = card("magic_ammunition");
    assert!(ammunition.contains("from 20 gp"), "{ammunition}");
    let cloak = card("cloak_of_protection");
    assert!(!cloak.contains("from "), "{cloak}");
    assert!(cloak.contains("gp"), "{cloak}");
}

/// Ending Attunement (SRD 5.2.1): "You can also voluntarily end Attunement by
/// spending another Short Rest focused on the item": the item gives nothing
/// again, and its place of the three is free.
#[test]
fn attunement_can_be_ended_in_a_short_rest() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let made = Edit::Create {
        description: None,
        key: Some("amulet_of_health".into()),
        name: "amulet_of_health".into(),
        entity_type: None,
        definition: Some("amulet_of_health".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    let hour = |game: &mut Game<MemoryStorage>, action: &str, label: &str| {
        let given = offer(game, brannoc, action, label);
        take(game, brannoc, action, given);
        accepted(game.approve_time_sure().unwrap());
    };
    let con = number(&game, brannoc, "CON");
    let given = offer(&game, brannoc, "put_on", "Put on amulet_of_health");
    accepted(take(&mut game, brannoc, "put_on", given));
    hour(&mut game, "attune", "Attune to amulet_of_health");
    assert_eq!(number(&game, brannoc, "CON"), std::cmp::max(con, 19));
    hour(
        &mut game,
        "end_attunement",
        "End attunement to amulet_of_health",
    );
    assert_eq!(number(&game, brannoc, "CON"), con);
    assert!(labels(&game, brannoc, "end_attunement").is_empty());
    assert!(!labels(&game, brannoc, "attune").is_empty());
}

/// "...unless the item is cursed" (SRD 5.2.1, Ending Attunement): a cursed
/// item's attunement is not offered to end, and a plain one's still is.
#[test]
fn a_cursed_items_attunement_cannot_be_ended() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    hold(&mut game, brannoc, "amulet_of_health", "pack");
    hold(&mut game, brannoc, "armor_of_vulnerability_padded", "pack");
    for item in ["amulet_of_health", "armor_of_vulnerability_padded"] {
        let it = id(&game, &format!("{item}_held"));
        let on = Edit::Set {
            entity: it,
            attribute: "ATTUNED".into(),
            value: Value::Bool(true),
        };
        game.edit(on, None).unwrap();
    }
    let offered = labels(&game, brannoc, "end_attunement");
    assert!(
        offered.iter().any(|l| l.contains("amulet_of_health")),
        "{offered:?}"
    );
    assert!(
        !offered.iter().any(|l| l.contains("armor_of_vulnerability")),
        "{offered:?}"
    );
}

/// The Dead condition (SRD 5.2.1): "If the creature had Attunement to one or
/// more magic items, it is no longer attuned to them." The place is free
/// again, and the item gives nothing.
#[test]
fn death_ends_attunement() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let made = Edit::Create {
        description: None,
        key: Some("amulet_of_health".into()),
        name: "amulet_of_health".into(),
        entity_type: None,
        definition: Some("amulet_of_health".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    let con = number(&game, brannoc, "CON");
    let given = offer(&game, brannoc, "put_on", "Put on amulet_of_health");
    accepted(take(&mut game, brannoc, "put_on", given));
    let given = offer(&game, brannoc, "attune", "Attune to amulet_of_health");
    take(&mut game, brannoc, "attune", given);
    accepted(game.approve_time_sure().unwrap());
    assert_eq!(number(&game, brannoc, "CON"), std::cmp::max(con, 19));
    // Down, then hit twice, the second a critical hit: three failed death
    // saves
    set_level(&mut game, brannoc, "HP", 0);
    start(&mut game, brannoc, "unconscious");
    for critical in [false, true] {
        let blow = BTreeMap::from([
            ("dice".to_string(), Value::String("1d4".into())),
            ("kind".to_string(), Value::String("slashing".into())),
            ("critical".to_string(), Value::Bool(critical)),
        ]);
        accepted(game.run_command("deal_damage", &[brannoc], blow).unwrap());
    }
    assert!(has(&game, brannoc, "dead"));
    assert_eq!(number(&game, brannoc, "CON"), con);
    assert!(labels(&game, brannoc, "end_attunement").is_empty());
}

/// Magic items of the common kinds, carried: an Amulet of Health makes
/// Constitution 19 once attuned; a Ring of Protection adds 1 to AC once
/// attuned; Bracers of Defense add 2 to AC only with no armour or shield.
#[test]
fn attuned_items_set_scores_and_add_to_ac() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let carry = |game: &mut Game<MemoryStorage>, definition: &str| -> EntityId {
        let made = Edit::Create {
            description: None,
            key: Some(definition.into()),
            name: definition.into(),
            entity_type: None,
            definition: Some(definition.into()),
            location: None,
            holder: None,
            values: BTreeMap::new(),
        };
        game.edit(made, None).unwrap();
        let it = id(game, definition);
        let into = Edit::Move {
            entity: it,
            to: brannoc,
            holder: Some("pack".into()),
        };
        game.edit(into, None).unwrap();
        it
    };
    // Attuning asks for an hour, which the GM approves
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    let attune = |game: &mut Game<MemoryStorage>, label: &str| {
        let given = offer(game, brannoc, "attune", label);
        take(game, brannoc, "attune", given);
        accepted(game.approve_time_sure().unwrap());
    };
    let put_on = |game: &mut Game<MemoryStorage>, label: &str| {
        let given = offer(game, brannoc, "put_on", label);
        accepted(take(game, brannoc, "put_on", given));
    };
    let con = number(&game, brannoc, "CON");
    let ac = number(&game, brannoc, "AC");
    carry(&mut game, "amulet_of_health");
    carry(&mut game, "ring_of_protection");
    assert_eq!(number(&game, brannoc, "CON"), con);
    assert_eq!(number(&game, brannoc, "AC"), ac);
    // Attuned in the pack, in contact with it, but not worn, it gives
    // nothing (SRD 5.2.1, Wearing and Wielding Items)
    attune(&mut game, "Attune to amulet_of_health");
    assert_eq!(number(&game, brannoc, "CON"), con);
    put_on(&mut game, "Put on amulet_of_health");
    assert_eq!(number(&game, brannoc, "CON"), std::cmp::max(con, 19));
    attune(&mut game, "Attune to ring_of_protection");
    assert_eq!(number(&game, brannoc, "AC"), ac);
    put_on(&mut game, "Put on ring_of_protection");
    assert_eq!(number(&game, brannoc, "AC"), ac + 1);
    // Not a second copy: "you can't attune to more than one copy of an
    // item. For example, you can't attune to more than one Ring of
    // Protection at a time" (SRD 5.2.1, Attunement)
    let second = Edit::Create {
        description: None,
        key: Some("second_ring".into()),
        name: "second ring".into(),
        entity_type: None,
        definition: Some("ring_of_protection".into()),
        location: Some(brannoc),
        holder: Some("pack".into()),
        values: BTreeMap::new(),
    };
    game.edit(second, None).unwrap();
    let again = offer(&game, brannoc, "attune", "Attune to second ring");
    let refused = take(&mut game, brannoc, "attune", again);
    assert!(
        matches!(&refused, Outcome::Rejected { reason } if reason.contains("attuned to another second ring")),
        "{refused:?}"
    );
    let second = id(&game, "second_ring");
    game.edit(Edit::Remove { entity: second }, None).unwrap();

    carry(&mut game, "bracers_of_defense");
    attune(&mut game, "Attune to bracers_of_defense");
    put_on(&mut game, "Put on bracers_of_defense");
    assert_eq!(number(&game, brannoc, "AC"), ac + 1);
    // A fourth: three is the most
    carry(&mut game, "headband_of_intellect");
    let fourth = offer(&game, brannoc, "attune", "Attune to headband_of_intellect");
    assert!(!matches!(
        take(&mut game, brannoc, "attune", fourth),
        Outcome::Accepted { .. }
    ));
    for gone in ["brannoc_mail", "brannoc_shield"] {
        let it = id(&game, gone);
        game.edit(Edit::Remove { entity: it }, None).unwrap();
    }
    let bare = 10 + number(&game, brannoc, "DEX_MOD");
    assert_eq!(number(&game, brannoc, "AC"), bare + 1 + 2);
}

/// Items which give Resistance: a Brooch of Shielding once attuned and
/// worn, Frost Brand wielded and attuned, and a Ring of Resistance worn
/// whose type the GM sets.
#[test]
fn worn_items_give_resistance() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let carry = |game: &mut Game<MemoryStorage>, definition: &str| -> EntityId {
        let made = Edit::Create {
            description: None,
            key: Some(definition.into()),
            name: definition.into(),
            entity_type: None,
            definition: Some(definition.into()),
            location: None,
            holder: None,
            values: BTreeMap::new(),
        };
        game.edit(made, None).unwrap();
        let it = id(game, definition);
        let into = Edit::Move {
            entity: it,
            to: brannoc,
            holder: Some("pack".into()),
        };
        game.edit(into, None).unwrap();
        it
    };
    let resists = |game: &Game<MemoryStorage>, kind: &str| {
        let Value::List(r) = game.attribute(brannoc, "RESIST").unwrap() else {
            panic!("RESIST is a list");
        };
        r.contains(&Value::String(kind.into()))
    };
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    let wear = |game: &mut Game<MemoryStorage>, action: &str, label: &str| {
        let given = offer(game, brannoc, action, label);
        accepted(take(game, brannoc, action, given));
    };
    carry(&mut game, "brooch_of_shielding");
    wear(&mut game, "put_on", "Put on brooch_of_shielding");
    assert!(!resists(&game, "force"), "not until attuned");
    let given = offer(&game, brannoc, "attune", "Attune to brooch_of_shielding");
    take(&mut game, brannoc, "attune", given);
    accepted(game.approve_time_sure().unwrap());
    assert!(resists(&game, "force"));
    // "while you hold the weapon", so not carried
    carry(&mut game, "frost_brand_longsword");
    assert!(!resists(&game, "fire"), "carried, not held");
    wear(&mut game, "wield", "Wield frost_brand_longsword");
    // "Very Rare (Requires Attunement)" in SRD 5.2.1's header
    assert!(!resists(&game, "fire"), "held, not attuned");
    let given = offer(&game, brannoc, "attune", "Attune to frost_brand_longsword");
    take(&mut game, brannoc, "attune", given);
    accepted(game.approve_time_sure().unwrap());
    assert!(resists(&game, "fire"));
    let ring = carry(&mut game, "ring_of_resistance");
    wear(&mut game, "put_on", "Put on ring_of_resistance");
    assert!(!resists(&game, "thunder"));
    let chosen = Edit::Set {
        entity: ring,
        attribute: "RESISTS".into(),
        value: Value::List(vec![Value::String("thunder".into())]),
    };
    game.edit(chosen, None).unwrap();
    assert!(resists(&game, "thunder"));
}

/// A cloak is worn one at a time (SRD 5.2.1, Multiple Items of the Same
/// Kind: "one cloak"): putting on a second puts the first in the pack, and
/// its bonus goes with it; rings are worn as many as there are; and Take
/// off puts one back. Put on offers only what is worn, Hold only what is
/// held, and neither what works carried or is used up.
#[test]
fn one_cloak_at_a_time_and_rings_as_many() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    let wear = |game: &mut Game<MemoryStorage>, action: &str, label: &str| {
        let given = offer(game, tamsin, action, label);
        accepted(take(game, tamsin, action, given));
    };
    let ac = number(&game, tamsin, "AC");
    assert!(has(&game, tamsin, "cloak_of_protection"));
    for item in [
        "cloak_of_displacement",
        "ring_of_protection",
        "ring_of_swimming",
        "staff_of_fire",
        "stone_of_good_luck_luckstone",
        "bag_of_holding",
    ] {
        hold(&mut game, tamsin, item, "pack");
    }
    assert_eq!(
        labels(&game, tamsin, "put_on"),
        [
            "Put on cloak_of_displacement",
            "Put on ring_of_protection",
            "Put on ring_of_swimming"
        ]
    );
    assert_eq!(labels(&game, tamsin, "hold_item"), ["Hold staff_of_fire"]);

    wear(&mut game, "put_on", "Put on cloak_of_displacement");
    let cloak = game.attribute(tamsin, "cloak").unwrap();
    assert_eq!(
        cloak,
        Value::Entity(id(&game, "cloak_of_displacement_held"))
    );
    assert!(!has(&game, tamsin, "cloak_of_protection"), "taken off");
    assert_eq!(number(&game, tamsin, "AC"), ac - 1);
    assert!(
        labels(&game, tamsin, "put_on")
            .iter()
            .any(|l| l == "Put on Cloak of protection")
    );

    wear(&mut game, "put_on", "Put on ring_of_protection");
    wear(&mut game, "put_on", "Put on ring_of_swimming");
    let Value::List(rings) = game.attribute(tamsin, "rings").unwrap() else {
        panic!("rings is a list");
    };
    assert_eq!(rings.len(), 2);
    wear(&mut game, "take_off", "Take off cloak_of_displacement");
    wear(&mut game, "put_on", "Put on Cloak of protection");
    assert!(has(&game, tamsin, "cloak_of_protection"));
    assert_eq!(number(&game, tamsin, "AC"), ac);
}

/// A Stone of Good Luck works "While this polished agate is on your
/// person", so from the pack; a Wand of Magic Missiles' charges are cast
/// "While holding it", so put away it casts nothing (SRD 5.2.1).
#[test]
fn a_luckstone_works_carried_and_a_wand_only_held() {
    let mut game = crypt(1);
    let (brannoc, ilse) = (id(&game, "brannoc"), id(&game, "ilse"));
    let save = number(&game, brannoc, "WIS_SAVE");
    hold(&mut game, brannoc, "stone_of_good_luck_luckstone", "pack");
    let stone = id(&game, "stone_of_good_luck_luckstone_held");
    let attuned = Edit::Set {
        entity: stone,
        attribute: "ATTUNED".into(),
        value: Value::Bool(true),
    };
    accepted(game.edit(attuned, None).unwrap());
    assert_eq!(number(&game, brannoc, "WIS_SAVE"), save + 1);

    assert!(!labels(&game, ilse, "wand_missiles").is_empty());
    let away = offer(&game, ilse, "take_off", "Put away Wand of magic missiles");
    accepted(take(&mut game, ilse, "take_off", away));
    assert!(labels(&game, ilse, "wand_missiles").is_empty(), "put away");
    let held = offer(&game, ilse, "hold_item", "Hold Wand of magic missiles");
    accepted(take(&mut game, ilse, "hold_item", held));
    assert!(!labels(&game, ilse, "wand_missiles").is_empty());
}

/// The special magic armours are Fifth's armour, one for each the SRD 5.2.1
/// header allows: Dwarven Plate is donned, taking ten minutes, as Heavy
/// Armor does, and gives its +2; Demon Armor's +1 counts only once
/// attuned, as "you gain only its nonmagical benefits" until then; and
/// Doff puts it back in the pack.
#[test]
fn special_armour_is_donned_and_its_bonus_counts_once_attuned() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let manual = Edit::Gm {
        mode: charming_rpg_dsl::model::GmMode::Manual,
    };
    game.edit(manual, None).unwrap();
    let act = |game: &mut Game<MemoryStorage>, action: &str, label: &str| {
        let given = offer(game, brannoc, action, label);
        take(game, brannoc, action, given);
        accepted(game.approve_time_sure().unwrap());
    };
    // In chain mail, AC 16, with his shield and Defense
    let in_mail = number(&game, brannoc, "AC");
    let plate = in_mail - 16 + 18;
    hold(&mut game, brannoc, "dwarven_plate_plate", "pack");
    let minutes = game.world().time.now;
    act(&mut game, "don_armour", "Don dwarven_plate_plate");
    // Plate is heavy: 10 minutes on, and the chain mail's 5 off
    assert_eq!(game.world().time.now - minutes, 150);
    assert_eq!(number(&game, brannoc, "AC"), plate + 2);
    let mail = id(&game, "brannoc_mail");
    assert_eq!(
        game.attribute(brannoc, "pack")
            .map(|p| matches!(p, Value::List(l) if l.contains(&Value::Entity(mail)))),
        Ok(true)
    );

    hold(&mut game, brannoc, "demon_armor_plate", "pack");
    act(&mut game, "don_armour", "Don demon_armor_plate");
    assert_eq!(number(&game, brannoc, "AC"), plate, "not attuned");
    act(&mut game, "attune", "Attune to demon_armor_plate");
    assert_eq!(number(&game, brannoc, "AC"), plate + 1);
    act(&mut game, "doff_armour", "Doff demon_armor_plate");
    assert_eq!(game.attribute(brannoc, "armour").unwrap(), Value::Null);
}

/// A creature has two hands (SRD 5.2.1): a weapon in each, or a weapon and
/// a shield, or a weapon and a wand, but not three, and a Two-Handed weapon
/// takes both. Brannoc, with a longsword and a shield, cannot also hold a
/// wand nor wield a greataxe; without the shield he can hold the wand, and
/// the Shield of the Cavalier, once attuned, gives its +2 when strapped on.
#[test]
fn two_hands_hold_two_things() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    for item in [
        "wand_of_magic_missiles",
        "greataxe",
        "shield_of_the_cavalier",
    ] {
        hold(&mut game, brannoc, item, "pack");
    }
    let refused = |game: &mut Game<MemoryStorage>, action: &str, label: &str| {
        let given = offer(game, brannoc, action, label);
        match take(game, brannoc, action, given) {
            Outcome::Rejected { reason } => reason,
            other => panic!("{action} was {other:?}"),
        }
    };
    let said = refused(&mut game, "hold_item", "Hold wand_of_magic_missiles");
    assert!(said.contains("no hand free"), "{said}");
    let said = refused(&mut game, "wield", "Wield greataxe");
    assert!(said.contains("no hand free for greataxe"), "{said}");

    let act = |game: &mut Game<MemoryStorage>, action: &str, label: &str| {
        let given = offer(game, brannoc, action, label);
        accepted(take(game, brannoc, action, given));
        pass_time(game);
    };
    let ac = number(&game, brannoc, "AC");
    act(&mut game, "doff_shield", "Doff Shield");
    assert_eq!(number(&game, brannoc, "AC"), ac - 2);
    act(&mut game, "hold_item", "Hold wand_of_magic_missiles");
    // Both hands full now: the shield wants one
    let said = refused(&mut game, "don_shield", "Don shield_of_the_cavalier");
    assert!(said.contains("no hand free"), "{said}");
    act(&mut game, "take_off", "Put away wand_of_magic_missiles");
    act(&mut game, "don_shield", "Don shield_of_the_cavalier");
    assert_eq!(
        number(&game, brannoc, "AC"),
        ac,
        "a shield's 2, not yet its own"
    );
    let cavalier = id(&game, "shield_of_the_cavalier_held");
    let attuned = Edit::Set {
        entity: cavalier,
        attribute: "ATTUNED".into(),
        value: Value::Bool(true),
    };
    accepted(game.edit(attuned, None).unwrap());
    assert_eq!(number(&game, brannoc, "AC"), ac + 2);

    // Put in his hands by the GM, three things cannot be attacked with
    let wand = id(&game, "wand_of_magic_missiles_held");
    let into = Edit::Move {
        entity: wand,
        to: brannoc,
        holder: Some("focus".into()),
    };
    game.edit(into, None).unwrap();
    stand(&mut game, brannoc, 6, 3);
    let given = offer(&game, brannoc, "attack", "Attack Goblin");
    let given = Inputs::from([("target".to_string(), given["target"].clone())]);
    match take(&mut game, brannoc, "attack", given) {
        Outcome::Rejected { reason } => assert!(reason.contains("more than two hands"), "{reason}"),
        other => panic!("{other:?}"),
    }
}

/// A two-handed weapon and a shield fill the off hand as well as the hand
/// they are in (spans), so the sheet's drag, which is a move, refuses a
/// dagger there at once, with the reason, and not only at the attack. Wield
/// still puts the off hand's weapon in the pack before the greataxe goes in.
#[test]
fn a_two_handed_weapon_and_a_shield_fill_the_off_hand() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    for item in ["greataxe", "dagger", "shield"] {
        hold(&mut game, brannoc, item, "pack");
    }
    let dagger = id(&game, "dagger_held");
    let spare = id(&game, "shield_held");
    let axe = id(&game, "greataxe_held");
    let into = |entity, holder: &str| Edit::Move {
        entity,
        to: brannoc,
        holder: Some(holder.into()),
    };
    // A shield is not put in the off hand, which holds weapons, as it is
    // not the shield's slot
    let why = match game.edit(into(spare, "off_hand"), None).unwrap() {
        Outcome::Halted { reason } => reason,
        other => panic!("{other:?}"),
    };
    assert!(why.contains("holds weapon"), "{why}");
    // A shield on the arm: a dagger cannot go in the off hand
    let refused = match game.edit(into(dagger, "off_hand"), None).unwrap() {
        Outcome::Halted { reason } => reason,
        other => panic!("{other:?}"),
    };
    assert!(
        refused.contains("off_hand") && refused.contains("Shield"),
        "{refused}"
    );
    let act = |game: &mut Game<MemoryStorage>, action: &str, label: &str| {
        let given = offer(game, brannoc, action, label);
        accepted(take(game, brannoc, action, given));
        pass_time(game);
    };
    act(&mut game, "doff_shield", "Doff Shield");
    accepted(game.edit(into(dagger, "off_hand"), None).unwrap());

    // The dagger in the off hand is put away by Wield before the greataxe
    // goes in, and then the off hand is the greataxe's
    act(&mut game, "wield", "Wield greataxe");
    assert_eq!(
        game.attribute(brannoc, "main_hand").unwrap(),
        Value::Entity(axe)
    );
    assert_eq!(
        game.attribute(brannoc, "off_hand").unwrap(),
        Value::Entity(axe)
    );
    let refused = match game.edit(into(dagger, "off_hand"), None).unwrap() {
        Outcome::Halted { reason } => reason,
        other => panic!("{other:?}"),
    };
    assert!(
        refused.contains("off_hand") && refused.contains("greataxe"),
        "{refused}"
    );
    // and no shield on top of it
    let shield = spare;
    assert!(matches!(
        game.edit(into(shield, "shield"), None).unwrap(),
        Outcome::Halted { .. }
    ));
    // A one-handed weapon in its place frees the hand again
    hold(&mut game, brannoc, "longsword", "pack");
    act(&mut game, "wield", "Wield longsword");
    accepted(game.edit(into(shield, "shield"), None).unwrap());
}

/// "You gain the Armor Class benefit of a Shield only if you have training
/// with it" (SRD 5.2.1): Wren, a rogue, gains none and is told so, until a
/// level of fighter trains her. A goblin, of no class, gains it as ever.
#[test]
fn a_shield_gives_ac_only_to_the_trained() {
    let mut game = crypt(1);
    let (wren, goblin) = (id(&game, "wren"), id(&game, "goblin_1"));
    let bare = number(&game, wren, "AC");
    hold(&mut game, wren, "shield", "pack");
    // A hand free for it
    for hand in ["main_hand", "off_hand"] {
        if let Value::Entity(held) = game.attribute(wren, hand).unwrap() {
            let away = Edit::Move {
                entity: held,
                to: wren,
                holder: Some("pack".into()),
            };
            accepted(game.edit(away, None).unwrap());
        }
    }
    let given = offer(&game, wren, "don_shield", "Don shield");
    accepted(take(&mut game, wren, "don_shield", given));
    assert_eq!(number(&game, wren, "AC"), bare);
    let log = game.event_log();
    let said = "Wren straps on shield, and has no training to gain AC by it.";
    assert!(log.iter().any(|l| l.contains(said)), "{log:?}");
    take_class(&mut game, wren, "fighter", 1);
    assert_eq!(number(&game, wren, "AC"), bare + 2);

    let shield = Edit::Move {
        entity: id(&game, "shield_held"),
        to: goblin,
        holder: Some("shield".into()),
    };
    let before = number(&game, goblin, "AC");
    accepted(game.edit(shield, None).unwrap());
    assert_eq!(number(&game, goblin, "AC"), before + 2);
}

/// A Luck Blade gives +1 to saving throws "While the weapon is on your
/// person", so from the pack, once attuned.
#[test]
fn a_luck_blade_works_from_the_pack() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let save = number(&game, brannoc, "CON_SAVE");
    hold(&mut game, brannoc, "luck_blade_longsword", "pack");
    let blade = id(&game, "luck_blade_longsword_held");
    let attuned = Edit::Set {
        entity: blade,
        attribute: "ATTUNED".into(),
        value: Value::Bool(true),
    };
    accepted(game.edit(attuned, None).unwrap());
    assert_eq!(number(&game, brannoc, "CON_SAVE"), save + 1);
}

/// A Periapt of Proof against Poison, worn and attuned, gives Immunity to
/// Poison damage and the Poisoned condition (SRD 5.2.1).
#[test]
fn a_periapt_of_proof_against_poison_gives_immunity() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    hold(&mut game, wren, "periapt_of_proof_against_poison", "worn");
    let periapt = id(&game, "periapt_of_proof_against_poison_held");
    // Worn but not yet attuned, it does nothing
    start(&mut game, wren, "poisoned");
    assert!(has(&game, wren, "poisoned"));
    let cure = Edit::EndStatus {
        entity: wren,
        status: "poisoned".into(),
    };
    accepted(game.edit(cure, None).unwrap());
    let attuned = Edit::Set {
        entity: periapt,
        attribute: "ATTUNED".into(),
        value: Value::Bool(true),
    };
    accepted(game.edit(attuned, None).unwrap());
    start(&mut game, wren, "poisoned");
    assert!(!has(&game, wren, "poisoned"));
    let hp = number(&game, wren, "HP");
    let poison = BTreeMap::from([
        ("plus".to_string(), Value::whole(5)),
        ("kind".to_string(), Value::String("poison".into())),
    ]);
    accepted(game.run_command("deal_damage", &[wren], poison).unwrap());
    assert_eq!(number(&game, wren, "HP"), hp);
}

/// SRD 5.2.1 gives no time to put on a cloak or ring, so in a fight the
/// turn's free object interaction does it and a second needs the Utilize
/// action (Time-Limited Object Interactions); out of one, each is free.
#[test]
fn putting_on_and_taking_off_is_an_object_interaction() {
    let mut game = crypt(1);
    let tamsin = id(&game, "tamsin");
    hold(&mut game, tamsin, "ring_of_swimming", "pack");
    hold(&mut game, tamsin, "ring_of_protection", "pack");
    assert_eq!(labels(&game, tamsin, "put_on").len(), 2);
    let goblin = id(&game, "goblin_1");
    accepted(
        game.set_encounter(true, Some(vec![tamsin, goblin]))
            .unwrap(),
    );
    set_level(&mut game, tamsin, "INTERACTIONS", 1);
    assert!(
        labels(&game, tamsin, "put_on")
            .iter()
            .all(|l| !l.contains("Utilize"))
    );
    set_level(&mut game, tamsin, "INTERACTIONS", 0);
    assert!(
        labels(&game, tamsin, "put_on")
            .iter()
            .all(|l| l.ends_with("(Utilize action)")),
        "{:?}",
        labels(&game, tamsin, "put_on")
    );
    assert!(
        labels(&game, tamsin, "take_off")
            .iter()
            .all(|l| l.ends_with("(Utilize action)")),
        "{:?}",
        labels(&game, tamsin, "take_off")
    );
}

/// "Donning and Doffing Armor" (SRD 5.2.1): Light 1 minute to don or doff,
/// Medium 5 to don and 1 to doff, Heavy 10 and 5: 10, 50 and 100 rounds to
/// don, 10, 10 and 50 to doff, whatever the armour is made of, and none in a
/// fight.
#[test]
fn armour_takes_its_time_by_weight_whatever_it_is() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    // What he wears comes off first, and heavy
    let given = offer(&game, brannoc, "doff_armour", "Doff");
    accepted(take(&mut game, brannoc, "doff_armour", given));
    assert_eq!(game.time_request().unwrap().amount, 50);
    pass_time(&mut game);
    for (armour, don, doff) in [
        ("leather", 10, 10),
        ("leather_plus_1", 10, 10),
        ("chain_shirt", 50, 10),
        ("breastplate_plus_2", 50, 10),
        ("demon_armor_plate", 100, 50),
        ("plate", 100, 50),
    ] {
        hold(&mut game, brannoc, armour, "pack");
        let label = format!("Don {armour}");
        let given = offer(&game, brannoc, "don_armour", &label);
        accepted(take(&mut game, brannoc, "don_armour", given));
        assert_eq!(game.time_request().unwrap().amount, don, "{armour}");
        pass_time(&mut game);
        let given = offer(&game, brannoc, "doff_armour", "Doff");
        accepted(take(&mut game, brannoc, "doff_armour", given));
        assert_eq!(game.time_request().unwrap().amount, doff, "{armour}");
        pass_time(&mut game);
    }
    let goblin = id(&game, "goblin_1");
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    assert!(labels(&game, brannoc, "don_armour").is_empty());
}

/// Donning heavy armour over other armour takes the old off first: 100
/// rounds and 50 more, over an automatic GM's 100 for a request made by mistake, so
/// it is asked for at length, as a rest is.
#[test]
fn heavy_armour_swapped_for_heavy_passes_under_an_automatic_gm() {
    let mut game = crypt(1);
    automatic(&mut game);
    let brannoc = id(&game, "brannoc");
    hold(&mut game, brannoc, "plate", "pack");
    let given = offer(&game, brannoc, "don_armour", "Don plate");
    let before = game.world().time.now;
    accepted(take(&mut game, brannoc, "don_armour", given));
    assert_eq!(game.world().time.now - before, 150);
    assert!(
        !game
            .timeline()
            .unwrap()
            .iter()
            .any(|e| matches!(e.kind, EntryKind::Halted { .. })),
        "nothing halted"
    );
}

/// Wears `definition` in the armour slot of `who`, in place of what is there.
fn wear(game: &mut Game<MemoryStorage>, who: EntityId, definition: &str) {
    let worn: Vec<EntityId> = game.world().held(who, "armour").map(|e| e.id).collect();
    for entity in worn {
        game.edit(Edit::Remove { entity }, None).unwrap();
    }
    let made = Edit::Create {
        description: None,
        key: None,
        name: definition.into(),
        entity_type: None,
        definition: Some(definition.into()),
        location: Some(who),
        holder: Some("armour".into()),
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
}

/// Armor Training (SRD 5.2.1): "If you wear Light, Medium, or Heavy armor
/// and lack training with it, you have Disadvantage on any D20 Test that
/// involves Strength or Dexterity, and you can't cast spells". A wizard in
/// a Chain Shirt has both; in Elven Chain, which "you are considered
/// trained with ... even if you lack training with Medium or Heavy armor",
/// or in no armour, neither.
#[test]
fn armour_a_wearer_lacks_training_with_costs_disadvantage_and_spells() {
    let mut game = crypt(1);
    let ilse = id(&game, "ilse");
    let casts = |game: &Game<MemoryStorage>| {
        game.actions_for(ilse)
            .into_iter()
            .any(|o| o.action == "magic_missile")
    };
    let roll = |game: &mut Game<MemoryStorage>, skill: &str| {
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String(skill.into())),
            ("dc".to_string(), Value::whole(1)),
        ]);
        accepted(ask_and_answer(game, "check", ilse, args));
        last_roll(game, "check")
            .flags
            .get("disadvantage")
            .copied()
            .unwrap_or(0)
    };
    let save = |game: &mut Game<MemoryStorage>, ability: &str, tag: &str| {
        ask_for_save(game, ilse, ability);
        let record = last_roll(game, tag);
        record.flags.get("disadvantage").copied().unwrap_or(0)
    };
    assert!(casts(&game));
    assert_eq!(roll(&mut game, "Acrobatics"), 0);

    wear(&mut game, ilse, "chain_shirt");
    assert!(!casts(&game), "cast in armour it is not trained in");
    assert_eq!(roll(&mut game, "Acrobatics"), 1, "a Dexterity check");
    assert_eq!(roll(&mut game, "Athletics"), 1, "a Strength check");
    assert_eq!(roll(&mut game, "Arcana"), 0, "an Intelligence check");
    assert_eq!(save(&mut game, "DEX", "dex_save"), 1);
    assert_eq!(save(&mut game, "STR", "str_save"), 1);
    assert_eq!(save(&mut game, "WIS", "wis_save"), 0);

    wear(&mut game, ilse, "elven_chain_chain_shirt");
    assert!(casts(&game), "Elven Chain counts as trained");
    assert_eq!(roll(&mut game, "Acrobatics"), 0);
    assert_eq!(save(&mut game, "DEX", "dex_save"), 0);

    wear(&mut game, ilse, "chain_shirt");
    assert!(!casts(&game));
    let shirt = game.world().held(ilse, "armour").next().unwrap().id;
    game.edit(Edit::Remove { entity: shirt }, None).unwrap();
    assert!(casts(&game));
}

/// Adamantine Armor (SRD 5.2.1): "While you're wearing it, any Critical Hit
/// against you becomes a normal hit". A goblin's natural 20 on a fighter in
/// Chain Mail doubles its dice, and on one in Adamantine Armor does not,
/// and the Log says why.
#[test]
fn adamantine_armor_turns_a_critical_hit_into_a_normal_hit() {
    for adamantine in [false, true] {
        let mut found = false;
        for seed in 1..=300 {
            let mut game = crypt(seed);
            let brannoc = id(&game, "brannoc");
            let goblin = id(&game, "goblin_1");
            if adamantine {
                wear(&mut game, brannoc, "adamantine_armor_chain_mail");
            }
            stand(&mut game, brannoc, 6, 3);
            let given = game
                .actions_for(goblin)
                .into_iter()
                .find(|o| {
                    o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(brannoc))
                })
                .unwrap()
                .inputs;
            game.submit_as(Some(goblin), "attack", &given, Answerer::Gm)
                .unwrap();
            if game.prompt().is_some() {
                accepted(game.answer(true, Answerer::Player).unwrap());
            }
            if last_roll(&game, "attack").natural.to_string() != "20" {
                continue;
            }
            found = true;
            let dice = damage_dice(&game);
            let line = said(&game)
                .into_iter()
                .find(|l| l.contains("attacks Brannoc"))
                .unwrap();
            if adamantine {
                assert_eq!(dice.len(), 1, "{dice:?}");
                assert!(dice[0].starts_with("1d"), "{dice:?}");
                assert!(
                    line.contains("Adamantine Armor makes it a normal hit"),
                    "{line}"
                );
                assert!(line.ends_with("A hit."), "{line}");
            } else {
                assert!(dice[0].starts_with("2d"), "{dice:?}");
                assert!(line.ends_with("A critical hit!"), "{line}");
            }
            break;
        }
        assert!(found, "no natural 20 in 300 seeds");
    }
}

/// Mithral Armor (SRD 5.2.1): "If the armor normally imposes Disadvantage
/// on Dexterity (Stealth) checks or has a Strength requirement, the mithral
/// version of the armor doesn't": plate has both, mithral plate neither.
#[test]
fn mithral_armor_has_no_stealth_disadvantage_or_strength_requirement() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let stealth = |game: &mut Game<MemoryStorage>| {
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String("Stealth".into())),
            ("dc".to_string(), Value::whole(1)),
        ]);
        accepted(ask_and_answer(game, "check", brannoc, args));
        last_roll(game, "check")
            .flags
            .get("disadvantage")
            .copied()
            .unwrap_or(0)
    };
    wear(&mut game, brannoc, "plate");
    assert_eq!(stealth(&mut game), 1);
    wear(&mut game, brannoc, "mithral_armor_plate");
    assert_eq!(stealth(&mut game), 0);
    let worn = game.world().held(brannoc, "armour").next().unwrap();
    assert_eq!(worn.stored["STR_NEEDED"], Value::whole(0));
}
