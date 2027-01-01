#!/bin/bash
# The tests a push needs, as prek runs it on `git push`: none to a branch, as
# its commits ran the play group and CI runs every group before it is merged;
# to trunk, a tag, or where it cannot tell, every group.
#
#   scripts/test-push.sh
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
# As prek and pre-commit say where a push goes
to=${PRE_COMMIT_REMOTE_BRANCH:-}
case "$to" in
refs/heads/trunk | trunk) why="this is pushed to trunk" ;;
refs/heads/*)
    echo "no tests: CI runs every group on the pull request"
    exit 0
    ;;
"") why="it is not said where this is pushed" ;;
*) why="this is pushed to $to, which is not a branch" ;;
esac
echo "every group: $why"
exec scripts/test.sh
