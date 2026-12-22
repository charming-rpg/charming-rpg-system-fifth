#!/bin/bash
# Runs `charming-rpg check` over Fifth, alone and with each of its
# scenarios, and `charming-rpg fmt --check` over all of it, with the
# command built from the checkout of Charming beside this one, at
# ../charming-rpg (see README.md). It checks each one, then fails if any had
# errors or warnings, if a document's link to a line of content has drifted
# (scripts/check-anchors.py), or if a trademark is found (scripts/check-marks.sh).
set -uo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT" || exit 1

# CHARMING may name another checkout. Each has a target folder of its own, as
# Cargo takes two checkouts of one workspace for the same crates
# CHARMING may name another checkout. Each has a target folder of its own, as
# Cargo takes two checkouts of one workspace for the same crates
CHARMING=${CHARMING:-../charming-rpg}
TARGET=${CARGO_TARGET_DIR:-$ROOT/target}/charming-rpg-$(realpath "$CHARMING" | sha256sum | cut -c1-12)
cargo build -q --manifest-path "$CHARMING/Cargo.toml" --target-dir "$TARGET" -p charming-rpg-cli || exit 1
BIN="$TARGET/debug/charming-rpg"

failed=0
check() {
    if ! out=$("$BIN" check --warnings-as-errors "$@" 2>&1); then
        echo "charming-rpg check $*"
        echo "$out"
        echo
        failed=1
    fi
}

check systems/fifth
for scenario in scenarios/*/; do
    check systems/fifth "${scenario%/}"
done
"$BIN" fmt --check systems/fifth scenarios/* || failed=1
python3 -I scripts/check-anchors.py || failed=1
# README.md's link to the language names the revision in CHARMING_REV
if ! grep -q "charming-rpg/charming-rpg/blob/$(cat CHARMING_REV)/DSL.md" README.md; then
    echo "README.md's link to DSL.md does not name the revision in CHARMING_REV: scripts/pin.sh writes both"
    failed=1
fi
scripts/check-marks.sh || failed=1
exit $failed
