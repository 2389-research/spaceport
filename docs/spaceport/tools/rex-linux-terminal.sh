#!/bin/bash
# ABOUTME: Run two disposable Linux Rex shells for an explicitly requested Mac SSH preview.
# ABOUTME: Pin the private server and return only launch receipts to the local app.
set -euo pipefail
umask 077
root=$1
[[ $root =~ ^/tmp/spaceport-rex\.[a-zA-Z0-9]{8}$ && -O $root && ! -L $root ]]
[[ $(stat -c %a "$root") == 700 ]]
cd "$root"
mkdir state home tmp
touch init.lua
sock=$root/fixture.sock
rex=(env -i PATH=/usr/bin:/bin SHELL=/bin/bash HOME="$root/home" TMPDIR="$root/tmp"
  REX_AUTOSTART=0 REX_CONFIG="$root/init.lua" /bin/rex --autostart=false)
"${rex[@]}" server run --listen "$sock" --state-dir "$root/state" --restore=false --no-fs --config "$root/init.lua" </dev/null >server.log 2>&1 &
server=$!
stop_server() {
  kill -TERM "$server" 2>/dev/null || true
  wait "$server"
  test ! -S "$sock"
}
trap stop_server EXIT
deadline=$((SECONDS + 6))
until [[ -S $sock ]]; do
  kill -0 "$server"
  ((SECONDS < deadline)) || exit 1
done
[[ -O $sock && ! -L $sock && /proc/$server/exe -ef /bin/rex ]]
ss -lxnpH | awk -v s="$sock" -v pid="pid=$server," '$5==s && index($9,pid) {seen=1} END {exit !seen}'
probe() { "${rex[@]}" --server "$sock" --timeout 4s "$@"; }
id -un
id -u
id -g
probe whoami --json | jq -ec .
for name in build review; do
  mkdir "$root/home/$name"
  probe new --shell=none --cwd "$root/home/$name" --json "$name-$(hostname -s)" -- /bin/bash --noprofile --norc -i >"$name.json"
done
jq -esc 'select(length==2)' build.json review.json
detached_pid() {
  probe 'do' --json --all --fail-fast --args "@$1.json" -e '
    assert(rex.call("session.attach_all", {event_scope="session"}))
    local t = {session_id=rex.args.session_id, block_id=rex.args.initial_windows[1].block_ids[1], args={}}
    for _,s in ipairs(rex.call("session.list").sessions or {}) do
      if s.session_id == t.session_id then
        local session = {session_id=t.session_id}
        local clients = rex.call("session.list_clients", session).clients or {}
        for _,block in ipairs(rex.call("session.list_blocks",session).blocks or {}) do
          if block.block_id == t.block_id then
            local p = assert(rex.call("com.superlogical.terminal.process",t))
            if p.child and not p.last_exit then return {pid=p.child.pid, members=#clients} end
            assert(p.last_exit)
          end
        end
        return {pid=0, members=#clients}
      end
    end
    return {pid=0, members=0}' | jq -er 'select(.members==0) | .pid | select(.>=0)'
}
detached_pids() {
  local build review
  build=$(detached_pid build) || return 1
  review=$(detached_pid review) || return 1
  echo "$build $review"
}
before=$(detached_pids)
read -r first second <<<"$before"
[[ $first != 0 && $second != 0 && $first != "$second" ]]
echo "$before"
echo ready
while read -r request; do
  [[ $request == inspect ]] || exit 1
  deadline=$((SECONDS + 6))
  until after=$(detached_pids); do
    ((SECONDS < deadline)) || exit 1
  done
  read -r build review <<<"$after"
  [[ ($build == 0 || $build == "$first") && ($review == 0 || $review == "$second") ]]
  echo "detached $after"
done
