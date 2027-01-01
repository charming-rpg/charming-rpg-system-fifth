#!/bin/bash
# Runs Fifth's tests, by group, against Charming's crates in the checkout
# beside this one, at ../charming-rpg (see README.md).
#
#   scripts/test.sh                 every group
#   scripts/test.sh creation gm     one or more groups
#   scripts/test.sh fifth           every group but engine
#   scripts/test.sh list            the groups and their test files
#
# Groups:
#   creation  characters made and levelled, the slowest by far
#   maps      zones, hazards, walls, moving and travel
#   gm        monsters, and what the GM and the rules run
#   play      class features, combat, spells, items and the scenarios
#   engine    Charming, with Fifth as its sample: the browser's module, time
#             passing, the library and speed. Fifth is data, so a change to
#             it does not change what these test: CI runs them as CHARMING_REV
#             moves, as they change themselves, and every night (see
#             scripts/tests-needed.sh)
#
# It says so when the checkout is not at CHARMING_REV, the revision Fifth was
# last tested with. Each test program runs as soon as it is built, several
# at once (FIFTH_TEST_JOBS, half the cores by default).
set -uo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT" || exit 1

CREATION="fifth_creation"
MAPS="fifth_maps fifth_triggers fifth_recipes fifth_travel fifth_flying"
GM="fifth_gm"
PLAY="fifth_play fifth_pages fifth_summons fifth_smoke fifth_added fifth_temple fifth_homebrew fifth_sent"
ENGINE="fifth_module_cut quiet_time library_again fight_speed rest_speed timeline_speed"
FIFTH="creation maps gm play"
ALL="$FIFTH engine"

tests_of() {
    case "$1" in
    creation) echo "$CREATION" ;;
    maps) echo "$MAPS" ;;
    gm) echo "$GM" ;;
    play) echo "$PLAY" ;;
    engine) echo "$ENGINE" ;;
    *) return 1 ;;
    esac
}

if [ "${1:-}" = list ]; then
    for g in $ALL; do printf '%-9s %s\n' "$g" "$(tests_of "$g")"; done
    exit 0
fi

# Every test file is in exactly one group
listed=" $CREATION $MAPS $GM $PLAY $ENGINE "
for f in tests/*.rs; do
    name=$(basename "$f" .rs)
    if [[ $listed != *" $name "* ]]; then
        echo "tests/$name.rs is in no group: add it to one in scripts/test.sh"
        exit 1
    fi
done

CHARMING=../charming-rpg
if [ ! -f "$CHARMING/Cargo.toml" ]; then
    echo "No checkout of Charming at $CHARMING: clone it there (see README.md)"
    exit 1
fi
pinned=$(cat CHARMING_REV)
at=$(git -C "$CHARMING" rev-parse HEAD 2>/dev/null || echo unknown)
dirty=""
[ -n "$(git -C "$CHARMING" status --porcelain --untracked-files=no 2>/dev/null)" ] && dirty=", with changes not committed"
if [ "$at" != "$pinned" ] || [ -n "$dirty" ]; then
    echo "Testing against Charming ${at:0:8}$dirty; Fifth was last tested with ${pinned:0:8} (CHARMING_REV)"
else
    echo "Testing against Charming ${at:0:8}, as CHARMING_REV says"
fi

groups=("$@")
[ ${#groups[@]} -eq 0 ] && read -ra groups <<<"$ALL"
[ "${groups[*]}" = fifth ] && read -ra groups <<<"$FIFTH"
names=()
for g in "${groups[@]}"; do
    if ! t=$(tests_of "$g"); then
        echo "No group $g: the groups are $ALL, and fifth is all but engine"
        exit 1
    fi
    read -ra more <<<"$t"
    names+=("${more[@]}")
done

args=()
for n in "${names[@]}"; do args+=(--test "$n"); done
programs=$(cargo test --no-run --message-format=json "${args[@]}" 2>/dev/null |
    python3 -Ic 'import json, sys
for line in sys.stdin:
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m.get("executable") and m["target"]["kind"] == ["test"]:
        print(m["target"]["name"], m["executable"])')
if [ -z "$programs" ]; then
    cargo test --no-run "${args[@]}"
    exit 1
fi

jobs=${FIFTH_TEST_JOBS:-$(($(nproc) / 2))}
log=$(mktemp -d "${TMPDIR:-/tmp}/fifth-tests.XXXXXX")
started=$SECONDS
# shellcheck disable=SC2016
echo "$programs" | xargs -P "$jobs" -L 1 bash -c '
    start=$SECONDS
    if "$2" -q >"$0/$1.log" 2>&1; then
        printf "    ok     %4ss  %s\n" $((SECONDS - start)) "$1"
    else
        printf "    FAILED %4ss  %s\n" $((SECONDS - start)) "$1"
        touch "$0/failed"
    fi' "$log"
failed=0
if [ -e "$log/failed" ]; then
    failed=1
    for f in "$log"/*.log; do
        grep -q -E "^test result: FAILED|panicked" "$f" && { echo; echo "---- $(basename "$f" .log):"; tail -40 "$f"; }
    done
fi
rm -rf "$log"
echo "${#names[@]} test programs in $((SECONDS - started)) seconds"
exit $failed
