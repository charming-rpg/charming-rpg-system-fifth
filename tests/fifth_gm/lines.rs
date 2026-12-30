//! What the GM reads and sets on a creature's line, its card and its stat block.

use super::*;

/// A monster's line, in the turn order and the GM's lists: its hit points
/// and armour are the GM's, and players see it Bloodied at half its hit
/// points or fewer; a character's line shows its hit points to everyone
/// (see Forms in docs/dsl/sheets.md).
#[test]
fn a_monsters_line_keeps_its_numbers_for_the_gm() {
    use charming_rpg_dsl::model::{FormKind, PlaceName};
    use charming_rpg_engine::sheet::{FormModel, PartModel, Place};
    let mut game = crypt(1);
    let (goblin, brannoc) = (id(&game, "goblin_1"), id(&game, "brannoc"));
    let player = Viewer::player(Some(brannoc));
    let line = |game: &Game<MemoryStorage>, who, viewer| {
        game.form_of(who, Place::at(PlaceName::List), viewer)
            .unwrap()
    };
    let shown = |form: &FormModel| -> Vec<String> {
        form.parts
            .iter()
            .map(|p| match p {
                PartModel::Track { value, max, .. } => format!("hp {} of {}", value.text, max.text),
                PartModel::Stat { label, value, .. } => format!("{label} {}", value.text),
                PartModel::Chips { chips, .. } => chips
                    .iter()
                    .map(|c| c.text.clone())
                    .collect::<Vec<_>>()
                    .join(", "),
                PartModel::Actions { buttons, .. } => buttons
                    .iter()
                    .map(|b| b.label.clone())
                    .collect::<Vec<_>>()
                    .join(", "),
                other => format!("{other:?}"),
            })
            .collect()
    };
    let gm = line(&game, goblin, Viewer::gm(None));
    assert_eq!(
        (gm.sheet.as_deref(), gm.drawn),
        (Some("monster"), Some(FormKind::Line))
    );
    assert_eq!(
        shown(&gm),
        [
            "hp 10 of 10",
            "",
            "AC 15",
            "",
            "Damage, Heal, Side, Check, Save"
        ]
    );
    assert_eq!(shown(&line(&game, goblin, player)), ["", ""]);

    // At half its hit points it is Bloodied, which players see.
    game.edit(
        Edit::Set {
            entity: goblin,
            attribute: "HP".into(),
            value: Value::whole(5),
        },
        None,
    )
    .unwrap();
    assert_eq!(shown(&line(&game, goblin, player)), ["Bloodied", ""]);
    // Its hit points are not in the players' Log, as they are not on the
    // line, but are in the GM's; a character's are in both.
    let told = |viewer| game.event_log_after_for(0, viewer);
    assert!(
        told(Viewer::gm(None))
            .iter()
            .any(|l| l.contains("hit points from 10 to 5")),
        "{:?}",
        told(Viewer::gm(None))
    );
    assert!(
        !told(player).iter().any(|l| l.contains("Hit points")),
        "{:?}",
        told(player)
    );

    // A character's line is the character sheet's, for everyone.
    let own = line(&game, brannoc, player);
    assert_eq!(own.sheet.as_deref(), Some("character"));
    assert_eq!(
        shown(&own)[0],
        shown(&line(&game, brannoc, Viewer::gm(None)))[0]
    );
}

/// The GM heals by dice or a number, up to the maximum, by the rules' own
/// healing, from a creature's line (see Sheets in docs/dsl/sheets.md).
#[test]
fn the_gm_heals_from_a_line() {
    let mut game = crypt(1);
    let goblin = id(&game, "goblin_1");
    let set_hp = |game: &mut Game<MemoryStorage>, n: i64| {
        game.edit(
            Edit::Set {
                entity: goblin,
                attribute: "HP".into(),
                value: Value::whole(n),
            },
            None,
        )
        .unwrap();
    };
    set_hp(&mut game, 2);
    let heal = |game: &mut Game<MemoryStorage>, dice: &str, plus: i64| {
        accepted(
            game.run_command(
                "heal",
                &[goblin],
                [
                    ("dice".to_string(), Value::String(dice.into())),
                    ("plus".to_string(), Value::whole(plus)),
                ]
                .into(),
            )
            .unwrap(),
        );
    };
    heal(&mut game, "", 3);
    assert_eq!(game.attribute(goblin, "HP").unwrap(), Value::whole(5));
    // Dice and a number; never past the maximum of 10
    heal(&mut game, "2d4", 4);
    assert_eq!(game.attribute(goblin, "HP").unwrap(), Value::whole(10));
    let said = game.event_log();
    assert!(
        said.iter()
            .any(|l| l.starts_with("Goblin warrior is healed by ")),
        "{said:?}"
    );
}

/// Damage the GM deals from a line may be a number alone, as a GM says
/// "7 slashing", or dice and a number.
#[test]
fn the_gm_deals_a_number_or_dice() {
    let mut game = crypt(1);
    let goblin = id(&game, "goblin_1");
    let deal = |game: &mut Game<MemoryStorage>, dice: &str, plus: i64| {
        accepted(
            game.run_command(
                "deal_damage",
                &[goblin],
                [
                    ("dice".to_string(), Value::String(dice.into())),
                    ("plus".to_string(), Value::whole(plus)),
                    ("kind".to_string(), Value::String("slashing".into())),
                ]
                .into(),
            )
            .unwrap(),
        );
    };
    deal(&mut game, "", 7);
    assert_eq!(game.attribute(goblin, "HP").unwrap(), Value::whole(3));
    deal(&mut game, "1d4", 1);
    let hp = game.attribute(goblin, "HP").unwrap();
    assert!(hp == Value::whole(0) || hp == Value::whole(1), "{hp:?}");
}

/// What a monster's sheet says to the GM, a line each: a group's label in
/// brackets, then each of its parts.
fn stat_block_of(game: &Game<MemoryStorage>, monster: EntityId) -> String {
    use charming_rpg_engine::sheet::PartModel;
    let sheet = game
        .sheet_for("monster", monster, None, Viewer::gm(None))
        .unwrap();
    assert_eq!(sheet.page, "stat_block");
    assert!(sheet.errors.is_empty(), "{:?}", sheet.errors);
    let PartModel::Sheet {
        sheet: shown,
        pages,
        ..
    } = &sheet.columns[0].groups[0].parts[0]
    else {
        panic!("{sheet:?}");
    };
    assert_eq!(shown, "stat_block");
    let mut said = Vec::new();
    for g in pages
        .iter()
        .flat_map(|p| &p.columns)
        .flat_map(|c| &c.groups)
    {
        said.push(format!("[{}]", g.label));
        for p in &g.parts {
            said.push(match p {
                PartModel::Stat {
                    label,
                    value,
                    small,
                    ..
                } => format!(
                    "{label} {}{}",
                    value.text,
                    small
                        .as_ref()
                        .map_or(String::new(), |s| format!(" ({})", s.text))
                ),
                PartModel::Track {
                    label, value, max, ..
                } => {
                    format!("{label} {} of {}", value.text, max.text)
                }
                PartModel::Row { label, value, .. } => format!("{label}: {}", value.text),
                PartModel::Text { label, value, .. } => format!("{label}: {}", value.text),
                other => format!("{other:?}"),
            });
        }
    }
    said.join("\n")
}

/// A monster's sheet opens on its stat block, the `stat_block` sheet
/// embedded, as SRD 5.2.1 sets one out: its details, traits and actions in
/// prose, each action written out under what it costs (see Sheets in
/// DSL.md).
#[test]
fn a_monsters_sheet_is_its_stat_block() {
    let game = crypt(1);
    let goblin = id(&game, "goblin_1");
    let said = stat_block_of(&game, goblin);
    for line in [
        "[Small fey]",
        "Armour 15",
        "Initiative +2",
        "Speed 30 feet",
        "Hit points 10 of 10",
        "DEX 15 (+2)",
        "[Details]",
        "Skills: Stealth +6",
        "Gear: Scimitar",
        "Senses: Darkvision 60 ft.; Passive Perception 9",
        "CR: 1/4 (XP 50; PB +2)",
        "About: Small Fey (Goblinoid), Chaotic Neutral",
        "[Actions]\nScimitar: +4 to hit, 1d6+2 slashing",
        "Shortbow: Ranged Attack Roll: +4, range 80/320 ft. Hit: 5 (1d6 + 2) Piercing damage",
        "[Bonus actions]\nNimble Escape: The goblin takes the Disengage or Hide action.",
    ] {
        assert!(said.contains(line), "{line} is not in:\n{said}");
    }
    for group in [
        "[Traits]",
        "[Reactions]",
        "[Legendary actions]",
        "Multiattack",
    ] {
        assert!(!said.contains(group), "{group} is in:\n{said}");
    }
}

/// A monster a GM makes, as the workshop's New monster does, with neither
/// its challenge nor its XP given, is worth what SRD 5.2.1's Experience
/// Points by Challenge Rating gives the challenge it takes, 200 XP for CR 1,
/// not a goblin's 50; and, with no side given, stands with the monsters,
/// not the party, a creature's default.
#[test]
fn a_new_monster_is_worth_its_challenge_and_on_the_monsters_side() {
    let defs = crypt_defs_with(
        "\ndefinition \"bog_thing\" {\n  type = monster\n  name = \"Bog thing\"\n}\n",
        ("entity \"brannoc\"", "entity \"brannoc\""),
        "new_monster",
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let thing = bring(&mut game, "bog_thing", 3, 4);
    assert_eq!(number(&game, thing, "XP_VALUE"), 200);
    assert_eq!(
        game.attribute(thing, "SIDE").unwrap(),
        Value::String("monsters".into())
    );
    let said = stat_block_of(&game, thing);
    assert!(
        said.contains("CR: 1 (XP 200; PB +2)"),
        "CR 1 at 200 XP is not in:\n{said}"
    );
}

/// A dragon's stat block has all a book's does: its saves, its traits
/// written out, its Multiattack, a breath which recharges, a power of so
/// many a day, and its legendary actions with how many are left.
#[test]
fn a_dragons_stat_block_has_its_traits_and_legendary_actions() {
    let mut game = crypt(1);
    let dragon = bring(&mut game, "adult_red_dragon", 3, 4);
    // Its traits are laid out with the marks (see Prose in docs/dsl/text-templates.md), shown plain or as written
    let said = stat_block_of(&game, dragon).replace("**", "");
    for line in [
        "Saving throws: Dexterity +6, Wisdom +7",
        "CR: 17 (XP 18000; PB +6)",
        "[Traits]\n: Legendary Resistance (3/Day, or 4/Day in Lair).",
        "[Actions]\nMultiattack: It makes 3 attacks.\nRend: Melee Attack Roll: +14",
        "Fire Breath (Recharge 5–6): Dexterity Saving Throw: DC 21",
        "[Legendary actions]\nUses: 0 of 3 left until its next turn.\nCommanding Presence: The dragon uses Spell",
        "Pounce: The dragon moves up to half its Speed",
    ] {
        assert!(said.contains(line), "{line} is not in:\n{said}");
    }
    assert!(!said.contains("About:"), "{said}");
    let aboleth = bring(&mut game, "aboleth", 5, 4);
    let said = stat_block_of(&game, aboleth);
    assert!(said.contains("Dominate Mind (2/Day, 2 left): "), "{said}");
}

/// A creature's line shows its statuses, its conditions first, each with
/// how long it has left; the GM's list of statuses to start puts the 15
/// conditions first (see The GM's table on the page in docs/page/gm-screen.md).
#[test]
fn a_line_shows_conditions_first_with_their_time_left() {
    use charming_rpg_dsl::model::PlaceName;
    use charming_rpg_engine::sheet::{PartModel, Place};
    let mut game = crypt(1);
    let goblin = id(&game, "goblin_1");
    for (status, lasts) in [
        ("dodging", None),
        ("poisoned", Some(10)),
        ("prone", Some(4800)),
    ] {
        game.edit(
            Edit::StartStatus {
                until: None,
                entity: goblin,
                status: status.into(),
                lasts,
                anyway: false,
                source: None,
            },
            None,
        )
        .unwrap();
    }
    let line = game
        .form_of(goblin, Place::at(PlaceName::List), Viewer::gm(None))
        .unwrap();
    let chips: Vec<String> = line
        .parts
        .iter()
        .filter_map(|p| match p {
            PartModel::Chips { path, chips, .. } if path == "line/statuses" => {
                Some(chips.iter().map(|c| c.text.clone()).collect::<Vec<_>>())
            }
            _ => None,
        })
        .flatten()
        .collect();
    // A time left is said in the game's units: 10 rounds are a minute, and
    // 4800 are 8 hours, as Mage Armor lasts, not "4799 rounds"
    assert_eq!(chips, ["Poisoned, 1 minute", "Prone, 8 hours", "Dodging"]);
    let offered = game.statuses_for(goblin);
    let conditions: Vec<&str> = offered
        .iter()
        .filter(|s| s.condition)
        .map(|s| s.status.as_str())
        .collect();
    assert_eq!(conditions.len(), 15, "{conditions:?}");
    assert!(conditions.contains(&"exhaustion") && !conditions.contains(&"dodging"));
}

/// Pointing at a goblin's token, or choosing it as a target, shows its
/// card, with the odds of hitting it for whoever acts; its token shows its
/// badge (see The GM's table on the page in docs/page/gm-screen.md).
#[test]
fn a_monsters_card_and_badge() {
    use charming_rpg_dsl::model::PlaceName;
    use charming_rpg_engine::sheet::{FormModel, PartModel};
    let mut game = crypt(1);
    let (goblin, brannoc) = (id(&game, "goblin_1"), id(&game, "brannoc"));
    let player = Viewer::player(Some(brannoc));
    let parts = |form: &FormModel| -> Vec<String> {
        form.parts
            .iter()
            .map(|p| match p {
                PartModel::Track { label, value, .. } => format!("{label} {}", value.text),
                PartModel::Stat { label, value, .. } => format!("{label} {}", value.text),
                PartModel::Row { label, value, .. } => format!("{label} {}", value.text),
                PartModel::Chips { chips, .. } => chips
                    .iter()
                    .map(|c| c.text.clone())
                    .collect::<Vec<_>>()
                    .join(", "),
                other => format!("{other:?}"),
            })
            .collect()
    };
    // Brannoc's player points at it: Brannoc acts
    let place = game.place_of(PlaceName::Hover, goblin, None, None, player);
    let card = game.form_of(goblin, place, player).unwrap();
    let shown = parts(&card);
    assert_eq!(shown.len(), 2, "{shown:?}");
    let odds = shown[1].strip_prefix("To hit ").unwrap();
    let n: i64 = odds.strip_suffix('%').unwrap().parse().unwrap();
    assert!((5..=95).contains(&n) && n % 5 == 0, "{odds}");
    // The GM sees its hit points and armour too, and no odds with nobody
    // up
    let gm = Viewer::gm(None);
    let place = game.place_of(PlaceName::Hover, goblin, None, None, gm);
    assert_eq!(
        parts(&game.form_of(goblin, place, gm).unwrap()),
        ["Hit points 10", "AC 15", ""]
    );
    // Its badge: the bar the GM's, Bloodied everyone's
    game.edit(
        Edit::Set {
            entity: goblin,
            attribute: "HP".into(),
            value: Value::whole(4),
        },
        None,
    )
    .unwrap();
    let badge = |viewer| {
        game.form_of(
            goblin,
            charming_rpg_engine::sheet::Place::at(PlaceName::Token),
            viewer,
        )
        .unwrap()
    };
    assert_eq!(parts(&badge(player)), ["Bloodied"]);
    assert_eq!(parts(&badge(gm)), ["Hit points 4", "Bloodied"]);
    // A creature turned by Turn Undead shows it as a condition does: the
    // SRD says it is Frightened and Incapacitated
    start(&mut game, goblin, "turned");
    let turned = game
        .form_of(
            goblin,
            charming_rpg_engine::sheet::Place::at(PlaceName::Token),
            player,
        )
        .unwrap();
    assert_eq!(parts(&turned), ["Bloodied, Turned"]);
}

/// The GM's Heal and Deal damage take a plain number in Dice as well as
/// dice, as a GM types one: "1" heals 1, not an error.
#[test]
fn heal_and_damage_take_a_plain_number() {
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let hurt = Edit::Set {
        entity: wren,
        attribute: "HP".into(),
        value: Value::whole(5),
    };
    accepted(game.edit(hurt, None).unwrap());
    let one = BTreeMap::from([("dice".to_string(), Value::String("1".into()))]);
    accepted(game.run_command("heal", &[wren], one).unwrap());
    assert_eq!(number(&game, wren, "HP"), 6);
    let two = BTreeMap::from([
        ("dice".to_string(), Value::String("2".into())),
        ("kind".to_string(), Value::String("fire".into())),
    ]);
    accepted(game.run_command("deal_damage", &[wren], two).unwrap());
    assert_eq!(number(&game, wren, "HP"), 4);
}

/// What the GM applies is for the GM to read: an ice devil's hit says "The
/// GM applies the rest." to the GM and not to the players, whose log ends at
/// "A hit.", and Detect Poison and Disease's cast says only that it was cast (see Log messages in
/// DSL.md).
#[test]
fn what_the_gm_applies_is_not_said_to_players() {
    let (game, before) = monster_hits(
        "ice_devil",
        "ice_devil_ice_spear",
        "Ice Spear Brannoc",
        "brannoc",
        |_, _, _| {},
    );
    let after = game.timeline().unwrap()[before].id - 1;
    let gm = game.event_log_after_for(after, Viewer::gm(None));
    let player = game.event_log_after_for(after, Viewer::player(Some(id(&game, "brannoc"))));
    assert!(
        gm.iter().any(|l| l.contains("The GM applies the rest.")),
        "{gm:?}"
    );
    assert!(!player.iter().any(|l| l.contains("GM")), "{player:?}");
    assert!(player.iter().any(|l| l.contains("A hit.")), "{player:?}");

    let defs = crypt_defs_with(DRUID, SEAT_FERN, "gm_spell");
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let fern = id(&game, "fern");
    let given = offer(
        &game,
        fern,
        "cast_detect_poison_and_disease",
        "Cast Detect Poison and Disease",
    );
    accepted(take(
        &mut game,
        fern,
        "cast_detect_poison_and_disease",
        given,
    ));
    let player = game.event_log_after_for(0, Viewer::player(Some(fern)));
    assert!(
        player
            .iter()
            .any(|l| l == "Fern casts Detect Poison and Disease."),
        "{player:?}"
    );
    assert!(
        !player.iter().any(|l| l.contains("for the GM")),
        "{player:?}"
    );
}

/// No monster's words end in a heading of SRD 5.2.1's pages, or stop short
/// at "Failure:", as the text taken from its PDF once did: an axe beak's hit
/// said "A hit. Azer The GM applies it.", and four were-creatures' bites
/// lost their curses.
#[test]
fn no_monsters_words_end_in_a_heading_or_stop_short() {
    let headings = [
        "Animated Objects",
        "Awakened Plants",
        "Azer",
        "Bandits",
        "Black Dragons",
        "Blue Dragons",
        "Brass Dragons",
        "Bronze Dragons",
        "Bugbears",
        "Centaur",
        "Copper Dragons",
        "Crawling Claw",
        "Cultists",
        "Fungi",
        "Gnoll",
        "Goblins",
        "Gold Dragons",
        "Green Dragons",
        "Hobgoblins",
        "Kobold",
        "Mages",
        "Mephits",
        "Mummies",
        "Pirates",
        "Priests",
        "Sahuagin",
        "Silver Dragons",
        "Skeletons",
        "Sphinxes",
        "Toughs",
        "Vampires",
        "Warriors",
        "White Dragons",
        "Zombies",
    ];
    let mut wrong = Vec::new();
    for file in [
        "monsters/monster_attacks.csv",
        "monsters/monster_powers.csv",
        "monsters/monster_recharges.csv",
        "monsters/monsters.csv",
    ] {
        for row in csv_table(file) {
            // A language is a name alone, and some are headings too: a gnoll
            // speaks "Gnoll" (see languages.rs)
            for (column, words) in row.iter().filter(|(c, _)| *c != "LANGUAGES") {
                for line in words.lines() {
                    for cell in std::iter::once(line).chain(line.split(',')) {
                        let cell = cell.trim_end();
                        let heading = headings.iter().find(|h| {
                            cell == **h
                                || cell.ends_with(&format!(". {h}"))
                                || cell.ends_with(&format!(": {h}"))
                        });
                        if heading.is_some() || cell.ends_with("Failure:") {
                            wrong.push(format!("{file}: {}, {column}: {cell}", row["id"]));
                        }
                    }
                }
            }
        }
    }
    wrong.dedup();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// After the Dash, a creature has more movement left than its Speed, and
/// the sheet's track says so: "60 of 60", not "60 of 30".
#[test]
fn the_movement_track_holds_a_dashed_turn() {
    let mut game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let goblin = id(&game, "goblin_1");
    accepted(
        game.set_encounter(true, Some(vec![brannoc, goblin]))
            .unwrap(),
    );
    accepted(game.turn_now(brannoc).unwrap());
    accepted(take(&mut game, brannoc, "dash", Inputs::new()));
    let model = game
        .sheet_for("character", brannoc, None, Viewer::gm(None))
        .unwrap();
    let mut seen = Vec::new();
    fn walk(parts: &[charming_rpg_engine::sheet::PartModel], seen: &mut Vec<String>) {
        use charming_rpg_engine::sheet::PartModel;
        for p in parts {
            match p {
                PartModel::Card { parts, .. } => walk(parts, seen),
                PartModel::Track {
                    label, value, max, ..
                } if label == "Movement" => seen.push(format!("{}/{}", value.text, max.text)),
                _ => {}
            }
        }
    }
    for g in model.columns.iter().flat_map(|c| &c.groups) {
        walk(&g.parts, &mut seen);
    }
    assert_eq!(seen, ["60/60"]);
}

/// A character's card in the party panel has the GM's buttons a creature's
/// line has, Damage and Heal as well as Check and Save.
#[test]
fn a_characters_card_has_damage_and_heal() {
    use charming_rpg_dsl::model::PlaceName;
    use charming_rpg_engine::sheet::{PartModel, Place};
    let game = crypt(1);
    let brannoc = id(&game, "brannoc");
    let form = game
        .form_of(brannoc, Place::at(PlaceName::Party), Viewer::gm(None))
        .unwrap();
    let buttons: Vec<String> = form
        .parts
        .iter()
        .filter_map(|p| match p {
            PartModel::Actions { buttons, .. } => {
                Some(buttons.iter().map(|b| b.label.clone()).collect::<Vec<_>>())
            }
            _ => None,
        })
        .flatten()
        .collect();
    assert_eq!(
        buttons,
        ["Damage", "Heal", "Give item", "Give gold", "Check", "Save"]
    );
}

/// A monster's hit points are not in a player's Log, whoever changes them:
/// Sacred Flame, a heal the GM gives, a spell's heal; the players are told
/// "Bloodied" and the GM the numbers (see The Event Log in ENGINE.md).
#[test]
fn a_players_log_has_no_monsters_hit_points_by_damage_or_heal() {
    let mut game = crypt(1);
    let (tamsin, brannoc) = (id(&game, "tamsin"), id(&game, "brannoc"));
    let captain = bring(&mut game, "bandit_captain", 6, 3);
    stand(&mut game, tamsin, 5, 3);
    let flame = offer(
        &game,
        tamsin,
        "sacred_flame",
        "Sacred Flame on bandit_captain",
    );
    accepted(take(&mut game, tamsin, "sacred_flame", flame));
    let hurt = Edit::Set {
        entity: captain,
        attribute: "HP".into(),
        value: Value::whole(49),
    };
    accepted(game.edit(hurt, None).unwrap());
    let one = BTreeMap::from([("dice".to_string(), Value::String("3".into()))]);
    accepted(game.run_command("heal", &[captain], one).unwrap());
    let told = game.event_log_after_for(0, Viewer::player(Some(brannoc)));
    for line in &told {
        let lower = line.to_lowercase();
        assert!(
            !lower.contains("hit points") && !line.contains("->") && !line.contains("52"),
            "{line} is in {told:?}"
        );
    }
    let gm = game.event_log_after_for(0, Viewer::gm(None));
    assert!(
        gm.iter().any(|l| l.contains("hit points went from")),
        "{gm:?}"
    );
}

/// A rest's start is said in the players' Log, with its hours, as its end is
/// (SRD 5.2.1, Rest: a Short Rest takes 1 hour, a Long Rest at least 8): by
/// the GM's command, and by a player's own.
#[test]
fn a_rests_start_is_said_to_the_players() {
    let mut game = crypt(1);
    let (brannoc, wren) = (id(&game, "brannoc"), id(&game, "wren"));
    accepted(
        game.run_command("long_rest", &[brannoc], BTreeMap::new())
            .unwrap(),
    );
    let ask = offer(&game, wren, "ask_short_rest", "Take a Short");
    accepted(take(&mut game, wren, "ask_short_rest", ask));
    let told = game.event_log_after_for(0, Viewer::player(Some(wren)));
    for line in [
        "Brannoc starts a Long Rest: 8 hours.",
        "Wren starts a Short Rest: 1 hour.",
    ] {
        assert!(told.iter().any(|l| l == line), "{line} is not in {told:?}");
    }
}

/// A character's card, on the Party tab and when pointed at, has its passive
/// Perception (SRD 5.2.1, Playing the Game: 10 plus the Wisdom (Perception)
/// check's modifier) and, only for one with spell slots, those left by level.
#[test]
fn a_characters_card_has_passive_perception_and_spell_slots() {
    use charming_rpg_dsl::model::PlaceName;
    use charming_rpg_engine::sheet::{PartModel, Place};
    let game = crypt(1);
    let rows = |who: &str| -> BTreeMap<String, String> {
        let form = game
            .form_of(
                id(&game, who),
                Place::at(PlaceName::Party),
                Viewer::gm(None),
            )
            .unwrap();
        form.parts
            .iter()
            .filter_map(|p| match p {
                PartModel::Row { label, value, .. } => Some((label.clone(), value.text.clone())),
                _ => None,
            })
            .collect()
    };
    // Each is 10 plus its Perception bonus, and brannoc and wren have no slots
    for (who, passive, slots) in [
        ("brannoc", "13", None),
        ("wren", "15", None),
        ("ilse", "11", Some("1st 4/4 · 2nd 2/2")),
        ("tamsin", "13", Some("1st 4/4 · 2nd 2/2")),
    ] {
        let shown = rows(who);
        assert_eq!(shown.get("Passive Perception").unwrap(), passive, "{who}");
        assert_eq!(shown.get("Slots").map(String::as_str), slots, "{who}");
    }
}

/// The party's card says the experience and gold a character has, so a gift
/// is seen to land with no sheet opened, and the card of one pointed at
/// does not.
#[test]
fn the_party_cards_show_experience_and_gold() {
    use charming_rpg_dsl::model::PlaceName;
    use charming_rpg_engine::sheet::{PartModel, Place};
    let mut game = crypt(1);
    let wren = id(&game, "wren");
    let rows = |game: &Game<MemoryStorage>, at: PlaceName| -> BTreeMap<String, String> {
        game.form_of(wren, Place::at(at), Viewer::gm(None))
            .unwrap()
            .parts
            .iter()
            .filter_map(|p| match p {
                PartModel::Row { label, value, .. } => Some((label.clone(), value.text.clone())),
                _ => None,
            })
            .collect()
    };
    let before = rows(&game, PlaceName::Party);
    assert_eq!(before.get("Experience").unwrap(), "0 XP", "{before:?}");
    assert!(before.contains_key("Gold"), "{before:?}");
    accepted(
        game.run_command(
            "award_xp",
            &[wren],
            BTreeMap::from([(
                "amount".into(),
                Value::Number(charming_rpg_dsl::decimal::Decimal::from_int(300).unwrap()),
            )]),
        )
        .unwrap(),
    );
    accepted(
        game.run_command(
            "give_gold",
            &[wren],
            BTreeMap::from([(
                "amount".into(),
                Value::Number(charming_rpg_dsl::decimal::Decimal::from_int(25).unwrap()),
            )]),
        )
        .unwrap(),
    );
    let after = rows(&game, PlaceName::Party);
    assert_eq!(after.get("Experience").unwrap(), "300 XP", "{after:?}");
    assert_ne!(after.get("Gold"), before.get("Gold"), "{after:?}");
    let pointed = rows(&game, PlaceName::Hover);
    assert!(
        !pointed.contains_key("Experience") && !pointed.contains_key("Gold"),
        "{pointed:?}"
    );
}

/// The GM can start any status on any creature, from nobody, and time passes
/// and it ends without a halt: Drowsy, Hasted and Wild Shape each stopped the
/// rounds (see The GM starting a status in docs/engine/statuses.md).
#[test]
fn every_status_started_by_hand_lets_time_pass() {
    let defs = crypt(1).definition().clone();
    let names: Vec<String> = defs.statuses.iter().map(|s| s.name.clone()).collect();
    let mut halted = Vec::new();
    // Eight at a time, as a game takes longer to begin than to pass the time
    for names in names.chunks(8) {
        let mut game = Game::create_seeded(
            defs.clone(),
            MemoryStorage::default(),
            Box::new(FixedClock(0)),
            1,
        )
        .unwrap();
        automatic(&mut game);
        for who in ["ilse", "goblin_1"] {
            let who = id(&game, who);
            for name in names {
                if !game.statuses_for(who).iter().any(|s| &s.status == name) {
                    continue;
                }
                let edit = Edit::StartStatus {
                    until: None,
                    entity: who,
                    status: name.clone(),
                    lasts: Some(2),
                    anyway: true,
                    source: None,
                };
                accepted(game.edit(edit, None).unwrap());
            }
        }
        for _ in 0..3 {
            let mut outcome = game.advance_time(1).unwrap();
            while game.prompt().is_some() {
                outcome = game.answer(false, Answerer::Gm).unwrap();
            }
            if let Outcome::Halted { reason } = outcome {
                halted.push(format!("{names:?}: {reason}"));
                break;
            }
        }
    }
    assert!(halted.is_empty(), "{}", halted.join("\n"));
}
