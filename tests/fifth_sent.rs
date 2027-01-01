//! What of Fifth is sent to the browser's module (see What the module is sent
//! in Charming's docs/page/module.md), which a change to Fifth can change: how
//! much it is, and that no monster is in it. That the game sent plays as the
//! whole one is fifth_module_cut.rs's.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod support;
use support::private;

use charming_rpg_dsl::model::GameDefinition;
use charming_rpg_engine::draft;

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
