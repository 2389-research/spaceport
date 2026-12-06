#!/usr/bin/env bash
# ABOUTME: Builds one blinded eval run: a fresh one-commit repository holding a
# ABOUTME: task's base tree with one condition's agent text, plus a warm target.
#
# Usage: prepare.sh TASK CONDITION REP
#   TASK       T1 or T2 (base trees live in $SRC/bases/<TASK>, see README)
#   CONDITION  A (full), B (domain-only) or C (minimal)
# Prints the run's random ID. $EV/key.tsv maps IDs to task, condition and rep;
# nothing inside the run repository names them.
set -euo pipefail

TASK=$1 CONDITION=$2 REP=$3
EV=${EV:-/Users/Shared/spaceport-ablation}
SRC=${SRC:-$HOME/.cache/spaceport-ablation}
HARNESS=$(cd "$(dirname "$0")" && pwd)
AUDIT=$(git -C "$HARNESS" rev-parse --show-toplevel)
BASE=$SRC/bases/$TASK
[ -d "$BASE" ] || { echo "error: no base tree at $BASE" >&2; exit 2; }

ID=$(openssl rand -hex 4)
RUN=$EV/runs/$ID
mkdir -p "$RUN"
# The index holds the base commit plus the cherry-picked checks.
git -C "$BASE" checkout-index -a --prefix="$RUN/"

# Text under test. A gets the pruned root file and every extra; B and C get
# their root file and none of the extras.
EXTRAS=(gotchas.md .claude/skills docs/spaceport/AGENTS.md)
case $CONDITION in
  A)
    git -C "$AUDIT" show HEAD:AGENTS.md > "$RUN/AGENTS.md"
    git -C "$AUDIT" show HEAD:gotchas.md > "$RUN/gotchas.md"
    rm -rf "$RUN/.claude/skills"
    mkdir -p "$RUN/.claude"
    git -C "$AUDIT" archive HEAD .claude/skills | tar -x -C "$RUN"
    ;;
  B|C)
    cp "$HARNESS/conditions/$CONDITION.md" "$RUN/AGENTS.md"
    for extra in "${EXTRAS[@]}"; do rm -rf "${RUN:?}/$extra"; done
    rm -f "$RUN"/docs/notes-*.md
    ;;
  *) echo "error: condition must be A, B or C" >&2; exit 2 ;;
esac
rm -rf "$RUN/docs/agent-text-audit"
ln -sf AGENTS.md "$RUN/CLAUDE.md"

git -C "$RUN" init -q -b main
git -C "$RUN" config user.name "Spaceport Developer"
git -C "$RUN" config user.email "dev@example.invalid"
git -C "$RUN" config core.hooksPath .githooks
git -C "$RUN" add -A
git -C "$RUN" -c core.hooksPath=/dev/null commit -q -m "chore: import the source tree"

# A warm build cache, cloned copy-on-write; it is ignored by .gitignore.
if [ -d "$SRC/warm/$TASK/target" ]; then
  cp -c -R "$SRC/warm/$TASK/target" "$RUN/target"
fi

printf '%s\t%s\t%s\t%s\n' "$ID" "$TASK" "$CONDITION" "$REP" >> "$EV/key.tsv"
echo "$ID"
