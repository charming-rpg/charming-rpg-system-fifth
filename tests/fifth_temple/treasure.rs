//! Gold, treasure and what an ending gives.

use super::*;

/// A sum is shared between those chosen, each given a whole part and what is
/// left over a piece at a time to the first in entity order: Share gold of 100
/// among three is 34, 33 and 33, and a number which is not whole is refused.
#[test]
fn the_gm_shares_gold_between_those_chosen() {
    let mut game = temple();
    let three = ["brannoc", "wren", "ilse"].map(|k| id(&game, k));
    let gold = |game: &Game<MemoryStorage>, who| match game.attribute(who, "GOLD").unwrap() {
        Value::Number(n) => n.to_int().unwrap(),
        other => panic!("{other:?}"),
    };
    let was = three.map(|who| gold(&game, who));
    let mut chosen = three.to_vec();
    chosen.sort();
    let sum = BTreeMap::from([("amount".to_string(), Value::whole(100))]);
    accepted(game.run_command("share_gold", &chosen, sum).unwrap());
    let mut got: Vec<i64> = chosen
        .iter()
        .map(|who| gold(&game, *who) - was[three.iter().position(|t| t == who).unwrap()])
        .collect();
    assert_eq!(got, [34, 33, 33]);
    got.sort();
    assert_eq!(got.iter().sum::<i64>(), 100);
    // Not a whole number
    let half = BTreeMap::from([(
        "amount".to_string(),
        Value::Number(
            charming_rpg_dsl::decimal::Decimal::from_int(1)
                .unwrap()
                .checked_div(charming_rpg_dsl::decimal::Decimal::from_int(2).unwrap())
                .unwrap(),
        ),
    )]);
    let refused = game.run_command("share_gold", &chosen, half).unwrap();
    assert!(
        matches!(&refused, Outcome::Rejected { reason } if reason.contains("whole number")),
        "{refused:?}"
    );
}

/// The GM shares out what the party's treasure holds: 141 among the four
/// being played is 35 each, taken from the treasure, where the odd piece
/// stays. Share gold, which gives out new gold, is not offered on it, as the
/// play-test's GM shared 140 with that and the party had 280.
#[test]
fn the_gm_shares_out_the_treasures_gold() {
    let mut game = temple();
    let treasure = id(&game, "treasure");
    // As the GM's page offers them: those which run on it, less those whose
    // `when` leaves it out
    let offered = |game: &Game<MemoryStorage>, who| -> Vec<String> {
        game.commands()
            .into_iter()
            .filter(|c| c.party && c.label.starts_with("Share"))
            .filter(|c| game.left_out_of(&c.command, &[who]).is_empty())
            .filter(|c| game.not_offered_on(&c.command, &[who]).is_empty())
            .map(|c| c.label)
            .collect()
    };
    // Nothing to share out yet
    assert!(offered(&game, treasure).is_empty());
    let found = BTreeMap::from([("amount".to_string(), Value::whole(141))]);
    accepted(game.run_command("give_gold", &[treasure], found).unwrap());
    assert_eq!(offered(&game, treasure), ["Share out its gold"]);

    let party = ["brannoc", "wren", "ilse", "tamsin"].map(|k| id(&game, k));
    let gold = |game: &Game<MemoryStorage>, who| number(game, who, "GOLD");
    let had: Vec<i64> = party.iter().map(|who| gold(&game, *who)).collect();
    accepted(
        game.run_command("share_treasure", &[treasure], BTreeMap::new())
            .unwrap(),
    );
    let got: Vec<i64> = party
        .iter()
        .zip(had)
        .map(|(who, had)| gold(&game, *who) - had)
        .collect();
    assert_eq!(got, [35; 4]);
    assert_eq!(gold(&game, treasure), 1);
    // One piece among four is not shared, and stays
    accepted(
        game.run_command("share_treasure", &[treasure], BTreeMap::new())
            .unwrap(),
    );
    assert_eq!(gold(&game, treasure), 1);
    // On a character, Share gold is as it was, and says the gold is new
    assert_eq!(offered(&game, party[0]), ["Share gold"]);
}

/// The treasure reaches the sheet: the GM gives Wren the chest's potion,
/// which goes in her pack, and its gold, which adds to hers.
#[test]
fn the_gm_gives_the_treasure() {
    let mut game = temple();
    let wren = id(&game, "wren");
    let give = game.command_named("give_item").unwrap();
    let names = give.params[0].labels.clone().unwrap();
    assert!(names.iter().any(|n| n == "Potion of Healing"), "{names:?}");
    // and the scenario's own treasure, which is no item of Fifth's
    for found in [
        "Sesk's clutch of eggs",
        "Maddoc's circlet",
        "Ovin's letters",
        "A jade fish",
    ] {
        assert!(names.iter().any(|n| n == found), "{found} in {names:?}");
    }
    let potion = BTreeMap::from([(
        "item".to_string(),
        Value::block(
            charming_rpg_dsl::model::BlockKind::Definition,
            "potion_of_healing",
        ),
    )]);
    let in_pack = |game: &Game<MemoryStorage>| {
        game.world()
            .entities
            .into_iter()
            .filter(|e| e.definition.as_deref() == Some("potion_of_healing"))
            .count()
    };
    let before = in_pack(&game);
    accepted(game.run_command("give_item", &[wren], potion).unwrap());
    assert_eq!(in_pack(&game), before + 1);
    let gold = |game: &Game<MemoryStorage>| game.attribute(wren, "GOLD").unwrap();
    let was = gold(&game);
    let eighty = BTreeMap::from([("amount".to_string(), Value::whole(80))]);
    accepted(game.run_command("give_gold", &[wren], eighty).unwrap());
    let (Value::Number(was), Value::Number(now)) = (was, gold(&game)) else {
        panic!("gold is a number")
    };
    assert_eq!(
        now.checked_sub(was),
        charming_rpg_dsl::decimal::Decimal::from_int(80)
    );

    // More than she has is refused, with how much she has, and not said
    // to be paid, as the play-test of giving found
    let messages = |game: &Game<MemoryStorage>| {
        game.timeline()
            .unwrap()
            .iter()
            .filter(|e| matches!(e.kind, EntryKind::Message { .. }))
            .count()
    };
    let said = messages(&game);
    let too_much = BTreeMap::from([("amount".to_string(), Value::whole(-100_000))]);
    accepted(game.run_command("give_gold", &[wren], too_much).unwrap());
    assert_eq!(gold(&game), Value::Number(now));
    assert_eq!(messages(&game), said, "nothing said to be paid");
    let skipped = game
        .timeline()
        .unwrap()
        .iter()
        .rev()
        .find(|e| matches!(e.kind, EntryKind::CommandSkipped { .. }))
        .map(|e| game.entry_text(e, false))
        .unwrap();
    assert!(skipped.contains("Wren has 93 gp."), "{skipped}");
}

/// The GM gives the chest to the party as a whole: its potion and its gold
/// go in the party's treasure. Wren takes the potion, and shares the gold
/// out between her and Ilse, the odd piece left in the treasure.
#[test]
fn the_party_shares_out_its_treasure() {
    let mut game = temple();
    let [wren, ilse, treasure] = ["wren", "ilse", "treasure"].map(|k| id(&game, k));
    let potion = BTreeMap::from([(
        "item".to_string(),
        Value::block(
            charming_rpg_dsl::model::BlockKind::Definition,
            "potion_of_healing",
        ),
    )]);
    accepted(game.run_command("give_item", &[treasure], potion).unwrap());
    let gold = BTreeMap::from([("amount".to_string(), Value::whole(81))]);
    accepted(game.run_command("give_gold", &[treasure], gold).unwrap());

    let takes = labels(&game, wren, "take_treasure");
    assert_eq!(takes, ["Take Potion of Healing from The party's treasure"]);
    let potion = offer(&game, wren, "take_treasure", &takes[0]);
    accepted(take(&mut game, wren, "take_treasure", potion));
    assert!(labels(&game, wren, "take_treasure").is_empty());
    assert!(
        labels(&game, wren, "stow_treasure")
            .iter()
            .any(|l| l == "Put Potion of Healing in the party's treasure")
    );

    let gp = |game: &Game<MemoryStorage>, who| game.attribute(who, "GOLD").unwrap();
    let [wren_had, ilse_had] = [wren, ilse].map(|w| gp(&game, w));
    let mut share = offer(&game, wren, "share_gold", "Share out 81 gp");
    share.insert(
        "sharers".to_string(),
        Input::List(vec![Input::Entity(wren), Input::Entity(ilse)]),
    );
    accepted(take(&mut game, wren, "share_gold", share));
    let plus = |had: Value, n: i64| match had {
        Value::Number(d) => Value::Number(
            d.checked_add(charming_rpg_dsl::decimal::Decimal::from_int(n).unwrap())
                .unwrap(),
        ),
        _ => panic!("gold is a number"),
    };
    assert_eq!(gp(&game, wren), plus(wren_had, 40));
    assert_eq!(gp(&game, ilse), plus(ilse_had, 40));
    assert_eq!(gp(&game, treasure), Value::whole(1));
}

/// Sesk brought over to the party marks her ending as likely; ending with
/// it gives each of the party its experience, through Fifth's own rule, and
/// the village's pearls to the party's treasure.
#[test]
fn freeing_sesk_ends_it_with_the_villages_thanks() {
    let mut game = temple();
    let sesk = id(&game, "sesk");
    let likely = |game: &Game<MemoryStorage>| -> Vec<String> {
        game.endings()
            .into_iter()
            .filter(|e| e.likely)
            .map(|e| e.name)
            .collect()
    };
    let names: Vec<String> = game.endings().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["sesk_freed", "eggs_lost", "driven_off"]);
    assert!(likely(&game).is_empty());
    let party = BTreeMap::from([("side".to_string(), Value::String("party".into()))]);
    accepted(game.run_command("change_side", &[sesk], party).unwrap());
    assert_eq!(likely(&game), ["sesk_freed"]);

    let seated = ["brannoc", "wren", "ilse", "tamsin"].map(|k| id(&game, k));
    let xp = |game: &Game<MemoryStorage>| seated.map(|w| game.attribute(w, "XP").unwrap());
    let before = xp(&game);
    accepted(game.end_scenario(Some("sesk_freed")).unwrap());
    for (was, now) in before.into_iter().zip(xp(&game)) {
        let (Value::Number(was), Value::Number(now)) = (was, now) else {
            panic!("experience is a number")
        };
        assert_eq!(
            now.checked_sub(was),
            charming_rpg_dsl::decimal::Decimal::from_int(100)
        );
    }
    // The Log says who gained what, one line for each of the party
    let log = game.event_log();
    for name in ["Brannoc", "Wren", "Ilse", "Tamsin"] {
        let said = format!("{name} gains 100 XP.");
        assert_eq!(
            log.iter().filter(|l| l.contains(&said)).count(),
            1,
            "{said}: {log:?}"
        );
    }
    let treasure = id(&game, "treasure");
    assert_eq!(game.attribute(treasure, "GOLD").unwrap(), Value::whole(50));
    assert_eq!(
        game.ended().as_deref(),
        Some("The scenario ends: Sesk freed, the village's friends.")
    );
    // The village's pearls can still be shared out, and nothing else done
    let wren = seated[1];
    let offered: Vec<String> = game
        .actions_for(wren)
        .into_iter()
        .map(|o| o.action)
        .collect();
    assert!(offered.contains(&"share_gold".to_string()), "{offered:?}");
    assert!(!offered.contains(&"walk".to_string()), "{offered:?}");
}

/// A value as JSON, with no spans: where it was read from is all that
/// tells a written effect from one made on the page.
fn as_written<T: serde::Serialize>(value: &T) -> serde_json::Value {
    fn no_spans(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::Object(fields) => {
                fields.remove("span");
                fields.values_mut().for_each(no_spans);
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(no_spans),
            _ => {}
        }
    }
    let mut json = serde_json::to_value(value).unwrap();
    no_spans(&mut json);
    json
}

/// The temple's three endings are made of rewards the page could have
/// chosen: each reads back, and the effects made from what was read are
/// the effects written, so an ending made on the page plays as this does.
#[test]
fn the_temples_endings_read_back_as_chosen_rewards() {
    use charming_rpg_dsl::chosen::{Given, GivenTo, Named, Recipient, Reward};
    let game = temple();
    let defs = game.definition();
    let xp = |n: i64| Reward {
        procedure: "gain_xp".into(),
        to: Some(Recipient {
            param: "who".into(),
            whom: GivenTo::Seated,
        }),
        values: vec![Named {
            name: "amount".into(),
            value: Given::Number(charming_rpg_dsl::decimal::Decimal::from_int(n).unwrap()),
        }],
    };
    let pearls = Reward {
        procedure: "give_gold".into(),
        to: Some(Recipient {
            param: "to".into(),
            whom: GivenTo::Entity("treasure".into()),
        }),
        values: vec![Named {
            name: "amount".into(),
            value: Given::Number(charming_rpg_dsl::decimal::Decimal::from_int(50).unwrap()),
        }],
    };
    let expected = [
        ("sesk_freed", vec![xp(100), pearls]),
        ("eggs_lost", vec![xp(50)]),
        ("driven_off", vec![]),
    ];
    for (name, rewards) in expected {
        let ending = defs.ending(name).unwrap();
        let read = Reward::of(defs, &ending.effects).unwrap();
        assert_eq!(read, rewards, "{name}");
        let made: Vec<_> = read.iter().flat_map(Reward::effects).collect();
        assert_eq!(as_written(&made), as_written(&ending.effects), "{name}");
    }
}

/// New item... offers the numbers its type declares, as Fifth's items have a
/// Weight and a Cost (gp), and not those a game hides.
#[test]
fn fifth_new_item_offers_its_weight_and_cost() {
    let offers = temple().reward_offers();
    let items = offers
        .definitions
        .iter()
        .find(|d| d.definition_of == "item")
        .unwrap();
    let gear = items.new.iter().find(|n| n.entity_type == "gear").unwrap();
    let labels: Vec<(&str, &str)> = gear
        .fields
        .iter()
        .map(|f| (f.name.as_str(), f.label.as_str()))
        .collect();
    assert!(labels.contains(&("WEIGHT", "Weight")), "{labels:?}");
    assert!(labels.contains(&("COST", "Cost (gp)")), "{labels:?}");
    // What the game hides is not asked: gear's pieces of ammunition
    assert!(!labels.iter().any(|(n, _)| *n == "PIECES"), "{labels:?}");
    let cost = gear.fields.iter().find(|f| f.name == "COST").unwrap();
    assert_eq!(cost.default.as_deref(), Some("0"));
    // The nearest to an item first, as the likeliest: a potion, which extends
    // gear, is after gear, and nothing which extends item directly is after it
    let kinds: Vec<&str> = items.new.iter().map(|n| n.entity_type.as_str()).collect();
    let at = |k: &str| {
        kinds
            .iter()
            .position(|n| *n == k)
            .unwrap_or_else(|| panic!("{k} in {kinds:?}"))
    };
    assert!(at("gear") < at("potion"), "{kinds:?}");
    assert!(at("wondrous") < at("potion"), "{kinds:?}");
}

/// The game offers experience, gold and an item as rewards: gold and items
/// to a pack or the party's treasure, and a new treasure may be made. The
/// temple's first ending is said in words from what it gives.
#[test]
fn fifth_offers_experience_gold_and_items_as_rewards() {
    use charming_rpg_dsl::chosen::Reward;
    let game = temple();
    let offers = game.reward_offers();
    let labels: Vec<&str> = offers.offers.iter().map(|o| o.label.as_str()).collect();
    assert_eq!(labels, ["Experience", "An item", "Gold"]);
    let item = offers
        .offers
        .iter()
        .find(|o| o.name == "give_item")
        .unwrap();
    assert_eq!(item.params[0].kind, charming_rpg_engine::ParamKind::Entity);
    assert_eq!(item.params[0].entity_type.as_deref(), Some("holder"));
    let chosen = &item.params[1];
    assert_eq!(chosen.kind, charming_rpg_engine::ParamKind::Definition);
    assert!(chosen.options.as_ref().is_some_and(|o| o.len() > 100));
    // No monster's attack as a magic item to give (the SRD's +1 weapon is a
    // Simple or Martial one)
    let names = chosen.labels.as_ref().unwrap();
    assert!(names.iter().any(|n| n == "Longsword +1"), "{names:?}");
    assert!(!names.iter().any(|n| n == "Bite +1" || n == "Slam +2"));
    let holder = offers
        .to
        .iter()
        .find(|t| t.entity_type == "holder")
        .unwrap();
    assert!(holder.own.iter().any(|o| o.key == "treasure"));
    assert!(
        holder
            .new
            .iter()
            .any(|n| n.entity_type == "treasure" && n.label == "Treasure")
    );
    assert!(!holder.new.iter().any(|n| n.entity_type == "character"));
    // Creatures which fight in encounters are not holders to make for a
    // reward: no Monster, Half dragon or Mimic
    let kinds: Vec<&str> = holder.new.iter().map(|n| n.entity_type.as_str()).collect();
    assert_eq!(kinds.first(), Some(&"treasure"), "{kinds:?}");
    for monster in ["monster", "half_dragon", "mimic"] {
        assert!(!kinds.contains(&monster), "{monster} in {kinds:?}");
    }
    let character = offers
        .to
        .iter()
        .find(|t| t.entity_type == "character")
        .unwrap();
    assert!(character.seated);

    let defs = game.definition();
    let read = Reward::of(defs, &defs.ending("sesk_freed").unwrap().effects).unwrap();
    assert_eq!(
        game.reward_words(&read).unwrap(),
        "100 XP each, 50 gold pieces to the party's treasure"
    );
    assert!(game.reward_words(&[]).unwrap().is_empty());
    // An item with a number of it is a sentence, with its count first
    let items = |count: i64| {
        use charming_rpg_dsl::chosen::{Given, GivenTo, Named, Recipient};
        let count = charming_rpg_dsl::decimal::Decimal::from_int(count).unwrap();
        [Reward {
            procedure: "give_item".into(),
            to: Some(Recipient {
                param: "to".into(),
                whom: GivenTo::Entity("treasure".into()),
            }),
            values: vec![
                Named {
                    name: "item".into(),
                    value: Given::Definition("jade_fish".into()),
                },
                Named {
                    name: "count".into(),
                    value: Given::Number(count),
                },
            ],
        }]
    };
    assert_eq!(
        game.reward_words(&items(2)).unwrap(),
        "2 × A jade fish to the party's treasure"
    );
    assert_eq!(
        game.reward_words(&items(1)).unwrap(),
        "A jade fish to the party's treasure"
    );
}

/// Sharing out gold offers every one of the party, though one is on
/// another map (REVIEW_TEMPLE.md, 35).
#[test]
fn share_out_offers_the_party_out_of_sight() {
    let mut game = temple();
    let [wren, ilse, treasure] = ["wren", "ilse", "treasure"].map(|k| id(&game, k));
    let gold = BTreeMap::from([("amount".to_string(), Value::whole(80))]);
    accepted(game.run_command("give_gold", &[treasure], gold).unwrap());
    put(&mut game, ilse, "undercroft", 14, 4);
    let share = offer(&game, wren, "share_gold", "Share out 80 gp");
    let next = game
        .choosing(wren, "share_gold", &share, Answerer::Player)
        .unwrap()
        .next
        .unwrap();
    let offered: Vec<&str> = next.options.iter().map(|o| o.label.as_str()).collect();
    assert!(offered.contains(&"Ilse"), "{offered:?}");
    assert!(offered.contains(&"Wren"), "{offered:?}");
}

/// Putting an item in the party's treasure asks "Into", naming the
/// treasure, not "treasure" and "null" (REVIEW_TEMPLE.md, 35).
#[test]
fn putting_in_the_treasure_names_it() {
    let game = temple();
    let wren = id(&game, "wren");
    let stows = labels(&game, wren, "stow_treasure");
    let stow = offer(&game, wren, "stow_treasure", &stows[0]);
    let choosing = game
        .choosing(wren, "stow_treasure", &stow, Answerer::Player)
        .unwrap();
    match choosing.next {
        None => assert!(stow.contains_key("treasure"), "{stow:?}"),
        Some(next) => {
            assert_eq!(next.label, "Into");
            let offered: Vec<&str> = next.options.iter().map(|o| o.label.as_str()).collect();
            assert_eq!(offered, ["The party's treasure"]);
        }
    }
    assert!(stows[0].ends_with("in the party's treasure"), "{stows:?}");
}

/// An ending's Likely when offers a GM the scenario's own things and the
/// characters, not each character's skills, kit and items, and a creature's
/// hit points and being dead first, in the game's words.
#[test]
fn likely_when_offers_what_a_gm_means() {
    let game = temple();
    let offers = game.condition_offers();
    assert!(offers.who.len() < 30, "{}", offers.who.len());
    assert!(offers.who.iter().any(|w| w.key == "brannoc"));
    assert!(!offers.who.iter().any(|w| w.key == "brannoc_pack_6"));
    let brannoc = offers.who.iter().find(|w| w.key == "brannoc").unwrap();
    let first: Vec<&str> = brannoc
        .subject
        .attributes
        .iter()
        .take(3)
        .map(|a| a.label.as_str())
        .collect();
    assert!(first.contains(&"Hit points"), "{first:?}");
    // Not a side, which the token only reads to know who blocks whom
    assert_eq!(brannoc.subject.attributes[0].label, "Hit points");
    assert_eq!(brannoc.subject.statuses[0].label, "Dead");
    let all: Vec<&str> = brannoc
        .subject
        .attributes
        .iter()
        .map(|a| a.name.as_str())
        .collect();
    assert!(!all.contains(&"GRAPPLE_ESCAPE") && !all.contains(&"SEAR_DICE"));
}

/// Award experience starts from what the fight which ended was worth, and
/// shares it between those it is given to (the SRD says the GM awards XP, not
/// how a party divides it, so Fifth shares it evenly, as it shares gold).
#[test]
fn award_experience_starts_from_what_the_fight_was_worth() {
    let mut game = temple();
    let three = ["brannoc", "wren", "ilse"].map(|k| id(&game, k));
    let default = |game: &Game<MemoryStorage>| {
        game.commands()
            .into_iter()
            .find(|c| c.command == "award_xp")
            .unwrap()
            .params[0]
            .default
            .clone()
    };
    let xp = |game: &Game<MemoryStorage>, who| match game.attribute(who, "XP").unwrap() {
        Value::Number(n) => n.to_int().unwrap(),
        other => panic!("{other:?}"),
    };
    // None has ended: the GM gives the amount, as before
    assert_eq!(default(&game), None);
    accepted(
        game.start_prepared(
            "village_stirs",
            Some(three.to_vec()),
            Vec::new(),
            Default::default(),
        )
        .unwrap(),
    );
    accepted(game.set_encounter(false, None).unwrap());
    // Four marsh-kin and a lizard, as the scenario says: 450 XP
    assert_eq!(default(&game), Some(Value::whole(450)));
    assert_eq!(
        game.summary_as(charming_rpg_engine::Viewer::gm(None))
            .last_encounter
            .as_deref(),
        Some("The village stirs")
    );
    let was = three.map(|who| xp(&game, who));
    let mut chosen = three.to_vec();
    chosen.sort();
    // Given nothing, it gives the fight's worth, shared: 150 each
    accepted(
        game.run_command("award_xp", &chosen, BTreeMap::new())
            .unwrap(),
    );
    for (who, before) in three.iter().zip(was) {
        assert_eq!(xp(&game, *who) - before, 150);
    }
    // And among two, 225 each
    let two = &chosen[..2];
    let before = xp(&game, two[0]);
    accepted(game.run_command("award_xp", two, BTreeMap::new()).unwrap());
    assert_eq!(xp(&game, two[0]) - before, 225);
}
