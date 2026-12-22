"""Draws the Character page of Fifth's sheet: SVG, 1920 by 1080."""

import sys

from common import (BASE, FOOT, FROM, MOD, PROF, R1, SCORES, SOURCE, TOP, W, begin, chip,
                    compact, diamond, e, end, explain, figure, header, heading, hit, key, link,
                    notched, scrollbar, sign, t, tip)

SAVES = {"INT", "WIS"}
SKILLS = {"Arcana": "background", "History": "background", "Perception": "race",
          "Investigation": "chosen", "Insight": "chosen"}
BY_ABILITY = {
    "STR": ("Strength", ["Athletics"]),
    "DEX": ("Dexterity", ["Acrobatics", "Sleight of Hand", "Stealth"]),
    "CON": ("Constitution", []),
    "INT": ("Intelligence", ["Arcana", "History", "Investigation", "Nature", "Religion"]),
    "WIS": ("Wisdom", ["Animal Handling", "Insight", "Medicine", "Perception", "Survival"]),
    "CHA": ("Charisma", ["Deception", "Intimidation", "Performance", "Persuasion"]),
}


def skill(name, ab):
    return MOD[ab] + (PROF if name in SKILLS else 0)


begin("Wren Ashdown, a Fifth character sheet",
      "The Character page of a design for Fifth's character sheet: what is worn and wielded on a "
      "figure, abilities with their saves and skills, the fight, spellcasting, proficiencies, "
      "attacks, what is equipped, and features. Every value has a tooltip.")
header("Character")

# ---------------------------------------------------------------- the figure: worn and wielded
R1H, R2H, RG = 190, 246, 14
DH = R1H + RG + R2H
DX, DW = 52, 262
heading(DX, TOP, DW, "Equipped")
notched(DX, R1, DW, DH)

figure(DX, DW, R1 + 40)

# What is carried, and attunement, at the foot of the figure
fy = R1 + DH - 74
e(f'<path d="M{DX+16},{fy} H{DX+DW-16}" class="hair"/>')
with tip("Carrying 19 lb of 120 before Wren is slowed: Strength 8 × 15."):
    hit(DX + 10, fy + 6, DW - 20, 30)
    t(DX + 20, fy + 24, "Carrying", "tiny")
    t(DX + DW - 20, fy + 24, "19 / 120 lb", "small", "end")
    e(f'<rect x="{DX+20}" y="{fy+32}" width="{DW-40}" height="5" rx="2.5" class="bar"/>')
    e(f'<rect x="{DX+20}" y="{fy+32}" width="{(DW-40)*19/120:.1f}" height="5" rx="2.5" '
      f'class="barmove"/>')
with tip("Attuned to no magic items. At most three; a magic item which needs it works only "
         "once attuned."):
    hit(DX + 10, fy + 44, 150, 26)
    t(DX + 20, fy + 62, "Attuned", "tiny")
    for i in range(3):
        diamond(DX + 84 + i * 16, fy + 58, 5, False)
link(DX + DW - 20, fy + 62, "Inventory ›", "Open Inventory: the pack, and everything carried.")

# ---------------------------------------------------------------- abilities
AX = DX + DW + 18
AW = 1004 - AX
heading(AX, TOP, AW, "Abilities, saves and skills")
GAP = 12
CW = (AW - 2 * GAP) / 3


def ability_card(k, x, y, h):
    full, skills = BY_ABILITY[k]
    notched(x, y, CW, h)
    e(f'<path d="M{x+10},{y} H{x+CW-10} L{x+CW},{y+10} V{y+58} H{x} V{y+10} Z" class="cardhead"/>')
    bonus = SCORES[k] - BASE[k]
    how = f"{BASE[k]} chosen" + (f", +{bonus} from High elf" if bonus else "")
    with tip(f"{full} score {SCORES[k]}: {how}."):
        hit(x + 4, y + 4, 120, 50)
        t(x + 14, y + 24, full.upper(), "ability")
        e(f'<rect x="{x+14}" y="{y+32}" width="40" height="20" rx="10" class="pill"/>')
        t(x + 34, y + 47, SCORES[k], "score", "middle")
    with tip(f"{full} modifier {sign(MOD[k])}: ({SCORES[k]} − 10) ÷ 2, rounded down. "
             f"Added to every {full} check, save and skill."):
        hit(x + CW - 70, y + 4, 66, 52)
        t(x + CW - 14, y + 46, sign(MOD[k]), "mod", "end")
        explain(x + CW - 56, y + 52, 42)
    trained = k in SAVES
    rows = [("Save", MOD[k] + (PROF if trained else 0), trained, True,
             f"{full} save {sign(MOD[k] + (PROF if trained else 0))}: modifier {sign(MOD[k])}"
             + (", trained +2 (Wizard)." if trained else ", not trained."))]
    for s in skills:
        tr = s in SKILLS
        why = f"{s} {sign(skill(s, k))}: {full} {sign(MOD[k])}"
        why += f", trained +2 (from {FROM[SKILLS[s]]})." if tr else ", not trained."
        rows.append((s, skill(s, k), tr, False, why))
    ry = y + 82
    for label, val, tr, is_save, why in rows:
        with tip(why):
            hit(x + 4, ry - 19, CW - 8, 28)
            diamond(x + 20, ry - 5, 5, tr)
            t(x + 34, ry, label, "row bold" if is_save else "row")
            t(x + CW - 16, ry, sign(val), "value trained" if tr else "value", "end")
        if is_save and skills:
            e(f'<path d="M{x+14},{ry+10} H{x+CW-14}" class="hair"/>')
            ry += 6
        ry += 28
    if not skills:
        t(x + 34, ry + 4, "No skills. Adds to", "note")
        t(x + 34, ry + 22, "hit points each level.", "note")


R2 = R1 + R1H + RG
for i, k in enumerate(["STR", "DEX", "CON"]):
    ability_card(k, AX + i * (CW + GAP), R1, R1H)
for i, k in enumerate(["INT", "WIS", "CHA"]):
    ability_card(k, AX + i * (CW + GAP), R2, R2H)

# ---------------------------------------------------------------- proficiencies and senses
PY = R2 + R2H + 28
heading(DX, PY, 1004 - DX, "Proficiencies, senses and defences")
BY = PY + 24
BH = FOOT - BY

PW = 540
notched(DX, BY, PW, BH)
y = BY + 32
t(DX + 20, y, "Saving throws", "label")
cx = DX + 20
for s in ["Intelligence", "Wisdom"]:
    cx += chip(cx, y + 10, s, "class", f"Trained in {s} saves, from Wizard.") + 8
y += 66
t(DX + 20, y, "Skills", "label")
cx = DX + 20
for s, src in SKILLS.items():
    cx += chip(cx, y + 10, s, src, f"Trained in {s}, from {FROM[src]}.") + 8
y += 66
t(DX + 20, y, "Weapons and armour", "label")
with tip("Weapons and armour: Fifth lets anyone use any of them, trained, for now. "
         "Armour needs only the Strength it asks for."):
    hit(DX + 14, y + 8, 400, 26)
    t(DX + 20, y + 26, "Any, as Fifth does not limit them yet", "body")
y += 66
t(DX + 20, y, "Conditions", "label")
with tip("Conditions: none. Poisoned, prone, frightened and the rest show here, with how long "
         "each lasts and what ends it."):
    hit(DX + 14, y + 8, 300, 26)
    t(DX + 20, y + 26, "None", "body")

SX = DX + PW + 18
SW = 1004 - SX
notched(SX, BY, SW, BH)
rows = [("Passive Perception", "13", "10 + Perception +3. What Wren notices without looking."),
        ("Passive Investigation", "15", "10 + Investigation +5."),
        ("Darkvision", "60 ft", "From High elf: dim light as bright within 60 ft, darkness as dim."),
        ("Resistances", "—", "Takes half damage from these. None."),
        ("Immunities", "—", "Takes no damage from these. None."),
        ("Vulnerabilities", "—", "Takes double damage from these. None.")]
y = BY + 36
for label, value, why in rows:
    with tip(why):
        hit(SX + 8, y - 21, SW - 16, 32)
        t(SX + 20, y, label, "row")
        t(SX + SW - 20, y, value, "value", "end")
    e(f'<path d="M{SX+20},{y+11} H{SX+SW-20}" class="dash"/>')
    y += 34

# ---------------------------------------------------------------- the fight
CX, CWD = 1028, 430
heading(CX, TOP, CWD, "In a fight")

y = R1
bw = (CWD - 2 * 14) / 3
badges = [("Armour class", "14", "Armour class 14: leather armour 11 + Dexterity +3. "
           "What an attack must reach to hit."),
          ("Initiative", sign(MOD["DEX"]), "Initiative +3: Dexterity +3. Rolled with a d20 as a "
           "fight starts."),
          ("Speed", "30", "Speed 30 ft a turn, walking. From High elf.")]
for i, (label, value, why) in enumerate(badges):
    x = CX + i * (bw + 14)
    mx = x + bw / 2
    with tip(why):
        if i == 0:
            d = (f"M{mx},{y} L{x+bw-12},{y+14} V{y+80} Q{x+bw-12},{y+102} {mx},{y+116} "
                 f"Q{x+12},{y+102} {x+12},{y+80} V{y+14} Z")
            e(f'<path d="{d}" class="shield"/>')
        else:
            notched(x + 8, y + 4, bw - 16, 100, 14)
        t(mx, y + 58, value, "big", "middle")
        if i == 2:
            t(mx + 32, y + 58, "ft", "small")
        else:
            explain(mx - 22, y + 66, 44)
        t(mx, y + 86, label, "tiny", "middle")

# Hit points
y = R1 + 130
HPH = 188
notched(CX, y, CWD, HPH)
with tip("Hit points 7 of 7: d6 at level 1, 6, + Constitution +1."):
    hit(CX + 8, y + 10, 280, 104)
    t(CX + 20, y + 30, "Hit points", "label")
    e(f'<path d="M{CX+20},{y+39} c0,-6 6,-9 9,-3 c3,-6 9,-3 9,3 c0,6 -9,10 -9,13 c0,-3 -9,-7 '
      f'-9,-13 Z" class="hp" transform="translate(96,-17)"/>')
    t(CX + 20, y + 84, "7", "big")
    t(CX + 52, y + 84, "of 7", "mid quiet", extra=' font-size="22"')
    e(f'<rect x="{CX+20}" y="{y+98}" width="250" height="8" rx="4" class="barhp"/>')
with tip("Temporary hit points: none. Lost first, and they do not add up."):
    e(f'<rect x="{CX+300}" y="{y+42}" width="110" height="64" rx="6" class="slotbox"/>')
    t(CX + 355, y + 85, "0", "mid", "middle")
    t(CX + 355, y + 30, "Temporary", "label", "middle")
e(f'<path d="M{CX+20},{y+120} H{CX+CWD-20}" class="hair"/>')
with tip("Hit dice: 1 d6 of 1. Spend on a short rest to heal; half come back on a long rest."):
    hit(CX + 8, y + 126, 170, 56)
    t(CX + 20, y + 144, "Hit dice", "label")
    t(CX + 20, y + 166, "1d6", "value")
    e(f'<rect x="{CX+64}" y="{y+154}" width="13" height="13" rx="2" class="pip"/>')
    t(CX + 86, y + 166, "1 of 1", "small")
with tip("Death saves: rolled at 0 hit points. Three saved and Wren is stable; three failed and "
         "Wren dies."):
    hit(CX + 190, y + 126, 230, 60)
    t(CX + 200, y + 144, "Death saves", "label")
    for i in range(3):
        e(f'<circle cx="{CX+208+i*20}" cy="{y+161}" r="7" class="ok"/>')
        e(f'<circle cx="{CX+290+i*20}" cy="{y+161}" r="7" class="bad"/>')
    t(CX + 201, y + 182, "saved", "small")
    t(CX + 283, y + 182, "failed", "small")

# This turn
y = R1 + 130 + HPH + 14
notched(CX, y, CWD, 96)
t(CX + 20, y + 28, "This turn", "label")
t(CX + CWD - 20, y + 28, "In an Encounter", "small", "end")
for i, (label, used, why) in enumerate([
        ("Action", False, "Action: not taken yet. Attack, cast a spell, dash, and more."),
        ("Bonus", False, "Bonus action: not taken yet. Only some features and spells use one."),
        ("Reaction", True, "Reaction: used this round, on Shield. Back as Wren's turn starts.")]):
    x = CX + 20 + i * 104
    with tip(why):
        hit(x, y + 44, 98, 30)
        d = f"M{x+8},{y+60} L{x+16},{y+52} L{x+24},{y+60} L{x+16},{y+68} Z"
        e(f'<path d="{d}" class="{"pipused" if used else "pip"}"/>')
        t(x + 32, y + 65, label, "row quiet" if used else "row")
with tip("Movement: 20 ft left of 30 this turn."):
    hit(CX + 330, y + 44, 90, 44)
    e(f'<rect x="{CX+20}" y="{y+78}" width="{CWD-40}" height="5" rx="2.5" class="bar"/>')
    e(f'<rect x="{CX+20}" y="{y+78}" width="{(CWD-40)*2/3:.1f}" height="5" rx="2.5" '
      f'class="barmove"/>')
    t(CX + CWD - 20, y + 65, "20 of 30 ft", "small", "end")

# ---------------------------------------------------------------- attacks and what is equipped
heading(CX, PY, CWD, "Attacks and equipment")
y = BY
AH = 156
notched(CX, y, CWD, AH)
e(f'<path d="M{CX+10},{y} H{CX+CWD-10} L{CX+CWD},{y+10} V{y+32} H{CX} V{y+10} Z" '
  f'class="tablehead"/>')
for x, label, anchor in [(CX + 20, "Attack", "start"), (CX + 188, "Hit", "end"),
                         (CX + 212, "Damage", "start")]:
    t(x, y + 22, label, "label", anchor)
compact(CX + CWD - 34, y + 5, "attacks")
attacks = [("Dagger", "+5", "1d4+3 piercing", "Finesse, light, thrown 20/60",
            "Dagger: to hit +5, Dexterity +3 (finesse) + trained +2. Damage 1d4 + 3."),
           ("Fire Bolt", "+5", "1d10 fire", "Cantrip, 120 ft · High elf",
            "Fire Bolt: spell attack +5, Intelligence +3 + trained +2. 1d10 fire."),
           ("Ray of Frost", "+5", "1d8 cold", "Cantrip, 60 ft, −10 ft speed",
            "Ray of Frost: spell attack +5. 1d8 cold, and 10 ft less speed until Wren's next turn.")]
e(f'<clipPath id="attackclip"><rect x="{CX}" y="{y+33}" width="{CWD}" height="{AH-40}"/></clipPath>')
e('<g clip-path="url(#attackclip)">')
ry = y + 54
for name, hitb, dmg, note, why in attacks:
    with tip(why):
        hit(CX + 8, ry - 18, CWD - 30, 38)
        t(CX + 20, ry, name, "row bold")
        t(CX + 188, ry, hitb, "value", "end")
        explain(CX + 166, ry + 4, 22)
        t(CX + 212, ry, dmg, "row")
        t(CX + 212, ry + 16, note, "small")
    ry += 38
    e(f'<path d="M{CX+20},{ry-17} H{CX+CWD-24}" class="dash"/>')
e("</g>")

# Equipped: what each worn or wielded thing gives, and the purse
gy = BY + AH + 12
GH = FOOT - gy
notched(CX, gy, CWD, GH)
t(CX + 20, gy + 26, "Equipped", "label")
with tip("Purse: 88 gold, kept from the 100 gp for making Wren."):
    hit(CX + CWD - 130, gy + 6, 116, 30)
    for i in range(3):
        e(f'<ellipse cx="{CX+CWD-86}" cy="{gy+24-i*4}" rx="13" ry="5.5" class="coin"/>')
        e(f'<ellipse cx="{CX+CWD-86}" cy="{gy+24-i*4}" rx="9" ry="3.5" class="coinring"/>')
    t(CX + CWD - 44, gy + 28, "88", "value", "end", extra=' font-size="20"')
    t(CX + CWD - 20, gy + 28, "gp", "small", "end")
equipped = [("Dagger", "Main hand", "1d4 piercing · finesse, light, thrown",
             "Dagger, main hand. 1 lb, 2 gp."),
            ("Leather armour", "Armour", "Light · armour class 11 + Dexterity",
             "Leather armour, worn. 10 lb, 10 gp. No disadvantage on Stealth.")]
ry = gy + 62
for name, slot, gives, why in equipped:
    with tip(why):
        hit(CX + 8, ry - 18, CWD - 16, 40)
        t(CX + 20, ry, name, "row bold")
        t(CX + CWD - 20, ry, slot, "tiny", "end")
        t(CX + 20, ry + 17, gives, "small")
    ry += 46


# ---------------------------------------------------------------- spellcasting
SPX, SPW = 1480, W - 52 - 1480
heading(SPX, TOP, SPW, "Spellcasting")
y = R1
SPH = 300
notched(SPX, y, SPW, SPH)
cw = (SPW - 40 - 16) / 3
for i, (label, value, why) in enumerate([
        ("Ability", "INT", "Wizards cast with Intelligence."),
        ("Save DC", "13", "Spell save DC 13: 8 + Intelligence +3 + proficiency +2."),
        ("Attack", "+5", "Spell attack +5: Intelligence +3 + proficiency +2.")]):
    x = SPX + 20 + i * (cw + 8)
    with tip(why):
        e(f'<rect x="{x}" y="{y+18}" width="{cw}" height="72" rx="6" class="slotbox"/>')
        t(x + cw / 2, y + 58, value, "mid", "middle", extra=' font-size="28"')
        t(x + cw / 2, y + 80, label, "tiny", "middle")
        if i:
            explain(x + cw / 2 - 18, y + 64, 36)
yy = y + 122
t(SPX + 20, yy, "Slots", "label")
yy += 30
with tip("1st level slots: 2 of 2. Spent to cast; back on a long rest, or one by Arcane Recovery."):
    hit(SPX + 10, yy - 20, SPW - 20, 28)
    t(SPX + 20, yy, "1st", "row")
    for i in range(2):
        x = SPX + 74 + i * 26
        e(f'<path d="M{x},{yy-5} L{x+9},{yy-14} L{x+18},{yy-5} L{x+9},{yy+4} Z" class="pip"/>')
    t(SPX + SPW - 20, yy, "2 of 2", "small", "end")
yy += 30
with tip("2nd level slots: none until wizard level 3."):
    hit(SPX + 10, yy - 20, SPW - 20, 28)
    t(SPX + 20, yy, "2nd", "row quiet")
    t(SPX + 74, yy, "From level 3", "note")
e(f'<path d="M{SPX+20},{yy+18} H{SPX+SPW-20}" class="hair"/>')
yy += 44
t(SPX + 20, yy, "Ready", "label")
with tip("Prepared 4 of 4: Intelligence +3 + wizard level 1. Changed after a long rest."):
    t(SPX + SPW - 20, yy, "Prepared 4 of 4", "label", "end")
yy += 24
x = SPX + 20
for name, why in [("Fire Bolt", "Cantrip, from High elf: 1d10 fire, 120 ft."),
                  ("Ray of Frost", "Cantrip: 1d8 cold, 60 ft, slows."),
                  ("Magic Missile", "1st level: three darts, 1d4+1 force each, never miss."),
                  ("Shield", "1st level, reaction: +5 armour class until your next turn."),
                  ("Sleep", "1st level: 5d8 hit points of creatures fall asleep."),
                  ("Detect Magic", "1st level, ritual: sense magic within 30 ft.")]:
    w = len(name) * 7.4 + 8
    if x + w > SPX + SPW - 20:
        x, yy = SPX + 20, yy + 24
    with tip(f"{name}. {why}"):
        hit(x - 4, yy - 16, w, 22)
        t(x, yy, name, "body")
    x += w + 10
link(SPX + SPW - 20, y + SPH - 14, "All spells ›", "Open Spells: every spell in the "
     "spellbook, by level.")

# ---------------------------------------------------------------- features
fy = R1 + SPH + 30
heading(SPX, fy - 8, SPW, "Features and traits")
fy += 14
FH = FOOT - fy
notched(SPX, fy, SPW, FH)
compact(SPX + SPW - 34, fy + 8, "features")
features = [
    ("Arcane Recovery", "class", "Regain slots on a short rest.", True,
     "Arcane Recovery, Wizard 1: once a day, after a short rest, regain slots totalling half "
     "your wizard level, rounded up. Unused today."),
    ("Spellcasting", "class", "Cast from a spellbook, with Intelligence.", False,
     "Spellcasting, Wizard 1: prepare spells from your spellbook after a long rest."),
    ("Fey ancestry", "race", "Advantage against charm; no magical sleep.", False,
     "Fey ancestry, High elf: advantage on saves against being charmed, and magic cannot put "
     "you to sleep."),
    ("Trance", "race", "Four hours of meditation is a long rest.", False,
     "Trance, High elf: meditate four hours in place of eight hours' sleep."),
    ("Keen senses", "race", "Trained in Perception.", False,
     "Keen senses, High elf: trained in Perception."),
    ("Darkvision", "race", "See in dim light and darkness, 60 ft.", False,
     "Darkvision, High elf: 60 ft."),
    ("Cantrip", "race", "Fire Bolt, cast with Intelligence.", False,
     "Cantrip, High elf: one wizard cantrip, Fire Bolt, cast with Intelligence."),
    ("Researcher", "background", "You know where to find out.", False,
     "Researcher, from the Sage's description: you know where to find out. The GM applies it."),
]
e(f'<clipPath id="featclip"><rect x="{SPX}" y="{fy+4}" width="{SPW}" height="{FH-8}"/></clipPath>')
e('<g clip-path="url(#featclip)">')
ry = fy + 52
for name, src, text, uses, why in features:
    with tip(why):
        hit(SPX + 8, ry - 20, SPW - 30, 50)
        t(SPX + 20, ry, name, "row bold")
        t(SPX + 20, ry + 20, text, "note")
        w = len(SOURCE[src]) * 7.3 + 20
        e(f'<rect x="{SPX+SPW-30-w}" y="{ry-16}" width="{w}" height="22" rx="11" '
          f'class="chip {src}"/>')
        t(SPX + SPW - 30 - w / 2, ry - 0.5, SOURCE[src], f"chiptext {src}", "middle")
        if uses:
            x = SPX + SPW - 30 - w - 26
            e(f'<path d="M{x},{ry-5} L{x+8},{ry-13} L{x+16},{ry-5} L{x+8},{ry+3} Z" class="pip"/>')
    ry += 56
    e(f'<path d="M{SPX+20},{ry-22} H{SPX+SPW-28}" class="dash"/>')
e("</g>")
scrollbar(SPX + SPW - 14, fy + 40, FH - 52, 0, 0.9)

key([("trained", "Trained"), ("untrained", "Not trained"), ("why", "Ask how it was worked out")],
    "Character")
sys.stdout.write(end())
