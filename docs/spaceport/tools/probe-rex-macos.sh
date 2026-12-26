#!/bin/bash
# ABOUTME: Verify Rex observation on a disposable macOS server with no external network.
# ABOUTME: Save private diagnostics and a reduced fixture for manual review.
set -euo pipefail
umask 077
if [[ ($# != 1 && ($# != 2 || ($2 != --devices && $2 != --startup && $2 != --terminal && $2 != --app && $2 != --mixed && $2 != --desktop && $2 != --interactive && $2 != --mutations))) || $1 != /* || ! -x $1 || $(uname) != Darwin ]]; then
  echo "Usage: $0 /absolute/path/to/installed/rex [--devices | --startup | --terminal | --app | --mixed | --desktop | --interactive | --mutations] (macOS, jq and ripgrep required)" >&2
  echo '--mixed also requires HERDR_TEST_BINARY to name an absolute Herdr 1 executable.' >&2
  exit 2
fi
if [[ ${2:-} == --mixed && (${HERDR_TEST_BINARY:-} != /* || ! -x ${HERDR_TEST_BINARY:-} || ! -f ${HERDR_TEST_BINARY:-}) ]]; then
  echo 'Set HERDR_TEST_BINARY to an absolute Herdr 1 executable.' >&2
  exit 2
fi
bin=$1
tools=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$tools/../../.." && pwd)
client="$repo/crates/spaceport-rex-client"
reader=$(cd "$repo" && cargo build --locked -p spaceport-rex-client --example roster --message-format=json |
  jq -er 'select(.reason=="compiler-artifact" and .target.name=="roster") | .executable')
# Exercise both channels using the same private directory and socket shape as the SSH launcher.
if [[ ${2:-} == --mixed || ${2:-} == --app ]]; then
  root=$(mktemp -d "/private/tmp/rxssh.${2#--}.XXXXXX")
  sock="$root/forward.sock"
else
  root=$(mktemp -d /private/tmp/rx.XXXXXX)
  sock="$root/fixture.sock"
fi
echo "Private fixture: $root"
cd "$root"
mkdir home tmp state
touch init.lua
writable="(subpath \"$root\")"
gui=$root
if [[ ${2:-} == --interactive ]]; then
  gui=$(mktemp -d /private/tmp/sp.XXXXXX)
  echo "Private app: $gui"
  mkdir "$gui/home" "$gui/tmp"
  writable="(subpath \"$root/state\") (subpath \"$root/home\") (subpath \"$root/tmp\") (literal \"$sock\")"
fi
profile="(version 1)
(allow default)
(deny network*)
(allow network* (local unix-socket (subpath \"$root\")) (remote unix-socket (subpath \"$root\")))
(deny file-write*)
(allow file-write* $writable (literal \"/dev/null\") (literal \"/dev/ptmx\") (regex #\"^/dev/ttys[0-9]+$\"))
(deny file-read* (subpath \"/Users\"))"
if [[ $gui != "$root" ]]; then
  profile="$profile (deny file-read* (subpath \"$gui\"))"
fi
command_env=(env -i PATH=/usr/bin:/bin HOME="$root/home" CFFIXED_USER_HOME="$root/home" TMPDIR="$root/tmp" SHELL=/bin/sh REX_AUTOSTART=0 REX_CONFIG="$root/init.lua" /usr/bin/sandbox-exec -p "$profile" "$bin")
probe() { "${command_env[@]}" --autostart=false --server "$sock" --timeout 3s "$@"; }
if probe api list --json >missing.json 2>missing.err; then exit 1; else test "$?" = 4; fi
test ! -e "$sock"
server=''
observer=''
member=''
watcher=''
native=''
consumer=''
start_fixture() {
  local deadline
  "${command_env[@]}" server run --listen "$sock" --state-dir "$root/state" --restore=false --no-fs --config "$root/init.lua" >>server.log 2>&1 &
  server=$!
  deadline=$((SECONDS + 5))
  until [[ -S "$sock" ]]; do
    if ! kill -0 "$server" || ((SECONDS > deadline)); then
      echo "Server did not bind. Inspect $root/server.log" >&2
      exit 1
    fi
  done
}
stop_fixture() {
  local pid=$server
  server=''
  kill -TERM "$pid" 2>/dev/null || true
  wait "$pid" || {
    echo "Rex failed. Inspect $root/server.log" >&2
    exit 1
  }
  if [[ -S "$sock" ]]; then
    echo 'socket remains' >&2
    exit 1
  fi
  echo 'fixture exited, socket absent'
}
cleanup() {
  for child in "$watcher" "$consumer" "$member" "$native"; do
    if [[ -n "$child" ]]; then
      kill "$child" 2>/dev/null || true
      wait "$child" 2>/dev/null || true
    fi
  done
  if [[ -n "$observer" ]]; then
    kill "$observer" 2>/dev/null || true
    wait "$observer" || true
  fi
  if [[ -n "$server" ]]; then
    stop_fixture
  fi
}
trap cleanup EXIT
start_fixture
probe whoami --json >identity.json
probe api list --json >methods.json
"$reader" --check-api <methods.json >api.json

probe api describe session.attach_all --json >observe.json
probe api describe data.connect --json >data.json

probe api call server.version >version.json
probe api describe com.superlogical.terminal.program_status --json >status-schema.json
# Read-only schema capture for the layout and window mutations later slices need.
if [[ ${2:-} == --mutations ]]; then
  mkdir mutations
  probe api list --json >mutations/api-list.json
  for method in session.attach session.create client.undo_close session.new_split session.set_label session.close_window session.destroy \
    session.transfer_window session.detach_block session.move_block session.float_block \
    session.focus_block client.set_label com.superlogical.terminal.program_status; do
    probe api describe "$method" --json >"mutations/$method.json" 2>"mutations/$method.err" || true
  done
  jq -r '.methods[].name | select(test("window") and (test("create") or test("new") or test("open")))' \
    mutations/api-list.json |
    while IFS= read -r method; do
      probe api describe "$method" --json >"mutations/$method.json" 2>"mutations/$method.err" || true
    done
  echo "Review $root/mutations before copying schemas to the evidence directory."
  exit 0
fi
sample() {
  probe 'do' --json --all --fail-fast --args "@$1" - <"$client/roster.lua"
}
refuse_identity() {
  if "$reader" --native "$sock" <"$1" >native-refused.out 2>native-refused.err; then
    echo "Native control accepted $2" >&2
    exit 1
  fi
  test ! -s native-refused.out
  if sample "$1" >refused.out 2>refused.err; then
    echo "Unexpected roster for $2" >&2
    exit 1
  fi
  test ! -s refused.out
  rg -qF 'Rex observation identity mismatch' refused.err
}
read_roster() {
  sample identity.json | "$reader"
}
read_roster >empty.json
jq -e '.sessions == []' empty.json
if [[ ${2:-} == --devices ]]; then
  probe new --shell=none --cwd "$root/home" --json local-check -- /bin/bash --noprofile --norc -i >created.json
  sid=$(jq -er '.session_id' created.json)
  first=$(jq -er '.initial_windows[0].block_ids[0]' created.json)
  probe split -s "$sid" -b "$first" --shell=none --cwd "$root/home" --json -- /bin/bash --noprofile --norc -i >split.json
  second=$(jq -er '.block_ids[0]' split.json)
  # A split focuses the new block. The input check starts at the left pane.
  probe api call -s "$sid" session.focus_block "$(jq -cn --arg b "$first" '{block_id:$b}')" >focused.json
  (
    cd "$repo"
    export HERDR_TEST_TMPDIR=/tmp
    SPACEPORT_REX_TEST_HOST="unix://$sock" SPACEPORT_REX_TEST_SESSION="$sid" \
      SPACEPORT_REX_TEST_BLOCK="$first" SPACEPORT_REX_TEST_SECOND="$second" \
      cargo test --locked -p spaceport-gpui --features integration-test --test live_gui \
      rex_device::native_rex_input -- --ignored --exact --nocapture
  )
  # Two workspaces made only to be ended, one in each launch.
  for name in release-notes api-tests; do
    probe new --shell=none --cwd "$root/home" --json "$name" -- /bin/bash --noprofile --norc -i >"ending-$name.json"
  done
  (
    cd "$repo"
    export HERDR_TEST_TMPDIR=/tmp
    SPACEPORT_REX_TEST_HOST="unix://$sock" \
      SPACEPORT_REX_TEST_ENDING="$(jq -er .session_id "$root/ending-release-notes.json")" \
      SPACEPORT_REX_TEST_ENDING_SECOND="$(jq -er .session_id "$root/ending-api-tests.json")" \
      cargo test --locked -p spaceport-gpui --features integration-test --test live_gui \
      rex_device::native_rex_end -- --ignored --exact --nocapture
  )
  read_roster | jq -e --arg sid "$sid" '[.sessions[].session_id] == [$sid]'
  # macOS denies /usr/bin/login in this sandbox. Once Spaceport creates
  # its workspace, open a second tab there with an explicit shell.
  if [[ -n ${SPACEPORT_REX_TEST_HOST:-} && -n ${SPACEPORT_REX_TEST_SESSION:-} ]]; then
    (
      cd "$repo"
      export HERDR_TEST_TMPDIR=/tmp
      # Only the private, second server receives the creation request.
      SPACEPORT_REX_TEST_HOST_TWO="unix://$sock" SPACEPORT_REX_TEST_SECOND_SESSION="$sid" SPACEPORT_REX_TEST_EXTERNAL_TAB=1 \
        cargo test --locked -p spaceport-gpui --features integration-test --test live_gui \
        rex_device::native_rex_hosts -- --ignored --exact --nocapture
    ) | while IFS= read -r line; do
      printf '%s\n' "$line"
      # Serial libtest writes the test name before the first stdout line.
      [[ $line == rex_fixture_workspace_ready || $line == 'test rex_device::native_rex_hosts ... rex_fixture_workspace_ready' ]] || continue
      # Read the private server once after selection. No idle observer must survive SSH setup.
      test ! -e external.json
      "$reader" --native "$sock" <identity.json >workspace.json
      created=$(jq -er --arg sid "$sid" '[.sessions[] | select(.session_id!=$sid)] | select(length==1) | .[0].session_id' workspace.json)
      initial=$(jq -er --arg sid "$created" '.sessions[] | select(.session_id==$sid) | .blocks[0].block_id' workspace.json)
      probe wait --for 5s -s "$created" --json "$initial" </dev/null >login-exit.json 2>login-exit.err || test "$?" = 127
      jq -e '.exit_code == 127' login-exit.json >/dev/null
      probe window new -s "$created" --shell=none --cwd "$root/home" --json external -- /bin/bash --noprofile --norc -i </dev/null >external.json
    done
    test -s external.json
    read_roster | jq -e --slurpfile tab external.json 'any(.sessions[].blocks[]; .block_id==$tab[0].block_ids[0])'
  fi
  exit 0
fi
if [[ ${2:-} == --desktop || ${2:-} == --interactive ]]; then

  app=$repo/target/debug/spaceport
  test -x "$app"
  mkdir "$gui/gui-state" "$gui/gui-config" "$gui/gui-data" "$gui/gui-cache"
  flags=()
  if [[ $2 == --interactive ]]; then
    app=$(bash "$tools/rex-mac-bundle.sh" "$gui" "$app")
    echo 'Opening a disposable local shell. Closing the app detaches. Ending this probe stops the private server.'
    probe new --shell=none --cwd "$root/home" --json desktop -- /bin/bash --noprofile --norc -i >created.json
  else
    flags=(--integration-test)
    mkdir shots
    cp "$client/src/surface/mod.rs" surface.rs
    cat >shell.sh <<'SCRIPT'
export BASH_SILENCE_DEPRECATION_WARNING=1
export PROMPT_COMMAND='printf "\033]7501;state=idle\033\\\\"'
export PS1='\[\033[1;36m\]rex\[\033[0m\] $ '
printf '\033[1;32mSpaceport\033[0m  /  Rex desktop\r\n\r\n'
exec /bin/bash --noprofile --norc -i
SCRIPT
    probe new --shell=none --cwd "$root" --json desktop -- /bin/bash "$root/shell.sh" >created.json
    deadline=$((SECONDS + 8))
    until read_roster | jq -e '.sessions[0].blocks[0].attention=="idle"' >/dev/null; do
      ((SECONDS < deadline)) || exit 1
    done
  fi
  shell_pid() {
    probe 'do' --json --all --fail-fast --args @created.json -e '
      assert(rex.call("session.attach_all", {event_scope="session"}))
      local t = {session_id=rex.args.session_id, block_id=rex.args.initial_windows[1].block_ids[1], args={}}
      local process = assert(rex.call("com.superlogical.terminal.process", t))
      assert(process.child and not process.last_exit)
      return {pid=process.child.pid}' | jq -er '.pid | select(.>0)'
  }
  before=$(shell_pid)
  jq -sc . created.json >targets.json
  handoff="cd \"\$HOME\"; zmodload zsh/net/socket; zsocket \"\$1\"; shift; exec \"\$@\" <&\$REPLY {REPLY}>&-"
  while true; do
    env -i PATH=/usr/bin:/bin SHELL=/bin/sh HOME="$gui/home" CFFIXED_USER_HOME="$gui/home" TMPDIR="$gui/tmp" \
      XDG_STATE_HOME="$gui/gui-state" XDG_CONFIG_HOME="$gui/gui-config" XDG_DATA_HOME="$gui/gui-data" XDG_CACHE_HOME="$gui/gui-cache" \
      SPACEPORT_REX_PREVIEW="$root/identity.json" SPACEPORT_REX_TERMINAL="${2#--}" \
      /bin/zsh -efc "$handoff" desktop "$sock" "$app" ${flags[@]+"${flags[@]}"} --socket "$root/unbound.sock" 3>&- >>"$gui/desktop.log" 2>&1
    deadline=$((SECONDS + 6))
    until read_roster | jq -e --slurpfile created created.json '
    .sessions[0] | .session_id==$created[0].session_id and .member_count==0 and
    .blocks[0].block_id==$created[0].initial_windows[0].block_ids[0]' >/dev/null; do
      ((SECONDS < deadline)) || exit 1
    done
    after=$(shell_pid)
    test "$before" = "$after"
    if [[ $2 == --desktop ]]; then break; fi
    echo "Rex reports no attached clients. Shell $after is still running."
    if ! read -r -p "Reopen the same shell? [y/N] " reply || [[ $reply != [yY] ]]; then exit 0; fi
  done
  test -s shots/ready.png && test -s shots/input.png && test -s shots/resize.png || exit 1
  test "$(cat receipt)" = "$(uname -sm)"
  test -s shots/editor.png && test -s shots/returned.png || exit 1
  echo 'Verified native Rex terminal, keyboard, resize, editor and same live shell after detach.'
  exit 0
fi
if [[ ${2:-} == --terminal || ${2:-} == --app || ${2:-} == --mixed ]]; then
  mkfifo advance
  exec 3<>advance
  cat >terminal.sh <<'SCRIPT'
stty -echo -icanon || exit 1
rows=$(stty size) || exit 1
rows="${rows%% *}"
check_cursor() {
  printf '\033[6n'
  IFS= read -r -d R -t 3 reply || exit 1
  [ "$reply" = "$(printf '\033[%s;%s' "$rows" "$1")" ] || exit 1
}
i=0
while [ "$i" -lt 96 ]; do
  printf 'history-%02d\r\n' "$i"
  i=$((i + 1))
done
printf '\033[?2004h\033[?1h\033[1;31mSPACEPORT-BEFORE\033[0m'
printf ' \347\225\214\r\n'
printf '\033]7501;state=working\033\\'
read -r start <advance || exit 1
check_cursor 1
printf '\033[?2004l\033[?1lSPACEPORT-AFTER'
check_cursor 16
printf '1 16\n' >queries.ok
# Mark the last byte after the cursor request and status report.
printf '\033]7501;state=done\033\\\033[0m'
read -r resume <advance || exit 1
printf '%s' '-RESUMED'
printf '\033]7501;state=working\033\\\033[0m'
read -r finish
SCRIPT
  probe new --shell=none --cwd "$root" --json terminal -- /bin/bash "$root/terminal.sh" >created.json
  deadline=$((SECONDS + 6))
  until read_roster | jq -e '.sessions[0].blocks[0].attention=="working"' >/dev/null; do
    ((SECONDS < deadline)) || exit 1
  done
  if [[ ${2:-} == --mixed ]]; then
    (
      cd "$repo"
      HERDR_TEST_TMPDIR=/private/tmp SPACEPORT_TEST_REX_PIN="$root/identity.json" \
        cargo test --locked -p spaceport-gpui --features integration-test --test live_gui rex_workspaces::native_rex_workspaces -- --exact --ignored --nocapture
    ) 3>&- | tee mixed.log
    rg -qF 'test rex_workspaces::native_rex_workspaces ... ok' mixed.log
    read_roster | jq -e --slurpfile created created.json '
      .sessions[0] | .session_id==$created[0].session_id and .member_count==0 and
        .blocks[0].attention=="working"'
    exit 0
  fi
  if [[ ${2:-} == --app ]]; then
    app=$(dirname "$(dirname "$reader")")/spaceport
    test -x "$app"
    mkdir gui-state gui-config gui-data gui-cache shots
    window_env=(env -i PATH=/usr/bin:/bin SHELL=/bin/sh HOME="$root/home" CFFIXED_USER_HOME="$root/home" TMPDIR="$root/tmp"
      XDG_STATE_HOME="$root/gui-state" XDG_CONFIG_HOME="$root/gui-config" XDG_DATA_HOME="$root/gui-data" XDG_CACHE_HOME="$root/gui-cache")
    launch=("${window_env[@]}" SPACEPORT_REX_PREVIEW="$root/identity.json")
    # Both launches use a real connection to the same private Rex server.
    handoff="zmodload zsh/net/socket; zsocket \"\$1\"; shift; exec \"\$@\" <&\$REPLY {REPLY}>&-"
    "${launch[@]}" HERDR_TEST_LOCAL_CONTROLS_ONLY=1 HERDR_TEST_LOCAL_CONTROLS_CAPTURE="$root/shots" \
      /bin/zsh -efc "$handoff" capture "$sock" "$app" --sidebar-test 3>&- >capture.log 2>&1
    test -s shots/dark-390.png && test -s shots/dark-1280.png || exit 1
    "${launch[@]}" SPACEPORT_REX_SCREENS=1 /bin/zsh -efc "$handoff" preview "$sock" "$app" --socket "$root/unbound.sock" 3>&- >app.log 2>&1 &
    native=$!
    # A separate Rex client changes the server's focused window and block.
    # Spaceport should follow its layout while keeping the original pane selected.
    sid=$(jq -er .session_id created.json)
    first=$(jq -er '.initial_windows[0].block_ids[0]' created.json)
    first_window=$(jq -er '.initial_windows[0].window_id' created.json)
    app_state() {
      local until_time=$((SECONDS + 12)) phase=$1 panes=$2
      shift 2
      until "${window_env[@]}" "$app" rex list --json >"$phase.json" 2>app-state.err &&
        jq -e --arg s "$sid" --arg b "$first" --arg w "$first_window" --argjson panes "$panes" '
          .state=="live" and .selected.state=="live" and .selected.read_only and
          .selected.session_id==$s and .selected.block_id==$b and .selected.window_id==$w and
          .selected.panes==$panes and all(.roster.sessions[]; .member_count==0)' "$phase.json" >/dev/null &&
        jq -e "$@" "$phase.json" >/dev/null; do
        kill -0 "$native" && ((SECONDS < until_time)) || return 1
      done
    }
    app_state working 1 '.roster.sessions[0].blocks[0].status.records[0].state=="working"'
    printf 'go\n' >advance
    app_state done 1 '.roster.sessions[0].blocks[0].status.records[0].state=="done"'
    probe window new -s "$sid" --shell=none --cwd "$root" --json other -- /bin/sh >tab.json
    app_state observed-tab 1 --slurpfile tab tab.json '
      any(.roster.sessions[0].blocks[]; .window_id==$tab[0].window_id and .block_id==$tab[0].block_ids[0])'
    probe split -s "$sid" -b "$first" --shell=none --cwd "$root" --json -- /bin/sh >split.json
    app_state observed-split 2 --slurpfile split split.json --arg w "$first_window" '
      any(.roster.sessions[0].blocks[]; .window_id==$w and .block_id==$split[0].block_ids[0])'
    probe new --shell=none --cwd "$root" --json separate -- /bin/sh >separate.json
    app_state observed-workspace 2 --slurpfile other separate.json '
      any(.roster.sessions[]; .session_id==$other[0].session_id)'
    "${window_env[@]}" "$app" app quit --json >quit.json
    wait "$native"
    native=''
    read_roster | jq -e --arg first "$first" '
      all(.sessions[]; .member_count==0) and any(.sessions[].blocks[]; .block_id==$first and .attention=="done")'
    echo 'Verified captures, status, external workspace, tab, split, retained focus and passive quit.'
    exit 0
  fi
  (
    cd "$repo"
    SPACEPORT_REX_FIXTURE="$root" cargo test --locked -p spaceport-rex-client --lib \
      control::screens::tests::live::passive_export -- --ignored --exact
    SPACEPORT_REX_FIXTURE="$root" cargo test --locked -p spaceport-rex-client --lib \
      control::attachment::tests::shared::detaching_revokes_the_write_action -- --ignored --exact
    SPACEPORT_REX_FIXTURE="$root" cargo test --locked -p spaceport-rex-client --lib \
      control::tests::terminal::snapshot_then_output -- --ignored --exact
  )
  read_roster | jq -e '.sessions[0].member_count==0 and .sessions[0].blocks[0].attention=="working"'
  echo 'Verified history, cells, modes, cursor replies and live output. Resumed once. Session still running without members.'
  # Session creation needs an empty server with its own instance identity.
  stop_fixture
  start_fixture
  probe whoami --json >identity.json
  (
    cd "$repo"
    SPACEPORT_REX_FIXTURE="$root" cargo test --locked -p spaceport-rex-client --lib \
      control::tests::session::creates_only_the_requested_shells -- --ignored --exact
    SPACEPORT_REX_FIXTURE="$root" cargo test --locked -p spaceport-rex-client --lib \
      local::tests::live_local_dialer_accepts_two_channels -- --ignored --exact
  )
  exit 0
fi
for field in '.host_id="wrong"' '.instance_id="wrong"' '.account="wrong"' \
  '.endpoint="unix:///wrong.sock"' '.principal.uid+=1' '.principal.gid+=1' \
  '.principal.kind="anonymous"' '.principal.transport="ssh"' '.api_revision+=1' \
  '.rex_version="unknown"' 'del(.principal)' '{}'; do
  jq "$field" identity.json >unexpected.json
  refuse_identity unexpected.json "$field"
done
"${command_env[@]}" --autostart=false --server "$sock" events --all --json >events.ndjson 2>events.err &
observer=$!
deadline=$((SECONDS + 6))
until test -s events.ndjson; do
  probe api call client.list >clients.json
  if ! kill -0 "$observer" || ((SECONDS > deadline)); then
    echo "Observer failed. Inspect $root/events.err" >&2
    exit 1
  fi
done
watch_script="$client/roster.lua"
if [[ $# == 2 ]]; then
  # Pause after an actual reply. Forward it unchanged only once Rex serves the next state.
  cat >barrier.lua <<'LUA'
local api = rex
local remaining = api.args.changes or 0
local function call(method, args)
    local reply, err = api.call(method, args)
    if method == "server.status" and api.args.watch then
        local signal = io.open("churn", "r")
        if signal then
            signal:close()
            remaining = 8
        end
    end
    if method == "com.superlogical.terminal.program_status" and remaining > 0 then
        local function child(status)
            for _, record in ipairs(status.records) do
                if record.id == "build/test" then return record.state end
            end
        end
        local next_state = child(reply) == "done" and "working" or "done"
        local pipe = assert(io.open("advance", "w"))
        assert(pipe:write(next_state, "\n"))
        pipe:close()
        local deadline = os.time() + 3
        repeat
            assert(os.time() <= deadline, "fixture never advanced")
        until child(assert(api.call(method, args))) == next_state
        remaining = remaining - 1
    end
    return reply, err
end
local rex = setmetatable({call=call}, {__index=api})
LUA
  cat barrier.lua "$client/roster.lua" >race.lua
  watch_script=race.lua
fi
mkfifo observations
"$reader" --watch <observations >watch.ndjson 2>reader.err &
consumer=$!
jq '.watch=true' identity.json >watch-identity.json
"${command_env[@]}" --autostart=false --server "$sock" 'do' --all --fail-fast --args @watch-identity.json - \
  <"$watch_script" >observations 2>watch.err &
watcher=$!
watch_pid=$watcher
"$reader" --follow "$sock" <identity.json >native.ndjson 2>native.err &
native=$!
native_pid=$native
wait_for_roster() {
  local until_time=$((SECONDS + 8)) condition=$1
  shift
  until jq -es "$@" "last | $condition" watch.ndjson >/dev/null 2>&1 &&
    jq -es "$@" "last | $condition" native.ndjson >/dev/null 2>&1; do
    if ! kill -0 "$consumer" || ! kill -0 "$watcher" || ! kill -0 "$native" || ((SECONDS >= until_time)); then
      echo "Missing observation for $condition. Inspect $root/{watch,native}.ndjson and the error logs." >&2
      exit 1
    fi
  done
}
wait_for_event() {
  local until_time=$((SECONDS + 8))
  until rg -qF "$1" events.ndjson; do
    if ! kill -0 "$observer" || ((SECONDS >= until_time)); then
      echo "Missing $1. Inspect $root/events.ndjson" >&2
      exit 1
    fi
  done
}
wait_for_roster '.sessions == []'
if [[ $# == 2 ]]; then
  # The first reports race creation. Neither observer can gate the program.
  mkfifo advance
  exec 3<>advance
  cat >startup.sh <<'SCRIPT'
printf '\033]7501;state=idle\033\\'
printf '\033]7501;id=build/test:state=blocked:kind=permission\033\\'
while read -r state; do
  printf '\033]7501;id=build/test:state=%s\033\\' "$state"
done <advance
SCRIPT
  probe new --shell=none --cwd "$root" --json startup -- /bin/sh "$root/startup.sh" >startup.json
  bid=$(jq -er '.initial_windows[0].block_ids[0]' startup.json)
  wait_for_roster "any(.sessions[].blocks[]; .block_id==\$b and .attention==\"blocked\" and
    any(.status.records[]; .id==\"\" and .state==\"idle\") and
    any(.status.records[]; .id==\"build/test\" and .kind==\"permission\"))" --arg b "$bid"
  race() {
    jq --argjson changes "$1" '.changes=$changes' identity.json >race-identity.json
    probe 'do' --json --all --fail-fast --args @race-identity.json - <race.lua
  }
  race 1 | "$reader" >settled.json
  jq -e --arg b "$bid" 'any(.sessions[].blocks[]; .block_id==$b and .attention=="done" and
    any(.status.records[]; .id=="build/test" and .state=="done" and .kind==null))' settled.json
  wait_for_roster "any(.sessions[].blocks[]; .block_id==\$b and .attention==\"done\")" --arg b "$bid"
  touch churn
  deadline=$((SECONDS + 8))
  while kill -0 "$watcher" 2>/dev/null || kill -0 "$consumer" 2>/dev/null; do
    if ((SECONDS >= deadline)); then
      echo "Watch survived unstable reads. Inspect $root/watch.err" >&2
      exit 1
    fi
  done
  rc=0
  wait "$watcher" || rc=$?
  watcher=''
  test "$rc" != 0
  rg -qF 'Rex observation did not settle' watch.err
  rc=0
  wait "$consumer" || rc=$?
  consumer=''
  test "$rc" = 1
  rg -qF 'last observation is stale' reader.err
  jq -es --arg b "$bid" '[.[] | .sessions[].blocks[] | select(.block_id==$b) | .attention] |
    last=="done" and index("working")==null' watch.ndjson
  if race 8 >unstable.json 2>unstable.err; then exit 1; fi
  test ! -s unstable.json
  rg -qF 'Rex observation did not settle' unstable.err
  read_roster >fresh.json
  jq -e --arg b "$bid" 'all(.sessions[]; .member_count==0) and
    any(.sessions[].blocks[]; .block_id==$b and .attention=="done")' fresh.json
  probe api call client.set_label '{"label":"startup-end"}' >marker.json
  wait_for_event '"startup-end"'
  jq -es 'any(.[]; .type=="session_created") and
    any(.[]; .payload.client.info.label=="startup-end") and
    all(.[]; .payload.event.type!="client_connected")' events.ndjson
  jq -s --arg b "$bid" '
    [.[] | .payload.event.payload | select(.block_id==$b and .name=="program_status_changed") |
      .payload.record.state] | {initial_events: map(select(.=="idle" or .=="blocked")), changes: length}' events.ndjson
  echo 'Startup status confirmed, unstable read refused, watch stale, no session joins.'
  exit 0
fi
mkfifo start-reports
cat >sample.sh <<'SCRIPT'
read -r start <"$1" || exit 1
printf '\033]7501;state=idle\033\\'
printf '\033]7501;id=build/test:state=blocked:kind=permission\033\\'
printf 'small fixture\r\n'
read -r outcome
printf '\033]7501;id=build/test:state=done\033\\'
printf '\033]7501;id=next:state=working\033\\'
read -r next
printf '\033]7501;id=check/a:state=error\033\\'
printf '\033]7501;id=check/b:state=blocked:kind=permission\033\\'
read -r prompt
printf '\033]133;A\033\\'
read -r clear
printf '\033]7501;id=check:state=clear\033\\'
read -r result
SCRIPT
probe new --shell=none --cwd "$root" --json fixture -- /bin/sh "$root/sample.sh" "$root/start-reports" >new.json

sid=$(jq -er .session_id new.json)
bid=$(jq -er '.initial_windows[0].block_ids[0]' new.json)
# Rex may omit startup reports. Start the controlled trace only
# after both observers have seen this terminal, without attaching a driver to send keys.
wait_for_event '"session_created"'
wait_for_roster "any(.sessions[].blocks[]; .block_id==\$b and .attention==\"unknown\")" --arg b "$bid"
exec 3<>start-reports
printf 'start\n' >&3
wait_for_event '"blocked"'
exec 3>&-
wait_for_roster 'any(.sessions[].blocks[]; .attention=="blocked")'
probe 'do' --json --all --fail-fast -e '
local roster=rex.call("session.attach_all",{event_scope="all"})
local sid=roster.sessions[1].session_id
return {members=rex.call("session.list_clients",{session_id=sid}),identity=rex.call("server.whoami"),server=rex.call("server.status"),version=rex.call("server.version")}' >one.json
jq -es '
  .[0] as $lua | .[1] as $cli |
  $lua.members.clients == {} and
  ($cli.host_id | type == "string" and length > 0) and
  ($cli.instance_id | type == "string" and length > 0) and
  ($cli.principal.uid | type == "number") and
  $lua.server.host_id == $cli.host_id and
  $lua.server.instance_id == $cli.instance_id and
  $lua.identity.principal.uid == $cli.principal.uid and
  $lua.version.api_revision == $cli.api_revision' one.json identity.json
probe new --shell=none --cwd "$root" --json second -- /bin/cat >second.json
wait_for_roster '(.sessions|length)==2 and all(.sessions[]; .member_count==0) and any(.sessions[].blocks[]; .attention=="unknown")'
sample identity.json >lua.json
"$reader" <lua.json >roster.json
"$reader" --native "$sock" <identity.json >native.json
jq -es '.[0]==.[1]' roster.json native.json
jq -e --arg b "$bid" --slurpfile expected identity.json '
  .host_id==$expected[0].host_id and .instance_id==$expected[0].instance_id and
  .endpoint==$expected[0].endpoint and .account==$expected[0].account and
  .principal.gid==$expected[0].principal.gid and .rex_version==$expected[0].rex_version and
  (.sessions|length)==2 and all(.sessions[]; .member_count==0) and
  any(.sessions[].blocks[]; .block_id==$b and .attention=="blocked" and
    any(.status.records[]; .id=="build/test" and .kind=="permission")) and
  any(.sessions[].blocks[]; .attention=="unknown" and .status.records==[])' roster.json
# Mark the end of passive reads before running the attaching positive control.
probe api call client.set_label '{"label":"passive-end"}' >marker.json
probe api call session.attach_all '{"event_scope":"all"}' >snapshot.json
probe api call -s "$sid" session.view >view.json
read_status() {
  probe api call -s "$sid" com.superlogical.terminal.program_status "$(jq -cn --arg b "$bid" '{block_id:$b,args:{}}')"
}
read_status >before.json
probe send-key -s "$sid" -b "$bid" enter
wait_for_roster 'any(.sessions[].blocks[]; .attention=="working")'
probe send-key -s "$sid" -b "$bid" enter
wait_for_roster 'any(.sessions[].blocks[]; .attention=="blocked" and
  any(.status.records[]; .id=="check/a" and .state=="error") and
  any(.status.records[]; .id=="check/b" and .kind=="permission"))'
probe send-key -s "$sid" -b "$bid" enter
wait_for_event '"program_status_removed"'
wait_for_roster 'any(.sessions[].blocks[]; .attention=="error" and
  any(.status.records[]; .id=="build/test" and .state=="done") and
  all(.status.records[]; .id!="next" and .id!="check/b"))'
read_status >prompt.json
probe send-key -s "$sid" -b "$bid" enter
wait_for_roster 'any(.sessions[].blocks[]; .attention=="done" and all(.status.records[]; .id!="next"))'
read_status >after.json
read_roster >updated.json
jq -e --arg b "$bid" 'any(.sessions[].blocks[]; .block_id==$b and .attention=="done" and
  all(.status.records[]; .id!="next" and .kind==null))' updated.json
probe api call -s "$sid" session.list_clients >members.json
probe api call -s "$sid" session.view >view-after.json
cmp view.json view-after.json
jq -e '(.clients|length)==1' members.json
jq -e '.records|any(.id=="build/test" and .state=="blocked" and .kind=="permission")' before.json
jq -e '.records|any(.id=="build/test" and .state=="done" and (has("kind")|not)) and all(.id!="next")' after.json

# The fixture driver moves its own second window, then closes the now-empty fixture session.
second=$(jq -er .session_id second.json)
window=$(jq -er '.initial_windows[0].window_id' second.json)
moved=$(jq -er '.initial_windows[0].block_ids[0]' second.json)
probe api call -s "$second" session.transfer_window \
  "$(jq -cn --arg w "$window" --arg s "$sid" '{window_id:$w,to_session_id:$s}')" >transfer.json
wait_for_roster "any(.sessions[]; .session_id==\$source and .blocks==[]) and
  any(.sessions[]; .session_id==\$dest and any(.blocks[]; .block_id==\$block))" \
  --arg source "$second" --arg dest "$sid" --arg block "$moved"
probe api call -s "$second" session.destroy >closed.json
wait_for_roster "(.sessions|length)==1 and .sessions[0].session_id==\$dest and
  any(.sessions[0].blocks[]; .block_id==\$block)" --arg dest "$sid" --arg block "$moved"

# The driver moves a completed terminal. The observer must keep tracking it without a window.
probe api call -s "$sid" session.detach_block "$(jq -cn --arg b "$bid" '{block_id:$b}')" >unplaced.json
wait_for_roster "any(.sessions[].blocks[]; .block_id==\$b and .window_id==null and
  .layer_id==null and .attention==\"done\")" --arg b "$bid"
read_status >unplaced-status.json
cmp after.json unplaced-status.json
probe api call -s "$sid" session.move_block \
  "$(jq -cn --arg b "$bid" --arg a "$moved" '{block_id:$b,anchor_block_id:$a}')" >split.json
wait_for_roster "any(.sessions[].blocks[]; .block_id==\$b and .window_id==\$w and .attention==\"done\")" \
  --arg b "$bid" --arg w "$window"
probe api call -s "$sid" session.float_block \
  "$(jq -cn --arg b "$bid" '{block_id:$b,bounds:[0.1,0.1,0.5,0.5]}')" >float.json
probe api call -s "$sid" session.view >view-floating.json
wait_for_roster "any(.sessions[]; .revision==\$revision)" --argjson revision "$(jq -er .revision float.json)"
jq -es --arg b "$bid" --arg a "$moved" --arg w "$window" --slurpfile float float.json \
  --slurpfile view view-floating.json --slurpfile identity identity.json '
  def terminal($id): .sessions[].blocks[] | select(.block_id==$id);
  (last | terminal($b)) as $final |
  $final.host_id==$identity[0].host_id and $final.layer_id==$float[0].layer_id and
  $final.window_id==$w and $final.attention=="done" and
  any($view[0].windows[] | select(.window_id==$w).layers[];
    .kind=="floating" and .layer_id==$final.layer_id and any(.blocks[]; .block_id==$b)) and
  any(.[]; (terminal($b)) as $placed | (terminal($a)) as $anchor |
    $placed.layer_id!=null and $placed.layer_id==$anchor.layer_id and
    $placed.window_id==$w and $anchor.window_id==$w and $placed.attention=="done")' watch.ndjson

# The floating terminal stays in its window when the last tiled block leaves.
probe api call -s "$sid" session.detach_block "$(jq -cn --arg b "$moved" '{block_id:$b}')" >unplaced-anchor.json
probe api call -s "$sid" session.view >empty-tile.json
wait_for_roster "any(.sessions[].blocks[]; .block_id==\$a and .layer_id==null) and
  any(.sessions[].blocks[]; .block_id==\$b and .layer_id==\$layer and .attention==\"done\")" \
  --arg a "$moved" --arg b "$bid" --arg layer "$(jq -er .layer_id float.json)"

# Hold a separate official CLI attachment through watcher cancellation.
"${command_env[@]}" --autostart=false --server "$sock" 'do' -s "$sid" --fail-fast \
  -e 'rex.call("session.view"); rex.every(60, function() end)' >member.out 2>member.err &
member=$!
wait_for_roster 'any(.sessions[]; .member_count==1 and any(.blocks[]; .attention=="done"))'
inspect_member() {
  probe 'do' --json --all --fail-fast -e '
    local catalog = rex.call("session.attach_all", {event_scope="all"})
    local target = {session_id=catalog.sessions[1].session_id}
    return {members=rex.call("session.list_clients",target), view=rex.call("session.view",target),
            blocks=rex.call("session.list_blocks",target)}'
}
inspect_member >alongside.json
jq -e --argjson pid "$member" '(.members.clients|length)==1 and
  .members.clients[0].principal.pid==$pid and all(.blocks.blocks[]; .owner==null)' alongside.json
kill -TERM "$watcher"
rc=0
wait "$watcher" || rc=$?
watcher=''
test "$rc" = 130
rc=0
wait "$consumer" || rc=$?
consumer=''
test "$rc" = 1
rg -q 'last observation is stale' reader.err
inspect_member >remaining.json
jq -es '.[0]==.[1]' alongside.json remaining.json
kill -TERM "$member"
rc=0
wait "$member" || rc=$?
member=''
test "$rc" = 130
read_roster >released.json
jq -e '.sessions[0].member_count==0 and any(.sessions[0].blocks[]; .attention=="done")' released.json
kill -TERM "$observer"
rc=0
wait "$observer" || rc=$?
observer=''
test "$rc" = 130
rg -qx 'Error: interrupted' events.err
for pid in "$watch_pid" "$native_pid"; do
  jq -es --argjson watcher "$pid" '
    any(.[]; .type=="client_joined" and .payload.client.principal.pid==$watcher) and
    all(.[]; .payload.event.type!="client_connected" or .payload.event.payload.principal.pid!=$watcher)' events.ndjson
done
jq -es '
  map(if .type=="client_changed" then .payload.client.info.label else .payload.event.type end) |
  index("passive-end") as $marker |
  $marker != null and (.[0:$marker] | index("client_connected")==null) and
  (.[$marker:] | index("client_connected")!=null)' events.ndjson
read_status >detached.json
cmp after.json detached.json
jq -n --arg session "$(jq -er .session_id new.json)" --arg second "$(jq -er .session_id second.json)" \
  --arg block "$(jq -er '.initial_windows[0].block_ids[0]' new.json)" \
  --slurpfile methods methods.json --slurpfile api api.json --slurpfile status status-schema.json \
  --slurpfile version version.json --slurpfile roster snapshot.json --slurpfile events events.ndjson \
  --slurpfile before before.json --slurpfile after after.json --slurpfile lua lua.json \
  -f "$tools/rex-fixture.jq" >fixture.json
jq -e '.results["server.version"].api_revision >= 31 and .lua_empty.records == {} and
  any(.events[]; .payload.event.payload.name=="program_status_removed" and .payload.event.payload.payload.reason=="prompt")' fixture.json
# Replay only this terminal's capture. Compare settled states without merging streams by time.
jq -c '.events[]' fixture.json | "$reader" --trace-status session:fixture block:fixture >trace.ndjson
jq -es --slurpfile before before.json --slurpfile prompt prompt.json --slurpfile after after.json '
  def projected: [.records[] | {id:(.id // ""), state, kind, effective_app, updated_at}] | sort_by(.id);
  any(.[]; .attention=="blocked" and projected==($before[0]|projected)) and
  any(.[]; .attention=="error" and projected==($prompt[0]|projected)) and
  (last | .attention=="done" and projected==($after[0]|projected))' trace.ndjson
# Reuse the socket and state directory. Only an explicit new observation may accept the new instance.
stop_fixture
rc=0
wait "$native" || rc=$?
native=''
test "$rc" = 1
rg -qF 'last observation is stale' native.err
start_fixture
probe whoami --json >replacement.json
jq -es '.[0].endpoint==.[1].endpoint and .[0].host_id==.[1].host_id and
  .[0].principal.uid==.[1].principal.uid and .[0].instance_id!=.[1].instance_id' identity.json replacement.json
refuse_identity identity.json 'old server at the same address'
probe api list --json | "$reader" --check-api >replacement-api.json
sample replacement.json | "$reader" >reconnected.json
"$reader" --native "$sock" <replacement.json >native-reconnected.json
jq -es '.[0]==.[1]' reconnected.json native-reconnected.json
jq -e --slurpfile fresh replacement.json '.sessions==[] and .instance_id==$fresh[0].instance_id' reconnected.json
echo "Review $root/fixture.json before copying it to the evidence directory."
