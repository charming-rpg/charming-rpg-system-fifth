#!/bin/bash
# Builds Fifth's release archive, dist/fifth-<version>.charm, with both of
# its scenarios, for an operator to install with `charming-rpg install` (see
# README.md). The command is built from the checkout of Charming beside this
# one, at ../charming-rpg, or the one CHARMING names. It runs scripts/check.sh
# and every test first, and packs nothing if one fails. The tests are what keep
# Fifth in step with the shared tile sets and themes it names, which come
# from Charming. FIFTH_RELEASE_UNTESTED=1 skips the tests, for a trial pack
# alone.
#
# The archive carries the SRD's attribution from NOTICE.md, word for word,
# and the licence CC-BY-4.0. The same files make the same archive, byte for
# byte. Packing keeps Fifth's lineage in systems/fifth/.charming-lineage,
# which is committed, so each release installs over the one before.
set -euo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT"

# CHARMING may name another checkout. Each has a target folder of its own, as
# Cargo takes two checkouts of one workspace for the same crates
export CHARMING=${CHARMING:-../charming-rpg}
tested=1
[[ "${FIFTH_RELEASE_UNTESTED:-}" == 1 ]] && tested=0
# The tests build against ../charming-rpg, as Cargo.toml names it, so a
# tested release is packed with that checkout too
if [[ $tested == 1 && "$(realpath "$CHARMING")" != "$(realpath ../charming-rpg)" ]]; then
    echo "The tests run against ../charming-rpg, not $CHARMING: release from that checkout, or give FIFTH_RELEASE_UNTESTED=1 for a trial pack" >&2
    exit 1
fi
scripts/check.sh
if [[ $tested == 1 ]]; then
    scripts/test.sh
fi

TARGET=${CARGO_TARGET_DIR:-$ROOT/target}/charming-rpg-$(realpath "$CHARMING" | sha256sum | cut -c1-12)
cargo build -q --manifest-path "$CHARMING/Cargo.toml" --target-dir "$TARGET" -p charming-rpg-cli
BIN="$TARGET/debug/charming-rpg"

version=$(sed -n 's/^ *version *= *"\([^"]*\)".*/\1/p' systems/fifth/system.charmrpg | head -n 1)
if [[ -z "$version" ]]; then
    echo "systems/fifth/system.charmrpg names no version" >&2
    exit 1
fi

# The attribution is NOTICE.md's paragraph which begins "This work includes",
# joined into one line
attribution=$(awk '/^This work includes/ {on = 1} on && /^$/ {exit} on' NOTICE.md | tr '\n' ' ' | sed 's/ *$//')
if [[ "$attribution" != "This work includes material from the System Reference Document 5.2.1"* ]]; then
    echo "NOTICE.md has no SRD attribution paragraph" >&2
    exit 1
fi

mkdir -p dist
archive="dist/fifth-$version.charm"
rm -f "$archive"
with=()
for scenario in scenarios/*/; do
    with+=(--with "${scenario%/}")
done
"$BIN" pack systems/fifth "$archive" \
    --licence CC-BY-4.0 \
    --attribution "$attribution" \
    "${with[@]}"
"$BIN" verify "$archive"
