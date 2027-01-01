#!/bin/bash
# Says which of the tests a change needs, given the files it changes: "fifth",
# every group but engine, or "all". Fifth is data: a change to it does not
# change Charming, which the engine group tests, so that group runs only as
# Charming, those tests or how they are run change. CI asks it on a pull
# request, and runs them all every night.
#
#   scripts/tests-needed.sh FILE...
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
[ $# -gt 0 ] || { echo all; exit 0; }
engine=$(scripts/test.sh list | sed -n 's/^engine  *//p')
for file in "$@"; do
    case "$file" in
    CHARMING_REV | Cargo.toml | Cargo.lock | tests/support/* | scripts/test.sh | scripts/tests-needed.sh | .github/workflows/*)
        echo all
        exit 0
        ;;
    tests/*.rs)
        name=$(basename "$file" .rs)
        case " $engine " in *" $name "*) echo all; exit 0 ;; esac
        ;;
    esac
done
echo fifth
