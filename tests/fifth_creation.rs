//! Making a character of Fifth, the slice of a fifth edition game in
//! this repository (see docs/REVIEW_FIFTH_CREATION.md): species and backgrounds
//! as SRD 5.2.1 has them, what is for sale, languages, tools, kit, two
//! weapons, rolled scores, a cleric knowing its whole list, and gaining
//! levels by the advancement (see Advancement in docs/engine/characters.md).

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod support;
use support::private;

use std::collections::BTreeMap;

use charming_rpg_dsl::decimal::Decimal;
use charming_rpg_dsl::model::GameDefinition;
use charming_rpg_engine::draft::{self, Draft, DraftError, Finished, Request};
use charming_rpg_engine::edit;
use charming_rpg_engine::sheet::{FormModel, PartModel, SheetModel};
use charming_rpg_engine::storage::{FixedClock, MemoryStorage};
use charming_rpg_engine::world::{EntityId, Value};
use charming_rpg_engine::{Game, Viewer};

// Its tests, by what they are of; what several use is below
#[path = "fifth_creation/always_prepared.rs"]
mod always_prepared;
#[path = "fifth_creation/classes.rs"]
mod classes;
#[path = "fifth_creation/design.rs"]
mod design;
#[path = "fifth_creation/kits.rs"]
mod kits;
#[path = "fifth_creation/layers.rs"]
mod layers;
#[path = "fifth_creation/levels.rs"]
mod levels;
#[path = "fifth_creation/made.rs"]
mod made;
#[path = "fifth_creation/sheet.rs"]
mod sheet;
#[path = "fifth_creation/species.rs"]
mod species;
#[path = "fifth_creation/spells.rs"]
mod spells;

fn fifth() -> GameDefinition {
    support::load_system_cached(&private("systems/fifth"))
}

struct Maker {
    game: GameDefinition,
    draft: Draft,
}

impl Maker {
    fn new(name: &str, seed: u64) -> Self {
        let game = fifth();
        let mut draft = draft::new_draft(&game, seed).unwrap();
        let request = Request::Text { text: name.into() };
        draft::choose(&game, &mut draft, "name", &request).unwrap();
        Maker { game, draft }
    }

    fn try_pick(&mut self, step: &str, chosen: &[&str]) -> Result<(), DraftError> {
        let chosen = chosen.iter().map(|c| c.to_string()).collect();
        draft::choose(
            &self.game,
            &mut self.draft,
            step,
            &Request::Picked { chosen },
        )
        .map(|_| ())
    }

    fn pick(&mut self, step: &str, chosen: &[&str]) {
        self.try_pick(step, chosen)
            .unwrap_or_else(|e| panic!("{step} {chosen:?}: {e}"));
    }

    fn try_give_value(&mut self, step: &str, id: &str, n: i64) -> Result<(), DraftError> {
        let request = Request::Value {
            id: id.into(),
            value: Decimal::from_int(n).unwrap(),
        };
        draft::choose(&self.game, &mut self.draft, step, &request).map(|_| ())
    }

    fn give(&mut self, step: &str, id: &str, value: Decimal) {
        let request = Request::Value {
            id: id.into(),
            value,
        };
        draft::choose(&self.game, &mut self.draft, step, &request)
            .unwrap_or_else(|e| panic!("{step} {id}: {e}"));
    }

    /// A species and a background, raising the background's abilities by 2
    /// and 1, with its origin feat, and its kit or its gold; and the
    /// class's gold, not its kit, once a class is chosen.
    fn origin(&mut self, species: &str, background: &str, raise: [&str; 2], feat: &str, kit: bool) {
        if self.draft.choices.contains_key("class") {
            self.pick("class_kit", &["class_gold"]);
        }
        self.pick("species", &[species]);
        self.pick("background", &[background]);
        self.give("background_scores", raise[0], Decimal::from_int(2).unwrap());
        self.give("background_scores", raise[1], Decimal::from_int(1).unwrap());
        self.pick("origin_feat", &[feat]);
        let kit = if kit {
            "background_kit"
        } else {
            "background_gold"
        };
        self.pick("kit_choice", &[kit]);
    }

    /// The standard array, best first in the order given.
    fn array(&mut self, order: [&str; 6]) {
        self.pick("method", &["standard_array"]);
        for (id, n) in order.iter().zip([15, 14, 13, 12, 10, 8]) {
            self.give("abilities", id, Decimal::from_int(n).unwrap());
        }
    }

    fn steps(&self) -> Vec<String> {
        let view = draft::view(&self.game, &self.draft).unwrap();
        view.steps.into_iter().map(|s| s.id).collect()
    }

    /// The words under a step's name.
    fn short(&self, step: &str) -> String {
        let view = draft::view(&self.game, &self.draft).unwrap();
        view.steps
            .into_iter()
            .find(|s| s.id == step)
            .and_then(|s| s.short)
            .unwrap_or_default()
    }

    fn options(&self, step: &str) -> Vec<(String, Option<String>, Option<String>)> {
        let page = draft::options(&self.game, &self.draft, step, None, None, 1).unwrap();
        let mut out: Vec<_> = page
            .options
            .into_iter()
            .map(|o| (o.id, o.cost, o.unavailable))
            .collect();
        for n in 2..=page.pages {
            let more = draft::options(&self.game, &self.draft, step, None, None, n).unwrap();
            out.extend(
                more.options
                    .into_iter()
                    .map(|o| (o.id, o.cost, o.unavailable)),
            );
        }
        out
    }

    /// What a choose step offers, with the group each option is listed in,
    /// in the order the page shows them.
    fn grouped(&self, step: &str) -> Vec<(String, Option<String>)> {
        let mut out = Vec::new();
        let mut n = 1;
        loop {
            let page = draft::options(&self.game, &self.draft, step, None, None, n).unwrap();
            out.extend(page.options.into_iter().map(|o| (o.id, o.group)));
            if n >= page.pages {
                return out;
            }
            n += 1;
        }
    }

    /// The groups of what a step offers, each once, in the order met.
    fn groups_met(&self, step: &str) -> Vec<String> {
        let mut met: Vec<String> = Vec::new();
        for (_, g) in self.grouped(step) {
            let g = g.unwrap_or_default();
            if !met.contains(&g) {
                met.push(g);
            }
        }
        met
    }

    fn ids(&self, step: &str) -> Vec<String> {
        self.options(step).into_iter().map(|o| o.0).collect()
    }

    /// What a choose step has chosen, by definition.
    fn ids_chosen(&self, step: &str) -> Vec<String> {
        match self.draft.choices.get(step) {
            Some(draft::Choice::Picked(p)) => p.clone(),
            _ => Vec::new(),
        }
    }

    fn problems(&self) -> Vec<String> {
        let view = draft::view(&self.game, &self.draft).unwrap();
        view.problems.into_iter().map(|p| p.text).collect()
    }

    fn gold(&self) -> String {
        let view = draft::view(&self.game, &self.draft).unwrap();
        view.budgets[0].left_shown.clone().unwrap()
    }

    fn finish(&self) -> Finished {
        draft::finish(&self.game, &self.draft).unwrap_or_else(|e| panic!("{e}"))
    }
}

fn held<'f>(done: &'f Finished, holder: &str) -> Vec<&'f str> {
    done.items
        .iter()
        .filter(|i| i.holder == holder)
        .map(|i| i.definition.as_str())
        .collect()
}

/// Every part of a page, those in cards too.
fn parts(sheet: &SheetModel) -> Vec<&PartModel> {
    fn walk<'s>(parts: &'s [PartModel], out: &mut Vec<&'s PartModel>) {
        for p in parts {
            out.push(p);
            if let PartModel::Card { parts, .. } = p {
                walk(parts, out);
            }
        }
    }
    let mut out = Vec::new();
    for g in sheet.columns.iter().flat_map(|c| &c.groups) {
        walk(&g.parts, &mut out);
    }
    out
}

/// The rows of a group, as label and text, in order.
fn rows(sheet: &SheetModel, group: &str) -> Vec<(String, String)> {
    let prefix = format!("{}/{group}/", sheet.page);
    parts(sheet)
        .into_iter()
        .filter_map(|p| match p {
            PartModel::Row {
                path, label, value, ..
            } if path.starts_with(&prefix) => Some((label.clone(), value.text.clone())),
            _ => None,
        })
        .collect()
}

fn row(sheet: &SheetModel, group: &str, label: &str) -> String {
    rows(sheet, group)
        .into_iter()
        .find(|r| r.0 == label)
        .unwrap_or_else(|| panic!("no {label} in {:?}", rows(sheet, group)))
        .1
}

/// The abilities a list on a page has, by its path, e.g.
/// "spells/known/spells": each by name, and whether it is ready.
fn abilities_on(sheet: &SheetModel, at: &str) -> Vec<(String, bool)> {
    parts(sheet)
        .into_iter()
        .filter_map(|p| match p {
            PartModel::Abilities {
                path, abilities, ..
            } if path == at => Some(abilities),
            _ => None,
        })
        .flatten()
        .map(|a| (a.name.clone(), a.ready))
        .collect()
}

/// A stat's value on a page, by its path, e.g. "spells/casting/prepared".
fn stat(sheet: &SheetModel, at: &str) -> String {
    parts(sheet)
        .into_iter()
        .find_map(|p| match p {
            PartModel::Stat { path, value, .. } if path == at => Some(value.text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no stat {at}"))
}

/// An ability score on the character page, by the ability's name: the small
/// number under its modifier.
fn score(sheet: &SheetModel, ability: &str) -> String {
    parts(sheet)
        .into_iter()
        .find_map(|p| match p {
            PartModel::Card {
                label: Some(l),
                parts,
                ..
            } if l == ability => parts.iter().find_map(|p| match p {
                PartModel::Stat { small: Some(s), .. } => Some(s.text.clone()),
                _ => None,
            }),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no score for {ability}"))
}

fn group_label(sheet: &SheetModel, name: &str) -> Option<String> {
    sheet
        .columns
        .iter()
        .flat_map(|c| &c.groups)
        .find(|g| g.name == name)
        .map(|g| g.label.clone())
}

/// The names in each list of abilities, by its path.
fn abilities(sheet: &SheetModel) -> Vec<(String, Vec<String>)> {
    parts(sheet)
        .into_iter()
        .filter_map(|p| match p {
            PartModel::Abilities {
                path, abilities, ..
            } => Some((
                path.clone(),
                abilities.iter().map(|a| a.name.clone()).collect(),
            )),
            _ => None,
        })
        .collect()
}

fn chips(sheet: &SheetModel, path: &str) -> Vec<String> {
    sheet
        .columns
        .iter()
        .flat_map(|c| &c.groups)
        .flat_map(|g| &g.parts)
        .find_map(|p| match p {
            PartModel::Chips { path: p, chips, .. } if p == path => {
                Some(chips.iter().map(|c| c.text.clone()).collect())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no {path}"))
}

/// A 1st level cleric, an elf acolyte, with these scores in order from the
/// standard array.
fn a_cleric(scores: [&str; 6]) -> Maker {
    let mut m = Maker::new("Ilse", 5);
    m.pick("class", &["cleric"]);
    m.origin(
        "elf",
        "acolyte",
        ["INT_BG", "CHA_BG"],
        "feat_mi_cleric_wis",
        true,
    );
    m.pick("lineage", &["high_elf"]);
    m.pick("origin_casting", &["casting_intelligence"]);
    m.pick("keen_senses", &["skill_perception"]);
    m.array(scores);
    m.pick("divine_order", &["protector"]);
    m.pick(
        "prepared",
        &["bless", "cure_wounds", "guiding_bolt", "healing_word"],
    );
    m.pick("languages", &["dwarvish_tongue", "draconic_tongue"]);
    m.pick("skills", &["skill_medicine", "skill_history"]);
    m.pick("cantrips", &["sacred_flame", "guidance", "light"]);
    m.pick("initiate_cantrips", &["thaumaturgy", "spare_the_dying"]);
    m.pick("initiate_spell", &["shield_of_faith"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m
}

/// A level gained by the advancement, as an edit of the character made,
/// kept as one more of its levels: `steps` picks for each step, in order.
fn gain_level(m: &Maker, made: &Draft, steps: &[(&str, &[&str])]) -> Draft {
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, made, "ilse", "Ilse", None).unwrap(),
    };
    for (step, chosen) in steps {
        level.pick(step, chosen);
    }
    // The spells a subclass gives always prepared which the class had, if the
    // test does not say: each is changed for another
    if level.steps().contains(&"free_spells".to_string())
        && !steps.iter().any(|s| s.0 == "free_spells")
    {
        let all = level.ids("free_spells");
        let all: Vec<&str> = all.iter().map(String::as_str).collect();
        level.pick("free_spells", &all);
    }
    // A feature's option, if the level gives one and the test does not say:
    // the first
    if level.steps().contains(&"feature_option".to_string())
        && !steps.iter().any(|s| s.0 == "feature_option")
    {
        let first = level.ids("feature_option").remove(0);
        level.pick("feature_option", &[&first]);
    }
    // The spells a wizard or a cleric prepares more of, if the level adds
    // them and the test does not say: the first it may
    if level.steps().contains(&"prepared".to_string()) && !steps.iter().any(|s| s.0 == "prepared") {
        let offered = level.ids("prepared");
        for n in 1..=offered.len() {
            let these: Vec<&str> = offered[..n].iter().map(String::as_str).collect();
            if level.try_pick("prepared", &these).is_err() || level.problems().is_empty() {
                break;
            }
        }
    }
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    edit::made_from(&level.draft)
}

/// Spell slots of a level left, from 1st, as `number` gives a value.
fn slot(done: &Finished, level: usize) -> String {
    match &done.attributes["SLOTS"] {
        Value::List(items) => match &items[level - 1] {
            Value::Number(n) => n.to_string(),
            other => panic!("{other:?}"),
        },
        other => panic!("SLOTS is {other:?}"),
    }
}

fn number(done: &Finished, attr: &str) -> String {
    match &done.attributes[attr] {
        Value::Number(n) => n.to_string(),
        other => panic!("{attr} is {other:?}"),
    }
}

/// Every ability on the finished character's sheet, learnt or granted.
fn all_abilities(game: &GameDefinition, done: &Finished) -> Vec<String> {
    let sheet = draft::finished_sheet(game, done, Some("features")).unwrap();
    let mut out: Vec<String> = abilities(&sheet).into_iter().flat_map(|a| a.1).collect();
    let sheet = draft::finished_sheet(game, done, Some("spells")).unwrap();
    out.extend(abilities(&sheet).into_iter().flat_map(|a| a.1));
    out
}

/// A 1st level druid, a dwarf soldier with Wisdom 15 and Intelligence 12,
/// trained in Arcana and Perception, of the Primal Order given.
fn a_druid(order: &str) -> Maker {
    let mut m = Maker::new("Rowan", 3);
    m.pick("class", &["druid"]);
    m.origin(
        "dwarf",
        "soldier",
        ["CON_BG", "DEX_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "WIS_BASE", "CON_BASE", "DEX_BASE", "INT_BASE", "STR_BASE", "CHA_BASE",
    ]);
    m.pick("skills", &["skill_arcana", "skill_perception"]);
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    m.pick("primal_order", &[order]);
    m
}

/// A 1st level sorcerer, a dwarf soldier, Charisma first.
fn a_sorcerer() -> Maker {
    let mut m = Maker::new("Ilse", 1);
    m.pick("class", &["sorcerer"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "CHA_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "STR_BASE",
    ]);
    m.pick("skills", &["skill_arcana", "skill_deception"]);
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    for (step, n) in [("cantrips", 4), ("known_spells", 2)] {
        let ids: Vec<String> = m.ids(step).into_iter().take(n).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        m.pick(step, &ids);
    }
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m
}

/// A bard, a sorcerer or a warlock at 1st level, made as the tests below
/// gain a level for.
fn a_bard() -> Maker {
    let mut m = Maker::new("Wyn", 1);
    m.pick("class", &["bard"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "CHA_BASE", "DEX_BASE", "CON_BASE", "WIS_BASE", "INT_BASE", "STR_BASE",
    ]);
    m.pick(
        "skills",
        &["skill_performance", "skill_persuasion", "skill_insight"],
    );
    m.pick("languages", &["dwarvish_tongue", "giant_tongue"]);
    m.pick("background_tool", &["dice_set"]);
    m.pick("class_tools", &["lute", "lyre", "flute"]);
    m.pick("cantrips", &["vicious_mockery", "light"]);
    m.pick(
        "known_spells",
        &["healing_word", "dissonant_whispers", "sleep", "heroism"],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m
}

/// How many of a finished character's spells are prepared, on its sheet.
fn prepared(m: &Maker, done: &Finished) -> usize {
    let sheet = draft::finished_sheet(&m.game, done, Some("spells")).unwrap();
    abilities_on(&sheet, "spells/known/spells")
        .into_iter()
        .filter(|(_, ready)| *ready)
        .count()
}

/// Why an option of a step cannot be chosen, if it cannot.
fn unavailable(m: &Maker, step: &str, id: &str) -> Option<String> {
    m.options(step)
        .into_iter()
        .find(|o| o.0 == id)
        .unwrap_or_else(|| panic!("{step} offers no {id}: {:?}", m.ids(step)))
        .2
}

/// A high elf wizard, Ilse, at 1st level with six spells in her book and
/// four prepared.
fn a_wizard() -> Maker {
    let mut m = Maker::new("Ilse", 5);
    m.pick("class", &["wizard"]);
    m.origin(
        "elf",
        "sage",
        ["INT_BG", "CON_BG"],
        "feat_mi_wizard_int",
        true,
    );
    m.pick("lineage", &["high_elf"]);
    m.pick("origin_casting", &["casting_intelligence"]);
    m.pick("keen_senses", &["skill_perception"]);
    m.array([
        "INT_BASE", "WIS_BASE", "CON_BASE", "DEX_BASE", "CHA_BASE", "STR_BASE",
    ]);
    m.pick("languages", &["dwarvish_tongue", "draconic_tongue"]);
    // Nature is a wizard's skill, as SRD 5.2.1's Wizard has it
    m.pick("skills", &["skill_nature", "skill_medicine"]);
    m.pick("cantrips", &["fire_bolt", "ray_of_frost", "light"]);
    m.pick("initiate_cantrips", &["mage_hand", "minor_illusion"]);
    m.pick("initiate_spell", &["mage_armor"]);
    m.pick(
        "spellbook",
        &[
            "magic_missile",
            "shield_spell",
            "burning_hands",
            "sleep",
            "mage_armor",
            "feather_fall",
        ],
    );
    m.pick(
        "wizard_prepared",
        &["magic_missile", "shield_spell", "burning_hands", "sleep"],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m
}

impl Maker {
    /// Every step left unfinished picked from its first options, until the
    /// draft has no problem: not a good character, but a whole one, of any
    /// class.
    fn complete(&mut self) {
        for _ in 0..40 {
            let view = draft::view(&self.game, &self.draft).unwrap();
            let Some(step) = view.steps.iter().find(|s| !s.unfinished.is_empty()) else {
                return;
            };
            let id = step.id.clone();
            let ids = self.ids(&id);
            let mut kept: Vec<String> = Vec::new();
            let mut picked = false;
            for option in &ids {
                let mut these: Vec<&str> = kept.iter().map(String::as_str).collect();
                these.push(option);
                if self.try_pick(&id, &these).is_ok() {
                    kept.push(option.clone());
                    let now = draft::view(&self.game, &self.draft).unwrap();
                    if now
                        .steps
                        .iter()
                        .find(|s| s.id == id)
                        .is_some_and(|s| s.unfinished.is_empty())
                    {
                        picked = true;
                        break;
                    }
                }
            }
            assert!(picked, "cannot finish {id}: {:?}", self.problems());
        }
    }
}

/// A 1st level character of `class`, made as far as the first choices
/// which complete it go.
fn made_as(class: &str) -> Maker {
    let mut m = Maker::new("Tester", 1);
    m.pick("class", &[class]);
    m.origin(
        "elf",
        "soldier",
        ["DEX_BG", "CON_BG"],
        "feat_savage_attacker",
        true,
    );
    m.pick("lineage", &["wood_elf"]);
    m.pick("origin_casting", &["casting_wisdom"]);
    m.array([
        "DEX_BASE", "WIS_BASE", "CON_BASE", "STR_BASE", "INT_BASE", "CHA_BASE",
    ]);
    m.complete();
    m
}

/// A Long Rest for everyone, the GM letting the time pass.
fn long_rest(world: &mut Game<MemoryStorage>, seat: EntityId) {
    accepted(
        world
            .run_command("long_rest", &[seat], BTreeMap::new())
            .unwrap(),
    );
    if world.time_request().is_some() {
        accepted(world.approve_time_sure().unwrap());
    }
}

fn accepted(outcome: charming_rpg_engine::Outcome) {
    assert!(
        matches!(outcome, charming_rpg_engine::Outcome::Accepted { .. }),
        "{outcome:?}"
    );
}
