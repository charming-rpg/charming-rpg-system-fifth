"""Draws the Notes page of Fifth's sheet: SVG, 1920 by 1080."""

import sys

from common import (FOOT, R1, TOP, W, begin, button, e, end, header, heading, hit, key, link,
                    notched, t, tip, wrap)

begin("Wren Ashdown's notes, a Fifth character sheet",
      "The Notes page of a design for Fifth's character sheet: what everyone sees of Wren, the "
      "player's own notes, who is at the table, and a journal made from the Timeline. Every value "
      "has a tooltip.")
header("Notes")


def seen_by(x, y, label, why, anchor="end"):
    """Who can see a box: an eye, and the words."""
    w = len(label) * 6.6 + 34
    x0 = x - w if anchor == "end" else x
    with tip(why):
        e(f'<rect x="{x0}" y="{y-15}" width="{w}" height="22" rx="11" class="chip off"/>')
        cx, cy = x0 + 14, y - 4
        e(f'<path d="M{cx-7},{cy} Q{cx},{cy-7} {cx+7},{cy} Q{cx},{cy+7} {cx-7},{cy} Z" '
          f'class="noprof"/>')
        e(f'<circle cx="{cx}" cy="{cy}" r="2.2" class="pip"/>')
        t(x0 + 26, y + 0.5, label, "chiptext off")


def lines(x, y, w, n, gap=32):
    for i in range(n):
        e(f'<path d="M{x},{y + i*gap} H{x+w}" class="hair"/>')


# ---------------------------------------------------------------- Wren, as others see her
AX, AW = 52, 640
heading(AX, TOP, AW, "Wren")
AH = 330
notched(AX, R1, AW, AH)
y = R1 + 34
t(AX + 20, y, "What others see", "label")
seen_by(AX + AW - 20, y, "Everyone", "Wren's description: everyone at the table sees it when "
        "they look at Wren.")
text = ("A slight elf in travel-stained leather, ink on every finger. Wren carries a dagger they "
        "have never used, and a notebook they use for everything. They ask one question more "
        "than anyone wants to answer.")
with tip("Wren's description, kept on the character. Edit it here; the GM sees each change on "
         "the Timeline."):
    hit(AX + 14, y + 14, AW - 28, 150)
    yy = y + 44
    for line in wrap(text, 62, 6):
        t(AX + 20, yy, line, "prose", extra=' style="font-size:18px;font-style:italic"')
        yy += 28
link(AX + AW - 20, R1 + AH - 20, "Edit ›", "Change the description.")
link(AX + AW - 80, R1 + AH - 20, "History ›", "Every change to it, from the Timeline.")

# The table: who plays, and who runs it
y = R1 + AH + 14
notched(AX, y, AW, FOOT - y)
yy = y + 34
t(AX + 20, yy, "At the table", "label")
t(AX + AW - 20, yy, "The Crypt", "small", "end")
people = [("Wren Ashdown", "player@example.org · you", "High elf wizard 1", "race",
           "Your character, in this world's first seat."),
          ("Brom Stonebrow", "ann@example.org", "Hill dwarf fighter 1", "background",
           "Brom, played by ann@example.org, in the second seat."),
          ("Pip Underbough", "No one yet", "Lightfoot halfling rogue 1", "chosen",
           "Pip's seat is empty. The GM can play Pip, or invite someone."),
          ("The GM", "gm@example.org", "Runs the world", "class",
           "The GM: gives levels, approves time passing, and sees everything.")]
for name, who, what, src, why in people:
    yy += 62
    with tip(why):
        hit(AX + 12, yy - 30, AW - 24, 56)
        e(f'<circle cx="{AX+40}" cy="{yy-6}" r="18" class="chip {src}"/>')
        t(AX + 40, yy - 1, name[0], "serif", "middle", extra=' style="font-size:18px;fill:var(--ink)"')
        t(AX + 70, yy - 8, name, "row bold")
        t(AX + 70, yy + 12, who, "small")
        t(AX + AW - 20, yy - 1, what, "note", "end")
    e(f'<path d="M{AX+20},{yy+28} H{AX+AW-20}" class="dash"/>')
yy += 70
with tip("Talk at the table happens in Discord, Zoom or wherever you meet; Charming keeps the "
         "game."):
    t(AX + 20, yy, "Talk happens where you meet: Discord, Zoom, a table.", "note")

# ---------------------------------------------------------------- the player's notes
BX, BW = AX + AW + 20, 580
heading(BX, TOP, BW, "Notes")
notched(BX, R1, BW, FOOT - R1)
y = R1 + 34
t(BX + 20, y, "Your notes", "label")
seen_by(BX + BW - 20, y, "You and the GM", "Only you and the GM see these notes. Other players "
        "do not.")
x0, w0 = BX + 20, BW - 40
notes = [("Leads", ["The bone altar held a wand. Who left it there, and why", "an evocation, so "
                    "close to the dead?", "Ask Brom what the runes on the door say."]),
         ("Questions", ["The letter from Master Orrin: “the crypt remembers”.",
                        "Remembers what? Look in the library at Westhold."]),
         ("To do", ["Attune to the cloak: an hour, once we can rest.",
                    "Copy Burning Hands? Only if we find another scroll."])]
yy = y + 40
for head, body in notes:
    with tip(f"A heading in your notes: {head}."):
        t(x0, yy, head, "serif", extra=' style="font-size:20px;fill:var(--accent)"')
    yy += 14
    lines(x0, yy + 20, w0, len(body) + 1)
    with tip("Your own words. Saved as you type."):
        hit(x0 - 6, yy, w0 + 12, (len(body) + 1) * 32)
        for i, line in enumerate(body):
            t(x0 + 4, yy + 14 + i * 32, line, "body",
              extra=' style="font-size:16px;font-style:italic"')
    yy += (len(body) + 1) * 32 + 24
lines(x0, yy, w0, int((FOOT - 60 - yy) / 32) + 1)
with tip("Notes save as you type, like a draft. Nothing is lost by leaving the page."):
    t(BX + 20, FOOT - 20, "Saved", "small")
link(BX + BW - 20, FOOT - 20, "Add a heading ›", "Start a new part of your notes.")

# ---------------------------------------------------------------- journal, from the Timeline
NX = BX + BW + 20
NW = W - 52 - NX
heading(NX, TOP, NW, "Journal")
notched(NX, R1, NW, FOOT - R1)
y = R1 + 34
t(NX + 20, y, "From the Timeline", "label")
seen_by(NX + NW - 20, y, "What Wren saw", "Made from the Timeline, with only what Wren saw or "
        "did. The GM's secrets stay hidden.")

entries = [
    ("chapter", "Chapter 1 · The Crypt", "Began in the crypt's antechamber.", None),
    ("round", "Round 9", "Cast Detect Magic: an evocation aura on the altar.", "evo"),
    ("round", "Round 14", "Took the wand of magic missiles from the bone altar.", None),
    ("round", "Round 21", "A swarm of bats. Initiative 17, first to act.", None),
    ("round", "Round 22", "Magic Missile: 3 darts, 12 force. Two bats fell.", "evo"),
    ("round", "Round 22", "Bitten for 4; Shield turned the second bite.", "abj"),
    ("round", "Round 23", "Brom cleared the rest. The fight ended.", None),
    ("gm", "The GM", "Gave 120 experience for the antechamber.", None),
]
yy = y + 22
line_x = NX + 34
e(f'<path d="M{line_x},{yy+10} V{FOOT-70}" class="hair" style="stroke-width:2"/>')
for kind, when, what, school in entries:
    if kind == "chapter":
        yy += 34
        with tip("A chapter of the world: a scenario played in it."):
            e(f'<rect x="{line_x-9}" y="{yy-15}" width="18" height="18" rx="3" class="medalring"/>')
            t(NX + 56, yy, when, "serif", extra=' style="font-size:20px;fill:var(--ink)"')
            t(NX + 56, yy + 20, what, "note")
        yy += 30
        continue
    yy += 52
    why = {"gm": "A GM's edit, recorded on the Timeline with its reason.",
           "round": "An entry on the Timeline. Ask it how a roll was worked out."}[kind]
    with tip(why):
        hit(NX + 12, yy - 24, NW - 24, 46)
        cls = "leaddot" if kind != "gm" else "gemfill"
        e(f'<circle cx="{line_x}" cy="{yy-5}" r="6" class="{cls}"/>')
        t(NX + 56, yy - 8, when, "tiny")
        for i, line in enumerate(wrap(what, 52, 1)):
            t(NX + 56, yy + 12, line, "body")
        if school:
            sx = NX + NW - 32
            e(f'<circle cx="{sx}" cy="{yy-2}" r="11" class="school s-{school} ring"/>')
            t(sx, yy + 2, {"evo": "Ev", "abj": "Ab"}[school], f"schooltext t-{school}", "middle")
button(NX + 20, FOOT - 56, 200, "Open the Timeline", "Every entry, with each roll explained.")
link(NX + NW - 20, FOOT - 36, "Copy as text ›", "The journal as plain text, to paste into Discord "
     "or a document.")

key([], "Notes", sources=False)
sys.stdout.write(end())
