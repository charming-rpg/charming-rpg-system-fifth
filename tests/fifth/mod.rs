//! What Fifth's tests share: the crypt, characters and seats added to a
//! copy of it, and taking actions. Each test file is its own crate, and
//! uses only some of this.

#![allow(dead_code, unused_imports)]

pub use std::collections::BTreeMap;
pub use std::path::PathBuf;

pub use charming_rpg_dsl::geometry::Point;
pub use charming_rpg_engine::storage::{FixedClock, MemoryStorage};
pub use charming_rpg_engine::timeline::{Answerer, EntryKind};
pub use charming_rpg_engine::world::{Edit, EntityId, Input, Inputs, Value};
pub use charming_rpg_engine::{Game, Outcome, Viewer};

pub use crate::support::id;

pub fn private(dir: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(dir)
}

pub fn crypt(seed: u64) -> Game<MemoryStorage> {
    let defs =
        crate::support::load_cached(&private("systems/fifth"), &private("scenarios/fifth_crypt"));
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

/// The labels of `who`'s options for an action.
pub fn labels(game: &Game<MemoryStorage>, who: EntityId, action: &str) -> Vec<String> {
    game.actions_for(who)
        .into_iter()
        .filter(|o| o.action == action)
        .map(|o| o.label)
        .collect()
}

/// The inputs of `who`'s option for an action whose label starts so, which
/// carry the spell or feature it comes from.
pub fn offer(game: &Game<MemoryStorage>, who: EntityId, action: &str, label: &str) -> Inputs {
    game.actions_for(who)
        .into_iter()
        .find(|o| o.action == action && o.label.starts_with(label))
        .unwrap_or_else(|| panic!("no {action} {label}: {:?}", labels(game, who, action)))
        .inputs
}

pub fn take(game: &mut Game<MemoryStorage>, who: EntityId, action: &str, given: Inputs) -> Outcome {
    game.submit_as(Some(who), action, &given, Answerer::Player)
        .unwrap()
}

/// The GM approves the request for time an action left, if it did, as the
/// GM of The Crypt, a manual one, does at the table.
pub fn pass_time(game: &mut Game<MemoryStorage>) {
    if game.time_request().is_some() {
        accepted(game.approve_time_sure().unwrap());
    }
}

/// The GM switched to automatic, for a test of what the rules do on a turn
/// no player has, which The Crypt's manual GM leaves to the GM.
pub fn automatic(game: &mut Game<MemoryStorage>) {
    let mode = charming_rpg_dsl::model::GmMode::Auto;
    accepted(game.edit(Edit::Gm { mode }, None).unwrap());
}

pub fn accepted(outcome: Outcome) {
    assert!(matches!(outcome, Outcome::Accepted { .. }), "{outcome:?}");
}

pub fn start(game: &mut Game<MemoryStorage>, who: EntityId, status: &str) {
    let edit = Edit::StartStatus {
        until: None,
        entity: who,
        status: status.into(),
        lasts: None,
        anyway: false,
        source: None,
    };
    game.edit(edit, None).unwrap();
}

/// The level a spell gave a status on a creature, as Dispel Magic reads it.
pub fn level_of(game: &Game<MemoryStorage>, who: EntityId, status: &str) -> Option<i64> {
    let held = game
        .world()
        .instances
        .iter()
        .find(|i| i.target == who && i.status == status)?;
    match game.attribute(held.id, "level").unwrap() {
        Value::Number(n) => Some(n.to_string().parse().unwrap()),
        _ => None,
    }
}

pub fn has(game: &Game<MemoryStorage>, who: EntityId, status: &str) -> bool {
    game.world()
        .instances
        .iter()
        .any(|i| i.target == who && i.status == status)
}

/// Spell slots of a level left, from 1st.
pub fn slot(game: &Game<MemoryStorage>, who: EntityId, level: usize) -> i64 {
    match game.attribute(who, "SLOTS").unwrap() {
        Value::List(items) => match &items[level - 1] {
            Value::Number(n) => n.to_string().parse().unwrap(),
            other => panic!("{other:?}"),
        },
        other => panic!("SLOTS is {other:?}"),
    }
}

pub fn number(game: &Game<MemoryStorage>, who: EntityId, attr: &str) -> i64 {
    match game.attribute(who, attr).unwrap() {
        Value::Number(n) => n.to_string().parse().unwrap(),
        other => panic!("{attr} is {other:?}"),
    }
}

/// Fern, a druid who knows Moonbeam, in a seat of her own.
pub const DRUID: &str = r#"
entity "fern" {
  type        = character
  name        = "Fern"
  location    = crypt
  at          = point(4, 3)
  WIS_BASE    = 16
  LEVEL       = 3
  DRUID_LEVEL = 3
  SLOTS       = [4, 2, 0, 0, 0, 0, 0, 0, 0]
  abilities   = [moonbeam, spike_growth, bless, bane, detect_poison_and_disease]
}
"#;

pub const SEAT_FERN: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, fern]",
);

/// Pyra, a wizard who knows Wall of Fire, in a seat of her own.
pub const WALLER: &str = r#"
entity "pyra" {
  type         = character
  name         = "Pyra"
  location     = crypt
  at           = point(4, 3)
  INT_BASE     = 16
  LEVEL        = 7
  WIZARD_LEVEL = 7
  SLOTS        = [4, 3, 3, 1, 0, 0, 0, 0, 0]
  abilities    = [wall_of_fire]
}
"#;

pub const SEAT_PYRA: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, pyra]",
);

/// Oswin, a cleric who knows Spirit Guardians, in a seat of his own.
pub const GUARDIAN: &str = r#"
entity "oswin" {
  type         = character
  name         = "Oswin"
  location     = crypt
  at           = point(6, 3)
  WIS_BASE     = 16
  LEVEL        = 5
  CLERIC_LEVEL = 5
  SLOTS        = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities    = [spirit_guardians]
}
"#;

pub const SEAT_OSWIN: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, oswin]",
);

/// The stacks of a status on a creature, 0 if it has none.
pub fn stacks(game: &Game<MemoryStorage>, who: EntityId, status: &str) -> i64 {
    game.world()
        .instances
        .iter()
        .find(|i| i.target == who && i.status == status)
        .map_or(0, |i| match game.attribute(i.id, "stacks").unwrap() {
            Value::Number(n) => n.to_string().parse().unwrap(),
            other => panic!("{other:?}"),
        })
}

/// The save each roll of `who` made with a tag, and whether it had
/// advantage, in the order rolled.
pub fn saves_with(game: &Game<MemoryStorage>, tag: &str) -> Vec<bool> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == tag) => {
                Some(record.flags.get("advantage").copied().unwrap_or(0) > 0)
            }
            _ => None,
        })
        .collect()
}

/// Stands one creature at a cell, for a test.
pub fn stand(game: &mut Game<MemoryStorage>, who: EntityId, x: i64, y: i64) {
    let place = Edit::Place {
        entity: who,
        map: None,
        at: Point::whole(x, y).unwrap(),
        facing: None,
    };
    game.edit(place, None).unwrap();
}

/// The inputs for an unarmed strike on a target, done one way.
pub fn unarmed(game: &Game<MemoryStorage>, who: EntityId, target: &str, how: &str) -> Inputs {
    let mut given = offer(
        game,
        who,
        "unarmed_strike",
        &format!("Unarmed strike on {target}"),
    );
    given.insert(
        "how".to_string(),
        Input::Value {
            value: Value::String(how.into()),
        },
    );
    given
}

/// The dice of each part of Brannoc's damage rolls, in order: a term's, or
/// what a rule or reaction added (see A roll's parts in docs/dsl/rolls.md).
pub fn damage_dice(game: &Game<MemoryStorage>) -> Vec<String> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            // Savage Attacker's two rolls come before the damage roll, whose
            // weapon part is then the better of them, with no dice
            EntryKind::Roll { name, record, .. }
                if record.tags.iter().any(|t| t == "damage")
                    || name == "first"
                    || name == "second" =>
            {
                Some(record.parts.clone())
            }
            _ => None,
        })
        .flatten()
        .filter(|p| p.dice.contains('d'))
        .map(|p| p.dice)
        .collect()
}

/// The sum of the parts' totals in a `damaged` event's text, as
/// `damage_taken` gives it.
pub fn hit_total(text: &str) -> i64 {
    text.split("total = ")
        .skip(1)
        .map(|t| {
            let n: String = t
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '-')
                .collect();
            n.parse::<i64>().unwrap()
        })
        .sum()
}

/// A part of the last roll called `name`, by the part's name, as a whole
/// number.
pub fn part_of(game: &Game<MemoryStorage>, name: &str, part: &str) -> i64 {
    let roll = game
        .timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll {
                name: n, record, ..
            } if n == name => Some(record.clone()),
            _ => None,
        })
        .unwrap();
    roll.parts
        .iter()
        .find(|p| p.name == part)
        .unwrap_or_else(|| panic!("no part {part}: {:?}", roll.parts))
        .total
        .to_string()
        .parse()
        .unwrap()
}

/// Prepares a spell `who` knows in place of one ready.
pub fn swap_prepared(game: &mut Game<MemoryStorage>, who: EntityId, out: &str, prepare: &str) {
    after_a_long_rest(game, who);
    let given = offer(game, who, "unprepare_spell", &format!("Unprepare {out}"));
    accepted(take(game, who, "unprepare_spell", given));
    let given = offer(game, who, "prepare_spell", &format!("Prepare {prepare}"));
    accepted(take(game, who, "prepare_spell", given));
}

/// What a Long Rest leaves a character who may change its prepared spells, set
/// without the rest's other benefits (see `rest_changes` in Fifth's
/// functions.charmrpg).
pub fn after_a_long_rest(game: &mut Game<MemoryStorage>, who: EntityId) {
    let set = Edit::Set {
        entity: who,
        attribute: "SPELL_CHANGES".into(),
        value: Value::whole(100),
    };
    game.edit(set, None).unwrap();
}

/// Makes a monster of a definition, standing in the crypt.
pub fn bring(game: &mut Game<MemoryStorage>, definition: &str, x: i64, y: i64) -> EntityId {
    let crypt = id(game, "crypt");
    let made = Edit::Create {
        description: None,
        key: Some(definition.into()),
        name: definition.into(),
        entity_type: None,
        definition: Some(definition.into()),
        location: Some(crypt),
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let it = id(game, definition);
    stand(game, it, x, y);
    it
}

/// Gives Brannoc a class, held as the class definitions are, at a level.
pub fn take_class(game: &mut Game<MemoryStorage>, who: EntityId, class: &str, level: i64) {
    let made = Edit::Create {
        description: None,
        key: Some(format!("{class}_class")),
        name: class.into(),
        entity_type: None,
        definition: Some(class.into()),
        location: None,
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let it = id(game, &format!("{class}_class"));
    let into = Edit::Move {
        entity: it,
        to: who,
        holder: Some("classes".into()),
    };
    game.edit(into, None).unwrap();
    let set = Edit::Set {
        entity: who,
        attribute: format!("{}_LEVEL", class.to_uppercase()),
        value: Value::whole(level),
    };
    game.edit(set, None).unwrap();
}

/// The GM asks `who` for `ask`, and, if a seat plays them, its player
/// answers at once with the computer's dice. The outcome is the answer's,
/// or the asking's if the rules answered it, as for a monster (see
/// Asks in docs/dsl/asks.md).
pub fn ask_and_answer(
    game: &mut Game<MemoryStorage>,
    ask: &str,
    who: EntityId,
    values: BTreeMap<String, Value>,
) -> Outcome {
    let asking = game.ask(ask, &[who], values).unwrap();
    if !matches!(asking, Outcome::Accepted { .. }) {
        return asking;
    }
    let open = game.open_asks(Viewer::gm(None));
    match open.iter().find(|o| o.entity == who) {
        Some(o) => game
            .answer_ask(o.asked, who, &Inputs::new(), Answerer::Player)
            .unwrap(),
        None => asking,
    }
}

/// A save against DC 10, asked of `who` and answered.
pub fn ask_for_save(game: &mut Game<MemoryStorage>, who: EntityId, ability: &str) {
    let args = BTreeMap::from([
        ("ability".to_string(), Value::String(ability.into())),
        ("dc".to_string(), Value::whole(10)),
    ]);
    accepted(ask_and_answer(game, "save", who, args));
}

/// The crypt's definitions with more entities, written after its own, and
/// a change to its text, from a copy of its scenario. Each game is read once
/// and cloned, as `load_cached` does: a test which tries many seeds asks for the
/// same one each time, and reading it was most of what such a test took. The
/// last few are kept, as many as there are tests at once and some to spare.
pub fn crypt_defs_with(
    more: &str,
    change: (&str, &str),
    name: &str,
) -> charming_rpg_dsl::model::GameDefinition {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex, OnceLock};
    type Read = Arc<OnceLock<charming_rpg_dsl::model::GameDefinition>>;
    static READ: Mutex<VecDeque<(String, Read)>> = Mutex::new(VecDeque::new());
    const KEPT: usize = 40;

    let scenario =
        std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
    assert!(scenario.contains(change.0));
    let scenario = scenario.replacen(change.0, change.1, 1) + more;
    // Held while the game is found, not while it is read, so tests of other
    // games do not wait for it
    let game = {
        let mut read = READ.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let found = read.iter().position(|(text, _)| *text == scenario);
        let (text, game) = match found.and_then(|at| read.remove(at)) {
            Some(kept) => kept,
            None => (scenario.clone(), Read::default()),
        };
        read.push_back((text, game.clone()));
        if read.len() > KEPT {
            read.pop_front();
        }
        game
    };
    game.get_or_init(|| {
        // A directory of its own, as the tests run at the same time
        static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir =
            PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fifth_crypt_{name}_{call}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("scenario.charmrpg"), &scenario).unwrap();
        charming_rpg_dsl::load_game(&private("systems/fifth"), &dir)
            .unwrap_or_else(|f| panic!("{}", f.render()))
    })
    .clone()
}

pub const SMITERS: &str = r#"
entity "rhea" {
  type         = character
  name         = "Rhea"
  location     = crypt
  at           = point(6, 4)
  DEX_BASE     = 16
  WIS_BASE     = 14
  LEVEL        = 2
  RANGER_LEVEL = 2
  SLOTS        = [2, 0, 0, 0, 0, 0, 0, 0, 0]
  abilities    = [hunters_mark]
}

entity "rhea_class" {
  definition = ranger
  location   = rhea
  holder     = "classes"
}

entity "rhea_sword" {
  definition = shortsword
  location   = rhea
  holder     = "main_hand"
}
"#;

pub const WARLOCK: &str = r#"
entity "vex" {
  type          = character
  name          = "Vex"
  location      = crypt
  at            = point(4, 3)
  CHA_BASE      = 18
  LEVEL         = 5
  WARLOCK_LEVEL = 5
  abilities     = [eldritch_blast, agonizing_blast]
}
"#;

/// What a roll of a tag added to its die, the last time: the total less the
/// kept die, as the message says it.
pub fn last_bonus(game: &Game<MemoryStorage>, tag: &str) -> i64 {
    game.timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == tag) => Some(
                record.total.to_string().parse::<i64>().unwrap()
                    - record.natural.to_string().parse::<i64>().unwrap(),
            ),
            _ => None,
        })
        .unwrap()
}

pub fn set_level(game: &mut Game<MemoryStorage>, who: EntityId, attribute: &str, level: i64) {
    let set = Edit::Set {
        entity: who,
        attribute: attribute.into(),
        value: Value::whole(level),
    };
    game.edit(set, None).unwrap();
}

/// Sable is played, in a seat of her own.
pub const SEAT_SABLE: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, sable]",
);

pub const SORCERER: &str = r#"
entity "sable" {
  type           = character
  name           = "Sable"
  location       = crypt
  at             = point(4, 3)
  CHA_BASE       = 18
  LEVEL          = 5
  SORCERER_LEVEL = 5
  SLOTS          = [4, 3, 2, 0, 0, 0, 0, 0, 0]
  abilities      = [fire_bolt, hold_person, quickened_spell, heightened_spell, seeking_spell, subtle_spell]
}
"#;

/// The Metamagic a character can choose now, by label (see Action
/// modifiers in docs/dsl/actions.md).
pub fn metamagic(game: &Game<MemoryStorage>, who: EntityId) -> Vec<String> {
    game.modifiers_for(who)
        .into_iter()
        .map(|m| m.label)
        .collect()
}

/// The labels of a character's actions as a modifier changes them.
pub fn changed_labels(game: &Game<MemoryStorage>, who: EntityId, with: &str) -> Vec<String> {
    game.actions_changed(who, &[with.to_string()])
        .into_iter()
        .map(|o| o.label)
        .collect()
}

/// The inputs of an action as a modifier changes it, by the start of its
/// label.
pub fn changed(game: &Game<MemoryStorage>, who: EntityId, with: &str, label: &str) -> Inputs {
    game.actions_changed(who, &[with.to_string()])
        .into_iter()
        .find(|o| o.label.starts_with(label))
        .unwrap_or_else(|| panic!("no {label} with {with}"))
        .inputs
}

/// The last roll with a tag.
pub fn last_roll(
    game: &Game<MemoryStorage>,
    tag: &str,
) -> charming_rpg_engine::timeline::RollRecord {
    game.timeline()
        .unwrap()
        .iter()
        .rev()
        .find_map(|e| match &e.kind {
            EntryKind::Roll { record, .. } if record.tags.iter().any(|t| t == tag) => {
                Some((**record).clone())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no {tag} roll"))
}

pub fn added(record: &charming_rpg_engine::timeline::RollRecord) -> Vec<String> {
    record
        .steps
        .iter()
        .filter(|s| s.kind == charming_rpg_engine::timeline::RollStepKind::Added)
        .map(|s| format!("{} {}", s.source, s.detail))
        .collect()
}

pub fn hold(game: &mut Game<MemoryStorage>, who: EntityId, definition: &str, holder: &str) {
    let key = format!("{definition}_held");
    let made = Edit::Create {
        description: None,
        key: Some(key.clone()),
        name: definition.into(),
        entity_type: None,
        definition: Some(definition.into()),
        location: None,
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let it = id(game, &key);
    let into = Edit::Move {
        entity: it,
        to: who,
        holder: Some(holder.into()),
    };
    game.edit(into, None).unwrap();
}

pub const LORE_AND_FIEND: &str = r#"
entity "lark" {
  type          = character
  name          = "Lark"
  location      = crypt
  at            = point(4, 3)
  CHA_BASE      = 16
  LEVEL         = 3
  BARD_LEVEL    = 3
  WARLOCK_LEVEL = 3
  abilities     = [cutting_words, dark_ones_blessing]
}
"#;

/// Lark is played, in a seat of her own.
pub const SEAT_LARK: (&str, &str) = (
    "players            = [brannoc, wren, ilse, tamsin, novice]",
    "players            = [brannoc, wren, ilse, tamsin, novice, lark]",
);

/// The damage events, as their arguments' text, in order: each hit's
/// parts, whether a save halved it, and whether it was critical.
pub fn damage_taken(game: &Game<MemoryStorage>) -> Vec<String> {
    game.timeline()
        .unwrap()
        .iter()
        .filter_map(|e| match &e.kind {
            EntryKind::Event { event, args, .. } if event == "damaged" => Some(args.join(" ")),
            _ => None,
        })
        .collect()
}

/// What a hit of `plus` damage of `kind` takes from a creature, dealt by the
/// GM's command.
pub fn hurt_by(game: &mut Game<MemoryStorage>, who: EntityId, kind: &str, plus: i64) -> i64 {
    let before = number(game, who, "HP");
    let blow = BTreeMap::from([
        ("plus".to_string(), Value::whole(plus)),
        ("kind".to_string(), Value::String(kind.into())),
    ]);
    accepted(game.run_command("deal_damage", &[who], blow).unwrap());
    before - number(game, who, "HP")
}

/// Attacks a goblin beside Brannoc with his weapon until he hits, from
/// seed 1, with `ready` making each game ready first. The game of the hit.
pub fn brannoc_hits(ready: impl Fn(&mut Game<MemoryStorage>, EntityId)) -> Game<MemoryStorage> {
    for seed in 1..=30 {
        let mut game = crypt(seed);
        let brannoc = id(&game, "brannoc");
        ready(&mut game, brannoc);
        stand(&mut game, brannoc, 6, 3);
        let given = offer(&game, brannoc, "attack", "Attack Goblin");
        let given = Inputs::from([("target".to_string(), given["target"].clone())]);
        let before = damage_taken(&game).len();
        take(&mut game, brannoc, "attack", given);
        while game.prompt().is_some() {
            accepted(game.answer(false, Answerer::Player).unwrap());
        }
        if damage_taken(&game).len() > before {
            return game;
        }
    }
    panic!("Brannoc never hit");
}

/// Brannoc out of his mail, so he can rage.
pub fn unarm(game: &mut Game<MemoryStorage>) {
    let mail = id(game, "brannoc_mail");
    game.edit(Edit::Remove { entity: mail }, None).unwrap();
}

/// A Pass, by Dodging.
pub fn tick(game: &mut Game<MemoryStorage>, who: EntityId) {
    let dodge = offer(game, who, "dodge", "Dodge");
    accepted(take(game, who, "dodge", dodge));
    pass_time(game);
}

/// The plain cells of each row of one of Fifth's CSV files, by column, up
/// to its first quoted one, as the numbers come before the text
pub fn plain_rows(file: &str) -> Vec<BTreeMap<String, String>> {
    let text = std::fs::read_to_string(private(&format!("systems/fifth/{file}"))).unwrap();
    let mut lines = text.lines();
    let header: Vec<String> = lines.next().unwrap().split(',').map(String::from).collect();
    lines
        .map(|l| {
            let plain = l.find(",\"").map_or(l, |i| &l[..i]);
            header
                .iter()
                .cloned()
                .zip(plain.split(',').map(String::from))
                .collect()
        })
        .collect()
}

/// The rows of a CSV file of the game system, quoted cells with commas and
/// lines in them whole: a row for each, its cells by the header's column.
pub fn csv_table(file: &str) -> Vec<BTreeMap<String, String>> {
    let text = std::fs::read_to_string(private("systems/fifth").join(file)).unwrap();
    let mut rows: Vec<Vec<String>> = vec![];
    let (mut row, mut cell, mut quoted) = (vec![], String::new(), false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, quoted) {
            ('"', true) if chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            ('"', _) => quoted = !quoted,
            (',', false) => row.push(std::mem::take(&mut cell)),
            ('\n', false) => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            (c, _) => cell.push(c),
        }
    }
    let header = rows.remove(0);
    rows.into_iter()
        .map(|r| header.iter().cloned().zip(r).collect())
        .collect()
}
