//! Smoke tests of Fifth's generated content (see What Fifth covers in PLAN.md in
//! systems/fifth): every monster, spell and magic item made from a
//! table is brought into the crypt, and nothing it offers fails to work
//! out. They catch a bad row, such as an empty cell read as a condition.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

use std::collections::BTreeMap;
use std::path::PathBuf;

use charming_rpg_dsl::geometry::Point;
use charming_rpg_engine::storage::{FixedClock, MemoryStorage};
use charming_rpg_engine::world::{Edit, EntityId};
use charming_rpg_engine::{Game, Viewer};

mod support;
use support::{id, private};

fn crypt() -> Game<MemoryStorage> {
    let defs = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap()
}

/// Makes one of a definition, standing beside Brannoc.
fn bring(game: &mut Game<MemoryStorage>, definition: &str) -> EntityId {
    let crypt = id(game, "crypt");
    let made = Edit::Create {
        description: None,
        key: Some(format!("smoke_{definition}")),
        name: definition.into(),
        entity_type: None,
        definition: Some(definition.into()),
        location: Some(crypt),
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let it = id(game, &format!("smoke_{definition}"));
    let place = Edit::Place {
        entity: it,
        map: None,
        at: Point::whole(3, 4).unwrap(),
        facing: None,
    };
    game.edit(place, None).unwrap();
    it
}

/// Every monster of monsters.csv, and the half-dragon and mimic written by
/// hand: made
/// beside Brannoc, with its attacks and powers, each of which it is offered
/// without an error, and gone again.
#[test]
fn every_monster_offers_its_actions_without_errors() {
    let mut game = crypt();
    // The rows of monsters.csv, not stat blocks a spell brings with it,
    // whose attacks are their caster's (see spell_summons.charmrpg)
    let table = game.definition().table("monsters").unwrap();
    let mut monsters: Vec<String> = table
        .keys()
        .filter_map(|k| match &k.kind {
            charming_rpg_dsl::expr::ExprKind::String(id) => Some(id.clone()),
            _ => None,
        })
        .collect();
    // And those written by hand, as kinds of their own (see monsters.charmrpg)
    monsters.extend(["half_dragon".to_string(), "mimic".to_string()]);
    assert!(monsters.len() >= 330, "{}", monsters.len());
    let mut broken = Vec::new();
    for m in &monsters {
        let it = bring(&mut game, m);
        let abilities = game.abilities_of(it, Viewer::gm(None));
        if abilities.is_empty() && m != "zombie" {
            broken.push(format!("{m}: no abilities"));
        }
        for o in game.actions_for(it) {
            if let Some(why) = o.unavailable.filter(|w| w.starts_with("Error")) {
                broken.push(format!("{m}: {}: {why}", o.action));
            }
        }
        game.edit(Edit::Remove { entity: it }, None).unwrap();
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// Every spell and cantrip, known by a caster in a copy of the crypt with
/// every slot: each is offered without an error.
#[test]
fn every_spell_offers_its_casting_without_errors() {
    let base = support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    let spells: Vec<String> = base
        .definitions
        .iter()
        .filter(|d| d.entity_type == "spell" || d.entity_type == "cantrip")
        .map(|d| d.name.clone())
        .collect();
    assert!(spells.len() >= 330, "{}", spells.len());
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fifth_smoke_crypt");
    std::fs::create_dir_all(&dir).unwrap();
    let mut scenario =
        std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
    scenario.push_str(&format!(
        r#"
entity "smoke_caster" {{
  type         = character
  name         = "Smoke"
  location     = crypt
  at           = point(3, 4)
  INT_BASE     = 18
  LEVEL        = 20
  WIZARD_LEVEL = 20
  SLOTS        = [4, 3, 3, 3, 3, 2, 2, 1, 1]
  abilities    = [{}]
}}
"#,
        spells.join(", ")
    ));
    std::fs::write(dir.join("scenario.charmrpg"), scenario).unwrap();
    let defs = charming_rpg_dsl::load_game(&private("systems/fifth"), &dir)
        .unwrap_or_else(|f| panic!("{}", f.render()));
    let game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let caster = id(&game, "smoke_caster");
    let broken: Vec<String> = game
        .actions_for(caster)
        .into_iter()
        .filter_map(|o| {
            o.unavailable
                .filter(|w| w.starts_with("Error"))
                .map(|w| format!("{}: {w}", o.action))
        })
        .collect();
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// Every +1, +2 and +3 weapon of magic_weapons.csv in Brannoc's hand: his
/// attacks are offered without an error.
#[test]
fn every_magic_weapon_attacks_without_errors() {
    let mut game = crypt();
    let brannoc = id(&game, "brannoc");
    let weapons: Vec<String> = game
        .definition()
        .definitions
        .iter()
        .filter(|d| d.entity_type == "weapon" && d.name.contains("_plus_"))
        .map(|d| d.name.clone())
        .collect();
    // SRD 5.2.1's Weapon, +1, +2, or +3 is any Simple or Martial weapon: none
    // is a monster's natural one (a Bite +1 is no item to give), 38 weapons
    // of three bonuses
    assert_eq!(weapons.len(), 114);
    assert!(
        !weapons
            .iter()
            .any(|w| w.starts_with("bite_") || w.starts_with("slam_")),
        "{weapons:?}"
    );
    let sword = id(&game, "brannoc_sword");
    game.edit(Edit::Remove { entity: sword }, None).unwrap();
    let mut broken = Vec::new();
    for w in &weapons {
        let it = bring(&mut game, w);
        let hold = Edit::Move {
            entity: it,
            to: brannoc,
            holder: Some("main_hand".into()),
        };
        game.edit(hold, None).unwrap();
        for o in game.actions_for(brannoc) {
            if let Some(why) = o.unavailable.filter(|w| w.starts_with("Error")) {
                broken.push(format!("{w}: {}: {why}", o.action));
            }
        }
        game.edit(Edit::Remove { entity: it }, None).unwrap();
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// No description runs on into the SRD's next entry: Grappler's text once
/// went on through the four Fighting Style feats after it, which passed the
/// check that every text is the SRD's, as a run-on still is.
#[test]
fn no_description_runs_on_into_the_next_entry() {
    let defs = charming_rpg_dsl::load_system(&private("systems/fifth"))
        .unwrap_or_else(|f| panic!("{}", f.render()));
    let headings = [
        "Feat (Prerequisite",
        "Fighting Style Feats",
        "Epic Boon Feats",
        "Origin Feats",
        "General Feats",
    ];
    let mut found = Vec::new();
    for d in &defs.definitions {
        let Some(charming_rpg_dsl::expr::ExprKind::String(text)) =
            d.description.as_ref().map(|e| &e.kind)
        else {
            continue;
        };
        found.extend(
            headings
                .iter()
                .filter(|h| text.contains(**h))
                .map(|h| format!("{}: {h}", d.name)),
        );
    }
    assert!(found.is_empty(), "{found:#?}");
}
