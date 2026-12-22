//! The sheet beside the steps, and what each step says.

use super::*;

/// A weapon's Light property is said as one, so "Light: Yes" on its form or
/// card does not read as a weapon which glows (a review of the Editor,
/// 2026-12-10).
#[test]
fn a_weapons_light_property_is_not_said_as_a_glow() {
    let game = fifth();
    let got = game.attribute("weapon", "LIGHT").unwrap();
    assert_eq!(got.label.as_deref(), Some("Light (weapon property)"));
}

/// A tool's card in the maker is its text set out, its ability and weight
/// first, then what it is used and crafts for, not one run-on line.
#[test]
fn a_tools_card_is_set_out_in_paragraphs() {
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["fighter"]);
    m.pick("background", &["soldier"]);
    let options = draft::options(&m.game, &m.draft, "background_tool", None, None, 1)
        .unwrap()
        .options;
    assert!(!options.is_empty());
    for o in &options {
        let text = o.help.clone().or(o.short.clone()).unwrap_or_default();
        let first = text.split("\n\n").next().unwrap();
        assert!(first.starts_with("**Ability:**"), "{}: {text}", o.id);
        assert!(first.len() < 80, "{}: {first}", o.id);
        assert!(text.contains("\n\n**Utilize:**"), "{}: {text}", o.id);
    }
}

/// An alignment is one of SRD 5.2.1's nine, chosen as a character is made
/// or left for later, and the Features page says it when there is one.
#[test]
fn an_alignment_is_chosen_or_left_for_later() {
    let mut m = a_druid("warden");
    m.pick("cantrips", &["druidcraft", "produce_flame"]);
    m.pick(
        "prepared",
        &[
            "animal_friendship",
            "cure_wounds",
            "faerie_fire",
            "thunderwave",
        ],
    );
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    let sheet = draft::finished_sheet(&m.game, &done, Some("features")).unwrap();
    assert!(
        rows(&sheet, "features").iter().all(|r| r.0 != "Alignment"),
        "none chosen, none said"
    );

    assert_eq!(
        m.ids("alignment"),
        [
            "lawful_good",
            "neutral_good",
            "chaotic_good",
            "lawful_neutral",
            "neutral",
            "chaotic_neutral",
            "lawful_evil",
            "neutral_evil",
            "chaotic_evil"
        ]
    );
    m.pick("alignment", &["neutral_good"]);
    let done = m.finish();
    let sheet = draft::finished_sheet(&m.game, &done, Some("features")).unwrap();
    assert_eq!(row(&sheet, "features", "Alignment"), "Neutral good");
}

/// A backstory is asked for last, just before Review, once every choice
/// is made, as SRD 5.2.1's Step 5 fills in the details: several lines of
/// the player's own words, or left for later, and the Notes page has it,
/// for its player and the GM, to write as they play (What players said of
/// making a character, in BACKLOG.md).
#[test]
fn a_backstory_is_written_as_a_character_is_made_and_kept_on_its_notes() {
    let mut m = a_druid("warden");
    m.pick("cantrips", &["druidcraft", "produce_flame"]);
    m.pick(
        "prepared",
        &[
            "animal_friendship",
            "cure_wounds",
            "faerie_fire",
            "thunderwave",
        ],
    );
    let steps = m.steps();
    let at = |id: &str| steps.iter().position(|s| s == id).unwrap();
    assert_eq!(at("backstory") + 1, at("review"), "{steps:?}");
    assert!(
        m.short("backstory").starts_with(
            "How did your character spend the years leading up to a life of adventure?"
        )
    );
    let view = draft::view(&m.game, &m.draft).unwrap();
    let step = view.steps.iter().find(|s| s.id == "backstory").unwrap();
    assert!(step.multiline);
    assert_eq!(step.required, Some(false));
    // Left empty, nothing is wanted of it
    assert!(m.problems().is_empty(), "{:?}", m.problems());

    let story = "Raised on a *fishing boat* off the Salt Coast.\n\n- Owes the harbourmaster\n- Left a sister behind";
    draft::choose(
        &m.game,
        &mut m.draft,
        "backstory",
        &Request::Text { text: story.into() },
    )
    .unwrap();
    // Markup is refused, as in a note
    let refused = draft::choose(
        &m.game,
        &mut m.draft,
        "backstory",
        &Request::Text {
            text: "<script>".into(),
        },
    );
    assert!(
        matches!(&refused, Err(DraftError::Refused(e)) if e.starts_with("Backstory is plain text")),
        "{refused:?}"
    );
    let done = m.finish();
    assert_eq!(
        done.attributes.get("BACKSTORY"),
        Some(&charming_rpg_engine::world::Value::String(story.into()))
    );
    let sheet = draft::finished_sheet(&m.game, &done, Some("notes")).unwrap();
    let backstory = parts(&sheet)
        .into_iter()
        .find_map(|p| match p {
            PartModel::Text {
                path,
                value,
                writes,
                seen_by,
                ..
            } if path == "notes/backstory/backstory" => {
                Some((value.text.clone(), writes.clone(), seen_by.clone()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no backstory on the Notes page"));
    assert_eq!(
        backstory,
        (
            story.to_string(),
            Some("BACKSTORY".to_string()),
            "some".to_string()
        )
    );
}

/// A portrait is asked for near the end, just before the backstory, one of
/// the player's own pictures or left for later, a detail of SRD 5.2.1's Step
/// 5, Fill in Details; it is the character's, not a value its sheet reads
/// (A character's portrait in docs/engine/characters.md).
#[test]
fn a_portrait_is_asked_for_before_the_backstory_and_may_be_left_for_later() {
    let mut m = a_druid("warden");
    m.pick("cantrips", &["druidcraft", "produce_flame"]);
    m.pick(
        "prepared",
        &[
            "animal_friendship",
            "cure_wounds",
            "faerie_fire",
            "thunderwave",
        ],
    );
    let steps = m.steps();
    let at = |id: &str| steps.iter().position(|s| s == id).unwrap();
    assert_eq!(at("portrait") + 1, at("backstory"), "{steps:?}");
    let view = draft::view(&m.game, &m.draft).unwrap();
    let step = view.steps.iter().find(|s| s.id == "portrait").unwrap();
    assert_eq!(step.kind, draft::StepViewKind::Picture);
    assert_eq!(step.picture, None);

    // It offers the game's own pictures of what was chosen: the class, the
    // species and the background, which a newcomer in no world may choose
    let offered: Vec<(&str, &str)> = step
        .offered
        .iter()
        .map(|o| (o.id.as_str(), o.label.as_str()))
        .collect();
    assert_eq!(
        offered,
        [
            ("art:class_druid.webp", "Druid"),
            ("art:species_dwarf.webp", "Dwarf"),
            ("art:background_soldier.webp", "Soldier"),
        ]
    );
    let refused = draft::choose(
        &m.game,
        &mut m.draft,
        "portrait",
        &Request::Picture {
            asset: Some("art:class_rogue.webp".into()),
        },
    );
    assert!(refused.is_err(), "a rogue's picture is not offered a druid");

    // Left for later, nothing is wanted of it, and the character has none
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let plain = m.finish();
    assert_eq!(plain.portrait, None);

    // Chosen, it is the character's portrait, and changes nothing the rules read
    draft::choose(
        &m.game,
        &mut m.draft,
        "portrait",
        &Request::Picture {
            asset: Some("pip-1".into()),
        },
    )
    .unwrap();
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let done = m.finish();
    assert_eq!(done.portrait.as_deref(), Some("pip-1"));
    // One of the game's own is the portrait as well, and no more costly
    draft::choose(
        &m.game,
        &mut m.draft,
        "portrait",
        &Request::Picture {
            asset: Some("art:species_dwarf.webp".into()),
        },
    )
    .unwrap();
    let game_own = m.finish();
    assert_eq!(game_own.portrait.as_deref(), Some("art:species_dwarf.webp"));
    assert_eq!(
        (&game_own.name, &game_own.attributes, &game_own.items),
        (&plain.name, &plain.attributes, &plain.items)
    );
    draft::choose(
        &m.game,
        &mut m.draft,
        "portrait",
        &Request::Picture {
            asset: Some("pip-1".into()),
        },
    )
    .unwrap();
    assert_eq!(
        (&done.name, &done.attributes, &done.items),
        (&plain.name, &plain.attributes, &plain.items)
    );
    // A library keeps the choices without it
    let kept = edit::made_from(&m.draft).without_pictures();
    assert_eq!(draft::finish(&m.game, &kept).unwrap().portrait, None);
}

/// The proficiency bonus is SRD 5.2.1's, read from the table by level, so
/// it is explained as read from the level, not as 2 with a 0 the level
/// adds (A human QA pass, 3, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn the_proficiency_bonus_is_explained_by_level() {
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["monk"]);
    let why = draft::explain(&m.game, &m.draft, "PROF").unwrap();
    let charming_rpg_engine::explain::Explained::Derived {
        value,
        reads,
        terms,
        ..
    } = why.start
    else {
        panic!("{why:?}");
    };
    assert_eq!(value, "2");
    assert!(terms.is_empty(), "{terms:?}");
    assert_eq!(
        reads
            .iter()
            .map(|r| r.attribute.as_deref())
            .collect::<Vec<_>>(),
        [Some("LEVEL")]
    );
}

/// A choice another change leaves impossible is taken off, and what would
/// be taken off can be asked first (A human QA pass, 5 to 7): an elf made a
/// gnome loses Drow, as its lineage step asks again; made a dwarf, whose
/// lineage step no longer applies, likewise; and a sage made a soldier loses
/// the Intelligence a soldier cannot raise.
#[test]
fn a_change_takes_off_what_it_leaves_impossible_and_says_so_first() {
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["monk"]);
    m.pick("species", &["elf"]);
    m.pick("lineage", &["drow"]);
    let gnome = draft::Request::Picked {
        chosen: vec!["gnome".to_string()],
    };
    let asked = draft::takes_off(&m.game, &m.draft, "species", &gnome).unwrap();
    assert_eq!(
        asked,
        [draft::TakenOff {
            step: "lineage".into(),
            label: "Lineage".into(),
            chosen: vec!["Drow".into()],
        }]
    );
    // Asking changes nothing
    assert_eq!(m.ids_chosen("lineage"), ["drow"]);
    let taken = draft::choose(&m.game, &mut m.draft, "species", &gnome).unwrap();
    assert_eq!(taken, asked);
    assert!(m.ids_chosen("lineage").is_empty());
    assert!(
        !m.problems()
            .iter()
            .any(|p| p.contains("cannot be chosen now")),
        "{:?}",
        m.problems()
    );

    m.pick("lineage", &["rock_gnome"]);
    m.pick("species", &["dwarf"]);
    assert!(m.ids_chosen("lineage").is_empty());

    m.pick("background", &["sage"]);
    m.give("background_scores", "INT_BG", Decimal::from_int(2).unwrap());
    m.give("background_scores", "WIS_BG", Decimal::from_int(1).unwrap());
    let soldier = draft::Request::Picked {
        chosen: vec!["soldier".to_string()],
    };
    let asked = draft::takes_off(&m.game, &m.draft, "background", &soldier).unwrap();
    let increases = asked
        .iter()
        .find(|t| t.step == "background_scores")
        .unwrap();
    assert_eq!(increases.chosen, ["Intelligence 2", "Wisdom 1"]);
}

/// A spell save DC is explained as what it adds up from, through Fifth's
/// `spell_dc` function: 8, the proficiency bonus and the modifier, and a
/// drow's darkvision as the largest of the elf's and its own (A human QA
/// pass, 13 and 14, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn a_save_dc_adds_up_and_darkvision_says_which_it_took() {
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["cleric"]);
    m.pick("species", &["elf"]);
    m.pick("lineage", &["drow"]);
    let dc = draft::explain(&m.game, &m.draft, "spells/casting/dc").unwrap();
    let charming_rpg_engine::explain::Explained::Derived { terms, .. } = &dc.start else {
        panic!("{dc:?}")
    };
    let shown: Vec<(&str, Vec<&str>)> = terms
        .iter()
        .map(|t| {
            (
                t.by.as_str(),
                t.reads.iter().filter_map(|r| r.label.as_deref()).collect(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("8", vec![]),
            ("2", vec!["Proficiency bonus"]),
            ("0", vec!["Wisdom modifier"]),
        ]
    );
    let dark = draft::explain(&m.game, &m.draft, "DARKVISION").unwrap();
    let charming_rpg_engine::explain::Explained::Derived { pick, picks, .. } = &dark.start else {
        panic!("{dark:?}")
    };
    assert_eq!(pick.as_deref(), Some("largest"));
    let by: Vec<(&str, &str)> = picks
        .iter()
        .map(|t| {
            (
                t.by.as_str(),
                t.reads.last().and_then(|r| r.name.as_deref()).unwrap_or(""),
            )
        })
        .collect();
    assert_eq!(by, [("0", "Bob"), ("60", "Elf"), ("120", "Drow")]);
}

/// A long list of options is sorted by name before it is paged, so a wizard's
/// spellbook is not in the order of the file it was written from, and a
/// short one keeps its author's order.
#[test]
fn a_long_list_of_options_is_sorted_by_name() {
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["wizard"]);
    let labels = |m: &Maker, step: &str| -> Vec<String> {
        let first = draft::options(&m.game, &m.draft, step, None, None, 1).unwrap();
        let mut out: Vec<String> = first.options.into_iter().map(|o| o.label).collect();
        for n in 2..=first.pages {
            let more = draft::options(&m.game, &m.draft, step, None, None, n).unwrap();
            out.extend(more.options.into_iter().map(|o| o.label));
        }
        out
    };
    let book = labels(&m, "spellbook");
    assert!(book.len() > 12, "{book:?}");
    let mut sorted = book.clone();
    sorted.sort_by_key(|l| l.to_lowercase());
    assert_eq!(book, sorted);
}

/// The character maker draws Fifth's species, spells, cantrips, feats and
/// backgrounds by Fifth's own cards, their facts first and then their text
/// (Fifth's fields in Fifth's PLAN.md); a species' card names the traits it gives,
/// as the sheet does once it is chosen.
#[test]
fn the_maker_draws_fifths_options_by_their_cards() {
    let cell = |card: &FormModel, path: &str| -> String {
        card.parts
            .iter()
            .find_map(|p| match p {
                PartModel::Row { path: x, value, .. } | PartModel::Text { path: x, value, .. }
                    if x == path =>
                {
                    Some(value.text.clone())
                }
                PartModel::Chips { path: x, chips, .. } if x == path => Some(
                    chips
                        .iter()
                        .map(|c| c.text.clone())
                        .collect::<Vec<_>>()
                        .join("; "),
                ),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no part `{path}` in {:?}", card.parts))
    };
    let card_of = |m: &Maker, step: &str, query: Option<&str>, id: &str| -> FormModel {
        let options = draft::options(&m.game, &m.draft, step, None, query, 1)
            .unwrap()
            .options;
        let o = options
            .iter()
            .find(|o| o.id == id)
            .unwrap_or_else(|| panic!("no {id} in {step}"));
        let card = o.card.clone().unwrap_or_else(|| panic!("{id}: no card"));
        assert!(card.errors.is_empty(), "{id}: {:?}", card.errors);
        *card
    };

    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["wizard"]);
    let species = draft::options(&m.game, &m.draft, "species", None, None, 1)
        .unwrap()
        .options;
    assert_eq!(species.len(), 9);
    for o in &species {
        let card = card_of(&m, "species", None, &o.id);
        assert_eq!(cell(&card, "card/creature_type"), "Humanoid");
        // Its brief says what it is like, not the SRD's lead-in to its traits
        let about = cell(&card, "card/about");
        assert!(!about.contains("special traits"), "{}: {about}", o.id);
        assert!(!about.contains("following"), "{}: {about}", o.id);
        assert!(about.len() < 140, "{}: {about}", o.id);
        let speed = if o.id == "goliath" {
            "35 feet"
        } else {
            "30 feet"
        };
        assert_eq!(cell(&card, "card/speed"), speed, "{}", o.id);
        // The traits its card names are those it gives
        let mut chosen = Maker::new("Bob", 1);
        chosen.pick("class", &["fighter"]);
        chosen.pick("species", &[&o.id]);
        let sheet = draft::sheet(&chosen.game, &chosen.draft, Some("character"), false).unwrap();
        let gives = chips(&sheet, "character/chosen/species_gives");
        let named: Vec<String> = cell(&card, "card/traits")
            .split("; ")
            .map(String::from)
            .collect();
        for name in &named {
            assert!(gives.contains(name), "{}: {name} not in {gives:?}", o.id);
        }
    }
    let dragonborn = card_of(&m, "species", None, "dragonborn");
    assert_eq!(cell(&dragonborn, "card/darkvision"), "60 feet");
    assert_eq!(
        cell(&dragonborn, "card/traits"),
        "Draconic Ancestry; Breath Weapon; Damage Resistance; Darkvision; Draconic Flight"
    );
    // Each trait with its text, which the card's ? opens
    let breath = dragonborn
        .parts
        .iter()
        .find_map(|p| match p {
            PartModel::Chips { path, chips, .. } if path == "card/traits" => {
                chips.iter().find(|c| c.text == "Breath Weapon").cloned()
            }
            _ => None,
        })
        .unwrap();
    assert!(
        breath
            .help
            .as_deref()
            .is_some_and(|h| h.contains("exhalation of magical energy")),
        "{breath:?}"
    );

    // A spell's header, as SRD 5.2.1 sets it out, in values
    let missile = card_of(&m, "spellbook", Some("Magic Missile"), "magic_missile");
    assert_eq!(
        cell(&missile, "card/line"),
        "*Level 1 Evocation (Sorcerer, Wizard)*"
    );
    assert_eq!(cell(&missile, "card/casting_time"), "Action");
    assert_eq!(cell(&missile, "card/range"), "120 feet");
    assert_eq!(cell(&missile, "card/components"), "V, S");
    assert_eq!(cell(&missile, "card/duration"), "Instantaneous");
    assert!(cell(&missile, "card/about").starts_with("You create three glowing darts"));
    let sleep = card_of(&m, "spellbook", Some("Sleep"), "sleep");
    assert_eq!(
        cell(&sleep, "card/components"),
        "V, S, M (a pinch of sand or rose petals)"
    );
    let bolt = card_of(&m, "cantrips", Some("Fire Bolt"), "fire_bolt");
    assert_eq!(
        cell(&bolt, "card/line"),
        "*Evocation Cantrip (Sorcerer, Wizard)*"
    );

    // A background's header as values, its equipment as text, and its
    // feat's name the name of the feat it gives
    for (id, abilities, feat, skills, tool) in [
        (
            "acolyte",
            "Intelligence, Wisdom, Charisma",
            "Magic Initiate (Cleric)",
            "Insight and Religion",
            "Calligrapher's supplies",
        ),
        (
            "criminal",
            "Dexterity, Constitution, Intelligence",
            "Alert",
            "Sleight of Hand and Stealth",
            "Thieves' tools",
        ),
        (
            "sage",
            "Constitution, Intelligence, Wisdom",
            "Magic Initiate (Wizard)",
            "Arcana and History",
            "Calligrapher's supplies",
        ),
        (
            "soldier",
            "Strength, Dexterity, Constitution",
            "Savage Attacker",
            "Athletics and Intimidation",
            "One kind of gaming sets",
        ),
    ] {
        let card = card_of(&m, "background", None, id);
        assert_eq!(cell(&card, "card/abilities"), abilities, "{id}");
        assert_eq!(cell(&card, "card/feat"), feat, "{id}");
        assert_eq!(cell(&card, "card/skills"), skills, "{id}");
        assert_eq!(cell(&card, "card/tool"), tool, "{id}");
        assert!(
            cell(&card, "card/about").starts_with("**Equipment:** Choose A or B: "),
            "{id}"
        );
        let mut given = Maker::new("Bob", 1);
        given.pick("class", &["fighter"]);
        given.pick("background", &[id]);
        let feats = draft::options(&given.game, &given.draft, "origin_feat", None, None, 1)
            .unwrap()
            .options;
        assert!(!feats.is_empty(), "{id}");
        for o in &feats {
            assert!(o.label.starts_with(feat), "{id}: {}", o.label);
            // Its card opens with a line of its own, not the SRD's lead-in
            let card = card_of(&given, "origin_feat", None, &o.id);
            let about = cell(&card, "card/about");
            let first = about.split("\n\n").next().unwrap();
            assert!(!first.contains("following benefits"), "{}: {first}", o.id);
            assert!(first.len() < 200, "{}: {first}", o.id);
        }
    }

    // A class's core traits, as values
    let fresh = Maker::new("Bob", 1);
    let fighter = card_of(&fresh, "class", None, "fighter");
    assert_eq!(cell(&fighter, "card/prime"), "Strength or Dexterity");
    assert_eq!(cell(&fighter, "card/hit_die"), "d10 per level");
    assert_eq!(cell(&fighter, "card/saves"), "Strength and Constitution");
    assert_eq!(
        cell(&fighter, "card/armour"),
        "light, medium, heavy, shields"
    );
    assert_eq!(cell(&fighter, "card/weapons"), "simple and martial");
    assert!(cell(&fighter, "card/skills").starts_with("Choose 2: "));
    assert!(!cell(&fighter, "card/about").contains("Hit die"));
    let monk = card_of(&fresh, "class", None, "monk");
    assert_eq!(cell(&monk, "card/prime"), "Dexterity and Wisdom");
    assert_eq!(cell(&monk, "card/armour"), "None");
    let bard = card_of(&fresh, "class", None, "bard");
    assert_eq!(cell(&bard, "card/tools"), "3 of musical instruments");
}

/// An empty list of spells says how to get some, not only "None" (A human
/// QA pass, 22, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn an_empty_spell_list_says_how_to_get_some() {
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["cleric"]);
    let sheet = draft::sheet(&m.game, &m.draft, Some("spells"), false).unwrap();
    let empty = parts(&sheet).into_iter().find_map(|p| match p {
        PartModel::Abilities {
            path,
            abilities,
            empty,
            ..
        } if path == "spells/known/cantrips" && abilities.is_empty() => empty.clone(),
        _ => None,
    });
    assert!(
        empty.as_deref().is_some_and(|e| e.starts_with("None yet:")),
        "{empty:?}"
    );
}

/// "Choose for me" in Ability scores: a fighter's row of SRD 5.2.1's
/// Standard Array by Class, for the standard array and for point buy, which
/// it costs exactly, and rolled scores placed in the same order (A human QA
/// pass, 18, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn ability_scores_suggest_the_classs_standard_array() {
    let suggested = |m: &Maker, step: &str| -> Vec<(String, String)> {
        draft::view(&m.game, &m.draft)
            .unwrap()
            .steps
            .into_iter()
            .find(|s| s.id == step)
            .unwrap()
            .suggested
    };
    let mut m = Maker::new("Bob", 1);
    m.pick("class", &["fighter"]);
    m.pick("method", &["standard_array"]);
    let fighter: Vec<(String, String)> = [
        ("STR_BASE", "15"),
        ("DEX_BASE", "14"),
        ("CON_BASE", "13"),
        ("INT_BASE", "8"),
        ("WIS_BASE", "10"),
        ("CHA_BASE", "12"),
    ]
    .iter()
    .map(|(a, v)| (a.to_string(), v.to_string()))
    .collect();
    assert_eq!(suggested(&m, "abilities"), fighter);
    // Given, they finish the step
    for (id, value) in &fighter {
        m.give("abilities", id, Decimal::parse(value).unwrap());
    }
    assert!(
        !m.problems().iter().any(|p| p.contains("still to give")),
        "{:?}",
        m.problems()
    );

    m.pick("method", &["point_buy"]);
    assert_eq!(suggested(&m, "point_buy"), fighter);
    for (id, value) in &fighter {
        m.give("point_buy", id, Decimal::parse(value).unwrap());
    }
    let view = draft::view(&m.game, &m.draft).unwrap();
    let points = view
        .budgets
        .iter()
        .find(|b| b.id == "ability_points")
        .unwrap();
    assert_eq!(points.left, "0");
}

/// Saving throws have a box of their own, apart from each ability's skills,
/// and a skill shows no tag of where its training came from (A human QA
/// pass, 31 and 33, in docs/REVIEW_FIFTH_CREATION.md).
#[test]
fn saves_have_their_own_box_and_skills_no_source_tags() {
    let mut m = Maker::new("Hale", 1);
    m.pick("class", &["fighter"]);
    m.origin(
        "human",
        "sage",
        ["INT_BG", "WIS_BG"],
        "feat_mi_wizard_int",
        true,
    );
    m.array([
        "STR_BASE", "DEX_BASE", "CON_BASE", "WIS_BASE", "CHA_BASE", "INT_BASE",
    ]);
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    let saves: Vec<String> = rows(&sheet, "saves").into_iter().map(|r| r.0).collect();
    assert_eq!(
        saves,
        [
            "Strength",
            "Dexterity",
            "Constitution",
            "Intelligence",
            "Wisdom",
            "Charisma"
        ]
    );
    // A fighter's Strength save adds the proficiency bonus: 15 is +2, and 2
    assert_eq!(row(&sheet, "saves", "Strength"), "+4");
    assert!(!rows(&sheet, "abilities").iter().any(|r| r.0 == "Save"));
    let tagged = parts(&sheet).into_iter().any(|p| {
        matches!(p, PartModel::Row { path, source: Some(_), .. } if path.contains("/abilities/"))
    });
    assert!(!tagged, "a skill row has a source tag");
}

/// Each saving throw is a derived value of its own, explained as what it
/// adds up from, and the sheet's Saving throws read them (SRD 5.2.1,
/// Saving Throws)
#[test]
fn each_save_is_a_derived_value_explained_as_a_sum() {
    let mut m = Maker::new("Hale", 1);
    m.pick("class", &["fighter"]);
    m.origin(
        "human",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.array([
        "STR_BASE", "DEX_BASE", "CON_BASE", "WIS_BASE", "CHA_BASE", "INT_BASE",
    ]);
    // Strength 15 and the soldier's 2: 17, +3, and a fighter's proficiency
    let why = draft::explain(&m.game, &m.draft, "STR_SAVE").unwrap();
    assert_eq!(why.label, "Strength saving throw");
    assert_eq!(why.value, "5");
    let charming_rpg_engine::explain::Explained::Derived { terms, .. } = &why.start else {
        panic!("{why:?}")
    };
    let shown: Vec<(&str, Vec<&str>)> = terms
        .iter()
        .map(|t| {
            (
                t.by.as_str(),
                t.reads.iter().filter_map(|r| r.label.as_deref()).collect(),
            )
        })
        .collect();
    assert_eq!(
        shown[..2],
        [
            ("3", vec!["Strength modifier"]),
            ("2", vec!["Proficiency bonus"])
        ]
    );
    // Intelligence is no fighter's save: its modifier alone
    let int = draft::explain(&m.game, &m.draft, "INT_SAVE").unwrap();
    assert_eq!(int.value, "-1");
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    assert_eq!(row(&sheet, "saves", "Strength"), "+5");
    assert_eq!(row(&sheet, "saves", "Intelligence"), "−1");
    let saves = parts(&sheet)
        .into_iter()
        .filter(
            |p| matches!(p, PartModel::Row { path, .. } if path.starts_with("character/saves/")),
        )
        .count();
    assert_eq!(saves, 6);
}

/// A fighter made at 3rd level: Review's sheet has the hit points of the
/// three levels, as the level is gained and when it is opened again with
/// its levels, as a design's character is to be edited; and a level's draft
/// is named for the character (the Crypt's play-test in the workshop).
#[test]
fn reviews_sheet_has_the_levels_hit_points() {
    let mut m = Maker::new("Brannoc", 1);
    m.pick("class", &["fighter"]);
    m.origin(
        "human",
        "soldier",
        ["DEX_BG", "CON_BG"],
        "feat_savage_attacker",
        false,
    );
    m.pick("size", &["size_medium"]);
    m.pick("versatile", &["feat_alert"]);
    m.pick("skillful", &["skill_insight"]);
    m.pick("background_tool", &["dice_set"]);
    // Constitution 14 and the soldier's 1: +2
    m.array([
        "STR_BASE", "CON_BASE", "DEX_BASE", "WIS_BASE", "CHA_BASE", "INT_BASE",
    ]);
    m.pick("weapon", &["longsword"]);
    m.pick("style", &["defense"]);
    m.pick(
        "masteries",
        &["mastery_longsword", "mastery_handaxe", "mastery_javelin"],
    );
    m.pick("skills", &["skill_perception", "skill_survival"]);
    m.pick("languages", &["goblin_tongue", "elvish_tongue"]);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    let hp = |d: &Draft| {
        let sheet = draft::sheet(&m.game, d, Some("character"), true).unwrap();
        stat(&sheet, "character/fight/hp")
    };
    assert_eq!(hp(&m.draft), "12");

    // 2nd and 3rd, each the average of a d10 and 2: 8 more, chosen once
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &m.draft).unwrap(),
    };
    level.pick("class", &["fighter"]);
    level.pick("hp_method", &["average_hp"]);
    assert_eq!(hp(&level.draft), "20");
    let mut level = Maker {
        game: m.game.clone(),
        draft: draft::new_level(&m.game, &edit::made_from(&level.draft)).unwrap(),
    };
    level.pick("class", &["fighter"]);
    level.pick("subclass", &["champion"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    assert_eq!(hp(&level.draft), "28");
    // A level has no name to choose, but is still Brannoc's
    let view = draft::view(&m.game, &level.draft).unwrap();
    assert_eq!(view.character.as_deref(), Some("Brannoc"));

    // Opened again, with its two levels
    let made = edit::made_from(&level.draft);
    assert_eq!(made.levels.len(), 2);
    assert_eq!(
        number(&draft::finish(&m.game, &made).unwrap(), "HP_MAX"),
        "28"
    );
    assert_eq!(hp(&made), "28");
}

/// A Life cleric's sheet in the maker has the features and the domain's
/// spells the third level gives, as the character in play has them.
#[test]
fn the_makers_sheet_has_what_a_subclass_grants_at_the_level() {
    let m = a_cleric([
        "CON_BASE", "STR_BASE", "DEX_BASE", "WIS_BASE", "INT_BASE", "CHA_BASE",
    ]);
    let two = gain_level(
        &m,
        &m.draft,
        &[("class", &["cleric"]), ("hp_method", &["average_hp"])],
    );
    let three = gain_level(&m, &two, &[("class", &["cleric"]), ("subclass", &["life"])]);
    let features = draft::sheet(&m.game, &three, Some("features"), true).unwrap();
    let names: Vec<String> = abilities(&features).into_iter().flat_map(|a| a.1).collect();
    assert!(names.contains(&"Disciple of Life".to_string()), "{names:?}");
    let spells = draft::sheet(&m.game, &three, Some("spells"), true).unwrap();
    let names: Vec<String> = abilities(&spells).into_iter().flat_map(|a| a.1).collect();
    assert!(names.contains(&"Aid".to_string()), "{names:?}");
}

/// Each value of a sheet, by its path: its text, and what it was where a
/// preview changes it; and each list of chips.
fn cells(sheet: &SheetModel) -> Vec<(String, String, Option<String>)> {
    fn walk(v: &serde_json::Value, out: &mut Vec<(String, String, Option<String>)>) {
        match v {
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            serde_json::Value::Object(o) => {
                let path = o.get("path").and_then(|p| p.as_str());
                if let (Some(p), Some(t)) = (path, o.get("text").and_then(|t| t.as_str())) {
                    let was = o.get("was").and_then(|w| w.as_str()).map(String::from);
                    out.push((p.into(), t.into(), was));
                }
                if let (Some(p), Some(c)) = (path, o.get("chips")) {
                    out.push((p.into(), c.to_string(), None));
                }
                o.values().for_each(|x| walk(x, out));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&serde_json::to_value(sheet).unwrap(), &mut out);
    out
}

/// What a choice pointed at would change on a page, as the builder's What
/// changes says it: each value changed, shown only now, or no longer.
fn what_changes(m: &Maker, step: &str, chosen: &[&str], page: &str) -> Vec<String> {
    let request = Request::Picked {
        chosen: chosen.iter().map(|c| c.to_string()).collect(),
    };
    let before = cells(&draft::sheet(&m.game, &m.draft, Some(page), false).unwrap());
    let after =
        cells(&draft::preview_sheet(&m.game, &m.draft, step, &request, Some(page)).unwrap());
    let mut out = Vec::new();
    for (path, text, was) in &after {
        if let Some(was) = was {
            out.push(format!("{path}: {was} → {text}"));
        } else if !before.iter().any(|b| &b.0 == path) {
            out.push(format!("{path}: + {text}"));
        }
    }
    for (path, text, _) in &before {
        if !after.iter().any(|a| &a.0 == path) {
            out.push(format!("{path}: − {text}"));
        }
    }
    out
}

/// What changes, beside each step, says only what the choice changes: the
/// sheet with it is worked out from the start, so a language or a weapon
/// made before others moves their numbers, and each thing is compared with
/// the one alike it, not the one with its number (BACKLOG.md, What changes
/// says what does not).
#[test]
fn what_changes_says_only_what_the_choice_changes() {
    let mut m = Maker::new("Ilse", 1);
    m.pick("class", &["paladin"]);
    m.origin(
        "dwarf",
        "soldier",
        ["STR_BG", "CON_BG"],
        "feat_savage_attacker",
        true,
    );
    m.pick("class_kit", &["paladin_kit"]);
    m.array([
        "STR_BASE", "CHA_BASE", "CON_BASE", "WIS_BASE", "DEX_BASE", "INT_BASE",
    ]);
    // A language changes no weapon
    let languages = what_changes(
        &m,
        "languages",
        &["draconic_tongue", "giant_tongue"],
        "character",
    );
    assert!(
        languages
            .iter()
            .all(|c| c.starts_with("character/proficiencies/languages/")),
        "{languages:#?}"
    );
    assert_eq!(languages.len(), 2, "{languages:#?}");
    assert!(
        what_changes(
            &m,
            "languages",
            &["draconic_tongue", "giant_tongue"],
            "inventory"
        )
        .is_empty()
    );
    // A javelin bought is a javelin added, and its cost and weight: the
    // kit's six are one line of attacks, which counts seven, and no
    // attack's numbers change
    let javelin = what_changes(&m, "more_weapons", &["javelin"], "character");
    assert!(
        javelin.iter().all(|c| !c.contains("/attacks/")),
        "{javelin:#?}"
    );
    let request = Request::Picked {
        chosen: vec!["javelin".into()],
    };
    let bought = draft::preview_sheet(
        &m.game,
        &m.draft,
        "more_weapons",
        &request,
        Some("character"),
    )
    .unwrap();
    assert!(
        rows(&bought, "attacks").iter().any(|r| r.0 == "Javelin ×7"),
        "{:?}",
        rows(&bought, "attacks")
    );
    assert!(
        javelin.contains(&"character/equipped/gold: 23 gp → 22 gp 5 sp".into()),
        "{javelin:#?}"
    );
    let carried = what_changes(&m, "more_weapons", &["javelin"], "inventory");
    assert_eq!(carried.len(), 2, "{carried:#?}");
    // Gold in place of the paladin's kit takes the kit away, and leaves
    // the soldier's spear and shortbow as they are
    let gold = what_changes(&m, "class_kit", &["class_gold"], "character");
    assert!(gold.iter().all(|c| !c.contains(": +")), "{gold:#?}");
    let gone: Vec<&String> = gold.iter().filter(|c| c.contains("/attacks/")).collect();
    assert_eq!(
        gone.len(),
        2,
        "the longsword and the six javelins' line: {gone:#?}"
    );
    assert!(
        gone.iter()
            .all(|c| !c.contains("80/320") && !c.contains("20/60")),
        "{gone:#?}"
    );
}

/// What a newcomer needs said where the page knows it (A sixth play, 4 and
/// 5, in docs/REVIEW_FIFTH_CREATION.md): an elf wizard is told its class
/// casts with Intelligence, and chooses its keen senses before its skills,
/// so a skill they give is not spent on Skills first.
#[test]
fn a_newcomer_is_told_what_the_class_casts_with_and_keen_senses_come_first() {
    let mut m = Maker::new("Pip", 5);
    m.pick("class", &["wizard"]);
    m.pick("species", &["elf"]);
    let view = draft::view(&m.game, &m.draft).unwrap();
    let short = |id: &str| {
        view.steps
            .iter()
            .find(|s| s.id == id)
            .and_then(|s| s.short.clone())
            .unwrap_or_default()
    };
    assert!(
        short("origin_casting")
            .ends_with("A Wizard casts with Intelligence: choose it to use the same."),
        "{}",
        short("origin_casting")
    );
    let steps = m.steps();
    let at = |id: &str| steps.iter().position(|s| s == id).unwrap();
    assert!(at("keen_senses") < at("skills"), "{steps:?}");
}

/// A cantrip which deals damage is under Attacks, beside the weapons, as a
/// paper sheet's "Weapons & Damage Cantrips" are, so a caster's sheet says
/// how they fight (A sixth play, 1, in docs/REVIEW_FIFTH_CREATION.md): an
/// attack's bonus, a save's DC, and the dice, type and range of each.
#[test]
fn a_cantrip_which_deals_damage_is_under_attacks() {
    let mut m = Maker::new("Pip", 5);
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
    m.array([
        "INT_BASE", "WIS_BASE", "CON_BASE", "DEX_BASE", "CHA_BASE", "STR_BASE",
    ]);
    m.pick("cantrips", &["fire_bolt", "mage_hand", "light"]);
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    // Intelligence 17, +3, and proficiency +2; Mage Hand and Light do no
    // damage, so are not listed
    assert_eq!(
        row(&sheet, "attacks", "Fire Bolt"),
        "+5 to hit, 1d10 fire, 120 feet"
    );
    let named: Vec<String> = rows(&sheet, "attacks").into_iter().map(|r| r.0).collect();
    assert!(
        !named.iter().any(|n| n == "Mage Hand" || n == "Light"),
        "{named:?}"
    );

    // A save: Wisdom 15, +2, and proficiency +2
    let cleric = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "INT_BASE", "CHA_BASE", "DEX_BASE",
    ]);
    let sheet = draft::sheet(&cleric.game, &cleric.draft, Some("character"), false).unwrap();
    assert_eq!(
        row(&sheet, "attacks", "Sacred Flame"),
        "Dex save DC 12, 1d8 radiant, 60 feet"
    );
}

/// Attacks ends with a line for the levelled spells, which spend a slot and
/// are cast from their own page: it opens Spells, as a player who has read
/// Fire Bolt there then looks for the rest.
#[test]
fn a_casters_attacks_end_with_a_line_opening_spells() {
    let m = a_wizard();
    let sheet = draft::sheet(&m.game, &m.draft, Some("character"), false).unwrap();
    // Four prepared and Magic Initiate's Mage Armor, counted apart as the
    // Casting box counts them, and the two slots it will have (A seventh
    // play, 1, in docs/REVIEW_FIFTH_CREATION.md)
    let attacks: Vec<(String, String)> = rows(&sheet, "attacks");
    assert_eq!(
        attacks.last().unwrap(),
        &(
            "Spells".to_string(),
            "4 of 4 prepared, 1 always prepared, 2 slots: cast from Spells".to_string()
        )
    );
    let opens = parts(&sheet).into_iter().find_map(|p| match p {
        PartModel::Row { label, opens, .. } if label == "Spells" => Some(opens.clone()),
        _ => None,
    });
    assert_eq!(opens, Some(Some("spells".to_string())));
    // Finished, a 1st level wizard has two slots
    let done = m.finish();
    let sheet = draft::finished_sheet(&m.game, &done, Some("character")).unwrap();
    assert_eq!(
        row(&sheet, "attacks", "Spells"),
        "4 of 4 prepared, 1 always prepared, 2 slots: cast from Spells"
    );
}

/// A 1st-level cleric has the class's features, Spellcasting and Divine
/// Order (SRD 5.2.1, Cleric Features), so the sheet's Features lists them
/// and not "None".
#[test]
fn a_first_level_clerics_features_are_listed() {
    let m = a_cleric([
        "WIS_BASE", "STR_BASE", "CON_BASE", "INT_BASE", "CHA_BASE", "DEX_BASE",
    ]);
    let sheet = draft::sheet(&m.game, &m.draft, Some("features"), false).unwrap();
    let found = abilities(&sheet);
    let at = |path: &str| -> Vec<String> {
        found
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, n)| n.clone())
            .unwrap_or_default()
    };
    assert_eq!(
        at("features/features/features"),
        ["Spellcasting"],
        "{found:?}"
    );
    assert_eq!(
        at("features/features/divine_order"),
        ["Protector"],
        "{found:?}"
    );
}

/// A wizard's Spellcasting is a 1st-level feature as a cleric's is (SRD
/// 5.2.1, Wizard Class Features, "Level 1: Spellcasting"), listed with
/// Ritual Adept (Arcane Recovery is among the Long Rest features).
#[test]
fn a_first_level_wizards_features_list_spellcasting() {
    let m = a_wizard();
    let sheet = draft::sheet(&m.game, &m.draft, Some("features"), false).unwrap();
    let found = abilities(&sheet);
    let features = found
        .iter()
        .find(|(p, _)| p == "features/features/features")
        .map(|(_, n)| n.clone())
        .unwrap_or_default();
    assert_eq!(features, ["Spellcasting", "Ritual Adept"], "{found:?}");
}

/// Each class's features at 1st level on the Features page are SRD 5.2.1's
/// Class Features column for level 1, a choice among them as well: a
/// rogue's Expertise, a fighter's Fighting Style, a cleric's Divine Order
/// and a druid's Primal Order (the maker's recording, 2026-12-15). A choice
/// is listed as what was chosen, and a rest's feature with its rest's.
#[test]
fn each_class_lists_the_features_srd_gives_at_1st_level() {
    let expected: [(&str, &[&str]); 12] = [
        (
            "barbarian",
            &["Rage", "Unarmored Defense", "Weapon Mastery"],
        ),
        ("bard", &["Bardic Inspiration", "Spellcasting"]),
        // The Divine Order is the one chosen
        ("cleric", &["Spellcasting", "Protector"]),
        // Primal Order, and the order chosen
        (
            "druid",
            &["Spellcasting", "Druidic", "Primal Order", "Magician"],
        ),
        // The Fighting Style is the one chosen
        (
            "fighter",
            &["Fighting style: Archery", "Second Wind", "Weapon Mastery"],
        ),
        ("monk", &["Martial Arts", "Unarmored Defense"]),
        (
            "paladin",
            &["Lay On Hands", "Spellcasting", "Weapon Mastery"],
        ),
        (
            "ranger",
            &["Spellcasting", "Favored Enemy", "Weapon Mastery"],
        ),
        (
            "rogue",
            &[
                "Expertise",
                "Sneak Attack",
                "Thieves' Cant",
                "Weapon Mastery",
            ],
        ),
        ("sorcerer", &["Spellcasting", "Innate Sorcery"]),
        ("warlock", &["Eldritch Invocations", "Pact Magic"]),
        (
            "wizard",
            &["Spellcasting", "Ritual Adept", "Arcane Recovery"],
        ),
    ];
    for (class, names) in expected {
        let m = made_as(class);
        let done = m.finish();
        let sheet = draft::finished_sheet(&m.game, &done, Some("features")).unwrap();
        let mut listed: Vec<String> = abilities(&sheet)
            .into_iter()
            .filter(|(path, _)| {
                [
                    "features",
                    "divine_order",
                    "primal_order",
                    "short_rest",
                    "long_rest",
                ]
                .iter()
                .any(|g| *path == format!("features/features/{g}"))
            })
            .flat_map(|a| a.1)
            .collect();
        let mut names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
        listed.sort();
        names.sort();
        assert_eq!(listed, names, "{class}");
    }
}

/// A newcomer's order (the maker's recording, 2026-12-15): the scores are
/// given before the background raises them, and the weapons are chosen
/// before the kinds of weapon to master.
#[test]
fn the_steps_follow_a_newcomers_order() {
    let m = made_as("rogue");
    let steps = m.steps();
    let at = |id: &str| {
        steps
            .iter()
            .position(|s| s == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    assert!(at("abilities") < at("background_scores"), "{steps:?}");
    assert!(at("method") < at("background_scores"), "{steps:?}");
    for weapons in ["weapon", "more_weapons"] {
        assert!(at(weapons) < at("masteries"), "{weapons}: {steps:?}");
    }
    // Armour follows, as it did
    assert!(at("masteries") < at("armour"), "{steps:?}");
}

/// What the maker's cards say once the rules are said where they were
/// pointed to, and what is in a kit (the maker's recording, 2026-12-15).
#[test]
fn the_makers_cards_say_what_a_book_would_point_to() {
    let mut m = made_as("rogue");
    m.pick("class_kit", &["rogue_kit"]);
    let card_rows = |step: &str, id: &str| -> Vec<(String, String)> {
        let mut n = 1;
        loop {
            let page = draft::options(&m.game, &m.draft, step, None, None, n).unwrap();
            if let Some(o) = page.options.iter().find(|o| o.id == id) {
                let card = o.card.clone().unwrap_or_else(|| panic!("no card for {id}"));
                return card
                    .parts
                    .iter()
                    .filter_map(|p| match p {
                        PartModel::Row { path, value, .. } => {
                            Some((path.clone(), value.text.clone()))
                        }
                        _ => None,
                    })
                    .collect();
            }
            assert!(n < page.pages, "{id} is not offered in {step}");
            n += 1;
        }
    };
    let get = |rows: &[(String, String)], path: &str| {
        rows.iter().find(|r| r.0 == path).map(|r| r.1.clone())
    };
    // The background's kit says what is in it
    let kit = card_rows("kit_choice", "background_kit");
    assert_eq!(
        get(&kit, "card/gives").as_deref(),
        Some(
            "Spear, Shortbow, 20 Arrows, Gaming Set (the kind you chose), Healer’s Kit, Quiver, Traveler’s Clothes, 14 GP"
        ),
        "{kit:?}"
    );
    assert_eq!(
        get(&card_rows("kit_choice", "background_gold"), "card/gives"),
        None
    );
    // The class's kit gives a Burglar's pack, which is for sale all the same
    // and says it is given already; a thing it does not give says nothing
    let pack = card_rows("gear", "burglars_pack");
    assert_eq!(
        get(&pack, "card/kit").as_deref(),
        Some("1 already, from your kit"),
        "{pack:?}"
    );
    assert_eq!(get(&card_rows("gear", "torch"), "card/kit"), None);
    // A tool's weight is said once
    let herbs = card_rows("gear", "herbalism_gear");
    assert!(get(&herbs, "card/weight").is_some(), "{herbs:?}");
    let options = draft::options(&m.game, &m.draft, "gear", None, Some("herbalism"), 1)
        .unwrap()
        .options;
    let herbs = options.iter().find(|o| o.id == "herbalism_gear").unwrap();
    assert!(
        !herbs.short.clone().unwrap_or_default().contains("Weight"),
        "{:?}",
        herbs.short
    );
    // No text points to a book
    let point = draft::options(&m.game, &m.draft, "method", None, None, 1)
        .unwrap()
        .options;
    for o in &point {
        let text = o.short.clone().unwrap_or_default();
        assert!(!text.contains("Point Costs table"), "{}: {text}", o.id);
    }
    let rations = draft::options(&m.game, &m.draft, "gear", None, Some("rations"), 1)
        .unwrap()
        .options;
    let rations = rations.iter().find(|o| o.id == "rations").unwrap();
    let text = rations.short.clone().unwrap_or_default();
    assert!(!text.contains("Rules Glossary"), "{text}");
    assert!(text.contains("DC 10 Constitution saving throw"), "{text}");
}

/// Navigator's tools are not a kit, so the Kits filter of Other tools holds
/// the four SRD 5.2.1 calls kits.
#[test]
fn the_kits_filter_holds_only_kits() {
    // A rogue and a criminal both give thieves' tools: another is chosen
    let mut m = Maker::new("Nim", 3);
    m.pick("class", &["rogue"]);
    m.origin(
        "human",
        "criminal",
        ["DEX_BG", "INT_BG"],
        "feat_alert",
        true,
    );
    let mut kits = Vec::new();
    let mut n = 1;
    loop {
        let page = draft::options(&m.game, &m.draft, "other_tools", Some("Kits"), None, n).unwrap();
        kits.extend(page.options.into_iter().map(|o| o.id));
        if n >= page.pages {
            break;
        }
        n += 1;
    }
    assert_eq!(
        kits,
        [
            "disguise_kit",
            "forgery_kit",
            "herbalism_kit",
            "poisoners_kit"
        ]
    );
}

/// A skill given Expertise while a level is added read "+8 → +10" in what
/// finishing changes, where it was +5: the "before" was the draft with the
/// level's own choices in it, which already doubled the old proficiency (the
/// look at the character maker, 2026-12-18). Its before is the character the
/// level advances. SRD 5.2.1, Bard: "Expertise ... add twice your
/// proficiency bonus" to two skills; the proficiency bonus is +2 at levels 1
/// to 4.
#[test]
fn a_level_says_what_a_skill_was_before_its_expertise() {
    let m = a_bard();
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &m.draft, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["bard"]);
    level.pick("expertise", &["skill_performance", "skill_persuasion"]);
    level.pick("hp_method", &["average_hp"]);
    level.pick("known_spells", &["thunderwave"]);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let sheet = draft::sheet(&m.game, &level.draft, Some("character"), true).unwrap();
    let skill = |name: &str| {
        parts(&sheet)
            .into_iter()
            .find_map(|p| match p {
                PartModel::Row { label, value, .. } if label == name => {
                    Some((value.was.clone(), value.text.clone()))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("no {name}"))
    };
    // Charisma 15 (+2): proficient +2 is +4, Expertise +6. Level 1 to 2 has
    // the same proficiency bonus, so the "before" is the bare +4
    let (was, now) = skill("Performance");
    assert_eq!(now, "+6");
    assert_eq!(was.as_deref(), Some("+4"));
    // The same for a skill which gains nothing: no before is marked
    let (was, _) = skill("Insight");
    assert_eq!(was, None);
}

/// The same for an ability score increase: Wisdom before the 4th level's
/// feat is what it was, not what the feat makes it. Wisdom is 14 and the
/// feat gives +1.
#[test]
fn a_level_says_what_an_ability_was_before_its_feat() {
    let m = a_cleric([
        "INT_BASE", "WIS_BASE", "CON_BASE", "CHA_BASE", "STR_BASE", "DEX_BASE",
    ]);
    let mut made = gain_level(
        &m,
        &m.draft,
        &[("class", &["cleric"]), ("hp_method", &["average_hp"])],
    );
    made = gain_level(
        &m,
        &made,
        &[("class", &["cleric"]), ("subclass", &["life"])],
    );
    let mut level = Maker {
        game: m.game.clone(),
        draft: edit::start_level(&m.game, &made, "ilse", "Ilse", None).unwrap(),
    };
    level.pick("class", &["cleric"]);
    level.pick("cantrips", &["mending"]);
    level.pick("feat", &["asi_int"]);
    // The spells a cleric prepares more of: the first it may
    let offered = level.ids("prepared");
    let one: Vec<&str> = offered[..1].iter().map(String::as_str).collect();
    level.pick("prepared", &one);
    assert!(level.problems().is_empty(), "{:?}", level.problems());
    let sheet = draft::sheet(&m.game, &level.draft, Some("character"), true).unwrap();
    // Intelligence 17 (+3) is 18 (+4): the score and its modifier say what
    // they were before the feat, and the feat is not in the before
    let changed = |now: &str, was: &str| {
        parts(&sheet).into_iter().any(|p| match p {
            PartModel::Row { value, .. } => value.text == now && value.was.as_deref() == Some(was),
            PartModel::Stat { value, .. } => value.text == now && value.was.as_deref() == Some(was),
            _ => false,
        })
    };
    assert!(
        changed("18", "17") || changed("+4", "+3"),
        "{}",
        serde_json::to_string(&sheet).unwrap()
    );
}
