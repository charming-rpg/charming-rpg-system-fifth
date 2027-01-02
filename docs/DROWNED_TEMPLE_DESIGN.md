# A worked example: The Drowned Temple

This is The Drowned Temple, taken through the steps of designing a scenario in Charming's [Scenario Design](https://github.com/charming-rpg/charming-rpg/blob/trunk/docs/SCENARIO_DESIGN.md) guide, as a GM would take them. Each step says what was written and why, as a GM would think of it, and links to the lines of the scenario that hold it.

The scenario is a generic evil temple in a fen. It is in [`scenarios/fifth_temple`](../scenarios/fifth_temple/), beside The Crypt, and [`tests/fifth_temple.rs`](../tests/fifth_temple.rs) plays it. Each link's title names what is on the line it points to, and `scripts/check-anchors.py` checks that, so a link that drifts as the files change is caught. Documents named by path alone, such as `docs/dsl/maps.md`, are in [Charming's repository](https://github.com/charming-rpg/charming-rpg).

## Step 1: Know the table

"Fifth, four characters of 3rd level, one or two evenings, a temple in a fen gone bad, no harm to children." The party is The Crypt's: a [fighter](../scenarios/fifth_temple/party.charmrpg#L12 'entity "brannoc"'), a [rogue](../scenarios/fifth_temple/party.charmrpg#L76 'entity "wren"'), a [wizard](../scenarios/fifth_temple/party.charmrpg#L130 'entity "ilse"') and a [cleric](../scenarios/fifth_temple/party.charmrpg#L190 'entity "tamsin"'), in [`party.charmrpg`](../scenarios/fifth_temple/party.charmrpg), each written as the choices Fifth's character maker made it by, from which the engine works out its sheet (see Characters made by choices in docs/dsl/scenarios.md). What each found rather than chose, such as Brannoc's +1 longsword, is written after it, held by it. In the workshop, the Party makes each with the character maker, and its Given by the GM gives such an item, or a printed value which no step gives. A table with its own characters puts them in those seats instead.

The cleric matters: the dead fear radiant damage, which the cleric's Sacred Flame and Guiding Bolt deal. The rogue matters too, because the temple has a lock and a trap.

## Step 2: Find the situation

**In one sentence** (the [`scenario`](../scenarios/fifth_temple/scenario.charmrpg#L6 'scenario "fifth_temple"') block's description): Ovin Sallow, a priest of the Drowned One, has come to the old temple at the heart of a marsh-kin village. He has caged its elder, taken her eggs and woken the dead in the graveyard, so that his god can wake at the new moon.

* **What it holds** (the scenario's [`content_notes`](../scenarios/fifth_temple/scenario.charmrpg#L15 'content_notes')): the dead and the undead, drowning and the drowned dead, a captive held and beaten, a cult, a crocodile's grapple, and dim light. This list comes from the scenario's own fights, people and maps, and names nothing it does not hold
* **Why now**: the new moon is three nights off
* **Why them**: a hamlet downriver has lost two of its dead from their graves (the ghoul's work); a marsh-kin hunter, Tull, comes to the hamlet to trade, and begs for help in broken Common; or a temple in town pays for the jade fish, an offering stolen from the old temple a lifetime ago, to be put back

## Step 3: Cast it

| Who | Wants | Hides | To play them by |
|---|---|---|---|
| **[Ovin Sallow](../scenarios/fifth_temple/people.charmrpg#L57 'entity "ovin"')**, priest (SRD Priest) | The Drowned One awake, and himself its voice | Whoever sent him: his letters, in his chest | Gentle, patient, always offering a share |
| **[Sesk](../scenarios/fifth_temple/people.charmrpg#L106 'entity "sesk"')**, the marsh-kin elder | Her eggs back, and Ovin in the fen | That the old temple was her people's before it was Ovin's | Hisses her words; very still, then very fast |
| **[Hssik](../scenarios/fifth_temple/people.charmrpg#L10 'entity "marsh_kin_1"') and [Tull](../scenarios/fifth_temple/people.charmrpg#L18 'entity "marsh_kin_2"')**, warriors | The village safe | They are afraid of the dead, not of the party | Spears down if spoken to; Tull speaks a little Common |
| **The [temple](../scenarios/fifth_temple/people.charmrpg#L80 'entity "temple_guard_1"') [guards](../scenarios/fifth_temple/people.charmrpg#L87 'entity "temple_guard_2"')**, two young marsh-kin | What Ovin promised them: to lead the village | They have doubts | Look to each other before acting |
| **[Brother Maddoc](../scenarios/fifth_temple/people.charmrpg#L98 'entity "maddoc"')**, the temple's first priest (SRD Wight), drowned with it | The eggs on the altar below, and his god awake | That he was once a priest of the marsh-kin's own | Speaks in a voice full of water; patient, never hurried |
| **[The dead](../scenarios/fifth_temple/encounters.charmrpg#L36 'encounter "the_dead_rise"')** | The temple's door | | Silent, dripping |

**The marsh-kin are not in SRD 5.2.1**, which Fifth keeps to, so the scenario writes its own: two rows added to Fifth's monsters, a warrior (CR 1/2, Multiattack with a bite and a bone spear) and an elder (CR 1, a staff and a bile spit). They are in [`marsh_kin.csv`](../scenarios/fifth_temple/marsh_kin.csv) and [`marsh_kin_attacks.csv`](../scenarios/fifth_temple/marsh_kin_attacks.csv), and [`scenario.charmrpg`](../scenarios/fifth_temple/scenario.charmrpg#L20 'table "marsh_kin"') adds them to Fifth's tables (see Rows a scenario adds to a table in MVP44.md), so Fifth's own blocks make them, as the SRD's monsters are made. Everything else is the SRD's: Priest, Cultist, Giant Lizard, Crocodile, Skeleton, Zombie, Ghoul and Wight. **What a hit does beside its damage** is a row's `RIDER`, in the stat block's words, and, where SRD 5.2.1 states it plainly, as data the hit applies: `RIDER_CONDITION` and `RIDER_ALSO`, the largest size it holds (`RIDER_MAX_SIZE`), a grapple's escape DC and whether it restrains, a save (`RIDER_SAVE`, `RIDER_DC`), the kinds or species it spares, and how long it lasts (`RIDER_UNTIL`: `source_start`, `source_end` or `target_end`). A Ghoul's claw paralyses on a failed save until the end of its target's next turn, sparing elves and Undead; a rider left as words alone, such as a charge's Prone, says "The GM applies it."

## Step 4: Place it

Five maps, each as small as its scene:

* **The fen** ([`maps/fen.charmrpg`](../scenarios/fifth_temple/maps/fen.charmrpg)), above ground, by day: the village round its fire, the elder's longhouse, the lizard pen, and the temple precinct with its graveyard. 44 by 36 squares of 5 feet. The causeway is the only dry way in, from the south. The fen's edges, the pool and the graves are [terrain](../scenarios/fifth_temple/maps/fen.charmrpg#L111 'terrain "difficult"') Fifth calls `difficult`, so a step there costs double. The [precinct's low wall](../scenarios/fifth_temple/maps/fen.charmrpg#L63 'The precinct') and the [pen's stakes](../scenarios/fifth_temple/maps/fen.charmrpg#L104 'The lizard pen') stop moving and not seeing, so the graveyard can be watched from outside
* **The temple's ground floor** ([`maps/temple.charmrpg`](../scenarios/fifth_temple/maps/temple.charmrpg)), in [dim light, with fog](../scenarios/fifth_temple/maps/temple.charmrpg#L14 'ambient'): a porch with a store and a guardroom off it, a nave of four pillars with the altar, and a room either side, [the priest's cell and the bone cage](../scenarios/fifth_temple/maps/temple.charmrpg#L79 "the priest's cell, and the bone cage") to the west, [the ossuary and the blocked stair down](../scenarios/fifth_temple/maps/temple.charmrpg#L95 'the ossuary, and the stair down') to the east. 16 by 12 squares, and a row for the steps outside
* **The undercroft** ([`maps/undercroft.charmrpg`](../scenarios/fifth_temple/maps/undercroft.charmrpg#L6 'map "undercroft"')), beneath the temple, in dim light, with fog: the foot of the stair, a hall of two pillars, the drowned altar and its black pool to the west, and the egg chamber to the south-east. 16 by 12 squares. Its other way in is [a culvert](../scenarios/fifth_temple/maps/fen.charmrpg#L210 'trigger "into_the_culvert"') from the reeds at the fen's western edge, which only the village knows
* **The Greywater Fens** ([`maps/greywater.charmrpg`](../scenarios/fifth_temple/maps/greywater.charmrpg)), a region of 3-mile hexes round the hollow: Millford, the market town the party sets out from, on a road through its fields in the south-west, a forest, hills to the north-west, and the fen, where the hollow's [site](../scenarios/fifth_temple/maps/greywater.charmrpg#L118 'site "hollow"') is found only as the party comes in sight of it. A table which starts at the hollow never uses it; one which starts with the journey brings the party onto it, and they travel there by Fifth's Travel, at its pace (see Sites in docs/dsl/maps.md)
* **Millford** ([`maps/millford.charmrpg`](../scenarios/fifth_temple/maps/millford.charmrpg)), the market town on the Greywater Fens which the party sets out from, by day: the fen road in at the north-east corner, where they arrive and leave, a cobbled square with a well and four stalls, the Lantern and Eel on its north side, a smithy open to the square, cottages, and the mill by the ford over the stream to the west, the stream [terrain](../scenarios/fifth_temple/maps/millford.charmrpg#L138 'terrain "deep_water"') Fifth calls `deep_water`, which is swum, but at the ford. 36 by 28 squares. Each place in it is a named area, so the GM finds it on the map

**The graveyard is outside**, under the sky, on the fen's map, as the dead rising from it is a fight in the open, and the village can see it. The temple is a [closed block](../scenarios/fifth_temple/maps/fen.charmrpg#L72 'The temple, a closed block') on the fen's map, and a map of its own inside: stopping on [the door](../scenarios/fifth_temple/maps/fen.charmrpg#L223 'trigger "into_the_temple"') takes a creature in, at [the temple's entry from the fen](../scenarios/fifth_temple/maps/temple.charmrpg#L42 'from = fen'), and stopping on [the steps](../scenarios/fifth_temple/maps/temple.charmrpg#L213 'trigger "out_to_the_fen"') takes them out again, at [the fen's entry from the temple](../scenarios/fifth_temple/maps/fen.charmrpg#L54 'from = temple'). Each map's way out is outside its door, so arriving never sets it off. A door is anyone's, `who = is_a(each, entity_type.creature)`, so Sesk freed, or the dead coming for the door, use it as the party does; and it is `on = "stop"`, not `"enter"`, so a walk or a Dash across the steps goes on by, rather than being carried inside mid-stride.

**There is more than one way round**: the precinct wall can be climbed anywhere, the temple has its door, and the undercroft its stair down and the culvert, which a party with the village's guide is shown. The [nave's pillars](../scenarios/fifth_temple/maps/temple.charmrpg#L110 'four pillars') hide what is behind them, so a fight in the nave has cover.

The fen, as the scenario lays it out (`#` wall, `:` low wall or fence, `~` mud and reeds, `=` causeway, `.` graveyard, `+` grave, `T` the temple, `D` its door, `F` the fire, `m` marsh-kin, `L` giant lizards, `P` the party):

```
~~                                        ~~
~~        :::::::::::::::::::::::::       ~~
~~        :.......................:       ~~
~~        :.+.+.+.+.+.+.+.+.+.+.+.:       ~~
~~        :.......................:       ~~
~~        :.......................:       ~~
~~        :.+.+.+.+.+.+.+.+.+.+.+.:       ~~
~~        :.......................:       ~~
~~        :                       :       ~~
~~        :   #################   :       ~~
~~        :   #TTTTTTTTTTTTTTT#   :       ~~
~~        :   #TTTTTTTTTTTTTTT#   :       ~~
~~ #######:   #TTTTTTTTTTTTTTT#   : ::::::~~
~~ #     #:   #TTTTTTTTTTTTTTT#   : :LL  :~~
~~ #      :   #TTTTTTTTTTTTTTT#   :  LL  :~~
~~ #     #:   #TTTTTTTTTTTTTTT#   :      :~~
~~ #     #:   #TTTTTTTTTTTTTTT#   : : LL :~~
~~ #######:   #TTTTTTTTTTTTTTT#   : : LL :~~
~~        :   #TTTTTTTTTTTTTTT#   : ::::::~~
~~        :   #TTTTTTTTTTTTTTT#   :       ~~
~~        :   #TTTTTTTTTTTTTTT#   :       ~~
~~        :   #######DD########   :       ~~
~~        :          ===          :       ~~
~~        :          ===          :       ~~
~~        :          ===          :       ~~
~~        :::::::::: ===:::::::::::       ~~
~~                   ===                  ~~
~~          ####     ===     ####         ~~
~~          #m      m===m     m #         ~~
~~          #  #     =F=     #  #         ~~
~~          ####     ===     ####         ~~
~~ ~~~~~~      # ##  ===  # ##            ~~
~~ ~~~~~~      #  #  ===  #  #            ~~
~~ ~~~~~~      #  #  ===  #  #            ~~
~~ ~~~~~~      ####  P=P  ####            ~~
~~ ~~~~~~            P=P                  ~~
```

The temple's ground floor (`|` the cage's bars, `O` pillar, `A` altar, `?` the tilting flagstone, `v` the stair down, `o` Ovin, `c` cultists, `m` temple guards, `S` Sesk in her cage):

```
#################
#  #   AA    #  #
#               #
#  # O  o O  #  #
#  #         #  #
###   c c   ####
#  | O    O     #
#S #         #vv#
#  #   ??    #vv#
#######  ########
#            m  #
#    #     #  m #
#######  ########
```

## Step 5: Lay the trail

What the party must learn, and its routes:

* **Ovin holds Sesk and her eggs**: Tull tells them; the empty longhouse and its empty nest; Sesk herself, through the cage's bars
* **The dead fear fire and light**: the village says so if asked; a DC 12 Religion check; the cleric's Turn Undead finds out the hard way
* **The new moon is the deadline**: Ovin says so as they meet; his letters; a DC 13 Arcana or Religion check at the altar
* **The bone bell wakes the graveyard**: Sesk warns them; the bell is the only clean thing in the temple; it rings as Ovin reaches the altar, whatever they knew

## Step 6: Set the challenges

Prepared encounters, in [`encounters.charmrpg`](../scenarios/fifth_temple/encounters.charmrpg), each against a party of four at 3rd level, whose budget, from SRD 5.2.1, is 600 XP for low, 900 for moderate and 1,600 for high:

| Encounter | Who | XP | Other answers |
|---|---|---|---|
| **[The village stirs](../scenarios/fifth_temple/encounters.charmrpg#L6 'encounter "village_stirs"')** | Four marsh-kin and a giant lizard | 450, low | Talk: they want help, not a fight. They flee when two fall |
| **[The dead rise](../scenarios/fifth_temple/encounters.charmrpg#L36 'encounter "the_dead_rise"')** | Four skeletons, two zombies, a ghoul | 500, low | Keep Ovin from the bell; fight them at the gate, where they come one or two at a time |
| **[The dead rise again](../scenarios/fifth_temple/encounters.charmrpg#L74 'encounter "the_dead_rise_again"')** | The same, and two skeletons more, from the second night | 600, low | As the first night; the GM starts this one in its place |
| **[Ovin's sermon](../scenarios/fifth_temple/encounters.charmrpg#L112 'encounter "the_nave"')** | Ovin, two cultists, two temple guards | 700, moderate | Talk the guards round with Sesk freed; Ovin gives up at 10 hit points |
| **[The drowned altar](../scenarios/fifth_temple/encounters.charmrpg#L158 'encounter "the_drowned_altar"')** | Brother Maddoc, a crocodile | 800, moderate | Keep the eggs from the altar; Ovin, if he lives and is with the party, wavers when Maddoc calls his name |

And the obstacles which are not fights: [the tilting flagstone](../scenarios/fifth_temple/maps/temple.charmrpg#L231 'entity "sump_trap"') just inside the nave (a trap of Fifth's on a hidden area, DC 12 Dexterity, 2d6 and prone, which goes off once; a Search finds it, DC 12, and once found it is wedged safe with no check), [the cage's lock](../scenarios/fifth_temple/maps/temple.charmrpg#L262 'entity "cage_door"') (a door of Fifth's: Pick the lock, DC 12 with thieves' tools, or Force it, DC 14 Athletics; or Unlock it with Ovin's key, which he carries, taken from him once he falls, or given by the GM), [Ovin's chest](../scenarios/fifth_temple/maps/temple.charmrpg#L168 'chest (locked, DC 13)') (DC 13), and [the slab over the stair](../scenarios/fifth_temple/maps/temple.charmrpg#L244 'entity "slab"') (another door of Fifth's, across the top of the stair and shut: Force it, DC 15 Athletics, with Help for two together, and the stair then takes anyone who stops on it down). So the temple declares no entity type, action or rule of its own: each of its parts is Fifth's, placed and chosen

## Step 7: Wind the clock

* **Each night**: more dead rise. From the second night, The dead rise again, with two skeletons more, is a prepared encounter of its own, which the GM starts in place of The dead rise
* **The second night**: Ovin moves the eggs to the undercroft
* **The third night, the new moon**: Ovin breaks the eggs on the drowned altar in the undercroft, and Brother Maddoc, the temple's first priest, walks up out of the black pool, which is [the drowned altar](../scenarios/fifth_temple/maps/undercroft.charmrpg#L132 'trigger "the_pool"') whenever the party comes to it

The signs: fresh graves each morning, the bell heard across the fen at dusk, the village moving its own eggs away.

## Step 8: Shape it

* **The opening**: the party on the causeway, seen at once (the fen's [`seen` reminder](../scenarios/fifth_temple/maps/fen.charmrpg#L194 'trigger "seen"')), met by spears down and Tull's broken Common
* **Likely scenes**: the parley at the fire; the graveyard; the nave; the cage; the dead at the door. In any order: a party which goes straight for the temple meets the guards first, and a party which goes round the back meets the graves
* **The climax** of the ground floor: Ovin at the altar, with the bell in reach, and the party's choice whether to spare him for the eggs
* **Endings**, each an `ending` block in [`endings.charmrpg`](../scenarios/fifth_temple/endings.charmrpg), with what the GM reads out and its rewards: [Sesk freed](../scenarios/fifth_temple/endings.charmrpg#L5 'ending "sesk_freed"'), and the village is the party's friend, with a guide through the fen; [the eggs lost](../scenarios/fifth_temple/endings.charmrpg#L24 'ending "eggs_lost"'), and the village is afraid of them too; and [driven off](../scenarios/fifth_temple/endings.charmrpg#L40 'ending "driven_off"'), when the new moon comes. Each says what makes it `likely`, e.g. Sesk on the party's side, so the GM's End the scenario... marks the one the table has played to. The rewards are Fifth's own `gain_xp` for each character in a seat, `seated()`, and the village's pearls into the party's treasure, given as the GM ends it

## Step 9: Reward and change

Each encounter's `treasure` ([the graveyard's](../scenarios/fifth_temple/encounters.charmrpg#L41 'treasure'), [the nave's](../scenarios/fifth_temple/encounters.charmrpg#L117 'treasure')) says what is found: grave goods, and in the temple Ovin's chest, a potion and his letters, and the eggs. The village's thanks, a guide through the fen, is worth more than the gold. In play the GM hands it out with Fifth's Give an item and Give gold: to a character, or to [the party's treasure](../scenarios/fifth_temple/party.charmrpg#L252 'entity "treasure"'), from which the players take what each wants and share out the gold when the fight is over, or after the scenario has ended. What is the scenario's own, the eggs, Ovin's letters, the jade fish and Maddoc's circlet, is declared as items in [`treasure.charmrpg`](../scenarios/fifth_temple/treasure.charmrpg), gear of kind "Treasure", which character creation does not sell, so the GM gives them by name. What carries on to the undercroft, and later chapters: Sesk, Ovin if he lives, and whoever sent him.

## Step 10: Prepare the table

* **Read-aloud** on each encounter, e.g. [the dead rising](../scenarios/fifth_temple/encounters.charmrpg#L40 'read_aloud'), and each place's `description` ([the fen](../scenarios/fifth_temple/maps/fen.charmrpg#L7 'description'), [the temple](../scenarios/fifth_temple/maps/temple.charmrpg#L9 'description'))
* **Reminders** where the GM would otherwise have to remember: [the village sees the party](../scenarios/fifth_temple/maps/fen.charmrpg#L194 'trigger "seen"'), [the graves](../scenarios/fifth_temple/maps/fen.charmrpg#L202 'trigger "graves"'), [the bell](../scenarios/fifth_temple/maps/temple.charmrpg#L188 'trigger "bell"'). The slab over the stair needs none, as it is a door the GM sees forced. The scenario is [`gm = "manual"`](../scenarios/fifth_temple/scenario.charmrpg#L13 'manual'), as reminders want a GM to read them
* **Marks** on each map, in two layers. What the party can see is on `marks` ([fen](../scenarios/fifth_temple/maps/fen.charmrpg#L158 'layer "marks"'), [temple](../scenarios/fifth_temple/maps/temple.charmrpg#L149 'layer "marks"')): each door, the fire and its totem, the pen. What only the GM knows is on `notes`, with `visible = false` ([fen](../scenarios/fifth_temple/maps/fen.charmrpg#L179 'layer "notes"'), [temple](../scenarios/fifth_temple/maps/temple.charmrpg#L158 'layer "notes"')): the longhouse and its missing eggs, the altar and bell, the chest, the cage and its DC, the ossuary, the stair. A layer with no `visible` is everyone's, so a note with a DC in it on the first layer is read by every player
* **A reminder for a creature the GM plays says `who`**: a map's trigger is for the characters in seats unless it says otherwise, so [the bell's](../scenarios/fifth_temple/maps/temple.charmrpg#L188 'trigger "bell"') is `who = each == entity.ovin`, and each door's is any creature, as a trap of Fifth's, the tilting flagstone, is: in a play-test, a companion nobody plays stepped over the trap untouched
* **The cast at a glance** is the table in step 3, written as the comments in [`people.charmrpg`](../scenarios/fifth_temple/people.charmrpg)

## Step 11: Test it

* `charming-rpg check --warnings-as-errors` with Fifth: no errors, and no warnings
* `fifth_temple.rs` plays a marsh-kin's Multiattack, walks a character through the door into the temple and out again, walks Sesk out and Wren across the steps without going in, tips Sesk off the flagstone once and only once, finds it by a Search and makes it safe, stops at the slab until it is forced, goes down the stair and out by the culvert, wakes the pool at the drowned altar, ends with Sesk freed and gives its rewards, reminds the GM as Ovin reaches the altar, and shows the players the doors and not the GM's notes
* Still to do: walk the temple with **See as** each character, for gaps in its walls; play Ovin's sermon to see whether 700 XP in a room this small is harder than the budget says; and ask what if the party kills Tull at the fire

## Step 12: Run it and look back

Played once, by a GM and two players through the page (see docs/REVIEW_TEMPLE.md). The fights played well from the prepared encounters, and Ovin surrendered as written. Some of what went wrong was the scenario's fault, and some was the page's:

* **The bell never rang.** Its trigger had no `who`, so it waited for a player's character. Fixed, with a test
* **The players read the GM's notes.** The marks were all on one layer everyone sees. Split in two, with a test
* **Nobody could see the door**, which was a region in a wall. Each door now has a mark
* **The party could not walk through the door.** Out of a fight, Fifth's movement came back only as a round passed, which the GM must approve, and free move, the usual way round that, sets off no trigger that has an effect. The GM carried the party in by hand. Fixed in Fifth: walking outside a fight now costs nothing and is still by the rules
* **Under "Rules take it", only the dead fought.** Fifth's monster tactics attack only with a held weapon, and the marsh-kin, the cultists and Ovin have none, so the GM runs them by hand. Fixed in Fifth: a monster with no weapon in hand attacks with its own attacks, in reach or on arriving, with a test

## What the example found

* **A door is an entity, not a wall.** Fifth's `door` type (`systems/fifth/doors.charmrpg`) is a wall rules can change: shut or open, locked, seen through or not, with Open, Shut, Pick the lock and Force on whoever stands beside it, and Unlock with its key for whoever carries one of the keys its `UNLOCKED_BY` names: a door may have several keys, and a key open several doors. The bone cage is one, so freeing Sesk is the players' to do. A first session had the GM delete the cage's wall by hand
* **A map's way out goes outside its door**, or arriving through it sets it off again (an `entry` which is taken passes over the cells of a trigger, but its own cell is used as written). Each map's trigger is on the cells beyond its door, and each `entry` is a step inside
* **Reminders want a GM**: with `gm = "auto"`, `charming-rpg check` warns that nobody will read them
