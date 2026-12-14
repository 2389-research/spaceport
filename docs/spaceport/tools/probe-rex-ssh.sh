#!/bin/bash
# ABOUTME: Check a running Linux Rex test server over an authenticated SSH Unix socket forward.
# ABOUTME: Run the read-only Spaceport preview or qualify a Rex CLI against the test server.
set -euo pipefail
umask 077
if [[ ($# != 3 && ($# != 4 || ($4 != --exercise && $4 != --trust && $4 != --app && $4 != --spaces)) &&
  ($# != 5 || $4 != --spaces || $5 != /* || ! -S $5)) || $1 != /* || ! -f $1 || ! -x $1 || $(uname) != Darwin ||
  ! $2 =~ ^[a-zA-Z0-9][a-zA-Z0-9@._-]*$ || (! $3 =~ ^/run/user/[0-9]+/rex/server\.sock$ && ($# != 3 || ($3 != --interactive && $3 != --check-terminal))) ]]; then
  echo "Usage: $0 /absolute/path/to/rex [user@]verified-test-host /run/user/UID/rex/server.sock [--exercise | --trust]" >&2
  echo "       $0 /absolute/path/to/spaceport [user@]verified-test-host /run/user/UID/rex/server.sock --app | --spaces [/absolute/path/to/herdr.sock] (macOS and jq)" >&2
  echo "       $0 /absolute/path/to/spaceport [user@]verified-test-host --interactive | --check-terminal (starts a disposable Linux Rex server)" >&2
  exit 2
fi
bin=$1
host=$2
remote=$3
mode=${4:-read}
if [[ $mode == --spaces ]]; then mode=--app; fi
tools=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
prefix=rxssh
if [[ $3 == --interactive || $3 == --check-terminal ]]; then
  mode=--interactive
  prefix=rx
elif [[ $mode != --app ]]; then
  repo=$(cd "$tools/../../.." && pwd)
  client="$repo/crates/spaceport-rex-client"
  reader=$(cd "$repo" && cargo build --locked -p spaceport-rex-client --example roster --message-format=json |
    jq -er 'select(.reason=="compiler-artifact" and .target.name=="roster") | .executable')
fi
root=$(mktemp -d "/private/tmp/$prefix.XXXXXX")
echo "Private SSH fixture: $root"
cd "$root"
mkdir home tmp
touch init.lua
ssh_options=(-T -o BatchMode=yes -o StrictHostKeyChecking=yes -o UpdateHostKeys=no -o ForwardAgent=no
  -o ForwardX11=no -o ControlMaster=no -o ControlPath=none -o PermitLocalCommand=no
  -o ConnectTimeout=8 -o ServerAliveInterval=5 -o ServerAliveCountMax=2)
extras=$(ssh -G "${ssh_options[@]}" "$host" |
  awk '/^(localforward|remoteforward|dynamicforward|remotecommand) / {print $1}')
if [[ -n "$extras" ]]; then
  echo 'Use a test host without extra SSH forwards or a remote command.' >&2
  exit 2
fi
# Use a private test alias and the public test vector from RFC 8032 section 7.1.
# Never edit the login's trust store or offer credentials for a negative control.
refuse_host() {
  local rc=0
  LC_ALL=C ssh "${ssh_options[@]}" -o ClearAllForwardings=yes -o PreferredAuthentications=none \
    -o HostKeyAlgorithms=ssh-ed25519 -o HostKeyAlias=spaceport-rex-test.invalid \
    -o "UserKnownHostsFile=$root/test_hosts" "$host" true >"$1.out" 2>"$1.err" || rc=$?
  test "$rc" = 255
  test ! -s "$1.out"
  grep -qF "$2" "$1.err"
  grep -qF 'Host key verification failed' "$1.err"
}
if [[ $mode == --trust ]]; then
  touch test_hosts
  refuse_host unknown 'No ED25519 host key is known'
  test ! -s test_hosts
  echo 'spaceport-rex-test.invalid ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea' >test_hosts
  cp test_hosts original_hosts
  refuse_host changed 'REMOTE HOST IDENTIFICATION HAS CHANGED'
  cmp original_hosts test_hosts
  echo 'OpenSSH refused unknown and changed keys without updating the test pin.'
fi

verify_login() {
  jq -es --arg target "unix://$remote" --arg account "$login" --arg uid "$login_uid" --arg gid "$login_gid" '
    length==1 and (.[0] | .endpoint==$target and .principal.kind=="peer" and
      .principal.transport=="unix" and .api_revision==31 and .rex_version=="1.0.1" and
      .account==$account and .principal.uid==($uid|tonumber) and .principal.gid==($gid|tonumber))' >/dev/null
}

# Check the listening process before opening a Rex connection. A socket unit alone could start a service.
direct_identity() {
  local login login_uid login_gid
  ssh "${ssh_options[@]}" -o ClearAllForwardings=yes "$host" "bash -s -- $remote $mode" >direct.txt <<'REMOTE'
set -euo pipefail
socket=$1
test "$socket" = "/run/user/$(id -u)/rex/server.sock"
test -S "$socket"
test ! -L "$socket"
test -O "$socket"
test "$(systemctl --user show rex.socket --property=ActiveState --value)" = inactive
running_rex() {
  local pid
  pid=$(ss -lxnpH | awk -v s="$1" '
    $5==s {n++; if ($9 ~ /^users:\(\("rex",pid=[0-9]+,fd=[0-9]+\)\)$/) {split($9,a,/[=,]/); print a[3]}}
    END {exit n!=1}') || return 1
  [[ -n $pid && /proc/$pid/exe -ef /bin/rex ]]
}
if [[ $2 == --trust ]]; then
  # An abstract Linux socket disappears with its listener. No Rex unit is modified.
  activation="@spaceport-rex-$$"
  systemd-socket-activate -l "$activation" /bin/false </dev/null 2>/dev/null &
  activator=$!
  trap 'kill "$activator" 2>/dev/null || true; wait "$activator" || true' EXIT
  deadline=$((SECONDS + 5))
  until ss -lxnpH | awk -v s="$activation" -v p="pid=$activator," '$5==s && index($9,p) {seen=1} END {exit !seen}'; do
    kill -0 "$activator"
    ((SECONDS < deadline)) || exit 1
  done
  if running_rex "$activation"; then exit 1; fi
  kill -0 "$activator"
fi
running_rex "$socket"
identity() {
  env -i PATH=/usr/bin:/bin HOME=/nonexistent REX_CONFIG=/dev/null REX_AUTOSTART=0 \
    /bin/rex --autostart=false --server "$1" --timeout 4s whoami --json
}
missing="$socket.absent.$$"
test ! -e "$missing" && test ! -L "$missing" || exit 1
if identity "$missing" >/dev/null 2>&1; then exit 1; else test "$?" = 4; fi
test ! -e "$missing"
id -un
id -u
id -g
identity "$socket"
REMOTE
  {
    read -r login
    read -r login_uid
    read -r login_gid
    cat >peer.json
  } <direct.txt
  verify_login <peer.json
  if [[ $mode == --trust ]]; then
    for change in '.account+="-wrong"' '.principal.uid+=1' '.principal.gid+=1' '.endpoint="unix:///wrong"'; do
      jq "$change" peer.json >wrong.json
      if verify_login <wrong.json; then
        echo "Accepted unexpected identity for $change" >&2
        exit 1
      fi
    done
  fi
  cat peer.json
}
if [[ $mode == --interactive ]]; then
  echo 'Opening two disposable remote shells. Ending the probe or losing SSH stops this private server.'
  remote_dir=$(ssh "${ssh_options[@]}" -o ClearAllForwardings=yes "$host" 'mktemp -d /tmp/spaceport-rex.XXXXXXXX')
  [[ $remote_dir =~ ^/tmp/spaceport-rex\.[a-zA-Z0-9]{8}$ ]]
  remote=$remote_dir/fixture.sock
  echo "Private Linux fixture: $remote_dir"
else
  direct_identity >identity.json
fi
if [[ $mode == --trust ]]; then
  echo 'Refused the activation listener and mismatched account, UID, GID and endpoint.'
  exit 0
fi
sock=$root/forward.sock
remote_command='echo ready; read -r end'
if [[ $mode == --interactive ]]; then
  sock=$root/fixture.sock
  # Send the script as data to Bash. Leave stdin for the lifetime of the tunnel.
  script=$(base64 <"$tools/rex-linux-terminal.sh" | tr -d '\n')
  remote_command="bash -c \"\$(printf %s $script | base64 -d)\" rex $remote_dir"
fi
phase=''
producer=''
consumer=''
counter=''
native=''
native_counter=''
mkfifo control
ssh "${ssh_options[@]}" -o ExitOnForwardFailure=yes -o StreamLocalBindMask=0177 -o StreamLocalBindUnlink=no \
  -L "$sock:$remote" "$host" "$remote_command" <control >ready 2>ssh.err &
tunnel=$!
cleanup() {
  local result=$?
  if [[ -n "$phase" ]]; then
    echo "Unconfirmed fixture after $phase. Inspect $root/created.json and the server before recovery. Do not repeat the write." >&2
  fi
  exec 3>&-
  if [[ $mode == --interactive ]]; then
    wait "$tunnel" || {
      echo "Verify the remote fixture stopped. Inspect $root/ssh.err." >&2
      result=1
    }
    tunnel=''
  fi
  for pid in "$producer" "$consumer" "$counter" "$tunnel" "$native" "$native_counter"; do
    if [[ -n "$pid" ]]; then
      kill "$pid" 2>/dev/null || true
      wait "$pid" || true
    fi
  done
  if [[ $mode != --app && -S "$sock" ]]; then unlink "$sock"; fi
  exit "$result"
}
trap cleanup EXIT
exec 3>control
deadline=$((SECONDS + 12))
until [[ -S "$sock" && -s ready ]] && { [[ $mode != --interactive ]] || grep -qx ready ready; }; do
  if ! kill -0 "$tunnel" || ((SECONDS >= deadline)); then
    echo "SSH failed. Inspect $root/ssh.err" >&2
    exit 1
  fi
done
if [[ $mode == --app || $mode == --interactive ]]; then
  mkdir state config data cache
  terminal_env=()
  flags=()
  if [[ ${4:-} == --spaces ]]; then terminal_env=(SPACEPORT_REX_SCREENS=1); fi
  if [[ $mode == --interactive ]]; then
    {
      read -r login
      read -r login_uid
      read -r login_gid
      read -r pin
      read -r created
      read -r shell_pids
    } <ready
    verify_login <<<"$pin"
    printf '%s\n' "$pin" >identity.json
    [[ $shell_pids =~ ^[1-9][0-9]*[[:space:]][1-9][0-9]*$ ]]
    printf '%s\n' "$created" >targets.json
    if [[ $3 == --check-terminal ]]; then
      flags=(--integration-test)
      terminal_env=(SPACEPORT_REX_TERMINAL=desktop SPACEPORT_REX_CHECK_PIDS="$shell_pids")
    else
      bin=$(bash "$tools/rex-mac-bundle.sh" "$root" "$bin")
      terminal_env=(SPACEPORT_REX_TERMINAL=interactive)
    fi
  fi
  printf 'Inspect while open: XDG_STATE_HOME=%q %q rex list --json\n' "$root/state" "$bin"
  # Spaceport verifies the peer against the SSH identity on this same stream.
  # Close the tunnel control pipe in the child and keep the launcher waiting for quit.
  inspections=0
  inspect_shells() {
    local deadline
    inspections=$((inspections + 1))
    echo inspect >&3
    deadline=$((SECONDS + 12))
    until [[ $(grep -cE '^detached [0-9]+ [0-9]+$' ready) == "$inspections" ]]; do
      kill -0 "$tunnel"
      ((SECONDS < deadline)) || exit 1
    done
    read -r _ build review < <(tail -1 ready)
  }
  while true; do
    env -i PATH=/usr/bin:/bin SHELL=/bin/sh HOME="$root/home" CFFIXED_USER_HOME="$root/home" TMPDIR="$root/tmp" \
      XDG_STATE_HOME="$root/state" XDG_CONFIG_HOME="$root/config" XDG_DATA_HOME="$root/data" XDG_CACHE_HOME="$root/cache" \
      ${terminal_env[@]+"${terminal_env[@]}"} SPACEPORT_REX_PREVIEW="$root/identity.json" /bin/zsh -efs -- "$sock" "$bin" ${flags[@]+"${flags[@]}"} --socket "${5:-$root/unbound.sock}" 3>&- <<'PREVIEW'
zmodload zsh/net/socket
zsocket "$1"
shift
exec "$@" <&$REPLY {REPLY}>&-
PREVIEW
    if [[ $mode == --app ]]; then break; fi
    inspect_shells
    if [[ $3 == --check-terminal ]]; then
      [[ "$build $review" == "$shell_pids" ]]
      echo "Both Linux shells remain alive with zero clients. PIDs $shell_pids."
      break
    fi
    if [[ $build != 0 || $review != 0 ]]; then
      echo "Detached. Build PID $build, review PID $review (0 means exited)."
      if ! read -r -p "Reopen the running remote shells? [y/N] " reply || [[ $reply != [yY] ]]; then break; fi
      # A shell can finish while the launcher waits for the reply.
      inspect_shells
    fi
    if [[ $build == 0 && $review == 0 ]]; then
      echo 'Both remote shells exited.'
      break
    fi
    # Never replace a closed shell with another session from the roster.
    jq -ce --arg build "$build" --arg review "$review" '
      [ (.[0] | select($build!="0")), (.[1] | select($review!="0")) ]' <<<"$created" >targets.json
  done
  exit 0
fi
command_env=(env -i PATH=/usr/bin:/bin HOME="$root/home" CFFIXED_USER_HOME="$root/home" TMPDIR="$root/tmp"
  SHELL=/bin/sh REX_AUTOSTART=0 REX_CONFIG="$root/init.lua" "$bin" --autostart=false --server "$sock" --timeout 5s)
probe() { "${command_env[@]}" "$@"; }
match_identity() {
  jq -es --slurpfile pin identity.json '
  def identity: [.host_id,.instance_id,.account,.principal.kind,.principal.transport,.principal.uid,.principal.gid,.api_revision,.rex_version];
  length==1 and (.[0]|identity)==($pin[0]|identity)' >/dev/null
}
probe whoami --json | match_identity
jq '.account+="-wrong"' identity.json >mismatch.json
if cat mismatch.json identity.json | match_identity || cat identity.json mismatch.json | match_identity; then
  echo 'Accepted conflicting SSH identities.' >&2
  exit 1
fi
echo 'Forwarded identity matches the SSH-side read.'
probe api list --json | "$reader" --check-api >api.json
snapshot() {
  probe 'do' --json --all --fail-fast --args @identity.json - <"$client/roster.lua" | "$reader"
}
snapshot | jq -ec --slurpfile pin identity.json '
    select(.instance_id==$pin[0].instance_id and .host_id==$pin[0].host_id and .endpoint==$pin[0].endpoint) |
    {sessions:(.sessions|length),terminals:([.sessions[].blocks[]|select(.attention!=null)]|length)}'
check_disconnect() {
  mkfifo native-reports
  jq -c --unbuffered '.sessions|length' <native-reports >native-counts &
  native_counter=$!
  "$reader" --follow "$sock" <identity.json >native-reports 2>native.err &
  native=$!
  jq '.watch=true' identity.json >watch-identity.json
  mkfifo observations reports
  jq -c --unbuffered '.sessions|length' <reports >counts &
  counter=$!
  "$reader" --watch <observations >reports 2>reader.err &
  consumer=$!
  "${command_env[@]}" 'do' --all --fail-fast --args @watch-identity.json - \
    <"$client/roster.lua" >observations 2>watch.err &
  producer=$!
  local until_time=$((SECONDS + 15)) rc=0
  until [[ -s counts && -s native-counts ]]; do
    if ! kill -0 "$producer" || ! kill -0 "$consumer" || ! kill -0 "$native" || ((SECONDS >= until_time)); then
      echo "No live roster. Inspect $root/watch.err and reader.err." >&2
      exit 1
    fi
  done
  kill -TERM "$tunnel"
  wait "$tunnel" || true
  tunnel=''
  until_time=$((SECONDS + 10))
  while kill -0 "$producer" 2>/dev/null || kill -0 "$consumer" 2>/dev/null || kill -0 "$native" 2>/dev/null; do
    if ((SECONDS >= until_time)); then
      echo "Rex did not disconnect. Inspect $root/watch.err and reader.err." >&2
      exit 1
    fi
  done
  wait "$producer" || true
  producer=''
  wait "$consumer" || rc=$?
  consumer=''
  wait "$counter"
  counter=''
  test "$rc" = 1
  grep -qF 'last observation is stale' reader.err
  rc=0
  wait "$native" || rc=$?
  native=''
  wait "$native_counter"
  native_counter=''
  test "$rc" = 1
  grep -qF 'last observation is stale' native.err
  direct_identity | match_identity
  echo 'Tunnel loss ended the watch as stale. The same server still answers.'
}
if [[ $# == 3 ]]; then
  check_disconnect
  exit 0
fi

# Only the explicit driver creates work. Leave existing sessions out of saved test results.
label="spaceport-${root##*/}"
catalog_digest() {
  snapshot | jq -c '[.sessions[] | [.session_id, (.blocks|map(.block_id)|sort)]] | sort' | shasum -a 256
}
catalog_digest >before.sha
probe api call client.list |
  jq -c '[.clients[] | select(.info.kind=="app") | .client_id] | sort' >expected-apps.json
phase='session creation'
probe new --json --shell=none --cwd /tmp "$label" -- /bin/timeout 90 /bin/sh -c '
  printf "\033]7501;id=check:state=blocked:kind=permission\033\\\\"
  read -r advance || exit 1
  printf "\033]7501;id=check:state=done\033\\\\"
  read -r finish' >created.json
sid=$(jq -er '.session_id | select(length>0)' created.json)
bid=$(jq -er '.initial_windows[0].block_ids[0] | select(length>0)' created.json)
own_terminal() {
  jq -ec --arg sid "$sid" --arg bid "$bid" --arg label "$label" '
    .sessions[] | select(.session_id==$sid and .label==$label and (.blocks|length)==1) |
    .member_count as $members |
    .blocks[0] | select(.block_id==$bid) |
    {members:$members,attention,records:[.status.records[] | {id,state,kind}]}'
}
# The official app can follow new sessions. Compare its membership and layout around a passive read.
inspect_fixture() {
  probe 'do' --json --all --fail-fast --args @created.json -e '
    rex.call("session.attach_all", {event_scope="all"})
    local t={session_id=rex.args.session_id}
    local members=rex.call("session.list_clients", t).clients or {}
    for _,client in ipairs(members) do
      assert(client.info.kind=="app", "unexpected session member")
    end
    return {instance=rex.call("server.status").instance_id, count=#members, clients=members,
            view=rex.call("session.view",t), blocks=rex.call("session.list_blocks",t).blocks}' |
    jq -ecS --slurpfile pin identity.json --arg sid "$sid" --arg bid "$bid" --arg label "$label" '
      select(.instance==$pin[0].instance_id and .view.session_id==$sid and .view.label==$label and
        (.blocks|length)==1 and .blocks[0].block_id==$bid) |
      {count,view,clients:([.clients[]|.client_id]|sort),blocks}'
}
# App clients can join after the shell reports its first status. Wait for their actual IDs.
wait_for_members() {
  # Allow the app half the fixture's 90 seconds. It can still be absent at 15 seconds.
  local deadline=$((SECONDS + 45))
  while true; do
    inspect_fixture >arrival.json
    if jq -e --slurpfile expected expected-apps.json '.clients==$expected[0]' arrival.json >/dev/null; then
      return
    fi
    if ((SECONDS >= deadline)); then
      echo 'The expected app clients did not join the test session.' >&2
      exit 1
    fi
  done
}
wait_status() {
  local deadline=$((SECONDS + 15))
  while true; do
    snapshot | own_terminal >current.json
    if jq -e --arg state "$1" '
    .attention==$state and any(.records[]; .id=="check" and .state==$state and
      .kind==(if $state=="blocked" then "permission" else null end))' current.json >/dev/null; then
      break
    fi
    if ((SECONDS >= deadline)); then
      exit 1
    fi
  done
  inspect_fixture >member-before.json
  snapshot | own_terminal >verified.json
  "$reader" --native "$sock" <identity.json | own_terminal >native-verified.json
  cmp verified.json native-verified.json
  inspect_fixture >member-after.json
  cmp member-before.json member-after.json
  jq -e --slurpfile expected expected-apps.json '.clients==$expected[0]' member-after.json >/dev/null
  cmp current.json verified.json
  jq -e --slurpfile roster verified.json '.count==$roster[0].members' member-after.json >/dev/null
  echo "Synthetic terminal reported $1 with unchanged membership and view."
}
wait_for_members
wait_status blocked
phase='synthetic task input'
probe send-key -s "$sid" -b "$bid" enter
wait_status 'done'
phase='fixture cleanup'
probe api call -s "$sid" session.destroy >destroyed.json
catalog_digest >after.sha
cmp before.sha after.sha
phase=''
echo 'Original session and block IDs preserved.'
check_disconnect
