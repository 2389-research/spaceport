#!/usr/bin/env bash
# ABOUTME: Measure what clears a Herdr pane report-agent state for issue #1180.
# ABOUTME: Runs a private named session; never touches a user's daemon or home.
#
# Herdr 0.9.5, macOS. Each variant reports blocked on a pane, then runs
# `pane get` 40 times with at least 100 ms between calls; each call's own
# latency adds to that, so the loop is about 4 s nominally and longer on the
# wall clock. The fixture is the A52 shape: one workspace, two extra
# `--no-focus` tabs, every pane at a shell prompt.
set -uo pipefail

F=$(mktemp -d /tmp/h1180-probe.XXXXXX)
SESSION="h1180probe-$$"
HERDR=${HERDR:-/opt/homebrew/bin/herdr}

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
export PATH=/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin
ENV

run() { env -i bash -c 'source "$0"; exec "$@"' "$F/env.sh" "$@"; }
h() { run "$HERDR" --session "$SESSION" "$@"; }

cleanup() {
    h server stop >/dev/null 2>&1 || true
    rm -rf "$F"
}
trap cleanup EXIT

field() {
    h pane get "$1" 2>/dev/null | python3 -c '
import json, sys
try:
    pane = json.load(sys.stdin)["result"]["pane"]
    print(pane.get("agent_status"), "/", pane.get("agent"))
except Exception:
    print("unreadable", "/", "-")
'
}

# Prints the first state that is not blocked, or that it survived 40 calls.
poll() {
    local pane="$1" start end seen=0 status
    start=$(python3 -c 'import time; print(time.time())')
    for _ in $(seq 1 40); do
        status=$(field "$pane" | awk '{print $1}')
        if [ "$status" != "blocked" ]; then
            end=$(python3 -c 'import time; print(time.time())')
            python3 -c "print(f'cleared at {($end-$start)*1000:.0f} ms -> $status')"
            return 0
        fi
        seen=$((seen + 1))
        sleep 0.1
    done
    echo "still blocked after $seen polls (about 4 s nominal or longer)"
}

# Succeeds once `want` is in the pane's foreground processes.
foreground_ready() {
    local pane="$1" want="$2"
    for _ in $(seq 1 40); do
        if h pane process-info --pane "$pane" 2>/dev/null | python3 -c '
import json, sys
want = sys.argv[1]
try:
    processes = json.load(sys.stdin)["result"]["process_info"]["foreground_processes"]
    fields = [process.get(key, "") for process in processes for key in ("name", "argv0", "cmdline")]
    sys.exit(0 if any(want in str(field) for field in fields) else 1)
except Exception:
    sys.exit(1)
' "$want"; then
            return 0
        fi
        sleep 0.1
    done
    return 1
}

# Succeeds once the pane's foreground processes are only a shell.
shell_in_front() {
    local pane="$1"
    h pane process-info --pane "$pane" 2>/dev/null | python3 -c '
import json, sys
shells = {"sh", "bash", "zsh", "dash", "fish", "ksh", "tcsh", "csh"}
try:
    processes = json.load(sys.stdin)["result"]["process_info"]["foreground_processes"]
    names = {(process.get("name") or "").rsplit("/", 1)[-1] for process in processes}
    sys.exit(0 if names and names <= shells else 1)
except Exception:
    sys.exit(1)
'
}

run "$HERDR" --version
run "$HERDR" --session "$SESSION" server >"$F/server.log" 2>&1 &
for _ in $(seq 1 60); do
    h status server >/dev/null 2>&1 && break
    sleep 0.25
done
h status server >/dev/null 2>&1 || {
    echo "server did not start"
    exit 1
}

h workspace create --cwd "$F/work" --label review >/dev/null
h tab create --label review --no-focus >/dev/null
h tab create --label review --no-focus >/dev/null

echo "A. custom label on a pane at its shell prompt"
h pane report-agent --source probe-a --agent reviewer --state blocked --message hi w1:p3 >/dev/null
poll w1:p3

echo "B. built-in label on a pane at its shell prompt"
h pane report-agent --source probe-b --agent claude --state blocked --message hi w1:p3 >/dev/null
poll w1:p3

echo "C. custom label with an agent session id"
h pane report-agent --source probe-c --agent reviewer --agent-session-id S1 --state blocked --message hi w1:p3 >/dev/null
poll w1:p3

echo "D. report-agent-session, then report-agent"
h pane report-agent-session --source probe-d --agent reviewer --agent-session-id S2 w1:p3 >/dev/null
h pane report-agent --source probe-d --agent reviewer --state blocked --message hi w1:p3 >/dev/null
poll w1:p3

echo "E. custom label with a foreground command"
h pane run w1:p2 'sleep 300' >/dev/null
foreground_ready w1:p2 sleep || {
    echo "sleep did not reach the foreground"
    exit 1
}
h pane report-agent --source probe-e --agent reviewer --state blocked --message hi w1:p2 >/dev/null
poll w1:p2

echo "F. the same report after Ctrl-C puts the shell back in front"
h pane send-keys w1:p2 C-c >/dev/null 2>&1 || true
for _ in $(seq 1 40); do
    shell_in_front w1:p2 && break
    sleep 0.1
done
shell_in_front w1:p2 || {
    echo "shell did not return to the front"
    exit 1
}
poll w1:p2

echo "G. custom label, then a single read 1.5 s later (no polling)"
h pane report-agent --source probe-g --agent reviewer --state blocked --message hi w1:p3 >/dev/null
sleep 1.5
echo "after 1.5 s: $(field w1:p3)"

h server stop >/dev/null 2>&1 || true
