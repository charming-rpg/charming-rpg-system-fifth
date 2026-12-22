#!/bin/bash
# Runs the checks and every group of Fifth's tests against the checkout of
# Charming beside this one, then records its revision in CHARMING_REV, and in
# README.md's link to the language at that revision. It
# refuses a checkout with uncommitted changes, because no revision names them.
set -uo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd "$ROOT" || exit 1

CHARMING=../charming-rpg
if [ -n "$(git -C "$CHARMING" status --porcelain --untracked-files=no)" ]; then
    echo "Charming at $CHARMING has changes not committed: commit them, or test a revision which has none"
    exit 1
fi
scripts/check.sh || exit 1
scripts/test.sh || exit 1
git -C "$CHARMING" rev-parse HEAD >CHARMING_REV
# README.md links to the language at that revision
sed -i -E "s#(charming-rpg/charming-rpg/blob/)[0-9a-f]{40}(/DSL\.md)#\1$(cat CHARMING_REV)\2#" README.md
echo "CHARMING_REV is now $(cut -c1-8 CHARMING_REV)"
