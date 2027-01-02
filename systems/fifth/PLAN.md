# Fifth: what it covers, where it differs, and what is left

Fifth is a game system for Charming, compatible with fifth edition and built
from the System Reference Document 5.2.1 (the SRD). This page says what of
the SRD Fifth has, the choices it makes where the SRD is silent or Fifth
plays a rule differently, and what is still to do. `NOTICE.md` has the
SRD's attribution, and `SRD_LICENCE.md` what the licence asks and every
place Fifth went outside it.

Fifth is on the SRD's side. Where it differs from the SRD, the SRD is
right, and the difference is a gap to close, even when it is listed here as
a choice (see AGENTS.md).

## What Fifth covers

The counts are rows and definitions in the files of `systems/fifth/`.

The `.charmrpg` files are in `systems/fifth/` itself. The 74 tables they read
(`source = "spells/spells.csv"`, a path from that folder) are in folders by
subject, as Pipsqueak's are in Charming: `classes/` holds the twelve classes,
their subclasses and their features, options, invocations and metamagic;
`character/` the species, lineages, skills, general feats and levels;
`spells/` the spells, cantrips and everything which casts them; `monsters/`
the stat blocks and their attacks, powers and spells; `items/` the weapons,
armour, masteries and magic items; `hazards/` the traps and poisons; and
`tables/` the random tables the GM rolls on (the trinkets). Names below say
the file alone, `spells.csv` for `spells/spells.csv`.

* **Classes:** all twelve, to 20th level, each with the SRD's one subclass:
  barbarian (Path of the Berserker), bard (College of Lore), cleric (Life
  Domain), druid (Circle of the Land), fighter (Champion), monk (Warrior of
  the Open Hand), paladin (Oath of Devotion), ranger (Hunter), rogue
  (Thief), sorcerer (Draconic Sorcery), warlock (Fiend Patron) and wizard
  (Evoker). Each has a table of levels (`fighter.csv` and so on) and
  features in `class_features.csv` and `features.csv`. Multiclassing, with
  its prerequisites and the proficiencies a second class gives, is built
* **Species:** the nine, with their 24 lineages, ancestries and legacies
  (`species.csv`, `lineages.csv`)
* **Backgrounds:** the four, each raising three abilities, with an Origin
  feat, a tool and a kit or 50 GP (`backgrounds.charmrpg`)
* **Feats:** the four Origin feats (`feats.charmrpg`), and the general
  feats, fighting styles and Epic Boons in `general_feats.csv` (58 rows, as
  a feat raising one of two scores is a row for each)
* **Spells:** 312 levelled spells (`spells.csv`) and 27 cantrips (11 in
  `cantrips.csv`, 16 written by hand), with their lists, schools, headers
  and upcasting dice
* **Monsters:** 328 stat blocks (`monsters.csv`), with their attacks,
  Multiattack, recharges, areas, traits, spells and legendary actions in
  the `monster_*.csv` files
* **Equipment:** 40 weapons and 12 armours, with their properties and
  Weapon Mastery (`weapons.csv`, `armour.csv`, `masteries.csv`), gear,
  tools, kits, mounts and trinkets (100 rows)
* **Magic items:** 204 in `magic_items.csv`, and the +1 to +3 weapons
  (114 rows), armour (36) and shields, and the special magic weapons (342
  rows), armour (61) and shields (6), one for each kind of weapon or armour
  the SRD allows
* **The rest of the rules:** conditions, actions, rests, death, the XP
  budget, travel on a map of hexes, falling, cover, jumping, extreme
  weather, 14 poisons, 6 traps, crafting and the Gameplay Toolbox's
  mental stress and Malice
* **Scenarios** (`scenarios/`): The Crypt, a short first fight, and The
  Drowned Temple, a fen adventure for four 3rd-level characters

### What the rules play

Charming's rules play a rule when Fifth has written it as one. Otherwise
Fifth shows the SRD's text, spends the action, slot or use, and leaves the
effect to the GM, who has a command or an edit for it. Roughly:

* **Played:** the core rules (d20 Tests, advantage, damage types,
  resistance, temporary hit points, death saves, concentration, Initiative,
  grapple, shove, hide, cover, opportunity attacks); every class's hit
  points, proficiencies, slots and spell lists; most of the first features
  of each class, and their well-known later ones (Rage, Extra Attack, Sneak
  Attack, Smite, Wild Shape, Metamagic and the like); all of Weapon Mastery;
  all monsters' attacks, Multiattack and recharges;
  Magic Resistance, Legendary Resistance, Pack Tactics, Regeneration and
  Flyby; about 40% of spells (the five patterns for attacks, saves,
  areas and healing, and many written by hand, with zones, walls, summons
  and hazards on the map); and the magic items which add to AC, saves or
  scores, or give resistance or immunity
* **Said and left to the GM:** the other spells (183 levelled spells and 9
  cantrips in `spell_gm.csv` and `cantrip_gm.csv`, and most of the spells
  in monsters' stat blocks), most monster traits and powers outside
  attacks, most magic items, and the class features listed under "What is
  not yet built". Some stay the GM's by design: illusions, divination,
  Wish, and what the story decides

## Where Fifth differs from the SRD, or fills it in

Where the SRD leaves a rule to the GM, Fifth may decide it in its own words.
Where Fifth plays a rule more simply than the SRD does, that is a known
difference and a gap to close. Each is listed once.

### Where the SRD is silent and Fifth decides

* **Rings:** the SRD says only that a ring goes "on a finger", so Fifth sets
  no limit of two. Attunement, three items at most, limits the rings which
  do anything
* **An item attuned by the GM:** one the GM or a scenario made attuned by
  hand names no creature, so it is its holder's, whoever holds it, and the
  24 hours more than 100 feet away (Ending Attunement) are not counted for
  it: the GM ends it. For one attuned by an action, a GM's edit sets nothing
  off, so an item the GM moves far, or a creature the GM moves away from it,
  has its day counted from the next round passing
* **Spell Scroll price:** a Spell Scroll costs 30 GP, the SRD's price of a
  cantrip's. A scroll does not know its spell's level, so it takes the
  least of its kinds. An item whose rarity varies costs its least costly
  kind. The +1 to +3 weapons and armour cost their rarity's value plus the
  base item's cost, as Magic Item Rarities and Values says
* **Special magic weapons and armour:** one is made for each weapon or
  armour its header allows, e.g. "Vicious Weapon (Longsword)", so each is
  wielded or worn as its kind is
* **Sight across a region** is 12 miles by default (`SIGHT_MILES`); the SRD
  gives no figure
* **Numbers a stat block leaves out:** an acolyte's Sanctuary
  DC is 12, and a brass dragon's Scorching Ray +8 and +12, each worked out
  from the DC as Spell Attack gives
* **A thing a spell puts on the map** is on its caster's side
* **Heroic Inspiration** is given by the GM's command or a human's Long
  Rest, and offered when the character's own d20 test fails
* **Tell the player the DC:** the SRD says only that the GM sets a DC, so
  telling is the default and the GM may keep it back
* **A rest takes its hours:** a Short Rest asks the GM for 1 hour and a Long
  Rest for 8, and what a rest gives back comes at its end. A player's Long
  Rest is unavailable within 16 hours of the last, and the GM's command
  still starts one
* **A monster the rules play** attacks the first way its Multiattack allows
  from where it stands, each attack at the nearest foe in reach. It moves
  before its first attack, not between

### Where Fifth plays a rule differently, or less than the SRD

* **Guidance** gives its 1d4 to all ability checks, not one chosen skill's,
  as a check has no tag for each skill
* **Sleep:** the caster's concentration ending does not wake a sleeper.
  Fifth plays the SRD's two stages (drowsy, then asleep) with a save each
* **Color Spray** blinds for 2 rounds, for "until the end of your next
  turn"
* **Confusion** uses a status of Fifth's own, `confused`, for its table of
  behaviours
* **Sanctuary:** an attacker whose save fails loses the attack. The SRD
  also lets it choose a new target. An area is not asked, as the SRD says
* **Spirit Guardians:** the caster's allies are those designated. Halving
  movement already spent this turn is the GM's
* **Spells and slots in a turn:** one spell with a slot a turn is held for
  every caster. A reaction spell is not checked, as it is cast on another's
  turn. Cantrips and spells cast with no slot are not held
* **Armor Training:** armour without training gives Disadvantage and no
  spells, but a shield worn untrained still gives its AC, and Initiative,
  which reads no flags, and a wand's spells are not held to it
* **Hide:** needs Heavy Obscurity or Three-Quarters or Total Cover, which
  the GM judges, as the map cannot tell
* **Total Cover:** a wall or a shut door stops an attack made with a weapon,
  an Unarmed Strike or a monster's own attack. What can be seen through but
  not passed, as glass or a Wall of Force, does not, as bars do not, and is
  the GM's. Spells ask for sight or for distance alone, not for a clear path
* **Conditions:** Frightened's not moving closer, Prone's 5 feet to stand
  up (melee and ranged stand in for it), and a grappler dragging, are the
  GM's
* **Ready:** the action held is one which can be taken now, with every
  input. A circumstance in the player's own words, a readied spell, and a
  creature not yet there are not built
* **Heroic Inspiration** does not offer a reroll of damage dice
* **Prepared spells after a Long Rest:** a paladin or a ranger changes one
  only for another they know. One for a spell new to them is the GM's, but at
  a level which gives them a spell they had chosen
* **Weapon Mastery:** changing a mastery after a Long Rest is the GM's
* **Wild Shape:** known forms, better skills and saves, and gear are the
  GM's
* **Magic Initiate and lineage spells** are cast once a Long Rest with no
  slot, and also with slots. The same spell from two sources is two
  abilities, each cast its own way. Signature Spells and Spell Mastery are
  not played
* **Long Rest:** one interrupted by a fight, a spell with a slot or damage
  stops, and an hour of it gives a Short Rest's benefits. Other
  interruptions are the GM's, by command
* **Circle of the Land:** Natural Recovery's free cast is not built, as the
  Circle spells it casts are not played
* **A creature's size on a map** is its space, Large 2 by 2 squares, Huge 3 by
  3 and Gargantuan 4 by 4, and one square for the rest. Squeezing through an
  opening for one a size smaller, as Difficult Terrain, and moving through the
  space of a creature Tiny, or two sizes larger or smaller, are the GM's
* **A goliath's Large Form** is text only. The size change is the GM's
* **Skilled** offers skills, not tools, and a soldier's gaming set is a
  proficiency, not an item in the kit
* **A monster's Multiattack** does not use a power in place of an attack
  unless its stat block says so (`REPLACES_ATTACK`). A hydra's "as many
  Bite attacks as it has heads" is five, as Fifth does not count heads.
  What it uses beside its attacks, as a vampire's Bite, is the GM's to take
  for a monster the rules play
* **Starting above 1st level:** the SRD's Starting Equipment at Higher
  Levels is a guide for the GM, so it stays the GM's, with gold and items
  by GM edits
* **Spells as a monster casts them:** a spell the rules play for a
  character is played for a monster with its stat block's DC and attack
  bonus. The rest the GM applies, and most past CR 8 are not played
* **Alignment** is chosen, with the SRD's summaries, and nothing reads it

### Words of Fifth's own

Some of what Fifth says is its own, and not the SRD's: a class's first
line and an option's help for a newcomer, the sheet, creation's steps and
words, the monsters' tactics, the language descriptions, and the messages
the rules write while playing. `SRD_LICENCE.md` records the SRD's text and
what Fifth adds.

## What is not yet built

Each of these is text on the sheet or in the Log, with the action and uses
spent, and the effect left to the GM.

**Class features**
* Brutal Strike and the Berserker's later features; the Bard's features past
  Bardic Inspiration, Font of Inspiration and Jack of All Trades; the Land's
  later features and Wild Companion; Hunter's options; Pact Magic's extras and
  most Eldritch Invocations (only Agonizing Blast and the cantrip ones are
  played); capstones
* Metamagic: Extended, Subtle and Twinned spend their points for the GM,
  as Careful and Transmuted do on a spell cast for the GM. Careful is also
  left to the GM on a later bolt of Call Lightning and on a dragon's breath,
  and is not offered on a save of chosen targets, as Hold Person's, on Ice
  Knife's burst, or on the walls, hazards and places the rules play.
  Transmuted is not offered on Produce Flame's hurl, Flame Blade's strikes,
  Dragon's Breath (its type is chosen as it is cast), or on those walls,
  hazards and places, as Wall of Fire. Empowered Spell is not offered on
  Sorcerous Burst's d8s, and does not offer the dice other things add to a
  spell's damage, as Hex's; its choice does not say each die's damage type.
  Quickened, Distant, Heightened, Seeking, Careful, Empowered and Transmuted
  are played
* Tactical Mind's and Remarkable Athlete's move; Fast Hands and
  Second-Story Work
* Epic Boons' benefits (the boon raises its score)
* An Origin or fighting style feat in place of a general one

**Spells and monsters**
* About 200 spells cast for the GM to apply: damage over later turns,
  spells with a choice of effects, illusions, divination, Meteor Swarm's
  four spheres, Conjure spells, and Hunger of Hadar's like. A spell cast
  for the GM spends its slot, action and concentration
* Monsters' traits other than the six above, and the powers of most stat
  blocks which are not attacks, saves by area, recharges or spells
* Charged items casting spells, and most wondrous items. The GM applies them
* Some spells the rules do not play for a monster: Telekinesis,
  Shapechange and Animate Dead as the lich and mummy lord cast them
* Finger of Death's Zombie: the damage is played, for a character and a
  monster alike, and a Humanoid it kills leaves the GM a reminder that it
  rises at the start of the caster's next turn and follows its caster's
  orders, as a monster cannot command what it raises in the rules
* A Giant Insect's Wasp Fly Speed and Climb, the Giant Fly and the Avatar
  of Death (no rows)

**The rest of the rules**
* Swimming and burrowing on a map: a Swim and a Burrow Speed are shown
  beside its Speed, a monster's and Roving's, and the GM moves the token.
  What a spell, an invocation or a magic item gives of either is in its text
* Tremorsense, which is shown and finds nothing on a map: what touches the
  same surface is the GM's to say. So are Truesight's illusions, changed
  shapes and Ethereal Plane, a devil's Darkvision in magical Darkness, and
  the senses a spell or a trait gives for a time: See Invisibility, True
  Seeing and a dwarf's Stonecunning
* The space of a foe one may move through, by its size or as it is
  Incapacitated, costs no more than any other, where the rules call it
  Difficult Terrain
* Mounted combat, fighting underwater, and Light Obscurement. The GM
  applies them with conditions, checks and the map's terrain
* A Stable creature's 1 Hit Point after 1d4 hours. The GM gives it
* What most adventuring gear does beside being carried: Caltrops, Ball
  Bearings and a Hunting Trap set, Manacles and a Chain, Antitoxin and Basic
  Poison. Each says its rule, and the GM applies it. A Candle, a Torch, a Lamp
  and a Hooded Lantern are lit and shed their light (`lights.charmrpg`), but a
  Bullseye Lantern's is a Cone, and a token sheds light in a circle alone. The
  light of one dropped, that a lit one is held, and so takes a hand, and a
  Torch's attack, are the GM's. Acid, Alchemist's Fire, Holy Water, a Net and
  Oil are thrown at a creature (`thrown_gear.charmrpg`); thrown at an object,
  and destroying a Net, are the GM's. Oil is poured out and set alight with a
  Tinderbox (`oil.charmrpg`); other fire lighting it is the GM's. What a
  container holds, and the focus a spell asks for, are not checked
* Curses and Influence's attitudes
* The Toolbox's magical contagions (Cackle Fever, Sewer Plague and Sight
  Rot), thin ice, high altitude, heavy precipitation, strong wind (only as
  a spell's), and vehicles
* Travel: Slower Travelers, mounts' doubled pace for an hour, Special
  Movement, waterborne travel, and a pace's Disadvantage on a passive
  Perception. The pace's effects follow the pace the terrain allows, not
  the one chosen, and `travelling` ends as the party stops, not at a Long
  Rest. The command `travel` stays, for a journey with no map
* A target left out of a healing spell for being too far says nothing

## Limits of Charming's language

These are limits Fifth lives with, which Charming tracks. A change in
Charming moves each one here.

* **Reactions of creatures nobody plays** are taken by the rules at once, if
  the reaction says `unplayed = true`, or not at all. The GM is not asked
  for a creature no seat plays, as a player is. So an NPC bard never cuts a
  roll with Cutting Words, and the GM has an edit after the fact. See
  [Reactions for creatures nobody plays](https://github.com/charming-rpg/charming-rpg/blob/trunk/docs/engine/turns.md)
  and [The GM asked about a reaction of a creature nobody plays](https://github.com/charming-rpg/charming-rpg/blob/trunk/BACKLOG.md)
* **Interrupting is not built.** An opportunity attack comes after the
  step which left reach, not before, and a reaction to a trigger cannot
  stop it. See [Reactions](https://github.com/charming-rpg/charming-rpg/blob/trunk/docs/dsl/rolls.md),
  where `timing = "before"` is not built
* **A step cannot choose into a set attribute**, only into a slot or
  container, or learn. So skills are 18 definitions to choose from
  (see [Choice processes](https://github.com/charming-rpg/charming-rpg/blob/trunk/docs/dsl/choice-processes.md))
* **Small limits:** a built-in `description` cannot be set from a table
  column (trinkets use an attribute, `TRINKET`), multi-line expressions
  need brackets, and a `list` block in a panel takes its label as its
  name. These are not tracked as built in Charming's documents

## Recipes

Fifth's recipes (see Recipes in Charming's `docs/dsl/recipes.md`) are in
`recipes.charmrpg`, each in Fifth's own terms. The page asks their
questions and writes what they make, and knows none of it. Each is answered
with real answers, written into The Crypt, loaded and played in
`tests/fifth_recipes.rs`.

* **A trap** (`trap`): an area, hidden, with a trap of the Toolbox's on it.
  It emits `trap_sprung` on whoever enters, and can be found and disarmed,
  as The Crypt's pit is. Its questions: name, save (STR, DEX or CON), DC,
  damage dice and type, whether it knocks prone, its DC to find and
  whether a Search (Perception) or a Study (Investigation) finds it, its DC
  to disarm with thieves' tools (0 for one made safe with no check), and
  whether it resets
* **A locked door** (`locked_door`): a door of Fifth's (`doors.charmrpg`)
  along a line, shut and locked, with its Lock DC and Force DC (15 each),
  and whether it can be seen through
* **A locked door and its key** (`door_and_key`): the door above, and a key,
  an item of gear named by the GM, lying at a cell of a map. The door names
  it in its `UNLOCKED_BY`. Whoever carries one of a door's keys unlocks it
  and locks it again, an object interaction, and Pick up takes it from
  within 5 feet. A door may have several keys and a key open several doors
* **A locked door, its key carried** (`door_and_carried_key`): the same,
  with its key in the pack of one of the scenario's creatures, taken with
  Take something from once they are dead or Unconscious, or given. A
  creature of an encounter is not an entity until the encounter starts, so
  it cannot be chosen
* **A door** (`door`): not locked, with no Lock DC. Its Force DC is 0 unless
  asked for, and it may be stuck shut (`STUCK`), so Open is not offered and
  Force is the way through. It is a recipe of its own, as a recipe cannot
  choose a DC by a yes or no
* **Someone to meet** (`someone`): an entity of a monster's definition at a
  point, on a side (neutral, monsters or party), with a `remind` trigger
  for the GM in a circle of 10 feet. It does not follow the person, and
  reminds the GM once, whoever comes first
* **A way on** (`way_on`): an area someone stops on, and the place it leads
  to, as the temple's stair does. The place needs an `entry` for it

## Creation

`creation.charmrpg` follows SRD 5.2.1's five steps of making a character,
and a character made at a higher level is made a level at a time.

* **Class:** its first level's choices, a cleric's Divine Order and a
  druid's Primal Order, shown among the features on the sheet. A class
  taken later gives what Multiclassing says. To take a class a character
  needs 13 in its primary ability, or in each where the SRD says "and"
  (`PRIME_ALL`: monk, paladin, ranger), and the Class step says why one
  cannot be taken, naming the short score
* **Species and lineage, background** with its three increases, Origin feat,
  tool and kit or 50 GP. An Acolyte's feat is Magic Initiate (Cleric) and a
  Sage's Magic Initiate (Wizard), and the steps read the spell list from the
  feat
* **Ability scores:** the standard array, point buy or rolling, each its own
  step, given before the background raises them
* **Class tools:** a bard's three instruments, a monk's artisan's tool or
  instrument, all of the SRD's tools, each its own item
* **Alignment:** one of the nine, or none
* **Starting equipment:** a class's kit, A or B for a fighter, or its gold
  alone (`kits.charmrpg`), then gear bought with gold. A kit gives as many
  of each as it says. Its weapons, armour and shield cost nothing in a hand
  or worn, and are carried if not. A bard's instrument and a monk's tool
  are proficiencies, not items
* **Spells:** the steps group a choice of more than 12 by level, in the
  order first met, so `spells.csv` stays in order of spell level
* **Levelling** is an advancement beside creation, with each level a request
  to the GM, due at the experience `levels.csv` gives. Hit points are by
  average or roll, chosen at each level. A level shows the new class's choices,
  expertise, languages, spells to replace and invocations. A level's
  always-prepared subclass spells take none of the class's, and a player who
  had chosen one may have both, or change theirs for another
* **The sheet** has a Level group while a character is made or gains a
  level, with Experience, and Health and "In a fight" first, so a phone
  shows how hurt the character is

## Fifth's fields

Fifth keeps these as values in the SRD's own words, not in the text:
a spell's header (casting time, range, components with the material and its
cost, duration), a trap's (severity, levels, trigger, duration), a magic
item's rarity and attunement, and a species' creature type. A fact the
prose says as a sentence, such as a staff's charges and what returns them,
a spell's concentration and ritual, a feat's ability score increase and
repeatable, and a species' size, speed and darkvision, stays in the text
and is a value too where a card or a rule wants it. A monster's attacks and
saves repeat values the stat block already draws. A weapon's, armour's and
class's descriptions are Fifth's own words, a summary of their values.

What the character maker lists is drawn by Fifth's cards (`cards.charmrpg`):
a species, a class, a spell, a cantrip, a feat, a background and an item,
each its facts first, then its text. A species' `TRAITS` are the
definitions it grants, which its card names and whose text its `?` opens. A
background's `FEAT_NAME` is its feat's name, which `fifth_creation.rs` holds
to the feat it gives. A weapon's card says when the class is not trained
with it, and the Armour step bars armour it is not trained in.

## Rules for the work

AGENTS.md has the rules for any change. These are the ones about Fifth's
text and files.

* **The SRD's words.** Where the SRD defines a rule in prose, its
  description is the SRD's own text, word for word: every spell, monster,
  magic item, class and subclass feature, feat, species trait, background,
  condition, weapon mastery, skill, piece of gear, poison and trap. Where the
  SRD gives a thing only as a table row (weapons, armour, languages, dragon
  ancestries, a class's core traits), the description reads the table in
  Fifth's words. What is Fifth's own is in Fifth's words, and a message the
  rules write while playing is Fifth's
* **Words, not layout.** The SRD's text may be laid out to be read:
  paragraphs apart, a trait's name in `**bold.**`, lists as `- ` lines, a
  table as a pipe table, long text folded, a species' traits each a
  definition of its own. Every word must still be there (see Format
  shifting in `SRD_LICENCE.md`). Fifth's own words for a newcomer, such as
  a class's first line or an option's `help`, go beside the SRD's text,
  never in place of it
* **The SRD's header lines** (a spell's casting time, range, components and
  duration, a trap's severity, levels, trigger and duration) are values, in
  its words, and not in the text
* **The audit.** `srd_words.py` takes the marks out of each description,
  finds each sentence in the SRD, and lists what it does not find, but for
  the words which are Fifth's own, each listed in the script with why. Run
  it by hand with the SRD's text:
  `python3 -I systems/fifth/srd_words.py srd-5.2.1.txt`
* **Anything from outside the SRD** is recorded in `SRD_LICENCE.md` before it
  goes in, with why, and removed
* **A rule Fifth plays differently** is noted in a comment beside it, and
  listed above under "Where Fifth differs from the SRD, or fills it in"
* **A card's order follows a newcomer's:** ability scores before the
  background raises them, and weapons chosen before the kinds to master. A
  rule the SRD points to its table or glossary for is said where it is
  read, and listed in `srd_words.py`'s `ALLOWED`
* **Ammunition and thrown weapons** follow the SRD: each shot uses a piece,
  half of what was shot in a fight, rounded down, can be recovered, and a
  weapon thrown at a foe beyond 5 feet lands at its cell, with one more of
  its kind drawn in its place
