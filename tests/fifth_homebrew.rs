//! The three homebrew items a player brought to a GM running Fifth, written
//! as the player described them, with what a definition gives, a hidden
//! grant and a roll scaled (see What a definition gives and A roll scaled
//! in docs/dsl/rolls.md): Paladin's Battle Vestments, the Ring of the Everbright
//! Warder and a Gem of Proficiency.

#![allow(clippy::unwrap_used)] // unwrap is allowed in tests (see AGENTS.md)

mod support;

mod fifth;
use fifth::*;

const HOMEBREW: &str = r#"
# "2 less from every hit, and half the healing the wearer gives"
status "battle_vestments" {
  applies_to  = creature
  label       = "Battle vestments"
  description = "2 less from every hit; half the healing you give."

  roll_modifier {
    holder   = "rolled_against"
    rolls    = [damage]
    add      = -2
    at_least = 0
  }
  roll_modifier {
    rolls = [healing]
    scale = 0.5
    round = "down"
  }
}

definition "paladins_battle_vestments" {
  type        = wearable
  name        = "Paladin's Battle Vestments"
  description = "2 less from every hit, and half the healing the wearer gives."

  grant "ward" {
    status = battle_vestments
    label  = "While worn: 2 less from every hit, half the healing you give"
    when   = while_worn(self, bearer)
  }
}

# "Wisdom set to 20 and +2 AC while attuned, and more, kept secret, from
# 12th level"
status "everbright_ward" {
  applies_to  = creature
  label       = "Everbright ward"
  description = "Wisdom 20, and +2 AC."

  bonus {
    AC = 2
  }
  final {
    WIS = max(under.WIS, 20)
  }
}

definition "everbright_radiance" {
  type        = item_power
  name        = "Everbright radiance"
  description = "The ring's light, kept secret until 12th level."
}

definition "ring_of_the_everbright_warder" {
  type        = wearable
  name        = "Ring of the Everbright Warder"
  description = "A ring of pale gold, warm to the touch."
  ATTUNEMENT  = true

  grant "ward" {
    status = everbright_ward
    label  = "While attuned: Wisdom 20, +2 AC"
    when   = while_attuned(self, bearer)
  }
  grant "radiance" {
    ability = everbright_radiance
    label   = "From 12th level, attuned: Radiance"
    when    = while_attuned(self, bearer) && from_level(self, bearer, 12)
    hidden  = true
  }
}

# "+2 to the proficiency bonus, for anything the holder is proficient in"
status "gem_of_proficiency" {
  applies_to  = creature
  label       = "Gem of Proficiency"
  description = "+2 to the proficiency bonus."

  bonus {
    PROF = 2
  }
}

definition "gem_of_proficiency" {
  type        = magic_item
  name        = "Gem of Proficiency"
  description = "+2 to the proficiency bonus, for anything the holder is proficient in."

  grant "proficiency" {
    status = gem_of_proficiency
  }
}
"#;

fn homebrew(seed: u64) -> Game<MemoryStorage> {
    let same = ("entity \"brannoc\"", "entity \"brannoc\"");
    let defs = crypt_defs_with(HOMEBREW, same, "homebrew");
    Game::create_seeded(
        defs,
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        seed,
    )
    .unwrap()
}

fn set(game: &mut Game<MemoryStorage>, who: EntityId, attribute: &str, value: Value) {
    let edit = Edit::Set {
        entity: who,
        attribute: attribute.into(),
        value,
    };
    game.edit(edit, None).unwrap();
}

/// Makes an item of a definition, named as a GM would name it, and puts it
/// in a slot or the pack.
fn wear(
    game: &mut Game<MemoryStorage>,
    who: EntityId,
    definition: &str,
    name: &str,
    holder: &str,
) -> EntityId {
    let made = Edit::Create {
        description: None,
        key: Some(definition.into()),
        name: name.into(),
        entity_type: None,
        definition: Some(definition.into()),
        location: None,
        holder: None,
        values: BTreeMap::new(),
    };
    game.edit(made, None).unwrap();
    let it = id(game, definition);
    let into = Edit::Move {
        entity: it,
        to: who,
        holder: Some(holder.into()),
    };
    game.edit(into, None).unwrap();
    it
}

fn gm() -> Viewer {
    Viewer::gm(None)
}

#[test]
fn the_ring_sets_wisdom_and_adds_to_ac_while_attuned_and_explain_names_it() {
    let mut game = homebrew(1);
    let brannoc = id(&game, "brannoc");
    let (ac, wis) = (number(&game, brannoc, "AC"), number(&game, brannoc, "WIS"));
    let ring = wear(
        &mut game,
        brannoc,
        "ring_of_the_everbright_warder",
        "Ring of the Everbright Warder",
        "focus",
    );
    assert_eq!(number(&game, brannoc, "AC"), ac);
    set(&mut game, ring, "ATTUNED", Value::Bool(true));
    assert_eq!(number(&game, brannoc, "AC"), ac + 2);
    assert_eq!(number(&game, brannoc, "WIS"), 20);
    assert!(wis < 20);
    // Wisdom's modifier follows its score
    assert_eq!(number(&game, brannoc, "WIS_MOD"), 5);
    let e = game.explain(brannoc, "AC", gm()).unwrap();
    let part = e
        .parts
        .iter()
        .find(|p| p.label == "Everbright ward")
        .unwrap();
    assert_eq!(part.by, "2");
    assert_eq!(
        part.given_by.as_deref(),
        Some("Ring of the Everbright Warder")
    );
    assert_eq!(
        part.given_as.as_deref(),
        Some("While attuned: Wisdom 20, +2 AC")
    );
    // Taken off, it ends
    let off = Edit::Move {
        entity: ring,
        to: id(&game, "crypt"),
        holder: None,
    };
    game.edit(off, None).unwrap();
    assert_eq!(number(&game, brannoc, "AC"), ac);
    assert_eq!(number(&game, brannoc, "WIS"), wis);
}

#[test]
fn the_rings_radiance_is_kept_from_its_player_until_12th_level() {
    let mut game = homebrew(1);
    let brannoc = id(&game, "brannoc");
    hold(&mut game, brannoc, "ring_of_the_everbright_warder", "focus");
    let ring = id(&game, "ring_of_the_everbright_warder_held");
    set(&mut game, ring, "ATTUNED", Value::Bool(true));
    let player = Viewer::player(Some(brannoc));
    let told = |game: &Game<MemoryStorage>| -> Vec<String> {
        game.grants_of(ring, player)
            .into_iter()
            .map(|g| g.label)
            .collect()
    };
    assert_eq!(told(&game), ["While attuned: Wisdom 20, +2 AC"]);
    let gm_sees = game.grants_of(ring, gm());
    assert!(gm_sees[1].hidden && !gm_sees[1].holds);
    let powers = |game: &Game<MemoryStorage>| -> Vec<String> {
        game.abilities_of(brannoc, gm())
            .into_iter()
            .map(|a| a.name)
            .filter(|n| n.contains("Everbright"))
            .collect()
    };
    assert!(powers(&game).is_empty());
    set(&mut game, brannoc, "LEVEL", Value::whole(12));
    assert_eq!(powers(&game), ["Everbright radiance"]);
    assert_eq!(
        told(&game),
        [
            "While attuned: Wisdom 20, +2 AC",
            "From 12th level, attuned: Radiance"
        ]
    );
}

#[test]
fn the_gem_adds_two_to_what_its_holder_is_proficient_in() {
    let mut game = homebrew(1);
    let brannoc = id(&game, "brannoc");
    let (prof, str_save, dex_save) = (
        number(&game, brannoc, "PROF"),
        number(&game, brannoc, "STR_SAVE"),
        number(&game, brannoc, "DEX_SAVE"),
    );
    // Carried, it needs no attunement
    hold(&mut game, brannoc, "gem_of_proficiency", "pack");
    assert_eq!(number(&game, brannoc, "PROF"), prof + 2);
    // Brannoc is proficient in Strength saves, not Dexterity's
    assert_eq!(number(&game, brannoc, "STR_SAVE"), str_save + 2);
    assert_eq!(number(&game, brannoc, "DEX_SAVE"), dex_save);
}

#[test]
fn the_vestments_take_two_from_every_hit_and_never_below_none() {
    for (plus, lost) in [(5, 3), (1, 0)] {
        let mut game = homebrew(1);
        let brannoc = id(&game, "brannoc");
        hold(&mut game, brannoc, "paladins_battle_vestments", "cloak");
        let before = number(&game, brannoc, "HP");
        let blow = BTreeMap::from([
            ("plus".to_string(), Value::whole(plus)),
            ("kind".to_string(), Value::String("piercing".into())),
        ]);
        accepted(game.run_command("deal_damage", &[brannoc], blow).unwrap());
        assert_eq!(before - number(&game, brannoc, "HP"), lost, "{plus}");
    }
}

#[test]
fn the_vestments_halve_the_healing_their_wearer_gives() {
    for seed in 1..=5 {
        let mut game = homebrew(seed);
        let brannoc = id(&game, "brannoc");
        hold(&mut game, brannoc, "paladins_battle_vestments", "cloak");
        set(&mut game, brannoc, "HP", Value::whole(5));
        let mut given = offer(&game, brannoc, "drink_potion", "Use Potion of Healing");
        given.insert("drinker".into(), Input::Entity(brannoc));
        accepted(take(&mut game, brannoc, "drink_potion", given));
        let roll = last_roll(&game, "healing");
        // A Potion of Healing: 2d4 + 2, all of it halved, rounded down
        let whole = roll.parts[0]
            .total
            .checked_add(roll.parts[1].total)
            .unwrap();
        let halved = whole
            .div_whole(
                charming_rpg_dsl::decimal::Decimal::from_int(2).unwrap(),
                charming_rpg_dsl::decimal::Rounding::Floor,
            )
            .unwrap();
        assert_eq!(roll.total, halved, "{roll:?}");
        assert_eq!(
            number(&game, brannoc, "HP"),
            5 + halved.to_string().parse::<i64>().unwrap()
        );
    }
}

#[test]
fn explain_names_the_ring_which_sets_wisdom() {
    let mut game = homebrew(1);
    let brannoc = id(&game, "brannoc");
    let ring = wear(
        &mut game,
        brannoc,
        "ring_of_the_everbright_warder",
        "Ring of the Everbright Warder",
        "focus",
    );
    set(&mut game, ring, "ATTUNED", Value::Bool(true));
    let e = game.explain(brannoc, "WIS", gm()).unwrap();
    assert_eq!(e.value, "20");
    let part = e
        .parts
        .iter()
        .find(|p| p.fin)
        .unwrap_or_else(|| panic!("{e:?}"));
    assert_eq!(part.by, "20");
    assert_eq!(
        part.given_by.as_deref(),
        Some("Ring of the Everbright Warder")
    );
}

/// "While worn or held" holds for a magic item worn, and not for one only
/// carried, as SRD 5.2.1 says of a magic item meant to be worn; one whose
/// text says it works on one's person, `carried`, works from the pack. The
/// MVP 50 play-test found the first counted carried, which Fifth then
/// allowed.
#[test]
fn a_magic_item_gives_while_worn_and_not_carried_unless_it_says() {
    let extra = r#"
definition "worn_gem" {
  type = magic_item
  name = "Worn gem"
}

grant "proficiency" {
  of     = definition.worn_gem
  status = gem_of_proficiency
  when   = while_worn(self, bearer)
}

definition "carried_gem" {
  type    = magic_item
  name    = "Carried gem"
  WORN_ON = "carried"
}

grant "proficiency" {
  of     = definition.carried_gem
  status = gem_of_proficiency
  when   = while_worn(self, bearer)
}
"#;
    let same = ("entity \"brannoc\"", "entity \"brannoc\"");
    let defs = crypt_defs_with(&format!("{HOMEBREW}{extra}"), same, "worn_gem");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let brannoc = id(&game, "brannoc");
    let prof = number(&game, brannoc, "PROF");
    hold(&mut game, brannoc, "worn_gem", "pack");
    assert_eq!(number(&game, brannoc, "PROF"), prof, "carried, not worn");
    let gem = id(&game, "worn_gem_held");
    let on = Edit::Move {
        entity: gem,
        to: brannoc,
        holder: Some("worn".into()),
    };
    game.edit(on, None).unwrap();
    assert_eq!(number(&game, brannoc, "PROF"), prof + 2);

    let mut game = Game::create_seeded(
        crypt_defs_with(&format!("{HOMEBREW}{extra}"), same, "carried_gem"),
        MemoryStorage::default(),
        Box::new(FixedClock(0)),
        1,
    )
    .unwrap();
    hold(&mut game, brannoc, "carried_gem", "pack");
    assert_eq!(number(&game, brannoc, "PROF"), prof + 2, "on his person");
}

/// The vestments' floor is said as one, "at least 0", in the Event Log's
/// damage line.
#[test]
fn the_vestments_floor_is_said_in_the_log() {
    let mut game = homebrew(1);
    let brannoc = id(&game, "brannoc");
    hold(&mut game, brannoc, "paladins_battle_vestments", "cloak");
    let blow = BTreeMap::from([
        ("plus".to_string(), Value::whole(1)),
        ("kind".to_string(), Value::String("piercing".into())),
    ]);
    accepted(game.run_command("deal_damage", &[brannoc], blow).unwrap());
    let said = format!("{:?}", game.timeline().unwrap());
    assert!(said.contains("(Battle vestments, at least 0)"), "{said}");
}
