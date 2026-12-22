# Review: making a Fifth character on the page

A usability review of character creation (Creation in docs/engine/characters.md), played by hand as a player on 2026-11-04. It covers the whole path from signing in to a finished character in the library, with Fifth, then in `private/` (see What a fifth edition slice showed in BACKLOG.md). Fifth's own notes say its creation "passes `charming-rpg check` but was not played". This is that play.

This review was written in Charming's repository, before Fifth moved to a repository of its own. Documents and files it names by path alone, such as `docs/engine/characters.md` or `BACKLOG.md`, are in [Charming's repository](https://github.com/charming-rpg/charming-rpg); `private/` is now this repository's root.

Attention is judged from size, contrast and position on the page. No eye tracking was done.

## How it was run

* The stack from `docker-compose.yml`, at commit 909682f, with Fifth's system and scenario mounted into `/app/content` by an override file, as the image copies only `content/`
* Chromium at 1440 by 900, and at 390 by 844 for a phone
* Signed in through Dex as `player@example.org`, with a password from `deploy/dex/credentials.generated`

## Summary

Making a character could not start. The first request for a draft failed with a 500, and the player saw a message meant for authors. Two small changes to Fifth's content, made in a copy, let it through. After that the wizard took about two minutes, and every step could be understood without the rules.

The serious problems were in what the player is shown, not what they can do:

1. Review shows numbers which are not what Finish saves (now fixed)
2. The finished character cannot be opened from the page
3. The sheet's preview marked every row as changed, even when nothing changed (now fixed)
4. A choice made while the last one is saving is silently undone

A second play, after those fixes, is at the end: A second play. Its worst findings are choices still being lost, text on the sheet overlapping, explanations going off the screen, and what a choice does being out of sight on the sheet.

A third play, by an experienced fifth edition player, is after that: A third play. The wizard is easy to use, but what it makes does not yet read as a fifth edition character: no class, no hit points, no attacks and an empty pack. It also suggests stacking the step and the sheet in one column.

A sixth play, by someone who had never played a role-playing game or used Charming, is at the end: A sixth play: a newcomer. They finished a legal wizard and found him again, but could not say from the sheet how he fights, and guessed 17 of 26 decisions.

A seventh play, by another newcomer, made a cleric: A seventh play: a newcomer makes a cleric. The front half now speaks to a newcomer, and 11 of 27 decisions were guesses; but nothing explained spell slots or preparing, the counts of prepared spells disagreed, and the kit's shield was not worn unless chosen again.

## The path

| Page | What the player does | Notes |
|---|---|---|
| First screen | Sign in | One clear button over a large picture. Browsers warn about the certificate twice, once for `localhost` and once for `dex.localhost`, before trusting `deploy/certs/ca.crt` |
| Dex | Email and password | Dex's own page, unstyled. It does not look like Charming |
| Home | Make a character, then pick a game | Three solid buttons of equal weight (Make a character, Join, Create) compete. The choice of game wraps "Cancel" beside the last game |
| Wizard, 9 steps | Name, Race, Background, Ability scores, Skills, Weapon, Armour, Shield, Review | Steps on the left, the step in the middle, budgets and the sheet on the right. On a phone the steps and sheet fold away, which reads well |
| Home again | "Wren Ashdown is in your library" | The library shows a name, "Checked against Fifth 0.1.0" and Remove, and nothing more |

## Blocker: a draft of Fifth fails before the first step

Choosing Fifth answered `500` from `POST /api/v1/drafts`, and the home page showed in red:

> \`self.STR\` is nothing, because draft has no STR, so it cannot be used in arithmetic; use \`default(self.STR, ...)\` to say what to use instead

* **Why**: an `assign` step with `values` starts each option as nothing until it is given (`crates/charming-rpg-engine/src/draft.rs`, "a list of values starts empty"). Fifth's sheet shows `STR_MOD`, `floor((self.STR - 10) / 2)`, so working out the sheet fails. The armour step's `require`, `self.STR >= this.option.STR_NEEDED`, fails the same way
* **One value fails everything**: a value the sheet cannot work out stops the whole draft, where it could show "nothing" in that row and carry on
* **The checker passes it**: `charming-rpg check` says "No errors found", so the first to learn of it is a player
* **The words are for authors**: a player cannot use `default(...)`. The server's log says nothing
* **Drafts are left behind**: each failed try still left an empty draft, "Unnamed, Fifth, at Name", in the library

Changing the six modifiers to `default(self.X, 10)` and the armour rule to `default(self.STR, 0)` let the wizard open. These changes were made in a copy, not in `private/`.

## Findings, worst first

### 1. Review is not what Finish saves (fixed)

Review says "Check everything", beside a sheet showing Dexterity 14, Intelligence 15, Level 1, Hit points 10 and Armour class 13. The character saved has Dexterity 16, Intelligence 16, Level 0, Hit points 0 and, worked out, Armour class 14. Race bonuses are added in `finish`, and a class comes later from the GM, but neither is said. A player checks numbers which then change.

Suggestion: show the sheet as Finish would make it on the Review step, or say on Review what Finish will add.

**Fixed**: Review shows each value Finish changes, and why, e.g. "14 → 16, from High elf, on finishing". The second play found it still only on Review (see A second play, 6).

### 2. The finished character cannot be opened

The library lists a name and nothing else. There is no way on the page to see the character's sheet once it is finished. The values above were read through `GET /api/v1/characters`.

Still found in the third play: Edit (Editing a character in play in docs/engine/characters.md) is the only way in, and leaving it leaves a draft behind (see A third play, 11).

### 3. The sheet's preview marked every row (fixed)

Pointing at an option previews what it would do: the sheet shows a value as it is, then as it would be, in bold blue. When the option changes nothing, every row is still shown as changed, so the preview says nothing. On the race step, with bonuses added only at Finish, all 47 rows were marked.

The cause was in `side()` in `crates/charming-rpg-server/web/creation.js`. When the previewed value was the same as now, `value` became the Explain button (an element), and `moved = next !== value` compared the text with that element, so it was always true. The same comparison made every such row flash after each change. **Fixed**: the text is compared, and the button only shown, with a test in `web-tests/tests/creation.spec.js`.

### 4. Quick choices are undone without a word (fixed)

Setting four ability scores in quick succession kept two. The others went back to "Choose". Creation in docs/engine/characters.md says a click before the last one is saved is ignored, not queued, and that is safe. But a list has already shown the new value when the click is ignored, and the page then quietly puts the old one back. A keyboard user, or anyone quick, loses choices and may not notice.

Suggestion: disable the step's controls while saving, or keep the last choice and send it when the save before it is done.

Still found in the second play, where four quick choices kept one. **Fixed**: a choice made while the last is saving waits, and is sent when it is saved, with a test in `web-tests/tests/creation.spec.js`.

### 5. The sheet hides what matters

* About 47 rows, longer than any step, many of no use while making a character: death saves, movement left, actions, reactions
* It never shows race, background or the skills chosen. "Skills: none" stays after four have been chosen
* "Gold 0" on the sheet sits beside "100 of 100" in Budgets
* Modifiers are listed far below their scores

Suggestion: a sheet for creation, set in the game system, in groups, with what has been chosen at the top.

**Mostly fixed**: Fifth's sheet is now in groups, with modifiers beside their scores, and "Chosen so far" shows race, background and the skills chosen. Equipped comes first, not what has been chosen (see A second play, 8).

### 6. Red text for a limit

Once two skills are chosen, the other thirteen each say "2 are chosen. Take one off first" in red. Red reads as an error. The step is complete. One line above the list would say it once.

Still found in the second play.

### 7. Smaller

* Ability values are shown as "+15", which in this game reads as a modifier, not a score
* Next looks the same when disabled as when enabled. Only the words below it differ
* The budget's preview strikes through the value the change would leave, and shows the present one bold, so "~~98~~ 100" means "if you take this off". It reads backwards
* Throwing a draft away asks on the page inside the wizard, and with the browser's own `confirm` on the home page
* The list of scenarios is sorted by id, not by what it shows, so "The Crypt" (`fifth_crypt`) sits between Dicey and Two Bonk
* On long lists, Skills and Weapon, Next is about 1,800 pixels down the page
* "Make a character" sits against its heading with no space

Fifth's content, for its author:

* Weapons for sale include monster attacks (Slam, Bite), shown greyed as "Not for sale", and a second Greatclub at 0 gp with 2d8 damage
* Quarterstaff and Greatclub cost 0 gp, where they cost silver
* Descriptions differ: the Mace gives its damage, the Dagger does not

## What works

* Every option that cannot be taken says why, in the game's words: "You have Arcana already" from the background, "You have Perception already" from the elf, "Needs Strength 13"
* Values already given are marked "(swap)" in the other lists, and choosing one swaps them
* The gold budget follows each purchase, and Review says "Gold: 88 will carry over"
* Search on long lists
* Steps done are ticked, and the step reached is numbered
* On a phone, the steps become "Step 1 of 9: Name" and the sheet a closed section

## Attention

* **First screen**: the picture takes most of the eye. Sign in is the only strong colour, so there is no doubt what to do
* **Home**: three solid buttons of the same weight. With no worlds and no characters, nothing says which comes first
* **Wizard**: the sheet column outweighs the step. Its boxed numbers draw the eye from the choice being made. While previewing, the bold blue rows draw it more
* **Review**: little in the middle, "Nothing to put right" and the gold left, and the whole of the sheet beside it

## Saving

A draft is saved at every choice, not at each page. Each choice is sent at once, and the bar at the top says "Saving", then "Saved", or "Not saved. Trying again." if the connection drops (see Creation in docs/engine/characters.md). A player can leave and carry on from the home page, under Unfinished.

The player is told only by that one small grey word beside "Throw away". Nothing says that leaving is safe, or what "Carry on" will bring back.

## The sheet's two numbers

A value in a dotted box is a button: pressing it explains how the value was worked out (see Explain in docs/engine/explain.md). A bold blue value beside it, with the boxed one before it, is a preview of what the option under the pointer would make it. Until finding 3 was fixed, the pair appeared even when the two were the same.

## The character made

| | |
|---|---|
| Name | Wren Ashdown, high elf, sage |
| Scores, with race | Strength 8, Dexterity 16, Constitution 13, Intelligence 16, Wisdom 12, Charisma 10 |
| Senses and speed | Darkvision 60, speed 30 |
| Skills | Arcana and History from the background, Perception from the race, Investigation and Insight chosen |
| Gear | Dagger in hand, leather armour, 88 gp |
| Level | 0, with 0 hit points and no class, until the GM's "Gain a level" |

## A second play

Played again on 2026-11-04, after the fixes in commit 9fb0f9d, to look for attention issues, unclear next steps, inconsistent formatting, errors and visual noise. The page served matched commit b0a18e5. Chromium at 1440 by 900 only; the phone was not checked again. The character was Tamsin Reed, high elf, sage, with a dagger and leather armour. It took about four minutes, and every step could be understood.

The sheet beside the steps is much better: in groups, with what has been chosen, sources marked, and a figure filling as weapon and armour are chosen. Most of what is left is where things are, and how they are said.

### Errors

1. **Quick choices are still lost.** Four ability scores given quickly kept one, Intelligence 15. The others went back to "Choose", and the bar said "Saved" (finding 4 above). Fixed, as finding 4
2. **Text overlaps on the sheet** (fixed).
   * A skill chosen on the Skills step has a chip with its own name, which sits on top of the label: "InvestigaInvestigation". On Review it cannot be read
   * On Review, "INTELLIGENCE" runs into "+2 → +3", which is wider than the card's heading has room for
   * In "In a fight", "Proficiency" spills out of its hexagon, and "Armour" is squeezed into its shield
   * **Fixed**: a source gives way in a row, cut short with its name in its tooltip; a stat's label is under its value; a large value changing shows the old one small. Fifth's chosen skills, in `private/`, now have no source, as their mark says they are trained, which also answers 22. Tests in `web-tests/tests/sheets.spec.js`
3. **The explanation goes off the screen** (fixed). Asking why Constitution is +1, on Review, put the explanation at the foot of the screen, with its bottom at 963 pixels of 900, so Close could not be seen. The sheet was at the top, away from the value asked about. **Fixed**: with a sheet, the wizard fills the screen and no more, each column scrolling by itself, so the sheet's foot is always in sight
4. **The explanation uses the author's words** (fixed in Fifth's content). It says "+1, from: Con mod 1". A player wants "from Constitution 13". Pressing "Con mod 1" goes on to "from Constitution 13", so the words were the fault: Fifth, in `private/`, now names them "Constitution modifier" and so on. The explanation wrote "-1" where the sheet writes "−1"; it now writes a minus sign
5. **Nothing can be explained, and changed values cannot** (the first fixed). An empty slot's "—", e.g. Cloak, is dotted like a value which explains itself, and asking gives "—, from: cloak nothing". On Review, the values about to change, "+2 → +3", are not buttons, though those are the ones a player would ask about. **Fixed**: nothing, "—", is no longer a button. Changed values stay as they are: Explain works the draft out as it is, so it would explain the old value, and each says why it changes, e.g. "from High elf, on finishing"

### Data far from where you look

6. **What a choice does is out of sight.** On Armour, the lit group is Equipped, and armour class changes in "In a fight", about 600 pixels further down the sheet. On Race, pointing at Hill dwarf shows only "Race: To choose → Hill dwarf". Its +2 Constitution, speed 25 and darkvision are not shown, and a race's bonuses first appear on Review, five steps later
7. **Gold is in three places**: Budgets, Gold in Equipped, and "Gold: 88 will carry over" on Review. Once the sheet has scrolled, Budgets is out of sight, so Gold in Equipped is the one seen
8. **The sheet is in a different order from the steps.** Equipped, steps 6 to 8, comes first, then race and background. On the Name step the sheet opens on an empty figure. The name itself is only the sheet's title
9. **Review lists nothing** (fixed, see A fourth look). The step shows "Nothing to put right" and the gold left. What Finish will change is spread over the sheet, in the same bold blue and strike through as a preview, so it reads as "something I am pointing at", not "what Finish will do"
10. **The Features tab is nearly empty.** "Race, class and background" repeats Race and Background from "Chosen so far", with no class. Darkvision, keen senses, trance, fey ancestry, the cantrip and Researcher are on neither tab

### Unclear next steps

11. **Next looks enabled when it is not** (finding 7 above; fixed, see A fourth look). It is the same solid colour with `aria-disabled`, and only the small grey words under it differ. Those say what is missing three ways: "Name is needed", "Choose 1 more", "6 still to give". The Skills step says it a fourth way, above the list: "Choose 2: 0 chosen"
12. **"Choose one, or none" has no None** (fixed, see A fourth look). Weapon, Armour and Shield say it, and the way to choose none is Next, which is not said
13. **After Finish, there is nowhere to go** (fixed, see 11 of A third play, and A fourth look). The home page says "Tamsin Reed is in your library. Bring them to a world from its list of seats", to a player with no worlds, and the character still cannot be opened (finding 2 above). Focus lands on another draft's "Carry on", so Enter carries on a different character
14. **"To choose" for what is worked out.** Before ability scores are given, Initiative and Armour in "In a fight" say "To choose ›". Neither is chosen; both come from Dexterity

### Inconsistent formatting

15. **Four ways to say empty**: "—", "None", "Nothing." and "None yet."
16. **Zero is "0"**, where every other modifier is signed. "+0" would match
17. **Rows laid out two ways.** Race and Background are indented, a label and its value on one line. "Skills chosen", "Saves" and "Resists" are not indented, with the label above the value
18. **A group's corner changes meaning.** It is a button naming a step ("Weapon", "Race", "Ability scores") until the group is lit, then words ("Filled by Weapon"). "In a fight" names "Ability scores", though armour is chosen on Armour
19. **Two typefaces.** The sheet is in a serif and the steps in a sans serif. Within the sheet, "To choose ›" is serif and bold in the ability cards, and sans serif elsewhere
20. **The home page wraps.** "Carry on" and "Throw away" are each on two lines. "Checked against Fifth 0.1.0" wraps at a different width on each row. "Make a character" still sits against its heading (finding 7 above)

### Visual noise

21. **Red for what is not wrong.** "2 are chosen. Take one off first" is still on all thirteen other skills (finding 6 above). "You have Arcana already" is red as well, and it is information
22. **A chip naming the skill it is beside** (fixed in Fifth's content, see 2). "Insight [Insight]": for a skill chosen on the Skills step, the chip names the skill, not where it came from
23. **Each ability's description repeats its name** (fixed in Fifth's content): "Strength", then "Strength: melee attacks, Athletics, carrying."
24. **The page scrolls as well as the sheet** (the first fixed, see 3). Scrolling down Skills to reach Next left the page scrolled on Armour and Shield, which opened with the bar at the top and the step's title off the screen. Pointing at an option also moves the rows below by a few pixels, as "To choose" becomes words
25. **Equipped is about 350 pixels high** for a figure and seven slots, five of them empty

### The paper doll is not the design

26. **The figure on the page is not the one designed.** Making a character and the sheet in play draw the same figure, with `figure()` in `crates/charming-rpg-server/web/sheet.js` and the theme's `figure.svg`. That differs from the design, `docs/design/fifth-sheet-character.svg`:

| | Design | Page |
|---|---|---|
| Figure | One shaped outline, filled, standing on a shadow | Lines: a circle for the head, straight limbs, not filled (`content/themes/parchment/figure.svg`) |
| Callouts | Boxed: a small label, the name in bold under it, and a dotted line to a dot on the body | A label over a dashed rule. No line to the body: the slot's place is marked only while its callout is pointed at |
| Main hand | On the viewer's left: the figure faces the viewer, so its right hand is on the left | On the viewer's right |
| Sides | Left: Cloak, Armour, Main hand, Boots. Right: Focus, Shield, Off hand | Left: Off hand, Shield, Armour, Boots. Right: Main hand, Cloak, Focus |
| Under it | A bar for weight carried, three places for attunement, and Inventory › | Gold only |

The main hand is wrong, not only different. Sheets in docs/dsl/sheets.md's example has `anchor = "hand-right"; side = "left"`, as the design does. Fifth's `sheet.charmrpg` gives the main hand `side = "right"`, and the parchment figure draws `hand-right` on the viewer's right, as a mirror would. The cloak is the same: its mark is on the figure's left shoulder, and its callout on the right, with no line between them.

The wizard's design, `docs/design/fifth-creation-wizard.svg`, has no figure. It shows the slots as three small boxes, "Main hand: Weapon, step 6", "Armour, step 7" and "Shield, step 8", beside the purse. The page shows the whole figure first, which is why the sheet opens on an empty figure (8) and Equipped is so high (25).

The design drew the dagger in the hand. There are no pictures of weapons yet, so it no longer does: a weapon is named in its callout, and only armour is drawn, as `worn`.

Suggestions: draw the figure as designed, filled, with the hands the right way round, Fifth's slots on the sides the design has, and a line from each callout to its place. While a character is being made, show the slots as the wizard's design does, which needs a sheet to lay a group out differently while drafting, where today `drafting` can change only a value.

### Fixed since the first play

* Review shows what Finish adds, and why (finding 1)
* The sheet is in groups, and shows what has been chosen (finding 5)
* Ability scores are no longer shown as "+15" (finding 7)
* Pointing at armour fills the figure's body

### Fifth's content, still

* A second Greatclub at 0 gp, with 2d8, is not marked "Not for sale"
* Slam, Bite and Longsword +1 are in the list for sale
* Damage is given for the Mace and not for the Dagger or the others

## A third play

Played on 2026-11-05 by an experienced fifth edition player, judging usability, clarity, information and layout. The stack was rebuilt at commit 6f924f0, after MVP 25 and 26, with Fifth mounted as before. Chromium at 1440 by 900, and briefly at 390 by 844. The character was Corwin Vale, hill dwarf, soldier, with the standard array, Perception and Survival, a greataxe, scale mail and a shield. It took about three minutes.

### Verdict

The wizard is easy to use. Every step can be understood, nothing is lost, and nothing goes wrong. But what it makes does not yet read as a fifth edition character. A fifth edition player finishes and asks "where is my fighter?"

As a test of the engine and the page, it is good. For real fifth edition players, it is not yet.

### What works

* Nine short steps, ticked when done, with Back, Next and saving at every choice
* Quick choices are kept: six ability scores given at once all stayed (finding 4, fixed)
* Every option that cannot be taken says why: "You have Athletics already", "Costs 75 gp, and 70 gp is left", and "(swap)" in the other ability lists
* The descriptions are good shorthand: "+2 Constitution, +1 Wisdom. Speed 25, darkvision, resistant to poison", "AC 13 + Dex (max 2)"
* Review shows what Finish adds, and why: "14 → 16, from Hill dwarf, on finishing", "30 feet → 25 feet"
* The ability cards, with the modifier, then saves and skills under it, and "Soldier" beside the skills it gave
* On a phone, the steps fold to "Step 4 of 9" and the budget to one line

### What a fifth edition player misses

1. **No class.** Fifth has the fighter, rogue, wizard and cleric, but a class only comes from the GM's command for gaining a level, and the wizard never says so. The finished character has hit points "0 of 0", saves "None", and Proficiency +2 at level 0. In fifth edition, class is the first choice: skills, armour, weapons and hit points follow from it
2. **A two-handed weapon with a shield.** A greataxe and a shield were both accepted, with armour class 16. The figure's off hand still says "—"
3. **The weapon list** (Fifth's content):
   * Damage is not given for most weapons. The greataxe says "Heavy, two-handed", with no 1d12, and the longsword gives only "Versatile (1d10)"
   * The quarterstaff and greatclub cost 0 gp
   * A second greatclub, 2d8 for 0 gp, can be bought. It is the best weapon on the list, and free
   * Slam, Bite and Longsword +1 are listed, as "Not for sale"
   * There is no battleaxe or warhammer, the dwarf's own weapons
   * Only one weapon can be carried
4. **Missing from the finished character**: an attack ("Greataxe +4, 1d12+2 slashing"), languages, darkvision, tool proficiencies, and the background's equipment. Inventory says "Pack: None."
5. **One way to give ability scores**: the standard array. There is no point buy, and no rolling

### Clarity

6. **What a race gives is out of sight until Review.** After choosing Hill dwarf, the sheet said Speed 30, Constitution 14 and Resists "Nothing." for five steps. The "?" on Ability scores says only "Your race adds to these when you finish", not "+2 Constitution, +1 Wisdom"
7. **Explain lists inputs in the author's words, and adds nothing up.** "Why is Armour 16?" lists "NATURAL_AC 0", "armour Scale mail", "Scale mail's MAX_DEX 2", "Shield's Magic bonus 0" and "cloak nothing", but not the shield's +2. A player wants "14 from scale mail, +0 Dexterity, +2 shield: 16"
8. **The preview reads backwards on a chosen option.** Pointing at Perception, once chosen, shows "+3 → +1": what taking it off would do (finding 7)
9. **"Chosen at Ability scores"** is the tooltip on every skill row, including those from the background and the Skills step. **Fixed**: a value still to come says "Needs Ability scores", and a button to a step "Go to Race"
10. **Review contradicts Edit** (fixed). It says "A finished character can only be changed by hand", beside an Edit button on the home page. When editing, it still says "Finishing adds this character to your library". **Fixed**: an edit's Review says "Check what changes. Nothing on Corwin Vale changes until the edit is applied.", and a new character's points to Edit, with a test in `crates/charming-rpg-engine/tests/character_edits.rs`

### Layout and finding the way

11. **A finished character still cannot just be looked at** (finding 2, fixed). Edit is the only way in. It opens on Review with the whole sheet, now with Inventory and Notes, but leaving it leaves "Editing Corwin Vale, Fifth, at Review" under Unfinished. **Fixed**: **Open** in the library shows the sheet to read, leaving no draft, with a test in `web-tests/tests/sheets.spec.js`
12. **The step spreads its content over its whole height** (fixed). There are 100 to 150 pixels of space under each step's prompt, a wide gap between Shield and Shield +1, and Next moves between 760 and 822 pixels as the content changes. **Fixed**: the step keeps to the top of its pane, and Back and Next stay in sight at its foot however long the list, with a test in `web-tests/tests/sheets.spec.js`
13. **Still found**: the main hand is on the viewer's right (A second play, 26); "2 are chosen. Take one off first" in red on every other skill (21); zero as "0", not "+0" (16); "—", "None", "Nothing." and "None yet." for empty (15)
14. **The home page**: "Carry on" and "Throw away" wrap; "Checked against Fifth 0.1.0" wraps at a different width on each row; "Make a character" sits against its heading; the games read "Fifth (Make a character)", saying nothing of what Fifth is; and "The Crypt" sorts between "Dicey Start" and "Two Bonk with a GM"
15. **Dex's page** is unstyled, and says "Log in to Your Account". It does not look like Charming

### One column for the step and the sheet

Watching the play, the step and the sheet would read better stacked in one column: the choice at the top, the sheet under it, with the steps still on the left.

Today, at 1440 pixels, the step and the sheet are each about 580 pixels wide, side by side. Neither has room:

* The step's options are short, one or two lines, but the column is narrow enough that descriptions wrap, and it fills its height with space (12)
* The sheet's groups are squeezed into two narrow cards a row, and the figure takes the whole width of its column
* The eye goes back and forth between two columns of the same weight (Attention, above), and the sheet's boxed numbers pull it from the choice

Stacked, both get about 1,180 pixels:

* The choice is at the top, where the eye starts, with Next under it, and no empty space to fill
* Options could sit two or three a row: races, backgrounds, armour
* The sheet's groups could sit three a row, so far more of it is in sight at once
* Budgets could go in the bar at the top, beside Saved, where they are always seen (A second play, 7)

The cost is that the sheet goes below the choice. On a long list, Skills or Weapon, what pointing at an option changes would be off the screen, and the preview is much of the sheet's worth while choosing (A second play, 6). Ways round it:

* Keep the step to a fixed height, its list scrolling inside it, so the top of the sheet is always in sight
* Open the sheet on the group the step fills, as the lit group is today, and put that group first
* Or show the lit group's rows in a strip between the choice and the rest of the sheet

On a phone the page is already one column, with the sheet folded, so this would make the two layouts closer.

### Fixed since the third play

* The page: items 9 to 12 above. "2 are chosen. Take one off first" and "You have Athletics already" are quiet, not red, and a full list says once "Choose 2: 2 chosen. Take one off to choose another." Library rows keep their buttons together, the scenarios are in order of name, and "Make a character" has room under its heading. Text everyone reads and nobody writes has no "Seen by everyone"
* Fifth's content, in `private/`: a shield is refused beside a two-handed weapon, "Your Greataxe needs both hands." (2); every weapon gives its damage, the club, greatclub, quarterstaff and javelin cost silver, and the battleaxe, warhammer, light hammer and spear are for sale, and the ogre's greatclub is not (3); the sheet has Attacks, "+4 to hit, 1d12+2 slashing", and darkvision (4); and what the race gives is under Chosen so far, with its speed and resistance on the sheet as soon as it is chosen (6)
* A class (1): Class is the second step, after Name. The fighter, rogue, wizard and cleric each give their hit die, saves, armour and shields, and the list and number of skills to choose from: two for most, four for a rogue. A fighter then chooses a fighting style, and a rogue two skills for expertise. The finished character is 1st level, with its hit points, spell slots and 1st level features: Second Wind, Sneak Attack, Arcane Recovery, and a Life cleric's Bless and Cure Wounds. Spells are chosen too, since MVP 27: a wizard's and a cleric's three cantrips, a wizard's six spells for its spellbook, a cleric's prepared spells, and a high elf's wizard cantrip, each saying where it came from, "from Wizard". The rest of a cleric's list is still given by the GM. The engine gained one general thing for it: how many a `choose` step takes can be worked out from earlier choices (see Creation in docs/engine/characters.md)
* Point buy (5): a step, Ability method, chooses the standard array or point buy, 27 points with 14 and 15 dearer, each in a step of its own, so changing the way keeps what each was given. Ability points show only for point buy, as a budget can now have `when`. Rolling is still to do
* The figure (13): the parchment figure names its hands and arms as its own, as it faces the viewer, so the main hand is on the viewer's left, with its callout. Fifth's slots are on the sides the design has: cloak, armour, main hand and boots on the left; focus, shield and off hand on the right
* Explain (7) tells a sum a term to a line, each with what it read, which add up to the value (see A sum in docs/engine/explain.md)
* One column (below) is built, as a review of the layout suggested (see docs/REVIEW_SHEET_LAYOUT.md) The preview on a chosen option (8) now says "If you take Perception off:"

### Fixes, in order

1. A class step, giving hit points, saves and the list of skills to choose from (Fifth's content, with a note in the wizard if the GM is to give it)
2. Show what a race gives as soon as it is chosen (6)
3. A two-handed weapon leaves no hand for a shield, and the weapon list put right (2, 3)
4. Attacks, languages and senses on the sheet (4)
5. Open a finished character without editing it (11)
6. Try the step and sheet in one column

Most of what a fifth edition player misses is Fifth's content, not the engine. The clarity and layout findings, 6 to 14, are the page's.

## A fourth look

On 2026-11-05, after the third play's fixes, the low hanging fruit: what was still open and quick to put right. The stack at commit 2939642, with Fifth mounted as before, Chromium at 1440 by 900. The character was Hale Brannock, hill dwarf fighter, soldier, with a longsword, chain mail and a shield.

### Found, and fixed

1. **Review promised hit points the character did not get.** Review said "Hit points 14 → 15, from Hill dwarf, on finishing", and the character saved had 14. Fifth's `first_hp` added the race's Constitution, and Review's sheet is the character as finished, whose Constitution had it already, so it was added twice. `final_mod`, for a cleric's prepared spells, did the same. The cause was a race's increases being added by `finish`, so every value meant to be final while drafting had to add them itself. Fifth, in `private/`, now stores each base score, `STR_BASE` and the others, which the Ability scores step gives, and works each score out from it and what the race adds: `STR = STR_BASE + race.STR_BONUS`. A score is on the sheet with its race as soon as the race is chosen, so pointing at Hill dwarf shows "Constitution 10 → 12" and "Wisdom 10 → 11" (6, A third play), nothing changes on finishing, and `first_hp` reads the Constitution modifier. Speed, darkvision and resistances are the race's in the same way, with `SPEED_BASE`, `DARKVISION_BASE` and `RESIST_BASE` for a creature's own, so the sheet needs no special case while drafting, and `finish` sets none of them. Pointing at a race did not list a resistance or darkvision among what it changes, as the strip listed only values marked as changed, and a resistance is a chip which comes, and darkvision a row shown only once it is more than 0. The strip now also lists chips which come or go, "Resists None → poison", and values shown only now, or no longer, "Darkvision — → 60 feet", by comparing the sheet with its preview. It leaves out words, such as what a race gives, which the option pointed at says already. Tested in `web-tests/tests/sheets.spec.js` Monsters and the crypt's characters store their base scores. Library characters made before keep no scores, as their stored ones have other names
2. **The figure ran under the next column.** While a character is made, at 1440 pixels, Equipped is a narrow column 248 pixels wide, and the figure needed 307: the Shield callout was cut to "To cho", and Gold's value could not be seen. The picture now gives way before the callouts, at most 10rem wide, and "To choose ›" in a callout is smaller and may wrap. On a phone, the figure no longer takes a whole screen (suggestion 11 in docs/REVIEW_SHEET_LAYOUT.md). Tested in `web-tests/tests/sheets.spec.js`
3. **Next looked enabled when it was not** (11). A button with `aria-disabled` is now an outline, Next and Finish, and so is an option which cannot be taken, and a `−` or `+` which cannot be pressed. The point-buy `−` is a minus sign, not a hyphen
4. **No None** (12). A step which may have none, with none chosen, says "None chosen. Next goes on without." under Next
5. **Review lists nothing** (9). The strip under the step, which says what a choice pointed at changes, said "Point at a choice to see what it changes" on Review, where there is nothing to point at. It now lists what finishing changes, "Constitution 14 → 16", a card's stat without the save and skills which follow from it. Review also said "The whole sheet is beside this", where it is below
6. **After Finish** (13): "Hale Brannock is in your library: Open shows their sheet. To play them, bring them to a world from its list of seats."
7. **Smaller**: "Fighting style New step" broke over two lines; "New step" is now on a line of its own. A library character's key no longer offers "Ask how it was worked out", as nothing on it explains. Each ability's description no longer repeats its name, "Melee attacks, Athletics, carrying." (23)

### Still open

* "To choose ›" for what is worked out, not chosen: Armour and Initiative before Ability scores (14). The engine says "To choose" for any value waiting on a step
* Monster weapons, Slam and Bite, a Longsword +1 and the ogre's Greatclub, are in the list for sale, marked "Not for sale". A `choose` step offers every definition of its type, and cannot leave some out
* Prices under a gold piece are "0.1 gp", where a fifth edition player says "1 sp"
* Eleven of a fighter's eighteen skills say "Not a Fighter skill." They now look unavailable, but are not folded away (suggestion 9 in docs/REVIEW_SHEET_LAYOUT.md)
* "Hit points" twice on a finished sheet: the group and its track

All five are done since: see After the fourth look.

## After the fourth look

On 2026-11-06, what a fifth edition player still missed after the third play, and what the fourth look left open. Each needed something general of the engine, now in Choice processes in docs/dsl/choice-processes.md (see Making a character in docs/page/making-a-character.md), and Fifth's content to use it. Fifth's creation is now tested in `tests/fifth_creation.rs`, which makes four characters and seats a cleric in the crypt.

### What a fifth edition player missed

1. **Languages.** A race gives its own, Common and Dwarvish, and a human, a high elf, an acolyte and a sage choose more, from the standard and exotic languages, with what the race speaks already not offered. The sheet lists them under Proficiencies and defences
2. **Tools.** A rogue has thieves' tools, a criminal thieves' tools and bone dice, a soldier bone dice and land vehicles, and a hill dwarf chooses smith's, brewer's or mason's tools. Each is listed once
3. **Equipment.** A class and a background give their kit, in the pack without asking: a wizard's spellbook, a cleric's holy symbol, a rogue's thieves' tools, and each background's, from an acolyte's prayer book to a sage's letter from a dead colleague. A background's purse adds to the gold, 10 or 15 gp. Gear can be bought: seven packs, ammunition, tools, foci, rope, torches and rations. The Inventory page is beside the steps
4. **A second weapon.** With a light weapon in the main hand, a step offers a second light one for the off hand, which then leaves no hand for a shield, "Your off hand holds a Dagger." Up to three more weapons can be carried in the pack, a bow or javelins. Attacks lists the off hand's
5. **Rolled scores.** Ability method has a third way, Roll: 4d6, dropping the lowest, six times at once, each throw shown with its dropped die crossed out, then given out as the standard array is. A total rolled twice can be given twice. What is rolled stays
6. **A cleric's spells.** A cleric knows every 1st level cleric spell as it is made, and chooses which to prepare, as a wizard does from its spellbook, so the GM no longer gives the rest with a command. Its domain's Bless and Cure Wounds are prepared besides. Fifth counted a Life cleric's domain spells against its limit twice over, once by adding them to it, while the engine already left out what a class grants, so a cleric could prepare two more than it should

### The fourth look's list

* **"Needs Ability scores ›"** on what is worked out from a step not yet done, such as Armour and Initiative; "To choose ›" only on what the step gives itself
* **Not for sale is not listed.** A `choose` step's `where` leaves out a monster's weapons, the +1 longsword and shield, and the ogre's greatclub
* **Coins.** A budget's `show` writes Fifth's gold as a fifth edition player does: a club costs "1 sp", a torch "1 cp", and 110 gp less a club leaves "109 gp 9 sp"
* **Only a class's own skills.** A fighter is shown its eight skills, not eighteen with ten greyed out. Folding unavailable options away (suggestion 9 in docs/REVIEW_SHEET_LAYOUT.md) is left: what is still greyed out, a skill the background gives already, is worth seeing
* **"Health"** heads the hit points, death saves and hit dice, so "Hit points" is said once

### From the backlog

* **Saving** says more than one grey word: "Saved" has a tick, and beside it, "Leave at any time: it is kept." On the first screen, Unfinished says "Kept as you left them, every choice saved. Carry on takes you back to the furthest step you reached."
* **What a game is**: each game system can say, in its `system` block, and the games to make a character in are listed with it: "Fifth: A slice of a fifth edition game: four classes to 3rd level, four races, spells, monsters and a crypt."
* **Dex's page looks like Charming**: parchment on the slate of the first screen, in its book typeface, "Sign in to Charming", with "Sign in" on its button

### Still open

* A step choosing which gaming set, or which artisan's tools for a background, is not written: bone dice stand for them
* Starting equipment is bought with gold beside a kit, not the class's choices of the full rules ("a martial weapon and a shield, or two martial weapons")
* Ammunition is not counted off as it is shot
* Not played again on the page after these changes, beside the page's tests

## A fifth play

Played on 2026-11-06 by an experienced fifth edition player, judging usability, clarity, information and layout, after the changes in After the fourth look. The stack at commit bceebb6, with Fifth mounted as before, Chromium at 1440 by 900, and the finished sheet at 390 by 844. The character was Ilyra Thistledown, high elf rogue, criminal, with rolled scores (14, 14, 14, 7, 7, 6), Acrobatics, Insight, Sleight of Hand and Investigation, expertise in Stealth and Acrobatics, Undercommon, Minor Illusion, a shortsword and an off-hand dagger, a shortbow and a dagger carried, studded leather, a burglar's pack, arrows and a healer's kit. It took about six minutes, with 18 steps.

### Verdict

Making a 1st level character is quick and safe. Every step can be understood, every option that cannot be taken says why, and nothing chosen was lost at a human pace. Every new step worked: Languages, Roll scores, Off hand, More weapons and Gear. The maths on the sheet is right where it is shown: scores with the race added, saves, skills with expertise (+7), AC 15, 10 hit points, the spell save DC.

The sheet is not yet one to play from without a pencil. A player looks first for their level, their attacks and their passive Perception, and finds none of the three complete. Of the findings below, 1 to 9 are about what the finished character says, mostly Fifth's content; 10 to 22 are the page's.

**Suitable** for making a character to bring to a GM's table. **Not yet suitable** as the sheet the player plays from.

### What works

* The order a fifth edition player expects: class, race, background, scores, skills, then gear. Steps appear as they are needed ("Languages, New step" on choosing a high elf; "Off hand" on choosing a light weapon)
* Reasons in the game's words: "Rogues are not trained in medium armour", "You have Perception already", "Not light.", "Costs 39 gp, with 9 gp left"
* "Choose 1. You speak Common and Elvish already." Languages with Standard and Exotic, and search
* Rolling: each throw shown with its dropped die crossed out, then the totals sorted, "14, 14, 14, 7, 7, 6, from 4d6kh3, 6 times". A total rolled three times could be given three times, and a fourth showed "14 (swap)"
* Prices in coins, "1 sp", "2 gp", and the purse in the bar, "Gold 115 gp", with the background's 15 gp added
* Pointing at an option says what it changes: "Dagger, off hand — +5 to hit, 1d4+3 piercing", "Gold 105 gp → 103 gp"
* The kit arrives without asking: thieves' tools, crowbar, dark clothes and a belt pouch in the pack
* Review: "Nothing to put right. Unspent: Gold: 9 gp will carry over."

### What the finished character says

1. **The off hand adds Dexterity to damage.** "Dagger, off hand: +5 to hit, 1d4+3 piercing". Without the Two-Weapon Fighting style, the off hand's damage adds no ability modifier: 1d4 piercing. `attack_line` in Fifth's `sheet.charmrpg` is used for both hands
2. **No ranged attack.** The shortbow, carried in the pack, has no line under Attacks, only the two hands do. A rogue's bow is often its main attack: "+5 to hit, 1d6+3 piercing, 80/320"
3. **Proficient with every weapon.** A battleaxe in a rogue's hand shows +0 to hit (−2 Strength, +2 proficiency); a rogue is not proficient with it, so −2. Known, but it is on the sheet for a player to trust
4. **No level.** The sheet's heading is the name alone. Nowhere says "Level 1", or "High elf rogue 1, criminal". The library says only "Checked against Fifth 0.1.0", so the two Hale Brannocks cannot be told apart
5. **No passive Perception** (14 here). Every fifth edition sheet has it, and the GM asks for it
6. **Numbers left out of words.** Sneak Attack says "extra damage" but not 1d6; Hit dice left says "1", not "1d8"
7. **Features are only the class's.** Sneak Attack and Thieves' Cant are listed; a high elf's keen senses, fey ancestry and trance, and the criminal's contact, are not, though the race's and background's descriptions name them. "Features (short rest): None" and "Features (long rest): None" are shown for a character with none
8. **The cantrip is out of sight while making.** There is no Spells page until the character is finished, so Minor Illusion, chosen at Elf cantrip, is nowhere on the sheet beside the steps. Finished, the page heads it "Spellbook", a wizard's word, and shows "1st level slots 0 of 0"
9. **Fifth's content**:
   * Light is "Not a wizard's cantrip"; it is one in the full rules. A high elf has four wizard cantrips to choose from
   * The criminal's thieves' tools are the rogue's already, and the full rules give another tool in place of a duplicate. Expertise does not offer thieves' tools, which a rogue may take for one of the two
   * Rolled scores whose modifiers add up to 0, as here, cannot be rolled again. Many tables allow it; "Once rolled, it stays" may be right, but the GM is not asked
   * Inventory has no total weight or carrying capacity (Strength 6 carries 90 lb), no "lb", and leaves out what is worn and wielded. Thieves' tools are for sale to a rogue who has them

### Usability and clarity

10. **Two choices close together lose the second.** Giving Dexterity, Constitution and Wisdom 14 within about 50 milliseconds kept Dexterity alone; giving Strength 6 then Intelligence 7, 40 milliseconds apart, kept Strength alone. "6 still to give" then "5 still to give" was the only sign. Made a second apart, every choice stayed. The page queues a choice made while one is saving (`choose` in `creation.js`), so the loss is elsewhere; the cause is not found. A keyboard user going down the dropdowns could be that quick. It wants a test in `web-tests/` first
11. **"Race" buttons.** Abilities, In a fight, Attacks and Proficiencies each have a button that says only "Race", whose title is "Go to the step which fills this". It reads as a label, not a button. On Attacks it goes to Race, not Weapon, as the race changes Dexterity. "Change race ›", or the step which last wrote what the group shows, would say more
12. **"Needs Ability scores ›" everywhere.** After choosing Roll, every ability card, Armour, Initiative and Hit points carry the callout until scores are given, twelve in sight, and the card's callouts run past its edge: "Needs Ability sc". One line on the group would do
13. **"Nothing on the sheet changes."** says the strip right after choosing Roll, High elf or Undercommon, each of which changed a lot, because the pointer is still on what was chosen. Skills, which can take one off, says "If you take Investigation off:". A step with one choice could say what the choice gave
14. **Pointing at a class grows its card** to add a line, "Stealth, skill and a knife where it hurts. Put your best score in Dexterity.", which moves the cleric down the page under the pointer. It is the best line on the card, and could be there from the start
15. **Expertise lists all eighteen skills**, eleven greyed out, "You are not trained in Arcana." Skills shows only the class's. The same is true of the cleric's cantrips at Elf cantrip ("Not a wizard's cantrip") and of heavy weapons at Off hand ("Not light.")
16. **The Shield step is asked of a rogue** who is not trained with shields and has a dagger in the off hand. The figure still says "Shield: To choose ›"
17. **"Base Strength"** heads each score. "Base" is the author's word. A high elf's +2 is not beside Dexterity where the 14 is given, only on the sheet as 16
18. **"4 are chosen. Take one off first"** is under each of the seven skills not chosen, once the four are
19. **"Roll for roll scores"** is the hint under Next on Roll scores
20. **After Finish**, Ilyra is the fifth of nine in a list sorted by name, with nothing to mark her as new, under five unfinished drafts left from earlier plays
21. **The opened sheet**: the name twice, as the dialog's title and the sheet's; the dialog jumps from the top of the screen to the middle when a shorter page is chosen, so the tabs move from under the pointer; at 390 pixels the dialog's content is 342 pixels wide in 320, so it scrolls sideways, and the figure fills the first screen before any score
22. The bar's gold while pointing reads "Gold 76 gp 78 gp of 115 gp": the struck-out number and the new one side by side, which reads as three amounts

### Fixes, in order

1. Off-hand damage without the modifier, and an attack line for each weapon carried (1, 2)
2. Level, and race, class and background, under the name, on the sheet and in the library (4)
3. Passive Perception, Sneak Attack's dice and the hit die (5, 6)
4. Find and fix the lost choice, with a test (10)
5. The race's and background's features on Features, and empty lists left out (7)
6. The Spells page while making, for any character with a spell, and no slots or "Spellbook" for one with none (8)
7. One "Needs" line a group, and buttons that say what they do (11, 12)
8. `where` on Expertise, Elf cantrip and Off hand, and `when` on Shield (15, 16)
9. The phone width of the opened sheet (21)

### Fixed since the fifth play

What the finished character says, 1 to 9, in Fifth's content in `private/`, tested in `tests/fifth_creation.rs`, which makes Ilyra again:

1. **The off hand** adds no ability modifier to its damage, unless it is negative, on the sheet and in play: "Dagger, off hand: +5 to hit, 1d4 piercing, thrown 20/60 feet", and a Strength 8 handaxe "1d6−1"
2. **Every weapon carried** has its line under Attacks, with its range: "Shortbow: +5 to hit, 1d6+3 piercing, 80/320 feet"
3. **Weapon proficiency** is the class's and the race's: a fighter's simple and martial weapons, a rogue's simple weapons, rapiers, shortswords, longswords and hand crossbows, a wizard's five, a cleric's simple weapons, an elf's swords and bows, and a dwarf's axes and hammers. A rogue's battleaxe is "−1 to hit, 1d8−1 slashing". The classes' cards say which. A creature with no class, a monster or one of the crypt's characters, is proficient with every weapon, as before. A magic weapon says what it is a magic one of: the longsword +1 is a longsword
4. **The level** heads the sheet, "Level 1", over "High elf · Rogue 1 · Criminal", and a multiclassed character's levels in each. The library shows "Level 1 · High elf · Rogue 1 · Criminal" under the name. That needed something general: a sheet's `summary`, one line about its subject, which the library shows (see Sheets in docs/dsl/sheets.md, and API 1.49.0). Kinetic Campus's says "Jock · Track and Field"
5. **Passive Perception** is under Proficiencies and defences, with the Observant feat's 5
6. **Sneak Attack** is under Attacks, "+1d6 damage, once a turn", and the hit dice say "1d8"
7. **Features** has the race's traits, darkvision, keen senses, fey ancestry, trance and elf weapon training, a dwarf's and a halfling's likewise, and the background's feature, Criminal Contact and the others. Empty lists of short and long rest features are left out
8. **The Spells page** is beside the steps while the character is made, for any character with a spell, so a high elf's cantrip is in sight. A wizard's group is still "Spellbook"; anyone else's is "Spells", and a character with no spell slots has no slots shown
9. **Fifth's content**: Light is on the wizard's list as well as the cleric's, as a cantrip may now be on more than one. A tool the class and background both give is had once, and Other tools chooses another in its place, from artisan's tools, kits and gaming sets. Expertise offers thieves' tools beside the skills, and lists only what the character is trained in. Inventory has what is worn and held, each weight in pounds, and "Carrying 32 lb of 120 lb". Gear does not sell what the kit gives already. Rolled scores still stay as rolled, as the full rules have it; a GM who allows a second roll can edit them

The engine gained one thing besides `summary`: a list's `if` tells the checker what type its entry is, as an effect's `when` does, so `[for i in self.pack : i if is_a(i, entity_type.weapon)]` can read a weapon's attributes (see Entity types from `when` in DSL.md).

The page's findings, 10 to 22, tested in `web-tests/tests/creation.spec.js` and the engine's tests:

10. **The lost choice** was one made while the page drew what the choice before it gave. The page queued it, but only after it had sent the queue, so it waited for a next choice, which would send it late, or for none. A choice queued then is now sent as soon as the one before it is saved. The page test holds back the page's reading of the options to make the second choice at that moment
11. **The group's button** says where it goes, "Go to Weapon". It goes to a step still to do, or else to the one whose values the group reads as they are, the latest first: Attacks to Weapon, not to Race for its Dexterity, nor to Class for its proficiency
12. **"Needs Ability scores ›"** is said once a group, at the first value waiting, and the rest show "—", saying it on pointing at them. In a card or a badge it wraps, not past the card's edge
13. **The one choice made** of a step which needs one is not previewed, as choosing it again changes nothing; the strip says "Point at a choice to see what it changes."
14. **A list of six or fewer** shows each option's help from the start, with no "?", so the class's "Stealth, skill and a knife where it hurts" is there, and pointing at a card does not grow it
15. **Expertise, Elf cantrip, Cantrips, Spellbook and Off hand** list only what can be taken
16. **Shield** is not asked of a class not trained with shields, nor of one with a weapon in each hand, and the figure's Shield then says "—"
17. **The scores** are "Strength" and the others, as an assign option may now have its own `label` and `short`, and say what the race adds: "Armour class, finesse and ranged attacks, Stealth. High elf adds 2."
18. **A full step** says so once, above its options; those left are marked as unavailable, with no reason under each
19. **A roll not made** says "Not rolled yet" under Next
20. **After Finish**, the character just made is marked "New" in the library, outlined, and brought into sight
21. **The opened sheet** names the character once, in the dialog's heading; keeps its top where it is when a shorter page is chosen; and does not scroll sideways at 390 pixels, as a long value, such as an attack, wraps. On a phone the figure is smaller, so the scores are nearer
22. **A value pointed at** reads "76 gp → 78 gp"

Besides, the Spells page shows only for a character with a cantrip or a spell, where it showed for any with an ability, such as Sneak Attack.

The browser's module grew by about 1 KB for the engine's part, from 418,912 to 420,115 bytes gzipped built in Docker, 115 over its limit, so the limit is now 425 KB (see Module budget in docs/page/module.md).

## A human QA pass

On 2026-11-07, a person played the page through, making a Fifth character after the move to SRD 5.2.1, on the local stack. What they found, grouped and numbered for the fixes, wrong results first. Each says where the fix is likely to be: the page (`crates/charming-rpg-server/web/`), Fifth's content (`private/`), or the engine. None is fixed yet.

### Wrong results

1. **Gold on the sheet is wrong.** 108 + 50 gives 150, and it is not clear where the starting gold comes from. Content or page
2. **Background increases are missing from the bonuses.** A background's increases to the ability scores do not show among the modifiers they make. Content
3. **The proficiency bonus's derivation is wrong.** Content or engine
4. **Order matters in the generator.** Choices made in another order may give another character. Check every step reads only what comes before it, or is worked out again. Content
5. **A change does not cascade.** A new species keeps the old lineage. Any choice which depends on an earlier one should be cleared, or asked again, when that one changes. Engine or content
6. **A dwarf's lineage is wrong**, or modelled differently from the others. Content
7. **A lineage which can no longer be taken** should be hidden, or deselected automatically. Content or page
8. **The standard array and the background's weapon**: weapon allocation with a weapon the background already gives, and a weapon with two modes, such as a javelin, melee or thrown. Content
9. **Armour for a monk**: none is offered, without saying why. Check a monk's armour is a penalty, as the SRD says (losing Unarmoured Defense and Martial Arts), not forbidden. Content
10. **Removing a skill** shows every skill struck out, and then the ones kept added back. It should show only the one removed. Page

### Wrong results: what was found, and fixed

* **1, gold** (fixed): 108 + 50 = 150 was right, as the background's 50 gp is in place of both its kit and the 8 gp beside it, but nothing said so, and the 100 gp to start with was Fifth's own. A character now starts with its class's gold, SRD 5.2.1's choice B in Starting Equipment (a fighter 155 gp, a wizard 55), and the budget's help says where each part comes from. No class gives a kit for nothing any more, as only three of twelve did. Choice A, the class's kit, is still to do (see Making a character: what plays of Fifth showed in BACKLOG.md)
* **2, background increases** (fixed): an ability score was `max(...)` of its parts and what a magic item sets, so its explanation listed what it read and added nothing up. It is now a sum, "10 Base Intelligence, +2 Intelligence increase, +0 ...", with an item's set score as the last part, which adds only what lifts the score
* **3, the proficiency bonus** (fixed): it was `2 + floor((level - 1) / 4)`, explained as "2, + 0 Level 1". A character's is now read from SRD 5.2.1's table by level, a column of `levels.csv`, and explained as from its level. A monster keeps the formula, as its LEVEL stands for its challenge rating, to +9
* **4, order** (tested): the same character made with its choices forwards, backwards and interleaved finishes the same. Nothing order dependent was found on that path
* **5 to 7, a change cascading** (fixed): a choice an earlier change leaves impossible was kept and marked, "Drow cannot be chosen now", by Creation in docs/engine/characters.md's first rule, and a lineage whose step no longer applied, as for a dwarf, was kept out of sight. Now such a change says first what it would take off, "This takes off Drow (Lineage)", with Change anyway and Keep as it was, and changed, takes them off, so the step asks again (see Changing your mind in docs/engine/characters.md). The dwarf's lineage is right: SRD 5.2.1 gives a dwarf none. Tested in `fifth_creation.rs` and `web-tests/tests/creation.spec.js`
* **8, weapons and the kit** (fixed): a weapon the background's kit gives goes in a hand at no cost, and the kit no longer puts a second in the pack, as Bob's two quarterstaffs showed. A javelin's line on the sheet is a melee attack which says it can be thrown, "thrown 30/120 feet"
* **9, a monk's armour** (fixed): the step says "Monks are not trained with armour, so none is offered", and what wearing it untrained would cost, as SRD 5.2.1 says. Untrained armour is not offered, as Fifth does not play its penalties
* **10, a skill taken away** (fixed): the change strip lists only the chips which go, struck out, and those which come, "+Vaulting", not the whole list twice. Tested in `web-tests/tests/sheets.spec.js`
* **12, ids** (partly fixed): Explain names a definition by its name, "Martial Arts", not `martial_arts`, and a slot or container with no label by its name made readable, "Feats", "Main hand"; an entity's definition is "Kind"
* **29, typing a name** (fixed): it saved 350 ms after each letter, and a save coming back drew the name as it was when sent, losing or bringing back letters. It saves when typing pauses for 800 ms or the field is left, and the field keeps what is typed until the draft has it. Tested in `web-tests/tests/creation.spec.js`

### Explanations: what was found, and fixed

* **11, what contributes** (fixed): each line has its amount first, and what contributes is bold; a term adding 0 is greyed, "(adds nothing now)", as is a read of what is empty, "(empty now)", in the wizard and in play
* **13, one value replacing another** (fixed): a `max` or `min` says which it took, "120, the largest of: 0 Own darkvision (gives way), 60 Elf's Darkvision (gives way), 120 Drow's Darkvision (taken)"
* **14, "+2", and the bonus's own derivation** (fixed): amounts past the first are signed, "+2 Proficiency bonus", first on the line. A sum written in one of the game's functions, as Fifth's save DC is, is split through it, where it listed every value the function read. A value with its own explanation opens it beneath its line, as a tree
* **15, the Spells page** (fixed): each ability's source was written beside it, as no other value is; now its description and "From ..." open from its name, as an explanation does

### Explanations (the derivation popup)

11. **Make what contributes stand out**, and grey out what could contribute but does not now
12. **Ids show through** where a name should be, e.g. `martial_arts`. Content or engine
13. **Show a value which overrides another completely**, e.g. an elf's darkvision 60 replaced by a drow's 120
14. **A bonus is "+2", not "2"**, e.g. the proficiency bonus in the save DC, with the number at the start of the line, and the bonus's own derivation reachable from it, as a popup within the popup or a tree which opens
15. **The Spells page** shows a derivation beside each spell, unlike every other derivation on the sheet

### Clarity: what was found, and fixed

* **16, the change block** (fixed): while it has something to say, it has a heavy edge in the colour for information, and glows briefly as it appears, unless motion is reduced
* **17, method and scores** (fixed): Ability method says it chooses how the six scores come, and that Ability scores gives them out; Ability scores says to give each ability one value from the list beside it, each once
* **18, Choose for me** (fixed): an `assign` step may `suggest` values, and the page gives them on one press. Fifth's are SRD 5.2.1's Standard Array by Class, for the standard array and for point buy, which it costs exactly, and rolled scores in the same order
* **19, a card sort**: not done. Dragging a score to an ability is a new kind of control for the page, and Choose for me answers much of what it was for
* **20, Next and the next step** (fixed): the first step not reached opens in the list, marked "→", whenever Next would
* **21, "Nothing on the sheet changes"** (fixed): abilities are compared as chips are, "+Light", and where the page in view does not change, the sheet's other pages are checked, "Nothing on this page changes. It changes the Spells page." Only with the module, as the server's preview is of one page
* **22, no spells** (fixed): a sheet's `abilities` may say what an empty list means; Fifth's say how cantrips and spells are got
* **23** is 9, fixed
* **24, unspent gold** (fixed): Review says "Gold left: 46 gp 6 sp 5 cp. The character keeps it."
* **25, gold on the gear step** (fixed): a step says which budgets it spends, and shows what is left of them, large, with the step
* **26, each extra page's source**: not done. Which pages and what source were meant needs asking: a page shown for a caster, such as Spells, could say why it is there
* **27, the game systems** (fixed): each is a card, its name, what it is, and a button, "Make a Fifth character"
* **28, Goliath's block of text** (fixed): "Your species gives" lists the species' and lineage's traits by name, as chips, where it had the species' whole text

### Clarity

16. **The change block is easy to miss.** Draw attention to what a choice changes while making the character
17. **Ability method and ability scores** need words to say how they differ, or to be one step. How to place the standard array, once chosen, is not obvious
18. **"Choose for me"** in Ability scores, placing the scores well for the class
19. **A card sort for the scores**: drag a score to its ability
20. **Next and the next step** should become available together
21. **"Nothing on the sheet changes"** is said on adding a cantrip, but the Spells page changes
22. **No spells**: where a list says "None", say how to get some
23. **A monk with no armour** to choose should say why (see 9)
24. **"Unspent gold will carry over"** needs better words
25. **Gold** should be more prominent on the gear step
26. **Each extra page's heading** should name its source as a subheading
27. **The game systems** offered need a better presentation
28. **Picking Goliath** adds a huge block of text

### Layout: what was found, and fixed

* **29, typing a name** (fixed before, see Wrong results)
* **30, legends overrunning their pictures** (fixed): the armour's shield and the proficiency's hexagon, in In a fight. Each shape was stretched to its badge, so a squashed shield's top edge ran through its number. A shape now keeps its proportions, and its number is centred in it, a little smaller. What the pass saw was while making a character: pointing at a choice draws "10 → 16" in a line, which ran out of the shield and the hexagon. In a shape the old value is now small above the new one, and a value still to choose wraps small. Tested in `web-tests/tests/sheets.spec.js`
* **New world for everyone** (fixed, found after the pass): any player was offered New world. A server now names its GMs, `--oidc-gms`, who may make worlds, and refuses anyone else; the page offers New world only to them (see Operators and GMs in docs/server/signing-in.md)
* **31, saves and bonuses** (fixed): Fifth's saving throws are a box of their own, "Saving throws", apart from each ability's modifier and skills, as a paper sheet has them. Each is a derived value of its own, `STR_SAVE` to `CHA_SAVE`, "Strength saving throw": the modifier, the proficiency bonus if proficient, and worn magic, so a status can give a bonus to one save, and its explanation adds up its parts
* **32, the class boxes** (fixed): cards side by side are as tall as each other, not ragged. Each card's "?" is still beside it
* **33, background tags** (fixed): a skill shows no tag of where its training came from; its explanation says it is trained
* **34, pills and plain text** (fixed): values, Passive Perception, darkvision and resistances, are in "Senses and defences", and lists, languages, tools, armour and weapons, are pills in "Proficiencies". Saves, now a box of their own, are no longer pills here too
* **35, background increases** (fixed): an `assign` option may have `when`; only the three abilities a background raises are listed
* **36, the background's kit** (fixed): its step is beside the background's, after the increases, where it was after the spells
* **37, pages and scrolling** (fixed): a long list is one list which scrolls, all its options at once
* **Bob twice** (fixed, found after the pass): an unfinished edit of a library character was listed among the unfinished as "Editing Bob", beside Bob, so he seemed to be there twice. It shows on his card now, "An edit is unfinished, at Review", with Carry on editing and Throw the edit away in place of Edit. The drafts list gives `edits`, the character's id. Tested in `web-tests/tests/edits.spec.js`
* **38, several of one** (fixed): a `choose` step may `repeat`, and the page shows a count with − and +; Fifth's gear, to ten, and its spare weapons are bought so, as arrows, potions and javelins

### Layout and consistency

29. **Typing a name saves on every letter**, which is slow and makes the page behave oddly. Save once typing pauses, or on leaving the field
30. **Some legends overrun their background pictures**
31. **Ability bonuses and saving throws** should be apart, not in one block
32. **The class's description** needs its formatting checked
33. **Background source tags** on the ability blocks belong in the derivation popup, not on the block
34. **Proficiencies** show some items in a pill and some as plain text, with no reason
35. **Background increases** which cannot be taken should be greyed out or left out
36. **The background's kit** should be either with the background's increases or with the gear
37. **Choosing a weapon** mixes pages and scrolling; keep to scrolling
38. **Ammunition and consumables** should be bought several at a time

## A sixth play: a newcomer

Played on 2026-11-22 by a play-tester taking the part of someone who has never played a role-playing game, and has never used Charming: a friend said "make a character before Saturday". The stack at commit 364a93bb, behind Envoy, with Fifth mounted; headless Chromium at 1920 by 1080, and at 1366 by 768 for one look at each main step; signed in as `player@example.org`. The character was Pip, high elf wizard, sage, with rolled scores placed by Choose for me (Intelligence 17), Insight and Investigation, Fire Bolt, Mage Hand and Light, and Ray of Frost, Minor Illusion and Mage Armor from Magic Initiate. 27 steps, about 70 clicks, 12 minutes; a newcomer reading every card would take, the play-tester judged, 45 to 60. 17 of 26 decisions were guesses, made by the sound of a name. The log and 70 pictures are kept outside the repository, and are not published.

### Verdict

The newcomer would arrive with a character: finished, legal under SRD 5.2.1 (spell attack +5, save DC 13, 7 hit points, two 1st level slots), and found again on the first screen, marked New. Nothing was lost; leaving and coming back, and going back to change a choice, cost nothing.

They would not understand him. They could say he is clever, has 7 hit points and what is in his bag, but not how he fights: the sheet's Attacks lists his staffs and daggers, not Fire Bolt, so they would say "with a dagger". Three times they would have asked their friend: which game is fifth edition, which class, and which spells. The cantrips and the spellbook are where most would give up.

Charming makes a character safely; it does not yet teach a newcomer what they made. The earlier plays, by fifth edition players, could not see most of what follows.

### What works

* Ability scores: a plain line for each ability, "Intelligence: A wizard's spells, Arcana, Investigation. Your background adds 2.", and Choose for me
* The dice drawn as rolled, and the roll kept however often the method is changed
* "Point at a choice to see what it changes", and new steps marked "New step"
* Mistakes prevented and explained: "2 is the most", "You have Insight already", "Wizards are not trained with armour"
* Alignment's everyday examples, and Skills' plain lines
* "Leave at any time: it is kept"; Carry on returns to the very step; changing a language near the end kept every step after it
* Review's "Nothing to put right", and the new character marked New on the first screen
* The finished sheet's Character tab on one screen, at both sizes, with hit points "7 of 7" and a bar

### The four questions, from the finished sheet

| Question | Answered? | Time |
|---|---|---|
| What am I good at? | Mostly: Intelligence +3, Arcana, History and Investigation +5, trained. "Arcana" is never explained | 30 s |
| How do I hit things? | **No.** Fire Bolt, +5 to hit, 1d10 fire, 120 feet, is not under Attacks; "+5 Attack" is on the Spells tab, apart from any spell | 2 min, then wrong |
| How hurt can I get? | Yes: Hit points 7 of 7, with a bar | 5 s |
| What's in my bag? | Mostly: Inventory lists it, but not what is in the scholar's pack, nor the gold | 10 s |

### Findings, worst first

1. **The sheet cannot say how a caster fights.** Attacks has a line for each weapon carried, but none for a cantrip which attacks. Fire Bolt's hit and damage are in two places on the Spells tab, the bonus in Casting and the damage in the spell's text
2. **The early cards are written for people who already play.** Class cards lead with "Hit die d10. Strength and Constitution saves. All armour, shields and weapons."; Species, Origin feat, Cantrips and Spellbook are the SRD's paragraphs, run together and cut off; Background's headings, "Ability Scores: ... Feat: ... Skill Proficiencies: ...", run into one another, and say `(see "Feats")`, a book the player does not have. A class's plain line, "A master of weapons and armour", hides behind a 20px "?" and after the jargon, as a list of more than six keeps its help folded; a species has none. Nothing is marked as good for a first game, and nothing says Wizard is fragile and has much to manage
3. **The preview names a finished step as missing.** Pointing at an Ability method fills half the screen with about 40 entries, "Strength: Needs Background increases", while Background increases is ticked done; the sheet below says the same, and Roll scores keeps it. A newcomer thinks they broke the step. It should name Ability scores, and a preview of 40 lines is not a glance
4. **Questions without advice, where the page knows the answer.** Which ability your spells are cast with is asked twice, for the elf and for Magic Initiate, with no word that a wizard's is Intelligence; Ability method recommends nothing, Point buy cites a table it does not show, and Roll tells the player to record dice themselves; Prepared spells does not say what preparing is, nor that Mage Armor is worth it for a wizard with no armour; Weapon does not say that with Strength 7 the dagger (+2 to hit) beats the staff (+0). The Class's "?", "next in Constitution or Dexterity", disagrees with Choose for me, which puts Wisdom second, by SRD 5.2.1's Standard Array by Class
5. **The journey grows and repeats.** 14 steps become 27; the step list then scrolls, with Review out of sight, and nothing says "step 9 of 27". Cantrips then Magic Initiate cantrips, Spellbook then Prepared spells then Magic Initiate spell, read as the page asking twice, as nothing says the second of each is the background's feat. Two weapon shops, and an Armour step of twelve armours a wizard cannot take. Keen senses comes after Skills, so Insight was spent already. Background increases comes before there are any scores to raise
6. **At 1366 by 768, Ability scores shows two of its six abilities**, with the step, the step list and the page each scrolling on their own
7. **The finished sheet loses Explain.** While making, each number has "Why is ...?"; the library's sheet has none (left out on purpose in the fourth look), at the moment a newcomer reads it alone
8. **Charming's words at the end.** "Pip is in your library ... bring them to a world from its list of seats", and "Checked against Fifth 0.1.0" on the card. "Add a level" on Review and "Gain a level" on the card invite a newcomer to level up before the first game
9. **Gold jumps.** From Class on, the bar counts the class's 55 gp as if gold had been taken in place of the kit; taking the Wizard's kit, eighteen steps later, drops it from 63 to 13. "Gold 55 gp → 63 gp of 55 gp" reads as 63 out of 55
10. **Gear.** A second click on a chosen item buys another, where every other step's second click takes it off; the count sits outside its card (already in BACKLOG). Gear's own example, potions, costs 50 gp, more than the 13 gp left. Nothing shows what the kits put in the pack already
11. **Inventory.** The scholar's pack is one line, its contents unsaid; the robe is carried, not worn; "Robe, Robe" and "Dagger, Dagger" where Attacks says "Dagger ×2"; no gold; empty "The party's treasure" and "Carried by the party's animals" for a character in no party
12. **"Strength +0 → +2"** in the strip for the Fighter is the Strength saving throw, named as the ability; the newcomer believed the class made them stronger
13. **Content slips.** The Sage's card says "Parchment (8 sheets)", as SRD 5.2.1 does; the inventory has 10. Two quarterstaffs and two robes, one of each from each kit, with an attack line for each staff. "Mastery: Slow" on weapons offered to a wizard, who has no Weapon Mastery. "50 GP", "GP" and "gp". The Potion of Healing's table flattened into a sentence
14. **Smaller.** The Wizard's "?" stays open over the Monk's card once Wizard is chosen; after the third cantrip, the list scrolls so no chosen card's name is in sight; "Background increases 0 of 3" stays in the bar to the end; the sheet's Features says "Race, class and background" where the steps say Species; the roll button reads "Roll (4d6kh3)"; the Spells tab says "Prepared 4" over five marked prepared, and lists Mage Armor twice; "No characters yet" sits under an unfinished character; Fifth's card on Which game? never says fifth edition, and has "CC-BY-4.0" in its one sentence; the game cards' buttons sit at different heights; the sign-in card has two typefaces

### Compared with the earlier plays

Still fixed: class first; the class's kit (then still to do); Choose for me; what a species gives, on pointing; Next drawn as an outline when it cannot be pressed, and "None chosen. Next goes on without."; saving said in words; Open showing the sheet, with level, species, class and background; New on the character just made; Health and passive Perception on the sheet; "It changes the Spells page"; only the background's three abilities offered to raise; untrained armour explained, and no Shield step for a wizard.

Still the case: help folded behind "?" on a list of more than six (the fifth play's 14 fixed six or fewer); "Needs ..." said once a group (the fifth play's 12), but now naming the wrong step; four ways to say empty; "Checked against Fifth 0.1.0" and "list of seats"; the library's sheet explaining nothing; the Gear count outside its card; two kits each giving a staff and a robe.

### Fixed since the sixth play

The cheapest of the findings, tested in `crates/charming-rpg-engine/tests/draft_sheets.rs` and `web-tests/tests/creation.spec.js`:

* **3, the wrong step named**: a background's increases offer only its three abilities, but the step was counted as writing all six, and the three it never offers as waiting to be given, so Strength, Dexterity and Charisma said "Needs Background increases" for ever. An `assign` step now writes only the options it offers, so they say "Needs Ability scores" (see Creation in docs/engine/characters.md). The preview of an Ability method is still long
* **2, plain words first**: each class's card opens with what it is like, "A master of weapons and armour, and a good first class.", "A scholar of magic: powerful spells, but few hit points and many choices.", before the hit die and saves; its "?" holds where to put the scores. Those are Fifth's words, as SRD 5.2.1 gives a class's core traits as a table
* **4, advice where the page knows**: which ability spells are cast with, for a species or Magic Initiate, says "A Wizard casts with Intelligence: choose it to use the same." The class's advice on scores now agrees with Choose for me, its SRD 5.2.1 Standard Array by Class: a wizard's next is Wisdom. Each ability method keeps the SRD's text, word for word, as Fifth's Rules for the work ask of its prose (PLAN.md), with Fifth's own help beside it, shown on the card as the list is short: the standard array is the quickest, and a good choice for a first character; point buy's costs are shown as you buy; the page rolls the dice for you. Roll scores says what 4d6 is. Prepared spells says what preparing is, and that Magic Initiate's spell is besides the four. Cantrips says that those which attack are how a caster fights
* **5, the journey**: Keen senses comes before Skills, and says it is the elf's; Magic Initiate's cantrips and spell say they are the background's feat's
* **1, how a caster fights**: a cantrip which deals damage is under Attacks, beside the weapons, as a paper sheet's "Weapons & Damage Cantrips" are: "Fire Bolt: +5 to hit, 1d10 fire, 120 feet", "Sacred Flame: Dex save DC 12, 1d8 radiant, 60 feet", with its dice growing by level, Eldritch Blast's beams, and what Potent Spellcasting or Agonizing Blast add. To read the same numbers as the rules, each spell's attack or save, range, dice and damage type are now on the spell, where they were in the patterns' tables and the actions' effects (see `spell_patterns.charmrpg`). Levelled spells stay on the Spells tab, as they spend a slot, and Attacks ends with a line which opens it, "5 prepared, 2 slots: cast from Spells", by a row's new `opens` (see Sheets in docs/dsl/sheets.md); every spell is still offered in play, as an action, whenever it can be cast
* **10**: Gear's example is arrows or torches, not potions no one can afford at 1st level
* **13, 14**: "50 gp", not "50 GP"; the sheet's Features says "Species, class and background"; "No finished characters yet" under an unfinished one; and a budget which must be spent, all spent, leaves the bar once its step is past, so "Background increases 0 of 3" does not stay to the end

Still to do, in BACKLOG.md (Making a character: what plays of Fifth showed): a levelled spell's numbers on the Spells tab; a mark for what suits a first game, and plain lines for species and spells (2); the long preview (3); the length of the journey and the laptop's view (5, 6); Explain on the library's sheet (7); Charming's words at the end (8); gold before the kit (9); Gear's second click (10); Inventory (11); the save in the strip (12); and the rest of 13 and 14.

## A seventh play: a newcomer makes a cleric

Played on 2026-11-22 by a play-tester taking the part of someone who has never played a role-playing game, and has never used Charming: a friend said "make a character, be a healer, a cleric I think". The stack at commit e211eb1d, behind Envoy, with Fifth mounted; headless Chromium at 1920 by 1080, and at 1366 by 768 for one look at each main step; signed in as `player@example.org`. The character was Bramble, wood elf cleric, acolyte, Thaumaturge, with the standard array placed by Choose for me (Wisdom 17), Sacred Flame, Spare the Dying, Guidance and Light, Bless, Cure Wounds, Healing Word and Guiding Bolt prepared, and Resistance, Thaumaturgy and Shield of Faith from Magic Initiate. 27 steps, 20 minutes; a newcomer reading every card would take, the play-tester judged, 35 to 45. About 11 of 27 decisions were guesses, against 17 of 26 in the sixth play. The log and 82 pictures are kept outside the repository, and are not published.

It checked what was changed after the sixth play: the class's plain line and advice, the hint which ability spells are cast with, the ability methods' help, a damaging cantrip under Attacks, and the Spells line opening the Spells page.

### Verdict

The newcomer would arrive with a cleric: finished, and legal under SRD 5.2.1 (spell save DC 13, attack +5, 9 hit points, Armour 14, two 1st level slots, Sacred Flame's Dexterity save for 1d8 radiant at 60 feet). No rule was broken.

The front half now speaks to a newcomer: Class ("A priest who heals" found in about ten seconds), which ability spells are cast with, Ability method and Alignment. The back half, where a cleric's spells are, still speaks to someone who plays already, and the sheet could not say plainly how many spells they could cast in a day. Three times they would have asked their friend: which game is fifth edition, Protector or Thaumaturge, and what preparing and a spell slot are.

### What works

* The class's plain line first: no question to the friend at Class, where the sixth play had one; its advice reaches Ability scores and Choose for me
* "A Cleric casts with Wisdom: choose it to use the same", for the elf and for Magic Initiate: Wisdom chosen both times without a guess
* Standard array's "The quickest, and a good choice for a first character"; "50 gp"; Keen senses before Skills; Skills with no spent budget in the bar
* Sacred Flame under Attacks, after the Mace, while making and finished: "Dex save DC 13, 1d8 radiant, 60 feet"
* The Spells line opens the Spells page every time, while making and finished
* Mistakes prevented and explained: heavy armour "Clerics are not trained in heavy armour", "Costs 400 gp, with 15 gp left"; Gear's search

### Findings, worst first

1. **Spell slots and preparing are never explained, and the counts disagree.** The Class card says "two spell slots"; Prepared spells says "prepare 4", not what preparing gets you. While making, the Attacks line said "4 prepared" before any was chosen, as the draft readied the first four of the class's spells by the order they were learnt, while the step said "0 chosen"; then "5 prepared", counting Magic Initiate's spell, while the Casting box said "Prepared 4", the class's number. Slots showed only on the finished sheet. Shield of Faith is listed twice, Magic Initiate's always prepared and the class's own, which is right by the rules (each has rules of its own) but reads as a mistake
2. **The kit's weapon, armour and shield are not worn unless chosen again.** The Shield step says "Choose one, or none", and Next goes on without; the play-tester went past it once and stayed at Armour 12, noticing only from the figure. The mace and chain shirt are the same
3. **Species, spell and Origin feat cards are the SRD's paragraphs**, run together and cut off; nothing marks a spell as healing, harming or helping
4. **The best help is behind a 20px "?"**: Cantrips' "small spells you can cast as often as you like", and the class's "best score in Wisdom"; the plain line on a class card is in the same type as the jargon after it
5. **The preview goes blind or stale**: with the sheet left on its Spells page, it says "Nothing on this page changes" for Background and Divine order; a "Gold 15 → 5 gp" stayed after the pointer left
6. **The journey grows from 14 steps to 27**, and the list scrolls; "Step 20 of 27" is there, but has no size, so only a screen reader has it
7. **"Why is Sacred Flame…?" speaks the program's words**: "Sacred Flame's Kind", "SPELL LEVEL", "Choices (empty now)", and "Spell attack" for a save; it never shows 8 + 2 + 3 = 13
8. **Healing is not worked out**: Cure Wounds says "2d8 plus your spellcasting ability modifier" on a sheet which knows it is +3
9. **Smaller.** Magic Initiate spell does not mark what is prepared already; "Add a level" alone in Review; the finished sheet's Features says "None" for a cleric; Casting and Attacks say "Go to Background increases" while it is done; panels scrolling inside a scrolling page, worse at 1366 wide; "Wisdom +0 → +2" in the strip is the save; All and Standard languages show the same list; "Mastery" on every weapon for a class with none; a Mace attack both added and taken away in one strip; "GP" and "gp", "Armor" and "Armour"; Which game?'s cards appear after 3 to 5 seconds with no sign of loading; Sacred Flame's "60 feet" wraps on the finished sheet

### Compared with the sixth play

Better: Class found without help; both hints which ability spells are cast with; the ability methods' words; Keen senses before Skills; the spent budget gone from Skills; a damaging cantrip under Attacks, which Pip's Fire Bolt was not; the Spells line; guesses down from 17 of 26 to 11 of 27.

Still the case: nothing says fifth edition; the SRD's paragraphs on cards; help behind "?"; the save named as its ability in the strip; the step list growing and scrolling; "Add a level" on Review; "Checked against Fifth 0.1.0"; Magic Initiate spell not marking what is had.

Worse or new: the counts of prepared spells and slots disagreeing in three places, from the Spells line added after the sixth play; and the kit's shield, which the sixth play's wizard did not have.

### Fixed since the seventh play

Tested in `crates/charming-rpg-engine/tests/learning.rs`, `offering.rs`, `fifth_creation.rs` and `web-tests/tests/sheets.spec.js`:

* **1, the counts of prepared spells**: the draft no longer guesses what a step with `ready` will choose. Until it has chosen its `min`, nothing more of its kind is readied by the order learnt, so a cleric has no spell prepared before the player prepares one (see Abilities chosen as a character is made in docs/engine/characters.md). The Spells line counts as the Casting box does, the class's number apart from those always prepared, with the slots the character will have while it is made: "0 of 4 prepared, 2 slots" before Prepared spells, "4 of 4 prepared, 1 always prepared, 2 slots" with Magic Initiate's. A spell had twice, as Shield of Faith from Magic Initiate and from the class, is right by SRD 5.2.1, each with rules of its own, so it is listed twice, each saying where it came from beside its name (see Sheets in PAGE.md). What preparing and a slot are is not yet said
* **2, the kit worn**: a `choose` step may have a `default`, what it has chosen until the player chooses, worked out again as the draft changes and never stored (see Choice processes in docs/dsl/choice-processes.md). Fifth's Weapon, Armour and Shield start with the class's kit's first weapon, its armour and its shield, so Next no longer leaves them in the pack; choosing none is kept. The Drowned Temple's Brannoc, whose +1 longsword the GM gives, chooses no weapon, as he was written
* **9, four of the smaller ones** (`tests/fifth_creation.rs`, `fifth_play.rs` and `web-tests/tests/creation-sheet-words.spec.js`): the finished sheet's Features said "None" for a cleric as its table gave no feature at level 1, though Spellcasting is one in SRD 5.2.1 (Cleric Features); Fifth now has `cleric_spellcasting`, in the SRD's words, and a 1st-level cleric lists Spellcasting beside its Divine Order and so does a wizard, `wizard_spellcasting`, beside Ritual Adept, the last class which lacked it. A group's "Go to ..." button on the sheet goes only to a step still to do, and is gone once none is, so Casting no longer offers "Go to Background increases". "Armor" and "Armour": SRD names and sentences stay as the SRD has them ("Armor Class", "Leather Armor" in a kit's list, "training with Heavy armor"), but Fifth's own words are British, so an item card's type line, "Armour, Rare" and "Armour (Shield)", is changed from "Armor". A number in a sheet's value keeps the word after it on its line, so a distance, time or sum keeps its unit ("60 feet" does not wrap, in Attacks or a list's cells)

Still to do, in BACKLOG.md (What a second newcomer missed): saying what preparing and a slot are; a spell's card saying what it is for; help unfolded where it is the point; the preview on another page; "Step 20 of 27" for everyone; Explain in the game's words; healing worked out; and the smaller ones.
