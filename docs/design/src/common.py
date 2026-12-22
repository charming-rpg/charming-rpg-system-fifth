"""What every page of the Fifth sheet shares: styles, the frame, the header and the key.

Every value is in a group with a <title>, which a browser shows as a tooltip
when the SVG is inline in the page or in an <object> (not in an <img>).
"""

import math
from html import escape

W, H = 1920, 1080
out = []

TOP = 180      # the row of section headings
R1 = TOP + 24  # where the boxes under them start
FOOT = H - 50  # where the boxes end


def e(s):
    out.append(s)


def t(x, y, text, cls="", anchor="start", extra=""):
    a = f' text-anchor="{anchor}"' if anchor != "start" else ""
    e(f'<text x="{x}" y="{y}" class="{cls}"{a}{extra}>{escape(str(text))}</text>')


class tip:
    """A group with a tooltip. Tips are never nested, so hovering lights one."""

    def __init__(self, text, cls="tip"):
        self.text, self.cls = text, cls

    def __enter__(self):
        e(f'<g class="{self.cls}"><title>{escape(self.text)}</title>')

    def __exit__(self, *_):
        e("</g>")


def sign(n):
    return f"+{n}" if n >= 0 else f"−{-n}"


def fit(text, width, per=7.6):
    """Cuts text to fit, with an ellipsis; the tooltip has it all."""
    n = int(width / per)
    return text if len(text) <= n else text[: n - 1].rstrip() + "…"


def wrap(text, n, lines=2):
    """Breaks text into lines of at most n characters, the last cut with an ellipsis."""
    words, rows, row = text.split(), [], ""
    for w in words:
        if row and len(row) + 1 + len(w) > n:
            rows.append(row)
            row = w
        else:
            row = f"{row} {w}".strip()
    rows.append(row)
    if len(rows) > lines:
        rows = rows[:lines]
        rows[-1] = fit(rows[-1] + " …", n, 1)
    return rows


# ---------------------------------------------------------------- the character
NAME = "Wren Ashdown"
SCORES = {"STR": 8, "DEX": 16, "CON": 13, "INT": 16, "WIS": 12, "CHA": 10}
BASE = {"STR": 8, "DEX": 14, "CON": 13, "INT": 15, "WIS": 12, "CHA": 10}
MOD = {k: (v - 10) // 2 for k, v in SCORES.items()}
PROF = 2
XP, XP_NEXT = 120, 300
SOURCE = {"race": "Race", "background": "Background", "class": "Class", "chosen": "Chosen"}
FROM = {"race": "High elf", "background": "Sage", "chosen": "chosen when made", "class": "Wizard"}


# ---------------------------------------------------------------- drawing helpers
def notched(x, y, w, h, c=10, cls="card"):
    """A box with its corners cut, the sheet's frame for every group."""
    d = (f"M{x+c},{y} H{x+w-c} L{x+w},{y+c} V{y+h-c} L{x+w-c},{y+h} "
         f"H{x+c} L{x},{y+h-c} V{y+c} Z")
    e(f'<path d="{d}" class="{cls}"/>')


def heading(x, y, w, text):
    """A section heading: small capitals on a rule, a diamond at each end."""
    t(x + w / 2, y + 5, text.upper(), "h2", "middle")
    tw = len(text) * 10.4 + 30
    left, right = x + w / 2 - tw / 2, x + w / 2 + tw / 2
    e(f'<path d="M{x+14},{y} H{left}" class="rule"/>')
    e(f'<path d="M{right},{y} H{x+w-14}" class="rule"/>')
    for cx in (x + 8, x + w - 8):
        e(f'<path d="M{cx-5},{y} L{cx},{y-5} L{cx+5},{y} L{cx},{y+5} Z" class="gem"/>')


def diamond(cx, cy, r, filled, cls=None):
    cls = cls or ("prof" if filled else "noprof")
    e(f'<path d="M{cx-r},{cy} L{cx},{cy-r} L{cx+r},{cy} L{cx},{cy+r} Z" class="{cls}"/>')


def explain(x, y, w):
    """A value which explains itself: a dotted underline, as on the page."""
    e(f'<path d="M{x},{y} H{x+w}" class="why"/>')


def hit(x, y, w, h):
    """An invisible rectangle, so the whole of a row shows its tooltip."""
    e(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" class="hit"/>')


def chip(x, y, text, kind, why=None):
    w = len(text) * 7.3 + 20
    if why:
        e(f'<g class="tip"><title>{escape(why)}</title>')
    e(f'<rect x="{x}" y="{y}" width="{w}" height="22" rx="11" class="chip {kind}"/>')
    t(x + w / 2, y + 15.5, text, f"chiptext {kind}", "middle")
    if why:
        e("</g>")
    return w


def scrollbar(x, y, h, at, size):
    """A thin scrollbar: where the view is, `at`, and how much shows, `size`, of 1."""
    e(f'<rect x="{x}" y="{y}" width="5" height="{h}" rx="2.5" class="track"/>')
    e(f'<rect x="{x}" y="{y + h*at}" width="5" height="{h*size}" rx="2.5" class="thumb"/>')


def compact(x, y, what):
    """The button which folds a list to one line each."""
    with tip(f"Compact: {what} one line each, with no descriptions. Press again to open them."):
        e(f'<rect x="{x}" y="{y}" width="22" height="22" rx="4" class="button"/>')
        e(f'<path d="M{x+5},{y+7} H{x+17} M{x+5},{y+11} H{x+17} M{x+5},{y+15} H{x+17}" '
          f'class="buttonmark" style="stroke-width:1.3"/>')
        e(f'<path d="M{x+3},{y+3} L{x+19},{y+3} M{x+3},{y+19} L{x+19},{y+19}" class="buttonmark" '
          f'style="stroke-width:1;opacity:.5"/>')


def button(x, y, w, label, why, primary=False, off=False):
    cls = "btn primary" if primary else ("btn off" if off else "btn")
    with tip(why):
        e(f'<rect x="{x}" y="{y}" width="{w}" height="30" rx="6" class="{cls}"/>')
        tcls = "btntext" + (" pri" if primary else " off" if off else "")
        t(x + w / 2, y + 20, label, tcls, "middle")


def link(x, y, text, why, anchor="end"):
    with tip(why):
        t(x, y, text, "link", anchor)


def corner(x, y, sx, sy):
    """A flourish for a corner of the frame: a curl and a gem."""
    d = (f"M{x},{y+sy*58} V{y+sy*14} Q{x},{y} {x+sx*14},{y} H{x+sx*58} "
         f"M{x+sx*10},{y+sy*40} Q{x+sx*10},{y+sy*10} {x+sx*40},{y+sy*10}")
    e(f'<path d="{d}" class="flourish"/>')
    cx, cy = x + sx * 22, y + sy * 22
    e(f'<path d="M{cx-6},{cy} L{cx},{cy-6} L{cx+6},{cy} L{cx},{cy+6} Z" class="gemfill"/>')


def spline(points, closed=True):
    """A smooth path through points (Catmull-Rom, as cubic Béziers)."""
    n = len(points)
    p = points
    d = f"M{p[0][0]:.1f},{p[0][1]:.1f}"
    last = n if closed else n - 1
    for i in range(last):
        p0, p1 = p[(i - 1) % n], p[i]
        p2, p3 = p[(i + 1) % n], p[(i + 2) % n]
        if not closed:
            p0 = p[max(i - 1, 0)]
            p3 = p[min(i + 2, n - 1)]
        c1 = (p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6)
        c2 = (p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6)
        d += f" C{c1[0]:.1f},{c1[1]:.1f} {c2[0]:.1f},{c2[1]:.1f} {p2[0]:.1f},{p2[1]:.1f}"
    return d + (" Z" if closed else "")


STYLE = """<style>
  :root, svg {
    --paper: #f6f3ec; --panel: #fffdf8; --ink: #26221c; --quiet: #6f675a;
    --line: #d9d1c1; --accent: #8a3b12; --info: #205f74; --gold: #a98228;
    --hp: #a3201a; --wash: #f1e6d6; --teal-wash: #e3eef1; --hover: rgba(32, 95, 116, .08);
    --on-accent: #fffdf8; --gold-wash: #f4ecd6;
    --abj: #205f74; --con: #3d7a3a; --div: #9a7a1c; --enc: #7b3f8c; --evo: #a3201a;
  }
  @media (prefers-color-scheme: dark) {
    :root, svg {
      --paper: #191714; --panel: #23201b; --ink: #ece6da; --quiet: #a89f8f;
      --line: #3e382f; --accent: #e0915f; --info: #73b6cc; --gold: #cfa94e;
      --hp: #e0645c; --wash: #33281f; --teal-wash: #1d2c31; --hover: rgba(115, 182, 204, .1);
      --on-accent: #191714; --gold-wash: #2e2818;
      --abj: #73b6cc; --con: #8cc488; --div: #d6b552; --enc: #c08ad0; --evo: #e0645c;
    }
  }
  .bg { fill: var(--paper); }
  .card { fill: var(--panel); stroke: var(--line); stroke-width: 1.5; }
  .cardhead, .tablehead { fill: var(--wash); }
  .frame { fill: none; stroke: var(--accent); stroke-width: 2; }
  .frame2 { fill: none; stroke: var(--accent); stroke-width: 0.75; opacity: .6; }
  .flourish { fill: none; stroke: var(--gold); stroke-width: 1.6; stroke-linecap: round; }
  .gemfill, .gem { fill: var(--gold); }
  .rule { stroke: var(--gold); stroke-width: 1; fill: none; }
  .hair { stroke: var(--line); stroke-width: 1; fill: none; }
  .dash { stroke: var(--line); stroke-width: 1; stroke-dasharray: 2 4; fill: none; }
  .why { stroke: var(--info); stroke-width: 1.2; stroke-dasharray: 1.5 2.5; fill: none; }
  .prof { fill: var(--accent); }
  .noprof { fill: none; stroke: var(--quiet); stroke-width: 1.2; }
  .always { fill: var(--gold); }
  .serif, .name, .big, .mid, .h2, .score, .value, .medal, .field, .mod, .title {
    font-family: "Palatino Linotype", "Book Antiqua", Palatino, "Iowan Old Style", Georgia, serif;
  }
  .name { font-size: 50px; fill: var(--ink); letter-spacing: .5px; }
  .title { font-size: 36px; fill: var(--ink); }
  .h2 { font-size: 15px; fill: var(--accent); letter-spacing: 3px; font-weight: 600; }
  .label { font-size: 11.5px; fill: var(--quiet); letter-spacing: 1.6px; text-transform: uppercase; }
  .tiny { font-size: 9.5px; fill: var(--quiet); letter-spacing: 1.2px; text-transform: uppercase; }
  .field { font-size: 22px; fill: var(--ink); }
  .ability { font-size: 13px; fill: var(--ink); letter-spacing: 2.2px; font-weight: 600; }
  .big { font-size: 46px; fill: var(--ink); font-variant-numeric: tabular-nums; }
  .mod { font-size: 36px; fill: var(--ink); font-variant-numeric: tabular-nums; }
  .mid { font-size: 30px; fill: var(--ink); font-variant-numeric: tabular-nums; }
  .score { font-size: 14px; fill: var(--ink); font-weight: 600; }
  .row { font-size: 15px; fill: var(--ink); }
  .row.quiet, .quiet { fill: var(--quiet); }
  .value { font-size: 16px; fill: var(--ink); font-variant-numeric: tabular-nums; font-weight: 600; }
  .value.trained { fill: var(--accent); }
  .small { font-size: 12.5px; fill: var(--quiet); }
  .note { font-size: 13.5px; fill: var(--quiet); }
  .body { font-size: 14.5px; fill: var(--ink); }
  .prose { font-size: 16px; fill: var(--ink); }
  .desc { font-size: 13.5px; fill: var(--ink); }
  .item { font-size: 13px; fill: var(--ink); font-weight: 600; }
  .bold { font-weight: 600; }
  .link { font-size: 12.5px; fill: var(--info); }
  .medal { font-size: 40px; fill: var(--ink); }
  .medalring { fill: var(--panel); stroke: var(--accent); stroke-width: 2; }
  .dialtrack { fill: none; stroke: var(--line); stroke-width: 7; }
  .dial { fill: none; stroke: var(--gold); stroke-width: 7; stroke-linecap: round; }
  .pill { fill: var(--paper); stroke: var(--line); stroke-width: 1.2; }
  .shield { fill: var(--panel); stroke: var(--accent); stroke-width: 2; }
  .bar, .track { fill: var(--line); opacity: .6; }
  .thumb { fill: var(--quiet); opacity: .7; }
  .barhp { fill: var(--hp); }
  .barmove { fill: var(--info); }
  .pip { fill: var(--info); }
  .pipused { fill: none; stroke: var(--info); stroke-width: 1.5; }
  .ok { fill: none; stroke: var(--info); stroke-width: 1.5; }
  .bad { fill: none; stroke: var(--hp); stroke-width: 1.5; }
  .hp { fill: var(--hp); }
  .chip { stroke-width: 1; }
  .chip.race { fill: var(--teal-wash); stroke: var(--info); }
  .chip.background { fill: var(--wash); stroke: var(--accent); }
  .chip.chosen { fill: var(--panel); stroke: var(--quiet); }
  .chip.class { fill: var(--panel); stroke: var(--gold); }
  .band.class { fill: var(--gold-wash); }
  .chip.on { fill: var(--accent); stroke: var(--accent); }
  .chip.off { fill: var(--panel); stroke: var(--line); }
  .chiptext { font-size: 12.5px; }
  .chiptext.race { fill: var(--info); }
  .chiptext.background { fill: var(--accent); }
  .chiptext.chosen, .chiptext.class, .chiptext.off { fill: var(--ink); }
  .chiptext.on { fill: var(--on-accent); font-weight: 600; }
  .slotbox { fill: var(--paper); stroke: var(--line); stroke-width: 1; }
  .slotempty { fill: var(--panel); stroke: var(--line); stroke-width: 1; stroke-dasharray: 3 3; }
  .coin { fill: var(--gold); }
  .coinring { fill: none; stroke: var(--panel); stroke-width: 1.2; opacity: .7; }
  .figure { fill: var(--wash); stroke: var(--quiet); stroke-width: 1.3; stroke-linejoin: round; }
  .aura { fill: var(--wash); fill-opacity: .5; stroke: var(--line); stroke-width: 1; stroke-dasharray: 1 4; }
  .worn { fill: var(--accent); opacity: .22; stroke: var(--accent); stroke-width: 1; stroke-opacity: .5; }
  .steel { fill: var(--panel); stroke: var(--ink); stroke-width: 1.2; stroke-linejoin: round; }
  .lead { stroke: var(--quiet); stroke-width: 1; fill: none; stroke-dasharray: 1 3; }
  .leaddot { fill: var(--panel); stroke: var(--accent); stroke-width: 1.5; }
  .button { fill: var(--panel); stroke: var(--line); stroke-width: 1; }
  .buttonmark { fill: none; stroke: var(--quiet); stroke-width: 1.5; stroke-linecap: round; }
  .btn { fill: var(--panel); stroke: var(--accent); stroke-width: 1.2; }
  .btn.primary { fill: var(--accent); }
  .btn.off { fill: var(--panel); stroke: var(--line); }
  .btntext { font-size: 13.5px; fill: var(--accent); font-weight: 600; }
  .btntext.pri { fill: var(--on-accent); }
  .btntext.off { fill: var(--quiet); font-weight: 400; }
  .field-box { fill: var(--panel); stroke: var(--line); stroke-width: 1.2; }
  .tab { font-size: 14.5px; fill: var(--quiet); letter-spacing: .4px; }
  .tab.on { fill: var(--accent); font-weight: 600; }
  .tabline { stroke: var(--accent); stroke-width: 2.5; }
  .selected { fill: var(--hover); }
  .selbar { fill: var(--accent); }
  .dimmed { opacity: .5; }
  .school { stroke-width: 1.4; }
  .schooltext { font-size: 10.5px; font-weight: 700; letter-spacing: .5px; }
  .s-abj { stroke: var(--abj); fill: var(--abj); } .t-abj { fill: var(--abj); }
  .s-con { stroke: var(--con); fill: var(--con); } .t-con { fill: var(--con); }
  .s-div { stroke: var(--div); fill: var(--div); } .t-div { fill: var(--div); }
  .s-enc { stroke: var(--enc); fill: var(--enc); } .t-enc { fill: var(--enc); }
  .s-evo { stroke: var(--evo); fill: var(--evo); } .t-evo { fill: var(--evo); }
  .ring { fill-opacity: .1; }
  .hit { fill: transparent; }
  .tip { cursor: help; }
  .tip:hover .hit { fill: var(--hover); }
  .tip:hover .value, .tip:hover .mod, .tip:hover .big, .tip:hover .mid, .tip:hover .medal,
  .tip:hover .row, .tip:hover .item, .tip:hover .field, .tip:hover .score { fill: var(--info); }
  .tip:hover .card, .tip:hover .shield, .tip:hover .slotbox, .tip:hover .slotempty,
  .tip:hover .button, .tip:hover .medalring { stroke: var(--info); }
</style>"""


def begin(title, desc):
    e(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" '
      f'role="img" aria-labelledby="title desc" font-family="system-ui, sans-serif">')
    e(f'<title id="title">{escape(title)}</title>')
    e(f'<desc id="desc">{escape(desc)}</desc>')
    e(STYLE)
    e(f'<rect width="{W}" height="{H}" class="bg"/>')
    e(f'<rect x="14" y="14" width="{W-28}" height="{H-28}" class="frame"/>')
    e(f'<rect x="21" y="21" width="{W-42}" height="{H-42}" class="frame2"/>')
    corner(28, 28, 1, 1)
    corner(W - 28, 28, -1, 1)
    corner(28, H - 28, 1, -1)
    corner(W - 28, H - 28, -1, -1)


TABS = [("Character", "Everything at a glance."),
        ("Spells", "Every spell Wren knows, by level, with what each does."),
        ("Inventory", "Everything carried, with weight and value, and what is in the pack."),
        ("Features", "Every feature and trait in full, with where each came from."),
        ("Notes", "Wren's story, allies, and the player's own notes.")]


def header(active):
    with tip("Wren Ashdown, a character of player@example.org, in The Crypt"):
        hit(90, 40, 480, 66)
        t(96, 92, NAME, "name")
    e('<path d="M96,108 H560" class="rule"/>')
    e('<path d="M560,108 q14,-10 28,0 q14,10 28,0" class="flourish"/>')
    e('<path d="M622,104 L628,108 L622,112 L616,108 Z" class="gem"/>')

    x = 96
    for label, why in TABS:
        w = len(label) * 8.6 + 8
        on = label == active
        with tip(("This page: " if on else "") + why):
            hit(x - 8, 120, w + 16, 34)
            t(x, 143, label, "tab on" if on else "tab")
            if on:
                e(f'<path d="M{x},{151} H{x+w-8}" class="tabline"/>')
        x += w + 26

    fields = [("Race", "High elf", 690, 170, "High elf: +2 Dexterity, +1 Intelligence, darkvision, "
               "keen senses, fey ancestry, trance and a wizard cantrip."),
              ("Background", "Sage", 880, 150, "Sage: Arcana and History. Researcher: you know "
               "where to find out."),
              ("Class", "Wizard 1", 1050, 160, "Wizard, level 1. Hit die d6; saves Intelligence "
               "and Wisdom; spellcasting with Intelligence."),
              ("World", "The Crypt", 1230, 200, "Playing in The Crypt, a world of Fifth 0.1.0.")]
    for label, value, x, w, why in fields:
        with tip(why):
            hit(x - 4, 44, w + 8, 66)
            t(x, 62, label, "label")
            t(x, 95, value, "field")
        e(f'<path d="M{x},{106} H{x+w}" class="hair"/>')

    ly = 150
    cx, cy = 1560, 80
    with tip("Proficiency bonus +2, from total level 1. Added to whatever Wren is trained in."):
        pts = " ".join(f"{cx+dx},{cy+dy}" for dx, dy in
                       [(0, -40), (35, -20), (35, 20), (0, 40), (-35, 20), (-35, -20)])
        e(f'<polygon points="{pts}" class="medalring"/>')
        t(cx, cy + 10, sign(PROF), "mid", "middle")
        t(cx, ly, "Proficiency", "label", "middle")

    cx, cy = 1652, 80
    with tip("Inspiration: none. The GM gives it; spend it for advantage on one roll."):
        hit(cx - 30, cy - 30, 60, 60)
        e(f'<path d="M{cx-16},{cy} L{cx},{cy-22} L{cx+16},{cy} L{cx},{cy+22} Z" class="noprof"/>')
        t(cx, ly, "Inspired", "label", "middle")

    cx, cy, r = 1760, 82, 50
    frac = XP / XP_NEXT
    with tip(f"Level 1. Experience {XP} of {XP_NEXT}: {XP_NEXT - XP} more to reach level 2."):
        e(f'<circle cx="{cx}" cy="{cy}" r="{r}" class="dialtrack"/>')
        a = 2 * math.pi * frac
        ex, ey = cx + r * math.sin(a), cy - r * math.cos(a)
        large = 1 if frac > 0.5 else 0
        e(f'<path d="M{cx},{cy-r} A{r},{r} 0 {large} 1 {ex:.1f},{ey:.1f}" class="dial"/>')
        e(f'<circle cx="{cx}" cy="{cy}" r="44" class="medalring"/>')
        t(cx, cy + 8, "1", "medal", "middle")
        t(cx, cy + 28, f"{XP} / {XP_NEXT}", "small", "middle")
        t(cx, ly, "Level", "label", "middle")


def figure(DX, DW, fy0):
    """The paper doll: a figure, what is worn drawn on it, and a callout for each slot."""
    fx, sx = DX + DW / 2, 0.88

    def at(x, y):
        """A point of the figure, from its own coordinates: the middle, from the top of the head."""
        return (fx + x * sx, fy0 + y)


    # A ground shadow and a faint ring behind, so the figure stands on something
    e(f'<ellipse cx="{fx}" cy="{fy0+150}" rx="74" ry="166" class="aura"/>')
    e(f'<ellipse cx="{fx}" cy="{fy0+298}" rx="40" ry="6" class="bar"/>')

    # The figure: one smooth outline, mirrored, and a head
    half = [(-6, 38), (-10, 47), (-24, 52), (-34, 58), (-38, 72), (-41, 105), (-44, 138),
            (-46, 152), (-42, 163), (-35, 160), (-34, 146), (-32, 112), (-29, 86),
            (-25, 110), (-21, 138), (-24, 166), (-23, 205), (-20, 245), (-17, 280), (-23, 289),
            (-21, 297), (-6, 297), (-6, 284), (-6, 240), (-5, 200), (-2, 174)]
    outline = [at(x, y) for x, y in half] + [at(0, 170)] + [at(-x, y) for x, y in reversed(half)]
    e(f'<path d="{spline(outline)}" class="figure"/>')
    hx, hy = at(0, 21)
    e(f'<ellipse cx="{hx}" cy="{hy}" rx="15" ry="18" class="figure"/>')

    # Leather armour, worn: a jerkin over the body
    vest = [at(x, y) for x, y in [(-25, 54), (-9, 50), (0, 66), (9, 50), (25, 54), (25, 98),
                                  (24, 148), (0, 152), (-24, 148), (-25, 98)]]
    with tip("Leather armour, worn: light, armour class 11 + Dexterity."):
        e(f'<path d="{spline(vest)}" class="worn"/>')
        (bx1, by1), (bx2, _) = at(-23, 138), at(23, 138)
        e(f'<path d="M{bx1},{by1} H{bx2}" class="steel" style="stroke-width:2.2;stroke:var(--accent)"/>')
        e(f'<rect x="{(bx1+bx2)/2-4}" y="{by1-4}" width="8" height="8" rx="1" class="steel" '
          f'style="stroke:var(--accent)"/>')

    BW, BH_ = 70, 44
    LX, RX = DX + 10, DX + DW - 10 - BW
    slots = [  # label, item, side, box top, the point on the figure, tooltip
        ("Cloak", None, LX, 0, (-30, 60), "Cloak: nothing worn. Holds a wearable, such as a cloak of "
         "protection."),
        ("Armour", "Leather armour", LX, 74, (-12, 100),
         "Leather armour: light, armour class 11 + Dexterity. Worn."),
        ("Main hand", "Dagger", LX, 152, (-42, 156),
         "Dagger, in the main hand: 1d4 piercing; finesse, light, thrown (20/60)."),
        ("Boots", None, LX, 252, (-14, 292), "Boots: nothing worn. Holds a wearable."),
        ("Focus", None, RX, 0, (8, 46),
         "Focus: nothing held. An arcane focus can take the place of components."),
        ("Shield", None, RX, 74, (38, 112), "Shield: none. +2 armour class with one."),
        ("Off hand", None, RX, 152, (42, 156), "Off hand: empty. Holds a weapon."),
    ]
    for label, item, bx, top, (px, py), why in slots:
        by = fy0 + top
        px, py = at(px, py)
        with tip(why):
            e(f'<rect x="{bx}" y="{by}" width="{BW}" height="{BH_}" rx="5" '
              f'class="{"slotbox" if item else "slotempty"}"/>')
            t(bx + 8, by + 16, label, "tiny")
            if item:
                lines = wrap(item, 9)
                for j, line in enumerate(lines):
                    t(bx + 8, by + (34 if len(lines) == 1 else 29 + j * 12), line, "item",
                      extra=' font-size="12"' if len(lines) > 1 else "")
            else:
                t(bx + 8, by + 34, "—", "note")
        side = bx + BW if bx == LX else bx
        elbow = side + (8 if bx == LX else -8)
        e(f'<path d="M{side},{by + BH_/2} H{elbow} L{px},{py}" class="lead"/>')
        e(f'<circle cx="{px}" cy="{py}" r="3" class="leaddot"/>')


def key(items, page, sources=True):
    """The key, at the foot: what each mark means, then where things came from."""
    ly = H - 30
    x = 96
    for kind, label in items:
        if kind == "trained":
            diamond(x, ly - 5, 5, True)
        elif kind == "untrained":
            diamond(x, ly - 5, 5, False)
        elif kind in ("pip", "pipused"):
            diamond(x, ly - 5, 5, kind == "pip", kind)
        elif kind == "always":
            diamond(x, ly - 5, 5, True, "always")
        elif kind == "why":
            e(f'<path d="M{x-6},{ly+3} H{x+8}" class="why"/>')
        elif kind == "magic":
            y = ly - 5
            e(f'<path d="M{x},{y-6} L{x+1.8},{y-1.8} L{x+6},{y} L{x+1.8},{y+1.8} L{x},{y+6} '
              f'L{x-1.8},{y+1.8} L{x-6},{y} L{x-1.8},{y-1.8} Z" class="gemfill"/>')
        elif kind == "preview":
            t(x, ly, "+2", "value", "middle", extra=' style="font-size:13px;fill:var(--info)"')
        elif kind == "finish":
            e(f'<rect x="{x-9}" y="{ly-13}" width="18" height="15" rx="7.5" class="chip race" '
              f'style="fill:none;stroke-dasharray:2 2"/>')
        elif kind == "empty":
            e(f'<rect x="{x-7}" y="{ly-12}" width="14" height="12" rx="2" class="slotempty"/>')
        t(x + 12, ly, label, "small")
        x += len(label) * 6.9 + 40
    x += 6
    if not sources:
        x = None
    if x is None:
        t(W - 96, ly, f"Fifth 0.1.0 · Wren Ashdown · {page} · a design, not yet drawn by the page",
          "small", "end")
        return
    t(x, ly, "Came from", "small")
    x += 74
    for src, label in SOURCE.items():
        w = len(label) * 6.4 + 16
        e(f'<rect x="{x}" y="{ly-14}" width="{w}" height="18" rx="9" class="chip {src}"/>')
        t(x + w / 2, ly - 0.5, label, f"chiptext {src}", "middle", extra=' style="font-size:11px"')
        x += w + 6
    t(W - 96, ly, f"Fifth 0.1.0 · Wren Ashdown · {page} · a design, not yet drawn by the page",
      "small", "end")


def end():
    e("</svg>")
    return "\n".join(out) + "\n"
