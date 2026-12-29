//! What each player is told, and what is on a map they are not.

use super::*;

/// What happens on a map where none of a player's characters are is not in
/// their Log, and the GM's has it all. Ilse, gone down into the undercroft,
/// is no news to Wren in the fen, and is not "Something" there either; when
/// Wren goes down to her she is told. Turns are told as they are: Brannoc's,
/// beside Wren, and not Ilse's.
#[test]
fn what_happens_on_another_map_is_not_in_a_players_log() {
    let mut game = temple();
    let [wren, ilse] = ["wren", "ilse"].map(|k| id(&game, k));
    put(&mut game, ilse, "undercroft", 14, 4);
    accepted(take(&mut game, ilse, "dash", Inputs::new()));
    let everything = game.event_log();
    let seen = game.event_log_after_for(0, Viewer::player(Some(wren)));
    let gm = game.event_log_after_for(0, Viewer::gm(None));
    let dashed = |log: &[String]| log.iter().any(|l| l.contains("Ilse"));
    assert!(dashed(&everything) && dashed(&gm), "{everything:?}");
    assert!(!dashed(&seen), "{seen:?}");
    assert!(!seen.iter().any(|l| l.contains("Something")), "{seen:?}");
    // On the same map, it is hers to read from then on, not what came before
    // she was there (she was told as it happened, and she was not)
    put(&mut game, wren, "undercroft", 13, 4);
    let together = game.event_log_after_for(0, Viewer::player(Some(wren)));
    assert!(!dashed(&together), "{together:?}");
    pass_time(&mut game);
    accepted(take(&mut game, ilse, "dash", Inputs::new()));
    let together = game.event_log_after_for(0, Viewer::player(Some(wren)));
    assert!(dashed(&together), "{together:?}");
    // Back in the fen, with Brannoc, whose turns she is told and not Ilse's
    put(&mut game, wren, "fen", 20, 28);
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 21, 28);
    accepted(
        game.set_encounter(true, Some(vec![ilse, brannoc, wren]))
            .unwrap(),
    );
    for _ in 0..3 {
        let up = game.turn_of();
        accepted(
            game.end_turn(up.first().copied(), Answerer::Player)
                .unwrap(),
        );
    }
    let wren_sees = game.event_log_after_for(0, Viewer::player(Some(wren)));
    assert!(
        wren_sees.iter().any(|l| l == "Brannoc's turn."),
        "{wren_sees:?}"
    );
    assert!(
        !wren_sees.iter().any(|l| l == "Ilse's turn."),
        "{wren_sees:?}"
    );
    assert!(
        !wren_sees.iter().any(|l| l.contains("Something")),
        "{wren_sees:?}"
    );
    let ilse_sees = game.event_log_after_for(0, Viewer::player(Some(ilse)));
    assert!(
        ilse_sees.iter().any(|l| l == "Ilse's turn."),
        "{ilse_sees:?}"
    );
    assert!(
        !ilse_sees.iter().any(|l| l == "Brannoc's turn."),
        "{ilse_sees:?}"
    );
    let gm = game.event_log_after_for(0, Viewer::gm(None));
    assert!(gm.iter().any(|l| l == "Ilse's turn."), "{gm:?}");
}

/// A player's Log keeps what they were told, by where they were as it
/// happened, not where they are now: Wren in the fen, Ilse in the undercroft,
/// and Ilse dashes three times, the first while Wren is in the fen, the second
/// with her down in the undercroft, the third once she is back in the fen.
/// Wren reads the second alone, in the live stream and in a page of the Log
/// built again, and Ilse reads all three, and the GM.
#[test]
fn a_players_log_keeps_what_they_were_told_when_they_move_between_maps() {
    let mut game = temple();
    let [wren, ilse] = ["wren", "ilse"].map(|k| id(&game, k));
    put(&mut game, wren, "fen", 20, 28);
    put(&mut game, ilse, "undercroft", 14, 4);
    let dashes = |game: &Game<MemoryStorage>, who: Viewer| {
        let (lines, _) = game.event_log_page_for(0, who, 1000, false);
        let after = game.event_log_after_for(0, who);
        assert_eq!(lines, after, "a page and the stream agree");
        // Her dashes, not the GM's placing her, which is told too
        after
            .iter()
            .filter(|l| l.contains("Ilse") && !l.starts_with("The GM placed"))
            .count()
    };
    accepted(take(&mut game, ilse, "dash", Inputs::new()));
    // Told, as it happened, of the one she was beside
    put(&mut game, wren, "undercroft", 13, 4);
    pass_time(&mut game);
    accepted(take(&mut game, ilse, "dash", Inputs::new()));
    let told = dashes(&game, Viewer::player(Some(wren)));
    put(&mut game, wren, "fen", 20, 28);
    pass_time(&mut game);
    accepted(take(&mut game, ilse, "dash", Inputs::new()));
    assert!(told > 0);
    assert_eq!(dashes(&game, Viewer::player(Some(wren))), told);
    // She is in the fen now, where she read the second of the undercroft
    let (ilse_told, gm_told) = (
        dashes(&game, Viewer::player(Some(ilse))),
        dashes(&game, Viewer::gm(None)),
    );
    assert_eq!(ilse_told, gm_told, "Ilse was on every one");
    assert_eq!(ilse_told, told * 3, "{told} for each");
}

/// A seat the GM adds after Ilse dashed in the undercroft is no one an entry
/// told then, so it reads nothing of the undercroft from before they came,
/// in the fen, and still nothing once their character goes there: what a line
/// told is fixed as it was written. What Ilse does there after they came, they
/// read.
#[test]
fn a_seat_which_joins_later_does_not_read_a_line_of_another_map() {
    let mut game = temple();
    let ilse = id(&game, "ilse");
    put(&mut game, ilse, "undercroft", 14, 4);
    accepted(take(&mut game, ilse, "dash", Inputs::new()));
    let made = Edit::NewSeat {
        name: "Pip".into(),
        key: None,
    };
    accepted(game.edit(made, None).unwrap());
    let pip = *game.all_seats().last().unwrap();
    put(&mut game, pip, "fen", 20, 28);
    let seen = game.event_log_after_for(0, Viewer::player(Some(pip)));
    assert!(!seen.iter().any(|l| l.contains("Ilse")), "{seen:?}");
    // The GM and Ilse read it, and the newcomer reads from the undercroft
    // what it later does there
    let gm = game.event_log_after_for(0, Viewer::gm(None));
    assert!(gm.iter().any(|l| l.contains("Ilse")), "{gm:?}");
    put(&mut game, pip, "undercroft", 13, 4);
    let seen = game.event_log_after_for(0, Viewer::player(Some(pip)));
    assert!(
        !seen.iter().any(|l| l.contains("Ilse")),
        "{seen:?} (fixed as it was written)"
    );
    set_level(&mut game, ilse, "ACTIONS", 1);
    accepted(take(&mut game, ilse, "dash", Inputs::new()));
    let seen = game.event_log_after_for(0, Viewer::player(Some(pip)));
    assert!(seen.iter().any(|l| l.contains("Ilse")), "{seen:?}");
}

/// The village's marsh-kin are neutral, so a target list puts the priest's
/// people first and the villagers after them, though both can be chosen
/// (REVIEW_TEMPLE.md, 37).
#[test]
fn foes_come_before_the_village_in_a_list_of_targets() {
    let mut game = temple();
    let ilse = id(&game, "ilse");
    stand(&mut game, ilse, 21, 27);
    let cultist = id(&game, "cultist_1");
    put(&mut game, cultist, "fen", 18, 25);
    let bolts = labels(&game, ilse, "fire_bolt");
    let at = |name: &str| bolts.iter().position(|l| l.contains(name));
    let (first, hssik) = (at("Cultist"), at("Hssik"));
    assert!(first.is_some() && hssik.is_some(), "{bolts:?}");
    assert!(first < hssik, "{bolts:?}");
    // And the page says which is no foe (REVIEW_TEMPLE.md, 37).
    let noted: Vec<(String, Option<String>)> = game
        .actions_for(ilse)
        .into_iter()
        .filter(|o| o.action == "fire_bolt")
        .map(|o| (o.label, o.note))
        .collect();
    let note = |name: &str| {
        noted
            .iter()
            .find(|(l, _)| l.contains(name))
            .and_then(|(_, n)| n.clone())
    };
    assert_eq!(note("Cultist"), None, "{noted:?}");
    assert_eq!(note("Hssik").as_deref(), Some("Neutral"), "{noted:?}");
}

/// The Log says what an ending gives besides experience, the gold for the
/// party's treasure, and what the GM's commands give, an item and gold, each
/// once and no more: the same procedure serves the ending and the command.
#[test]
fn the_log_says_the_gold_an_ending_gives_and_an_item_given() {
    let once = |game: &Game<MemoryStorage>, line: &str| {
        let log = game.event_log();
        let n = log.iter().filter(|l| l.as_str() == line).count();
        assert_eq!(n, 1, "{line:?} in {log:?}");
    };
    let mut game = temple();
    let wren = id(&game, "wren");
    let potion = BTreeMap::from([
        (
            "item".to_string(),
            Value::block(
                charming_rpg_dsl::model::BlockKind::Definition,
                "potion_of_healing",
            ),
        ),
        ("count".to_string(), Value::whole(2)),
    ]);
    accepted(game.run_command("give_item", &[wren], potion).unwrap());
    once(&game, "Wren has 2 of Potion of Healing.");
    let gold = BTreeMap::from([("amount".to_string(), Value::whole(7))]);
    accepted(game.run_command("give_gold", &[wren], gold).unwrap());
    once(&game, "Wren gets 7 gp.");
    // The ending's gold, from the same procedure
    let mut game = temple();
    accepted(game.end_scenario(Some("sesk_freed")).unwrap());
    once(&game, "The party's treasure gets 50 gp.");
}

/// Where a thing is held is said in words, not by the game's keys: a character's
/// spellcasting ability is in its "origin spellcasting" (its slot's label), and Look shows that.
#[test]
fn what_a_slot_holds_is_placed_in_words() {
    let game = temple();
    let casting = game
        .world()
        .entities
        .iter()
        .find(|e| e.location.as_ref().and_then(|l| l.holder()) == Some("origin_casting"))
        .expect("a character's spellcasting ability is held in a slot")
        .id;
    let said = game.whereabouts(casting);
    assert!(said.ends_with("'s origin spellcasting"), "{said}");
    assert!(!said.contains('_'), "{said}");
}

/// The fight's Initiative is explained as other rolls are: each roll's dice
/// and what it was for in the Event Log, before the order. A character who is
/// Hidden has Advantage on it, as the SRD's Invisible gives (SRD 5.2.1,
/// Hide and Invisible: "If you're Invisible when you roll Initiative, you
/// have Advantage on the roll"), and the Log says so.
#[test]
fn initiative_is_explained_and_a_hidden_character_rolls_it_with_advantage() {
    let mut game = temple();
    let hssik = id(&game, "marsh_kin_1");
    let brannoc = id(&game, "brannoc");
    let wren = id(&game, "wren");
    stand(&mut game, brannoc, 21, 28);
    start(&mut game, wren, "hidden");
    accepted(
        game.set_encounter(true, Some(vec![brannoc, hssik, wren]))
            .unwrap(),
    );
    let log = game.event_log();
    let at = |what: &str| {
        log.iter()
            .position(|l| l.contains(what))
            .unwrap_or_else(|| panic!("{what}: {log:?}"))
    };
    // The fight beginning, then each roll with its dice, then the order
    assert!(
        at("The encounter begins.") < at("Hssik rolls 1d20 for initiative: "),
        "{log:?}"
    );
    assert!(
        at("Wren rolls with advantage for initiative: ") < at("Initiative: "),
        "{log:?}"
    );
    // Not Hidden, she has none: the Advantage is the status's
    let mut plain = temple();
    let wren = id(&plain, "wren");
    let brannoc = id(&plain, "brannoc");
    stand(&mut plain, brannoc, 21, 28);
    accepted(
        plain
            .set_encounter(true, Some(vec![brannoc, wren]))
            .unwrap(),
    );
    let log = plain.event_log();
    assert!(
        log.iter()
            .any(|l| l.starts_with("Wren rolls 1d20 for initiative: ")),
        "{log:?}"
    );
    // What her own sheet adds, her Dexterity, is not named for her
    let hidden = game.event_log();
    assert!(!hidden.iter().any(|l| l.contains("(Wren)")), "{hidden:?}");
    // The Hidden status is not used up by it: it still goes with an attack
    assert!(has(&game, wren, "hidden"));
}

/// A creature a player cannot see, at the start of a sentence which goes on,
/// is "Something unseen", and what it owns "An unseen creature's", as the
/// turn says it.
#[test]
fn what_a_player_cannot_see_is_something_unseen_in_their_log() {
    let game = temple();
    let wren = id(&game, "wren");
    let hssik = id(&game, "ovin");
    let seen = Viewer::player(Some(wren));
    assert!(
        !game.can_see(hssik, seen),
        "Ovin is in the temple, Wren in the fen"
    );
    let message = vec![
        charming_rpg_engine::timeline::Segment::Entity(hssik),
        charming_rpg_engine::timeline::Segment::Text(" yields, and is out of the fight.".into()),
    ];
    assert_eq!(
        game.render_for(&message, seen),
        "Something unseen yields, and is out of the fight."
    );
    assert_eq!(
        game.render_for(&message, Viewer::gm(None)),
        "Ovin Sallow yields, and is out of the fight."
    );
}

/// A list of creatures in a message names each as that creature's, so one a
/// player cannot see is "Something" in their Log (see What a player reads in
/// Charming's docs/engine/visibility.md): a monster's Bless on an ally in the
/// fog (a player's spell is in fifth_play's spellcasting.rs).
#[test]
fn a_list_of_creatures_keeps_from_a_player_the_names_they_cannot_see() {
    let mut game = temple();
    let [tamsin, brannoc, wren] = ["tamsin", "brannoc", "wren"].map(|k| id(&game, k));
    let temple_map = id(&game, "temple");
    let mut acolyte_at = |key: &str, name: &str, x: i64, y: i64| {
        let made = Edit::Create {
            description: None,
            key: Some(key.into()),
            name: name.into(),
            entity_type: None,
            definition: Some("priest_acolyte".into()),
            location: Some(temple_map),
            holder: None,
            values: Default::default(),
        };
        game.edit(made, None).unwrap();
        let it = id(&game, key);
        put(&mut game, it, "temple", x, y);
        it
    };
    let priest = acolyte_at("priest", "Vell", 7, 8);
    let lurker = acolyte_at("lurker", "Murk", 4, 7);
    for (who, x) in [(tamsin, 6), (wren, 7), (brannoc, 8)] {
        put(&mut game, who, "temple", x, 10);
    }
    let seen = Viewer::player(Some(wren));
    assert!(game.can_see(priest, seen));
    assert!(!game.can_see(lurker, seen));

    let these = |all: &[EntityId]| {
        Input::of(&Value::List(
            all.iter().copied().map(Value::Entity).collect(),
        ))
    };
    let mut bless = offer(
        &game,
        priest,
        "priest_acolyte_divine_aid_bless",
        "Cast Bless",
    );
    bless.insert("who".into(), these(&[lurker, priest]));
    accepted(take(
        &mut game,
        priest,
        "priest_acolyte_divine_aid_bless",
        bless,
    ));

    let log = game.event_log_after_for(0, seen);
    let line = "Vell blesses Vell, Something.";
    assert!(log.iter().any(|l| l == line), "{log:?}");
    // Who sees everyone reads what was said before
    let all = game.event_log();
    let line = "Vell blesses Vell, Murk.";
    assert!(all.iter().any(|l| l == line), "{all:?}");
}
