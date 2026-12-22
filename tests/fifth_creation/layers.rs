//! House rules reaching a character already made (see Characters made before
//! the rules changed in docs/engine/characters.md): a layer which adds a
//! language and a feat, and a Hit Die, and Hob, a human fighter made before
//! it, SRD 5.2.1's Languages step (two standard languages) and Versatile
//! (a human's origin feat), Fighter's Hit Die.

use super::*;
use charming_rpg_dsl::Layers;
use charming_rpg_engine::edit::Current;

const LAYER: &str = r#"
layer "table_rules" {
  name        = "Table rules"
  version     = "0.1.0"
  description = "A language, a feat and a bigger Fighter die."
  system      = fifth
}

definition "gith_tongue" {
  type        = language
  name        = "Gith"
  description = "The tongue of the githyanki."
}

definition "feat_lucky_charm" {
  type        = origin_feat
  name        = "Lucky Charm"
  description = "A table's own feat."
  KEY         = "lucky_charm"
}

patch "bigger_fighters" {
  target = definition.fighter

  set {
    HIT_DIE = 12
  }
}
"#;

fn with_layer() -> GameDefinition {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fifth_table_rules");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("layer.charmrpg"), LAYER).unwrap();
    let layers = Layers {
        under: vec![dir],
        over: Vec::new(),
    };
    charming_rpg_dsl::load_game_with(
        &private("systems/fifth"),
        &private("scenarios/fifth_crypt"),
        &layers,
    )
    .unwrap_or_else(|f| panic!("{}", f.render()))
}

/// Hob, as the character of a library comes made, before the house rules.
fn hob() -> Maker {
    let mut m = Maker::new("Hob", 3);
    m.pick("class", &["fighter"]);
    m.pick("species", &["human"]);
    m.pick("size", &["size_medium"]);
    m.pick("background", &["soldier"]);
    m.give("background_scores", "STR_BG", Decimal::from_int(2).unwrap());
    m.give("background_scores", "CON_BG", Decimal::from_int(1).unwrap());
    m.pick("kit_choice", &["background_kit"]);
    m.array([
        "STR_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    m.pick("origin_feat", &["feat_savage_attacker"]);
    m.pick("versatile", &["feat_alert"]);
    m.pick("skills", &["skill_animal_handling", "skill_persuasion"]);
    m.pick("skillful", &["skill_stealth"]);
    m.pick("languages", &["elvish_tongue", "giant_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    m.pick("style", &["defense"]);
    m.pick(
        "masteries",
        &["mastery_greatsword", "mastery_flail", "mastery_javelin"],
    );
    m.pick("class_kit", &["fighter_kit_a"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m
}

/// A language and an origin feat a layer adds are offered to a character
/// made before it, under the step each belongs to; its count is the step's,
/// so taking the language gives up another; and its hit points follow the
/// Hit Die the layer changes, when it is next changed.
#[test]
fn a_layers_language_and_feat_reach_a_character_made_before_it() {
    let hob = hob();
    let new = with_layer();
    // As seated in The Crypt, whose first level suits him
    let crypt = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let mut world =
        Game::create_seeded(crypt, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let seat = world.by_key("brannoc").unwrap();
    let done = hob.finish();
    world
        .seat_character(
            seat,
            &done.name,
            &done.attributes,
            &done.items,
            Some(&hob.draft),
            &[],
        )
        .unwrap();

    // Hob took a wound in play, which the house rules leave as it is
    let first =
        |game: &Game<MemoryStorage>, attribute: &str| game.attribute(seat, attribute).unwrap();
    assert_eq!(first(&world, "HP_MAX"), Value::whole(12));
    world
        .edit(
            charming_rpg_engine::world::Edit::Set {
                entity: seat,
                attribute: "HP".into(),
                value: Value::whole(9),
            },
            None,
        )
        .unwrap();

    let report = world.check_layers(new.clone());
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    let hob_reached = report
        .characters
        .iter()
        .find(|c| c.character == "brannoc")
        .unwrap();
    let said: Vec<&str> = hob_reached.lines.iter().map(String::as_str).collect();
    let line = |start: &str| -> &str {
        said.iter()
            .copied()
            .find(|l| l.contains(start))
            .unwrap_or_else(|| panic!("no line with {start:?} in {said:#?}"))
    };
    assert_eq!(
        line("under Languages"),
        "The house rules add Gith: you may choose it under Languages. \
         You have all 2 it allows, so taking it gives up another."
    );
    assert_eq!(
        line("under Versatile"),
        "The house rules add Lucky Charm: you may choose it under Versatile. \
         You have all 1 it allows, so taking it gives up another."
    );
    // In the steps they belong to
    let steps = &hob_reached.steps;
    assert!(steps.contains(&"languages".to_string()) && steps.contains(&"versatile".to_string()));

    // The Fighter's Hit Die is 12 now: his hit points follow it, as a value
    // still as it was worked out does, and the wound stays. Looking changed
    // nothing
    assert!(
        report
            .changed
            .contains(&"Hob's HP_MAX goes from 12 to 14".to_string()),
        "{:?}",
        report.changed
    );
    assert!(!report.changed.iter().any(|c| c.starts_with("Hob's HP ")));
    assert_eq!(first(&world, "HP_MAX"), Value::whole(12));

    // Nothing was taken from him by the change
    let before = world.seat_choices(seat).unwrap().made_from.clone();
    world.change_layers(new).unwrap();
    assert_eq!(first(&world, "HP_MAX"), Value::whole(14));
    assert_eq!(first(&world, "HP"), Value::whole(9));
    assert_eq!(world.seat_choices(seat).unwrap().made_from, before);
    assert!(
        world
            .abilities_of(seat, Viewer::gm(None))
            .iter()
            .any(|a| a.name == "Alert")
    );

    // Taking the language up: an edit under the new rules, held to two
    let now: Current = done.clone().into();
    let game = world.definition();
    let mut edit = edit::start(game, &before, "brannoc", "Hob", None);
    let three = ["elvish_tongue", "giant_tongue", "gith_tongue"];
    let refused = draft::choose(
        game,
        &mut edit,
        "languages",
        &Request::Picked {
            chosen: three.iter().map(|s| s.to_string()).collect(),
        },
    );
    assert!(
        refused.is_err() || !draft::view(game, &edit).unwrap().problems.is_empty(),
        "a third language is past the step's two"
    );
    let mut edit = edit::start(game, &before, "brannoc", "Hob", None);
    let two = ["elvish_tongue", "gith_tongue"];
    draft::choose(
        game,
        &mut edit,
        "languages",
        &Request::Picked {
            chosen: two.iter().map(|s| s.to_string()).collect(),
        },
    )
    .unwrap();
    let change = edit::change(game, &edit, &now).unwrap();
    assert!(change.problems.is_empty(), "{:?}", change.problems);
    let named = |items: &[edit::ItemChange]| -> Vec<String> {
        items.iter().map(|i| i.label.clone()).collect()
    };
    assert_eq!(named(&change.added), ["Gith"]);
    assert_eq!(named(&change.removed), ["Giant"]);
}
