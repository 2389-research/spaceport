#!/bin/bash
# ABOUTME: Exercise the Mac preview launcher with a local Unix stream and no SSH login.
# ABOUTME: Check the isolated environment and exchange messages on the app's stdin.
set -euo pipefail

# Run this file as the app so the assertions see exactly what survives exec.
if [[ ${1:-} == --socket ]]; then
  root=${SPACEPORT_REX_PREVIEW%/identity.json}
  [[ $# == 2 ]]
  if [[ -e "$root/wants-herdr" ]]; then
    [[ -S $2 && $2 == "$(cat "$root/wants-herdr")" ]]
  else
    [[ $2 == "$root/unbound.sock" && ! -e $2 ]]
  fi
  [[ -s $SPACEPORT_REX_PREVIEW && $PWD == "$root" ]]
  [[ $HOME == "$root/home" && $CFFIXED_USER_HOME == "$HOME" && $TMPDIR == "$root/tmp" ]]
  [[ $XDG_STATE_HOME == "$root/state" && $XDG_CONFIG_HOME == "$root/config" ]]
  [[ $XDG_DATA_HOME == "$root/data" && $XDG_CACHE_HOME == "$root/cache" ]]
  [[ -z ${SSH_AUTH_SOCK:-} && ! -e /dev/fd/3 ]]
  if [[ -e "$root/wants-screens" ]]; then
    [[ $SPACEPORT_REX_SCREENS == 1 ]]
  else
    [[ -z ${SPACEPORT_REX_SCREENS:-} ]]
  fi
  echo hello >&0
  read -rt 5 reply
  [[ $reply == ready ]]
  exit 0
fi

cd "$(dirname "$0")"
app="$PWD/${0##*/}"
export SSH_AUTH_SOCK=/nonexistent
cargo() {
  echo 'The preview must not build a Rex CLI.' >&2
  return 1
}
ssh() {
  [[ " $* " == *' -o StrictHostKeyChecking=yes '* ]]
  case " $* " in
  *' -G '*) return 0 ;;
  *' bash -s '*)
    echo "$fixture_login"
    echo 123
    echo 456
    echo '{"endpoint":"unix:///run/user/123/rex/server.sock","account":"fixture","principal":{"kind":"peer","transport":"unix","uid":123,"gid":456},"api_revision":31,"rex_version":"1.0.1"}'
    ;;
  *' -L '*)
    [[ " $* " == *" -L $PWD/forward.sock:/run/user/123/rex/server.sock "* ]]
    if [[ $fixture_mode == --spaces ]]; then touch wants-screens; fi
    if [[ -n ${fixture_socket:-} ]]; then echo "$fixture_socket" >wants-herdr; fi
    exec /bin/zsh -efc '
      zmodload zsh/net/socket
      zsocket -l "$1"
      echo $$ >listener.pid
      echo ready
      zsocket -a "$REPLY"
      read -ru "$REPLY" message
      [[ $message == hello ]]
      print -u "$REPLY" ready
      read -r end
    ' listener "$PWD/forward.sock"
    ;;
  *) return 1 ;;
  esac
}

run_preview() (
  fixture_login=$1
  fixture_mode=${2:---app}
  fixture_socket=${3:-}
  # shellcheck source-path=SCRIPTDIR
  source ./probe-rex-ssh.sh "$app" fixture.invalid /run/user/123/rex/server.sock "$fixture_mode" ${fixture_socket:+"$fixture_socket"}
)

set +e
output=$(run_preview wrong)
result=$?
set -e
root=${output#Private SSH fixture: }
[[ $result == 1 && -s "$root/peer.json" && ! -e "$root/listener.pid" ]]
output=$(run_preview fixture)
root=${output%%$'\n'*}
root=${root#Private SSH fixture: }
printf -v quoted_app '%q' "$app"
[[ -s "$root/identity.json" && $output == *"XDG_STATE_HOME=$root/state $quoted_app rex list --json"* ]]
read -r pid <"$root/listener.pid"
if kill -0 "$pid" 2>/dev/null; then
  echo 'The launcher left the fixture listener running.' >&2
  exit 1
fi
run_preview fixture --spaces
# The synthetic launcher leaves its private Unix socket in place after the listener exits.
run_preview fixture --spaces "$root/forward.sock"
echo 'Spaceport checked the account, stream handoff, explicit screen access and tunnel shutdown.'
