"""Draws the Inventory page of Fifth's sheet: SVG, 1920 by 1080."""

import sys

from common import (FOOT, R1, TOP, W, begin, button, compact, diamond, e, end, figure, header,
                    heading, hit, key, notched, t, tip, wrap)


def icon(cx, cy, kind, magic=False):
    """A small drawing of the kind of thing, in a round frame; a gold spark if it is magic."""
    e(f'<circle cx="{cx}" cy="{cy}" r="15" class="slotbox"/>')
    if kind == "blade":
        e(f'<path d="M{cx-7},{cy+7} L{cx+7},{cy-7} M{cx-8},{cy+2} L{cx-2},{cy+8}" class="steel"/>')
    elif kind == "axe":
        e(f'<path d="M{cx-7},{cy+8} L{cx+4},{cy-5}" class="steel" style="stroke-width:2"/>')
        e(f'<path d="M{cx+1},{cy-9} Q{cx+9},{cy-8} {cx+8},{cy} L{cx+3},{cy-3} Z" class="steel"/>')
    elif kind == "armour":
        e(f'<path d="M{cx-8},{cy-8} L{cx-3},{cy-9} L{cx},{cy-5} L{cx+3},{cy-9} L{cx+8},{cy-8} '
          f'L{cx+7},{cy+8} L{cx-7},{cy+8} Z" class="steel"/>')
    elif kind == "wand":
        e(f'<path d="M{cx-7},{cy+7} L{cx+4},{cy-4}" class="steel" style="stroke-width:2.2"/>')
        e(f'<path d="M{cx+6},{cy-10} L{cx+7},{cy-7} L{cx+10},{cy-6} L{cx+7},{cy-5} L{cx+6},{cy-2} '
          f'L{cx+5},{cy-5} L{cx+2},{cy-6} L{cx+5},{cy-7} Z" class="gemfill"/>')
    elif kind == "cloak":
        e(f'<path d="M{cx-3},{cy-9} Q{cx},{cy-11} {cx+3},{cy-9} L{cx+9},{cy+8} Q{cx},{cy+11} '
          f'{cx-9},{cy+8} Z" class="steel"/>')
    elif kind == "potion":
        e(f'<path d="M{cx-2},{cy-9} H{cx+2} V{cy-4} Q{cx+8},{cy-1} {cx+7},{cy+4} Q{cx+5},{cy+9} '
          f'{cx},{cy+9} Q{cx-5},{cy+9} {cx-7},{cy+4} Q{cx-8},{cy-1} {cx-2},{cy-4} Z" class="steel"/>')
        e(f'<path d="M{cx-6},{cy+3} H{cx+6} Q{cx+4},{cy+8} {cx},{cy+8} Q{cx-4},{cy+8} {cx-6},{cy+3} Z" '
          f'class="hp"/>')
    elif kind == "shield":
        e(f'<path d="M{cx},{cy-9} L{cx+8},{cy-6} V{cy} Q{cx+7},{cy+7} {cx},{cy+10} Q{cx-7},{cy+7} '
          f'{cx-8},{cy} V{cy-6} Z" class="steel"/>')
    elif kind == "boots":
        e(f'<path d="M{cx-5},{cy-9} H{cx+1} V{cy+3} L{cx+8},{cy+5} V{cy+8} H{cx-5} Z" class="steel"/>')
    if magic:
        x, y = cx + 11, cy - 11
        e(f'<path d="M{x},{y-5} L{x+1.5},{y-1.5} L{x+5},{y} L{x+1.5},{y+1.5} L{x},{y+5} '
          f'L{x-1.5},{y+1.5} L{x-5},{y} L{x-1.5},{y-1.5} Z" class="gemfill"/>')


begin("Wren Ashdown's inventory, a Fifth character sheet",
      "The Inventory page of a design for Fifth's character sheet: what is worn and wielded on a "
      "figure, attunement, the weight carried and the purse; everything carried, and what lies "
      "nearby; and the thing chosen, in full. Every value has a tooltip.")
header("Inventory")

# ---------------------------------------------------------------- the figure
LX, LW = 52, 330
heading(LX, TOP, LW, "Equipped")
FH = 372
notched(LX, R1, LW, FH)
figure(LX, LW, R1 + 40)

# Attunement, carrying and the purse
y = R1 + FH + 14
notched(LX, y, LW, FOOT - y)
yy = y + 30
with tip("Attuned 0 of 3. A magic item which needs it works only once attuned: an hour with it, "
         "worn in the cloak, boots or focus slot. At most three."):
    hit(LX + 10, yy - 20, LW - 20, 30)
    t(LX + 20, yy, "Attuned", "label")
    t(LX + LW - 20, yy, "0 of 3", "small", "end")
for i in range(3):
    by = yy + 14 + i * 40
    with tip("An empty place for attunement."):
        e(f'<rect x="{LX+20}" y="{by}" width="{LW-40}" height="32" rx="5" class="slotempty"/>')
        diamond(LX + 38, by + 16, 5, False)
        t(LX + 52, by + 21, "Empty", "note")
yy += 150
with tip("The cloak of protection needs attunement: wear it in the cloak slot, then attune, "
         "which takes an hour."):
    for i, line in enumerate(wrap("The cloak of protection needs it. Wear it first.", 42)):
        t(LX + 20, yy + i * 18, line, "note")
e(f'<path d="M{LX+20},{yy+30} H{LX+LW-20}" class="hair"/>')

yy += 62
with tip("Carrying 19 lb of 120 before Wren is slowed: Strength 8 × 15. Worn and wielded 11 lb, "
         "the pack 8 lb."):
    hit(LX + 10, yy - 20, LW - 20, 50)
    t(LX + 20, yy, "Carrying", "label")
    t(LX + LW - 20, yy, "19 / 120 lb", "small", "end")
    bw = LW - 40
    e(f'<rect x="{LX+20}" y="{yy+12}" width="{bw}" height="8" rx="4" class="bar"/>')
    e(f'<rect x="{LX+20}" y="{yy+12}" width="{bw*11/120:.1f}" height="8" rx="4" class="barmove"/>')
    e(f'<rect x="{LX+20+bw*11/120:.1f}" y="{yy+12}" width="{bw*8/120:.1f}" height="8" '
      f'class="barmove" opacity=".5"/>')
    t(LX + 20, yy + 38, "Worn 11 lb · pack 8 lb", "small")
e(f'<path d="M{LX+20},{yy+54} H{LX+LW-20}" class="hair"/>')

yy += 92
with tip("Purse: 88 gold, kept from the 100 gp for making Wren. Fifth counts gold only."):
    hit(LX + 10, yy - 26, LW - 20, 44)
    for i in range(3):
        e(f'<ellipse cx="{LX+40}" cy="{yy-i*5}" rx="17" ry="7" class="coin"/>')
        e(f'<ellipse cx="{LX+40}" cy="{yy-i*5}" rx="12" ry="4.5" class="coinring"/>')
    t(LX + 70, yy + 6, "88", "mid", extra=' font-size="28"')
    t(LX + 106, yy + 6, "gp", "row quiet")
    t(LX + LW - 20, yy + 6, "Purse", "label", "end")

# ---------------------------------------------------------------- carried, and nearby
MX, MW = 402, 900
heading(MX, TOP, MW, "Carried")
with tip("Search by name, kind or what a thing does."):
    e(f'<rect x="{MX}" y="{R1}" width="260" height="34" rx="17" class="field-box"/>')
    e(f'<circle cx="{MX+22}" cy="{R1+16}" r="6" class="noprof"/>')
    e(f'<path d="M{MX+26},{R1+20} L{MX+31},{R1+25}" class="noprof"/>')
    t(MX + 40, R1 + 22, "Search", "note")
x = MX + 280
for label, on, why in [("All", True, "Everything carried, and what lies nearby."),
                       ("Magic", False, "Only magic things."),
                       ("Needs attunement", False, "Only what works once attuned."),
                       ("Can use now", False, "Only what Wren can use with this turn's action.")]:
    w = len(label) * 7.3 + 24
    with tip(why):
        e(f'<rect x="{x}" y="{R1+5}" width="{w}" height="24" rx="12" '
          f'class="chip {"on" if on else "off"}"/>')
        t(x + w / 2, R1 + 21.5, label, f"chiptext {'on' if on else 'off'}", "middle")
    x += w + 8
t(MX + MW, R1 + 22, "7 things · 19 lb", "small", "end")

by = R1 + 46
notched(MX, by, MW, FOOT - by)
e(f'<path d="M{MX+10},{by} H{MX+MW-10} L{MX+MW},{by+10} V{by+32} H{MX} V{by+10} Z" '
  f'class="tablehead"/>')
C_NAME, C_QTY, C_WT, C_VAL, C_DESC, C_ACT = (MX + 60, MX + 300, MX + 380, MX + 450, MX + 482,
                                             MX + 784)
t(C_NAME, by + 22, "Thing", "label")
t(C_QTY, by + 22, "No.", "label", "middle")
t(C_WT, by + 22, "Weight", "label", "end")
t(C_VAL, by + 22, "Value", "label", "end")
t(C_DESC, by + 22, "What it does", "label")
compact(MX + MW - 34, by + 5, "things")

ry = by + 32


def group(label, right, why):
    global ry
    ry += 32
    with tip(why):
        hit(MX + 8, ry - 20, MW - 16, 30)
        t(MX + 22, ry, label.upper(), "h2", extra=' style="font-size:12.5px;letter-spacing:2.4px"')
        t(MX + MW - 22, ry, right, "small", "end")
    e(f'<path d="M{MX+22},{ry+9} H{MX+MW-22}" class="rule"/>')
    ry += 8


def row(name, kind_label, kind, magic, qty, wt, val, desc, act, actwhy, primary=False,
        off=False, selected=False, why=None):
    global ry
    top, h = ry, 52
    if selected:
        e(f'<rect x="{MX+2}" y="{top}" width="{MW-4}" height="{h}" class="selected"/>')
        e(f'<rect x="{MX+2}" y="{top}" width="4" height="{h}" class="selbar"/>')
    base = top + 22
    with tip(why or f"{name}: {kind_label.lower()}. {desc}"):
        hit(MX + 8, top + 4, C_QTY - MX - 30, h - 8)
        icon(MX + 32, top + h / 2, kind, magic)
        t(C_NAME, base, name, "row bold")
        t(C_NAME, base + 18, kind_label, "small")
    with tip(f"{qty} carried." if qty > 1 else "One."):
        t(C_QTY, base, qty, "value", "middle", extra=' style="font-size:15px"')
    with tip(f"Weight: {wt} lb each." if wt else "Weight: none to speak of."):
        t(C_WT, base, f"{wt} lb" if wt else "—", "row" if wt else "note", "end")
    with tip(f"Worth {val} gp each, to buy." if val else "Worth: not set. Magic things are priced "
             "by the GM."):
        t(C_VAL, base, f"{val} gp" if val else "—", "row" if val else "note", "end")
    with tip(desc):
        hit(C_DESC - 6, top + 4, C_ACT - C_DESC - 4, h - 8)
        for i, line in enumerate(wrap(desc, 40)):
            t(C_DESC, base + i * 17, line, "desc")
    if act:
        button(C_ACT, top + 11, 96, act, actwhy, primary=primary, off=off)
    ry += h
    e(f'<path d="M{MX+22},{ry} H{MX+MW-22}" class="dash"/>')


group("Worn and wielded", "2 · 11 lb", "On the figure: in a slot, and in use.")
row("Dagger", "Weapon · simple · main hand", "blade", False, 1, 1, 2,
    "1d4 piercing. Finesse, light, thrown (20/60).", "Put away", "Put the dagger in the pack, "
    "leaving the main hand empty.")
row("Leather armour", "Armour · light · worn", "armour", False, 1, 10, 10, "AC 11 + Dex.",
    "Take off", "Take off the armour: armour class becomes 10 + Dexterity, 13.")
group("Pack", "5 · 8 lb", "In the pack: carried, not in use. Taking something out uses the "
      "turn's free interaction, in a fight.")
row("Wand of magic missiles", "Wondrous · held in a focus slot", "wand", True, 1, 0, 0,
    "7 charges: Magic Missile, for one charge. Recharges at dawn.", "Hold", "Hold the wand in "
    "the Focus slot, so its charges can be used.", selected=True)
row("Cloak of protection", "Wondrous · needs attunement", "cloak", True, 1, 0, 0,
    "+1 to AC and saves, once attuned.", "Wear", "Wear it in the Cloak slot. It does nothing "
    "until attuned, an hour's work.")
row("Potion of healing", "Potion", "potion", True, 2, 0, 50, "Heals 2d4 + 2.", "Drink",
    "Drink one: heals 2d4 + 2. Takes an action.")
row("Handaxe", "Weapon · simple", "axe", False, 1, 2, 5, "1d6 slashing. Light, thrown (20/60).",
    "Wield", "Wield it in the off hand, as the main hand holds the dagger.")
row("Shield", "Shield", "shield", False, 1, 6, 10, "+2 AC.", "Take up", "Take up the shield: "
    "armour class 16. The off hand must be empty.")
group("Here", "In the Crypt's antechamber", "What lies where Wren stands, which can be taken.")
row("Longsword +1", "Weapon · martial · magic", "blade", True, 1, 3, 0,
    "+1 to attack and damage. 1d8 slashing.", "Take", "Pick it up, into the pack. "
    "On the GM's map, it lies at Wren's feet.")
row("Boots of elvenkind", "Wondrous", "boots", True, 1, 0, 0,
    "Silent steps: advantage on Stealth checks.", "Take", "Pick them up, into the pack.")

# ---------------------------------------------------------------- the thing chosen
RX = MX + MW + 20
RW = W - 52 - RX
heading(RX, TOP, RW, "Chosen")
notched(RX, R1, RW, FOOT - R1)
y = R1
with tip("A wand: a wondrous item, magic."):
    e(f'<circle cx="{RX+52}" cy="{y+58}" r="32" class="slotbox"/>')
    e(f'<circle cx="{RX+52}" cy="{y+58}" r="26" class="noprof" stroke-dasharray="1 3"/>')
    cx, cy = RX + 52, y + 58
    e(f'<path d="M{cx-16},{cy+16} L{cx+8},{cy-8}" class="steel" style="stroke-width:4;'
      f'stroke-linecap:round"/>')
    e(f'<path d="M{cx+12},{cy-24} L{cx+14},{cy-16} L{cx+22},{cy-14} L{cx+14},{cy-12} L{cx+12},'
      f'{cy-4} L{cx+10},{cy-12} L{cx+2},{cy-14} L{cx+10},{cy-16} Z" class="gemfill"/>')
t(RX + 100, y + 56, "Wand of magic", "title", extra=' style="font-size:32px"')
t(RX + 100, y + 92, "missiles", "title", extra=' style="font-size:32px"')
t(RX + 101, y + 116, "Wondrous item · in the pack", "note")
cx = RX + 20
y2 = y + 140
with tip("Magic."):
    e(f'<rect x="{cx}" y="{y2}" width="66" height="22" rx="11" class="chip class"/>')
    t(cx + 33, y2 + 15.5, "Magic", "chiptext class", "middle")
with tip("It needs no attunement: it works once held."):
    e(f'<rect x="{cx+74}" y="{y2}" width="140" height="22" rx="11" class="chip off"/>')
    t(cx + 144, y2 + 15.5, "No attunement", "chiptext off", "middle")
e(f'<path d="M{RX+20},{y2+42} H{RX+RW-20}" class="hair"/>')

yy = y2 + 76
for line in wrap("7 charges: Magic Missile, for one charge. Recharges at dawn.", 46):
    t(RX + 20, yy, line, "prose", extra=' style="font-size:18px"')
    yy += 26

yy += 18
with tip("Charges: 7 of 7. Each Magic Missile from the wand spends one; all come back at dawn, "
         "when the GM runs Dawn."):
    hit(RX + 14, yy - 20, RW - 28, 56)
    t(RX + 20, yy, "Charges", "label")
    t(RX + RW - 20, yy, "7 of 7 · back at dawn", "small", "end")
    for i in range(7):
        x = RX + 22 + i * 28
        e(f'<path d="M{x},{yy+22} L{x+10},{yy+12} L{x+20},{yy+22} L{x+10},{yy+32} Z" class="pip"/>')
yy += 66

t(RX + 20, yy, "It gives", "label")
yy += 14
with tip("Wand: Magic Missile. Three darts of 1d4 + 1 force damage, which always hit. One charge "
         "each; no spell slot, and Wren need not have it prepared."):
    e(f'<rect x="{RX+20}" y="{yy}" width="{RW-40}" height="78" rx="8" class="slotbox"/>')
    e(f'<circle cx="{RX+48}" cy="{yy+30}" r="11" class="school s-evo ring"/>')
    t(RX + 48, yy + 34, "Ev", "schooltext t-evo", "middle")
    t(RX + 70, yy + 34, "Wand: Magic Missile", "row bold")
    t(RX + 70, yy + 56, "Three darts of 1d4 + 1 force damage.", "note")
    t(RX + RW - 36, yy + 34, "1 charge", "small", "end")
yy += 104

rows = [("Weight", "—", "Weight: none to speak of."),
        ("Value", "Set by the GM", "Magic things have no price in Fifth's tables."),
        ("Where", "Pack", "In the pack. Held in the Focus slot, its charges can be used.")]
for label, value, why in rows:
    with tip(why):
        hit(RX + 14, yy - 20, RW - 28, 30)
        t(RX + 20, yy, label, "row quiet")
        t(RX + RW - 20, yy, value, "row bold", "end")
    e(f'<path d="M{RX+20},{yy+11} H{RX+RW-20}" class="dash"/>')
    yy += 36

yy += 20
t(RX + 20, yy, "On the Timeline", "label")
for when, what, why in [("Round 14", "Taken from the bone altar", "Wren took it from the bone "
                         "altar in the Crypt's antechamber. From the Timeline."),
                        ("Round 9", "Seen by Detect Magic", "Detect Magic showed an evocation "
                         "aura on the altar. From the Timeline.")]:
    yy += 30
    with tip(why):
        hit(RX + 14, yy - 20, RW - 28, 28)
        e(f'<circle cx="{RX+26}" cy="{yy-5}" r="4" class="leaddot"/>')
        t(RX + 40, yy, what, "body")
        t(RX + RW - 20, yy, when, "small", "end")

bb = FOOT - 56
button(RX + 20, bb, 200, "Hold in Focus", "Hold the wand in the Focus slot, so its charges can "
       "be used.", primary=True)
button(RX + 232, bb, 90, "Drop", "Drop it where Wren stands.")
button(RX + 334, bb, 90, "Give", "Give it to someone beside Wren.")

key([("magic", "Magic"), ("empty", "Empty slot"), ("why", "Ask how it was worked out")],
    "Inventory", sources=False)
sys.stdout.write(end())
