# A review of a session of The Drowned Temple

A GM and two players played The Drowned Temple, the worked example of designing a scenario ([DROWNED_TEMPLE_DESIGN.md](DROWNED_TEMPLE_DESIGN.md)), through the page, in November 2026, three times (see The second and third sessions). Where docs/REVIEW_TABLE.md tried the page at the table, this tried a scenario: one written step by step, with two maps, a door between them, reminders, prepared encounters and people to talk to. Findings already in REVIEW_TABLE.md are marked *again*.

This review was written in Charming's repository, before Fifth moved to a repository of its own. Documents and files it names by path alone, such as `docs/engine/characters.md` or `BACKLOG.md`, are in [Charming's repository](https://github.com/charming-rpg/charming-rpg); `private/` is now this repository's root.

## How it was run

* **The stack** from `docker-compose.yml`, built at commit 092d650 with the scenario's working tree, and Fifth, The Crypt and The Drowned Temple mounted by an override file
* **Three people, each an AI agent**, each with a headless Chromium of its own, kept running between commands, signed in through Dex:
  * **The GM**: an experienced fifth edition GM, used to other virtual tabletops, at 1440 by 900. Read the scenario's files and its section of SCENARIO_DESIGN.md once before play
  * **Player A**: an experienced fifth edition player, at 1440 by 900, signed in, joining by an invitation and playing Wren
  * **Player B**: someone who has never played a tabletop game, on a phone at 390 by 844, with the world's player token, meant for Ilse
* **What they used**: only the page. A shared text file stood in for voice. The players read no code, content or documents
* **Four parts**: arriving at the village, exploring it and the graveyard, The dead rise, then Ovin's sermon in the temple, and the aftermath. About 190, 120 and 220 browser commands
* **The world**: `temple-session-1`. Each finding was checked against the code, content or the world's Timeline, and says how

**The organiser's mistakes.** The brief promised Player B a token for Ilse. A world has one player token, which plays the first free seat (see Seats in SERVER.md), so Player B played Brannoc, and the GM ran Ilse and Tamsin. And headless Chromium will not make a window narrower than 500, so Player B's first 16 screenshots are 500 wide; from then on the page was set to 390 by 844.

## Verdict

**The scenario plays, and its fights play well. Everything between the fights needed the GM's hands.**

The two fights ran on the page from the prepared encounters: read-aloud, treasure and the XP budget on Start, initiative for all, "Act for them" for every monster's action, Undead Fortitude, crits and Sneak Attack. The newcomer on a phone took her own turns, and talked the temple guards round with a Persuasion check the GM asked for. Ovin surrendered and Sesk was freed.

What did not play was exploring. The door into the temple never worked for a player, the players' walking ran out, and the GM moved all four into the temple by hand. Treasure had nowhere to go but the chat.

* **The GM**: "I would run a campaign on this once the parts outside combat are fixed, not before." Fix first: seats, moving outside a fight with doors that work, a give item and coins
* **Player A**: "Not yet, but would come back." Fix first: map changes that work and no raw errors, dice in every roll, a whole sheet
* **Player B**: "I would come back next week, because of the people, not the page." Fix first: choosing a seat, a map that holds still under a thumb, my results where I am looking

## Findings

### Blocker

1. **Exploring has no way to walk.** Fifth's `MOVE_LEFT` refills on a turn or as a round passes (`refill` in `creatures.charmrpg`), and out of a fight a round passes only when the GM approves a request for time. So each player walked 30 feet, then got "cannot get there", with no word why, and a "Waiting for the GM: 1 round requested" banner neither had knowingly asked for. The GM turned free move on, and free move sets nothing off by design (see Free move in docs/engine/maps.md), so the door's trigger, an `effect`, never ran: the Timeline has "moved … (21, 21), free move [Brannoc]" and no trigger. Back on the rules, both players were on the far side of the temple's wall with their movement spent. *Confirmed in the content, ENGINE.md and the Timeline*. *Fixed in Fifth*: outside an Encounter, `walk` starts with a whole speed and needs none left, so walking costs nothing and is still by the rules, with a test which walks Wren up the causeway and through the door
2. **A character carried to another map unplaced fills its actions with raw errors.** Moved by the GM to the temple map before being placed, Wren's attacks and Help read "Error: `distance(param.who, e)` is nothing … (at /app/content/systems/fifth/functions.charmrpg:567:61)", shown to the player. *Confirmed and fixed*: `distance` is `null` for what has no place on the map, and 63 range checks across the content compared it with no check. `charming-rpg check` now warns of one, and `in_range(a, b, n)`, false off one map, replaced them, with a test of Wren carried to the temple unplaced
3. **A player with a world token cannot choose a seat**, and the GM cannot give them one: People does not list token holders. *By design, documented as not built* (see A player's world token in SERVER.md), but it put the newcomer in the wrong character, which frightened them

### Serious

4. **The bell never reminded the GM.** The altar's trigger had no `who`, and a map's trigger is for the characters in seats by default (see Triggers in docs/dsl/maps.md), so Ovin, the GM's, reaching the altar set nothing off. *Confirmed and fixed*: the trigger says `who = each == entity.ovin`, with a test, and SCENARIO_DESIGN.md says why. Its author missed the default, and the engine test of the scenario walked only a player's character
5. **The door cannot be seen.** The fen's temple is a closed wall and the door is a region, so neither player saw a way in. *Confirmed in the content*: Fifth has no door. *Fixed*: each map now marks its door with the `door` icon, and Fifth has a `door` type (`doors.charmrpg`), open and shut, locked, picked or forced, which the bone cage now is, each with a test
6. **Rules take it leaves almost every monster idle.** Fifth's `monster_turn` attacks only with a weapon in the main hand, which a monster has only from the WEAPON column: 4 of 330 rows, the skeleton and zombie among them. The cultists, the priest, the ghoul, the lizards and the marsh-kin attack by `monster_attack` abilities, so under the rules they did nothing. *Confirmed in Fifth*
7. **Treasure cannot reach a sheet.** Fifth has no command to give gold or an item. "Add…" with Where set to Wren put thieves' tools and arrows in Wren, but Inventory lists the hands, slots and `pack`, so Player A never saw them. Gold is on the sheet but nothing changes it; XP is in the log and not on the sheet. The encounter's treasure is shown on Start and nowhere after. *Confirmed in Fifth's `sheet.charmrpg` and commands*
8. **The map moves under the pointer.** Banners above it ("Your turn.", "Meanwhile: …", "Waiting for the GM", errors) come and go, so a drag lands a square or two off. On the phone, tap a token then a cell does nothing, zooming loses the token, and a pan scrolled the page. *Reported by all three*
9. **A hit's condition is the GM's to remember.** The ghoul's claw printed its stat block's text ending "The GM applies it", and Paralyzed was never put on Wren, who was offered her whole turn. *By design in Fifth* (`monster_powers.charmrpg` keeps a monster attack's rider as text for the GM). The GM's way, "Save against a condition", then asked "How long, in Game Time" with no unit and no "until the end of its next turn". Nothing in the scenario or SCENARIO_DESIGN.md says so *Fixed*: a monster attack's rider which SRD 5.2.1 states plainly is data the hit applies, the ghoul's Paralyzed after a failed save included, lasting until the end of the target's next turn; 62 of Fifth's 148 riders, the rest still the GM's.
10. **Rolls show no dice, and monsters' saves are not shown.** "11 against AC 8" and "12 damage from 5 piercing, 3 piercing, 4 piercing": no d20, nothing to say Advantage was rolled. Undead Fortitude's Con save is not in the log. *Again* (REVIEW_TABLE.md 3)
11. **A player's own results are only in the Log**, which on a phone opens at its oldest line, and their hit points and statuses only on the sheet or by hovering the token, which a phone cannot. Player B learnt they were Prone from "Stand up: Needs 15 Movement left". *Reported by Player B*

### Rules errors in Fifth

All are **confirmed** in the content.

12. **Using a two-handed weapon does not ask for both hands.** `wield` moves only the main hand, and `attack` does not compare TWO_HANDED with the off hand, so Wren shot her Shortbow with a Dagger in her other hand
13. **Hit Dice are spent while paralysed.** `spend_hit_die` asks neither for an action nor `!incapacitated(self)`. *Again*, for its offering in a fight (REVIEW_TABLE.md 18)
14. **Tools are never rolled.** There is no tool check, the GM's Check cannot ask for one, and nothing gives Advantage for a tool and its skill together. Picking Sesk's cage was asked as Sleight of Hand. *Fixed*: Fifth has a tool check (`tool_checks.charmrpg`), with the tool's ability, the Proficiency Bonus for one trained with it, and Advantage with a skill which applies, which the GM can ask for and Pick the lock makes, with a test
15. **Wren is not a whole Criminal rogue.** Copied from The Crypt: 4 skills where there are 6 (Sleight of Hand counted twice), no languages beyond Common and Thieves' Cant, and no arrows, thieves' tools or gold. In the scenario's `party.charmrpg`, and The Crypt's
16. **Initiative on the sheet leaves out Alert.** It shows DEX alone, +3; the roll adds Alert's +2. *Again* (REVIEW_TABLE.md 19), now checked
17. **The Heal and Damage commands take dice only.** "1" in Heal gave a raw error naming `toolbox.charmrpg:294`; a flat amount goes in Plus, which nothing says
18. **Turn Undead spends Channel Divinity with nothing in range**, with no word. The rules allow it; a warning is what is missing

### Annoying

19. **"Also taking part" ticks every creature on the map.** Starting The dead rise ticked the villagers and both lizards, and the difficulty read High; in the temple, Sesk in her cage. The GM unticked six. *Reported by the GM* *Fixed*: beside a prepared encounter's creatures, only the party is ticked
20. **Add… is a list of 2,627 types and definitions, with no search**, and asks for a key and no quantity. *Reported by the GM*
21. **Game words are not explained, and Why shows the formula.** A saving throw's Why is `self.CON_MOD + (save_proficient(self, "CON") ? self.PROF : 0) + save_items(self)`; Look lists `origin_feat` and `versatile_feat`. Player A liked Why on every number all the same. *Again* in part
22. **Players cannot start a check.** Skills cannot be rolled from the sheet; only the GM's ask rolls one. *Reported by both*
23. **Free move asks anyway.** With it on, every drag still asked "The rules would not allow that… Go on / Cancel", and it stayed on into a fight, so Wren passed a skeleton with no opportunity attack. *As documented* (see How it warns in ENGINE.md), but free move on during an Encounter is worth a warning
24. **The GM's notes showed to the players**: Player B read "her clutch of eggs is gone (see the temple's ossuary)" on the fen. *Confirmed and fixed*: every mark was on a layer with no `visible`, which is everyone's. The GM's are now on a layer of their own with `visible = false`, with a test

### Polish

* "Needs 1 Actions", "held to its least", and "Meanwhile: something asked or answered"
* Leave has no "are you sure?"

## What worked, and how well

* **Very well: prepared encounters.** Notes, read-aloud, treasure and the XP budget on Start, and Award experience and Short rest each one step for the party
* **Very well: asking for rolls.** "Asked: Persuasion check [Roll for me] [I'll roll]" was the clearest thing all night for the newcomer, and Advantage from Wren's boots was applied
* **Very well: the rules in a fight.** Sneak Attack, Steady Aim, Cunning Action, off-hand damage, Help, crits, Undead Fortitude, and Potent Cantrip's half damage on a miss (reported as a bug, and right). Every number Player A checked was right
* **Well: the maps.** The fen's reminders fired as the party came to the fire and the graves; the temple's sight and its labelled areas looked good, once the party was on it
* **Well: the newcomer's turns.** "Your turn.", "Brannoc (you)" in the turn order, attack buttons naming their target, and a plain-English log

## What to do next

1. **Exploring**: a door Fifth declares, drawn on the map (5). Movement out of a fight (1) is fixed
2. **Monsters by the rules** using their own attacks (6)
3. **Loot**: give an item or coins, landing where the sheet lists it, and XP on the sheet (7)
4. **Choosing a seat** with a world token, or the GM giving one (3)
5. **A map which holds still** under the pointer, and tap-to-move on a phone (8)
6. Fifth's rules errors, 12 to 18

## The second and third sessions

The same table played the scenario twice more, in November 2026, each a new world with Player B signed in as a second player, and each aiming to play to the end with nobody fixing the world by hand. The logs are kept with the review's working files, not in the repository.

**The second session** played the ground floor to Ovin's surrender in one sitting. Walking, the doors and the reminders worked. The GM fixed five things by hand: the bone cage, a wall deleted (Fifth had no door); Sesk carried out of the temple, as the doors were for characters in seats; her side edited by hand, as nothing changed it; the treasure written in the chat, as nothing gave items or gold; and The dead rise held back until Ovin's fight was over, as no prepared encounter started during another. Each is fixed: doors for any creature, on stopping (`who`, `on = "stop"`); Fifth's Change side, Give an item, Give gold and the party's treasure; and Add to the fight, which joins a prepared encounter's creatures to one running. Fifth's walk after Steady Aim, out of a fight, was fixed too.

**The third session** played the whole scenario, with the undercroft and its endings, to "Sesk freed, the village's friends", chosen with End..., which marked it as likely. The four fixes of the second session each worked unaided: Sesk walked out by the door, Change side brought her and later Ovin over, treasure went to the party's treasure and was shared out, and The dead rise joined the fight at the drowned altar. Shift the slab, the stair, the culvert and the pool's reminder worked. The GM still fixed four things by hand, and the players found more. Each was checked against the world's Timeline, the content or the code.

### Fixed by hand in the third session

25. **The bone cage**, a wall deleted again. *Fixed since*: the world was made before Fifth's `door`; the cage is now one, picked with a tool check or forced
26. **Treasure which is not one of Fifth's items**: Sesk's eggs and Maddoc's circlet were Trinkets the GM renamed, and Ovin's letters stayed in the chat. The scenario declares no items of its own. *Fixed*: the scenario declares its treasure as items, in `treasure.charmrpg`, which Give an item offers by name
27. **Nobody can hand an item to another**: the GM moved the eggs from Wren to Sesk with a teleport. *Confirmed*: Fifth has no such action. *Fixed*: Fifth's Give hands an item from the pack to a creature within 5 feet, free, with a test of Wren giving Sesk her eggs
28. **Restrained outlived its grappler**: Brannoc stayed Restrained after the crocodile which held him died, and after the Encounter ended. *Confirmed*: the bite's rider is words, and the GM started both statuses by hand, unlinked. *Fixed*: Fifth's Grapple starts a grapple from its grappler, and Restrained until it ends, which ends with it, with a test

### Found in the third session

29. **The ending's rewards were given and nobody saw them.** Both players thought them lost. *Confirmed on the Timeline*: the ending's `gain_xp` for all four and the treasure's gold, 0 to 50, each caused by `ending sesk_freed`; but no change was logged, XP is not on the sheet, and after the end no action is offered, so what was in the party's treasure could not be shared out. *Fixed*: the Log says an ending's rewards, and an action with `after_end` goes on after the end, as Fifth's party treasure now does, each with a test
30. **Steady Aim's Speed of 0 ended with its Advantage.** Wren aimed, attacked, and was offered "Move (30 feet left)". *Confirmed*: `steadied` has one charge, used by the attack, and its `final` held Speed and movement at 0, so both went together; the rules hold Speed at 0 to the end of the turn. *Fixed*: Speed 0 is a status of its own, `aimed`, to the end of the turn, with a test which walks after the attack
31. **A trap is for the characters in seats.** Brannoc, a companion in a free seat, crossed the tilting flagstone and nothing happened; Wren later tipped it. *Confirmed*: `sump_trap` has no `who`, as the bell and doors had none (4). *Fixed*: it says `who`, with a test of Sesk tipping it
32. **The GM cannot give the first turn**: Wren, hidden, was to open the fight, and moving her slot to the top left the turn where it was. Her attack went in through the out-of-turn request, which the GM allowed, and the page never told her so. *Fixed*: the GM's Now on a slot gives it the turn now, whoever was up coming straight after; Fifth's Surprise gives Disadvantage on Initiative to the caught unawares; and a player refused for acting out of turn is told the GM is asked to allow it, each with a test
33. **Moving on a phone**: tapping her token does nothing, so Player B was stuck five minutes on how to move, and twelve on the temple's door, whose cells at the zoom she used were smaller than a fingertip, with "cannot get there" and no reason. Banners above the map moved it under a tap, for all three. *Again* (8). *Fixed in part*: on a square or hex map, tapping your own token is Move; a player's Fit never makes a cell smaller than a tap, fitting on their own token instead; what cannot be reached says why; and the notices above the map keep the height they reach, so a banner going does not move it. With page tests
34. **The Log**: no dice or modifiers, a critical hit written "A hit", an ending's rewards not said, and past lines rewritten "Something" after a change of map. *Again* (10, 11) in part *Fixed*: Fifth's d20 tests show their dice in the Log (`log_rolls`), its spell attacks call a critical hit one, a player's own result is said above the map, and the party shares sight (`fog_group`), so a companion on another map keeps their name.
35. **Treasure's rough edges**: Share out lists only the party's characters in sight; Put in the party's treasure shows its second input as "treasure" and "null"; items are named by their definition, "Trinket" *Fixed*: Share out lists the whole party, wherever they are, as the party shares sight; Put in asks "Into", naming the treasure; and the temple's treasure is its own items
36. **Fifth**: Alert not added to Initiative (16, *again*); the off-hand attack offered before any Attack, and adding Dexterity to its damage; a two-handed bow with a dagger in hand (12, *again*); Hit Dice offered in a fight (13, *again*); no arrows or thieves' tools for Wren (15, *again*); the Wight's Life Drain not in its Multiattack; a Grappled status started by hand not listed on the sheet. *Fixed*: Initiative on the sheet with Alert; the off-hand attack after the Attack action (its damage was a critical hit's 2d4, which the Log did not say, and now does); a two-handed weapon taking both hands; Hit Dice out of a fight, by one able to act; Wren's skills, languages and kit; Life Drain in place of one of Multiattack's attacks; and statuses on the sheet's first page, each with a test. And from the first session, Heal and Deal damage take a number (17). Since, the other three copies from The Crypt are whole by their class, species and background too, each with a test: Brannoc's skills, languages, gaming set, fighter's and soldier's kits and gold; Ilse's Sage background, a spellbook of twelve, five cantrips besides her lineage's, Scholar's expertise and a wizard's kit; and Tamsin's second skill, every cleric spell of 1st and 2nd level with her domain's four prepared once and not among her six, five cantrips, languages and an acolyte's kit
37. **The GM's screen**: every new round outside a fight waits for Approve; the map window went from the GM's screen once, back only on reloading; two buttons called Move on a creature, the GM's teleport and the action; "Moderate" beside XP 0 in the Start dialog; friendly villagers offered as targets, sometimes first in the list; Search for traps is the GM's only. *Fixed in part*: the village's marsh-kin are neutral, and a list of targets puts the priest's people before them, with "Neutral" beside each villager; a manual GM's Exploring: time runs passes each round asked for outside a fight with no Approve; and the map window's going was most likely See as on Ilse while she was not on the map shown: read as hers, a map she did not know of, it left the page, and the See as list in its heading with it. Now it stays, as the GM sees it, and says why, with a page test

### Verdicts

* **The GM**: "Yes, with reservations." Fix first: doors and cages (since fixed), scenario treasure as items and a way to give them, the GM giving the first turn, and the Log saying what an ending gave
* **Player A**: "Cautiously, yes." Fix first: the start of a fight, Fifth's rules errors, rewards and treasure after the end, dice in the Log, and the map under the pointer
* **Player B**: "Probably yes." Fix first: moving on a phone, then results where you tapped, then treasure and rewards
