#!/usr/bin/env python3 -I
"""Every word kept: finds each sentence of Fifth's descriptions in SRD 5.2.1.

Run by hand, with the SRD's text, which is not in the repository, named on
the command line:

    python3 -I systems/fifth/srd_words.py /path/to/srd-5.2.1.txt [--list] [--quiet] [--verbose] [--dir=DIR]

It reads the `description` of each row of Fifth's CSV files (in the folders by
subject beside it) and of each
definition in its `.charmrpg` files, takes the marks of prose out (what
`charming_rpg_dsl::prose::plain` does: paragraphs, `**strong**`, `*emphasis*`,
lists, tables, escapes), splits what is left into sentences (and a table
into its rows), and looks for each in the SRD's text. Both sides are made
alike first: case, spaces, hyphens, quotation marks and every other
character which is not a letter or a digit are dropped, so a hyphenated
line end of the PDF's text and a curly quotation mark do not matter, and a
lost, changed or added word does.

A description with a sentence not found is listed, by file and row. Those
in ALLOWED are Fifth's own words by design, each with why, and pass.
Exit status is 1 if any other fails.
"""
import csv
import glob
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))

# Fifth's own words by design (see Rules for the work in PLAN.md: where the SRD
# gives a thing only as a table row, its description reads the table in
# Fifth's words), by file, then the reason. A row of a file named here
# passes; a name in a row's id is given as `file:id`.
ALLOWED = {
    "armour.csv": "the SRD gives armour as a table row; Fifth reads it in its own words",
    "weapons.csv": "the SRD gives weapons as a table row; Fifth reads it in its own words",
    "lineages.csv": "the SRD gives lineages as table rows (Draconic Ancestors, Elven Lineages, Gnomish Lineages, Fiendish Legacies); Fifth reads them in its own words",
    "skills.csv": "the SRD gives a skill as a line of a table; Fifth reads it in its own words",
    "monster_attacks.csv": "a monster's attack is a stat block's line; Fifth reads it from its values",
    "monster_powers.csv": "a monster's power is a stat block's line; Fifth reads it from its values",
    "monster_recharges.csv": "a monster's power is a stat block's line; Fifth reads it from its values",
    "monster_area_recharges.csv": "a monster's power is a stat block's line; Fifth reads it from its values",
    "monsters.csv": "a monster's own line; Fifth writes the stat block from its values",
    # The SRD's own text breaks where its class tables and pages are
    # interleaved with a sentence: the words are there, not in one run
    "class_features.csv:bardic_inspiration": "the SRD's text runs the Bard Features table into this sentence",
    "class_features.csv:spellcasting": "the SRD's text runs the class table into this sentence",
    "class_features.csv:monks_focus": "the SRD's text runs the class table into this sentence",
    "class_features.csv:sorcerer_spellcasting": "the SRD's text runs the class table into this sentence",
    "class_features.csv:pact_magic": "the SRD's text runs the class table into this sentence",
    "spells.csv:antilife_shell": "the SRD's text breaks a sentence at a page",
    "spells.csv:antipathy_sympathy": "the SRD's text breaks a sentence at a page",
    "spells.csv:find_the_path": "the SRD's text breaks a sentence at a page",
    "creation.charmrpg:neutral": "an alignment, in Fifth's words after the SRD's",
    "creation.charmrpg:point_buy": "the SRD points to its Ability Score Point Costs table; Fifth says the costs",
    "gear.csv:glass_bottle": "the SRD's text runs the fraction of 1½ pints into 11/2",
    "gear.charmrpg:rations": "the SRD points to its Malnutrition rule; Fifth says it",
    # What the rules say in Fifth's words, not the SRD's: a status says what
    # it does while it lasts, a class says what it is, a language is a name
    "backgrounds.charmrpg": "a kit or a trained tool, in Fifth's words",
    "barbarian.charmrpg": "a status the rules apply, in Fifth's words",
    "class_features.charmrpg": "a status the rules apply, in Fifth's words",
    "classes.charmrpg": "a class's first line, in Fifth's words (Plain words first, in BACKLOG.md)",
    "early_features.charmrpg": "a status the rules apply, in Fifth's words",
    "features.charmrpg": "a status the rules apply, in Fifth's words",
    "kits.charmrpg": "a choice of gold, in Fifth's words",
    "languages.charmrpg": "the SRD has no description of a language; Fifth's own",
    "levels.charmrpg": "how hit points are taken, in Fifth's words",
    "magic_items.charmrpg": "an item's effect as the rules play it, in Fifth's words",
    "metamagic.charmrpg": "a status the rules apply, in Fifth's words",
    "monster_powers.charmrpg": "a status a monster's power puts on its target, in Fifth's words",
    "species.charmrpg": "a size, a casting ability and a status, in Fifth's words",
    "spell_patterns.charmrpg": "a status the rules apply, in Fifth's words",
    "spells.charmrpg": "a status a spell puts on its target, in Fifth's words",
    "spells_on_hit.charmrpg": "a status the rules apply, in Fifth's words",
    "spell_summons.charmrpg": "a summoned creature, in Fifth's words",
    "spell_zones.charmrpg": "a zone a spell makes, in Fifth's words",
    "srd_classes.charmrpg": "a class's first line, in Fifth's words (Plain words first, in BACKLOG.md)",
    "subclass_features.charmrpg": "a status the rules apply, in Fifth's words",
    "system.charmrpg": "the game's own line",
    "toolbox.charmrpg": "a status the rules apply, in Fifth's words",
    "wild_shape.charmrpg": "a status the rules apply, in Fifth's words",
}

PROSE_FILES = "*.charmrpg"


# The SRD's text runs a page's footer into a sentence: "System Reference
# Document 5.2.1", then the page's number, on lines of their own.
PAGE_BREAK = re.compile(r"System Reference Document 5\.2\.1\s*\n\s*\d+\s*\n")


def key(text):
    text = text.lower().replace("­", "")
    return re.sub(r"[^0-9a-z]", "", text)


def unescape(text):
    return re.sub(r"\\([*|\\-])", "\x00\\1", text)


def plain(text):
    """The marks taken out, as charming_rpg_dsl::prose::plain reads them."""
    text = text.replace("\r\n", "\n").replace("\r", "\n")
    blocks = []
    para = []

    def flush():
        if para:
            blocks.append(" ".join(l.strip() for l in para))
            para.clear()

    lines = text.split("\n")
    i = 0
    while i < len(lines):
        line = lines[i].strip()
        if not line:
            flush()
        elif line.startswith("|"):
            flush()
            rows = []
            while i < len(lines) and lines[i].strip().startswith("|"):
                row = lines[i].strip()
                cells = [c.strip() for c in re.split(r"(?<!\\)\|", row.strip("|"))]
                if not all(re.fullmatch(r":?-{3,}:?", c) for c in cells):
                    rows.append(" | ".join(cells))
                i += 1
            blocks.append("\n".join(rows))
            continue
        elif line.startswith("- "):
            flush()
            items = []
            while i < len(lines) and lines[i].strip().startswith("- "):
                items.append(lines[i].strip())
                i += 1
            blocks.append("\n".join(items))
            continue
        else:
            para.append(line)
        i += 1
    flush()
    out = "\n\n".join(blocks)
    out = unescape(out)
    out = re.sub(r"\*\*(?=\S)(.+?)(?<=\S)\*\*", r"\1", out)
    out = re.sub(r"\*(?=\S)([^*\n]+?)(?<=\S)\*", r"\1", out)
    return out.replace("\x00", "")


def sentences(text):
    """Sentences of plain text, a table's or a list's lines each their own."""
    out = []
    for line in plain(text).split("\n"):
        for s in re.split(r"(?<=[.!?:])\s+|(?<=[.!?:][)”\"’])\s+", line):
            if len(key(s)) >= 3:
                out.append(s)
    return out


def rows(here=HERE):
    """(where, id, description) of each description Fifth has."""
    for path in sorted(glob.glob(os.path.join(here, "*", "*.csv"))):
        name = os.path.basename(path)
        with open(path, newline="", encoding="utf-8") as f:
            for n, row in enumerate(csv.DictReader(f), start=2):
                if row.get("description", "").strip():
                    ident = row.get("id") or row.get("SKILL") or str(n)
                    yield name, ident, row["description"]
    for path in sorted(glob.glob(os.path.join(here, PROSE_FILES))):
        name = os.path.basename(path)
        src = open(path, encoding="utf-8").read()
        pat = re.compile(
            r'^[ \t]*description\s*=\s*(?:"((?:[^"\\]|\\.)*)"|<<-?(\w+)\n(.*?)\n[ \t]*\2$)',
            re.M | re.S,
        )
        for m in pat.finditer(src):
            before = src[: m.start()]
            blk = list(re.finditer(r'^(\w+)\s+"([^"]+)"', before, re.M))
            ident = blk[-1].group(2) if blk else "?"
            if m.group(1) is not None:
                text = m.group(1).replace('\\"', '"').replace("\\n", "\n").replace("\\\\", "\\")
            else:
                lines = m.group(3).split("\n")
                pad = min((len(l) - len(l.lstrip()) for l in lines if l.strip()), default=0)
                text = "\n".join(l[pad:] for l in lines)
            yield name, ident, text


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    flags = [a for a in sys.argv[1:] if a.startswith("--")]
    here = next((f[6:] for f in flags if f.startswith("--dir=")), HERE)
    if len(args) != 1:
        print(__doc__)
        return 2
    srd = key(PAGE_BREAK.sub("\n", open(args[0], encoding="utf-8").read()))
    passed = allowed = failed = 0
    by_file = {}
    for name, ident, desc in rows(here):
        missing = [s for s in sentences(desc) if key(s) not in srd]
        if not missing:
            passed += 1
            by_file.setdefault(name, [0, 0])[0] += 1
            continue
        if name in ALLOWED or f"{name}:{ident}" in ALLOWED:
            allowed += 1
            by_file.setdefault(name, [0, 0])[0] += 1
            continue
        failed += 1
        by_file.setdefault(name, [0, 0])[1] += 1
        if "--quiet" not in flags:
            shown = missing if "--verbose" in flags else missing[:1]
            print(f"{name} {ident}: {len(missing)} sentence(s) not found")
            for s in shown:
                print(f"    {s[:300] if '--verbose' in flags else s[:100]!r}")
    total = passed + allowed + failed
    print(f"{total} descriptions: {passed} found in the SRD, {allowed} Fifth's own words (allowed), {failed} failed")
    if "--list" in flags:
        for name, (p, f) in sorted(by_file.items()):
            print(f"  {name}: {p} pass, {f} fail")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
