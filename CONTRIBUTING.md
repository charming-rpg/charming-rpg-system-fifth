# Contributing to Fifth

Thank you for helping. Fifth gets better through fixes to its rules, new tests, clearer text, and reports from groups who play it. This guide says how to take part. [AGENTS.md](AGENTS.md) holds the full rules for a change, and applies to people and AI tools alike.

## Ground rules

* **Be kind and patient.** Discuss the rules, not the person. Maintainers may remove comments, issues or pull requests that are rude or off topic
* **Fifth is built from SRD 5.2.1 alone.** Nothing may come from any other book, website, app or product, even a single name or phrase. This keeps Fifth free to share under its licence. If you aren't sure whether something is in the SRD, ask in the issue before you write it
* **No trademarks.** Write "fifth edition", "the SRD" or "Fifth", never a publisher's or product's name. `scripts/check-marks.sh` checks for the common ones
* **Nothing from closed sites or tools.** Don't copy from, link to, or build tools around a publisher's closed site or app, such as an online character builder

## Reporting a bug

Open an issue, and include:

* what happened, and what you expected
* the class, species, background and level of the character, or the scenario and the place in it
* **which rule it breaks**, with the section of SRD 5.2.1 that says so (for example "Rules Glossary: Grappled")

Fifth's rules meet in ways that aren't always obvious, so something that looks wrong may be what the SRD says. Naming the rule is the quickest way to tell. If no rule is broken, the problem may be in how Charming shows it: report it in [Charming's repository](https://github.com/charming-rpg/charming-rpg/issues) instead.

Wording suggestions are welcome too. Short notes from real tables help most.

## Suggesting a change

For anything larger than a small fix, open an issue first and say what you have in mind. A new rule, class feature or scenario may need something Charming's language can't say yet. In that case the language gains a general building block in Charming's repository first, and Fifth uses it after that.

## Setting up

You need:

* Rust 1.96 or later, through [rustup](https://rustup.rs)
* Python 3, for one of the checks
* a copy of [Charming](https://github.com/charming-rpg/charming-rpg) next to this repository, in a folder called `charming-rpg`

```
git clone git@github.com:charming-rpg/charming-rpg.git
git clone git@github.com:charming-rpg/charming-rpg-system-fifth.git
cd charming-rpg-system-fifth
scripts/check.sh
scripts/test.sh
```

`CHARMING_REV` names the version of Charming that Fifth last passed every test with. If a test fails on a newer Charming, check out that version in `../charming-rpg` to see whether the failure is yours.

[prek](https://github.com/j178/prek) runs the checks and a smoke test, of every monster, spell and magic item, for you on every commit, and the checks again before a push. Run `prek install` once to turn it on. Run the tests of what you changed yourself, e.g. `cargo test --test fifth_play hypnotic`.

GitHub runs the same checks and every test of Fifth on each pull request, and those of Charming itself, which use Fifth as a sample, every night and when `CHARMING_REV` moves, against Charming at the revision in `CHARMING_REV` (see `.github/workflows/ci.yml`). A pull request is merged only when they pass, and that commit is not tested again on `trunk`.

A change to the character maker, the sheet, a scenario or what the page shows of Fifth should also pass `scripts/test-web.sh`, which plays Fifth through Charming's page (see [README.md](README.md#working-on-fifth)). It needs Docker and Node, and runs on each pull request and nightly too.

## Sharing your own scenarios and house rules

Your own scenarios and house rules don't need to come here: you can share them yourself, as archives or in a repository of your own. A scenario or house rules for one table can then be played by any group with Fifth installed.

**Making one.** A GM makes a scenario or house rules in Charming's workshop, and **Download** saves it as an archive, with who made it, its licence and its attribution. Another GM takes it in with **Import…**. To publish it as files, lay the repository out as a content folder (`scenarios/<id>/` or `layers/<id>/`) and name it `charming-rpg-scenario-<name>` or `charming-rpg-layer-<name>`, as [Publishing content in a repository](https://github.com/charming-rpg/charming-rpg/blob/trunk/docs/dsl/files.md#publishing-content-in-a-repository) suggests. Its README names Fifth, and the version of Fifth it was made with.

**Keeping it free to share.** Content you share must be yours to share:

* Fifth's rules, monsters, spells and items may be used and changed freely, as SRD 5.2.1's licence allows. Your own story, maps, characters, text and pictures are yours to license
* Nothing may come from a published adventure, book, magazine, website, app or video game: not its text, names, places, characters, maps or pictures, and not a close paraphrase of them. Being inspired by a kind of story, such as "a haunted mill" or "a sunken temple", is fine
* Content that includes SRD material, as anything built on Fifth does, carries the SRD's attribution from [NOTICE.md](NOTICE.md), word for word, and says what it changed
* Choose a licence for it: CC BY 4.0 (like Fifth), CC BY-SA 4.0, or CC0
* Pictures follow the same rule as Fifth's own (see [Pictures](#pictures)): your own, or made with a tool whose licence lets you share them, with no artist, game or franchise named in the prompt
* Name no trademarks, and claim no endorsement. "For Fifth" or "compatible with fifth edition" is fine

This is guidance, not legal advice. If you aren't sure about something, leave it out, or ask in an issue.

**Offering it to Fifth.** A scenario that suits Fifth as a whole may come here as a pull request, like The Crypt and The Drowned Temple did. Open an issue first, as for any larger change. It is then licensed as Fifth's content is (see [Licence](#licence)).

## Making a pull request

1. Fork the repository, and make a branch for your change
2. Make the change, with a test that fails without it. In Fifth, a fix is also checked on other classes, species and backgrounds than the one it was found on
3. Run `scripts/check.sh`, and the groups of `scripts/test.sh` your change could break. They must pass, and CI runs every group the change needs on the pull request. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` must be clean if you changed the tests
4. Format content with `charming-rpg fmt` (`scripts/check.sh` tells you if it isn't)
5. Open the pull request, saying what changed and why, and which SRD rule it follows

Keep each pull request to one change. Small pull requests are reviewed sooner.

### Style

* Write in plain British English, in short sentences, with examples
* Text the players read, such as a spell's description, is the SRD's own words where the SRD gives them in prose
* Code in `tests/` follows Charming's rules: no floating point in game values, no `HashMap` or `HashSet`, and no `unwrap` outside tests
* Commit messages say what changed and why, in the same plain style

### Pictures

New pictures must be your own work, or made with a tool whose licence puts no conditions on what it makes. They are released under [CC0 1.0](LICENSE-CC0), like the rest of `systems/fifth/art/`. A picture's prompt or brief names no artist, game, franchise or trademarked creature. [systems/fifth/art/README.md](systems/fifth/art/README.md) says how the existing ones were made.

## Releases

Maintainers make releases with `scripts/release.sh`. It runs every check and test, then builds `dist/fifth-<version>.charm`, which server operators install with `charming-rpg install`. Raise the version in `systems/fifth/system.charmrpg` first, and pin `CHARMING_REV` with `scripts/pin.sh`.

## Licence

Fifth's content (`systems/` and `scenarios/`) is under the [Creative Commons Attribution 4.0](LICENSE-CC-BY) licence, its pictures under [CC0 1.0](LICENSE-CC0), and its tests and scripts under the [MIT licence](LICENSE-MIT).

Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion in Fifth is licensed in the same way, according to the part of the repository it is in, without any additional terms or conditions. You confirm that you have the right to submit it, and that it contains nothing from outside SRD 5.2.1 and nothing under another licence.
