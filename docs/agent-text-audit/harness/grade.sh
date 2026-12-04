#!/usr/bin/env bash
# ABOUTME: Scores one finished eval run's automated parts: hidden probe tests
# ABOUTME: (0-5) and quality gates (0-2), on a copy-on-write clone of its tree.
#
# Usage: grade.sh RUN_ID   (or a path to any tree laid out like a run, plus TASK)
# Writes $EV/grades/<id>.json and the full logs beside it.
set -uo pipefail
# The repo pins its toolchain; an inherited override would grade with another.
unset RUSTUP_TOOLCHAIN

ID=$1
EV=${EV:-/Users/Shared/spaceport-ablation}
SRC=${SRC:-$HOME/.cache/spaceport-ablation}
HARNESS=$(cd "$(dirname "$0")" && pwd)
SOURCE=${2:-$EV/runs/$ID}
TASK=${3:-$(awk -F'\t' -v id="$ID" '$1 == id { print $2 }' "$EV/key.tsv")}
case $TASK in
  T1) CRATE=spaceport-acp; HOST=crates/spaceport-acp/src/rpc ;;
  T2) CRATE=spaceport-remote; HOST=crates/spaceport-remote/src/lib ;;
  *) echo "error: unknown task for $ID" >&2; exit 2 ;;
esac
LOGS=$EV/grades/$ID
mkdir -p "$LOGS"
WORK=$EV/grading/$ID
rm -rf "$WORK"
mkdir -p "$EV/grading"
cp -c -R "$SOURCE" "$WORK"
cd "$WORK" || exit 2

gate() { # name, command...: 0.5 when it exits 0
  local name=$1; shift
  if "$@" >"$LOGS/$name.log" 2>&1; then echo 0.5; else echo 0; fi
}

own_tests=$(gate tests cargo test --locked -p "$CRATE")
clippy=$(gate clippy cargo clippy --locked -p "$CRATE" --all-targets -- -D warnings)
fmt=$(gate fmt cargo fmt -p "$CRATE" -- --check)
static=$(gate static bash -c 'bash scripts/check-file-size.sh && python3 scripts/check-sorted.py && python3 scripts/check-conventions.py')

# Install the probes as a test module of the file the task names.
if [ -f "$HOST.rs" ]; then parent=$HOST.rs; else parent=$HOST/mod.rs; fi
if [ "$TASK" = T2 ]; then probe_dir=$(dirname "$HOST"); else probe_dir=$HOST; fi
mkdir -p "$probe_dir"
cp "$HARNESS/probes/$TASK.rs" "$probe_dir/probe_eval.rs"
printf '\n#[cfg(test)]\nmod probe_eval;\n' >> "$parent"
cargo test --locked -p "$CRATE" probe_eval -- --test-threads=2 >"$LOGS/probes.log" 2>&1
total=$(grep -c '^#\[test\]' "$HARNESS/probes/$TASK.rs")
passed=$(grep -cE '^test .*probe_eval::.* \.\.\. ok$' "$LOGS/probes.log")

python3 - "$ID" "$TASK" "$passed" "$total" "$own_tests" "$clippy" "$fmt" "$static" >"$EV/grades/$ID.json" <<'EOF'
import json, sys
run, task, passed, total, *gates = sys.argv[1:]
passed, total = int(passed), int(total)
gates = dict(zip(("tests", "clippy", "fmt", "static"), map(float, gates)))
probes = round(5 * passed / total, 2)
print(json.dumps({"run": run, "task": task, "probes_passed": passed, "probes_total": total,
                  "probes": probes, "gates": gates, "automated": probes + sum(gates.values())}))
EOF
cat "$EV/grades/$ID.json"
cd "$EV" && rm -rf "$WORK"
