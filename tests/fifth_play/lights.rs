//! Candles, torches, lamps and lanterns, lit and put out on a dark map.

use super::*;

/// The Crypt, dark, with Wren by its west wall holding what is named.
fn dark(things: &[&str]) -> (Game<MemoryStorage>, EntityId) {
    let defs = crypt_defs_with(
        "",
        (
            "scale   = 5\n  # How it looks",
            "scale   = 5\n  ambient = 0\n  fog     = \"sight\"\n  # How it looks",
        ),
        "dark",
    );
    let mut game =
        Game::create_seeded(defs, MemoryStorage::default(), Box::new(FixedClock(0)), 1).unwrap();
    let wren = id(&game, "wren");
    stand(&mut game, wren, 0, 5);
    for thing in things {
        give(&mut game, wren, thing);
    }
    (game, wren)
}

fn give(game: &mut Game<MemoryStorage>, who: EntityId, thing: &str) {
    let item = Value::block(charming_rpg_dsl::model::BlockKind::Definition, thing);
    accepted(
        game.run_command("give_item", &[who], [("item".into(), item)].into())
            .unwrap(),
    );
}

/// How many of a thing there are in the world.
fn made_of(game: &Game<MemoryStorage>, definition: &str) -> usize {
    (game.world().entities.iter())
        .filter(|e| e.definition.as_deref() == Some(definition))
        .count()
}

/// How many feet east of Wren's wall it is bright, and how many it is lit at
/// all, along row 5, which nothing stands in the way of.
fn lit(game: &Game<MemoryStorage>) -> (u32, u32) {
    let crypt = id(game, "crypt");
    let overlay = game.overlay_for(crypt, None).unwrap().unwrap();
    let wren = Viewer::player(Some(id(game, "wren")));
    let board = game.knowledge(crypt, wren).unwrap().board;
    let reach = |levels: &[&str]| {
        (1..16)
            .take_while(|x| {
                let cell = board.number(Point::whole(*x, 5).unwrap()).unwrap();
                let cell = u32::try_from(cell).unwrap();
                levels.iter().any(|l| {
                    (overlay.light.get(*l).into_iter().flatten())
                        .any(|(start, many)| (*start..start + many).contains(&cell))
                })
            })
            .count()
    };
    let feet = |cells: usize| u32::try_from(cells).unwrap() * 5;
    (feet(reach(&["2"])), feet(reach(&["1", "2"])))
}

fn act_with(game: &mut Game<MemoryStorage>, who: EntityId, action: &str, label: &str) {
    let given = offer(game, who, action, label);
    accepted(take(game, who, action, given));
}

/// Each sheds its Bright Light and its Dim Light beyond as far as SRD 5.2.1
/// says, from when it is lit until it is put out.
#[test]
fn each_light_reaches_as_far_as_the_srd_says() {
    for (key, name, bright, dim) in [
        ("candle", "Candle", 5, 10),
        ("torch", "Torch", 20, 40),
        ("lamp", "Lamp", 15, 45),
        ("hooded_lantern", "Hooded lantern", 30, 60),
    ] {
        let (mut game, wren) = dark(&[key, "tinderbox", "oil"]);
        assert_eq!(lit(&game), (0, 0), "{key}");
        act_with(&mut game, wren, "light_gear", &format!("Light {name}"));
        assert_eq!(lit(&game), (bright, dim), "{key}");
        act_with(&mut game, wren, "douse_gear", &format!("Put out {name}"));
        assert_eq!(lit(&game), (0, 0), "{key}");
    }
}

/// A torch burns for an hour in all, put out between or not, and is gone,
/// one dropped as well, which sheds no light where it lies.
#[test]
fn a_torch_burns_for_an_hour_and_is_gone() {
    let (mut game, wren) = dark(&["torch", "tinderbox"]);
    act_with(&mut game, wren, "light_gear", "Light Torch");
    accepted(game.advance_time_sure(400).unwrap());
    act_with(&mut game, wren, "douse_gear", "Put out Torch");
    accepted(game.advance_time_sure(400).unwrap());
    assert_eq!(made_of(&game, "torch"), 1);
    act_with(&mut game, wren, "light_gear", "Light Torch");
    accepted(game.advance_time_sure(199).unwrap());
    act_with(&mut game, wren, "drop", "Drop Torch");
    assert_eq!(lit(&game), (0, 0), "dropped");
    assert_eq!(made_of(&game, "torch"), 1, "dropped, and still burning");
    accepted(game.advance_time_sure(1).unwrap());
    assert_eq!(lit(&game), (0, 0));
    assert_eq!(made_of(&game, "torch"), 0);
}

/// A candle burnt out while it is carried is gone too, and the next is a new
/// one, with its own hour.
#[test]
fn a_candle_burnt_out_in_the_pack_is_gone_and_the_next_is_whole() {
    let (mut game, wren) = dark(&["candle", "candle", "tinderbox"]);
    act_with(&mut game, wren, "light_gear", "Light Candle");
    accepted(game.advance_time_sure(600).unwrap());
    assert_eq!(made_of(&game, "candle"), 1);
    assert_eq!(lit(&game), (0, 0));
    act_with(&mut game, wren, "light_gear", "Light Candle");
    accepted(game.advance_time_sure(599).unwrap());
    assert_eq!(lit(&game), (5, 10));
}

/// Things of one kind are not numbered, as they are where their type has a
/// token: ten torches are ten of "Torch", lit or not.
#[test]
fn two_torches_have_the_one_name() {
    let (mut game, wren) = dark(&["torch", "torch", "tinderbox"]);
    act_with(&mut game, wren, "light_gear", "Light Torch");
    assert_eq!(labels(&game, wren, "douse_gear"), ["Put out Torch"]);
    assert_eq!(labels(&game, wren, "light_gear"), ["Light Torch"]);
}

/// A lamp burns a flask of Oil for 6 hours, and is left when it is spent. With
/// no Oil, or no Tinderbox, it is not lit.
#[test]
fn a_lamp_burns_a_flask_of_oil_for_six_hours() {
    let (mut game, wren) = dark(&["lamp", "tinderbox"]);
    let refused = |game: &Game<MemoryStorage>| {
        (game.actions_for(wren).into_iter())
            .find(|o| o.action == "light_gear")
            .and_then(|o| o.unavailable)
    };
    assert!(refused(&game).is_some_and(|r| r.contains("burns Oil")));
    give(&mut game, wren, "oil");
    assert_eq!(refused(&game), None);
    act_with(&mut game, wren, "light_gear", "Light Lamp");
    assert_eq!(made_of(&game, "oil"), 0);
    accepted(game.advance_time_sure(3599).unwrap());
    assert_eq!(lit(&game), (15, 45));
    accepted(game.advance_time_sure(1).unwrap());
    assert_eq!(lit(&game), (0, 0));
    assert_eq!(made_of(&game, "lamp"), 1);
    assert!(refused(&game).is_some_and(|r| r.contains("burns Oil")));

    let (game, wren) = dark(&["torch"]);
    let no_fire = (game.actions_for(wren).into_iter())
        .find(|o| o.action == "light_gear")
        .and_then(|o| o.unavailable);
    assert!(no_fire.is_some_and(|r| r.contains("Tinderbox")));
}

/// A lantern's hood lowered leaves Dim Light for 5 feet, and raised again it
/// is as it was.
#[test]
fn a_hood_lowered_leaves_dim_light_for_5_feet() {
    let (mut game, wren) = dark(&["hooded_lantern", "tinderbox", "oil"]);
    act_with(&mut game, wren, "light_gear", "Light Hooded lantern");
    act_with(&mut game, wren, "turn_hood", "Lower the hood");
    assert_eq!(lit(&game), (0, 5));
    act_with(&mut game, wren, "turn_hood", "Raise the hood");
    assert_eq!(lit(&game), (30, 60));
}

/// In a fight, lighting one takes a Bonus Action and putting it out an action.
#[test]
fn a_light_costs_a_bonus_action_in_a_fight_and_an_action_to_put_out() {
    let (mut game, wren) = dark(&["torch", "tinderbox"]);
    let goblin = id(&game, "goblin_1");
    accepted(game.set_encounter(true, Some(vec![wren, goblin])).unwrap());
    while !game.turn_of().contains(&wren) {
        next_turn(&mut game);
    }
    act_with(&mut game, wren, "light_gear", "Light Torch");
    assert_eq!(number(&game, wren, "BONUS_ACTIONS"), 0);
    assert_eq!(number(&game, wren, "ACTIONS"), 1);
    act_with(&mut game, wren, "douse_gear", "Put out Torch");
    assert_eq!(number(&game, wren, "ACTIONS"), 0);
}
