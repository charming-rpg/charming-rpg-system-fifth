//! Fifth as the browser's module is sent it, cut down to what a draft can
//! reach (see What the module is sent in Charming's docs/page/module.md), makes the
//! same characters as the whole game: a robot makes characters in both, step
//! by step, and everything either says about them must be the same.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod support;
use support::private;

use std::fmt::Debug;
use std::sync::atomic::{AtomicUsize, Ordering};

use charming_rpg_dsl::decimal::Decimal;
use charming_rpg_dsl::model::GameDefinition;
use charming_rpg_engine::draft::{self, Draft, Request, StepView, StepViewKind};

/// The game as the server writes it for the module and the module reads it:
/// no source spans, in the API's form.
fn sent(game: &GameDefinition) -> GameDefinition {
    let json =
        charming_rpg_dsl::wire::module(|| serde_json::to_string(&draft::for_module(game))).unwrap();
    assert!(!json.contains("\"span\""), "a span was sent");
    charming_rpg_dsl::wire::wire(|| charming_rpg_dsl::from_json::<GameDefinition>(&json)).unwrap()
}

fn same<T: Debug, U: Debug>(whole: &T, cut: &U, what: &str) {
    let (a, b) = (format!("{whole:#?}"), format!("{cut:#?}"));
    assert!(
        a == b,
        "{what}: the cut game says something else\n whole: {}\n cut:   {}",
        a.chars().take(600).collect::<String>(),
        b.chars().take(600).collect::<String>()
    );
}

/// A draft made in the whole game and in the cut game together.
struct Pair<'g> {
    whole: &'g GameDefinition,
    cut: &'g GameDefinition,
    a: Draft,
    b: Draft,
}

impl<'g> Pair<'g> {
    fn new(whole: &'g GameDefinition, cut: &'g GameDefinition, seed: u64) -> Self {
        let a = draft::new_draft(whole, seed).unwrap();
        let b = draft::new_draft(cut, seed).unwrap();
        Pair { whole, cut, a, b }
    }

    /// Its view, which is most of what a step shows.
    fn light(&self, what: &str) -> draft::DraftView {
        let view = draft::view(self.whole, &self.a);
        same(
            &view,
            &draft::view(self.cut, &self.b),
            &format!("{what}: view"),
        );
        view.unwrap()
    }

    /// What either says of the draft, by every route the module has.
    fn compare(&self, what: &str) -> draft::DraftView {
        let (whole, cut) = (self.whole, self.cut);
        let view = draft::view(whole, &self.a);
        same(&view, &draft::view(cut, &self.b), &format!("{what}: view"));
        same(
            &draft::finish(whole, &self.a),
            &draft::finish(cut, &self.b),
            &format!("{what}: finish"),
        );
        for page in [None, Some("spells"), Some("features")] {
            same(
                &draft::sheet(whole, &self.a, page, false),
                &draft::sheet(cut, &self.b, page, false),
                &format!("{what}: sheet {page:?}"),
            );
        }
        view.unwrap()
    }

    fn options(&self, step: &str, what: &str) -> Vec<draft::OptionView> {
        let mut all = Vec::new();
        for page in 1.. {
            let a = draft::options(self.whole, &self.a, step, None, None, page);
            let b = draft::options(self.cut, &self.b, step, None, None, page);
            same(&a, &b, &format!("{what}: options of {step}, page {page}"));
            let Ok(a) = a else { break };
            all.extend(a.options);
            if page >= a.pages {
                break;
            }
        }
        all
    }

    /// A choice made in both, which must go the same way.
    fn choose(&mut self, step: &str, request: &Request, what: &str) -> bool {
        let a = draft::choose(self.whole, &mut self.a, step, request).map(|_| ());
        let b = draft::choose(self.cut, &mut self.b, step, request).map(|_| ());
        same(&a, &b, &format!("{what}: choosing in {step}"));
        same(&self.a, &self.b, &format!("{what}: the draft after {step}"));
        a.is_ok()
    }

    /// What each choice of a step would make, and each page of the sheet.
    fn previews(&self, step: &str, options: &[draft::OptionView], what: &str) {
        let requests: Vec<Request> = options
            .iter()
            .take(6)
            .map(|o| Request::Picked {
                chosen: vec![o.id.clone()],
            })
            .collect();
        same(
            &draft::previews(self.whole, &self.a, step, &requests),
            &draft::previews(self.cut, &self.b, step, &requests),
            &format!("{what}: previews of {step}"),
        );
        if let Some(request) = requests.first() {
            let pages = [None, Some("spells")];
            same(
                &draft::preview_sheets(self.whole, &self.a, step, request, &pages),
                &draft::preview_sheets(self.cut, &self.b, step, request, &pages),
                &format!("{what}: sheet previews of {step}"),
            );
        }
    }
}

/// Makes the draft in both games until it can finish, choosing among each
/// step's options from `turn` on, and the class, species and background it is
/// told to. Says whether it could finish.
fn make(pair: &mut Pair<'_>, wanted: &[(&str, &str)], turn: usize, what: &str) -> bool {
    for round in 0..150 {
        let said = format!("{what}, round {round}");
        let view = if round % 6 == 0 {
            pair.compare(&said)
        } else {
            pair.light(&said)
        };
        if view.can_finish {
            pair.compare(&said);
            return true;
        }
        let Some(step) = view
            .steps
            .iter()
            .find(|s| !s.unfinished.is_empty() && s.kind != StepViewKind::Review)
        else {
            eprintln!("{what}: nothing to fill, problems {:?}", view.problems);
            return false;
        };
        if std::env::var("ROBOT_TRACE").is_ok() {
            eprintln!("{what}, round {round}: {} {:?}", step.id, step.unfinished);
        }
        if !fill(pair, step, wanted, turn + round, what) {
            eprintln!(
                "{what}: could not fill {} ({:?}): {:?}",
                step.id, step.kind, step.unfinished
            );
            return false;
        }
    }
    false
}

fn fill(
    pair: &mut Pair<'_>,
    step: &StepView,
    wanted: &[(&str, &str)],
    turn: usize,
    what: &str,
) -> bool {
    let id = step.id.as_str();
    match step.kind {
        StepViewKind::Text => pair.choose(
            id,
            &Request::Text {
                text: "Moth".into(),
            },
            what,
        ),
        StepViewKind::Roll => {
            let a = draft::roll(pair.whole, &mut pair.a, id, false);
            let b = draft::roll(pair.cut, &mut pair.b, id, false);
            same(&a, &b, &format!("{what}: rolling {id}"));
            if let Err(e) = &a {
                eprintln!("{what}: rolling {id}: {e}");
            }
            a.is_ok()
        }
        StepViewKind::Assign => {
            let options = pair.options(id, what);
            let handed: Vec<Decimal> = step
                .values
                .iter()
                .flatten()
                .filter_map(|v| Decimal::parse(v).ok())
                .collect();
            let _ = &step.suggested;
            let mut done = false;
            for (n, o) in options.iter().enumerate() {
                let whole = |t: &Option<String>| t.as_deref().and_then(|t| t.parse::<i64>().ok());
                let (least, most) = (whole(&o.min).unwrap_or(0), whole(&o.max).unwrap_or(0));
                // A value handed out, else as much as the budget allows
                let tries: Vec<Decimal> = match handed.get(n) {
                    Some(v) => vec![*v],
                    None => (least..=most)
                        .rev()
                        .map(|v| Decimal::from_int(v).unwrap())
                        .collect(),
                };
                for value in tries {
                    let request = Request::Value {
                        id: o.id.clone(),
                        value,
                    };
                    if pair.choose(id, &request, what) {
                        done = true;
                        break;
                    }
                }
            }
            done
        }
        StepViewKind::Choose => {
            let options = pair.options(id, what);
            let free: Vec<&draft::OptionView> = options
                .iter()
                .filter(|o| o.unavailable.is_none() && o.blocked_by.is_empty())
                .collect();
            pair.previews(id, &options, what);
            if free.is_empty() {
                return false;
            }
            let min = usize::try_from(step.min.unwrap_or(1)).unwrap().max(1);
            // The class, species or background asked for, else a turn round
            let wanted_here = wanted
                .iter()
                .find(|w| w.0 == id)
                .and_then(|w| free.iter().position(|o| o.id == w.1));
            for attempt in 0..free.len().min(8) {
                let start = wanted_here.unwrap_or(0)
                    + if wanted_here.is_some() {
                        0
                    } else {
                        turn + attempt
                    };
                let chosen: Vec<String> = (0..min.min(free.len()))
                    .map(|k| free[(start + k) % free.len()].id.clone())
                    .collect();
                if pair.choose(id, &Request::Picked { chosen }, what) {
                    return true;
                }
            }
            false
        }
        StepViewKind::Picture | StepViewKind::Review => false,
    }
}

fn classes(game: &GameDefinition) -> Vec<String> {
    game.definitions
        .iter()
        .filter(|d| d.entity_type == "class")
        .map(|d| d.name.clone())
        .collect()
}

/// Makes one class's character in both games, and its next two levels. Says
/// whether the robot could finish the 1st.
fn class_made(
    (whole, cut): (&GameDefinition, &GameDefinition),
    (species, backgrounds): (&[String], &[String]),
    n: usize,
    class: &str,
) -> bool {
    let wanted = [
        ("class", class),
        ("species", species[n % species.len()].as_str()),
        ("background", backgrounds[n % backgrounds.len()].as_str()),
    ];
    let what = format!("{class}, {}, {}", wanted[1].1, wanted[2].1);
    let mut pair = Pair::new(whole, cut, 11 + n as u64);
    let ok = make(&mut pair, &wanted, n, &what);
    eprintln!(
        "{what}: {}",
        if ok {
            "made"
        } else {
            "not finished by the robot"
        }
    );
    if !ok {
        return false;
    }
    // Two levels, each a draft of its own on the character made
    for level in 2..=3 {
        let (a, b) = (
            draft::new_level(whole, &pair.a).unwrap(),
            draft::new_level(cut, &pair.b).unwrap(),
        );
        let mut next = Pair { whole, cut, a, b };
        let what = format!("{what}, level {level}");
        if !make(&mut next, &wanted[..1], n, &what) {
            eprintln!("{what}: not finished by the robot");
            break;
        }
        eprintln!("{what}: made");
        // The level, kept as one more of the character's levels
        let (da, db) = (next.a.clone(), next.b.clone());
        pair.a.levels.push(charming_rpg_engine::draft::Level {
            choices: da.choices,
            rolls: da.rolls,
        });
        pair.b.levels.push(charming_rpg_engine::draft::Level {
            choices: db.choices,
            rolls: db.rolls,
        });
        pair.compare(&what);
    }
    true
}

/// Fifth's cut, which can only be found out by making characters: each
/// class, with species and backgrounds in turn, 1st level and then two
/// levels more (a druid's Wild Shape comes at 2nd).
#[test]
fn fifth_makes_the_same_characters_cut_as_whole() {
    let whole = support::load_system_cached(&private("systems/fifth"));
    let cut = sent(&whole);
    let species: Vec<String> = whole
        .definitions
        .iter()
        .filter(|d| d.entity_type == "species")
        .map(|d| d.name.clone())
        .collect();
    let backgrounds: Vec<String> = whole
        .definitions
        .iter()
        .filter(|d| d.entity_type == "background")
        .map(|d| d.name.clone())
        .collect();
    // Several at once, each on a thread of its own, as they share nothing but
    // the games: the next class is taken as one is done
    let classes = classes(&whole);
    let (next, finished) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(4));
    std::thread::scope(|threads| {
        for _ in 0..workers {
            threads.spawn(|| {
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    let Some(class) = classes.get(n) else { break };
                    if class_made((&whole, &cut), (&species, &backgrounds), n, class) {
                        finished.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    let finished = finished.into_inner();
    assert!(
        finished >= 10,
        "the robot made only {finished} of the classes"
    );
}

/// What is sent is held to a size, so it cannot grow back unseen: a game
/// which lists every definition (`definitions` of a type worked out at run
/// time), or a root which names a big table, would send all of it. The
/// limits are the measured size and a tenth over (Fifth: 1,587,000 bytes
/// of JSON, from 15,534,000 when it was sent whole with its source spans).
#[test]
fn what_fifths_module_is_sent_stays_under_its_size() {
    let sized = |game: &GameDefinition| {
        charming_rpg_dsl::wire::module(|| serde_json::to_vec(&draft::for_module(game)))
            .unwrap()
            .len()
    };
    let fifth = support::load_system_cached(&private("systems/fifth"));
    let bytes = sized(&fifth);
    assert!(bytes <= 1_750_000, "Fifth is sent {bytes} bytes of JSON");
}

/// Fifth's monsters are not reached by making a character: no step lists
/// them, and what makes one is an action or a rule, which the module is not
/// sent. Wild Shape's beasts are read by an action alone.
#[test]
fn fifths_monsters_are_not_sent_and_say_why_not() {
    let whole = support::load_system_cached(&private("systems/fifth"));
    let (cut, reached) = draft::for_module_reaching(&whole);
    assert!(
        reached.all_definitions.is_none(),
        "something lists every definition: {:?}",
        reached.all_definitions
    );
    for table in [
        "monsters",
        "monster_attacks",
        "monster_powers",
        "special_weapons",
    ] {
        assert!(whole.table(table).is_some(), "Fifth has no table {table}");
        assert!(cut.table(table).is_none(), "table {table} is sent");
    }
    for ty in ["monster", "monster_attack", "monster_power"] {
        let sent = cut
            .definitions
            .iter()
            .filter(|d| d.entity_type == ty)
            .count();
        assert_eq!(sent, 0, "{sent} {ty} definitions are sent");
        assert!(!reached.listed.contains_key(ty));
    }
    // What a druid's level steps and a spell's reading need are sent
    for kept in ["druid", "wild_shape"] {
        assert!(cut.definition(kept).is_some(), "{kept} is not sent");
    }
    assert!(cut.table("druid").is_some());
    // The functions a sent function calls are sent with it
    for f in &cut.functions {
        let json = serde_json::to_string(f).unwrap();
        for called in whole.functions.iter().filter(|c| c.name != f.name) {
            if json.contains(&format!("{{\"Call\":[\"{}\",", called.name)) {
                assert!(
                    cut.function(&called.name).is_some(),
                    "{} calls {}",
                    f.name,
                    called.name
                );
            }
        }
    }
}
