//! Spells of the 4th level and above which put a creature through nightmares
//! or death: Phantasmal Killer and Finger of Death (each played for a monster
//! too, in fifth_gm/casting.rs), Power Word Stun and Power Word Kill.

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
  abilities    = [phantasmal_killer, finger_of_death, power_word_stun, power_word_kill]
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
