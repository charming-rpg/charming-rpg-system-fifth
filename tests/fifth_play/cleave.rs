//! The Cleave mastery: a second attack after a melee hit.

use super::*;
use charming_rpg_engine::PromptSummary;

/// Brannoc in the crypt with this weapon and its mastery, a goblin beside
/// him at (7, 3) and another at `second`, neither of which will fall.
fn cleaver(seed: u64, weapon: &str, name: &str, second: (i64, i64)) -> Game<MemoryStorage> {
    let mut game = crypt(seed);
    let brannoc = id(&game, "brannoc");
    for held in ["brannoc_shield", "brannoc_sword"] {
        let entity = id(&game, held);
        game.edit(Edit::Remove { entity }, None).unwrap();
    }
    let made = Edit::Create {
        description: None,
        key: Some("cleaver".into()),
        name: name.into(),
        entity_type: None,
        definition: Some(weapon.into()),
        location: None,
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let into = Edit::Move {
        entity: id(&game, "cleaver"),
        to: brannoc,
        holder: Some("main_hand".into()),
    };
    game.edit(into, None).unwrap();
    hold(
        &mut game,
        brannoc,
        &format!("mastery_{weapon}"),
        "masteries",
    );
    stand(&mut game, brannoc, 6, 3);
    for (goblin, at) in [("goblin_1", (7, 3)), ("goblin_2", second)] {
        let goblin = id(&game, goblin);
        stand(&mut game, goblin, at.0, at.1);
        set_level(&mut game, goblin, "HP_MAX", 500);
        set_level(&mut game, goblin, "HP", 500);
    }
    game
}

/// Brannoc attacks the first goblin, and the Prompt that leaves, if any.
fn swing(game: &mut Game<MemoryStorage>) -> Option<PromptSummary> {
    let brannoc = id(game, "brannoc");
    set_level(game, brannoc, "ACTIONS", 1);
    let goblin = id(game, "goblin_1");
    let given = Inputs::from([("target".to_string(), Input::Entity(goblin))]);
    take(game, brannoc, "attack", given);
    game.summary().prompt
}

/// The first seed whose swing hits, with what it asks then.
fn hit_with(
    weapon: &str,
    name: &str,
    second: (i64, i64),
    ready: impl Fn(&mut Game<MemoryStorage>),
) -> (Game<MemoryStorage>, Option<PromptSummary>) {
    for seed in 1..=60 {
        let mut game = cleaver(seed, weapon, name, second);
        ready(&mut game);
        let prompt = swing(&mut game);
        // Nothing is committed while a Prompt waits
        if prompt.is_some() || !damage_taken(&game).is_empty() {
            return (game, prompt);
        }
    }
    panic!("never hit");
}

fn cleave(game: &mut Game<MemoryStorage>, prompt: &PromptSummary) {
    let chose = Inputs::from([(
        "target".to_string(),
        prompt.inputs[0].options[0].input.clone(),
    )]);
    accepted(game.answer_with(true, &chose, Answerer::Player).unwrap());
}

fn options(prompt: &PromptSummary) -> Vec<Input> {
    prompt.inputs[0]
        .options
        .iter()
        .map(|o| o.input.clone())
        .collect()
}

/// Each weapon damage roll's flat part: the ability modifier, or what is
/// left of it.
fn bonuses(game: &Game<MemoryStorage>) -> Vec<i64> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == "attack_damage") => {
                let n =
                    |v: &charming_rpg_dsl::decimal::Decimal| v.to_string().parse::<i64>().unwrap();
                Some(n(&record.total) - n(&record.natural))
            }
            _ => None,
        })
        .collect()
}

/// Cleave (SRD 5.2.1): a hit offers "a melee attack roll with the weapon
/// against a second creature within 5 feet of the first that is also within
/// your reach", whose damage adds no ability modifier. "You can make this
/// extra attack only once per turn": its own hit offers none, and nor does a
/// later hit, until the next turn.
#[test]
fn a_cleave_strikes_a_second_creature_once_a_turn_without_the_modifier() {
    let mut both_hit = false;
    for seed in 1..=60 {
        let mut game = cleaver(seed, "greataxe", "Greataxe", (7, 4));
        let (brannoc, second) = (id(&game, "brannoc"), id(&game, "goblin_2"));
        let Some(prompt) = swing(&mut game) else {
            continue;
        };
        assert_eq!(prompt.actor, Some(brannoc));
        assert_eq!(options(&prompt), [Input::Entity(second)]);
        cleave(&mut game, &prompt);
        // Nothing more, whether or not it hit
        assert!(game.summary().prompt.is_none());
        assert!(number(&game, second, "HP") <= 500);
        if number(&game, second, "HP") == 500 {
            continue;
        }
        let bonuses = bonuses(&game);
        assert!(bonuses[0] > 0 && bonuses[1] == 0, "{bonuses:?}");
        // A later hit of the turn offers none
        let hits = damage_taken(&game).len();
        for _ in 0..20 {
            assert!(swing(&mut game).is_none());
        }
        assert!(damage_taken(&game).len() > hits);
        // A turn starting gives it again
        game.advance_time(1).unwrap();
        assert!((0..20).any(|_| swing(&mut game).is_some()));
        both_hit = true;
        break;
    }
    assert!(both_hit);
}

/// "You can": declined, nothing is struck, and a later hit offers it again.
#[test]
fn a_cleave_declined_is_offered_again() {
    let (mut game, prompt) = hit_with("greataxe", "Greataxe", (7, 4), |_| {});
    let prompt = prompt.unwrap();
    assert!(prompt.question.contains("Cleave"), "{}", prompt.question);
    accepted(game.answer(false, Answerer::Player).unwrap());
    assert_eq!(number(&game, id(&game, "goblin_2"), "HP"), 500);
    assert!((0..20).any(|_| swing(&mut game).is_some()));
}

/// Offered only with someone to strike: within the weapon's reach, which a
/// halberd's is 10 feet, and within 5 feet of the first.
#[test]
fn a_cleave_needs_a_second_creature_in_reach_and_beside_the_first() {
    // Beside the first, 10 feet from Brannoc: a greataxe does not reach it
    let (_, prompt) = hit_with("greataxe", "Greataxe", (8, 3), |_| {});
    assert!(prompt.is_none(), "{prompt:?}");
    let (_, prompt) = hit_with("halberd", "Halberd", (8, 3), |_| {});
    assert!(prompt.is_some());
    // In a halberd's reach, but 10 feet from the first
    let (_, prompt) = hit_with("halberd", "Halberd", (5, 3), |_| {});
    assert!(prompt.is_none(), "{prompt:?}");
    // And none without the mastery
    let (_, prompt) = hit_with("greataxe", "Greataxe", (7, 4), |game| {
        let mastery = id(game, "mastery_greataxe_held");
        game.edit(Edit::Remove { entity: mastery }, None).unwrap();
    });
    assert!(prompt.is_none(), "{prompt:?}");
}

/// Who is no foe is told apart as an attack tells them: noted, and asked
/// about. One of Brannoc's own side is not offered, as no attack offers it.
#[test]
fn a_cleave_tells_a_neutral_from_a_foe() {
    let side = |side: &'static str| {
        move |game: &mut Game<MemoryStorage>| {
            let set = Edit::Set {
                entity: id(game, "goblin_2"),
                attribute: "SIDE".into(),
                value: Value::String(side.into()),
            };
            game.edit(set, None).unwrap();
        }
    };
    let (_, prompt) = hit_with("greataxe", "Greataxe", (7, 4), side("neutral"));
    let option = &prompt.unwrap().inputs[0].options[0];
    assert_eq!(option.note.as_deref(), Some("Neutral"));
    assert!(option.ask.is_some(), "{option:?}");
    let (_, prompt) = hit_with("greataxe", "Greataxe", (7, 4), side("party"));
    assert!(prompt.is_none(), "{prompt:?}");
}

/// A blow which kills the first still cleaves on into the second.
#[test]
fn a_cleave_follows_a_killing_blow() {
    let (mut game, prompt) = hit_with("greataxe", "Greataxe", (7, 4), |game| {
        set_level(game, id(game, "goblin_1"), "HP", 1);
    });
    let prompt = prompt.unwrap();
    assert_eq!(
        options(&prompt),
        [Input::Entity(id(&game, "goblin_2"))],
        "{prompt:?}"
    );
    cleave(&mut game, &prompt);
    assert!(has(&game, id(&game, "goblin_1"), "dead"));
    assert_eq!(number(&game, id(&game, "brannoc"), "BONUS_ACTIONS"), 1);
}
