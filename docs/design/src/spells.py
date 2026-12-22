"""Draws the Spells page of Fifth's sheet: SVG, 1920 by 1080."""

import sys

from common import (FOOT, R1, TOP, W, begin, button, compact, diamond, e, end, explain, header,
                    heading, hit, key, link, notched, t, tip, wrap)

SCHOOLS = {"abj": "Abjuration", "con": "Conjuration", "div": "Divination", "enc": "Enchantment",
           "evo": "Evocation"}
ABBR = {"abj": "Ab", "con": "Co", "div": "Di", "enc": "En", "evo": "Ev"}

# name, school, state, roll, tags, source, what it does (Fifth's own description), roll's tooltip
CANTRIPS = [
    ("Fire Bolt", "evo", "always", "+5 hit", "", "race",
     "A mote of fire: a ranged spell attack, 1d10 fire damage, more at 5th level.",
     "Spell attack +5: Intelligence +3 + proficiency +2."),
    ("Ray of Frost", "evo", "always", "+5 hit", "", None,
     "A ranged spell attack, 1d8 cold damage, and 10 feet less speed until your next turn.",
     "Spell attack +5: Intelligence +3 + proficiency +2."),
]
FIRST = [
    ("Magic Missile", "evo", "prepared", "Hits", "", None,
     "Three darts, each 1d4 + 1 force damage, which always hit.",
     "No attack roll and no save: each dart hits."),
    ("Shield", "abj", "prepared", "—", "Reaction", None,
     "A reaction to being hit: +5 AC until your next turn, against that attack too.",
     "No roll."),
    ("Sleep", "enc", "prepared", "5d8 HP", "", None,
     "5d8 hit points of creatures in a 20-foot radius fall asleep, weakest first.",
     "Roll 5d8: creatures fall asleep, weakest first, until the total is spent. No save."),
    ("Detect Magic", "div", "prepared", "—", "Ritual · Concentration", None,
     "Concentration, 10 minutes: sense magic within 30 feet. A ritual.", "No roll."),
    ("Mage Armor", "abj", "book", "—", "", None,
     "A creature in no armour has AC 13 + its Dexterity modifier for 8 hours.", "No roll."),
    ("Burning Hands", "evo", "book", "DC 13 Dex", "", None,
     "A 15-foot cone of flame: a Dexterity save, 3d6 fire damage, half on a success.",
     "Save DC 13: 8 + Intelligence +3 + proficiency +2. Each creature in the cone rolls."),
]
SECOND = [
    ("Misty Step", "con", "later", "—", "Bonus action", None,
     "A bonus action: teleport up to 30 feet to a place you can see.", "No roll."),
    ("Scorching Ray", "evo", "later", "+5 hit", "", None,
     "Three rays, each a ranged spell attack for 2d6 fire damage.",
     "Spell attack +5, for each ray."),
    ("Hold Person", "enc", "later", "DC 13 Wis", "Concentration", None,
     "Concentration: a humanoid makes a Wisdom save or is paralyzed, saving again at the end "
     "of each of its turns.", "Save DC 13."),
]


def school(cx, cy, k, r=11, size=None):
    e(f'<circle cx="{cx}" cy="{cy}" r="{r}" class="school s-{k} ring"/>')
    extra = f' font-size="{size}"' if size else ""
    t(cx, cy + (size or 10.5) * 0.36, ABBR[k], f"schooltext t-{k}", "middle", extra=extra)


begin("Wren Ashdown's spells, a Fifth character sheet",
      "The Spells page of a design for Fifth's character sheet: how Wren casts, the spellbook by "
      "level with what each spell does, and the spell chosen, in full. Every value has a tooltip.")
header("Spells")

# ---------------------------------------------------------------- casting
LX, LW = 52, 330
heading(LX, TOP, LW, "Casting")
notched(LX, R1, LW, FOOT - R1)
y = R1
cw = (LW - 40 - 16) / 3
for i, (label, value, why) in enumerate([
        ("Ability", "INT", "Wizards cast with Intelligence."),
        ("Save DC", "13", "Spell save DC 13: 8 + Intelligence +3 + proficiency +2."),
        ("Attack", "+5", "Spell attack +5: Intelligence +3 + proficiency +2.")]):
    x = LX + 20 + i * (cw + 8)
    with tip(why):
        e(f'<rect x="{x}" y="{y+18}" width="{cw}" height="72" rx="6" class="slotbox"/>')
        t(x + cw / 2, y + 58, value, "mid", "middle", extra=' font-size="28"')
        t(x + cw / 2, y + 80, label, "tiny", "middle")
        if i:
            explain(x + cw / 2 - 18, y + 64, 36)

yy = y + 124
t(LX + 20, yy, "Slots", "label")
yy += 30
with tip("1st level slots: 2 of 2. Spent to cast; back on a long rest, or one by Arcane Recovery."):
    hit(LX + 10, yy - 20, LW - 20, 28)
    t(LX + 20, yy, "1st", "row")
    for i in range(2):
        x = LX + 74 + i * 26
        e(f'<path d="M{x},{yy-5} L{x+9},{yy-14} L{x+18},{yy-5} L{x+9},{yy+4} Z" class="pip"/>')
    t(LX + LW - 20, yy, "2 of 2", "small", "end")
yy += 30
with tip("2nd level slots: none until wizard level 3."):
    hit(LX + 10, yy - 20, LW - 20, 28)
    t(LX + 20, yy, "2nd", "row quiet")
    t(LX + 74, yy, "From level 3", "note")
e(f'<path d="M{LX+20},{yy+20} H{LX+LW-20}" class="hair"/>')

yy += 52
with tip("Prepared 4 of 4: Intelligence +3 + wizard level 1. Choose again after a long rest; "
         "cantrips are always ready and do not count."):
    hit(LX + 10, yy - 20, LW - 20, 76)
    t(LX + 20, yy, "Prepared", "label")
    t(LX + LW - 20, yy, "4 of 4", "small", "end")
    for i in range(4):
        diamond(LX + 30 + i * 24, yy + 24, 7, True)
    t(LX + 20, yy + 52, "Choose again after a long rest.", "note")
e(f'<path d="M{LX+20},{yy+70} H{LX+LW-20}" class="hair"/>')

yy += 100
with tip("Arcane Recovery: once a day, after a short rest, regain slots totalling half your "
         "wizard level, rounded up: one 1st level slot. Unused today."):
    hit(LX + 10, yy - 20, LW - 20, 76)
    t(LX + 20, yy, "Arcane Recovery", "label")
    t(LX + LW - 20, yy, "1 of 1", "small", "end")
    e(f'<path d="M{LX+22},{yy+24} L{LX+30},{yy+16} L{LX+38},{yy+24} L{LX+30},{yy+32} Z" class="pip"/>')
    t(LX + 48, yy + 29, "One slot back, after a short rest", "note")
e(f'<path d="M{LX+20},{yy+50} H{LX+LW-20}" class="hair"/>')

yy += 80
with tip("The spellbook: 6 spells of 1st level, and 2 cantrips Wren knows. A wizard adds two "
         "spells to it at each level."):
    hit(LX + 10, yy - 20, LW - 20, 56)
    t(LX + 20, yy, "Spellbook", "label")
    t(LX + 20, yy + 26, "6 spells, 2 cantrips", "body")
    t(LX + LW - 20, yy + 26, "+2 at level 2", "small", "end")
e(f'<path d="M{LX+20},{yy+46} H{LX+LW-20}" class="hair"/>')

yy += 76
t(LX + 20, yy, "Schools", "label")
counts = {"abj": 2, "con": 0, "div": 1, "enc": 1, "evo": 4}
about = {"abj": "Protection and wards.", "con": "Bringing and sending, across space.",
         "div": "Knowing what is hidden.", "enc": "Minds and wills.",
         "evo": "Raw energy: fire, cold, force."}
for k, name in SCHOOLS.items():
    yy += 32
    with tip(f"{name}: {about[k]} {counts[k]} in the spellbook."):
        hit(LX + 10, yy - 20, LW - 20, 30)
        school(LX + 32, yy - 5, k)
        t(LX + 52, yy, name, "row" if counts[k] else "row quiet")
        t(LX + LW - 20, yy, counts[k] or "—", "small", "end")

yy += 40
e(f'<path d="M{LX+20},{yy-12} H{LX+LW-20}" class="hair"/>')
yy += 20
with tip("Focus: none held, so spells with material components need them to hand. An arcane "
         "focus, held in the Focus slot, takes their place."):
    hit(LX + 10, yy - 20, LW - 20, 56)
    t(LX + 20, yy, "Focus", "label")
    t(LX + 20, yy + 26, "None held", "body")
    t(LX + LW - 20, yy + 26, "Components needed", "small", "end")

# ---------------------------------------------------------------- the spellbook
MX, MW = 402, 900
heading(MX, TOP, MW, "Spellbook")

# Search and filters
with tip("Search the spellbook by name, school or what a spell does."):
    e(f'<rect x="{MX}" y="{R1}" width="260" height="34" rx="17" class="field-box"/>')
    e(f'<circle cx="{MX+22}" cy="{R1+16}" r="6" class="noprof"/>')
    e(f'<path d="M{MX+26},{R1+20} L{MX+31},{R1+25}" class="noprof"/>')
    t(MX + 40, R1 + 22, "Search spells", "note")
x = MX + 280
for label, on, why in [("All", True, "Every spell Wren knows."),
                       ("Prepared", False, "Only what can be cast today, with cantrips."),
                       ("Can cast now", False, "Only what Wren has a slot and an action for now."),
                       ("Rituals", False, "Spells which can be cast as a ritual, with no slot.")]:
    w = len(label) * 7.3 + 24
    with tip(why):
        e(f'<rect x="{x}" y="{R1+5}" width="{w}" height="24" rx="12" '
          f'class="chip {"on" if on else "off"}"/>')
        t(x + w / 2, R1 + 21.5, label, f"chiptext {'on' if on else 'off'}", "middle")
    x += w + 8
t(MX + MW, R1 + 22, "8 spells · 4 prepared", "small", "end")

by = R1 + 46
notched(MX, by, MW, FOOT - by)
e(f'<path d="M{MX+10},{by} H{MX+MW-10} L{MX+MW},{by+10} V{by+32} H{MX} V{by+10} Z" '
  f'class="tablehead"/>')
C_NAME, C_SCH, C_DESC, C_ROLL, C_CAST = MX + 46, MX + 250, MX + 384, MX + 712, MX + 812
for x, label in [(C_NAME, "Spell"), (C_SCH, "School"), (C_DESC, "What it does"),
                 (C_ROLL, "Roll")]:
    t(x, by + 22, label, "label")
compact(MX + MW - 34, by + 5, "spells")

ry = by + 32


def group(label, right, why, dim=False):
    global ry
    ry += 32
    with tip(why):
        hit(MX + 8, ry - 20, MW - 16, 30)
        t(MX + 22, ry, label.upper(), "h2", extra=' font-size="12.5" letter-spacing="2.4"')
        t(MX + MW - 22, ry, right, "small", "end")
    e(f'<path d="M{MX+22},{ry+9} H{MX+MW-22}" class="rule"{' opacity="0.5"' if dim else ''}/>')
    ry += 8


def spell_row(sp, selected=False):
    global ry
    name, k, state, roll, tags, source, desc, rollwhy = sp
    top = ry
    h = 52
    if selected:
        e(f'<rect x="{MX+2}" y="{top}" width="{MW-4}" height="{h}" class="selected"/>')
        e(f'<rect x="{MX+2}" y="{top}" width="4" height="{h}" class="selbar"/>')
    dim = state == "later"
    if dim:
        e('<g class="dimmed">')
    base = top + 22
    mark = {"always": ("Always ready: a cantrip, cast with no slot.", "always"),
            "prepared": ("Prepared: ready to cast today.", "prof"),
            "book": ("In the spellbook, not prepared. Prepare it after a long rest.", "noprof"),
            "later": ("Not in the spellbook. A wizard can learn it from level 3.", "noprof")}
    why, cls = mark[state]
    with tip(why):
        hit(MX + 8, top + 4, 30, h - 8)
        diamond(MX + 24, base - 5, 6, state != "book", cls)
    level = "Cantrip" if state == "always" else ("1st level" if sp in FIRST else "2nd level")
    with tip(f"{name}: {level} {SCHOOLS[k].lower()}. {desc}"):
        hit(C_NAME - 6, top + 4, C_SCH - C_NAME - 4, h - 8)
        t(C_NAME, base, name, "row bold")
        sub = tags
        x = C_NAME
        if source:
            w = 52
            e(f'<rect x="{x}" y="{base+6}" width="{w}" height="17" rx="8.5" class="chip {source}"/>')
            t(x + w / 2, base + 18.5, "Race", f"chiptext {source}", "middle",
              extra=' style="font-size:10.5px"')
            x += w + 6
            sub = "High elf"
        if sub:
            t(x, base + 18, sub, "small")
    with tip(f"{SCHOOLS[k]}: {about[k]}"):
        hit(C_SCH - 6, top + 4, C_DESC - C_SCH - 4, h - 8)
        school(C_SCH + 10, base - 5, k)
        t(C_SCH + 28, base, SCHOOLS[k], "row")
    with tip(desc):
        hit(C_DESC - 6, top + 4, C_ROLL - C_DESC - 4, h - 8)
        for i, line in enumerate(wrap(desc, 47)):
            t(C_DESC, base + i * 17, line, "desc")
    with tip(rollwhy):
        hit(C_ROLL - 6, top + 4, C_CAST - C_ROLL - 4, h - 8)
        t(C_ROLL, base, roll, "value" if roll != "—" else "note", extra=' font-size="15"')
        if "+" in roll or "DC" in roll:
            explain(C_ROLL, base + 4, len(roll) * 7.6)
    if state in ("always", "prepared"):
        cost = "no slot" if state == "always" else "a 1st level slot (2 left)"
        when = "as a reaction, when Wren is hit" if "Reaction" in tags else "with Wren's action"
        button(C_CAST, top + 11, 72, "Cast", f"Cast {name} {when}, for {cost}. Opens it on the "
               "play page, to choose a target.", primary=False)
    elif state == "book":
        button(C_CAST, top + 11, 72, "Prepare", f"Prepare {name}: after a long rest. Prepared "
               "4 of 4, so unprepare one first.", off=True)
    else:
        with tip("Wizard level 3 brings 2nd level slots, and two new spells to choose."):
            t(C_CAST + 36, base, "Level 3", "small", "middle")
    if dim:
        e("</g>")
    ry += h
    e(f'<path d="M{MX+22},{ry} H{MX+MW-22}" class="dash"/>')


group("Cantrips", "Always ready · no slot", "Cantrips: cast as often as wanted, with no slot.")
for sp in CANTRIPS:
    spell_row(sp)
group("1st level", "2 of 2 slots · 4 prepared", "1st level spells: each cast spends a 1st level "
      "slot. Wren prepares 4 of the 6 in the spellbook.")
for sp in FIRST:
    spell_row(sp, selected=sp[0] == "Magic Missile")
group("2nd level", "From wizard level 3", "2nd level spells: Wren has no slots for them yet. "
      "These are some a wizard can learn then.", dim=True)
for sp in SECOND:
    spell_row(sp)

# ---------------------------------------------------------------- the spell chosen
RX = MX + MW + 20
RW = W - 52 - RX
heading(RX, TOP, RW, "Chosen")
notched(RX, R1, RW, FOOT - R1)
y = R1
with tip("Evocation: raw energy, such as fire, cold and force."):
    e(f'<circle cx="{RX+52}" cy="{y+58}" r="32" class="school s-evo ring"/>')
    e(f'<circle cx="{RX+52}" cy="{y+58}" r="26" class="school s-evo" '
      f'style="fill:none" stroke-dasharray="1 3"/>')
    t(RX + 52, y + 66, "Ev", "schooltext t-evo", "middle", extra=' style="font-size:22px"')
t(RX + 100, y + 60, "Magic Missile", "title")
t(RX + 101, y + 84, "1st level evocation · Wizard", "note")
cx = RX + 20
y2 = y + 112
with tip("Prepared: Wren can cast it today."):
    e(f'<rect x="{cx}" y="{y2}" width="86" height="22" rx="11" class="chip on"/>')
    t(cx + 43, y2 + 15.5, "Prepared", "chiptext on", "middle")
with tip("Wren has it in the spellbook, so it can be prepared after any long rest."):
    e(f'<rect x="{cx+94}" y="{y2}" width="112" height="22" rx="11" class="chip off"/>')
    t(cx + 150, y2 + 15.5, "In spellbook", "chiptext off", "middle")
e(f'<path d="M{RX+20},{y2+42} H{RX+RW-20}" class="hair"/>')

yy = y2 + 76
for line in wrap("Three darts, each 1d4 + 1 force damage, which always hit.", 48):
    t(RX + 20, yy, line, "prose", extra=' font-size="18"')
    yy += 26

# What it rolls: a card for each dart
yy += 18
t(RX + 20, yy, "What it rolls", "label")
yy += 14
dw = (RW - 40 - 24) / 3
for i in range(3):
    x = RX + 20 + i * (dw + 12)
    with tip(f"Dart {i+1}: roll 1d4, add 1. Force damage. No attack roll and no save: it hits."):
        e(f'<rect x="{x}" y="{yy}" width="{dw}" height="86" rx="8" class="slotbox"/>')
        # A d4, drawn as a triangle with its middle edge
        mx, my = x + 34, yy + 44
        e(f'<path d="M{mx},{my-18} L{mx+17},{my+12} L{mx-17},{my+12} Z" class="shield" '
          f'style="stroke-width:1.5"/>')
        t(mx, my + 6, "4", "small", "middle", extra=' font-weight="700"')
        t(x + 62, yy + 40, "1d4 + 1", "value")
        t(x + 62, yy + 60, "force", "small")
        t(x + 12, yy + 78, f"Dart {i+1}", "tiny")
yy += 86 + 18
with tip("Total: 3d4 + 3 force, from 6 to 15."):
    hit(RX + 14, yy - 4, RW - 28, 28)
    t(RX + 20, yy + 16, "Together", "note")
    t(RX + RW - 20, yy + 16, "3d4 + 3 force, 6 to 15", "value", "end", extra=' font-size="15"')
e(f'<path d="M{RX+20},{yy+38} H{RX+RW-20}" class="hair"/>')

# What it costs
yy += 70
rows = [("Cast with", "An action", "Casting uses Wren's action this turn."),
        ("Spends", "One 1st level slot", "Each cast spends a 1st level slot: 2 now, 1 after."),
        ("At a higher level", "Not yet in Fifth", "A spell is cast at its own level: Fifth has no "
         "upcasting yet, as an action's target takes its one input.")]
for label, value, why in rows:
    with tip(why):
        hit(RX + 14, yy - 20, RW - 28, 30)
        t(RX + 20, yy, label, "row quiet")
        t(RX + RW - 20, yy, value, "row bold", "end")
        if label == "Spends":
            for i in range(2):
                x = RX + RW - 190 + i * 20
                e(f'<path d="M{x},{yy-5} L{x+7},{yy-12} L{x+14},{yy-5} L{x+7},{yy+2} Z" '
                  f'class="{"pip" if i == 0 else "pipused"}"/>')
    e(f'<path d="M{RX+20},{yy+11} H{RX+RW-20}" class="dash"/>')
    yy += 36

with tip("From the Timeline: when Wren last cast it in this world."):
    t(RX + 20, yy + 14, "Not cast yet in The Crypt", "note")

yy += 56
t(RX + 20, yy, "Wren's notes", "label")
with tip("Notes on this spell, Wren's own. Only the player and the GM see them."):
    hit(RX + 14, yy + 6, RW - 28, 120)
    t(RX + 20, yy + 34, "Good against the crypt's bats: one dart each.", "body",
      extra=' font-style="italic"')
    for i in range(4):
        e(f'<path d="M{RX+20},{yy + 42 + i*30} H{RX+RW-20}" class="hair"/>')

# What can be done with it
bb = FOOT - 56
button(RX + 20, bb, 210, "Cast Magic Missile", "Cast it now, with Wren's action and a 1st level "
       "slot. Opens it on the play page, to choose the targets.", primary=True)
button(RX + 242, bb, 120, "Unprepare", "Unprepare Magic Missile: only after a long rest, to "
       "prepare another in its place.")
link(RX + RW - 20, bb + 20, "Explain ›", "How Wren's numbers for this spell were worked out.")

key([("trained", "Prepared"), ("untrained", "In the spellbook"), ("always", "Always ready"),
     ("why", "Ask how it was worked out")], "Spells")
sys.stdout.write(end())
