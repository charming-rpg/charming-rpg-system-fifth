//! Playing Fifth, the slice of a fifth edition game in this repository, in its
//! crypt: class features, combat, spells and items (see What Fifth covers in PLAN.md in
//! systems/fifth). Its maps are in fifth_maps.rs, and what the GM
//! and the rules run in fifth_gm.rs.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod fifth;
mod support;
use fifth::*;
use support::rejected;

// Its tests, by what they are of; what several use is below
#[path = "fifth_play/attuning.rs"]
mod attuning;
#[path = "fifth_play/charms.rs"]
mod charms;
#[path = "fifth_play/classes.rs"]
mod classes;
#[path = "fifth_play/cleave.rs"]
mod cleave;
#[path = "fifth_play/fear.rs"]
mod fear;
#[path = "fifth_play/fighting.rs"]
mod fighting;
#[path = "fifth_play/healing.rs"]
mod healing;
#[path = "fifth_play/interrupted.rs"]
mod interrupted;
#[path = "fifth_play/lights.rs"]
mod lights;
#[path = "fifth_play/oil.rs"]
mod oil;
#[path = "fifth_play/reactions.rs"]
mod reactions;
#[path = "fifth_play/resting.rs"]
mod resting;
#[path = "fifth_play/senses.rs"]
mod senses;
#[path = "fifth_play/sheets.rs"]
mod sheets;
#[path = "fifth_play/species.rs"]
mod species;
#[path = "fifth_play/spellcasting.rs"]
mod spellcasting;
#[path = "fifth_play/spells_first.rs"]
mod spells_first;
#[path = "fifth_play/spells_high.rs"]
mod spells_high;
#[path = "fifth_play/spells_second.rs"]
mod spells_second;
#[path = "fifth_play/spells_third.rs"]
mod spells_third;
#[path = "fifth_play/thrown_gear.rs"]
mod thrown_gear;
#[path = "fifth_play/wards.rs"]
mod wards;

/// A character left with only 2nd-level slots.
fn only_second_slots(game: &mut Game<MemoryStorage>, who: EntityId, count: i64) {
    let mut slots = vec![Value::whole(0), Value::whole(count)];
    slots.resize(9, Value::whole(0));
    let set = Edit::Set {
        entity: who,
        attribute: "SLOTS".into(),
        value: Value::List(slots),
    };
    game.edit(set, None).unwrap();
}

/// The Event Log's text, rendered.
fn said(game: &Game<MemoryStorage>) -> Vec<String> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Message { message } => Some(game.render(message)),
            _ => None,
        })
        .collect()
}

/// Brannoc as a paladin of the crypt with these spells and two 1st-level
/// slots, beside a goblin, by seed.
fn paladin(spells: &str, name: &str) -> impl Fn(u64) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(
        "",
        (
            "entity \"brannoc\" {\n  type          = character",
            &format!(
                "entity \"brannoc\" {{\n  type          = character\n  PALADIN_LEVEL = 2\n  SLOTS         = [2, 0, 0, 0, 0, 0, 0, 0, 0]\n  abilities     = [{spells}]"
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

/// Brannoc attacks the goblin, answering each Prompt with `answer`. Whether
/// he hit.
fn brannoc_attacks(
    game: &mut Game<MemoryStorage>,
    answer: impl Fn(&str) -> Option<Inputs>,
) -> bool {
    let brannoc = id(game, "brannoc");
    let before = damage_taken(game).len();
    let given = offer(game, brannoc, "attack", "Attack Goblin");
    let given = Inputs::from([("target".to_string(), given["target"].clone())]);
    take(game, brannoc, "attack", given);
    while let Some(prompt) = game.summary().prompt {
        let outcome = match answer(&prompt.question) {
            Some(chose) => game.answer_with(true, &chose, Answerer::Player),
            None => game.answer(false, Answerer::Player),
        };
        accepted(outcome.unwrap());
    }
    damage_taken(game).len() > before
}

/// Gives one of a thing, by the GM's command.
fn give(game: &mut Game<MemoryStorage>, who: EntityId, thing: &str) {
    let item = Value::block(charming_rpg_dsl::model::BlockKind::Definition, thing);
    accepted(
        game.run_command("give_item", &[who], [("item".into(), item)].into())
            .unwrap(),
    );
}

/// How many of a thing there are in the world.
fn made_of(game: &Game<MemoryStorage>, definition: &str) -> usize {
    (game.world().entities.iter())
        .filter(|e| e.definition.as_deref() == Some(definition))
        .count()
}

/// The GM ends whoever's turn it is, or between rounds, lets the round
/// pass.
fn next_turn(game: &mut Game<MemoryStorage>) {
    match game.turn_of().first() {
        Some(whose) => accepted(game.end_turn(Some(*whose), Answerer::Gm).unwrap()),
        None => accepted(game.approve_time_sure().unwrap()),
    }
}

/// How many disadvantages each Wisdom save had, in order.
fn wis_saves(game: &Game<MemoryStorage>) -> Vec<u32> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "wis_save") => {
                Some(record.flags.get("disadvantage").copied().unwrap_or(0))
            }
            _ => None,
        })
        .collect()
}

/// A long rest, finished.
fn long_rest(game: &mut Game<MemoryStorage>, who: EntityId) {
    accepted(
        game.run_command("long_rest", &[who], BTreeMap::new())
            .unwrap(),
    );
    pass_time(game);
}

fn pair(a: &str, b: &str) -> (String, String) {
    (a.to_string(), b.to_string())
}

fn labels_of(game: &Game<MemoryStorage>, who: EntityId) -> Vec<String> {
    game.actions_for(who).into_iter().map(|o| o.label).collect()
}

/// A creature's melee attack on another, by the label of its option, the
/// GM answering whatever it asks.
fn strike(game: &mut Game<MemoryStorage>, who: EntityId, on: &str) {
    let options = game.actions_for(who);
    let attack = options
        .iter()
        .find(|o| {
            o.unavailable.is_none()
                && (o.label.starts_with(&format!("Attack {on}"))
                    || o.label == format!("Unarmed strike on {on}"))
        })
        .unwrap_or_else(|| panic!("{:?}", options.iter().map(|o| &o.label).collect::<Vec<_>>()));
    let mut given = attack.inputs.clone();
    if attack.action == "unarmed_strike" {
        given.insert("how".to_string(), Input::of(&Value::String("Punch".into())));
    }
    let mut outcome = game
        .submit_as(Some(who), &attack.action, &given, Answerer::Gm)
        .unwrap();
    while matches!(outcome, Outcome::Waiting { .. }) {
        outcome = game.answer(false, Answerer::Gm).unwrap();
    }
    accepted(outcome);
}

/// The area at `at` for a cast's inputs.
fn area_at(given: &mut Inputs, x: i64, y: i64) {
    given.insert(
        "area".to_string(),
        Input::Area {
            area: Point::whole(x, y).unwrap(),
            shape: None,
            version: None,
        },
    );
}

fn attuned(game: &Game<MemoryStorage>, amulet: EntityId) -> bool {
    game.attribute(amulet, "ATTUNED").unwrap() == Value::Bool(true)
}

/// Vesna, a bard with the first spells of the play-tests, in a seat of her
/// own: Heroism, False Life, Blur, Hideous Laughter and Hellish Rebuke.
const VESNA: &str = r#"
entity "vesna" {
  type       = character
  name       = "Vesna"
  location   = crypt
  at         = point(6, 3)
  CHA_BASE   = 16
  LEVEL      = 3
  BARD_LEVEL = 3
  SLOTS      = [4, 2, 0, 0, 0, 0, 0, 0, 0]
  abilities  = [heroism, false_life, blur, hideous_laughter, hellish_rebuke, mirror_image]
}
"#;

const SEAT_VESNA: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, vesna]",
);

fn vesna_game(seed: u64, name: &str) -> Game<MemoryStorage> {
    let defs = crypt_defs_with(VESNA, SEAT_VESNA, name);
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

fn cast_at_level(
    game: &mut Game<MemoryStorage>,
    who: EntityId,
    action: &str,
    label: &str,
    level: i64,
) {
    let mut given = offer(game, who, action, label);
    given.insert("level".to_string(), Input::of(&Value::whole(level)));
    accepted(take(game, who, action, given));
}

/// Cora, a wizard who knows Counterspell, and Zane, who casts Magic Missile
/// at a goblin, each in a seat.
const COUNTER_PAIR: &str = r#"
entity "cora" {
  type       = character
  name       = "Cora"
  location   = crypt
  at         = point(6, 3)
  INT_BASE   = 16
  LEVEL      = 5
  WIZARD_LEVEL = 5
  SLOTS      = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities  = [counterspell]
}
entity "zane" {
  type       = character
  name       = "Zane"
  location   = crypt
  at         = point(6, 4)
  INT_BASE   = 16
  LEVEL      = 5
  WIZARD_LEVEL = 5
  SLOTS      = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities  = [magic_missile]
}
"#;

const SEAT_COUNTER_PAIR: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, cora, zane]",
);

/// Zane, who knows Shield besides, as Cora's Counterspell's target.
const SHIELD_PAIR: (&str, &str) = (
    "abilities  = [magic_missile]",
    "abilities  = [magic_missile, shield_spell]",
);

/// Sorrel, a level 17 bard with a shortsword, who knows Bestow Curse and
/// has every slot, in a seat of her own. Her spell save DC is 8 + 6 + 3 = 17.
const SORREL: &str = r#"
entity "sorrel" {
  type       = character
  name       = "Sorrel"
  location   = crypt
  at         = point(6, 3)
  CHA_BASE   = 16
  LEVEL      = 17
  BARD_LEVEL = 17
  SLOTS      = [4, 3, 3, 3, 3, 2, 1, 1, 1]
  abilities  = [bestow_curse, thunderwave]
}

entity "sorrel_sword" {
  definition = shortsword
  location   = sorrel
  holder     = "main_hand"
}
"#;

const SEAT_SORREL: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, sorrel]",
);

/// Sorrel casts Bestow Curse at a slot on the first goblin, with the curse
/// chosen, over seeds until its Wisdom save fails; the game of the first.
fn cursed(curse: i64, slot: i64) -> Game<MemoryStorage> {
    for seed in 1..=60 {
        let defs = crypt_defs_with(SORREL, SEAT_SORREL, "curse");
        let mut game = Game::create_seeded(
            defs,
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            seed,
        )
        .unwrap();
        let (sorrel, goblin) = (id(&game, "sorrel"), id(&game, "goblin_1"));
        stand(&mut game, goblin, 6, 4);
        let mut given = offer(&game, sorrel, "bestow_curse", "Bestow Curse");
        given.insert("level".to_string(), Input::of(&Value::whole(slot)));
        given.insert("target".to_string(), Input::Entity(goblin));
        given.insert("curse".to_string(), Input::of(&Value::whole(curse)));
        accepted(take(&mut game, sorrel, "bestow_curse", given));
        let curses = [
            "cursed_str",
            "cursed_dex",
            "cursed_con",
            "cursed_int",
            "cursed_wis",
            "cursed_cha",
            "cursed_attacks",
            "cursed_dodge",
            "cursed_necrotic",
        ];
        if has(&game, goblin, curses[curse as usize]) {
            return game;
        }
    }
    panic!("the goblin never failed its save");
}
