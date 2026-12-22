# A character sheet in groups

This is a design for Fifth's character sheet on a 1920 by 1080 screen. It has five pages, drawn beside this file, one for each tab: `fifth-sheet-character.svg`, `-spells`, `-inventory`, `-features` and `-notes`. The Python scripts in `src/` draw them (`python3 character.py > ../fifth-sheet-character.svg`), and the header, figure and key that the pages share are in `common.py`. Every value has a tooltip, which a browser shows when the SVG is inline in a page or in an `<object>`, but not in an `<img>`.

The design answers finding 5 of [the review of making a character](../REVIEW_FIFTH_CREATION.md): the sheet was one list of about 47 rows, with modifiers far below their scores, and no species, background or skills.

Charming's language now has what it needs: a `sheet` of pages, groups and components, with themes (see [Sheets](https://github.com/charming-rpg/charming-rpg/blob/trunk/docs/dsl/sheets.md) in Charming's repository). Fifth's sheet, in [`systems/fifth/`](../../systems/fifth/), follows this design. What the language was first thought to need is at the end.

## The Character page

The first of several pages, with the groups below, each in a box with cut corners and a heading between two gems:

| Group | What is in it | How it is drawn |
|---|---|---|
| Header | Name, the pages of the sheet, race, background, class, world, proficiency, inspiration, level and experience | Fields on a rule, as on paper. Pages as tabs under the name. Proficiency in a hexagon. Level in a medallion, with experience as a dial round it, and the numbers, 120 / 300, under the level |
| Equipped | Each slot worn or wielded, what is carried, and attunement | A figure, with a callout to each slot and a dot where it sits on the body. What is worn is drawn on it, a jerkin and belt for leather. A weapon is named in its callout, not drawn, as there are no pictures of weapons yet. Names wrap to two lines in a callout, then end in "…", with the whole in the tooltip. Carrying as a bar, attunement as three diamonds |
| Abilities, saves and skills | Each ability with its own save and skills | A card each: the score in a pill under the name, the modifier large beside it. No "score" label: the tooltip says which is which. The save first, then the skills which use that ability |
| In a fight | Armour class, initiative, speed, hit points, hit dice, death saves, this turn | Armour class in a shield, with only the number: what is worn is in the tooltip, as "Leather & Shield" or a long magic name would not fit. Each badge's name is inside it, as in Spellcasting. Hit points as a bar. Actions as gems, filled while unspent. Movement as a bar |
| Spellcasting | Spellcasting ability, save DC, attack, slots, cantrips and spells prepared | Slots as gems to spend. A level not yet reached says when it comes |
| Proficiencies, senses and defences; attacks and equipment; features and traits | Sets as chips, weapons and armour (any, as Fifth does not limit them), conditions, senses and defences as rows, attacks as a table, what each equipped thing gives, the purse | Chips are coloured by where they came from: race, background, class, or chosen |

## The Spells page

| Group | What is in it | How it is drawn |
|---|---|---|
| Casting | Ability, save DC and attack; slots; how many are prepared, of how many; Arcane Recovery; the spellbook; schools; the focus | As on the Character page, with each limit as gems to spend |
| Spellbook | Every spell known, by level: cantrips, then each level of slot, then the next level, dimmed, with when it comes | A table: prepared or not, the name with how it is cast (reaction, ritual, concentration), the school, what it does (Fifth's own description), the roll, and Cast or Prepare. Search, and filters for prepared, can cast now and rituals |
| Chosen | The spell picked in the list, in full | The school's mark, the name large, its description, a card for each die it rolls, what it costs, Wren's notes on it, and Cast |

* **Each school has a colour and a two-letter mark**, Ev for evocation, so colour is never alone
* **Prepared, in the spellbook and always ready** are three marks: a filled diamond, an empty one, and a gold one for cantrips
* **Cast is beside each spell that can be cast**, and Prepare, greyed, beside one which cannot yet be, saying why: "Prepared 4 of 4, so unprepare one first"
* **What Fifth does not say is left out**: Fifth's spells have a level, a school, a class and a description, and no casting time, range or components. Tags such as "Ritual" come from the description, and would want attributes of their own
* **At a higher level** is asked as the spell is cast, as Fifth's spells ask "Which slot?", so the page shows no line of its own for it

## The Inventory page

| Group | What is in it | How it is drawn |
|---|---|---|
| Equipped | The figure, as on the Character page; attunement; weight carried; the purse | Attunement as three places, empty ones dashed, saying what needs it. Weight as a bar, worn and pack apart |
| Carried | What is worn and wielded, what is in the pack, and what lies where Wren stands | A table: a small drawing of each kind of thing, with a gold spark for magic; how many; weight; value; Fifth's description; and the one thing to do with it: Put away, Wear, Drink, Wield, Take |
| Chosen | The thing picked, in full | Its charges as gems, what it gives (the wand's Magic Missile), weight, value, where it is, and its story from the Timeline: where it was found |

* **The things are Fifth's own**: the wand, the cloak, the potion, the longsword +1 and the boots are Fifth's magic items, with its words. Fifth has no rations or rope, so the pack has none
* **Attunement follows Fifth's rule**: an hour, for something worn in the cloak, boots or focus slot, at most three
* **"Here" lists what lies in the same place**, from the location tree, so taking a thing needs no trip to the map

## The Features page

| Group | What is in it | How it is drawn |
|---|---|---|
| Race | High elf: Fifth's words for it, what it adds, and each trait | A band in the race's colour. Boxes for what it changes, and a card for each trait |
| Class and background | Wizard 1: hit die, saves, casting; Arcane Recovery and Spellcasting. Sage: its skills and Researcher | Bands in the class's and the background's colours. Uses as gems |
| At level 2 | What the next level brings, from Fifth's level table and its Gain a wizard level command | Experience as a bar; each gain as a row; the School of Evocation's features dimmed until then; level 3 after it |

* **Each card says how Fifth uses it**, as well as what it says: Fey ancestry is checked by Sleep; Trance and Researcher are words for the GM. A player learns which rules the engine keeps and which the GM does
* **The next level is a preview of a GM command.** Fifth gives levels by command, so the page can work out what one would do, as creation previews a choice (Creation in docs/engine/characters.md)

## The Notes page

| Group | What is in it | How it is drawn |
|---|---|---|
| Wren | The description everyone sees; who is at the table | The description in italic, with who sees it. Each seat, who plays it, and the GM |
| Backstory | Who Wren was before adventuring, as the player wrote it making Wren, and goes on writing it | As notes are, with who sees it: the player and the GM |
| Notes | The player's own notes | Lined, under headings, with who sees them: the player and the GM |
| Journal | What Wren did and saw, from the Timeline, by chapter | A line of entries, each with its round, and a school's mark for spells. Open the Timeline, or copy it as text for Discord |

* **Every box says who can see it**, with an eye: everyone, you and the GM, or what Wren saw (Visibility in docs/engine/visibility.md)
* **Talk stays where the players meet.** The page has no chat; it says so

## Making a character

`fifth-creation-wizard.svg` draws the wizard of Creation in docs/engine/characters.md with this sheet beside it, as Sheets in docs/dsl/sheets.md proposes: the Ability scores step, three of six given, with 15 pointed at for Intelligence.

* **The sheet is play's own Character page**, with a group only a draft shows, Chosen so far: race, background, the skills had, and the two still to choose. Play's rows of no use while making, such as death saves and This turn, are left out
* **The group the step fills is outlined**, "Filled by Ability scores"; pressing a group opens its step
* **The preview is in blue, by value**: Intelligence's "—" becomes +2, and Arcana and History +4. The step says the same in words beside the option, for a phone
* **What finishing adds is shown before it**: a dashed chip, "to 16", beside Dexterity and Intelligence, and "+2, to 16" on the step's own row, so Review is not a surprise
* **What is not chosen yet says so**: "To choose" on Wisdom and Charisma, a link to the step, where today the draft fails
* **Later steps' places are drawn empty**: the slots for weapon, armour and shield name their steps, and the purse reads the gold budget, 100 gp, not 0
* **Next, when it cannot be pressed, looks it**: dashed, with why beside it. Saving is said plainly at the top: Saved, and that leaving is safe

## Decisions

* **Skills sit under their ability.** A player looking at Wisdom sees Insight and Perception there. A list of 18 skills, apart from the scores, is what the review found hard to read
* **The modifier is large, the score small.** The modifier is the number used in play. The review found scores shown as "+15", which reads as a modifier
* **Trained is a filled diamond, not only colour.** The bonus is also in the accent colour, but the shape is enough without it
* **Where a thing came from is shown.** Perception from the elf, Arcana from the sage. The review found the sheet left out race, background and skills chosen
* **The key is at the foot of every page**: the marks for that page, the dotted underline, and the colours for where things came from, so the colours are never mistaken for more skills
* **Values that explain themselves have a dotted underline**, as on the page today (see Explain in docs/engine/explain.md)
* **Every value has a tooltip** saying what it is and how it was worked out: "Arcana +5: Intelligence +3, trained +2 (from Sage)." The row lights under the pointer. On the page these would be Explain (Explain in docs/engine/explain.md), with the tooltip as its first line
* **Lists that grow scroll inside their box**, with a thin scrollbar, so the page keeps its shape: attacks and features on the Character page, and the spellbook. Each has a button to make it compact, one line an entry with no descriptions
* **More than one page.** What does not fit goes on a page of its own, behind a tab: every spell, the whole inventory, features in full, notes. The pack is only on Inventory; the Character page shows what is equipped, what it gives, and the weight carried. A system with more to show needs more pages; a skills pyramid, or a long list of advantages, would be a page each. The first page always shows what is needed at the table
* **This turn is shown only in an Encounter.** Outside one it is not drawn, so the rows the review called "of no use while making a character" are gone then too
* **Empty slots are dashed**, so what can be worn is clear before anything is
* **Light and dark** come from the page's own colours in `style/00-colours-and-controls.css`, under `prefers-color-scheme`. Fonts are a Palatino stack for headings and numbers, and the page's `system-ui` for the rest

The design is inspired by, but does not copy, the paper doll common to computer role-playing games and to many printed sheets; and from games published under Creative Commons licences: action ratings grouped under their attribute, which suggested skills under their ability; progress tracks of boxes, which suggested slots and death saves as marks to fill; and aspects as short phrases, which suggested chips for sets. The large modifier over a small score, the cut-corner boxes, rules and corner flourishes are common to printed sheets of many games.

## What the language would need

Sheets in docs/dsl/sheets.md is the full proposal, which replaces this sketch where they differ.

Each group above is a general idea, not a Fifth one. A sketch, for when it is scheduled:

```hcl
panel "sheet" {
  kind = "attributes"

  group "Abilities, saves and skills" {
    layout   = "cards"               # one card per entry
    for_each = ["STR", "DEX", "CON", "INT", "WIS", "CHA"]
    label    = ability_name(each)
    value    = mod_of(subject, each) # the large number
    beneath  = subject[each]         # the small one
    row "Save" {
      value   = save_bonus(subject, each)
      marked  = contains(subject.SAVES, each)
    }
    rows "skills" {
      for_each = [for r in table.skills : r.SKILL if r.ABILITY == each]
      value    = skill_bonus(subject, each)  # `each` is now the skill
      marked   = proficient(subject, each)
    }
  }

  group "In a fight" {
    layout = "badges"
    show   = [subject.AC, subject.INITIATIVE, subject.SPEED]
  }

  group "Hit points" {
    layout = "track"                 # a value of a maximum, as a bar
    value  = subject.HP
    max    = subject.HP_MAX
  }

  group "Proficiencies" {
    layout = "chips"                 # a set, each entry a chip
    show   = [subject.SAVES, subject.SKILLS, subject.EXPERTISE]
  }
}
```

* `layout` from a fixed set every client knows, as panel kinds are: `rows` (as today), `cards`, `badges`, `track`, `dial`, `chips`, `figure` (slots on a figure) and `list` (scrolls, and can be compact). A client which does not know one draws `rows`
* A `help` on each group or row gives its tooltip; with none, the attribute's own `short` and `help`, then how it was worked out
* A view has `page` blocks, each a tab with its own panels, so a system says what is on each page
* Notes on a character, with `visible`, and a journal: the Timeline filtered to what one character saw, which visibility (Visibility in docs/engine/visibility.md) already decides
* A preview of a command, such as Gain a wizard level, worked out and not applied, as the module does for creation
* A `table` layout for a list of entities, such as spells, with columns from their attributes, `group_by` (level), a `selected` panel beside it, and an action for each row (Cast). The `ready` of an ability (Abilities in docs/dsl/abilities.md) gives Prepare
* `marked` is the filled diamond. `when` would leave a group out, such as This turn outside an Encounter
* `charming-rpg check` would hold each layout to its form: a `track` needs a `max`, `chips` a set
* An attribute shown in no group would still be listed, under the last, so nothing is lost by adding a group
* Where each chip came from needs the engine to say why an entry is in a set. Explain (Explain in docs/engine/explain.md) already knows, for attributes

A view would place groups in columns. Until then, the page could at least keep a Derived Attribute beside the attribute it is worked out from, and list sets as chips, without any change to the language.

## Other improvements, smaller

* Name the source of each feature in the library's own list, so a finished character can be read without opening it (finding 2)
* Dim, rather than hide, what does not apply yet, such as 2nd level slots, with when it will
* Keep numbers in tabular figures, so columns of bonuses line up
* On a phone, the groups stack in the order above, the header first
