#!/usr/bin/env bash
# ABOUTME: Prepares every pre-registered eval run in shuffled order, then runs
# ABOUTME: and grades them a few at a time. Resumable: finished runs are skipped.
#
# Usage: run-all.sh [PARALLEL]   (default 3)
# Then: judge.py, audit.py, score.py.
set -euo pipefail

PARALLEL=${1:-3}
EV=${EV:-/Users/Shared/spaceport-ablation}
HARNESS=$(cd "$(dirname "$0")" && pwd)
export EV
mkdir -p "$EV"
touch "$EV/key.tsv"

# Prepare once: three replicates of each task and condition.
if ! grep -qv pilot "$EV/key.tsv"; then
  for task in T1 T2; do for condition in A B C; do for rep in 1 2 3; do
    echo "$task $condition $rep"
  done; done; done | sort -R | while read -r task condition rep; do
    "$HARNESS/prepare.sh" "$task" "$condition" "$rep" >/dev/null
  done
fi

pending() {
  awk -F'\t' '$4 != "pilot" { print $1 }' "$EV/key.tsv" | while read -r id; do
    [ -f "$EV/grades/$id.json" ] || echo "$id"
  done
}

one() {
  "$HARNESS/run.sh" "$1" || echo "run $1 exited $?" >&2
  "$HARNESS/grade.sh" "$1" >/dev/null 2>&1 || echo "grade $1 failed" >&2
  # The build cache is the only large part; the repository stays as evidence.
  rm -rf "$EV/runs/$1/target"
  echo "finished $1"
}
export -f one
export HARNESS
pending | xargs -P "$PARALLEL" -I{} bash -c 'one {}'
