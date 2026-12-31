//! Spells, one at a time: from Chromatic Orb to Ensnaring Strike.

use super::*;

/// Ione, a wizard who knows Chromatic Orb and Ice Knife, in a seat of her own.
const IONE: &str = r#"
entity "ione" {
  type       = character
  name       = "Ione"
  location   = crypt
  at         = point(4, 3)
  INT_BASE   = 16
  LEVEL      = 5
  WIZARD_LEVEL = 5
  SLOTS      = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities  = [chromatic_orb, ice_knife]
}
"#;

const SEAT_IONE: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, ione]",
);

fn ione_game(seed: u64, name: &str) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(IONE, SEAT_IONE, name);
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

/// The notation of the dice of the last roll with a tag, e.g. `3d8`.
fn dice_of(game: &Game<MemoryStorage>, tag: &str, term: &str) -> String {
    last_roll(game, tag)
        .terms
        .iter()
        .find(|(name, _)| name == term)
        .map(|(_, notation)| notation.clone())
        .unwrap_or_default()
}

/// Chromatic Orb (SRD 5.2.1): "make a ranged spell attack against the
/// target. On a hit, the target takes 3d8 damage of the chosen type", 1d8
/// more for each slot level above the 1st. Ione's 2nd-level slot rolls 4d8 of
/// the type chosen, and is spent.
#[test]
fn chromatic_orb_hits_for_the_dice_of_its_slot_and_the_chosen_type() {
    for seed in 1..=60 {
        let mut game = ione_game(seed, "orb_hit");
        let (ione, goblin) = (id(&game, "ione"), id(&game, "goblin_1"));
        stand(&mut game, goblin, 6, 3);
        let before = number(&game, goblin, "HP");
        let mut orb = offer(&game, ione, "chromatic_orb", "Chromatic Orb at");
        orb.insert("target".to_string(), Input::Entity(goblin));
        orb.insert("level".to_string(), Input::of(&Value::whole(2)));
        orb.insert("kind".to_string(), Input::of(&Value::String("fire".into())));
        let outcome = take(&mut game, ione, "chromatic_orb", orb);
        if matches!(outcome, Outcome::Waiting { .. }) {
            continue; // two dice alike: asked where it leaps, to nobody
        }
        accepted(outcome);
        assert_eq!(slot(&game, ione, 2), 2, "the slot is spent");
        assert_eq!(number(&game, ione, "ACTIONS"), 0);
        if !last_roll(&game, "attack").succeeded.unwrap_or(false) {
            continue;
        }
        assert_eq!(dice_of(&game, "damage", "dice"), "4d8");
        assert!(number(&game, goblin, "HP") < before);
        let said = game.event_log().join("\n");
        assert!(said.contains("hurls fire orb"), "{said}");
        return;
    }
    panic!("the orb never hit");
}

/// "If you roll the same number on two or more of the d8s, the orb leaps to a
/// different target of your choice within 30 feet of the target. Make an
/// attack roll against the new target, and make a new damage roll. ... a
/// creature can be targeted only once by each casting": a leap is asked of
/// Ione, is made at the one she chooses, and the orb is not offered back.
#[test]
fn chromatic_orb_leaps_when_two_dice_are_alike_to_the_one_the_caster_chooses() {
    for seed in 1..=400 {
        let mut game = ione_game(seed, "orb_leap");
        let (ione, goblin) = (id(&game, "ione"), id(&game, "goblin_1"));
        stand(&mut game, goblin, 6, 3);
        let bandit = bring(&mut game, "bandit", 8, 3);
        let mut orb = offer(&game, ione, "chromatic_orb", "Chromatic Orb at");
        orb.insert("target".to_string(), Input::Entity(goblin));
        orb.insert("level".to_string(), Input::of(&Value::whole(1)));
        orb.insert("kind".to_string(), Input::of(&Value::String("cold".into())));
        let outcome = take(&mut game, ione, "chromatic_orb", orb);
        let Some(prompt) = game.prompt() else {
            continue;
        };
        assert!(matches!(outcome, Outcome::Waiting { .. }), "{outcome:?}");
        assert_eq!(
            game.render(&prompt.question),
            "Leap the cold orb on from Goblin warrior?"
        );
        let chose = Inputs::from([("target".to_string(), Input::Entity(bandit))]);
        accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
        let said = game.event_log().join("\n");
        assert!(
            said.contains("The orb leaps from Goblin warrior to"),
            "{said}"
        );
        // A 1st-level slot leaps once, and not back to the goblin
        assert!(game.prompt().is_none(), "{said}");
        assert_eq!(slot(&game, ione, 1), 3);
        return;
    }
    panic!("two dice were never alike on a hit");
}

/// Ice Knife (SRD 5.2.1): "On a hit, the target takes 1d10 Piercing damage.
/// Hit or miss, the shard then explodes. The target and each creature within
/// 5 feet of it must succeed on a Dexterity saving throw or take 2d6 Cold
/// damage", 1d6 more for each slot level above the 1st: Ione's 2nd-level slot
/// rolls 3d6, and the goblin, the bandit beside it and the one beyond 5 feet
/// are each asked, but the last.
#[test]
fn ice_knife_explodes_on_the_target_and_those_within_five_feet() {
    let mut game = ione_game(3, "ice_knife");
    let (ione, goblin) = (id(&game, "ione"), id(&game, "goblin_1"));
    stand(&mut game, goblin, 6, 3);
    let near = bring(&mut game, "bandit", 7, 3);
    let far = bring(&mut game, "cultist_fanatic", 9, 3);
    let (near_hp, far_hp) = (number(&game, near, "HP"), number(&game, far, "HP"));
    let mut knife = offer(&game, ione, "ice_knife", "Ice Knife at");
    knife.insert("target".to_string(), Input::Entity(goblin));
    knife.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, ione, "ice_knife", knife));
    assert_eq!(slot(&game, ione, 2), 2);
    assert_eq!(dice_of(&game, "damage", "dice"), "3d6");
    let saves = game
        .timeline()
        .unwrap()
        .iter()
        .filter(|e| matches!(&e.kind, EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "dex_save")))
        .count();
    assert_eq!(saves, 2, "the goblin and the bandit beside it");
    assert_eq!(number(&game, far, "HP"), far_hp, "beyond 5 feet");
    assert!(number(&game, near, "HP") <= near_hp);
    let said = game.event_log().join("\n");
    assert!(said.contains("flings a shard of ice at"), "{said}");
}

/// A silver dragon's Ice Knife, cast as a character's is, with the stat block's
/// DC: the target and whoever is within 5 feet of it save, and one beyond
/// does not.
#[test]
fn a_silver_dragons_ice_knife_is_played_with_its_stat_blocks_dc() {
    let mut game = crypt(1);
    let dragon = bring(&mut game, "adult_silver_dragon", 3, 3);
    let near = bring(&mut game, "bandit", 7, 3);
    let far = bring(&mut game, "cultist_fanatic", 9, 3);
    let far_hp = number(&game, far, "HP");
    let action = "adult_silver_dragon_spellcasting_ice_knife";
    let mut given = offer(&game, dragon, action, "Cast Ice Knife");
    let brannoc = id(&game, "brannoc");
    stand(&mut game, brannoc, 6, 3);
    given.insert("target".to_string(), Input::Entity(brannoc));
    accepted(
        game.submit_as(Some(dragon), action, &given, Answerer::Gm)
            .unwrap(),
    );
    let said = game.event_log().join("\n");
    assert!(said.contains("casts Ice Knife at"), "{said}");
    // Brannoc and whoever is within 5 feet of him save, the bandit among them;
    // the cultist beyond does not
    let saves = game
        .timeline()
        .unwrap()
        .iter()
        .filter(|e| matches!(&e.kind, EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "dex_save")))
        .count();
    assert!(saves >= 2, "{saves}");
    assert_eq!(number(&game, far, "HP"), far_hp);
    let _ = near;
}

/// Pell, a druid who knows the spells which give a Bonus Action's worth more
/// to do: Expeditious Retreat, Flame Blade and Dragon's Breath.
const PELL: &str = r#"
entity "pell" {
  type       = character
  name       = "Pell"
  location   = crypt
  at         = point(4, 3)
  WIS_BASE   = 16
  INT_BASE   = 16
  CHA_BASE   = 16
  LEVEL      = 5
  DRUID_LEVEL = 5
  SLOTS      = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities  = [expeditious_retreat, flame_blade, dragons_breath, vampiric_touch]
}
"#;

const SEAT_PELL: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, pell]",
);

fn pell_game(seed: u64, name: &str) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(PELL, SEAT_PELL, name);
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

/// Expeditious Retreat (SRD 5.2.1): "You take the Dash action, and until the
/// spell ends, you can take that action again as a Bonus Action." Pell casts
/// it with a Bonus Action, which Dashes (her movement doubles), concentrates,
/// and has no Bonus Action left for the second Dash until her next turn; it
/// is not offered before the spell, nor after her concentration ends.
#[test]
fn expeditious_retreat_dashes_and_then_dashes_again_as_a_bonus_action() {
    let mut game = pell_game(1, "expeditious");
    let pell = id(&game, "pell");
    assert!(labels(&game, pell, "dash_expeditiously").is_empty());
    let speed = number(&game, pell, "SPEED");
    let left = number(&game, pell, "MOVE_LEFT");
    let cast = offer(&game, pell, "expeditious_retreat", "Expeditious Retreat");
    accepted(take(&mut game, pell, "expeditious_retreat", cast));
    assert_eq!(number(&game, pell, "MOVE_LEFT"), left + speed);
    assert_eq!(number(&game, pell, "BONUS_ACTIONS"), 0);
    assert_eq!(slot(&game, pell, 1), 3);
    assert!(has(&game, pell, "expeditious"));
    // A Bonus Action: none left this turn, so the second Dash waits
    let dash = game
        .actions_for(pell)
        .into_iter()
        .find(|o| o.action == "dash_expeditiously")
        .unwrap();
    assert!(dash.unavailable.is_some(), "no Bonus Action left");
    set_level(&mut game, pell, "BONUS_ACTIONS", 1);
    let dash = offer(
        &game,
        pell,
        "dash_expeditiously",
        "Dash (Expeditious Retreat)",
    );
    accepted(take(&mut game, pell, "dash_expeditiously", dash));
    assert_eq!(number(&game, pell, "MOVE_LEFT"), left + 2 * speed);
    assert_eq!(number(&game, pell, "BONUS_ACTIONS"), 0);
    // It ends as concentration does, on another spell
    set_level(&mut game, pell, "BONUS_ACTIONS", 1);
    set_level(&mut game, pell, "SLOT_SPELL_LEFT", 1);
    let blade = offer(&game, pell, "flame_blade", "Flame Blade");
    accepted(take(&mut game, pell, "flame_blade", blade));
    assert!(!has(&game, pell, "expeditious"));
    assert!(has(&game, pell, "flame_blade"));
}

/// Flame Blade (SRD 5.2.1): "As a Magic action, you can make a melee spell
/// attack with the fiery blade. On a hit, the target takes Fire damage equal
/// to 3d6 plus your spellcasting ability modifier", 1d6 more for each slot
/// level above the 2nd. A 3rd-level slot gives 4d6, and the strike is offered
/// only once the blade is evoked.
#[test]
fn flame_blade_strikes_for_the_dice_of_its_slot_plus_the_modifier() {
    for seed in 1..=60 {
        let mut game = pell_game(seed, "flame_blade");
        let (pell, goblin) = (id(&game, "pell"), id(&game, "goblin_1"));
        stand(&mut game, goblin, 5, 3);
        assert!(labels(&game, pell, "flame_blade_strike").is_empty());
        let mut cast = offer(&game, pell, "flame_blade", "Flame Blade");
        cast.insert("level".to_string(), Input::of(&Value::whole(3)));
        accepted(take(&mut game, pell, "flame_blade", cast));
        assert_eq!(slot(&game, pell, 3), 1);
        assert!(has(&game, pell, "flame_blade"));
        assert_eq!(number(&game, pell, "BLADE_DICE"), 4);
        let before = number(&game, goblin, "HP");
        let mut strike = offer(&game, pell, "flame_blade_strike", "Flame Blade at");
        strike.insert("target".to_string(), Input::Entity(goblin));
        accepted(take(&mut game, pell, "flame_blade_strike", strike));
        assert_eq!(number(&game, pell, "ACTIONS"), 0, "a Magic action");
        if !last_roll(&game, "attack").succeeded.unwrap_or(false) {
            continue;
        }
        assert_eq!(dice_of(&game, "damage", "dice"), "4d6");
        assert!(number(&game, goblin, "HP") < before);
        return;
    }
    panic!("the blade never hit");
}

/// Dragon's Breath (SRD 5.2.1): the target "can take a Magic action to exhale
/// a 15-foot Cone. Each creature in that area makes a Dexterity saving
/// throw, taking 3d6 damage of the chosen type on a failed save or half as
/// much damage on a successful one": Brannoc, touched, breathes fire at the
/// DC of Pell's spell, once Pell has cast it.
#[test]
fn dragons_breath_lets_the_one_touched_exhale_a_cone_at_the_casters_dc() {
    let mut game = pell_game(2, "dragons_breath");
    let (pell, brannoc, goblin) = (
        id(&game, "pell"),
        id(&game, "brannoc"),
        id(&game, "goblin_1"),
    );
    stand(&mut game, brannoc, 5, 3);
    stand(&mut game, goblin, 7, 3);
    assert!(labels(&game, brannoc, "exhale_dragons_breath").is_empty());
    let mut cast = offer(&game, pell, "dragons_breath", "Dragon's Breath");
    cast.insert("target".to_string(), Input::Entity(brannoc));
    cast.insert("kind".to_string(), Input::of(&Value::String("fire".into())));
    cast.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, pell, "dragons_breath", cast));
    assert_eq!(slot(&game, pell, 2), 2);
    assert!(has(&game, brannoc, "dragons_breath"));
    assert_eq!(number(&game, brannoc, "BREATH_DC"), 8 + 3 + 3);
    let before = number(&game, goblin, "HP");
    let mut breath = offer(&game, brannoc, "exhale_dragons_breath", "Exhale fire");
    breath.insert(
        "area".to_string(),
        Input::Area {
            area: Point::whole(6, 3).unwrap(),
            shape: None,
            version: None,
        },
    );
    accepted(take(&mut game, brannoc, "exhale_dragons_breath", breath));
    assert_eq!(number(&game, brannoc, "ACTIONS"), 0, "a Magic action");
    assert_eq!(dice_of(&game, "damage", "dice"), "3d6");
    assert!(number(&game, goblin, "HP") < before);
}

/// Ysolde, a bard who knows the next spells a party meets mid-fight:
/// Blindness/Deafness, Ray of Enfeeblement, Magic Weapon and Enhance
/// Ability, in a seat of her own. Her spell save DC is 8 + 3 + 3 = 14.
const YSOLDE: &str = r#"
entity "ysolde" {
  type       = character
  name       = "Ysolde"
  location   = crypt
  at         = point(6, 3)
  CHA_BASE   = 16
  LEVEL      = 6
  BARD_LEVEL = 6
  SLOTS      = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities  = [blindness_deafness, ray_of_enfeeblement, magic_weapon, enhance_ability, heat_metal, warding_bond, call_lightning, enlarge_reduce, beacon_of_hope, dispel_magic]
}
"#;

const SEAT_YSOLDE: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, ysolde]",
);

fn ysolde_game(seed: u64, name: &str) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(YSOLDE, SEAT_YSOLDE, name);
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

fn numbers(picked: &[i64]) -> Input {
    Input::List(
        picked
            .iter()
            .map(|n| Input::of(&Value::whole(*n)))
            .collect(),
    )
}

/// Blindness/Deafness (SRD 5.2.1): a Constitution save "or it has the Blinded
/// or Deafened condition (your choice) for the duration. At the end of each
/// of its turns, the target repeats the save, ending the spell on itself on a
/// success", and one more creature for each slot level above the 2nd. At the
/// 3rd level, one goblin is to be blinded and the other deafened.
#[test]
fn blindness_deafness_blinds_or_deafens_each_and_is_saved_against_each_turn() {
    for seed in 1..=80 {
        let mut game = ysolde_game(seed, "blindness");
        let (ysolde, g1, g2) = (
            id(&game, "ysolde"),
            id(&game, "goblin_1"),
            id(&game, "goblin_2"),
        );
        stand(&mut game, g1, 6, 5);
        stand(&mut game, g2, 7, 5);
        let offered = labels(&game, ysolde, "blindness_deafness");
        assert!(
            offered
                .iter()
                .any(|l| l == "Blindness/Deafness at 3rd level (1 more creature) (DC 14)"),
            "{offered:?}"
        );
        let mut given = offer(
            &game,
            ysolde,
            "blindness_deafness",
            "Blindness/Deafness at 3rd",
        );
        given.insert(
            "targets".to_string(),
            Input::List(vec![Input::Entity(g1), Input::Entity(g2)]),
        );
        // Both for the first goblin is refused
        let mut both = given.clone();
        both.insert("which".to_string(), numbers(&[0, 1]));
        assert!(!matches!(
            take(&mut game, ysolde, "blindness_deafness", both),
            Outcome::Accepted { .. }
        ));
        // The first blinded (0), the second deafened (3)
        given.insert("which".to_string(), numbers(&[0, 3]));
        accepted(take(&mut game, ysolde, "blindness_deafness", given));
        assert_eq!(slot(&game, ysolde, 3), 1);
        assert_eq!(number(&game, ysolde, "ACTIONS"), 0);
        if !(has(&game, g1, "spell_blinded") && has(&game, g2, "spell_deafened")) {
            continue;
        }
        assert!(has(&game, g1, "blinded") && !has(&game, g1, "deafened"));
        assert!(has(&game, g2, "deafened") && !has(&game, g2, "blinded"));
        // Not concentration: nothing to stop
        assert!(
            !labels(&game, ysolde, "end_sustain")
                .iter()
                .any(|l| l.contains("Blindness")),
        );
        // Its turns end, and it saves each time until the spell ends on it
        accepted(game.set_encounter(true, Some(vec![ysolde, g1])).unwrap());
        for _ in 0..40 {
            if !has(&game, g1, "spell_blinded") {
                break;
            }
            next_turn(&mut game);
        }
        assert!(!has(&game, g1, "spell_blinded"), "{seed}");
        assert!(!has(&game, g1, "blinded"));
        let ended = last_roll(&game, "con_save");
        assert!(ended.succeeded.unwrap());
        assert!(said(&game).contains(&"Ysolde casts Blindness/Deafness to blind Goblin warrior and deafen Goblin warrior 2.".to_string()));
        assert!(
            said(&game)
                .iter()
                .any(|l| l.starts_with("Goblin warrior sees again")),
            "{:?}",
            said(&game)
        );
        return;
    }
    panic!("never saw both goblins fail");
}

/// Whether `who` is offered to stop concentrating, so is concentrating.
fn stops_concentrating(game: &Game<MemoryStorage>, who: EntityId) -> bool {
    game.actions_for(who)
        .iter()
        .any(|o| o.label.starts_with("Stop Concentrating"))
}

/// Bestow Curse (SRD 5.2.1): "Choose one ability. The target has Disadvantage
/// on ability checks and saving throws made with that ability", and "the
/// target has Disadvantage on attack rolls against you", which only the
/// caster has: a goblin's attack on Sorrel has it, and on Brannoc has not.
#[test]
fn bestow_curse_gives_disadvantage_on_one_ability_and_on_attacks_against_the_caster() {
    let mut game = cursed(4, 3);
    let (sorrel, goblin) = (id(&game, "sorrel"), id(&game, "goblin_1"));
    // Wisdom saves have it, Strength ones do not
    ask_for_save(&mut game, goblin, "WIS");
    assert_eq!(
        last_roll(&game, "wis_save").flags.get("disadvantage"),
        Some(&1)
    );
    ask_for_save(&mut game, goblin, "STR");
    assert_eq!(
        last_roll(&game, "str_save")
            .flags
            .get("disadvantage")
            .copied()
            .unwrap_or(0),
        0
    );
    // A minute's Concentration at the 3rd level
    assert!(stops_concentrating(&game, sorrel));

    let mut game = cursed(6, 3);
    let (sorrel, goblin) = (id(&game, "sorrel"), id(&game, "goblin_1"));
    let brannoc = id(&game, "brannoc");
    stand(&mut game, sorrel, 6, 5);
    stand(&mut game, brannoc, 5, 4);
    let by = |game: &Game<MemoryStorage>, whom: &str| {
        game.actions_for(goblin)
            .into_iter()
            .filter(|o| o.label.contains(whom) && o.action == "attack")
            .map(|o| (o.action, o.label, o.inputs))
            .next()
    };
    set_level(&mut game, goblin, "ACTIONS", 1);
    let (action, _, inputs) = by(&game, "Sorrel").expect("an attack on Sorrel");
    accepted(take(&mut game, goblin, &action, inputs));
    assert_eq!(
        last_roll(&game, "attack").flags.get("disadvantage"),
        Some(&1)
    );
    set_level(&mut game, goblin, "ACTIONS", 1);
    let (action, _, inputs) = by(&game, "Brannoc").expect("an attack on Brannoc");
    accepted(take(&mut game, goblin, &action, inputs));
    assert_eq!(
        last_roll(&game, "attack")
            .flags
            .get("disadvantage")
            .copied()
            .unwrap_or(0),
        0
    );
}

/// "In combat, the target must succeed on a Wisdom saving throw at the start
/// of each of its turns or be forced to take the Dodge action on that turn."
#[test]
fn bestow_curse_forces_the_dodge_action_on_a_failed_save_at_the_start_of_a_turn() {
    let mut game = cursed(7, 3);
    let (sorrel, goblin) = (id(&game, "sorrel"), id(&game, "goblin_1"));
    accepted(
        game.set_encounter(true, Some(vec![sorrel, goblin]))
            .unwrap(),
    );
    let mut dodged = false;
    for _ in 0..20 {
        next_turn(&mut game);
        if has(&game, goblin, "dodging") {
            dodged = true;
            assert_eq!(number(&game, goblin, "ACTIONS"), 0);
            break;
        }
    }
    assert!(dodged, "{:?}", said(&game));
    assert!(said(&game).iter().any(|m| m.contains("is forced to Dodge")));
}

/// "If you deal damage to the target with an attack roll or a spell, the
/// target takes an extra 1d8 Necrotic damage": a part of Sorrel's sword hit.
#[test]
fn bestow_curse_adds_necrotic_to_the_casters_attack_hits() {
    let mut game = cursed(8, 3);
    let sorrel = id(&game, "sorrel");
    for _ in 0..40 {
        set_level(&mut game, sorrel, "ACTIONS", 1);
        let given = offer(&game, sorrel, "attack", "Attack Goblin");
        accepted(take(&mut game, sorrel, "attack", given));
        if said(&game)
            .iter()
            .any(|m| m.contains("necrotic (Bestow Curse"))
        {
            return;
        }
    }
    panic!("never hit: {:?}", said(&game));
}

/// "If you use a level 5+ spell slot, the spell doesn't require
/// Concentration": at the 5th level, Sorrel is not concentrating.
#[test]
fn bestow_curse_at_the_fifth_level_needs_no_concentration() {
    let game = cursed(0, 5);
    let sorrel = id(&game, "sorrel");
    assert!(!stops_concentrating(&game, sorrel));
    assert!(has(&game, id(&game, "goblin_1"), "cursed_str"));
}

/// "If you cast this spell using a level 4 spell slot, you can maintain
/// Concentration on it for up to 10 minutes. If you use a level 5+ spell slot,
/// the spell doesn't require Concentration, and the duration becomes 8 hours
/// (level 5-6 slot) or 24 hours (level 7-8 slot). If you use a level 9 spell
/// slot, the spell lasts until dispelled." A round is 6 seconds, so 100, 4800
/// and 14400 rounds.
#[test]
fn bestow_curse_lasts_as_long_as_its_slot_says() {
    let lasts = |slot: i64| {
        let game = cursed(0, slot);
        let goblin = id(&game, "goblin_1");
        let held = game
            .world()
            .instances
            .iter()
            .find(|i| i.target == goblin && i.status == "cursed_str")
            .unwrap();
        (
            held.due.map(|due| due - held.started),
            stops_concentrating(&game, id(&game, "sorrel")),
        )
    };
    assert_eq!(lasts(3), (Some(10), true));
    assert_eq!(lasts(4), (Some(100), true));
    assert_eq!(lasts(5), (Some(4800), false));
    assert_eq!(lasts(6), (Some(4800), false));
    assert_eq!(lasts(7), (Some(14400), false));
    assert_eq!(lasts(8), (Some(14400), false));
    assert_eq!(lasts(9), (None, false));
}

/// "If you deal damage to the target with an attack roll or a spell, the
/// target takes an extra 1d8 Necrotic damage": a spell's save damage, which is
/// no attack roll's, takes it too, once, and only the cursed one takes it.
#[test]
fn bestow_curse_adds_necrotic_to_the_casters_spell_damage() {
    let mut game = cursed(8, 3);
    let (sorrel, goblin, other) = (
        id(&game, "sorrel"),
        id(&game, "goblin_1"),
        id(&game, "goblin_2"),
    );
    stand(&mut game, other, 7, 4);
    set_level(&mut game, sorrel, "ACTIONS", 1);
    set_level(&mut game, sorrel, "SLOT_SPELL_LEFT", 1);
    let mut given = offer(&game, sorrel, "cast_thunderwave", "Thunderwave");
    area_at(&mut given, 6, 4);
    let before = said(&game).len();
    let outcome = take(&mut game, sorrel, "cast_thunderwave", given);
    accepted(outcome);
    let lines: Vec<String> = said(&game).into_iter().skip(before).collect();
    let extra = lines
        .iter()
        .filter(|l| l.contains("1d8 necrotic more from Sorrel's Bestow Curse"))
        .count();
    assert_eq!(extra, 1, "{lines:?}");
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.contains("saves") || l.contains("resists") || l.contains("fails"))
            .count(),
        2,
        "both goblins made the save: {lines:?}"
    );
    let _ = (goblin, other);
}

/// Heat Metal (SRD 5.2.1): "Any creature in physical contact with the object
/// takes 2d8 Fire damage when you cast the spell", and "the creature must
/// succeed on a Constitution saving throw or drop the object ... If it doesn't
/// drop the object, it has Disadvantage on attack rolls and ability checks
/// until the start of your next turn". As a Bonus Action on a later turn the
/// damage is dealt again; 1d8 more for each slot level above the 2nd.
#[test]
fn heat_metal_burns_scorches_and_burns_again_as_a_bonus_action() {
    let (mut failed, mut saved) = (false, false);
    for seed in 1..=80 {
        let mut game = ysolde_game(seed, "heat_metal");
        let ysolde = id(&game, "ysolde");
        let ogre = bring(&mut game, "ogre", 6, 5);
        set_level(&mut game, ogre, "HP_MAX", 500);
        set_level(&mut game, ogre, "HP", 500);
        let mut given = offer(&game, ysolde, "heat_metal", "Heat Metal on ogre");
        given.insert("level".to_string(), Input::of(&Value::whole(3)));
        accepted(take(&mut game, ysolde, "heat_metal", given));
        assert_eq!(slot(&game, ysolde, 3), 1, "a 3rd level slot spent");
        assert_eq!(number(&game, ysolde, "ACTIONS"), 0);
        let first = 500 - number(&game, ogre, "HP");
        assert!((3..=24).contains(&first), "3d8, got {first}");
        assert_eq!(number(&game, ysolde, "HEAT_DICE"), 3);
        assert!(has(&game, ysolde, "heating_metal"));
        // Concentration holds it
        assert!(
            labels(&game, ysolde, "end_sustain")
                .iter()
                .any(|l| l.contains("Heat Metal")),
            "{:?}",
            labels(&game, ysolde, "end_sustain")
        );
        if has(&game, ogre, "scorched") {
            failed = true;
            assert_eq!(level_of(&game, ogre, "scorched"), Some(3));
            let brannoc = id(&game, "brannoc");
            stand(&mut game, brannoc, 6, 4);
            set_level(&mut game, ogre, "ACTIONS", 1);
            let options = game.actions_for(ogre);
            let javelin = options
                .iter()
                .find(|o| {
                    o.unavailable.is_none()
                        && o.label.contains("Brannoc")
                        && o.label.contains("Javelin")
                })
                .unwrap();
            let mut outcome = game
                .submit_as(Some(ogre), &javelin.action, &javelin.inputs, Answerer::Gm)
                .unwrap();
            while matches!(outcome, Outcome::Waiting { .. }) {
                outcome = game.answer(false, Answerer::Gm).unwrap();
            }
            accepted(outcome);
            assert_eq!(
                last_roll(&game, "attack")
                    .flags
                    .get("disadvantage")
                    .copied(),
                Some(1)
            );
        } else {
            saved = true;
        }
        // On a later turn, a Bonus Action burns again
        set_level(&mut game, ysolde, "BONUS_ACTIONS", 1);
        let mut again = offer(
            &game,
            ysolde,
            "heat_metal_again",
            "Heat Metal again on ogre",
        );
        again.remove("level");
        accepted(take(&mut game, ysolde, "heat_metal_again", again));
        assert_eq!(number(&game, ysolde, "BONUS_ACTIONS"), 0);
        let both = 500 - number(&game, ogre, "HP");
        assert!(both >= first + 3, "burnt again: {first} then {both}");
        if failed && saved {
            return;
        }
    }
    panic!("failed {failed}, saved {saved}");
}

/// Warding Bond (SRD 5.2.1): the target "gains a +1 bonus to AC and saving
/// throws, and it has Resistance to all damage. Also, each time it takes
/// damage, you take the same amount of damage. The spell ends if you drop to
/// 0 Hit Points or if you and the target become separated by more than 60
/// feet." Brannoc, bonded, takes half of 20 slashing, and Ysolde the same.
#[test]
fn warding_bond_shares_damage_and_ends_when_they_part() {
    let mut game = ysolde_game(1, "warding_bond");
    let (ysolde, brannoc) = (id(&game, "ysolde"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    let ac = number(&game, brannoc, "AC");
    let mut given = offer(&game, ysolde, "warding_bond", "Warding Bond on Brannoc");
    given.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, ysolde, "warding_bond", given));
    assert!(has(&game, brannoc, "bonded"));
    assert_eq!(slot(&game, ysolde, 2), 2);
    assert_eq!(number(&game, brannoc, "AC"), ac + 1);
    let hurt = |game: &mut Game<MemoryStorage>| {
        let (b, y) = (number(game, brannoc, "HP"), number(game, ysolde, "HP"));
        let blow = BTreeMap::from([
            ("dice".to_string(), Value::String("20".into())),
            ("kind".to_string(), Value::String("slashing".into())),
        ]);
        accepted(game.run_command("deal_damage", &[brannoc], blow).unwrap());
        (
            b - number(game, brannoc, "HP"),
            y - number(game, ysolde, "HP"),
        )
    };
    let (target, caster) = hurt(&mut game);
    assert_eq!((target, caster), (10, 10), "resistance, then shared");
    // Parted by more than 60 feet, it ends
    stand(&mut game, brannoc, 6, 40);
    tick(&mut game, brannoc);
    assert!(!has(&game, brannoc, "bonded"));
    let (target, caster) = hurt(&mut game);
    assert_eq!((target, caster), (20, 0));
}

/// Call Lightning (SRD 5.2.1): a cloud over the caster, a Cylinder with a
/// 60-foot radius; "choose a point you can see under the cloud. ... Each
/// creature within 5 feet of that point makes a Dexterity saving throw, taking
/// 3d10 Lightning damage on a failed save or half". "Until the spell ends, you
/// can take a Magic action to call down lightning in that way again", under
/// the cloud, which stays where it was cast when the caster walks away.
#[test]
fn call_lightning_calls_down_lightning_again_under_its_cloud() {
    let strike = |x: i64, y: i64| Input::Area {
        area: Point::whole(x, y).unwrap(),
        shape: None,
        version: None,
    };
    let mut game = ysolde_game(1, "call_lightning");
    let (ysolde, goblin) = (id(&game, "ysolde"), id(&game, "goblin_1"));
    // Out from under the bolt, which would catch her too
    stand(&mut game, ysolde, 3, 3);
    set_level(&mut game, goblin, "HP_MAX", 500);
    set_level(&mut game, goblin, "HP", 500);
    let mut given = offer(&game, ysolde, "call_lightning", "Call Lightning");
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    given.insert("storm".to_string(), Input::of(&Value::whole(0)));
    given.insert("area".to_string(), strike(7, 3));
    accepted(take(&mut game, ysolde, "call_lightning", given));
    assert_eq!(slot(&game, ysolde, 3), 1);
    assert_eq!(number(&game, ysolde, "CALL_DICE"), 3);
    assert!(has(&game, ysolde, "calling_lightning"));
    assert_eq!(saves_with(&game, "dex_save").len(), 1);
    let first = 500 - number(&game, goblin, "HP");
    assert!((2..=30).contains(&first), "3d10 whole or half, got {first}");
    // The caster walks off; the cloud stays
    stand(&mut game, ysolde, 40, 3);
    set_level(&mut game, ysolde, "ACTIONS", 1);
    let mut again = offer(&game, ysolde, "call_down_lightning", "Call down lightning");
    again.insert("area".to_string(), strike(7, 3));
    accepted(take(&mut game, ysolde, "call_down_lightning", again));
    assert_eq!(saves_with(&game, "dex_save").len(), 2);
    assert_eq!(number(&game, ysolde, "ACTIONS"), 0);
    // A point far from the cloud is refused
    set_level(&mut game, ysolde, "ACTIONS", 1);
    let mut far = offer(&game, ysolde, "call_down_lightning", "Call down lightning");
    far.insert("area".to_string(), strike(7, 60));
    let outcome = take(&mut game, ysolde, "call_down_lightning", far);
    assert!(matches!(outcome, Outcome::Rejected { .. }), "{outcome:?}");
    assert_eq!(saves_with(&game, "dex_save").len(), 2);
}

/// "Each creature within 5 feet of that point" (SRD 5.2.1, Call Lightning) is
/// its caster too, by the first bolt and by those called down after it.
#[test]
fn call_lightning_strikes_its_caster_under_it() {
    let mut game = ysolde_game(1, "call_lightning");
    let ysolde = id(&game, "ysolde");
    stand(&mut game, ysolde, 7, 3);
    set_level(&mut game, ysolde, "HP_MAX", 500);
    set_level(&mut game, ysolde, "HP", 500);
    let struck = |game: &Game<MemoryStorage>| {
        game.event_log()
            .iter()
            .filter(|l| l.starts_with("Ysolde takes "))
            .count()
    };
    let mut given = offer(&game, ysolde, "call_lightning", "Call Lightning");
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    given.insert("storm".to_string(), Input::of(&Value::whole(0)));
    area_at(&mut given, 7, 3);
    accepted(take(&mut game, ysolde, "call_lightning", given));
    assert_eq!(struck(&game), 1);
    start(&mut game, ysolde, "calling_lightning");
    set_level(&mut game, ysolde, "ACTIONS", 1);
    let mut again = offer(&game, ysolde, "call_down_lightning", "Call down lightning");
    area_at(&mut again, 7, 3);
    accepted(take(&mut game, ysolde, "call_down_lightning", again));
    assert_eq!(struck(&game), 2);
}

/// "If you're outdoors in a storm when you cast this spell, ... the spell's
/// damage increases by 1d10": 4d10 at the 3rd level, the bolt it calls down
/// again too, and 5d10 from a 4th-level slot. The GM's word is asked for when
/// the storm is chosen. Without it, 3d10.
#[test]
fn call_lightning_in_a_storm_deals_a_die_more() {
    let strike = |x: i64, y: i64| Input::Area {
        area: Point::whole(x, y).unwrap(),
        shape: None,
        version: None,
    };
    let game = ysolde_game(1, "storm");
    let ysolde = id(&game, "ysolde");
    let asked = game
        .choosing(
            ysolde,
            "call_lightning",
            &offer(&game, ysolde, "call_lightning", "Call Lightning"),
            Answerer::Player,
        )
        .unwrap()
        .next
        .unwrap();
    assert_eq!(asked.name, "storm");
    assert!(
        asked
            .options
            .iter()
            .any(|o| o.ask.as_deref().is_some_and(|q| q.contains("storm"))),
        "choosing a storm asks the GM's word"
    );
    for (slot_level, storm, dice) in [(3, 1, 4), (4, 1, 5), (3, 0, 3)] {
        let mut game = ysolde_game(1, "storm");
        stand(&mut game, ysolde, 3, 3);
        let fourth = Edit::Set {
            entity: ysolde,
            attribute: "SLOTS".into(),
            value: Value::List(
                [4, 3, 2, 1, 0, 0, 0, 0, 0]
                    .iter()
                    .map(|n| Value::whole(*n))
                    .collect(),
            ),
        };
        game.edit(fourth, None).unwrap();
        let mut given = offer(&game, ysolde, "call_lightning", "Call Lightning");
        given.insert("level".to_string(), Input::of(&Value::whole(slot_level)));
        given.insert("storm".to_string(), Input::of(&Value::whole(storm)));
        given.insert("area".to_string(), strike(7, 3));
        accepted(take(&mut game, ysolde, "call_lightning", given));
        assert_eq!(number(&game, ysolde, "CALL_DICE"), dice);
        assert_eq!(last_roll(&game, "damage").notation, format!("{dice}d10"));
        set_level(&mut game, ysolde, "ACTIONS", 1);
        let mut again = offer(&game, ysolde, "call_down_lightning", "Call down lightning");
        again.insert("area".to_string(), strike(7, 3));
        accepted(take(&mut game, ysolde, "call_down_lightning", again));
        assert_eq!(last_roll(&game, "damage").notation, format!("{dice}d10"));
    }
}

/// Enlarge/Reduce (SRD 5.2.1): Enlarge gives "Advantage on Strength checks and
/// Strength saving throws", Reduce "Disadvantage" on them; "If the target is
/// an unwilling creature, it can make a Constitution saving throw". Brannoc
/// takes Enlarge with no save; an ogre, Reduced, saves, and when it fails has
/// Disadvantage on a Strength save.
#[test]
fn enlarge_reduce_changes_strength_tests_of_a_friend_and_of_a_foe_who_fails() {
    let mut game = ysolde_game(1, "enlarge");
    let (ysolde, brannoc) = (id(&game, "ysolde"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    let mut given = offer(&game, ysolde, "enlarge_reduce", "Enlarge/Reduce on Brannoc");
    given.insert(
        "effect".to_string(),
        Input::of(&Value::String("Enlarge".into())),
    );
    given.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, ysolde, "enlarge_reduce", given));
    assert!(has(&game, brannoc, "enlarged"));
    assert_eq!(level_of(&game, brannoc, "enlarged"), Some(2));
    assert!(
        saves_with(&game, "con_save").is_empty(),
        "a friend makes no save"
    );
    ask_for_save(&mut game, brannoc, "STR");
    assert_eq!(last_roll(&game, "str_save").notation, "2d20kh1");
    let mut reduced = false;
    for seed in 1..=60 {
        let mut game = ysolde_game(seed, "reduce");
        let ysolde = id(&game, "ysolde");
        let ogre = bring(&mut game, "ogre", 6, 5);
        let mut given = offer(&game, ysolde, "enlarge_reduce", "Enlarge/Reduce on ogre");
        given.insert(
            "effect".to_string(),
            Input::of(&Value::String("Reduce".into())),
        );
        given.insert("level".to_string(), Input::of(&Value::whole(2)));
        accepted(take(&mut game, ysolde, "enlarge_reduce", given));
        assert_eq!(saves_with(&game, "con_save").len(), 1);
        if has(&game, ogre, "reduced") {
            assert_eq!(level_of(&game, ogre, "reduced"), Some(2));
            ask_for_save(&mut game, ogre, "STR");
            assert_eq!(last_roll(&game, "str_save").notation, "2d20kl1");
            reduced = true;
            break;
        } else {
            assert!(!has(&game, ogre, "enlarged"));
        }
    }
    assert!(reduced, "no seed failed the save");
}

/// Beacon of Hope (SRD 5.2.1): "each target has Advantage on Wisdom saving
/// throws and Death Saving Throws, and regains the maximum number of Hit
/// Points possible from any healing." Ysolde lights it over Brannoc; Tamsin's
/// Cure Wounds (2d8 + 3 + 3 at the 1st level, so 22 at most) then gives him
/// 22 every time, and Wren, with no beacon, does not always get 22. The roll
/// says its dice were counted at their highest.
#[test]
fn beacon_of_hope_gives_the_most_healing_and_advantage_on_wisdom_saves() {
    let mut game = ysolde_game(1, "beacon");
    let (ysolde, brannoc) = (id(&game, "ysolde"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    let mut given = offer(&game, ysolde, "beacon_of_hope", "Beacon of Hope");
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    given.insert(
        "who".to_string(),
        Input::List(vec![Input::of(&Value::Entity(brannoc))]),
    );
    accepted(take(&mut game, ysolde, "beacon_of_hope", given));
    assert!(has(&game, brannoc, "beaconed"));
    ask_for_save(&mut game, brannoc, "WIS");
    assert_eq!(last_roll(&game, "wis_save").notation, "2d20kh1");
    let mut unmaximised = false;
    for seed in 1..=6 {
        let mut game = ysolde_game(seed, "beacon_heal");
        let (ysolde, tamsin, brannoc, ilse) = (
            id(&game, "ysolde"),
            id(&game, "tamsin"),
            id(&game, "brannoc"),
            id(&game, "ilse"),
        );
        let mut given = offer(&game, ysolde, "beacon_of_hope", "Beacon of Hope");
        given.insert("level".to_string(), Input::of(&Value::whole(3)));
        given.insert(
            "who".to_string(),
            Input::List(vec![Input::of(&Value::Entity(brannoc))]),
        );
        accepted(take(&mut game, ysolde, "beacon_of_hope", given));
        for who in [brannoc, ilse] {
            let low = Edit::Set {
                entity: who,
                attribute: "HP".into(),
                value: Value::whole(1),
            };
            game.edit(low, None).unwrap();
        }
        let cure = |game: &mut Game<MemoryStorage>, who: EntityId, name: &str| {
            set_level(game, tamsin, "SLOT_SPELL_LEFT", 1);
            set_level(game, tamsin, "ACTIONS", 1);
            let mut given = offer(
                game,
                tamsin,
                "cure_wounds",
                &format!("Cure Wounds on {name}"),
            );
            given.insert("level".to_string(), Input::of(&Value::whole(1)));
            accepted(take(game, tamsin, "cure_wounds", given));
            number(game, who, "HP") - 1
        };
        assert_eq!(cure(&mut game, brannoc, "Brannoc"), 22);
        let roll = last_roll(&game, "healing");
        assert_eq!(roll.total.to_string(), "22");
        let step = roll
            .steps
            .iter()
            .find(|s| s.kind.to_string() == "maximised")
            .expect("the roll says its dice were maximised");
        assert!(step.source.contains("beaconed"), "{}", step.source);
        let log = game.event_log();
        assert!(
            log.iter()
                .any(|l| l.starts_with("Tamsin rolls 2d8") && l.contains("counted at the most"))
                || roll.dice.iter().all(|d| d.maximised_from.is_none()),
            "{log:?}"
        );
        unmaximised |= cure(&mut game, ilse, "Ilse") != 22;
    }
    assert!(unmaximised, "a creature with no beacon always got the most");
}

/// Dispel Magic (SRD 5.2.1): "Any ongoing spell of level 3 or lower on the
/// target ends. For each ongoing spell of level 4 or higher on the target,
/// make an ability check using your spellcasting ability (DC 10 plus that
/// spell's level). On a success, the spell ends. ... You automatically end a
/// spell on the target if the spell's level is equal to or less than the
/// level of the spell slot you use." A status says its level, given the slot
/// its spell was cast with (a status's own `param`s). Ysolde lights Beacon of
/// Hope over Brannoc with a 3rd-level slot, and again, as one of level 5.
#[test]
fn dispel_magic_ends_the_spells_of_a_level_its_slot_reaches_and_checks_the_rest() {
    let slots = |game: &mut Game<MemoryStorage>, ysolde, list: [i64; 9]| {
        let set = Edit::Set {
            entity: ysolde,
            attribute: "SLOTS".into(),
            value: Value::List(list.iter().map(|n| Value::whole(*n)).collect()),
        };
        game.edit(set, None).unwrap();
        set_level(game, ysolde, "SLOT_SPELL_LEFT", 1);
        set_level(game, ysolde, "ACTIONS", 1);
    };
    let beacon = |game: &mut Game<MemoryStorage>, level: i64| {
        let (ysolde, brannoc) = (id(game, "ysolde"), id(game, "brannoc"));
        let mut given = offer(game, ysolde, "beacon_of_hope", "Beacon of Hope");
        given.insert("level".to_string(), Input::of(&Value::whole(level)));
        given.insert(
            "who".to_string(),
            Input::List(vec![Input::of(&Value::Entity(brannoc))]),
        );
        accepted(take(game, ysolde, "beacon_of_hope", given));
    };
    let dispel = |game: &mut Game<MemoryStorage>, level: i64| {
        let (ysolde, brannoc) = (id(game, "ysolde"), id(game, "brannoc"));
        let mut given = offer(game, ysolde, "dispel_magic", "Dispel Magic on Brannoc");
        given.insert("level".to_string(), Input::of(&Value::whole(level)));
        given.insert("target".to_string(), Input::of(&Value::Entity(brannoc)));
        accepted(take(game, ysolde, "dispel_magic", given));
    };
    // A 3rd-level spell goes with a 3rd-level slot, with no check
    let mut game = ysolde_game(1, "dispel_low");
    let (ysolde, brannoc) = (id(&game, "ysolde"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    beacon(&mut game, 3);
    assert!(has(&game, brannoc, "beaconed"));
    slots(&mut game, ysolde, [0, 0, 1, 0, 0, 0, 0, 0, 0]);
    dispel(&mut game, 3);
    assert!(!has(&game, brannoc, "beaconed"));
    // One cast with a 5th-level slot is a check against DC 15 by Charisma
    let (mut ended, mut held) = (false, false);
    for seed in 1..=40 {
        let mut game = ysolde_game(seed, "dispel_high");
        let (ysolde, brannoc) = (id(&game, "ysolde"), id(&game, "brannoc"));
        stand(&mut game, brannoc, 6, 4);
        slots(&mut game, ysolde, [0, 0, 0, 0, 1, 0, 0, 0, 0]);
        beacon(&mut game, 5);
        assert!(has(&game, brannoc, "beaconed"));
        slots(&mut game, ysolde, [0, 0, 1, 0, 0, 0, 0, 0, 0]);
        dispel(&mut game, 3);
        let check = last_roll(&game, "check");
        let total = check
            .parts
            .iter()
            .map(|p| p.total.to_string())
            .collect::<Vec<_>>();
        let beaconed = has(&game, brannoc, "beaconed");
        // 1d20 + the spellcasting modifier, against 10 + 5
        let natural: i64 = check.natural.to_string().parse().unwrap();
        assert_eq!(!beaconed, natural + 3 >= 15, "{natural} {total:?}");
        ended |= !beaconed;
        held |= beaconed;
        if ended && held {
            break;
        }
    }
    assert!(ended && held, "a check always went one way");
    // A slot of the 5th level ends it with no check
    let mut game = ysolde_game(2, "dispel_slot");
    let (ysolde, brannoc) = (id(&game, "ysolde"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    slots(&mut game, ysolde, [0, 0, 0, 0, 2, 0, 0, 0, 0]);
    beacon(&mut game, 5);
    slots(&mut game, ysolde, [0, 0, 0, 0, 1, 0, 0, 0, 0]);
    dispel(&mut game, 5);
    assert!(!has(&game, brannoc, "beaconed"));
}

/// Dispel Magic reaches a spell's status whichever way the spell started it:
/// the level the spell was cast at goes with the status a saving throw gave,
/// by name, as the event hands it on. Hold Person's own `held` (a spell of the
/// 2nd level), Charm Person's `charmed`, a condition every game gives and
/// which a spell gives with a level (1st), and Blindness/Deafness's own
/// `spell_blinded` (2nd) each end with a 3rd-level Dispel Magic. A `frightened`
/// no spell gave, as a dragon's Frightful Presence, has no level, so Dispel
/// Magic leaves it be, though the GM's own list still shows it.
#[test]
fn dispel_magic_reaches_a_status_a_saving_throw_gave_and_leaves_one_no_spell_gave() {
    let ysolde_with = YSOLDE.replace(
        "ray_of_enfeeblement, magic_weapon, enhance_ability, heat_metal, warding_bond, call_lightning, enlarge_reduce, beacon_of_hope",
        "hold_person, charm_person",
    );
    for (spell, label, status) in [
        ("hold_person", "Hold Person on bandit", "held"),
        ("charm_person", "Charm Person", "charmed"),
        ("blindness_deafness", "Blindness/Deafness", "spell_blinded"),
    ] {
        let mut ended = false;
        for seed in 1..=60 {
            let defs = crypt_defs_with(&ysolde_with, SEAT_YSOLDE, "dispel_by_save");
            let mut game = Game::create_seeded(
                defs,
                MemoryStorage::default(),
                Box::new(FixedClock(0)),
                seed,
            )
            .unwrap();
            let ysolde = id(&game, "ysolde");
            let bandit = bring(&mut game, "bandit", 7, 4);
            let action = if spell == "charm_person" {
                "cast_charm_person"
            } else {
                spell
            };
            let mut given = offer(&game, ysolde, action, label);
            given.insert("level".to_string(), Input::of(&Value::whole(2)));
            if spell == "blindness_deafness" {
                given.insert("which".to_string(), numbers(&[0]));
            }
            if spell == "hold_person" {
                given.insert("target".to_string(), Input::Entity(bandit));
            } else {
                given.insert(
                    "targets".to_string(),
                    Input::List(vec![Input::Entity(bandit)]),
                );
            }
            accepted(take(&mut game, ysolde, action, given));
            if !has(&game, bandit, status) {
                continue; // it saved
            }
            // The GM's own frightened, which no spell gave, has no level
            start(&mut game, bandit, "frightened");
            let set = Edit::Set {
                entity: ysolde,
                attribute: "SLOTS".into(),
                value: Value::List(
                    [0, 0, 1, 0, 0, 0, 0, 0, 0]
                        .iter()
                        .map(|n| Value::whole(*n))
                        .collect(),
                ),
            };
            game.edit(set, None).unwrap();
            set_level(&mut game, ysolde, "SLOT_SPELL_LEFT", 1);
            set_level(&mut game, ysolde, "ACTIONS", 1);
            let mut dispel = offer(&game, ysolde, "dispel_magic", "Dispel Magic on bandit");
            dispel.insert("level".to_string(), Input::of(&Value::whole(3)));
            dispel.insert("target".to_string(), Input::Entity(bandit));
            accepted(take(&mut game, ysolde, "dispel_magic", dispel));
            assert!(!has(&game, bandit, status), "{spell}: {status} held");
            if spell == "hold_person" {
                assert!(!has(&game, bandit, "paralyzed"), "the hold ends both");
            }
            assert!(has(&game, bandit, "frightened"), "{spell}: no level");
            ended = true;
            break;
        }
        assert!(ended, "{spell} was always saved against");
    }
}

/// Hold Person cast with a 5th-level slot is a spell of the 5th level to Dispel
/// Magic: a 3rd-level slot does not end it of itself, and the caster checks
/// with her spellcasting ability against 10 plus 5, as a status with a level
/// given by a saving throw's event is read as one given by an action is.
#[test]
fn dispel_magic_checks_for_a_hold_person_cast_with_a_higher_slot() {
    let ysolde_with = YSOLDE.replace(
        "ray_of_enfeeblement, magic_weapon, enhance_ability, heat_metal, warding_bond, call_lightning, enlarge_reduce, beacon_of_hope",
        "hold_person",
    );
    let slots = |game: &mut Game<MemoryStorage>, ysolde, list: [i64; 9]| {
        let set = Edit::Set {
            entity: ysolde,
            attribute: "SLOTS".into(),
            value: Value::List(list.iter().map(|n| Value::whole(*n)).collect()),
        };
        game.edit(set, None).unwrap();
        set_level(game, ysolde, "SLOT_SPELL_LEFT", 1);
        set_level(game, ysolde, "ACTIONS", 1);
    };
    let (mut ended, mut held) = (false, false);
    for seed in 1..=80 {
        let defs = crypt_defs_with(&ysolde_with, SEAT_YSOLDE, "dispel_hold_high");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let ysolde = id(&game, "ysolde");
        let bandit = bring(&mut game, "bandit", 7, 4);
        slots(&mut game, ysolde, [0, 0, 0, 0, 1, 0, 0, 0, 0]);
        let mut given = offer(&game, ysolde, "hold_person", "Hold Person on bandit");
        given.insert("level".to_string(), Input::of(&Value::whole(5)));
        given.insert("target".to_string(), Input::Entity(bandit));
        accepted(take(&mut game, ysolde, "hold_person", given));
        if !has(&game, bandit, "held") {
            continue; // it saved
        }
        slots(&mut game, ysolde, [0, 0, 1, 0, 0, 0, 0, 0, 0]);
        let mut dispel = offer(&game, ysolde, "dispel_magic", "Dispel Magic on bandit");
        dispel.insert("level".to_string(), Input::of(&Value::whole(3)));
        dispel.insert("target".to_string(), Input::Entity(bandit));
        accepted(take(&mut game, ysolde, "dispel_magic", dispel));
        let check = last_roll(&game, "check");
        let natural: i64 = check.natural.to_string().parse().unwrap();
        let still_held = has(&game, bandit, "held");
        // 1d20 + the spellcasting modifier of 3, against 10 + 5
        assert_eq!(!still_held, natural + 3 >= 15, "{natural}");
        ended |= !still_held;
        held |= still_held;
        if ended && held {
            break;
        }
    }
    assert!(ended && held, "a check always went one way");
}

/// A bond shares damage taken by a saving throw too: a bolt of Call Lightning
/// on bonded Brannoc, resisted by the bond, costs Ysolde what it cost him.
#[test]
fn a_bond_shares_the_damage_of_a_spell_save_too() {
    let mut game = ysolde_game(3, "probe");
    let (ysolde, brannoc) = (id(&game, "ysolde"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 6, 4);
    let mut given = offer(&game, ysolde, "warding_bond", "Warding Bond on Brannoc");
    given.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, ysolde, "warding_bond", given));
    stand(&mut game, ysolde, 12, 4);
    set_level(&mut game, ysolde, "SLOT_SPELL_LEFT", 1);
    set_level(&mut game, ysolde, "ACTIONS", 1);
    let (b, y) = (number(&game, brannoc, "HP"), number(&game, ysolde, "HP"));
    let mut c = offer(&game, ysolde, "call_lightning", "Call Lightning");
    c.insert("level".to_string(), Input::of(&Value::whole(3)));
    c.insert("storm".to_string(), Input::of(&Value::whole(0)));
    c.insert(
        "area".to_string(),
        Input::Area {
            area: Point::whole(6, 4).unwrap(),
            shape: None,
            version: None,
        },
    );
    accepted(take(&mut game, ysolde, "call_lightning", c));
    let (lost_b, lost_y) = (
        b - number(&game, brannoc, "HP"),
        y - number(&game, ysolde, "HP"),
    );
    assert!(lost_b > 0, "the bolt hurt Brannoc");
    assert_eq!(lost_b, lost_y);
    // The +1 to saving throws is a number, and a save rolls with it
    ask_for_save(&mut game, brannoc, "WIS");
}

/// Two creatures bonded to each other: Ysolde bonds Yvain, and Yvain bonds
/// Ysolde. Damage a bond passes on is not passed on again by a bond, or one
/// blow would go back and forth until the tick halts. Ysolde is hit for 20
/// slashing: she takes half (Resistance), and Yvain the same, once; Yvain,
/// resistant too, takes no more.
#[test]
fn warding_bonds_bonded_to_each_other_pass_damage_on_once() {
    let yvain = YSOLDE
        .replace("ysolde", "yvain")
        .replace("Ysolde", "Yvain")
        .replace("point(6, 3)", "point(6, 4)");
    let more = format!("{YSOLDE}{yvain}");
    let seats = (
        SEAT_YSOLDE.0,
        "players            = [brannoc, wren, ilse, tamsin, novice, ysolde, yvain]",
    );
    let defs = crypt_defs_with(&more, seats, "bonds_both_ways");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let (ysolde, yvain) = (id(&game, "ysolde"), id(&game, "yvain"));
    for (caster, other) in [(ysolde, "Yvain"), (yvain, "Ysolde")] {
        let mut given = offer(
            &game,
            caster,
            "warding_bond",
            &format!("Warding Bond on {other}"),
        );
        given.insert("level".to_string(), Input::of(&Value::whole(2)));
        accepted(take(&mut game, caster, "warding_bond", given));
    }
    assert!(has(&game, ysolde, "bonded") && has(&game, yvain, "bonded"));
    let (a, b) = (number(&game, ysolde, "HP"), number(&game, yvain, "HP"));
    let blow = BTreeMap::from([
        ("dice".to_string(), Value::String("20".into())),
        ("kind".to_string(), Value::String("slashing".into())),
    ]);
    accepted(game.run_command("deal_damage", &[ysolde], blow).unwrap());
    assert_eq!(a - number(&game, ysolde, "HP"), 10);
    assert_eq!(b - number(&game, yvain, "HP"), 10);
}

/// Ray of Enfeeblement (SRD 5.2.1): on a failed Constitution save "the target
/// has Disadvantage on Strength-based D20 Tests for the duration. During that
/// time, it also subtracts 1d8 from all its damage rolls". A goblin's
/// scimitar is a finesse weapon it uses with Dexterity, so its attack is no
/// Strength-based test; an ogre's javelin, +6 from Strength 19 and a +2
/// Proficiency Bonus, is. "On a successful save, the target has Disadvantage
/// on the next attack roll it makes until the start of your next turn."
#[test]
fn ray_of_enfeeblement_weakens_strength_and_damage_or_the_next_attack() {
    let (mut failed, mut saved) = (false, false);
    for seed in 1..=80 {
        let mut game = ysolde_game(seed, "enfeeble");
        let (ysolde, brannoc) = (id(&game, "ysolde"), id(&game, "brannoc"));
        let ogre = bring(&mut game, "ogre", 6, 5);
        stand(&mut game, brannoc, 6, 4);
        set_level(&mut game, brannoc, "HP_MAX", 200);
        set_level(&mut game, brannoc, "HP", 200);
        let mut given = offer(
            &game,
            ysolde,
            "ray_of_enfeeblement",
            "Ray of Enfeeblement at ogre",
        );
        given.insert("level".to_string(), Input::of(&Value::whole(2)));
        accepted(take(&mut game, ysolde, "ray_of_enfeeblement", given));
        assert_eq!(slot(&game, ysolde, 2), 2);
        let ogre_attacks = |game: &mut Game<MemoryStorage>| {
            set_level(game, ogre, "ACTIONS", 1);
            let options = game.actions_for(ogre);
            let javelin = options
                .iter()
                .find(|o| {
                    o.unavailable.is_none()
                        && o.label.contains("Brannoc")
                        && o.label.contains("Javelin")
                })
                .unwrap_or_else(|| {
                    panic!("{:?}", options.iter().map(|o| &o.label).collect::<Vec<_>>())
                });
            let mut outcome = game
                .submit_as(Some(ogre), &javelin.action, &javelin.inputs, Answerer::Gm)
                .unwrap();
            while matches!(outcome, Outcome::Waiting { .. }) {
                outcome = game.answer(false, Answerer::Gm).unwrap();
            }
            accepted(outcome);
            last_roll(game, "attack")
        };
        if has(&game, ogre, "enfeebled") {
            assert!(!has(&game, ysolde, "enfeebled"));
            // Concentration holds it
            assert!(
                labels(&game, ysolde, "end_sustain")
                    .iter()
                    .any(|l| l.contains("Ray of Enfeeblement")),
                "{:?}",
                labels(&game, ysolde, "end_sustain")
            );
            let attack = ogre_attacks(&mut game);
            assert!(
                attack.tags.iter().any(|t| t == "str_attack"),
                "{:?}",
                attack.tags
            );
            assert_eq!(attack.flags.get("disadvantage").copied(), Some(1));
            // A Strength save has Disadvantage too
            ask_for_save(&mut game, ogre, "STR");
            assert_eq!(last_roll(&game, "str_save").notation, "2d20kl1");
            ask_for_save(&mut game, ogre, "DEX");
            assert_eq!(last_roll(&game, "dex_save").notation, "1d20");
            // Each damage roll it makes has 1d8 less
            for _ in 0..20 {
                if number(&game, brannoc, "HP") < 200 {
                    break;
                }
                ogre_attacks(&mut game);
            }
            if number(&game, brannoc, "HP") < 200 {
                let damage = last_roll(&game, "damage");
                assert!(
                    damage.parts.iter().any(|p| p.dice == "-1d8"),
                    "{:?}",
                    damage.parts
                );
                failed = true;
            }
            // Its turn ends: it saves again, against her DC
            accepted(game.set_encounter(true, Some(vec![ysolde, ogre])).unwrap());
            let saves = saves_with(&game, "con_save").len();
            while saves_with(&game, "con_save").len() == saves {
                next_turn(&mut game);
            }
            if last_roll(&game, "con_save").succeeded.unwrap() {
                assert!(!has(&game, ogre, "enfeebled"));
            }
        } else {
            // It saved: Disadvantage on its next attack alone
            assert!(has(&game, ogre, "enfeeble_glanced"));
            let first = ogre_attacks(&mut game);
            assert_eq!(first.flags.get("disadvantage").copied(), Some(1));
            assert!(!has(&game, ogre, "enfeeble_glanced"));
            let second = ogre_attacks(&mut game);
            assert_eq!(second.flags.get("disadvantage").copied().unwrap_or(0), 0);
            saved = true;
        }
        if failed && saved {
            return;
        }
    }
    panic!("failed {failed}, saved {saved}");
}

/// "You touch a nonmagical weapon": it need not be in a hand. Wren's shortbow
/// is in her pack, and her dagger, once dropped, lies on the floor within
/// Ysolde's reach; each takes the spell, and the first ends when the second
/// is touched, as "the spell ends early if you cast it again". One out of
/// reach is not offered.
#[test]
fn magic_weapon_touches_a_weapon_in_a_pack_or_on_the_ground() {
    let mut game = ysolde_game(1, "magic_weapon_pack");
    let (ysolde, wren) = (id(&game, "ysolde"), id(&game, "wren"));
    let (bow, dagger) = (id(&game, "wren_bow"), id(&game, "wren_dagger"));
    stand(&mut game, wren, 5, 3);
    let mut given = offer(&game, ysolde, "magic_weapon", "Magic Weapon on Wren's");
    given.insert("weapon".to_string(), Input::Entity(bow));
    given.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, ysolde, "magic_weapon", given));
    assert!(has(&game, bow, "magic_weaponed"), "a weapon in her pack");
    assert_eq!(number(&game, bow, "BONUS"), 1);
    // Dropped, it lies where she stands
    let drop = offer(&game, wren, "drop", "Drop Dagger");
    accepted(take(&mut game, wren, "drop", drop));
    set_level(&mut game, ysolde, "BONUS_ACTIONS", 1);
    set_level(&mut game, ysolde, "SLOT_SPELL_LEFT", 1);
    let mut ground = offer(
        &game,
        ysolde,
        "magic_weapon_ground",
        "Magic Weapon on the Dagger on the ground",
    );
    ground.insert("weapon".to_string(), Input::Entity(dagger));
    ground.insert("level".to_string(), Input::of(&Value::whole(3)));
    accepted(take(&mut game, ysolde, "magic_weapon_ground", ground));
    assert!(has(&game, dagger, "magic_weaponed"));
    assert_eq!(number(&game, dagger, "BONUS"), 2);
    assert!(
        !has(&game, bow, "magic_weaponed"),
        "cast again, the first ends"
    );
    // Out of reach, it is not offered
    stand(&mut game, ysolde, 14, 8);
    assert!(
        labels(&game, ysolde, "magic_weapon_ground").is_empty(),
        "{:?}",
        labels(&game, ysolde, "magic_weapon_ground")
    );
}

/// A goblin's scimitar, used with Dexterity, is no Strength-based attack, so
/// Ray of Enfeeblement leaves its roll alone, and takes 1d8 from its damage.
#[test]
fn ray_of_enfeeblement_leaves_a_dexterity_attack_alone() {
    for seed in 1..=80 {
        let mut game = ysolde_game(seed, "enfeeble_dex");
        let (ysolde, brannoc, goblin) = (
            id(&game, "ysolde"),
            id(&game, "brannoc"),
            id(&game, "goblin_1"),
        );
        stand(&mut game, goblin, 6, 5);
        stand(&mut game, brannoc, 6, 6);
        let mut given = offer(
            &game,
            ysolde,
            "ray_of_enfeeblement",
            "Ray of Enfeeblement at Goblin",
        );
        given.insert("level".to_string(), Input::of(&Value::whole(2)));
        accepted(take(&mut game, ysolde, "ray_of_enfeeblement", given));
        if !has(&game, goblin, "enfeebled") {
            continue;
        }
        strike(&mut game, goblin, "Brannoc");
        let attack = last_roll(&game, "attack");
        assert!(
            !attack.tags.iter().any(|t| t == "str_attack"),
            "{:?}",
            attack.tags
        );
        assert_eq!(attack.flags.get("disadvantage").copied().unwrap_or(0), 0);
        return;
    }
    panic!("the goblin always saved");
}

/// Magic Weapon (SRD 5.2.1): a nonmagical weapon touched "becomes a magic
/// weapon with a +1 bonus to attack rolls and damage rolls", +2 with a level
/// 3 to 5 slot, as a Bonus Action, and "The spell ends early if you cast it
/// again". Brannoc's longsword is already a magic one, so it is not offered.
#[test]
fn magic_weapon_adds_to_attack_and_damage_and_ends_when_cast_again() {
    let mut game = ysolde_game(1, "magic_weapon");
    let (ysolde, brannoc, wren) = (id(&game, "ysolde"), id(&game, "brannoc"), id(&game, "wren"));
    let (shortsword, dagger) = (id(&game, "wren_sword"), id(&game, "wren_dagger"));
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, wren, 5, 3);
    let offered = labels(&game, ysolde, "magic_weapon");
    assert!(
        offered
            .iter()
            .all(|l| !l.starts_with("Magic Weapon on Brannoc")),
        "{offered:?}"
    );
    let goblin = id(&game, "goblin_1");
    stand(&mut game, goblin, 5, 2);
    set_level(&mut game, goblin, "HP_MAX", 200);
    set_level(&mut game, goblin, "HP", 200);
    let attack_label = |game: &Game<MemoryStorage>| {
        game.actions_for(wren)
            .into_iter()
            .find(|o| o.action == "attack")
            .map(|o| o.label)
            .unwrap()
    };
    let before = attack_label(&game);
    let mut given = offer(&game, ysolde, "magic_weapon", "Magic Weapon on Wren's");
    given.insert("weapon".to_string(), Input::Entity(shortsword));
    given.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, ysolde, "magic_weapon", given));
    assert_eq!(number(&game, ysolde, "BONUS_ACTIONS"), 0, "a bonus action");
    assert_eq!(slot(&game, ysolde, 2), 2);
    assert_eq!(number(&game, shortsword, "BONUS"), 1);
    assert!(has(&game, shortsword, "magic_weaponed"));
    let bonus = |label: &str| -> i64 {
        let at = label.rfind("(+").unwrap() + 2;
        label[at..]
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    assert_eq!(
        bonus(&attack_label(&game)),
        bonus(&before) + 1,
        "{}",
        attack_label(&game)
    );
    // Its damage has the bonus too: the shortsword's bonus part is Wren's
    // Dexterity modifier and 1
    let dex = number(&game, wren, "DEX_MOD");
    for _ in 0..20 {
        strike(&mut game, wren, "Goblin warrior");
        set_level(&mut game, wren, "ACTIONS", 1);
        if number(&game, goblin, "HP") < 200 {
            break;
        }
    }
    assert!(number(&game, goblin, "HP") < 200);
    let damage = last_roll(&game, "damage");
    let part = damage.parts.iter().find(|p| p.name == "bonus").unwrap();
    assert_eq!(
        part.total,
        charming_rpg_dsl::decimal::Decimal::from_int(dex + 1).unwrap(),
        "{:?}",
        damage.parts
    );
    // Cast again, on her dagger at the 3rd level: +2, and the first ends
    set_level(&mut game, ysolde, "BONUS_ACTIONS", 1);
    set_level(&mut game, ysolde, "SLOT_SPELL_LEFT", 1);
    let mut again = offer(&game, ysolde, "magic_weapon", "Magic Weapon on Wren's");
    again.insert("weapon".to_string(), Input::Entity(dagger));
    again.insert("level".to_string(), Input::of(&Value::whole(3)));
    accepted(take(&mut game, ysolde, "magic_weapon", again));
    assert_eq!(number(&game, dagger, "BONUS"), 2);
    assert!(!has(&game, shortsword, "magic_weaponed"));
    assert_eq!(number(&game, shortsword, "BONUS"), 0);
    assert_eq!(bonus(&attack_label(&game)), bonus(&before));
}

/// Enhance Ability (SRD 5.2.1): the target "has Advantage on ability checks
/// using the chosen ability", one more creature for each slot level above the
/// 2nd, "a different ability for each target", while she concentrates.
/// Initiative is a Dexterity check.
#[test]
fn enhance_ability_gives_advantage_on_checks_of_the_ability_chosen_for_each() {
    let mut game = ysolde_game(1, "enhance");
    let (ysolde, brannoc, wren) = (id(&game, "ysolde"), id(&game, "brannoc"), id(&game, "wren"));
    stand(&mut game, brannoc, 6, 4);
    stand(&mut game, wren, 5, 3);
    let mut given = offer(
        &game,
        ysolde,
        "enhance_ability",
        "Enhance Ability at 3rd level (1 more creature)",
    );
    given.insert(
        "who".to_string(),
        Input::List(vec![Input::Entity(brannoc), Input::Entity(wren)]),
    );
    // Brannoc's Strength (0), Wren's Wisdom (5 + 3)
    given.insert("abilities".to_string(), numbers(&[0, 8]));
    accepted(take(&mut game, ysolde, "enhance_ability", given));
    assert_eq!(slot(&game, ysolde, 3), 1);
    assert!(has(&game, brannoc, "enhanced_strength"));
    assert!(has(&game, wren, "enhanced_wisdom"));
    assert_eq!(level_of(&game, wren, "enhanced_wisdom"), Some(3));
    let check = |game: &mut Game<MemoryStorage>, who: EntityId, ability: &str| {
        let args = BTreeMap::from([
            ("ability".to_string(), Value::String(ability.into())),
            ("dc".to_string(), Value::whole(10)),
        ]);
        let mut outcome = ask_and_answer(game, "check", who, args);
        // Brannoc's Tactical Mind, asked on a failure, is turned down
        while matches!(outcome, Outcome::Waiting { .. }) {
            outcome = game.answer(false, Answerer::Player).unwrap();
        }
        accepted(outcome);
        last_roll(game, "check").notation
    };
    assert_eq!(check(&mut game, brannoc, "STR"), "2d20kh1");
    assert_eq!(check(&mut game, brannoc, "WIS"), "1d20");
    assert_eq!(check(&mut game, wren, "WIS"), "2d20kh1");
    assert_eq!(check(&mut game, wren, "STR"), "1d20");
    // It ends as concentration does
    let stop = offer(&game, ysolde, "end_sustain", "Stop Concentrating");
    accepted(take(&mut game, ysolde, "end_sustain", stop));
    assert!(!has(&game, brannoc, "enhanced_strength"));
    assert!(!has(&game, wren, "enhanced_wisdom"));
    assert_eq!(check(&mut game, brannoc, "STR"), "1d20");
}

/// Brannoc as a paladin of the crypt with these spells and slots, beside a
/// goblin, by seed.
fn paladin_with(spells: &str, slots: &str, name: &str) -> impl Fn(u64) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(
        "",
        (
            "entity \"brannoc\" {\n  type          = character",
            &format!(
                "entity \"brannoc\" {{\n  type          = character\n  PALADIN_LEVEL = 5\n  SLOTS         = {slots}\n  abilities     = [{spells}]"
            ),
        ),
        name,
    );
    move |seed| {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let brannoc = id(&game, "brannoc");
        stand(&mut game, brannoc, 6, 3);
        game
    }
}

/// Shining Smite (SRD 5.2.1): as a melee weapon hits, a slot of the 2nd level
/// or higher for 2d6 radiant more, and 1d6 more a slot level above the 2nd, a
/// part of the hit; "Until the spell ends, the target sheds Bright Light in a
/// 5-foot radius, attack rolls against it have Advantage, and it can't
/// benefit from the Invisible condition", while Brannoc concentrates.
#[test]
fn shining_smite_lights_a_hit_and_gives_advantage_against_it() {
    let game_of = paladin_with(
        "shining_smite",
        "[4, 2, 0, 0, 0, 0, 0, 0, 0]",
        "shining_smite",
    );
    for seed in 1..=30 {
        let mut game = game_of(seed);
        let (brannoc, goblin, wren) = (
            id(&game, "brannoc"),
            id(&game, "goblin_1"),
            id(&game, "wren"),
        );
        set_level(&mut game, goblin, "HP_MAX", 100);
        set_level(&mut game, goblin, "HP", 100);
        let asked = std::cell::RefCell::new(Vec::new());
        let level = |question: &str| {
            asked.borrow_mut().push(question.to_string());
            question
                .starts_with("Shining Smite on Goblin")
                .then(|| Inputs::from([("level".to_string(), Input::of(&Value::whole(2)))]))
        };
        if !brannoc_attacks(&mut game, level) {
            continue;
        }
        assert!(
            asked
                .borrow()
                .iter()
                .any(|q| q.starts_with("Shining Smite on Goblin")),
            "{:?}",
            asked.borrow()
        );
        assert_eq!(slot(&game, brannoc, 2), 1);
        assert_eq!(slot(&game, brannoc, 1), 4);
        let taken = damage_taken(&game);
        assert_eq!(taken.len(), 1, "one hit: {taken:?}");
        assert!(taken[0].contains("roll_tag.radiant"), "{taken:?}");
        let shine = part_of(&game, "damage", "shining_smite");
        assert!((2..=24).contains(&shine), "{shine}");
        assert!(has(&game, goblin, "shining"));
        // Attacks against it have Advantage
        stand(&mut game, wren, 7, 3);
        stand(&mut game, goblin, 7, 4);
        strike(&mut game, wren, "Goblin warrior");
        assert_eq!(
            last_roll(&game, "attack").flags.get("advantage").copied(),
            Some(1)
        );
        // Invisible, it is still seen: its attacks have no Advantage
        start(&mut game, goblin, "invisible");
        strike(&mut game, goblin, "Wren");
        assert_eq!(
            last_roll(&game, "attack")
                .flags
                .get("advantage")
                .copied()
                .unwrap_or(0),
            0
        );
        // It goes with Brannoc's concentration
        let stop = offer(&game, brannoc, "end_sustain", "Stop Concentrating");
        accepted(take(&mut game, brannoc, "end_sustain", stop));
        assert!(!has(&game, goblin, "shining"));
        return;
    }
    panic!("Brannoc never hit");
}

/// Ensnaring Strike (SRD 5.2.1): as a weapon hits, the target makes a
/// Strength save or is Restrained while the caster concentrates, taking 1d6
/// piercing as each of its turns starts, 1d6 more a slot level above the 1st;
/// it, or a creature within its reach, can take an action for a Strength
/// (Athletics) check against the spell save DC to end it.
#[test]
fn ensnaring_strike_restrains_and_pierces_until_torn_free() {
    let game_of = paladin_with(
        "ensnaring_strike",
        "[4, 2, 0, 0, 0, 0, 0, 0, 0]",
        "ensnaring_strike",
    );
    for seed in 1..=60 {
        let mut game = game_of(seed);
        let (brannoc, goblin) = (id(&game, "brannoc"), id(&game, "goblin_1"));
        set_level(&mut game, goblin, "HP_MAX", 100);
        set_level(&mut game, goblin, "HP", 100);
        let level = |question: &str| {
            question
                .starts_with("Ensnaring Strike on Goblin")
                .then(|| Inputs::from([("level".to_string(), Input::of(&Value::whole(2)))]))
        };
        if !brannoc_attacks(&mut game, level) {
            continue;
        }
        assert_eq!(slot(&game, brannoc, 2), 1);
        assert_eq!(saves_with(&game, "str_save").len(), 1);
        if !has(&game, goblin, "ensnared") {
            assert!(!has(&game, goblin, "restrained"));
            continue;
        }
        assert!(has(&game, goblin, "restrained"));
        // Its turn starts: 2d6 piercing, from a 2nd-level slot
        let hp = number(&game, goblin, "HP");
        accepted(
            game.set_encounter(true, Some(vec![brannoc, goblin]))
                .unwrap(),
        );
        while number(&game, goblin, "HP") == hp {
            next_turn(&mut game);
        }
        let pierced = hp - number(&game, goblin, "HP");
        assert!((2..=12).contains(&pierced), "{pierced}");
        // It tears at the vines until it is free
        for _ in 0..30 {
            if !has(&game, goblin, "ensnared") {
                break;
            }
            set_level(&mut game, goblin, "ACTIONS", 1);
            let tear = offer(&game, goblin, "tear_vines", "Tear free of the vines");
            accepted(take(&mut game, goblin, "tear_vines", tear));
        }
        assert!(!has(&game, goblin, "ensnared"));
        assert!(!has(&game, goblin, "restrained"));
        assert_eq!(last_roll(&game, "check").succeeded, Some(true));
        let log = said(&game);
        assert!(
            log.iter()
                .any(|m| m.starts_with("Goblin warrior is caught in the vines")),
            "{log:?}"
        );
        assert!(
            log.iter()
                .any(|m| m.starts_with("Goblin warrior pulls at the vines:")
                    && m.ends_with("They give way.")),
            "{log:?}"
        );
        return;
    }
    panic!("never saw the goblin caught");
}

/// How long two spells last (SRD 5.2.1): Call Lightning's cloud "up to 10
/// minutes", and Dragon's Breath "up to 1 minute", a round being 6 seconds.
#[test]
fn call_lightning_lasts_ten_minutes_and_dragons_breath_one() {
    let mut game = ysolde_game(1, "call_lightning");
    let ysolde = id(&game, "ysolde");
    stand(&mut game, ysolde, 3, 3);
    let mut given = offer(&game, ysolde, "call_lightning", "Call Lightning");
    given.insert("level".to_string(), Input::of(&Value::whole(3)));
    given.insert("storm".to_string(), Input::of(&Value::whole(0)));
    let area = Input::Area {
        area: Point::whole(9, 3).unwrap(),
        shape: None,
        version: None,
    };
    given.insert("area".to_string(), area);
    accepted(take(&mut game, ysolde, "call_lightning", given));
    accepted(game.advance_time_sure(99).unwrap());
    assert!(has(&game, ysolde, "calling_lightning"));
    accepted(game.advance_time_sure(1).unwrap());
    assert!(!has(&game, ysolde, "calling_lightning"));

    let mut game = pell_game(2, "dragons_breath");
    let (pell, brannoc) = (id(&game, "pell"), id(&game, "brannoc"));
    stand(&mut game, brannoc, 5, 3);
    let mut cast = offer(&game, pell, "dragons_breath", "Dragon's Breath");
    cast.insert("target".to_string(), Input::Entity(brannoc));
    cast.insert("kind".to_string(), Input::of(&Value::String("fire".into())));
    cast.insert("level".to_string(), Input::of(&Value::whole(2)));
    accepted(take(&mut game, pell, "dragons_breath", cast));
    accepted(game.advance_time_sure(9).unwrap());
    assert!(has(&game, brannoc, "dragons_breath"));
    accepted(game.advance_time_sure(1).unwrap());
    assert!(!has(&game, brannoc, "dragons_breath"));
}

/// Ensnaring Strike (SRD 5.2.1): the save is against the caster's spell save
/// DC, by the Wisdom a ranger's spell is cast with, though the Intelligence is
/// better.
#[test]
fn ensnaring_strikes_save_is_against_the_ability_it_is_cast_with() {
    let game_of = paladin_with(
        "ensnaring_strike",
        "[4, 2, 0, 0, 0, 0, 0, 0, 0]",
        "ensnaring_dc",
    );
    for seed in 1..=30 {
        let mut game = game_of(seed);
        let brannoc = id(&game, "brannoc");
        set_level(&mut game, brannoc, "INT_BASE", 18);
        set_level(&mut game, brannoc, "WIS_BASE", 8);
        let dc = 8 + number(&game, brannoc, "PROF") + number(&game, brannoc, "WIS_MOD");
        let level = |question: &str| {
            question
                .starts_with("Ensnaring Strike on Goblin")
                .then(|| Inputs::from([("level".to_string(), Input::of(&Value::whole(1)))]))
        };
        if !brannoc_attacks(&mut game, level) || saves_with(&game, "str_save").is_empty() {
            continue;
        }
        let log = said(&game);
        // Caught in the vines, or free as they shrivel away
        let line = log
            .iter()
            .find(|l| l.contains("vines") && l.contains("against"))
            .unwrap();
        assert!(line.contains(&format!("against {dc}")), "{line}, not {dc}");
        return;
    }
    panic!("Brannoc never hit");
}

/// Vampiric Touch (SRD 5.2.1): on a hit, 3d6 Necrotic damage, "and you regain
/// Hit Points equal to half the amount of Necrotic damage dealt. Until the
/// spell ends, you can make the attack again on each of your turns as a Magic
/// action", with no slot.
#[test]
fn vampiric_touch_heals_half_and_touches_again_each_turn() {
    let (mut first, mut later, mut resisted) = (false, false, false);
    for seed in 1..=60 {
        let mut game = pell_game(seed, "vampiric");
        let (pell, goblin) = (id(&game, "pell"), id(&game, "goblin_1"));
        stand(&mut game, goblin, 5, 3);
        for (who, attribute, value) in [
            (goblin, "HP_MAX", 200),
            (goblin, "HP", 200),
            (pell, "HP_MAX", 200),
            (pell, "HP", 50),
        ] {
            set_level(&mut game, who, attribute, value);
        }
        // Half of what is dealt, which Resistance has halved already
        if seed % 2 == 0 {
            let resist = Edit::Set {
                entity: goblin,
                attribute: "RESIST_BASE".into(),
                value: Value::List(vec![Value::String("necrotic".into())]),
            };
            game.edit(resist, None).unwrap();
        }
        assert!(labels(&game, pell, "vampiric_touch_again").is_empty());
        let mut cast = offer(&game, pell, "vampiric_touch", "Vampiric Touch at");
        cast.insert("level".to_string(), Input::of(&Value::whole(3)));
        cast.insert("target".to_string(), Input::Entity(goblin));
        accepted(take(&mut game, pell, "vampiric_touch", cast));
        assert_eq!(slot(&game, pell, 3), 1);
        assert!(has(&game, pell, "vampiric_touch"), "hit or miss");
        // What it dealt since, and what Pell gained by it
        let fed = |game: &Game<MemoryStorage>, hp: i64, own: i64| {
            let (dealt, gained) = (
                hp - number(game, goblin, "HP"),
                number(game, pell, "HP") - own,
            );
            assert_eq!(gained, dealt / 2, "{dealt} dealt");
            if dealt > 0 {
                let rolled: i64 = last_roll(game, "damage").total.to_string().parse().unwrap();
                assert_eq!(dealt, if seed % 2 == 0 { rolled / 2 } else { rolled });
            }
            dealt > 0
        };
        if fed(&game, 200, 50) {
            assert!(["3d6", "6d6"].contains(&dice_of(&game, "damage", "dice").as_str()));
            first = true;
        }

        set_level(&mut game, pell, "ACTIONS", 1);
        let (hp, own) = (number(&game, goblin, "HP"), number(&game, pell, "HP"));
        let mut again = offer(&game, pell, "vampiric_touch_again", "Vampiric Touch again");
        again.insert("target".to_string(), Input::Entity(goblin));
        accepted(take(&mut game, pell, "vampiric_touch_again", again));
        assert_eq!(number(&game, pell, "ACTIONS"), 0, "a Magic action");
        assert_eq!(slot(&game, pell, 3), 1, "no slot");
        if fed(&game, hp, own) {
            later = true;
            resisted |= seed % 2 == 0;
        }
        if first && later && resisted {
            return;
        }
    }
    panic!("it never hit: {first} {later} {resisted}");
}
