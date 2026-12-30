//! Spells of the 4th level and above which put a creature through nightmares
//! or death: Phantasmal Killer and Finger of Death (each played for a monster
//! too, in fifth_gm/casting.rs), Power Word Stun and Power Word Kill; and
//! those whose condition a save ends: Hold Monster, Sunburst and Weird. Magic
//! Resistance counts on each save of Hold Person and Sleep.

use super::*;

/// Vesper, a sorcerer of the 17th level with a slot for each of these spells,
/// in a seat of her own. Her spell save DC is 8 + 6 + 5 = 19.
const VESPER: &str = r#"
entity "vesper" {
  type         = character
  name         = "Vesper"
  location     = crypt
  at           = point(6, 3)
  CHA_BASE     = 20
  LEVEL        = 17
  SORCERER_LEVEL = 17
  SLOTS        = [4, 3, 3, 3, 2, 1, 1, 1, 1]
  abilities    = [phantasmal_killer, finger_of_death, power_word_stun, power_word_kill, hold_monster, sunburst, weird, hold_person, sleep]
}
"#;

const SEAT_VESPER: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, vesper]",
);

fn vesper_game(seed: u64, name: &str) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(VESPER, SEAT_VESPER, name);
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

/// `who` casts a spell of a pattern at one target, with a slot.
fn cast_at_one(
    game: &mut Game<MemoryStorage>,
    who: EntityId,
    action: &str,
    label: &str,
    target: EntityId,
    level: i64,
) {
    let mut given = offer(game, who, action, label);
    given.insert("level".to_string(), Input::of(&Value::whole(level)));
    given.insert(
        "targets".to_string(),
        Input::List(vec![Input::Entity(target)]),
    );
    accepted(take(game, who, action, given));
}

/// Whether the GM was left a note with these words.
fn reminded(game: &Game<MemoryStorage>, words: &str) -> bool {
    game.timeline()
        .unwrap()
        .iter()
        .any(|e| matches!(&e.kind, EntryKind::Reminded { note } if note.contains(words)))
}

/// Phantasmal Killer (SRD 5.2.1): "The target makes a Wisdom saving throw. On
/// a failed save, the target takes 4d10 Psychic damage and has Disadvantage
/// on ability checks and attack rolls for the duration. On a successful save,
/// the target takes half as much damage, and the spell ends. For the
/// duration, the target makes a Wisdom saving throw at the end of each of its
/// turns. On a failed save, it takes the Psychic damage again. On a
/// successful save, the spell ends." Kept up by concentration.
#[test]
fn phantasmal_killer_frightens_and_hurts_again_until_a_save_ends_it() {
    let (mut failed, mut ended, mut resisted) = (false, false, false);
    for seed in 1..=120 {
        let mut game = vesper_game(seed, "killer");
        let (vesper, ogre) = (id(&game, "vesper"), bring(&mut game, "ogre", 6, 5));
        set_level(&mut game, ogre, "HP_MAX", 500);
        set_level(&mut game, ogre, "HP", 500);
        // A mind steady enough to save against DC 19 now and then
        set_level(&mut game, ogre, "WIS_BASE", 20);
        cast_at_one(
            &mut game,
            vesper,
            "cast_phantasmal_killer",
            "Phantasmal Killer on",
            ogre,
            4,
        );
        assert_eq!(slot(&game, vesper, 4), 2);
        let hurt = 500 - number(&game, ogre, "HP");
        let dice = last_roll(&game, "damage");
        assert_eq!(dice.notation, "4d10", "{dice:?}");
        if !has(&game, ogre, "phantasmal_terror") {
            // A success: half the damage, and the spell ends, with no
            // concentration to keep
            let rolled: i64 = dice.total.to_string().parse().unwrap();
            assert_eq!(hurt, rolled / 2, "half, rounded down");
            assert!(
                !labels(&game, vesper, "end_sustain")
                    .iter()
                    .any(|l| l.contains("Phantasmal Killer")),
                "{:?}",
                labels(&game, vesper, "end_sustain")
            );
            resisted = true;
            continue;
        }
        let rolled: i64 = dice.total.to_string().parse().unwrap();
        assert_eq!(hurt, rolled, "all of it");
        assert!(
            labels(&game, vesper, "end_sustain")
                .iter()
                .any(|l| l.contains("Phantasmal Killer")),
            "concentration holds it"
        );
        // Disadvantage on ability checks and attack rolls
        let args = BTreeMap::from([
            ("skill".to_string(), Value::String("Athletics".into())),
            ("dc".to_string(), Value::whole(1)),
        ]);
        accepted(ask_and_answer(&mut game, "check", ogre, args));
        assert_eq!(
            last_roll(&game, "check").flags.get("disadvantage").copied(),
            Some(1)
        );
        // Its save at the end of its turn, against her DC; a failure hurts
        // again, a success ends the spell and her concentration
        accepted(game.set_encounter(true, Some(vec![vesper, ogre])).unwrap());
        let (saves, before) = (
            saves_with(&game, "wis_save").len(),
            number(&game, ogre, "HP"),
        );
        while saves_with(&game, "wis_save").len() == saves {
            next_turn(&mut game);
        }
        let save = last_roll(&game, "wis_save");
        if save.succeeded.unwrap() {
            assert!(!has(&game, ogre, "phantasmal_terror"));
            assert_eq!(number(&game, ogre, "HP"), before);
            assert!(
                !labels(&game, vesper, "end_sustain")
                    .iter()
                    .any(|l| l.contains("Phantasmal Killer")),
                "the spell ends, and her concentration with it"
            );
            ended = true;
        } else {
            assert!(has(&game, ogre, "phantasmal_terror"));
            let again = last_roll(&game, "damage");
            assert_eq!(again.notation, "4d10");
            let rolled: i64 = again.total.to_string().parse().unwrap();
            assert_eq!(before - number(&game, ogre, "HP"), rolled);
            failed = true;
        }
        if failed && ended && resisted {
            return;
        }
    }
    panic!("hurt again {failed}, ended by a save {ended}, resisted {resisted}");
}

/// Phantasmal Killer: "The damage increases by 1d10 for each spell slot level
/// above 4", for the damage again too.
#[test]
fn phantasmal_killer_cast_higher_rolls_more_dice_each_time() {
    for seed in 1..=120 {
        let mut game = vesper_game(seed, "killer_high");
        let (vesper, ogre) = (id(&game, "vesper"), bring(&mut game, "ogre", 6, 5));
        set_level(&mut game, ogre, "HP_MAX", 900);
        set_level(&mut game, ogre, "HP", 900);
        cast_at_one(
            &mut game,
            vesper,
            "cast_phantasmal_killer",
            "Phantasmal Killer on",
            ogre,
            6,
        );
        assert_eq!(last_roll(&game, "damage").notation, "6d10");
        if !has(&game, ogre, "phantasmal_terror") {
            continue;
        }
        accepted(game.set_encounter(true, Some(vec![vesper, ogre])).unwrap());
        let saves = saves_with(&game, "wis_save").len();
        while saves_with(&game, "wis_save").len() == saves {
            next_turn(&mut game);
        }
        if !last_roll(&game, "wis_save").succeeded.unwrap() {
            let again = last_roll(&game, "damage");
            assert_eq!(again.notation, "6d10", "the slot's dice, again");
            return;
        }
    }
    panic!("the ogre always saved");
}

/// Finger of Death (SRD 5.2.1): "The target makes a Constitution saving
/// throw, taking 7d8 + 30 Necrotic damage on a failed save or half as much
/// damage on a successful one." "A Humanoid killed by this spell rises at the
/// start of your next turn as a Zombie that follows your verbal orders": the
/// GM is reminded of it, for a commoner it kills and for no other.
#[test]
fn finger_of_death_deals_seven_d8_and_thirty_and_reminds_the_gm_of_the_zombie() {
    let (mut failed, mut saved) = (false, false);
    for seed in 1..=120 {
        let mut game = vesper_game(seed, "finger");
        let (vesper, ogre) = (id(&game, "vesper"), bring(&mut game, "ogre", 6, 5));
        set_level(&mut game, ogre, "HP_MAX", 500);
        set_level(&mut game, ogre, "HP", 500);
        cast_at_one(
            &mut game,
            vesper,
            "cast_finger_of_death",
            "Finger of Death on",
            ogre,
            7,
        );
        assert_eq!(slot(&game, vesper, 7), 0);
        let dice = last_roll(&game, "damage");
        assert_eq!(dice.notation, "7d8", "{dice:?}");
        let rolled: i64 = dice.total.to_string().parse().unwrap();
        let hurt = 500 - number(&game, ogre, "HP");
        // The ogre resists neither: all or half of the dice and 30
        let save = last_roll(&game, "con_save");
        if save.succeeded.unwrap() {
            assert_eq!(hurt, (rolled + 30) / 2, "half, rounded down");
            saved = true;
        } else {
            assert_eq!(hurt, rolled + 30);
            failed = true;
        }
        // An ogre is a Giant, which does not rise
        assert!(!reminded(&game, "Zombie"));
        if failed && saved {
            break;
        }
    }
    assert!(failed && saved, "failed {failed}, saved {saved}");

    let mut game = vesper_game(1, "finger_commoner");
    let (vesper, commoner) = (id(&game, "vesper"), bring(&mut game, "commoner", 6, 5));
    set_level(&mut game, commoner, "CON_BASE", 1);
    cast_at_one(
        &mut game,
        vesper,
        "cast_finger_of_death",
        "Finger of Death on",
        commoner,
        7,
    );
    assert!(has(&game, commoner, "dead"));
    assert!(
        reminded(
            &game,
            "rises as a Zombie, which follows Vesper's verbal orders"
        ),
        "{:?}",
        game.event_log()
    );
}

/// Power Word Kill (SRD 5.2.1): "You compel one creature you can see within
/// range to die. If the target has 100 Hit Points or fewer, it dies.
/// Otherwise, it takes 12d12 Psychic damage." The creature's current Hit
/// Points count, a character's as a monster's.
#[test]
fn power_word_kill_kills_at_a_hundred_hit_points_and_hurts_above() {
    let kill = |hit_points: i64, who: &str| {
        let mut game = vesper_game(1, "word_kill");
        let vesper = id(&game, "vesper");
        let target = bring(&mut game, who, 6, 5);
        set_level(&mut game, target, "HP_MAX", 300);
        set_level(&mut game, target, "HP", hit_points);
        let mut given = offer(&game, vesper, "cast_power_word_kill", "Power Word Kill on");
        given.insert("level".to_string(), Input::of(&Value::whole(9)));
        given.insert("target".to_string(), Input::Entity(target));
        accepted(take(&mut game, vesper, "cast_power_word_kill", given));
        assert_eq!(slot(&game, vesper, 9), 0);
        (game, target)
    };
    // (A character's Hit Points count as a monster's in fifth_gm/casting.rs)
    for who in ["ogre", "troll"] {
        let (game, target) = kill(100, who);
        assert!(has(&game, target, "dead"), "{who}: {:?}", game.event_log());
        assert_eq!(number(&game, target, "HP"), 0);
        // Over it, damage and no more (a hundred and one Hit Points could be
        // taken to 0 by it, so far over)
        let (game, target) = kill(101, who);
        assert!(number(&game, target, "HP") >= 0, "{who}");
        let (game, target) = kill(250, who);
        assert!(!has(&game, target, "dead"), "{who}");
        let record = last_roll(&game, "damage");
        assert_eq!(record.notation, "12d12");
        let rolled: i64 = record.total.to_string().parse().unwrap();
        assert_eq!(250 - number(&game, target, "HP"), rolled, "{who}");
    }
}

/// Power Word Stun: "If the target has 150 Hit Points or fewer, it has the
/// Stunned condition. Otherwise, its Speed is 0 until the start of your next
/// turn. The Stunned target makes a Constitution saving throw at the end of
/// each of its turns, ending the condition on itself on a success."
#[test]
fn power_word_stun_stuns_to_a_hundred_and_fifty_and_holds_those_above() {
    let stun = |seed: u64, hit_points: i64| {
        let mut game = vesper_game(seed, "word_stun");
        let (vesper, ogre) = (id(&game, "vesper"), bring(&mut game, "ogre", 6, 5));
        set_level(&mut game, ogre, "HP_MAX", 300);
        set_level(&mut game, ogre, "HP", hit_points);
        let mut given = offer(&game, vesper, "cast_power_word_stun", "Power Word Stun on");
        given.insert("level".to_string(), Input::of(&Value::whole(8)));
        given.insert("target".to_string(), Input::Entity(ogre));
        accepted(take(&mut game, vesper, "cast_power_word_stun", given));
        assert_eq!(slot(&game, vesper, 8), 0);
        (game, vesper, ogre)
    };
    // Over the limit: no Speed, until the start of her next turn
    let (mut game, vesper, ogre) = stun(1, 151);
    assert!(!has(&game, ogre, "stunned"));
    assert_eq!(number(&game, ogre, "SPEED"), 0);
    accepted(game.set_encounter(true, Some(vec![vesper, ogre])).unwrap());
    let mut turns = 0;
    while has(&game, ogre, "word_stilled") {
        next_turn(&mut game);
        turns += 1;
        assert!(turns < 4, "held for good");
    }
    assert_ne!(number(&game, ogre, "SPEED"), 0);

    // At the limit: Stunned, until a Constitution save at the end of its turn
    let (mut ended, mut stayed) = (false, false);
    for seed in 1..=80 {
        let (mut game, vesper, ogre) = stun(seed, 150);
        assert!(has(&game, ogre, "stunned"), "{:?}", game.event_log());
        accepted(game.set_encounter(true, Some(vec![vesper, ogre])).unwrap());
        let saves = saves_with(&game, "con_save").len();
        while saves_with(&game, "con_save").len() == saves {
            next_turn(&mut game);
        }
        let save = last_roll(&game, "con_save");
        assert!(save.succeeded.is_some());
        if save.succeeded.unwrap() {
            assert!(!has(&game, ogre, "stunned") && !has(&game, ogre, "word_stunned"));
            ended = true;
        } else {
            assert!(has(&game, ogre, "stunned"));
            stayed = true;
        }
        if ended && stayed {
            return;
        }
    }
    panic!("ended {ended}, stayed {stayed}");
}

/// Vesper casts a spell of an area at a place, with a slot.
fn cast_there(
    game: &mut Game<MemoryStorage>,
    action: &str,
    label: &str,
    level: i64,
    at: (i64, i64),
) {
    let vesper = id(game, "vesper");
    let mut given = offer(game, vesper, action, label);
    given.insert("level".to_string(), Input::of(&Value::whole(level)));
    area_at(&mut given, at.0, at.1);
    accepted(take(game, vesper, action, given));
}

/// Casts one of the three at an ogre until each thing which can happen has:
/// it resists; it fails, and fails again at the end of its turn, which keeps
/// the condition; it fails, and then succeeds, which ends it. `again` is the
/// damage a second failure deals, if the spell deals any.
fn a_save_at_the_end_of_each_turn_ends_it(
    name: &str,
    cast: impl Fn(&mut Game<MemoryStorage>, EntityId),
    (save, condition, concentration): (&str, &str, bool),
    again: Option<&str>,
) {
    let (mut failed, mut ended, mut resisted) = (false, false, false);
    for seed in 1..=120 {
        let mut game = vesper_game(seed, name);
        let (vesper, ogre) = (id(&game, "vesper"), bring(&mut game, "ogre", 6, 5));
        set_level(&mut game, ogre, "HP_MAX", 500);
        set_level(&mut game, ogre, "HP", 500);
        // Steady enough to save against DC 19 now and then
        set_level(&mut game, ogre, "WIS_BASE", 20);
        set_level(&mut game, ogre, "CON_BASE", 20);
        cast(&mut game, ogre);
        let concentrating =
            |game: &Game<MemoryStorage>| !labels(game, vesper, "end_sustain").is_empty();
        if !has(&game, ogre, condition) {
            resisted = true;
            continue;
        }
        assert_eq!(concentrating(&game), concentration);
        accepted(game.set_encounter(true, Some(vec![vesper, ogre])).unwrap());
        let (saves, before) = (saves_with(&game, save).len(), number(&game, ogre, "HP"));
        let mut turns = 0;
        while saves_with(&game, save).len() == saves {
            next_turn(&mut game);
            turns += 1;
            assert!(turns < 6, "{name} never asks for its save again");
        }
        let hurt = before - number(&game, ogre, "HP");
        if last_roll(&game, save).succeeded.unwrap() {
            assert!(!has(&game, ogre, condition), "{name} ends on a success");
            assert_eq!(hurt, 0);
            ended = true;
        } else {
            assert!(has(&game, ogre, condition), "{name} goes on");
            match again {
                Some(dice) => {
                    let rolled = last_roll(&game, "damage");
                    assert_eq!(rolled.notation, dice);
                    assert_eq!(hurt.to_string(), rolled.total.to_string());
                }
                None => assert_eq!(hurt, 0),
            }
            failed = true;
        }
        if failed && ended && resisted {
            return;
        }
    }
    panic!("{name}: failed again {failed}, ended by a save {ended}, resisted {resisted}");
}

/// Hold Monster (SRD 5.2.1): "At the end of each of its turns, the target
/// repeats the save, ending the spell on itself on a success."
#[test]
fn hold_monster_holds_until_a_save_ends_it() {
    a_save_at_the_end_of_each_turn_ends_it(
        "hold_monster",
        |game, ogre| {
            let vesper = id(game, "vesper");
            cast_at_one(
                game,
                vesper,
                "cast_hold_monster",
                "Hold Monster on",
                ogre,
                5,
            );
        },
        ("wis_save", "paralyzed", true),
        None,
    );
}

/// Sunburst (SRD 5.2.1): "A creature Blinded by this spell makes another
/// Constitution saving throw at the end of each of its turns, ending the
/// effect on itself on a success." It is not kept up by concentration.
#[test]
fn sunburst_blinds_until_a_save_ends_it() {
    a_save_at_the_end_of_each_turn_ends_it(
        "sunburst",
        |game, _| cast_there(game, "cast_sunburst", "Sunburst", 8, (6, 5)),
        ("con_save", "blinded", false),
        None,
    );
}

/// Weird (SRD 5.2.1): "A Frightened target makes a Wisdom saving throw at the
/// end of each of its turns. On a failed save, it takes 5d10 Psychic damage.
/// On a successful save, the spell ends on that target."
#[test]
fn weird_frightens_and_hurts_again_until_a_save_ends_it() {
    a_save_at_the_end_of_each_turn_ends_it(
        "weird",
        |game, _| cast_there(game, "cast_weird", "Weird", 9, (6, 5)),
        ("wis_save", "frightened", true),
        Some("5d10"),
    );
}

/// Hold Monster (SRD 5.2.1): "You can target one additional creature for each
/// spell slot level above 5."
#[test]
fn hold_monster_takes_one_more_creature_for_each_higher_slot() {
    let mut game = vesper_game(1, "hold_two");
    let vesper = id(&game, "vesper");
    let two = [
        bring(&mut game, "ogre", 6, 5),
        bring(&mut game, "wolf", 5, 5),
    ];
    let mut given = offer(&game, vesper, "cast_hold_monster", "Hold Monster on");
    given.insert(
        "targets".to_string(),
        Input::List(two.iter().map(|t| Input::Entity(*t)).collect()),
    );
    given.insert("level".to_string(), Input::of(&Value::whole(5)));
    let refused = take(&mut game, vesper, "cast_hold_monster", given.clone());
    assert!(!matches!(refused, Outcome::Accepted { .. }), "{refused:?}");
    given.insert("level".to_string(), Input::of(&Value::whole(6)));
    accepted(take(&mut game, vesper, "cast_hold_monster", given));
    assert_eq!(saves_with(&game, "wis_save").len(), 2);
}

/// A creature which cannot be Frightened or Paralyzed takes what damage the
/// spell deals, and has nothing to save against at the end of its turns.
#[test]
fn a_creature_immune_to_the_condition_is_not_asked_again() {
    let mut hurt = 0;
    for seed in 1..=12 {
        let mut game = vesper_game(seed, "immune");
        let vesper = id(&game, "vesper");
        let mummy = bring(&mut game, "mummy", 6, 5);
        set_level(&mut game, mummy, "HP_MAX", 500);
        set_level(&mut game, mummy, "HP", 500);
        cast_there(&mut game, "cast_weird", "Weird", 9, (6, 5));
        assert!(!has(&game, mummy, "frightened") && !has(&game, mummy, "weird_terror"));
        let left = number(&game, mummy, "HP");
        assert!(left < 500);
        accepted(game.set_encounter(true, Some(vec![vesper, mummy])).unwrap());
        for _ in 0..4 {
            next_turn(&mut game);
        }
        assert_eq!(number(&game, mummy, "HP"), left);
        hurt += 1;
    }
    assert_eq!(hurt, 12);
}

/// Brave (SRD 5.2.1): "You have Advantage on saving throws you make to avoid
/// or end the Frightened condition", so on Weird's first save and on each
/// after it.
#[test]
fn a_brave_halfling_has_advantage_on_each_of_weirds_saves() {
    for seed in 1..=60 {
        let mut game = vesper_game(seed, "brave");
        let (vesper, wren) = (id(&game, "vesper"), id(&game, "wren"));
        stand(&mut game, wren, 6, 5);
        set_level(&mut game, wren, "HP_MAX", 500);
        set_level(&mut game, wren, "HP", 500);
        cast_there(&mut game, "cast_weird", "Weird", 9, (6, 5));
        assert!(saves_with(&game, "vs_frightened").contains(&true));
        if !has(&game, wren, "frightened") {
            continue;
        }
        accepted(game.set_encounter(true, Some(vec![vesper, wren])).unwrap());
        let saves = saves_with(&game, "wis_save").len();
        let mut turns = 0;
        while saves_with(&game, "wis_save").len() == saves {
            next_turn(&mut game);
            turns += 1;
            assert!(turns < 6, "never asked again");
        }
        assert_eq!(saves_with(&game, "wis_save").last(), Some(&true));
        return;
    }
    panic!("never frightened");
}

/// Hold Monster and Weird are kept up by concentration, so the condition each
/// gives goes as the caster stops.
#[test]
fn the_conditions_end_with_the_casters_concentration() {
    for (action, condition) in [
        ("cast_hold_monster", "paralyzed"),
        ("cast_weird", "frightened"),
    ] {
        let ended = (1..=40).any(|seed| {
            let mut game = vesper_game(seed, "let_go");
            let (vesper, ogre) = (id(&game, "vesper"), bring(&mut game, "ogre", 6, 5));
            set_level(&mut game, ogre, "HP_MAX", 500);
            set_level(&mut game, ogre, "HP", 500);
            if action == "cast_weird" {
                cast_there(&mut game, action, "Weird", 9, (6, 5));
            } else {
                cast_at_one(&mut game, vesper, action, "Hold Monster on", ogre, 5);
            }
            if !has(&game, ogre, condition) {
                return false;
            }
            let stop = offer(&game, vesper, "end_sustain", "");
            accepted(take(&mut game, vesper, "end_sustain", stop));
            assert!(!has(&game, ogre, condition), "{action}");
            true
        });
        assert!(ended, "{action} never took hold");
    }
}

/// Casts a spell at a bandit, with Magic Resistance or without, until it has
/// failed the first save, and gives whether it had Advantage on that save and
/// on the next, which it makes as its turn or the round ends.
fn advantage_on_both_saves(
    name: &str,
    resists: bool,
    cast: impl Fn(&mut Game<MemoryStorage>, EntityId),
) -> (bool, bool) {
    for seed in 1..=80 {
        let mut game = vesper_game(seed, name);
        let (vesper, bandit) = (id(&game, "vesper"), bring(&mut game, "bandit", 7, 6));
        if resists {
            let set = Edit::Set {
                entity: bandit,
                attribute: "TRAITS".into(),
                value: Value::List(vec![Value::String("Magic Resistance".into())]),
            };
            accepted(game.edit(set, None).unwrap());
        }
        // Its own saves alone, as Sleep's area may catch another: whether each
        // had Advantage, and whether it succeeded
        let saves = |game: &Game<MemoryStorage>| -> Vec<(bool, bool)> {
            game.timeline()
                .unwrap()
                .iter()
                .filter(|e| e.target == Some(bandit))
                .filter_map(|e| match &e.kind {
                    EntryKind::Roll { record, .. }
                        if record.tags.iter().any(|t| t == "wis_save") =>
                    {
                        let advantage = record.flags.get("advantage").copied().unwrap_or(0) > 0;
                        Some((advantage, record.succeeded.unwrap()))
                    }
                    _ => None,
                })
                .collect()
        };
        cast(&mut game, bandit);
        if saves(&game)[0].1 {
            continue;
        }
        accepted(
            game.set_encounter(true, Some(vec![vesper, bandit]))
                .unwrap(),
        );
        let mut turns = 0;
        while saves(&game).len() < 2 {
            next_turn(&mut game);
            turns += 1;
            assert!(turns < 6, "{name} never asks for its save again");
        }
        let made = saves(&game);
        return (made[0].0, made[1].0);
    }
    panic!("never failed against {name}");
}

/// Magic Resistance (SRD 5.2.1): "Advantage on saving throws against spells
/// and other magical effects", so on both of Hold Person's saves.
#[test]
fn magic_resistance_counts_on_each_of_hold_persons_saves() {
    let hold = |game: &mut Game<MemoryStorage>, foe: EntityId| {
        let vesper = id(game, "vesper");
        let mut given = offer(game, vesper, "hold_person", "Hold Person on");
        given.insert("level".to_string(), Input::of(&Value::whole(2)));
        given.insert("target".to_string(), Input::Entity(foe));
        accepted(take(game, vesper, "hold_person", given));
    };
    let saves = |resists| advantage_on_both_saves("resist_hold", resists, hold);
    assert_eq!(saves(true), (true, true));
    assert_eq!(saves(false), (false, false));
}

/// And on both of Sleep's.
#[test]
fn magic_resistance_counts_on_each_of_sleeps_saves() {
    let sleep = |game: &mut Game<MemoryStorage>, _: EntityId| {
        let vesper = id(game, "vesper");
        let mut given = offer(game, vesper, "sleep", "Sleep");
        given.insert("level".to_string(), Input::of(&Value::whole(1)));
        area_at(&mut given, 7, 6);
        let area = given.remove("area").unwrap();
        given.insert("burst".to_string(), area);
        accepted(take(game, vesper, "sleep", given));
    };
    let saves = |resists| advantage_on_both_saves("resist_sleep", resists, sleep);
    assert_eq!(saves(true), (true, true));
    assert_eq!(saves(false), (false, false));
}
