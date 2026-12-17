#!/usr/bin/env bash
# A52 finding 4: how long a one-shot `herdr pane report-agent` state survives.
# Private Herdr session, fixture-only environment, three trials with distinct
# source IDs, each polling `pane get` every 0.1 s until the state is not blocked.
set -uo pipefail
F=/tmp/a52-decay
HERDR=/opt/homebrew/bin/herdr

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

run() { env -i bash -c 'source "$0"; exec "$@"' "$F/env.sh" "$@"; }
h() { run "$HERDR" --session a52decay "$@"; }
say() { printf '\n$ %s\n' "$*"; }
status_of() { h pane get w1:p3 2>/dev/null | python3 -c "
import json,sys
try: print(json.load(sys.stdin)['result']['pane'].get('agent_status'))
except Exception: print('unreadable')
"; }

say "herdr --version"
run "$HERDR" --version
say "herdr --session a52decay server  (private session in $F)"
run "$HERDR" --session a52decay server >"$F/server.log" 2>&1 &
for _ in $(seq 1 60); do h status server >/dev/null 2>&1 && break; sleep 0.25; done
h status server
say "herdr --session a52decay workspace create --cwd $F/work --label review"
h workspace create --cwd "$F/work" --label review
say "herdr --session a52decay tab create --label review --no-focus   (twice: w1:p2 and w1:p3)"
h tab create --label review --no-focus
h tab create --label review --no-focus
printf 'review-b output\n' > "$F/work/review-b.sh"
say "herdr --session a52decay pane run w1:p2 'sh $F/work/review-b.sh'"
h pane run w1:p2 "sh $F/work/review-b.sh"

for trial in 1 2 3; do
  source_id="decay-$$-$trial"
  say "herdr --session a52decay pane report-agent --source $source_id --agent reviewer --state blocked --message 'awaiting your answer' w1:p3"
  h pane report-agent --source "$source_id" --agent reviewer --state blocked \
    --message 'awaiting your answer' w1:p3
  say "herdr --session a52decay pane get w1:p3   (immediately after the report)"
  h pane get w1:p3
  printf 'trial %s: polling pane get every 100 ms\n' "$trial"
  start=$(python3 -c 'import time;print(time.time())')
  seen=0
  for _ in $(seq 1 50); do
    st=$(status_of)
    if [ "$st" != "blocked" ]; then
      end=$(python3 -c 'import time;print(time.time())')
      ms=$(python3 -c "print(f'{($end-$start)*1000:.0f}')")
      printf 'trial %s: state became %s %s ms after the report (%s polls)\n' "$trial" "$st" "$ms" "$seen"
      break
    fi
    seen=$((seen+1))
    sleep 0.1
  done
  [ "$st" = "blocked" ] && printf 'trial %s: still blocked after 5 s of polling\n' "$trial"
done

say "herdr --session a52decay pane list --workspace w1   (a summary read of the same fixture)"
h pane list --workspace w1

say "herdr --session a52decay server stop"
h server stop
