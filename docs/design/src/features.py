"""Draws the Features page of Fifth's sheet: SVG, 1920 by 1080."""

import sys

from common import (FOOT, R1, TOP, W, XP, XP_NEXT, begin, chip, diamond, e, end,
                    explain, header, heading, hit, key, link, notched, t, tip, wrap)

begin("Wren Ashdown's features, a Fifth character sheet",
      "The Features page of a design for Fifth's character sheet: what Wren has from being a high "
      "elf, a wizard and a sage, in full, with how Fifth uses each, and what level 2 will bring. "
      "Every value has a tooltip.")
header("Features")


def band(x, y, w, src, title, sub, why):
    """The head of a column: where these came from, in that source's colour."""
    with tip(why):
        e(f'<path d="M{x+10},{y} H{x+w-10} L{x+w},{y+10} V{y+64} H{x} V{y+10} Z" '
          f'class="chip {src} band {src}" style="stroke:none"/>')
        t(x + 20, y + 40, title, "title", extra=' style="font-size:28px"')
        t(x + w - 20, y + 26, sub, "tiny", "end")


def cells(x, y, w, items):
    """A row of small boxes: a value, and its name inside."""
    cw = (w - 8 * (len(items) - 1)) / len(items)
    for i, (label, value, why) in enumerate(items):
        cx = x + i * (cw + 8)
        with tip(why):
            e(f'<rect x="{cx}" y="{y}" width="{cw}" height="64" rx="6" class="slotbox"/>')
            t(cx + cw / 2, y + 36, value, "mid", "middle", extra=' style="font-size:24px"')
            t(cx + cw / 2, y + 54, label, "tiny", "middle")


def card(x, y, w, h, name, kind, desc, how, why, uses=None, action=None):
    """A feature: its name, what it is, Fifth's words for it, and how Fifth uses it."""
    with tip(why):
        e(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="8" class="slotbox"/>')
        t(x + 16, y + 30, name, "serif", extra=' style="font-size:20px;fill:var(--ink)"')
        t(x + w - 16, y + 28, kind, "tiny", "end")
        yy = y + 54
        for line in wrap(desc, int((w - 32) / 7.4), 3):
            t(x + 16, yy, line, "body")
            yy += 19
        e(f'<path d="M{x+16},{y+h-34} H{x+w-16}" class="dash"/>')
        t(x + 16, y + h - 13, how, "small")
    if uses:
        have, of, back = uses
        for i in range(of):
            diamond(x + w - 24 - i * 18, y + h - 17, 6, i < have, "pip" if i < have else "pipused")
        t(x + w - 36 - of * 18, y + h - 13, back, "small", "end")
    if action:
        label, awhy = action
        link(x + w - 16, y + h - 13, label, awhy)


# ---------------------------------------------------------------- race
AX, AW = 52, 640
heading(AX, TOP, AW, "Race")
notched(AX, R1, AW, FOOT - R1)
band(AX, R1, AW, "race", "High elf", "Race", "High elf: a race of Fifth, chosen when Wren was made.")
y = R1 + 92
with tip("Fifth's own words for the high elf."):
    for i, line in enumerate(wrap("+2 Dexterity, +1 Intelligence. Darkvision, keen senses, fey "
                                  "ancestry, trance, and a wizard cantrip.", 72)):
        t(AX + 20, y + i * 22, line, "prose", extra=' style="font-style:italic"')
y += 52
cells(AX + 20, y, AW - 40, [
    ("Dexterity", "+2", "+2 to the Dexterity score, added when Wren was finished: 14 became 16."),
    ("Intelligence", "+1", "+1 to the Intelligence score: 15 became 16."),
    ("Speed", "30 ft", "Speed 30 ft, the usual: the high elf does not change it."),
    ("Darkvision", "60 ft", "Darkvision 60 ft: dim light as bright, darkness as dim. Drawn as a "
     "sense on the map, so Wren sees what others in the dark do not.")])
y += 88
cw = AW - 40
ch = (FOOT - 20 - y - 3 * 12) / 4
cards = [
    ("Fey ancestry", "Trait", "Advantage on saves against being charmed, and magic can't put "
     "you to sleep.", "Sleep passes Wren by, in Fifth's rules.",
     "Fey ancestry: Fifth's Sleep spell leaves out any creature with it."),
    ("Trance", "Trait", "Four hours of meditation is a long rest's sleep.",
     "Words for the GM, who applies it.", "Trance: Fifth does not change the rest for it; the GM "
     "says when a long rest is done."),
    ("Keen senses", "Skill", "Trained in Perception.", "Perception +3, and passive 13.",
     "Keen senses: the high elf's skills give Perception, so it is trained, +2."),
    ("Fire Bolt", "Cantrip", "A mote of fire: a ranged spell attack, 1d10 fire damage, more at "
     "5th level.", "Cast with Intelligence: +5 to hit.", "Fire Bolt, a cantrip the high elf "
     "learns. Always ready, with no slot."),
]
for i, (name, kind, desc, how, why) in enumerate(cards):
    x = AX + 20
    yy = y + i * (ch + 12)
    card(x, yy, cw, ch, name, kind, desc, how, why,
         action=("Spells ›", "Open Spells, at Fire Bolt.") if name == "Fire Bolt" else None)

# ---------------------------------------------------------------- class and background
BX, BW = AX + AW + 20, 580
heading(BX, TOP, BW, "Class and background")
CH = 470
notched(BX, R1, BW, CH)
band(BX, R1, BW, "class", "Wizard 1", "Class", "Wizard, level 1: given by the GM, with Gain a "
     "wizard level.")
y = R1 + 84
cells(BX + 20, y, BW - 40, [
    ("Hit die", "d6", "Hit die d6: 6 hit points at 1st level, and 1d6 more at each level after, "
     "with Constitution."),
    ("Saves", "INT · WIS", "Trained in Intelligence and Wisdom saves, from the first wizard level."),
    ("Casts with", "INT", "Wizards cast with Intelligence: save DC 13, attack +5.")])
y += 84
card(BX + 20, y, BW - 40, 142, "Arcane Recovery", "Feature",
     "Once a day, on a short rest, regain spell slots worth up to half your wizard level.",
     "One 1st level slot, at level 1.", "Arcane Recovery: a feature with uses, which come back on "
     "a long rest.", uses=(1, 1, "back on a long rest"))
y += 158
card(BX + 20, y, BW - 40, 120, "Spellcasting", "Feature",
     "Prepare spells from a spellbook, as many as Intelligence + wizard level.",
     "4 prepared of 6, from 8 known.", "Spellcasting: Fifth's spells are abilities, prepared up to "
     "a limit.", action=("Spells ›", "Open Spells."))

y = R1 + CH + 14
notched(BX, y, BW, FOOT - y)
band(BX, y, BW, "background", "Sage", "Background", "Sage: a background of Fifth, chosen when "
     "Wren was made. Held in a slot, so its skills count while it is there.")
yy = y + 98
t(BX + 20, yy, "Skills", "label")
cx = BX + 20
for s in ["Arcana", "History"]:
    cx += chip(cx, yy + 10, s, "background", f"Trained in {s}, from the Sage: +5.") + 8
card(BX + 20, yy + 50, BW - 40, 120, "Researcher", "Words for the GM",
     "If you do not know something, you often know where to learn it.",
     "Part of the Sage's description; the GM applies it.",
     "Researcher: Fifth keeps it in the Sage's description, not as a rule of its own.")

# ---------------------------------------------------------------- what comes next
NX = BX + BW + 20
NW = W - 52 - NX
heading(NX, TOP, NW, "At level 2")
notched(NX, R1, NW, FOOT - R1)
y = R1 + 34
with tip(f"Experience {XP} of {XP_NEXT}: {XP_NEXT - XP} more for level 2. Then the GM gives "
         "the level, with Gain a wizard level."):
    hit(NX + 10, y - 22, NW - 20, 62)
    t(NX + 20, y, "Experience", "label")
    t(NX + NW - 20, y, f"{XP} / {XP_NEXT}", "small", "end")
    e(f'<rect x="{NX+20}" y="{y+14}" width="{NW-40}" height="8" rx="4" class="bar"/>')
    e(f'<rect x="{NX+20}" y="{y+14}" width="{(NW-40)*XP/XP_NEXT:.1f}" height="8" rx="4" '
      f'class="dial" style="fill:var(--gold);stroke:none"/>')
    t(NX + 20, y + 44, "The GM gives it, with Gain a wizard level.", "note")
e(f'<path d="M{NX+20},{y+64} H{NX+NW-20}" class="hair"/>')

yy = y + 100
t(NX + 20, yy, "It brings", "label")
gains = [("Hit points", "+1d6 + 1", "1d6, rolled, + Constitution +1."),
         ("1st level slots", "2 → 3", "From Fifth's level table: 3 slots at level 2."),
         ("Prepared", "4 → 5", "Intelligence +3 + wizard level 2."),
         ("Spellbook", "+2 spells", "Two spells copied in at each level. The GM copies them, "
          "with Copy a spell into the spellbook."),
         ("Proficiency", "+2", "Stays +2 until level 5.")]
for label, value, why in gains:
    yy += 32
    with tip(why):
        hit(NX + 10, yy - 20, NW - 20, 30)
        t(NX + 20, yy, label, "row")
        t(NX + NW - 20, yy, value, "value", "end")
        if label == "Hit points":
            explain(NX + NW - 80, yy + 4, 60)
    e(f'<path d="M{NX+20},{yy+11} H{NX+NW-20}" class="dash"/>')

yy += 46
with tip("School of Evocation: the wizard's tradition in Fifth, taken at level 2."):
    t(NX + 20, yy, "School of Evocation", "serif", extra=' style="font-size:22px;fill:var(--ink)"')
    e(f'<circle cx="{NX+NW-32}" cy="{yy-7}" r="12" class="school s-evo ring"/>')
    t(NX + NW - 32, yy - 3, "Ev", "schooltext t-evo", "middle")
yy += 16
for name, desc, how in [
        ("Evocation Savant", "Copying evocation spells takes half the gold and time.",
         "Words for the GM, when copying."),
        ("Sculpt Spells", "Allies in an evocation spell's area succeed on its save and take no "
         "damage.", "Burning Hands spares allies.")]:
    e('<g class="dimmed">')
    card(NX + 20, yy, NW - 40, 136, name, "Feature", desc, how,
         f"{name}: learnt at wizard level 2, from the School of Evocation.")
    e("</g>")
    yy += 148

yy += 10
with tip("At wizard level 3, from Fifth's level table: 900 experience."):
    t(NX + 20, yy, "Then, at level 3", "label")
e('<g class="dimmed">')
for label, value, why in [("1st level slots", "3 → 4", "4 slots of 1st level at level 3."),
                          ("2nd level slots", "— → 2", "The first 2nd level slots, for Misty "
                           "Step, Scorching Ray and the like.")]:
    yy += 30
    with tip(why):
        hit(NX + 10, yy - 20, NW - 20, 30)
        t(NX + 20, yy, label, "row")
        t(NX + NW - 20, yy, value, "value", "end")
e("</g>")

key([("pip", "Uses left"), ("pipused", "Used"), ("why", "Ask how it was worked out")],
    "Features")
sys.stdout.write(end())
