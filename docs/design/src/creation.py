"""Draws the character creation wizard with Fifth's sheet beside it: SVG, 1920 by 1080.

The step is Ability scores, half done, with the player pointing at 15 for
Intelligence, so the sheet previews it (see The sheet in character creation in docs/engine/sheets.md).
"""

import sys

from common import (FOOT, R1, TOP, W, begin, button, diamond, e, end, explain, heading, hit,
                    key, link, notched, sign, t, tip)

PROF = 2
GIVEN = {"STR": 8, "DEX": 14, "CON": 13}
POINTED = ("INT", 15)            # the value pointed at, previewed
LEFT = [15, 12, 10]
USED = [14, 13, 8]
RACE_BONUS = {"DEX": 2, "INT": 1}
SKILLS = {"Arcana": "background", "History": "background", "Perception": "race"}
BY_ABILITY = {
    "STR": ("Strength", ["Athletics"], "Lifting, hitting, carrying."),
    "DEX": ("Dexterity", ["Acrobatics", "Sleight of Hand", "Stealth"],
            "Aim, balance, armour class."),
    "CON": ("Constitution", [], "Hit points and staying power."),
    "INT": ("Intelligence", ["Arcana", "History", "Investigation", "Nature", "Religion"],
            "Learning, and a wizard's spells."),
    "WIS": ("Wisdom", ["Animal Handling", "Insight", "Medicine", "Perception", "Survival"],
            "Noticing, and a cleric's spells."),
    "CHA": ("Charisma", ["Deception", "Intimidation", "Performance", "Persuasion"],
            "Persuading and performing."),
}


def mod(score):
    return (score - 10) // 2


begin("Making a character, a Fifth creation wizard",
      "A design for making a Fifth character with the sheet beside the steps: the Ability scores "
      "step, half done, with 15 for Intelligence pointed at and previewed on the sheet, the group "
      "the step fills lit, and what finishing will add. Every value has a tooltip.")

# ---------------------------------------------------------------- the wizard's header
t(96, 54, "Making a character · Fifth 0.1.0", "label")
with tip("The name, from the Name step. Press to change it."):
    hit(90, 62, 420, 50)
    t(96, 100, "Wren Ashdown", "name", extra=' style="font-size:44px"')
e('<path d="M96,116 H520" class="rule"/>')
e('<path d="M520,116 q14,-10 28,0 q14,10 28,0" class="flourish"/>')

# The budget, as a track: Fifth's gold
bx, bw = 900, 420
with tip("Gold: 100 of 100 gp left, for weapons and armour. What is left is carried over when "
         "you finish."):
    hit(bx - 8, 40, bw + 16, 70)
    t(bx, 58, "Gold", "label")
    t(bx + bw, 58, "100 of 100 gp", "small", "end")
    e(f'<rect x="{bx}" y="70" width="{bw}" height="10" rx="5" class="bar"/>')
    e(f'<rect x="{bx}" y="70" width="{bw}" height="10" rx="5" class="coin"/>')
    t(bx, 102, "For weapons and armour. What is left you keep.", "note")

# Saving: said plainly, with what leaving means
with tip("Every choice is saved as it is made. Leave at any time, and carry on from Home, under "
         "Unfinished."):
    hit(1460, 40, 260, 70)
    e('<circle cx="1478" cy="66" r="9" class="ok" style="stroke-width:2"/>')
    e('<path d="M1473,66 L1477,70 L1484,62" class="buttonmark" style="stroke:var(--info);stroke-width:2"/>')
    t(1496, 71, "Saved", "row bold")
    t(1460, 100, "Leave any time; carry on from Home.", "note")
button(1740, 52, 120, "Throw away", "Throw this draft away. You will be asked once, here.")

# ---------------------------------------------------------------- the steps
SX, SW = 52, 270
heading(SX, TOP, SW, "Steps")
notched(SX, R1, SW, FOOT - R1)
steps = [("Name", "done", "Wren Ashdown"), ("Race", "done", "High elf"),
         ("Background", "done", "Sage"), ("Ability scores", "now", "3 of 6 given"),
         ("Skills", "next", "Choose two"), ("Weapon", "later", ""), ("Armour", "later", ""),
         ("Shield", "later", ""), ("Review", "later", "Check, then finish")]
y = R1 + 20
for i, (label, state, sub) in enumerate(steps):
    top = y + i * 58
    cy = top + 26
    why = {"done": f"{label}: done, {sub}. Press to change it; later choices are kept.",
           "now": f"{label}: the step on screen. {sub}.",
           "next": f"{label}: next. {sub}.",
           "later": f"{label}: not reached yet. Steps are done in order."}[state]
    with tip(why):
        if state == "now":
            e(f'<rect x="{SX+2}" y="{top}" width="{SW-4}" height="52" class="selected"/>')
            e(f'<rect x="{SX+2}" y="{top}" width="4" height="52" class="selbar"/>')
        hit(SX + 6, top, SW - 12, 52)
        if state == "done":
            e(f'<circle cx="{SX+32}" cy="{cy}" r="12" class="pip"/>')
            e(f'<path d="M{SX+26},{cy} L{SX+30},{cy+4} L{SX+38},{cy-5}" class="buttonmark" '
              f'style="stroke:var(--panel);stroke-width:2"/>')
        else:
            cls = "medalring" if state == "now" else "noprof"
            e(f'<circle cx="{SX+32}" cy="{cy}" r="12" class="{cls}"/>')
            t(SX + 32, cy + 4.5, i + 1, "small" if state == "later" else "score", "middle",
              extra=' style="font-size:12.5px"')
        t(SX + 56, cy - 2 if sub else cy + 5, label,
          "row bold" if state == "now" else ("row quiet" if state == "later" else "row"))
        if sub:
            t(SX + 56, cy + 16, sub, "small")
yy = y + len(steps) * 58 + 14
e(f'<path d="M{SX+20},{yy} H{SX+SW-20}" class="hair"/>')
with tip("The sheet and the steps find each other: pointing at a group on the sheet lights the "
         "step which fills it."):
    for i, line in enumerate(["Press a group on the sheet", "to open the step which fills it."]):
        t(SX + 20, yy + 28 + i * 18, line, "note")

# ---------------------------------------------------------------- the step
MX = SX + SW + 20
MW = 680
heading(MX, TOP, MW, "Step 4 of 9")
notched(MX, R1, MW, FOOT - R1)
t(MX + 24, R1 + 52, "Ability scores", "title")
t(MX + 24, R1 + 80, "Give out the standard array: 15, 14, 13, 12, 10 and 8.", "body")
with tip("Help from Fifth, worked out from the draft: it names the high elf's bonuses."):
    e(f'<rect x="{MX+24}" y="{R1+94}" width="{MW-48}" height="34" rx="6" class="chip race" '
      f'style="stroke:none"/>')
    t(MX + 38, R1 + 116, "Your race adds to these when you finish: the high elf gives "
      "+2 Dexterity and +1 Intelligence.", "small", extra=' style="fill:var(--info)"')

# The values still to give
vy = R1 + 162
t(MX + 24, vy, "Left to give", "label")
x = MX + 132
for v in LEFT:
    with tip(f"{v}: still to give. Choose it on a row below."):
        e(f'<rect x="{x}" y="{vy-17}" width="40" height="24" rx="12" class="chip class"/>')
        t(x + 20, vy, v, "chiptext class", "middle", extra=' style="font-weight:700"')
    x += 48
for v in USED:
    with tip(f"{v}: given already. Choosing it on another row swaps the two."):
        e(f'<rect x="{x}" y="{vy-17}" width="40" height="24" rx="12" class="chip off" opacity=".5"/>')
        t(x + 20, vy, v, "chiptext off", "middle", extra=' style="text-decoration:line-through"')
    x += 48

# One row each
C_VAL, C_FIN = MX + 330, MX + MW - 24
t(C_VAL, R1 + 204, "Score", "tiny")
t(C_FIN, R1 + 204, "On finishing", "tiny", "end")
ry = R1 + 216
for k, (full, _, short) in BY_ABILITY.items():
    top = ry
    h = 76 if k != POINTED[0] else 96
    pointed = k == POINTED[0]
    if pointed:
        e(f'<rect x="{MX+2}" y="{top}" width="{MW-4}" height="{h}" class="selected"/>')
    with tip(f"{full}: {short}"):
        hit(MX + 10, top + 6, 290, 50)
        t(MX + 24, top + 30, full, "row bold")
        t(MX + 24, top + 50, short, "small")
    if k in GIVEN:
        v = GIVEN[k]
        with tip(f"{full} {v}, given. Choose another value to swap it with the row which has it."):
            e(f'<rect x="{C_VAL}" y="{top+14}" width="52" height="30" rx="15" class="pill"/>')
            t(C_VAL + 26, top + 35, v, "score", "middle", extra=' style="font-size:16px"')
            t(C_VAL + 64, top + 34, f"modifier {sign(mod(v))}", "small")
    else:
        x = C_VAL
        for v in LEFT:
            on = pointed and v == POINTED[1]
            with tip(f"Give {full} {v}: modifier {sign(mod(v))}." + (" Pointed at: the sheet "
                     "shows what it would make." if on else "")):
                cls = "chip race" if on else "chip off"
                e(f'<rect x="{x}" y="{top+16}" width="44" height="28" rx="14" class="{cls}"'
                  f'{" style=\"stroke-width:2\"" if on else ""}/>')
                t(x + 22, top + 35, v, "chiptext race" if on else "chiptext off", "middle",
                  extra=' style="font-weight:700;font-size:14px"')
            x += 52
    bonus = RACE_BONUS.get(k)
    if bonus:
        base = GIVEN.get(k) or (POINTED[1] if pointed else None)
        with tip(f"On finishing, the high elf adds +{bonus} {full}"
                 + (f": {base} becomes {base + bonus}." if base else ".")):
            txt = f"+{bonus}" + (f", to {base + bonus}" if base else "")
            w = len(txt) * 7.6 + 24
            e(f'<rect x="{C_FIN-w}" y="{top+16}" width="{w}" height="26" rx="13" class="chip race"/>')
            t(C_FIN - w / 2, top + 34, txt, "chiptext race serif", "middle", extra=' style="font-weight:600;font-size:14px"')
    else:
        t(C_FIN, top + 34, "—", "note", "end")
    if pointed:
        with tip("What 15 would change, in words, as the sheet shows it."):
            t(MX + 24, top + 80, "Would make: Intelligence +2 · Save +2 · Arcana +4 · History +4 · "
              "Investigation, Nature and Religion +2", "small", extra=' style="fill:var(--info)"')
    ry += h
    e(f'<path d="M{MX+20},{ry} H{MX+MW-20}" class="dash"/>')

# Back and Next, with why Next is not yet
by = FOOT - 60
button(MX + 24, by, 100, "Back", "Back to Background. Nothing is lost.")
with tip("Next is not yet: give out 3 more, to Intelligence, Wisdom and Charisma."):
    e(f'<rect x="{MX+MW-144}" y="{by}" width="120" height="30" rx="6" class="btn off" '
      f'style="stroke-dasharray:4 3"/>')
    t(MX + MW - 84, by + 20, "Next", "btntext off", "middle")
    t(MX + MW - 156, by + 20, "Give 3 more: Intelligence, Wisdom, Charisma", "note", "end")

# ---------------------------------------------------------------- the sheet, beside it
SHX = MX + MW + 20
SHW = W - 52 - SHX
heading(SHX, TOP, SHW, "Your sheet")
notched(SHX, R1, SHW, FOOT - R1)
# Its pages, as in play
x = SHX + 22
for label, on, why in [("Character", True, "The sheet's Character page, as in play."),
                       ("Spells", False, "The Spells page: shown while making, as Fifth's "
                        "choice process names it.")]:
    with tip(why):
        t(x, R1 + 30, label, "tab on" if on else "tab")
        if on:
            e(f'<path d="M{x},{R1+38} H{x+len(label)*8.6}" class="tabline"/>')
    x += len(label) * 8.6 + 30
with tip("Pointing at 15 for Intelligence: blue shows what it would make."):
    t(SHX + SHW - 22, R1 + 30, "Previewing Intelligence 15", "small", "end",
      extra=' style="fill:var(--info)"')

# Chosen so far: a group only a draft shows
gy = R1 + 54
notched(SHX + 16, gy, SHW - 32, 92, 8, "card")
with tip("Chosen so far: a group with `when = drafting`, so it shows only while making."):
    t(SHX + 34, gy + 26, "Chosen so far", "label")
x = SHX + 34
cy = gy + 40
for label, src, why in [("High elf", "race", "Race: High elf. Press to open the Race step."),
                        ("Sage", "background", "Background: Sage. Press to open the step."),
                        ("Arcana", "background", "Arcana, from the Sage."),
                        ("History", "background", "History, from the Sage."),
                        ("Perception", "race", "Perception, from the high elf's keen senses.")]:
    w = len(label) * 7.3 + 20
    with tip(why):
        e(f'<rect x="{x}" y="{cy}" width="{w}" height="22" rx="11" class="chip {src}"/>')
        t(x + w / 2, cy + 15.5, label, f"chiptext {src}", "middle")
    x += w + 8
with tip("Two more skills come from the Skills step, next."):
    e(f'<rect x="{x}" y="{cy}" width="150" height="22" rx="11" class="slotempty"/>')
    t(x + 75, cy + 15.5, "2 skills to choose", "chiptext off", "middle")
t(SHX + 34, gy + 82, "Level 0: a class, and hit points, come from the GM after you finish.",
  "small")

# Abilities: the group this step fills, lit
ay = gy + 108
AW = SHW - 32
with tip("Abilities, saves and skills: filled by the Ability scores step, on screen. Press to "
         "open it."):
    e(f'<rect x="{SHX+12}" y="{ay-4}" width="{AW+8}" height="430" rx="10" '
      f'style="fill:none;stroke:var(--info);stroke-width:2;stroke-dasharray:6 4"/>')
    e(f'<rect x="{SHX+SHW-238}" y="{ay-15}" width="210" height="22" rx="11" class="chip race"/>')
    t(SHX + SHW - 133, ay, "Filled by Ability scores", "chiptext race", "middle")
GAP = 10
CW = (AW - 2 * GAP - 16) / 3


def card(k, x, y, h):
    full, skills, _ = BY_ABILITY[k]
    notched(x, y, CW, h, 8)
    e(f'<path d="M{x+8},{y} H{x+CW-8} L{x+CW},{y+8} V{y+52} H{x} V{y+8} Z" class="cardhead"/>')
    pointed = k == POINTED[0]
    score = GIVEN.get(k) or (POINTED[1] if pointed else None)
    with tip(f"{full}: " + (f"score {score}, not counting the race's bonus until you finish."
                            if score else "to choose, at Ability scores.")):
        t(x + 12, y + 22, full.upper(), "ability", extra=' style="font-size:11.5px"')
        if score:
            cls = "pill" if not pointed else "chip race"
            e(f'<rect x="{x+12}" y="{y+29}" width="36" height="18" rx="9" class="{cls}"/>')
            t(x + 30, y + 43, score, "score", "middle",
              extra=' style="font-size:12.5px' + (';fill:var(--info)"' if pointed else '"'))
        if k in RACE_BONUS and score:
            with tip(f"On finishing: +{RACE_BONUS[k]} from the high elf, {score} becomes "
                     f"{score + RACE_BONUS[k]}."):
                e(f'<rect x="{x+54}" y="{y+29}" width="54" height="18" rx="9" class="chip race" '
                  f'style="fill:none;stroke-dasharray:2 2"/>')
                t(x + 81, y + 42, f"to {score + RACE_BONUS[k]}", "chiptext race serif", "middle",
                  extra=' style="font-size:12.5px;font-weight:600"')
    with tip(f"{full} modifier" + (f" {sign(mod(score))}." if score else ": to choose.")):
        if score:
            if pointed:
                t(x + CW - 46, y + 42, "—", "note", "end", extra=' style="text-decoration:line-through"')
            t(x + CW - 12, y + 42, sign(mod(score)), "mod", "end",
              extra=' style="font-size:30px' + (';fill:var(--info)"' if pointed else '"'))
            if not pointed:
                explain(x + CW - 46, y + 47, 34)
        else:
            link(x + CW - 12, y + 40, "To choose ›", f"Open Ability scores, to give {full} a value.")
    rows = [("Save", None, True)] + [(s, SKILLS.get(s), False) for s in skills]
    ry = y + 74
    for label, src, is_save in rows:
        trained = src is not None
        val = None
        if score is not None:
            val = mod(score) + (PROF if trained else 0)
        why = f"{label}: " + (f"{sign(val)}, {full} {sign(mod(score))}" if val is not None
                              else "to come, with the score")
        if trained:
            why += f", trained +2 from the {'Sage' if src == 'background' else 'high elf'}"
        with tip(why + "."):
            hit(x + 4, ry - 16, CW - 8, 24)
            diamond(x + 16, ry - 5, 4.5, trained)
            t(x + 28, ry, label, "row bold" if is_save else "row", extra=' style="font-size:13.5px"')
            if val is None:
                t(x + CW - 12, ry, "—", "note", "end")
            elif pointed:
                t(x + CW - 40, ry, "—", "note", "end", extra=' style="text-decoration:line-through"')
                t(x + CW - 12, ry, sign(val), "value", "end",
                  extra=' style="font-size:14px;fill:var(--info)"')
            else:
                t(x + CW - 12, ry, sign(val), "value trained" if trained else "value", "end",
                  extra=' style="font-size:14px"')
        if is_save and skills:
            e(f'<path d="M{x+10},{ry+8} H{x+CW-10}" class="hair"/>')
            ry += 4
        ry += 24
    if not skills:
        t(x + 28, ry + 2, "No skills.", "note")


R1H, R2H = 170, 226
for i, k in enumerate(["STR", "DEX", "CON"]):
    card(k, SHX + 20 + i * (CW + GAP), ay + 8, R1H)
for i, k in enumerate(["INT", "WIS", "CHA"]):
    card(k, SHX + 20 + i * (CW + GAP), ay + 8 + R1H + 12, R2H)

# In a fight, as far as the draft goes
fy = ay + 8 + R1H + 12 + R2H + 34
bw = (SHW - 32 - 3 * 12) / 4
badges = [("Armour class", "12", "Armour class 12: no armour yet, 10 + Dexterity +2. Armour is "
           "chosen later."),
          ("Initiative", "+2", "Initiative +2: Dexterity +2."),
          ("Speed", "30", "Speed 30 ft: the high elf's, set on finishing."),
          ("Hit points", "—", "Hit points come with a class, from the GM, after finishing.")]
for i, (label, value, why) in enumerate(badges):
    x = SHX + 16 + i * (bw + 12)
    with tip(why):
        notched(x, fy, bw, 84, 10)
        t(x + bw / 2, fy + 48, value, "big", "middle", extra=' style="font-size:40px"'
          if value != "—" else ' style="font-size:40px;fill:var(--quiet)"')
        t(x + bw / 2, fy + 72, label, "tiny", "middle")
        if value not in ("—", "30"):
            explain(x + bw / 2 - 18, fy + 55, 36)

ey = fy + 100
with tip("Equipment: filled by the Weapon, Armour and Shield steps, later."):
    t(SHX + 22, ey + 4, "Equipped", "label")
sw_ = (SHW - 32 - 3 * 12) / 4
for i, (label, step, why) in enumerate([
        ("Main hand", "Weapon, step 6", "Main hand: empty until the Weapon step."),
        ("Armour", "Armour, step 7", "Armour: none until the Armour step. Some need Strength."),
        ("Shield", "Shield, step 8", "Shield: none until the Shield step.")]):
    x = SHX + 16 + i * (sw_ + 12)
    with tip(why):
        e(f'<rect x="{x}" y="{ey+14}" width="{sw_}" height="50" rx="6" class="slotempty"/>')
        t(x + 12, ey + 34, label, "tiny")
        t(x + 12, ey + 54, step, "note")
x = SHX + 16 + 3 * (sw_ + 12)
with tip("Purse: what is left of the gold budget, carried over when you finish. Read from the "
         "draft's budget, so it is never 0 beside a budget of 100."):
    for i in range(3):
        e(f'<ellipse cx="{x+24}" cy="{ey+44-i*5}" rx="15" ry="6" class="coin"/>')
    t(x + 48, ey + 50, "100", "value", extra=' style="font-size:20px"')
    t(x + 86, ey + 50, "gp", "small")
    t(x + 4, ey + 4, "Purse", "label")

key([("trained", "Trained"), ("untrained", "Not trained"), ("preview", "Would be"),
     ("finish", "On finishing"), ("why", "Ask how it was worked out")], "Making a character")
sys.stdout.write(end())
