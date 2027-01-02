//! Attacks, weapons, armour and the plain actions of a fight.

use super::*;

/// SRD 5.2.1's grapple: an Unarmed Strike the target saves against, with
/// the better of Strength and Dexterity. The grappler can let go, and a
/// grapple ends once they are apart.
#[test]
fn a_grapple_is_an_unarmed_strike_saved_against() {
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, brannoc, 6, 3);
        // Brannoc's shield and sword leave no hand free
        let given = unarmed(&game, brannoc, "Goblin", "Grapple");
        let refused = take(&mut game, brannoc, "unarmed_strike", given);
        assert!(matches!(refused, Outcome::Rejected { .. }), "{refused:?}");
        let shield = id(&game, "brannoc_shield");
        game.edit(Edit::Remove { entity: shield }, None).unwrap();
        let given = unarmed(&game, brannoc, "Goblin", "Grapple");
        accepted(take(&mut game, brannoc, "unarmed_strike", given));
        if !has(&game, goblin, "grappled") {
            continue;
        }
        assert_eq!(number(&game, goblin, "SPEED"), 0);
        // Apart, the grapple slips as the round passes
        stand(&mut game, brannoc, 12, 8);
        game.advance_time(1).unwrap();
        assert!(!has(&game, goblin, "grappled"));
        return;
    }
    panic!("no goblin was ever caught");
}

/// "One Grapple per Hand" (SRD 5.2.1): Brannoc, his sword in one hand and a
/// goblin in the other, has none for a second goblin until he lets go.
#[test]
fn each_grapple_takes_a_hand() {
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let (brannoc, first) = (id(&game, "brannoc"), id(&game, "goblin_1"));
        let second = id(&game, "goblin_2");
        stand(&mut game, brannoc, 6, 3);
        stand(&mut game, second, 6, 4);
        let shield = id(&game, "brannoc_shield");
        accepted(game.edit(Edit::Remove { entity: shield }, None).unwrap());
        let grab = |game: &mut Game<MemoryStorage>, who: EntityId| {
            let mut given = unarmed(game, brannoc, "Goblin", "Grapple");
            given.insert("target".to_string(), Input::Entity(who));
            take(game, brannoc, "unarmed_strike", given)
        };
        accepted(grab(&mut game, first));
        if !has(&game, first, "grappled") {
            continue;
        }
        set_level(&mut game, brannoc, "ACTIONS", 1);
        let refused = grab(&mut game, second);
        assert!(matches!(refused, Outcome::Rejected { .. }), "{refused:?}");
        let release = offer(&game, brannoc, "release", "Let go");
        accepted(take(&mut game, brannoc, "release", release));
        accepted(grab(&mut game, second));
        return;
    }
    panic!("no goblin was ever caught");
}

/// "The condition also ends if ... the distance between the Grappled target and
/// the grappler exceeds the grapple's range" (SRD 5.2.1): a goblin Brannoc
/// holds is free as Wren shoves it away from him, without waiting for the
/// round.
#[test]
fn a_captive_shoved_away_is_free_at_once() {
    for seed in 1..=60 {
        let mut game = crypt(seed);
        let (brannoc, wren) = (id(&game, "brannoc"), id(&game, "wren"));
        let goblin = id(&game, "goblin_1");
        stand(&mut game, goblin, 7, 4);
        stand(&mut game, brannoc, 6, 4);
        stand(&mut game, wren, 6, 3);
        let hold = Edit::StartStatus {
            until: None,
            entity: goblin,
            status: "grappled".into(),
            lasts: None,
            source: Some(brannoc),
            anyway: false,
        };
        accepted(game.edit(hold, None).unwrap());
        let mut given = unarmed(&game, wren, "Goblin", "Shove away");
        given.insert("target".to_string(), Input::Entity(goblin));
        let before = game.world().position(goblin);
        accepted(take(&mut game, wren, "unarmed_strike", given));
        if game.world().position(goblin) == before {
            assert!(has(&game, goblin, "grappled"), "seed {seed}");
            continue;
        }
        assert!(!has(&game, goblin, "grappled"), "seed {seed}");
        return;
    }
    panic!("no goblin was ever shoved");
}

/// Grappler (SRD 5.2.1): a punch which grapples on a hit, and advantage on
/// attacks against a creature grappled.
#[test]
fn a_grappler_punches_and_grabs_and_attacks_with_advantage() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, brannoc, 6, 3);
        let shield = id(&game, "brannoc_shield");
        game.edit(Edit::Remove { entity: shield }, None).unwrap();
        // Not without the feat
        let given = unarmed(&game, brannoc, "Goblin", "Punch and grab");
        let refused = take(&mut game, brannoc, "unarmed_strike", given);
        assert!(matches!(refused, Outcome::Rejected { .. }), "{refused:?}");
        let feat = BTreeMap::from([("feat".to_string(), Value::String("Grappler".into()))]);
        accepted(game.run_command("take_feat", &[brannoc], feat).unwrap());
        let given = unarmed(&game, brannoc, "Goblin", "Punch and grab");
        accepted(take(&mut game, brannoc, "unarmed_strike", given));
        if !has(&game, goblin, "grappled") {
            continue; // a miss, or the goblin slipped free
        }
        game.advance_time(1).unwrap();
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        accepted(take(&mut game, brannoc, "attack", given));
        let advantage: Vec<bool> = game
            .timeline()
            .unwrap()
            .iter()
            .filter_map(|e| match &e.kind {
                EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "attack") => {
                    Some(record.flags.get("advantage").copied().unwrap_or(0) > 0)
                }
                _ => None,
            })
            .collect();
        // The punch had none; the attack on the grappled goblin has it
        assert_eq!(advantage, [false, true]);
        return;
    }
    panic!("no goblin was ever caught");
}

/// Hide is a DC 15 Stealth check, and its total is what a search must reach.
#[test]
fn hiding_is_against_15_and_a_search_finds_by_the_total() {
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        let given = offer(&game, wren, "hide", "Hide");
        accepted(take(&mut game, wren, "hide", given));
        if !has(&game, wren, "hidden") {
            continue;
        }
        assert!(number(&game, wren, "HIDE_DC") >= 15);
        return;
    }
    panic!("Wren never hid");
}

/// Cunning Action's Hide is the Hide action as a bonus action (SRD 5.2.1):
/// DC 15 whatever the foes' Perception, and its total is what a search must reach.
#[test]
fn cunning_action_hide_is_against_15_and_sets_the_dc_to_find() {
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let wren = id(&game, "wren");
        let given = offer(&game, wren, "cunning_hide", "Hide (Cunning Action)");
        accepted(take(&mut game, wren, "cunning_hide", given));
        if !has(&game, wren, "hidden") {
            continue;
        }
        assert!(number(&game, wren, "HIDE_DC") >= 15);
        return;
    }
    panic!("Wren never hid");
}

/// "On a successful check, you have the Invisible condition while hidden" (SRD
/// 5.2.1, Hide): an attack on a hidden creature has Disadvantage, and leaves it
/// hidden. Its own has Advantage, and gives it away. A foe with Blindsight sees
/// it, so there is neither, though its attack still gives it away.
#[test]
fn a_hidden_creature_is_invisible_until_it_attacks() {
    for blindsight in [false, true] {
        let mut game = crypt(1);
        let (wren, goblin) = (id(&game, "wren"), id(&game, "goblin_1"));
        stand(&mut game, wren, 6, 3);
        if blindsight {
            set_level(&mut game, goblin, "BLINDSIGHT_BASE", 60);
        }
        start(&mut game, wren, "hidden");
        let flags = |game: &Game<MemoryStorage>| {
            let roll = last_roll(game, "attack");
            let count = |flag: &str| roll.flags.get(flag).copied().unwrap_or(0);
            (count("advantage"), count("disadvantage"))
        };
        let strike = |game: &mut Game<MemoryStorage>, who: EntityId, target: EntityId| {
            let given = game
                .actions_for(who)
                .into_iter()
                .find(|o| {
                    o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(target))
                })
                .unwrap()
                .inputs;
            let mut outcome = game
                .submit_as(Some(who), "attack", &given, Answerer::Gm)
                .unwrap();
            while matches!(outcome, Outcome::Waiting { .. }) {
                outcome = game.answer(false, Answerer::Gm).unwrap();
            }
            accepted(outcome);
        };
        let gains = u32::from(!blindsight);
        strike(&mut game, goblin, wren);
        assert_eq!(flags(&game), (0, gains), "blindsight {blindsight}");
        assert!(has(&game, wren, "hidden"), "blindsight {blindsight}");
        strike(&mut game, wren, goblin);
        assert_eq!(flags(&game), (gains, 0), "blindsight {blindsight}");
        assert!(!has(&game, wren, "hidden"), "blindsight {blindsight}");
    }
}

/// "Choose one of your skill or tool proficiencies and one ally ... That ally
/// has Advantage on the next ability check they make with the chosen skill or
/// tool" (SRD 5.2.1, Help): Wren offers what she is proficient with and no
/// more, and a check of another skill neither gains by her help nor uses it.
#[test]
fn help_is_with_a_proficiency_of_the_helpers() {
    let mut game = crypt(1);
    let (wren, ilse) = (id(&game, "wren"), id(&game, "ilse"));
    stand(&mut game, wren, 3, 5);
    stand(&mut game, ilse, 3, 6);
    let mut help = offer(&game, wren, "help", "Help Ilse");
    let asked = game
        .choosing(wren, "help", &help, Answerer::Player)
        .unwrap()
        .next
        .unwrap();
    let offered: Vec<_> = asked.options.iter().map(|o| o.label.as_str()).collect();
    assert!(offered.contains(&"Stealth"), "{offered:?}");
    assert!(offered.contains(&"Thieves' tools"), "{offered:?}");
    assert!(!offered.contains(&"Arcana"), "{offered:?}");
    let stealth = Input::of(&Value::String("Stealth".into()));
    help.insert("proficiency".to_string(), stealth);
    accepted(take(&mut game, wren, "help", help));
    for (skill, advantage) in [("Medicine", 0), ("Stealth", 1), ("Stealth", 0)] {
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String(skill.into())),
            ("dc".to_string(), Value::whole(-10)),
        ]);
        accepted(ask_and_answer(&mut game, "check", ilse, args));
        let roll = last_roll(&game, "check");
        let got = roll.flags.get("advantage").copied().unwrap_or(0);
        assert_eq!(got, advantage, "{skill}");
    }
}

/// "giving Advantage to the next attack roll by one of your allies against
/// that enemy" (SRD 5.2.1, Help): Wren's own attack on the goblin she distracts
/// has none, and leaves it for Brannoc's.
#[test]
fn a_distracted_foe_gives_the_helpers_allies_advantage() {
    let mut game = crypt(1);
    let (wren, brannoc) = (id(&game, "wren"), id(&game, "brannoc"));
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 7, 4);
    stand(&mut game, wren, 6, 4);
    stand(&mut game, brannoc, 6, 5);
    set_level(&mut game, goblin, "HP_MAX", 200);
    set_level(&mut game, goblin, "HP", 200);
    let mut help = offer(&game, wren, "help_attack", "Distract");
    help.insert("foe".to_string(), Input::Entity(goblin));
    accepted(take(&mut game, wren, "help_attack", help));
    for (who, advantage) in [(wren, 0), (brannoc, 1), (brannoc, 0)] {
        set_level(&mut game, who, "ACTIONS", 1);
        let given = game
            .actions_for(who)
            .into_iter()
            .find(|o| {
                o.action == "attack" && o.inputs.get("target") == Some(&Input::Entity(goblin))
            })
            .unwrap()
            .inputs;
        let mut outcome = game
            .submit_as(Some(who), "attack", &given, Answerer::Gm)
            .unwrap();
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Gm).unwrap();
        }
        accepted(outcome);
        let roll = last_roll(&game, "attack");
        let got = roll.flags.get("advantage").copied().unwrap_or(0);
        assert_eq!(got, advantage, "{}", game.name(who));
    }
}

/// Stunned, in SRD 5.2.1, can still move.
#[test]
fn a_stunned_creature_can_move() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    start(&mut game, wren, "stunned");
    assert_eq!(number(&game, wren, "SPEED"), 30);
    start(&mut game, wren, "paralyzed");
    assert_eq!(number(&game, wren, "SPEED"), 0);
}

/// Weapon Mastery (SRD 5.2.1): Brannoc has mastered the longsword, whose
/// mastery is Sap, so a hit leaves the goblin with disadvantage on its next
/// attack; Wren has not, so her hit with one does not.
#[test]
fn a_mastered_weapon_saps_on_a_hit() {
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        accepted(take(&mut game, brannoc, "attack", given));
        let hit = game.timeline().unwrap().iter().any(|e| {
            matches!(&e.kind, EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "damage"))
        });
        // A hit which kills leaves no mark
        if !hit || number(&game, goblin, "HP") <= 0 {
            continue;
        }
        assert!(has(&game, goblin, "sapped"));
        return;
    }
    panic!("Brannoc never hit");
}

/// The Log says what gave a roll its disadvantage, as it names what adds to
/// one, and the Timeline names the status as it is used up, not "on ERROR".
#[test]
fn a_sapped_creatures_attack_says_why_it_has_disadvantage() {
    let mut game = crypt(1);
    let (wren, goblin, brannoc) = (
        id(&game, "wren"),
        id(&game, "goblin_1"),
        id(&game, "brannoc"),
    );
    stand(&mut game, wren, 5, 3);
    stand(&mut game, goblin, 5, 4);
    let edit = Edit::StartStatus {
        until: None,
        entity: goblin,
        status: "sapped".into(),
        lasts: None,
        anyway: false,
        source: Some(brannoc),
    };
    accepted(game.edit(edit, None).unwrap());
    let given = offer(&game, goblin, "attack", "Attack Wren");
    let outcome = game
        .submit_as(Some(goblin), "attack", &given, Answerer::Gm)
        .unwrap();
    assert!(!matches!(outcome, Outcome::Halted { .. }), "{outcome:?}");
    let log = game.event_log();
    let line = log
        .iter()
        .find(|l| l.contains("rolls with disadvantage"))
        .unwrap_or_else(|| panic!("{log:?}"));
    assert!(line.contains(", disadvantage (Sapped)"), "{line}");
    assert!(!has(&game, goblin, "sapped"));
    let explained = format!("{:?}", game.timeline().unwrap());
    assert!(!explained.contains("on ERROR"), "{explained}");
}

/// A hit which kills leaves no Sapped on the dead.
#[test]
fn a_mastered_weapon_does_not_sap_what_it_kills() {
    for seed in 1..=20 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let goblin = id(&game, "goblin_1");
        stand(&mut game, brannoc, 6, 3);
        set_level(&mut game, goblin, "HP", 1);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        accepted(take(&mut game, brannoc, "attack", given));
        if number(&game, goblin, "HP") > 0 {
            continue;
        }
        assert!(!has(&game, goblin, "sapped"));
        return;
    }
    panic!("Brannoc never hit");
}

/// A versatile weapon held in both hands rolls its bigger die, and with
/// Great Weapon Fighting (SRD 5.2.1), its dice count a 1 or 2 as 3, by
/// Fifth's declared dice whose low faces show 3.
#[test]
fn a_versatile_sword_in_two_hands_and_great_weapon_fighting() {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        let shield = id(&game, "brannoc_shield");
        game.edit(Edit::Remove { entity: shield }, None).unwrap();
        stand(&mut game, brannoc, 6, 3);
        let attack = |game: &mut Game<MemoryStorage>| {
            let given = offer(game, brannoc, "attack", "Attack Goblin");
            let given = Inputs::from([("target".to_string(), given["target"].clone())]);
            accepted(take(game, brannoc, "attack", given));
        };
        attack(&mut game);
        let rolled = damage_dice(&game);
        if rolled.is_empty() {
            continue; // a miss
        }
        // The +1 longsword, versatile, in both hands: a d10, or two on a
        // critical hit
        assert!(rolled.iter().all(|d| d.ends_with("d10")), "{rolled:?}");

        // Defense swapped for Great Weapon Fighting
        let style = id(&game, "brannoc_style");
        game.edit(Edit::Remove { entity: style }, None).unwrap();
        let gwf = Edit::Create {
            description: None,
            key: None,
            name: "Great Weapon Fighting".into(),
            entity_type: None,
            definition: Some("great_weapon_fighting".into()),
            location: None,
            holder: None,
            values: BTreeMap::new(),
        };
        game.edit(gwf, None).unwrap();
        let made = game
            .world()
            .entities
            .iter()
            .rev()
            .find(|e| e.definition.as_deref() == Some("great_weapon_fighting"))
            .unwrap()
            .id;
        let into = Edit::Move {
            entity: made,
            to: brannoc,
            holder: Some("style".into()),
        };
        game.edit(into, None).unwrap();
        game.advance_time(1).unwrap();
        let before = damage_dice(&game).len();
        let goblin = id(&game, "goblin_1");
        for _ in 0..10 {
            // Whole again, so there is something to hit
            let whole = Edit::Set {
                entity: goblin,
                attribute: "HP".into(),
                value: Value::whole(10),
            };
            game.edit(whole, None).unwrap();
            attack(&mut game);
            game.advance_time(1).unwrap();
            if damage_dice(&game).len() > before {
                break;
            }
        }
        let after = damage_dice(&game);
        assert!(after.len() > before, "never hit again");
        assert!(after[before].ends_with("d[gwf_d10]"), "{after:?}");
        return;
    }
    panic!("Brannoc never hit");
}

/// Magic armour from magic_armour.csv, one row for each armour and bonus:
/// Brannoc's chain mail swapped for chain mail +2 raises his AC by 2, and
/// a magic item the GM applies is carried with what it does.
#[test]
fn chain_mail_plus_two_adds_two_to_ac() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let before = number(&game, brannoc, "AC");
    let mail = id(&game, "brannoc_mail");
    game.edit(Edit::Remove { entity: mail }, None).unwrap();
    let give = |game: &mut Game<MemoryStorage>, definition: &str, holder: &str| {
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
            holder: Some(holder.into()),
        };
        game.edit(into, None).unwrap();
        it
    };
    give(&mut game, "chain_mail_plus_2", "armour");
    assert_eq!(number(&game, brannoc, "AC"), before + 2);
    let bag = give(&mut game, "bag_of_holding", "pack");
    match game.attribute(bag, "RARITY").unwrap() {
        Value::String(r) => assert_eq!(r, "uncommon"),
        other => panic!("{other:?}"),
    }
}

/// Heavy armour takes no Dexterity modifier, a low one included: SRD 5.2.1,
/// Armor, "your AC is 16 in Chain Mail". Medium armour still takes a negative
/// one ("Dex modifier (max 2)").
#[test]
fn heavy_armour_takes_no_low_dexterity() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let before = number(&game, brannoc, "AC");
    let dex = number(&game, brannoc, "DEX");
    let base = number(&game, brannoc, "DEX_BASE");
    let clumsy = Edit::Set {
        entity: brannoc,
        attribute: "DEX_BASE".into(),
        value: Value::whole(base - (dex - 8)),
    };
    game.edit(clumsy, None).unwrap();
    assert_eq!(number(&game, brannoc, "DEX"), 8);
    assert_eq!(number(&game, brannoc, "AC"), before);
}

/// Armour's Stealth disadvantage (SRD 5.2.1, Armor Training: "Disadvantage
/// on Dexterity (Stealth) checks"): a Stealth check in chain mail has it,
/// and one without the armour, or another skill's in it, has not.
#[test]
fn armour_with_stealth_disadvantage_gives_it_on_stealth_checks() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let check = |game: &mut Game<MemoryStorage>, skill: &str| {
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String(skill.into())),
            ("dc".to_string(), Value::whole(1)),
        ]);
        accepted(ask_and_answer(game, "check", brannoc, args));
        last_roll(game, "check")
            .flags
            .get("disadvantage")
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(check(&mut game, "Stealth"), 1);
    assert_eq!(check(&mut game, "Athletics"), 0);
    let mail = id(&game, "brannoc_mail");
    game.edit(Edit::Remove { entity: mail }, None).unwrap();
    assert_eq!(check(&mut game, "Stealth"), 0);
}

/// Ready (SRD 5.2.1: "You take the Ready action to wait for a particular
/// circumstance before you act ... 'If the zombie steps next to me, I move
/// away.'"): Fifth has circumstances to wait for, so a fighter, a rogue, a
/// wizard and a cleric are each offered them, not "nothing to hold an action
/// for", and a fighter holds an attack for a foe coming within 5 feet.
#[test]
fn ready_offers_what_a_creature_may_wait_for_and_holds_an_attack() {
    let mut game = crypt(1);
    for who in ["brannoc", "wren", "ilse", "tamsin"] {
        let waits: Vec<String> = game
            .ready_for(id(&game, who))
            .into_iter()
            .map(|r| r.label)
            .collect();
        assert_eq!(
            waits,
            [
                "When a foe comes within 5 feet of me",
                "When a foe moves within 30 feet of me",
                "When a friend is hurt",
                "When a foe is hurt"
            ],
            "{who}"
        );
    }
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_2"));
    // Held with every input, so the foe is one to hit now
    stand(&mut game, brannoc, 4, 3);
    stand(&mut game, goblin, 5, 3);
    accepted(game.set_encounter(true, None).unwrap());
    for _ in 0..30 {
        if game.turn_of().contains(&brannoc) {
            break;
        }
        if game.prompt().is_some() {
            game.answer(false, Answerer::Gm).unwrap();
        } else if game.time_request().is_some() {
            game.approve_time().unwrap();
        } else {
            game.end_turn(None, Answerer::Gm).unwrap();
        }
    }
    assert!(game.turn_of().contains(&brannoc), "never Brannoc's turn");
    let at = Inputs::from([("target".to_string(), Input::Entity(goblin))]);
    let outcome = game
        .ready_action(
            Some(brannoc),
            Answerer::Player,
            "attack",
            &at,
            "foe_comes_near",
        )
        .unwrap();
    if matches!(outcome, Outcome::Waiting { .. }) {
        accepted(game.answer(false, Answerer::Player).unwrap());
    } else {
        accepted(outcome);
    }
    let held = game.held();
    assert_eq!(held.len(), 1, "{held:?}");
    assert_eq!(held[0].waits_for, "When a foe comes within 5 feet of me");
    assert!(held[0].label.starts_with("Attack"), "{}", held[0].label);
}

/// Wren in the crypt, her turn, beside a goblin which will not fall.
fn wren_and_a_goblin() -> (Game<MemoryStorage>, EntityId) {
    let mut game = crypt(1);
    let (wren, goblin) = (id(&game, "wren"), id(&game, "goblin_1"));
    stand(&mut game, wren, 6, 4);
    stand(&mut game, goblin, 7, 4);
    set_level(&mut game, goblin, "HP_MAX", 500);
    set_level(&mut game, goblin, "HP", 500);
    (game, wren)
}

fn off_hand(game: &mut Game<MemoryStorage>, who: EntityId) -> Outcome {
    let off = offer(game, who, "off_hand_attack", "Off-hand attack on Goblin");
    let mut outcome = take(game, who, "off_hand_attack", off);
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(false, Answerer::Player).unwrap();
    }
    outcome
}

/// Nick (SRD 5.2.1): "When you make the extra attack of the Light property,
/// you can make it as part of the Attack action instead of as a Bonus
/// Action. You can make this extra attack only once per turn." Wren masters
/// her off-hand dagger: her Bonus Action is left, and there is no second
/// extra attack by it. Without the mastery it takes the Bonus Action.
#[test]
fn nick_makes_the_light_extra_attack_part_of_the_attack_action() {
    let (mut game, wren) = wren_and_a_goblin();
    strike(&mut game, wren, "Goblin");
    accepted(off_hand(&mut game, wren));
    assert_eq!(number(&game, wren, "BONUS_ACTIONS"), 0);

    let (mut game, wren) = wren_and_a_goblin();
    hold(&mut game, wren, "mastery_dagger", "masteries");
    strike(&mut game, wren, "Goblin");
    // Though her Bonus Action is already spent
    set_level(&mut game, wren, "BONUS_ACTIONS", 0);
    accepted(off_hand(&mut game, wren));
    set_level(&mut game, wren, "BONUS_ACTIONS", 1);
    // Once a turn: not again by the Bonus Action
    let again = off_hand_offer(&game, wren);
    assert!(again.unavailable.is_some(), "{again:?}");
    assert_eq!(number(&game, wren, "BONUS_ACTIONS"), 1);
}

fn off_hand_offer(game: &Game<MemoryStorage>, who: EntityId) -> charming_rpg_engine::ActionOption {
    game.actions_for(who)
        .into_iter()
        .find(|o| o.action == "off_hand_attack")
        .unwrap()
}

/// The SRD's Nick names neither weapon of the two: mastered in the main
/// hand, it serves as well. A new turn gives the extra attack again.
#[test]
fn nick_in_the_main_hand_serves_and_comes_back_each_turn() {
    let (mut game, wren) = wren_and_a_goblin();
    let sword = id(&game, "wren_sword");
    game.edit(Edit::Remove { entity: sword }, None).unwrap();
    let made = Edit::Create {
        description: None,
        key: Some("wren_scimitar".into()),
        name: "Scimitar".into(),
        entity_type: None,
        definition: Some("scimitar".into()),
        location: None,
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let into = Edit::Move {
        entity: id(&game, "wren_scimitar"),
        to: wren,
        holder: Some("main_hand".into()),
    };
    game.edit(into, None).unwrap();
    hold(&mut game, wren, "mastery_scimitar", "masteries");
    accepted(game.set_encounter(true, Some(vec![wren])).unwrap());
    for _ in 0..2 {
        strike(&mut game, wren, "Goblin");
        let label = off_hand_offer(&game, wren).label;
        assert!(label.ends_with("(Nick, no Bonus Action)"), "{label}");
        accepted(off_hand(&mut game, wren));
        assert_eq!(number(&game, wren, "BONUS_ACTIONS"), 1);
        next_turn(&mut game);
        if game.turn_of().is_empty() {
            next_turn(&mut game);
        }
    }
}

/// Haste's Attack action is "one attack only" (SRD 5.2.1), so Nick adds none
/// to it: the extra attack after it takes the Bonus Action.
#[test]
fn nick_adds_nothing_to_hastes_one_attack() {
    let (mut game, wren) = wren_and_a_goblin();
    hold(&mut game, wren, "mastery_dagger", "masteries");
    start(&mut game, wren, "hasted");
    set_level(&mut game, wren, "ACTIONS", 0);
    strike(&mut game, wren, "Goblin");
    accepted(off_hand(&mut game, wren));
    assert_eq!(number(&game, wren, "BONUS_ACTIONS"), 0);
}

/// Light (SRD 5.2.1): the extra attack "must be made with a different Light
/// weapon". A longsword in the other hand, as the GM may put one, gives none.
#[test]
fn the_light_extra_attack_needs_a_light_weapon_in_the_other_hand() {
    let (mut game, wren) = wren_and_a_goblin();
    let dagger = id(&game, "wren_dagger");
    game.edit(Edit::Remove { entity: dagger }, None).unwrap();
    hold(&mut game, wren, "longsword", "off_hand");
    strike(&mut game, wren, "Goblin");
    assert!(labels(&game, wren, "off_hand_attack").is_empty());
}

/// Brannoc in The Crypt, with a weapon in his hand in place of what he held,
/// the goblin ten feet off with many hit points, and arrows and bolts.
fn armed_with(weapon: &str) -> (Game<MemoryStorage>, EntityId) {
    let mut game = crypt(1);
    let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
    for held in ["main_hand", "off_hand"] {
        if let Ok(Value::Entity(it)) = game.attribute(brannoc, held) {
            accepted(game.edit(Edit::Remove { entity: it }, None).unwrap());
        }
    }
    hold(&mut game, brannoc, weapon, "main_hand");
    hold(&mut game, brannoc, "arrows", "pack");
    hold(&mut game, brannoc, "bolts", "pack");
    stand(&mut game, brannoc, 5, 3);
    stand(&mut game, goblin, 6, 3);
    set_level(&mut game, goblin, "HP_MAX", 500);
    set_level(&mut game, goblin, "HP", 500);
    (game, brannoc)
}

/// Two weapons which are not quite what they are made from (SRD 5.2.1): a Sun
/// Blade "functions as a Longsword with the Finesse property" and "deals
/// Radiant damage instead of Slashing damage"; an Energy Bow's arrow "deals
/// Force damage instead of Piercing", and the bow makes it, so none is
/// carried.
#[test]
fn a_sun_blade_and_an_energy_bow_deal_their_own_damage() {
    let arm = |game: &mut Game<MemoryStorage>, brannoc: EntityId, weapon: &str| {
        for held in ["main_hand", "off_hand", "shield"] {
            if let Ok(Value::Entity(it)) = game.attribute(brannoc, held) {
                accepted(game.edit(Edit::Remove { entity: it }, None).unwrap());
            }
        }
        hold(game, brannoc, weapon, "main_hand");
    };
    for (weapon, kind) in [
        ("sun_blade", "radiant"),
        ("energy_bow_longbow", "force"),
        ("energy_bow_shortbow", "force"),
    ] {
        let game = brannoc_hits(|game, brannoc| arm(game, brannoc, weapon));
        let dealt = damage_taken(&game);
        assert!(
            dealt.iter().any(|d| d.contains(kind)),
            "{weapon}: {dealt:?}"
        );
    }
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    arm(&mut game, brannoc, "sun_blade");
    stand(&mut game, brannoc, 6, 3);
    set_level(&mut game, brannoc, "STR_BASE", 10);
    let clumsy = labels(&game, brannoc, "attack");
    set_level(&mut game, brannoc, "DEX_BASE", 20);
    let deft = labels(&game, brannoc, "attack");
    assert_ne!(clumsy, deft, "its Dexterity counts");
}

/// Heavy (SRD 5.2.1): "You have Disadvantage on attack rolls with a Heavy
/// weapon if it's a Melee weapon and your Strength score isn't at least 13 or
/// if it's a Ranged weapon and your Dexterity score isn't at least 13."
#[test]
fn a_heavy_weapon_is_unwieldy_below_thirteen() {
    // Brannoc's scores are his base and 1 from his background
    for (weapon, strength, dexterity, unwieldy) in [
        ("greatsword", 11, 13, true),
        ("greatsword", 12, 7, false),
        ("longbow", 16, 11, true),
        ("longbow", 7, 12, false),
        ("longsword", 7, 7, false),
    ] {
        let (mut game, brannoc) = armed_with(weapon);
        // Out of the goblin's reach, where a bow is not hampered besides
        let away = if weapon == "longbow" { 2 } else { 5 };
        stand(&mut game, brannoc, away, 3);
        set_level(&mut game, brannoc, "STR_BASE", strength);
        set_level(&mut game, brannoc, "DEX_BASE", dexterity);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        accepted(take(&mut game, brannoc, "attack", given));
        let dice = last_roll(&game, "attack").parts[0].dice.clone();
        let expected = if unwieldy { "2d20kl1" } else { "1d20" };
        assert_eq!(dice, expected, "{weapon} {strength} {dexterity}");
    }
}

/// Loading (SRD 5.2.1): "You can fire only one piece of ammunition from a
/// Loading weapon when you use an action, a Bonus Action, or a Reaction to
/// fire it, regardless of the number of attacks you can normally make." The
/// attack left can be made with another weapon, and another action fires it
/// again.
#[test]
fn a_loading_weapon_fires_once_for_an_action() {
    let (mut game, brannoc) = armed_with("light_crossbow");
    set_level(&mut game, brannoc, "FIGHTER_LEVEL", 5);
    stand(&mut game, brannoc, 2, 3);
    let shoot = |game: &mut Game<MemoryStorage>| {
        let given = offer(game, brannoc, "attack", "Attack Goblin");
        take(game, brannoc, "attack", given)
    };
    set_level(&mut game, brannoc, "ACTIONS", 1);
    accepted(shoot(&mut game));
    assert_eq!(number(&game, brannoc, "ATTACKS_LEFT"), 1);
    match shoot(&mut game) {
        Outcome::Rejected { reason } => assert!(reason.contains("Loading"), "{reason}"),
        other => panic!("{other:?}"),
    }
    // Another action fires it again, and has an attack left of its own beside
    // the first's
    set_level(&mut game, brannoc, "ACTIONS", 1);
    accepted(shoot(&mut game));
    assert_eq!(number(&game, brannoc, "ACTIONS"), 0);
    assert_eq!(number(&game, brannoc, "ATTACKS_LEFT"), 2);
    // A bow, which has no Loading, shoots the attacks left
    let Value::Entity(crossbow) = game.attribute(brannoc, "main_hand").unwrap() else {
        panic!("no crossbow");
    };
    accepted(game.edit(Edit::Remove { entity: crossbow }, None).unwrap());
    hold(&mut game, brannoc, "shortbow", "main_hand");
    accepted(shoot(&mut game));
    accepted(shoot(&mut game));
    assert_eq!(number(&game, brannoc, "ATTACKS_LEFT"), 0);
}

/// Versatile (SRD 5.2.1): "The weapon deals that damage when used with two
/// hands to make a melee attack", so a spear with nothing in the other hand
/// rolls its d8 in hand, and its d6 thrown, and Great Weapon Fighting's dice,
/// for a weapon held in two hands, only in hand.
#[test]
fn a_versatile_weapon_rolls_its_smaller_die_when_it_is_thrown() {
    let rolled = |style: bool, column: i64| {
        let gunn = format!(
            r#"
entity "gunn" {{
  type      = character
  name      = "Gunn"
  location  = crypt
  at        = point(5, 3)
  abilities = [{}]
}}
"#,
            if style { "great_weapon_style" } else { "" }
        );
        let seat = (
            "players            = [brannoc,",
            "players            = [gunn, brannoc,",
        );
        for seed in 1..=60 {
            let defs = crypt_defs_with(&gunn, seat, "gunn");
            let mut game = Game::create_seeded(
                defs,
                MemoryStorage::default(),
                Box::new(FixedClock(0)),
                seed,
            )
            .unwrap();
            let (gunn, goblin) = (id(&game, "gunn"), id(&game, "goblin_1"));
            hold(&mut game, gunn, "spear", "main_hand");
            stand(&mut game, goblin, column, 3);
            let given = offer(&game, gunn, "attack", "Attack Goblin");
            accepted(take(&mut game, gunn, "attack", given));
            if let Some(dice) = damage_dice(&game).first() {
                return dice.clone();
            }
        }
        panic!("no hit in 60 seeds");
    };
    for (style, in_hand) in [(false, "1d8"), (true, "1d[gwf_d8]")] {
        assert_eq!(rolled(style, 6), in_hand);
        assert_eq!(rolled(style, 8), "1d6", "thrown");
    }
}

/// Each weapon's own ammunition (SRD 5.2.1, Weapons and Ammunition): a sling's
/// and a firearm's bullets are two things, and neither fires the other's.
#[test]
fn slings_blowguns_and_firearms_fire_their_own_ammunition() {
    let shoot = |weapon: &str, ammunition: &str| {
        let (mut game, brannoc) = armed_with(weapon);
        hold(&mut game, brannoc, ammunition, "pack");
        let bundle = id(&game, &format!("{ammunition}_held"));
        let before = number(&game, bundle, "PIECES");
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let outcome = take(&mut game, brannoc, "attack", given);
        (outcome, before, number(&game, bundle, "PIECES"))
    };
    for (weapon, ammunition, pieces) in [
        ("sling", "sling_bullets", 20),
        ("blowgun", "needles", 50),
        ("musket", "firearm_bullets", 10),
        ("pistol", "firearm_bullets", 10),
    ] {
        let (outcome, before, after) = shoot(weapon, ammunition);
        accepted(outcome);
        assert_eq!((before, after), (pieces, pieces - 1), "{weapon}");
    }
    for (weapon, wrong) in [("sling", "firearm_bullets"), ("musket", "sling_bullets")] {
        let (outcome, before, after) = shoot(weapon, wrong);
        assert!(
            matches!(outcome, Outcome::Rejected { .. }),
            "{weapon}: {outcome:?}"
        );
        assert_eq!(before, after);
    }
}

/// A punch at a goblin, by an action offered as `label`, from the first seed
/// whose attack roll `wanted` takes. The goblin has the Hit Points to live.
fn a_punch(
    action: &str,
    label: &str,
    ready: impl Fn(&mut Game<MemoryStorage>, EntityId, EntityId),
    wanted: impl Fn(&str) -> bool,
) -> Game<MemoryStorage> {
    for seed in 1..=300 {
        let mut game = crypt(seed);
        let (tamsin, goblin) = (id(&game, "tamsin"), id(&game, "goblin_1"));
        set_level(&mut game, goblin, "HP_MAX", 60);
        set_level(&mut game, goblin, "HP", 60);
        stand(&mut game, tamsin, 6, 3);
        ready(&mut game, tamsin, goblin);
        let given = if action == "unarmed_strike" {
            unarmed(&game, tamsin, "Goblin", "Punch")
        } else {
            offer(&game, tamsin, action, label)
        };
        take(&mut game, tamsin, action, given);
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        if wanted(&last_roll(&game, "attack").natural.to_string())
            && !damage_taken(&game).is_empty()
        {
            return game;
        }
    }
    panic!("no such attack in 300 seeds");
}

/// Critical Hits (SRD 5.2.1): "Roll the attack's damage dice twice". A monk's
/// Martial Arts die is one of an Unarmed Strike's damage dice, so a natural 20
/// rolls two, and any other hit one.
#[test]
fn a_monks_critical_hit_rolls_its_martial_arts_die_twice() {
    let monk = |game: &mut Game<MemoryStorage>, tamsin: EntityId, _: EntityId| {
        take_class(game, tamsin, "monk", 3);
    };
    let label = "Martial Arts: strike Goblin";
    let game = a_punch("martial_arts_strike", label, monk, |n| n == "20");
    assert!(
        damage_dice(&game)[0].starts_with("2d6"),
        "{:?}",
        damage_dice(&game)
    );
    let log = game.event_log();
    assert!(
        log.iter()
            .any(|l| l.starts_with("Tamsin strikes Goblin") && l.ends_with("A critical hit!")),
        "{log:?}"
    );
    let game = a_punch("martial_arts_strike", label, monk, |n| n != "20");
    assert!(
        damage_dice(&game)[0].starts_with("1d6"),
        "{:?}",
        damage_dice(&game)
    );
}

/// Paralyzed (SRD 5.2.1): "Any attack roll that hits you is a Critical Hit if
/// the attacker is within 5 feet of you", an Unarmed Strike's too.
#[test]
fn a_punch_at_a_paralyzed_creature_is_a_critical_hit() {
    let held = |game: &mut Game<MemoryStorage>, tamsin: EntityId, goblin: EntityId| {
        take_class(game, tamsin, "monk", 3);
        start(game, goblin, "paralyzed");
    };
    let label = "Martial Arts: strike Goblin";
    let game = a_punch("martial_arts_strike", label, held, |n| n != "20");
    assert!(
        damage_dice(&game)[0].starts_with("2d6"),
        "{:?}",
        damage_dice(&game)
    );
}

/// A punch with no Martial Arts die has no dice to double, but its critical
/// hit is still one, as death saves and Undead Fortitude ask.
#[test]
fn a_plain_punchs_critical_hit_is_one_with_no_dice_to_double() {
    let plain = |_: &mut Game<MemoryStorage>, _: EntityId, _: EntityId| {};
    let hits = |natural: fn(&str) -> bool| {
        let game = a_punch("unarmed_strike", "", plain, natural);
        let strength = number(&game, id(&game, "tamsin"), "STR_MOD");
        let taken = 60 - number(&game, id(&game, "goblin_1"), "HP");
        assert_eq!(taken, (1 + strength).max(0));
        damage_taken(&game)[0].clone()
    };
    let (critical, normal) = (hits(|n| n == "20"), hits(|n| n != "20"));
    assert_ne!(critical, normal);
}
