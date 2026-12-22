# Fifth: the licence, and where Fifth has gone outside it

Fifth is meant to use only material from the System Reference Document
5.2.1 (SRD 5.2.1). This file records what that licence asks, and every
place where Fifth has not kept to it: what was found before the move to
SRD 5.2.1, and anything found or added while it was done.

Checked against the SRD 5.2.1 PDF (`SRD_CC_v5.2.1.pdf`, from the address
in `NOTICE.md`), and, for where older material came from, the SRD 5.1 PDF
(`SRD_CC_v5.1.pdf`). This is a record for the project, not
legal advice.

## What the licence asks

SRD 5.2.1 is licensed under Creative Commons Attribution 4.0 International
(CC-BY-4.0). Its Legal Information page asks three things:

1. **The attribution statement**, word for word, in any work using it. It
   is in `NOTICE.md`
2. **No other attribution** to the SRD's publisher, its parent or
   affiliates
3. A work **may** say it is "compatible with fifth edition"

CC-BY-4.0 licenses the SRD's text and names. It grants no trademark
rights, and nothing outside the SRD. Its conditions bind when the material
is shared. SRD 5.1 has the same licence, with its own attribution
statement.

## Where SRD 5.1 may be used

SRD 5.1 remains available, for the 2014 rules, alongside SRD 5.2.1, under the same licence. Fifth follows SRD 5.2.1 first. Where SRD 5.2.1 says nothing of something a table needs, and SRD 5.1 does, Fifth may use SRD 5.1's, as an edge case:

* Only where SRD 5.2.1 has nothing, never in place of what it says
* Recorded in the table below, saying what was taken from SRD 5.1 and why, as any departure is
* With SRD 5.1's own attribution statement added to `NOTICE.md`, as its licence asks, the first time it is used

## Format shifting

Section 2(a)(4) of CC-BY-4.0, "Media and formats; technical modifications
allowed", lets a licensee use the material "in all media and formats
whether now known or hereafter created, and to make technical
modifications necessary to do so", and says "simply making modifications
authorized by this Section 2(a)(4) never produces Adapted Material". It
is what lets Fifth write the SRD in HCL and CSV. By kind of block:

* **Text** (`description`, the text columns of tables): the SRD's words,
  word for word, checked by the audit (see Rules for the work in PLAN.md). A copy, in a new
  format
* **Text laid out** (paragraphs, a trait's name in bold, lists, tables,
  long text folded behind "more"): the same words, arranged to be read on
  a page. A change of format by Section 2(a)(4). Were it an arrangement,
  Section 1's "translated, altered, arranged, transformed", it is Adapted
  Material, which Section 2(a)(1)(B) licenses, with the modification
  indicated (Section 3(a)(1)(B), as NOTICE.md does). Much of it puts back
  the SRD's own layout, which the CSV files lose: its traits' names in
  bold, its paragraphs apart, a Potion of Healing's table. Words left out,
  reworded, or a summary shown in place of the SRD's text are Fifth's
  Rules for the work's to forbid (see PLAN.md), not the licence's
* **A header as values** (a spell's Casting Time, Range, Components and
  Duration, a trap's severity, levels, trigger and duration, a magic item's
  rarity and attunement, and its charges and what returns them): the SRD's
  own words, taken out of the text and written as values of the definition,
  checked against the SRD's header by `srd_words.py` as the text is. A
  change of format, as a table row written as values is
* **Numbers and names** (definitions, table rows: a spell's level and
  range, a monster's stat block, an item's cost): the SRD's, written as
  values. A change of format
* **Rules as blocks** (actions, procedures, rules, reactions, statuses,
  roll modifiers): a change of format where they do what the SRD says. An
  adaptation where Fifth fills in what the SRD leaves to the GM, or plays
  a rule differently, which Section 3(a)(1)(B) asks to be indicated.
  Fifth's comments note them beside the blocks, and the larger ones are in
  "Where Fifth differs from the SRD" in PLAN.md; whether every one is noted has not been
  checked
* **Fifth's own**: the sheet, creation's steps and words, the scenario, and
  the monsters' tactics. Not SRD material, so not licensed by it, and
  nothing of the SRD's is in them but what the attribution covers

Attribution (Section 3(a)(1)) applies in every format: `NOTICE.md`, and the
head of `system.charmrpg`. Material from outside the SRD is licensed in no
format, and trademarks in none (Section 2(b)(2)).

## Where Fifth stands

Everything in the record below is fixed. Fifth was kept private until
then, so none of it was shared while it was in Fifth.

## The record

Status: **open** (still in Fifth), **fixed** (with the change that fixed
it), or **accepted** (kept on purpose, with why).

### Found before the move to SRD 5.2.1

The first version of Fifth was written before this record was kept, and a
check found the following in it. Each is described by its kind alone, as
naming the books it came from, or quoting it, would publish again what
was removed.

| # | What | Where it came from | Status |
|---|---|---|---|
| L-1 | No attribution statement anywhere in Fifth | | **fixed**: SRD 5.2.1's statement is in `NOTICE.md` and at the head of `system.charmrpg` |
| L-2 | Another attribution, and trademarks, in the system's description and in comments | | **fixed**: removed. `scripts/check-marks.sh` keeps them out |
| L-3 | Two feats | A published book; in no SRD | **fixed**: removed |
| L-4 | Three backgrounds' features | A published book; in no SRD | **fixed**: removed. Backgrounds have no feature in SRD 5.2.1 |
| L-5 | A way of working out how hard a fight is | A published book; in no SRD | **fixed**: replaced by SRD 5.2.1's XP budget per character |
| L-6 | An older version of a feat | A published book; SRD 5.2.1 has a feat of the same name, worded and working differently | **fixed**: replaced by SRD 5.2.1's |
| L-7 | One of the ten trinkets | A published book; the other nine are on SRD 5.2.1's Trinkets table | **fixed**: replaced by SRD 5.2.1's ninth trinket |
| L-8 | Subraces (hill dwarf, high elf, lightfoot halfling) and their older traits | SRD 5.1, not 5.2.1. Licensed, with SRD 5.1's attribution while it was used | **fixed**: SRD 5.2.1's nine species, with their lineages |
| L-9 | Shelter of the Faithful and the Dueling fighting style | SRD 5.1, as L-8 | **fixed**: removed; Archery and Two-Weapon Fighting from SRD 5.2.1 added |
| L-10 | Drow poison, and the short-term madness table | SRD 5.1, as L-8 | **fixed**: Malice, and Mental Stress, from SRD 5.2.1's Gameplay Toolbox |
| L-11 | SRD 5.1's versions of names SRD 5.2.1 shares: the classes' early features, Inspiration, the conditions, and spells such as Sleep | SRD 5.1 | **fixed**: everything Fifth has follows SRD 5.2.1's rules. Where it falls short of them, PLAN.md says so: a difference of rules, not of licence |

The scenarios, The Crypt and The Drowned Temple, are Fifth's own. The
themes and tile sets they share are Charming's, under its own licences.

### Found or added during the move

| # | What | Where it came from | Where | Status |
|---|---|---|---|---|
| L-12 | No indication that the SRD's material is modified, which CC-BY-4.0 Section 3(a)(1)(B) asks for. Writing it in the DSL is a change of format (Section 2(a)(4)), which makes no Adapted Material, but Fifth also rewords it and changes or fills in rules | CC-BY-4.0 | NOTICE.md | **fixed**: NOTICE.md says so. See Format shifting, above |

Nothing from outside SRD 5.2.1 has been added. What Fifth adds of its own
is mechanics the SRD leaves to the GM, written in Fifth's words, and not
licensed material:

* Malice's blindness lasts the same hour as its poison, rather than "while
  Poisoned in this way"
* "Beyond high" for a fight over the high XP budget, which SRD 5.2.1 does
  not name
* The language descriptions, which SRD 5.2.1 does not have
