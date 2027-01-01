#!/bin/bash
# Plays Fifth through Charming's page, against the whole stack (a server with
# real Dex and PostgreSQL, in Docker), as Charming's own scripts/test-web.sh
# does for its content: Charming at ../charming-rpg (at CHARMING_REV, see
# README.md), with Fifth's game system and scenarios (and their themes and tile
# sets) mounted as its content. It works on a copy of Charming, with its own secrets,
# volumes and ports, so it touches nothing of a stack set up there, and removes
# it all afterwards. Needs Docker, OpenSSL and Node, and ports 17910 and 15590
# free. FIFTH_WEB_TEST_PORT, FIFTH_WEB_TEST_DEX_PORT and FIFTH_WEB_TEST_PROJECT
# choose others, so two trees can run it at once. Anything after the script's
# name goes to Playwright, e.g. `scripts/test-web.sh --grep phone`. The results
# are kept in web-tests/test-results, with the server's, Dex's and
# PostgreSQL's logs, with timestamps, in its stack-logs/. A run first removes
# whatever an earlier run of its project left, e.g. one killed outright, and the
# last run's image, which is kept until then.
# FIFTH_WEB_TEST_KEEP=1 leaves the stack running afterwards, and says its
# folder; FIFTH_WEB_TEST_USE=<that folder> runs against it, without building
# or starting anything, and leaves it. Remove one kept with `docker compose -p
# <project> down -v` in its folder, then the folder.
set -euo pipefail

ROOT=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
CHARMING=${CHARMING:-$ROOT/../charming-rpg}
CHARMING=$(cd -- "$CHARMING" && pwd)
PORT=${FIFTH_WEB_TEST_PORT:-17910}
DEX_PORT=${FIFTH_WEB_TEST_DEX_PORT:-15590}
PROJECT=${FIFTH_WEB_TEST_PROJECT:-fifth-web-test}
RESULTS="$ROOT/web-tests/test-results"

if [ ! -f "$CHARMING/scripts/setup.sh" ] || [ ! -f "$CHARMING/web-tests/tests/helpers.js" ]; then
    echo "Charming is not at $CHARMING: check it out there at the revision in CHARMING_REV (see README.md)." >&2
    exit 2
fi
if [ -n "$(git -C "$CHARMING" status --porcelain --untracked-files=no)" ]; then
    echo "Charming at $CHARMING has changes not committed, which the stack would not have as the tests do." >&2
    exit 2
fi

if [ -n "${FIFTH_WEB_TEST_USE:-}" ]; then STACK=$FIFTH_WEB_TEST_USE; else STACK=$(mktemp -d); fi
TARFILE=$(mktemp)

# Removes what the compose project has, by the labels compose gives it: its
# containers, networks and volumes, whether or not the folder it was started
# from is still there. A run which was killed (SIGKILL, or a cancelled job)
# leaves its stack behind, volumes with their own secrets included, and
# PostgreSQL then refuses the next run's passwords (as Charming's
# scripts/test-web.sh does)
remove_project() {
    local kind
    docker ps -aq --filter "label=com.docker.compose.project=$PROJECT" | xargs -r docker rm -f -v >/dev/null 2>&1 || true
    for kind in network volume; do
        docker "$kind" ls -q --filter "label=com.docker.compose.project=$PROJECT" | xargs -r docker "$kind" rm -f >/dev/null 2>&1 || true
    done
}

# shellcheck disable=SC2329 # run by the trap below
finish() {
    local service
    rm -f "$TARFILE"
    # Each service's log, with the time of each line, beside the traces, so a
    # failed or flaky test can be read against what the server said then
    mkdir -p "$RESULTS/stack-logs"
    for service in $(cd "$STACK" && docker compose -p "$PROJECT" ps -a --services 2>/dev/null); do
        (cd "$STACK" && docker compose -p "$PROJECT" logs --timestamps --no-color "$service") >"$RESULTS/stack-logs/$PROJECT-$service.log" 2>&1 || true
    done
    [ -z "${FIFTH_WEB_TEST_USE:-}${FIFTH_WEB_TEST_KEEP:-}" ] || return 0
    (cd "$STACK" && docker compose -p "$PROJECT" down -v >/dev/null 2>&1) || true
    remove_project
    rm -rf "$STACK"
}
trap finish EXIT

if [ -z "${FIFTH_WEB_TEST_USE:-}" ]; then
    # What an earlier run of this project left, e.g. one killed outright
    remove_project
    # The last run's image goes before this one is built, as in Charming's
    # scripts/test-web.sh. Built over it, the new image takes its name, and
    # Docker may clear away the old one's unpacked layers just as the new one is
    # unpacked onto them ("parent snapshot ... does not exist")
    docker image rm -f "$PROJECT-charming" >/dev/null 2>&1 || true
    # Charming as it is, but for its own game systems and scenarios, and its
    # tests: Fifth's are the content. Its themes and tile sets are Charming's
    # (themes and tilesets here are links to them)
    (cd "$CHARMING" && git ls-files -co --exclude-standard | grep -vxFf <(git ls-files -d) | grep -v -e '^web-tests/' -e '^content/systems/' -e '^content/scenarios/' -e '^content/layers/' | tar -cf "$TARFILE" -T - 2>/dev/null)
    tar -x -C "$STACK" -f "$TARFILE"
    # Fifth's are mounted, not built in, so the image is of Charming alone and
    # Docker builds it again only as Charming changes, not for each change to
    # Fifth. They are in deploy/, which Charming's .dockerignore leaves out
    fifth=$STACK/deploy/fifth-content
    mkdir -p "$fifth"
    (cd "$ROOT" && git ls-files -co --exclude-standard systems scenarios | grep -vxFf <(git ls-files -d) | tar -cf - -T -) | tar -x -C "$fifth"
    chmod -R a+rX "$fifth"
    cat >"$STACK/deploy/fifth-content.yml" <<'END'
services:
  charming:
    volumes:
      - ./deploy/fifth-content/systems:/app/content/systems:ro
      - ./deploy/fifth-content/scenarios:/app/content/scenarios:ro
END
    # The image's build keeps its target in a cache of its own (CHARMING_CACHE, the
    # project's name); every file is newer than any build in it
    find "$STACK" -type f -exec touch {} +

    echo "Starting the stack, which takes a while the first time."
    cd "$STACK"
    # The tests sign in with Dex's passwords (see Charming's scripts/setup.sh)
    export CHARMING_LOCAL_SIGN_IN=yes
    export COMPOSE_PROJECT_NAME=$PROJECT CHARMING_PORT=$PORT DEX_PORT=$DEX_PORT CHARMING_CACHE=$PROJECT
    export COMPOSE_FILE=docker-compose.yml:deploy/fifth-content.yml
    # Its log is in deploy/ too: a new file beside the source is a new build
    if ! scripts/setup.sh >deploy/setup.log 2>&1; then
        tail -30 deploy/setup.log
        exit 1
    fi
    for _ in $(seq 1 60); do
        curl -skf "https://localhost:$PORT/api/v1/version" >/dev/null && break
        sleep 1
    done
    if ! curl -skf "https://localhost:$PORT/api/v1/version" >/dev/null; then
        echo "The server did not come up (port $PORT)."
        docker compose ps || true
        docker compose logs --tail 40 charming || true
        exit 1
    fi
fi

cd "$ROOT/web-tests"
# Playwright refuses a newer Ubuntu than it knows, so it is given 24.04's
# build, which runs there.
if [ -z "${PLAYWRIGHT_HOST_PLATFORM_OVERRIDE:-}" ] && [ -r /etc/os-release ]; then
    # shellcheck source=/dev/null
    ubuntu=$(. /etc/os-release && [ "${ID:-}" = ubuntu ] && echo "${VERSION_ID:-}")
    if [ -n "$ubuntu" ] && [ "${ubuntu%%.*}" -gt 24 ]; then
        arch=x64
        [ "$(uname -m)" = aarch64 ] && arch=arm64
        export PLAYWRIGHT_HOST_PLATFORM_OVERRIDE="ubuntu24.04-$arch"
    fi
fi
npm ci --silent
if ! installed=$(npx playwright install chromium 2>&1); then
    echo "$installed" >&2
    echo "Playwright could not install Chromium (see above); the page's tests cannot run." >&2
    exit 1
fi

export CHARMING_WEB_URL="https://localhost:$PORT"
export CHARMING_WEB_CREDENTIALS="$STACK/deploy/dex/credentials.generated"
export CHARMING_WEB_RESULTS="$RESULTS"
export FIFTH_CHARMING="$CHARMING"
[ -z "${FIFTH_WEB_TEST_KEEP:-}" ] || echo "The stack is kept in $STACK (project $PROJECT)."
npx playwright test "$@"
