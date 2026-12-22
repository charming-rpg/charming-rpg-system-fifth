//! Characters of a design's party, and their pictures.

use super::*;

/// `made` written as a character of a scenario, as the Party writes it, and
/// held to the game's process, as `charming-rpg check` holds it: what is wrong,
/// if anything.
fn party_check(game: &GameDefinition, made: &Draft, key: &str) -> Result<(), String> {
    let entity = draft::entity_hcl(game, key, Some("crypt"), &edit::made_from(made)).unwrap();
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("party_{key}"));
    std::fs::create_dir_all(&dir).unwrap();
    let scenario =
        std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
    std::fs::write(
        dir.join("scenario.charmrpg"),
        format!("{scenario}\n{entity}"),
    )
    .unwrap();
    draft::check_dirs(&[private("systems/fifth"), dir])
        .map(|_| ())
        .map_err(|f| format!("{}\n{entity}", f.render()))
}

/// A monk made in the Party, at 1st level and at 3rd, is checked clean, and
/// so is one whose class was another first: the maker writes only the steps
/// which apply to the character, not those a change of class left its
/// draft holding (the Party's monk, in What building The Crypt with the
/// Party found, in BACKLOG.md).
#[test]
fn a_monk_made_in_the_party_is_checked_clean() {
    let monk = made_as("monk");
    let mut made = edit::made_from(&monk.draft);
    party_check(&monk.game, &made, "monk1").unwrap_or_else(|e| panic!("{e}"));
    for level in 2..=3 {
        let mut next = Maker {
            game: monk.game.clone(),
            draft: draft::new_level(&monk.game, &made).unwrap(),
        };
        next.pick("class", &["monk"]);
        next.complete();
        made = edit::made_from(&next.draft);
        party_check(&monk.game, &made, &format!("monk{level}")).unwrap_or_else(|e| panic!("{e}"));
    }

    // A wizard or a warlock made, then a monk: their spells and invocations
    // stay in the draft, and are not the monk's to write
    for first in ["wizard", "warlock", "rogue"] {
        let mut m = made_as(first);
        m.pick("class", &["monk"]);
        m.complete();
        let written = draft::choices_hcl(&m.game, &edit::made_from(&m.draft)).unwrap();
        for step in ["spellbook", "invocations", "expertise"] {
            assert!(
                !written.contains(&format!("step \"{step}\"")),
                "{first}: {written}"
            );
        }
        party_check(
            &m.game,
            &edit::made_from(&m.draft),
            &format!("{first}_monk"),
        )
        .unwrap_or_else(|e| panic!("{first} then monk: {e}"));
    }
}

/// What each class's kit wears, SRD 5.2.1's Core Traits of each class: the
/// armour and shield worn as the maker opens its steps, so pressing Next
/// leaves them worn, and a character made for a design, with levels, keeps
/// them (the play-test of 2026-12-12: Brannoc, whose Chain mail was pressed
/// again and so taken off, was at AC 12 with nothing equipped, and the
/// step's words said nothing of it).
#[test]
fn every_kit_is_worn_and_the_step_says_so_until_it_is_taken_off() {
    let worn = [
        ("barbarian", "barbarian_kit", None, false),
        ("bard", "bard_kit", Some("leather"), false),
        ("cleric", "cleric_kit", Some("chain_shirt"), true),
        ("druid", "druid_kit", Some("leather"), true),
        ("fighter", "fighter_kit_a", Some("chain_mail"), false),
        ("fighter", "fighter_kit_b", Some("studded_leather"), false),
        ("monk", "monk_kit", None, false),
        ("paladin", "paladin_kit", Some("chain_mail"), true),
        ("ranger", "ranger_kit", Some("studded_leather"), false),
        ("rogue", "rogue_kit", Some("leather"), false),
        ("sorcerer", "sorcerer_kit", None, false),
        ("warlock", "warlock_kit", Some("leather"), false),
        ("wizard", "wizard_kit", None, false),
    ];
    for (class, kit, armour, shield) in worn {
        let mut m = made_as(class);
        m.pick("class_kit", &[kit]);
        m.complete();
        let done = m.finish();
        assert_eq!(
            held(&done, "armour"),
            armour.into_iter().collect::<Vec<_>>(),
            "{kit}"
        );
        assert_eq!(held(&done, "shield").len(), usize::from(shield), "{kit}");
        let hand = m.short("weapon");
        assert!(hand.contains("is chosen and in your hand"), "{kit}: {hand}");
        m.pick("weapon", &[]);
        assert!(m.short("weapon").contains("is not in your hand"), "{kit}");
        m.complete();
        let said = m.short("armour");
        let shield_said = m.short("shield");
        if let Some(armour) = armour {
            assert!(said.contains("is chosen and worn"), "{kit}: {said}");
            // Pressed again, it is off, and the words say so
            m.pick("armour", &[]);
            let said = m.short("armour");
            assert!(said.contains("is not worn"), "{kit}: {said}");
            assert!(held(&m.finish(), "armour").is_empty(), "{kit}");
            m.pick("armour", &[armour]);
            assert!(m.short("armour").contains("is chosen and worn"), "{kit}");
        } else {
            assert!(!said.contains("Your kit"), "{kit}: {said}");
        }
        if shield {
            assert!(
                shield_said.contains("is chosen and carried"),
                "{kit}: {shield_said}"
            );
        } else {
            assert!(!shield_said.contains("Your kit"), "{kit}: {shield_said}");
        }
    }
}

/// A fighter made for a design keeps what the kit wears through the levels
/// and the entity written for the scenario: Chain mail and Defense, AC 17.
#[test]
fn a_kit_worn_stays_worn_through_levels_in_a_design() {
    let mut m = made_as("fighter");
    m.pick("class_kit", &["fighter_kit_a"]);
    m.pick("style", &["defense"]);
    m.complete();
    let mut made = edit::made_from(&m.draft);
    for _ in 2..=3 {
        let mut next = Maker {
            game: m.game.clone(),
            draft: draft::new_level(&m.game, &made).unwrap(),
        };
        next.pick("class", &["fighter"]);
        next.complete();
        made = edit::made_from(&next.draft);
    }
    let entity = draft::entity_hcl(&m.game, "brannoc2", Some("crypt"), &made).unwrap();
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("party_kit_worn");
    std::fs::create_dir_all(&dir).unwrap();
    let scenario =
        std::fs::read_to_string(private("scenarios/fifth_crypt/scenario.charmrpg")).unwrap();
    std::fs::write(
        dir.join("scenario.charmrpg"),
        format!("{scenario}\n{entity}"),
    )
    .unwrap();
    let defs = support::load_cached(&private("systems/fifth"), &dir);
    let world =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let id = world.by_key("brannoc2").unwrap();
    assert_eq!(world.attribute(id, "AC").unwrap(), Value::whole(17));
}

/// Each class's, species' and background's picture says where its figure is,
/// so a crop to a card shows its head (What players said of making a
/// character); the soldier's has no figure to keep.
#[test]
fn every_picture_of_an_origin_says_where_its_figure_is() {
    let m = Maker::new("Hale", 1);
    for step in ["class", "species", "background"] {
        let page = draft::options(&m.game, &m.draft, step, None, None, 1).unwrap();
        let mut seen = 0;
        for o in page.options.iter().filter(|o| o.image.is_some()) {
            seen += 1;
            let wanted = o.id != "soldier";
            assert_eq!(o.image_focus.is_some(), wanted, "{step} {}", o.id);
            assert!(o.image_focus.is_none_or(|f| f <= 100));
        }
        assert!(seen >= 4, "{step}");
    }
    let page = draft::options(&m.game, &m.draft, "species", None, None, 1).unwrap();
    let gnome = page.options.iter().find(|o| o.id == "gnome").unwrap();
    assert_eq!(gnome.image_focus, Some(15));
}

/// Each origin and general feat has its picture, which is in the art folder,
/// and says where its subject is, as a class's does (What players said of
/// making a character): the origin feat step offers each with it.
#[test]
fn every_feat_has_a_picture() {
    let m = Maker::new("Hale", 1);
    let art = private("systems/fifth/art");
    let mut seen = 0;
    for d in m
        .game
        .definitions
        .iter()
        .filter(|d| d.entity_type == "origin_feat" || d.entity_type == "general_feat")
    {
        seen += 1;
        let image = d
            .image
            .as_deref()
            .unwrap_or_else(|| panic!("{} has no picture", d.name));
        assert!(art.join(image).is_file(), "{}: no {image}", d.name);
        assert!(d.image_focus.is_some_and(|f| f <= 100), "{}", d.name);
    }
    assert!(seen > 60, "{seen}");
    let mut m = m;
    m.pick("class", &["fighter"]);
    m.pick("species", &["human"]);
    m.pick("background", &["sage"]);
    let page = draft::options(&m.game, &m.draft, "origin_feat", None, None, 1).unwrap();
    assert!(!page.options.is_empty());
    for o in &page.options {
        assert!(o.image.is_some() && o.image_focus.is_some(), "{}", o.id);
    }
}
