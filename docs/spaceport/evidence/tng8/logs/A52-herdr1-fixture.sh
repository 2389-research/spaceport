#!/usr/bin/env bash
# A52 operating-agent journey on a private Herdr 1 fixture.
# Records every operator command: exit code, output size and duration.
set -uo pipefail
F=/tmp/a52-h1
J=$F/journey
SP=/Users/clint/code/spaceport/target/debug/spaceport
HERDR=/opt/homebrew/bin/herdr

# ---- fixture ---------------------------------------------------------------
mkdir -p "$F"/{home,state,config,data,cache,run,tmp,work}
cat > "$F/env.sh" <<ENV
export HOME=$F/home
export TMPDIR=$F/tmp
export HERDR_TEST_TMPDIR=$F/tmp
export XDG_STATE_HOME=$F/state
export XDG_CONFIG_HOME=$F/config
export XDG_DATA_HOME=$F/data
export XDG_CACHE_HOME=$F/cache
export XDG_RUNTIME_DIR=$F/run
export PATH=/Users/clint/.local/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin
ENV
printf 'echo "REVIEWING patch set b"\n' > "$F/work/review-b.sh"
printf 'echo "QUESTION: apply patch 2? (y/n)"\n' > "$F/work/review-c.sh"

run() { env -i bash -c 'source "$0"; exec "$@"' "$F/env.sh" "$@"; }
h() { run "$HERDR" --session a52 "$@"; }
sp() { run "$SP" "$@"; }

run "$HERDR" --session a52 server >"$F/server.log" 2>&1 &
for _ in $(seq 1 60); do h status server >/dev/null 2>&1 && break; sleep 0.25; done
h workspace create --cwd "$F/work" --label review >"$F/fixture.log"
h tab create --label review --no-focus >>"$F/fixture.log"
h tab create --label review --no-focus >>"$F/fixture.log"
h pane run w1:p2 "sh $F/work/review-b.sh" >>"$F/fixture.log"
h pane run w1:p3 "sh $F/work/review-c.sh" >>"$F/fixture.log"
SOCK=$F/config/herdr/sessions/a52/herdr-client.sock
for _ in $(seq 1 60); do [ -S "$SOCK" ] && break; sleep 0.25; done
run "$SP" --socket "$SOCK" >"$F/app.log" 2>&1 &
for _ in $(seq 1 80); do [ -S "$F/state/spaceport/control.sock" ] && break; sleep 0.25; done
run "$SP" status --json > "$F/fixture-status.json"
h pane list --workspace w1 > "$F/fixture-panes-before.json"
h pane process-info --pane w1:p2 > "$F/fixture-p2-before.json"
h pane process-info --pane w1:p3 > "$F/fixture-p3-before.json"

# ---- journey ---------------------------------------------------------------
rm -rf "$J"; mkdir -p "$J"
printf 'step\tkind\tcommand\texit\tstdout_bytes\tstderr_bytes\tms\n' > "$J/index.tsv"
n=0
ms() { python3 -c 'import time;print(int(time.time()*1000))'; }
rec() {
  local kind=$1 label=$2 text=$3; shift 3
  n=$((n+1))
  local out err start end rc
  out=$J/$(printf '%02d' "$n")-$label.out
  err=$J/$(printf '%02d' "$n")-$label.err
  start=$(ms); "$@" >"$out" 2>"$err"; rc=$?; end=$(ms)
  printf '%02d\t%s\t%s\t%s\t%s\t%s\t%s\n' "$n" "$kind" "$text" "$rc" \
    "$(wc -c <"$out" | tr -d ' ')" "$(wc -c <"$err" | tr -d ' ')" "$((end-start))" >> "$J/index.tsv"
}

# 1. The client surface, from the executable alone.
rec spaceport help          "spaceport --help"          sp --help
rec spaceport skill         "spaceport skill"           sp skill
rec spaceport status        "spaceport status --json"   sp status --json
rec spaceport tab-list      "spaceport tab list --json" sp tab list --json
rec spaceport ui-help       "spaceport ui --help"       sp ui --help

# 2. Client-side observation of the two same-labelled review panes.
rec spaceport idle-p2 "spaceport ui agent-idle --pane w1:p2 --json" sp ui agent-idle --pane w1:p2 --json
rec spaceport idle-p3 "spaceport ui agent-idle --pane w1:p3 --json" sp ui agent-idle --pane w1:p3 --json
rec spaceport procs-p3 "spaceport processes --pane w1:p3 --json"    sp processes --pane w1:p3 --json

# 3. The skill hands panes to herdr; list them and find which one asked me.
rec herdr help      "herdr --help"                                  run "$HERDR" --help
rec herdr list      "herdr --session a52 pane list --workspace w1"  h pane list --workspace w1
rec herdr read-p2   "herdr --session a52 pane read w1:p2 --lines 20" h pane read w1:p2 --lines 20
rec herdr read-p3   "herdr --session a52 pane read w1:p3 --lines 20" h pane read w1:p3 --lines 20
rec herdr get-p3    "herdr --session a52 pane get w1:p3"            h pane get w1:p3

# 4. One bounded action on the exact target.
rec herdr focus-t3  "herdr --session a52 tab focus w1:t3" h tab focus w1:t3

# 5. Observe the outcome and the untouched sibling.
rec herdr list-after "herdr --session a52 pane list --workspace w1"        h pane list --workspace w1
rec herdr proc-p2    "herdr --session a52 pane process-info --pane w1:p2" h pane process-info --pane w1:p2
rec herdr proc-p3    "herdr --session a52 pane process-info --pane w1:p3" h pane process-info --pane w1:p3
rec herdr read-p2-after "herdr --session a52 pane read w1:p2 --lines 20"  h pane read w1:p2 --lines 20
rec spaceport status-after "spaceport status --json"                      sp status --json
