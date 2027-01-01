# Working on Fifth

Rules for anyone, human or AI agent, changing this repository: Fifth, a game system for Charming compatible with fifth edition, and its scenarios, The Crypt and The Drowned Temple. Charming's own rules ([AGENTS.md](https://github.com/charming-rpg/charming-rpg/blob/trunk/AGENTS.md) in its repository) hold here as well, for the test code and for writing: stable maths, determinism, no `unwrap` outside tests, a failing test for every fix, and plain British English. What follows is Fifth's own.

## Where things are

* `systems/fifth/` - the game system, with `NOTICE.md`, `SRD_LICENCE.md` (what SRD 5.2.1's licence asks, and the record of every place Fifth went outside it), and `PLAN.md` (what Fifth covers of SRD 5.2.1, where it differs, and what is left)
* `scenarios/` - The Crypt and The Drowned Temple
* `tests/` - Fifth's tests, against Charming's crates at `../charming-rpg` (see README.md); `tests/support/` is a copy of the helpers of Charming's engine tests
* `LICENSE-CC-BY`, `LICENSE-CC0` and `LICENSE-MIT` - the game and its scenarios are under CC BY 4.0, its pictures in `systems/fifth/art/` under CC0 1.0, and the tests and scripts under MIT
* `CONTRIBUTING.md` - how to report a bug or send a change, for people new to Fifth
* `docs/` - the reviews of making a character in Fifth, the designs of its sheet, and The Drowned Temple as a worked example of designing a scenario
* `scripts/` - `test.sh` (the tests by group), `check.sh` (the game's files, their formatting, the links to lines of content and the trademark check, in `check-anchors.py` and `check-marks.sh`), `pin.sh` (records `CHARMING_REV`) and `release.sh` (runs the checks and every test, then builds the release archive)

## Fifth's rules are SRD 5.2.1's

Fifth follows SRD 5.2.1, a large game whose rules meet in ways that are not obvious. What looks like a broken rule, in a play-test or a review, may be what the rules say. Before fixing one, check it against the SRD 5.2.1 text and `PLAN.md`, and say which rule it breaks. If none does, the question is how Charming's page shows it, and it is not a bug here.

**Where Fifth differs from SRD 5.2.1, the SRD is right**, and Fifth is the bug, even where `PLAN.md` records the difference as a choice: a simplification there is a gap to close, not a decision to keep. For example, Fifth once treated a magic item as worn when it was only carried, where the SRD's Wearing and Wielding Items says "A magic item meant to be worn must be donned in the intended fashion".

Another case: a character may have the same spell twice, from two sources, each with its own rules. A high elf wizard learns Detect Magic from their lineage at 3rd level: always prepared, cast once a Long Rest without a slot, with the ability chosen for the lineage. They may also copy it into their spellbook as a wizard, prepared and cast with slots and Intelligence. Both are right, and the sheet lists two. A cleric whose background gives the Magic Initiate (Cleric) feat is another: the feat's spell sits beside the class's own copy.

## Only the SRD, and no trademarks

* **Nothing from outside SRD 5.2.1** goes into Fifth: no rule, name or text from any book, site or product but the SRD. Mechanics the SRD leaves to the GM may be written in Fifth's own words. Whatever is found from outside it is removed, and recorded in `SRD_LICENCE.md` by its kind alone, naming no book and quoting nothing of it
* **The attribution** in `NOTICE.md`, `systems/fifth/NOTICE.md` and the head of `systems/fifth/system.charmrpg` is the SRD's, word for word, and is kept so. The SRD asks for no other attribution to its publisher, so none is added anywhere else, and no endorsement is claimed. Fifth may say it is "compatible with fifth edition"
* **No trademarks**: no product's or publisher's name or mark, in content, documents, tests or commit messages, but in the attribution. Say "fifth edition", "the SRD", or "Fifth"

## Nothing from closed sites and tools

Nothing is read from, imported from, exported to or linked to a publisher's closed site or tool for its game, such as an online character builder: no reading its pages or its data, and no tool, link or test which depends on it. Such a site seldom has a public API, its terms usually restrict reading it by program, and its publisher is the one most likely to object to Fifth. A request, review or plan which touches one is raised as a major risk before any work, and is not built. Content which compares a rule cites the SRD instead.

The one exception is the SRD's attribution, which its licence requires word for word, address and all: the notices, `SRD_LICENCE.md` and the head of `system.charmrpg` keep the address it gives for where the SRD is published.

## Charming knows no game

Fifth is content. Where Fifth needs something Charming's language cannot say, the language gains a general building block, in Charming's repository first, and Fifth uses it once a released Charming has it, or once the copy beside this one does. Nothing specific to Fifth goes into Charming, and Charming's repository names Fifth only by a link to this one.

## Tables hold values, the DSL holds behaviour

A column of a CSV table says a value which several rows may give (a number, dice, a condition, a damage type), read the same way for each. A column which only one row sets, or whose values choose between branches written for particular rows (a flag such as "raises a zombie", an enum such as "kill" or "stun"), is behaviour in disguise: write it as rules or definitions of their own in the DSL, keyed on the thing they are for. For example, Finger of Death's flat 30 is `DAMAGE_PLUS`, a value Disintegrate's 40 shares, but the zombie it raises is a rule on Finger of Death.

## A table's columns are what others write to

A table of the game system with a `type`, such as `monster_attacks` of `monster_attack` or `spells` of `spell`, has a column for each attribute it gives, and others write to the same shape: a scenario adds rows to it with `adds_to`, as The Drowned Temple's `marsh_kin_attacks.csv` does, and its file must have every one of the table's columns; a definition of the type sets its attributes by name; and so do other people's scenarios and house rules, and what GMs make in the workshop and download. Charming refuses a column which names no attribute, and an added file missing one of the table's columns.

So treat a change to a type's attributes, or to a game system table's columns, with special care:

* **Adding** a column, with a default which keeps every row as it was, is safe for a definition, and needs the column added to every scenario file which adds rows to the table, here and elsewhere: say so as for a removal
* **Removing or renaming** one breaks every table and definition which names it, and those outside this repository cannot be fixed here. Do it only for a reason (as Tables hold values, the DSL holds behaviour gives one), update every scenario here which names it in the same change, and say so in the pull request under **Columns changed**, with what a scenario elsewhere must do, e.g. "remove the `RIDER_DEEP` column; the homunculus's own rules now give the deep venom"
* **Changing** a column's type, default or meaning breaks nothing as Charming loads, and quietly changes every row elsewhere: the same care, and the same note
* **Re-ordering** breaks nothing: Charming reads a table's added rows by their columns' names. It still rewrites every line of a long table, hiding what else changed, and moves a spreadsheet's columns under the person editing it: only for a reason, and never in the same change as anything else

## Checking a change

* `scripts/check.sh` runs `charming-rpg check` and `charming-rpg fmt --check` over the system and each scenario. Content stays formatted with `charming-rpg fmt`
* `scripts/test.sh` runs Fifth's tests by group: `creation` (characters made and levelled, the slowest by far), `maps` (zones, hazards, walls, moving and travel), `gm` (monsters, and what the GM and the rules run), `play` (class features, combat, spells, items and the scenarios) and `engine` (Charming, with Fifth as its sample: the browser's module, time passing, the library and speed). A commit runs only the smoke test (`fifth_smoke`, which uses every monster, spell and magic item), and a push to a branch none, as CI runs all but `engine` on the pull request, before a merge. Run the new or changed test by hand before committing it, e.g. `cargo test --test fifth_play hypnotic`, and see it fail without the fix. Fifth is data: a change to it does not change Charming, so `engine` runs as `CHARMING_REV` moves, or as those tests change, and every night. A test of what Charming does goes in `engine`, or better in Charming, not with Fifth's
* A fix is checked beyond the character it was found on: other classes, species and backgrounds, and what earlier play-tests list as fixed
* `CHARMING_REV` moves only with every group passing against that revision (`scripts/pin.sh`)
