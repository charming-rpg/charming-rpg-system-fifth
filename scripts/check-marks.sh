#!/bin/bash
# Refuses a publisher's or product's name or mark anywhere in Fifth (see
# Only the SRD, and no trademarks, in AGENTS.md). The one exception is the
# SRD's attribution, word for word. It prints each file and line it finds.
# A warhammer is a weapon in the SRD, so the game of that name is found by
# its longer names alone.
set -uo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT" || exit 1

MARKS="D&D|Dungeons ?& ?Dragons|Dungeon Master|Player'?s Handbook|Monster Manual|Wizards of the Coast|Hasbro|dndbeyond|D&D Beyond|Forgotten Realms|Faer[uû]n|Greyhawk|Pathfinder|Roll20|Foundry VTT|Fantasy Grounds|Owlbear Rodeo|GURPS|Genesys|Call of Cthulhu|Chaosium|Blades in the Dark|Shadowrun|Savage Worlds|Ironsworn|Fate Core|Warhammer ?(40|Fantasy|Age)|W40K|\b40K\b|Games Workshop|Age of Sigmar|\b5e\b|\b5E\b|\b5th edition"
ALLOWED=(NOTICE.md systems/fifth/NOTICE.md systems/fifth/system.charmrpg scripts/check-marks.sh)

exclude=()
for f in "${ALLOWED[@]}"; do exclude+=(":!$f"); done
if found=$(git grep -n -I -P "$MARKS" -- . "${exclude[@]}"); then
    echo "A trademark, where Fifth says \"fifth edition\", \"the SRD\" or \"Fifth\" (see AGENTS.md):"
    echo "$found"
    exit 1
fi
# The attribution's own file names the SRD's publisher and address only in
# the attribution: no other line of system.charmrpg may
if found=$(git grep -n -I -P "$MARKS" -- systems/fifth/system.charmrpg | grep -v -E '^systems/fifth/system\.charmrpg:([1-9]|1[0-2]):'); then
    echo "A trademark in system.charmrpg outside the attribution at its head:"
    echo "$found"
    exit 1
fi
