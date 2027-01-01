# Fifth

[![CI](https://github.com/charming-rpg/charming-rpg-system-fifth/actions/workflows/ci.yml/badge.svg)](https://github.com/charming-rpg/charming-rpg-system-fifth/actions/workflows/ci.yml)
[![Licence](https://img.shields.io/badge/licence-CC_BY_4.0_%2F_MIT_%2F_CC0_1.0-blue.svg)](#licences)
[![Built from](https://img.shields.io/badge/built_from-SRD_5.2.1-8a2be2.svg)](NOTICE.md)
[![Rust](https://img.shields.io/badge/rust-1.96-orange.svg?logo=rust)](https://www.rust-lang.org)
[![prek](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/j178/prek/master/docs/assets/badge-v0.json)](https://github.com/j178/prek)

Fifth is a fantasy role-playing game, compatible with fifth edition, that you play in your browser with [Charming](https://github.com/charming-rpg/charming-rpg), a free engine for tabletop role-playing games. Its rules come from the System Reference Document 5.2.1 (SRD 5.2.1), which is published under a free licence, so a group that knows fifth edition will find the rules it expects.

Players build their characters in the browser, from twelve classes and nine species, and can take them up to 20th level. The GM runs the game, and Charming keeps the books: it rolls the dice and tracks hit points, conditions, spell slots and rests.

Two scenarios come with it:

* **The Crypt** is a short first fight, good for learning the ropes.
* **The Drowned Temple** is an adventure in a fen for four 3rd-level characters, to play over one or two evenings.

Fifth is an independent game. It is not official, and no publisher has endorsed it. [NOTICE.md](NOTICE.md) says what it is built from.

## What it looks like

| ![Making a character: a dwarf fighter's ability scores, and the sheet filling in below](docs/images/creator.webp) | ![The workshop's blocks: The Drowned Temple's last encounter, with its creatures, treasure and rewards](docs/images/blocks.webp) |
|---|---|
| Making a character: a dwarf fighter's ability scores, and the sheet filling in below | The workshop's blocks: The Drowned Temple's last encounter, with its creatures, treasure and rewards |
| ![The GM's screen in The Drowned Temple: the fight, the turn order, and Brannoc's actions](docs/images/map-gm.webp) | ![Brannoc's player's screen: only what he can see, his turn, and what he has left](docs/images/map-player.webp) |
| The GM's screen in The Drowned Temple: the fight, the turn order, and Brannoc's actions | Brannoc's player's screen: only what he can see, his turn, and what he has left |

## Playing Fifth

Charming does not include Fifth. Whoever runs your Charming server installs it from a release archive such as `fifth-0.3.0.charm`:

```
charming-rpg install fifth-0.3.0.charm --content /path/to/content
```

The archive holds the game and both scenarios. It doesn't hold the map pictures: the scenarios' maps use tile sets that come with Charming (`buildings`, `dungeon`, `jungle`, `overland`, `plains` and `swamp`), with Charming's `parchment` theme, and the archive names them. `install` refuses Fifth if the server lacks any of them, and says which. It checks every file, and loads Fifth as the server would, before it replaces an older copy. The server notices the new version without a restart. Games already under way keep the rules they started with.

## Making your own scenarios and house rules

Fifth is meant to be built on. A GM can write a scenario or a set of house rules for Fifth in Charming's workshop, try it in a test world, and download it as an archive, such as `the_old_mill.charm`. Another group takes it in with **Import…**, on their own Charming server. Anyone can also write them as files, in Charming's [game language](https://github.com/charming-rpg/charming-rpg/blob/trunk/DSL.md), and publish them in a repository of their own, named as Charming suggests: `charming-rpg-scenario-<name>` or `charming-rpg-layer-<name>`.

You are free to share what you make, as long as it is free of anyone else's copyright:

* **Use Fifth and the SRD, and your own work.** Rules, monsters and spells from Fifth are fine to use, because they come from SRD 5.2.1 under a free licence. Your story, maps, characters and pictures are yours
* **Copy nothing from published adventures, books, websites or apps**: no text, names, maps, characters or pictures, even a little, and nothing paraphrased closely
* **Keep the attribution.** Content built on Fifth includes SRD material, so include the SRD's attribution from [NOTICE.md](NOTICE.md), word for word. Download in the workshop asks for it, under **Attribution**
* **Choose a licence** when you download it: CC BY 4.0, CC BY-SA 4.0 or CC0
* **Name no trademarks, and claim no endorsement.** Say it is for Fifth, or "compatible with fifth edition"

[CONTRIBUTING.md](CONTRIBUTING.md#sharing-your-own-scenarios-and-house-rules) says more. This is guidance, not legal advice.

## What is in this repository

* `systems/fifth/`: the game itself: its classes, species, backgrounds, spells, items and monsters, the character maker and sheet, and their pictures. It is written in Charming's own language for describing games
* The game's lists are tables, which GitHub shows as tables you can search: for example [monsters](systems/fifth/monsters/monsters.csv), [spells](systems/fifth/spells/spells.csv), [weapons](systems/fifth/items/weapons.csv), [magic items](systems/fifth/items/magic_items.csv) and [species](systems/fifth/character/species.csv), with 74 tables in all, in folders by subject in `systems/fifth/`: `classes/`, `character/`, `spells/`, `monsters/`, `items/`, `hazards/` and `tables/` (the GM's random tables)
* `scenarios/`: The Crypt and The Drowned Temple
* `tests/`: tests that play Fifth on Charming's engine, from making a character to the end of The Drowned Temple
* `web-tests/`: tests that play Fifth through Charming's page in a browser (Playwright), against a whole stack: a character made on a phone and on a laptop, a fight in The Crypt, and The Drowned Temple's fog and a trap
* `docs/`: a step-by-step account of how The Drowned Temple was designed, the design of the character sheet, and what reviews of making a character and of a play session found
* `themes` and `tilesets`: links into the copy of Charming beside this one, for the colour schemes and map pictures the scenarios use

## Working on Fifth

You need a copy of Charming next to this one, in a folder called `charming-rpg`. The tests build Charming from there.

```
git clone git@github.com:charming-rpg/charming-rpg.git ../charming-rpg
scripts/check.sh           # checks the game's files and their formatting
scripts/test.sh            # runs every test
scripts/test.sh creation   # or one group: creation, maps, gm, play or engine
scripts/test-web.sh        # plays Fifth through Charming's page (needs Docker and Node, see below)
scripts/release.sh         # runs every check and test, then builds the release archive in dist/
```

[CONTRIBUTING.md](CONTRIBUTING.md) says how to report a bug or send a change.

`CHARMING_REV` records the version of Charming that Fifth last passed every test with. `scripts/pin.sh` updates it.

**The page's tests.** `scripts/test-web.sh` builds Charming from `../charming-rpg` into a Docker image with Fifth and its scenarios as its content, starts it with Dex and PostgreSQL, and plays Fifth in Chromium (`web-tests/`), as Charming's own page tests do for its small games, whose helpers they use. It needs Docker, OpenSSL and Node 24, and ports 17910 and 15590 free (`FIFTH_WEB_TEST_PORT`, `FIFTH_WEB_TEST_DEX_PORT` and `FIFTH_WEB_TEST_PROJECT` choose others). The first run builds Charming, which takes a while. Anything after the script's name goes to Playwright, e.g. `scripts/test-web.sh --grep phone`; the results are kept in `web-tests/test-results`, with the stack's logs in its `stack-logs/`. A run first removes whatever an earlier run of its project left, such as one killed outright, and the last run's image, which is kept until then. `FIFTH_WEB_TEST_KEEP=1` leaves the stack running for the next run, which `FIFTH_WEB_TEST_USE=<its folder>` runs against. These tests do not run with `scripts/test.sh`, as they need Docker; GitHub runs them on each pull request and nightly.

Fifth is written in Charming's game language as it is at that version: [DSL.md at `CHARMING_REV`](https://github.com/charming-rpg/charming-rpg/blob/6b1e3c838478ed9474d3dfba632620001620f652/DSL.md). The language on Charming's `trunk` may be ahead of it.

Fifth takes its rules from the SRD alone. [AGENTS.md](AGENTS.md) explains what that means for a change, and how to check one.

## Licences

* The game and its scenarios (`systems/` and `scenarios/`) are under the [Creative Commons Attribution 4.0](LICENSE-CC-BY) licence, like the SRD. Keep [NOTICE.md](NOTICE.md) with any copy
* The pictures in `systems/fifth/art/` are dedicated to the public domain under [CC0 1.0](LICENSE-CC0)
* The screenshots in `docs/images/` show Fifth, and are under [Creative Commons Attribution 4.0](LICENSE-CC-BY) like it
* The tests and scripts are under the [MIT licence](LICENSE-MIT)
