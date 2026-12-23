#!/bin/bash
# ABOUTME: Run the direct Tailscale HTTPS Rex journey in a private Spaceport sandbox.
# ABOUTME: Refuse an endpoint, a device or a step this build cannot cover rather than pretend.
#
# One command over one built-in Rex HTTPS endpoint: the client's own identity
# check on both channels, then Add Device, the saved catalog, the roster, first
# paint and one disconnect in the native window, then the recorded transport,
# server version, api revision and negotiated abilities, then the saved device
# opening again. The steps that follow a session this probe created (paste,
# large output, shared input, create) have no direct-endpoint vehicle yet, so
# they are named and the run exits 9 instead of reporting them as run.
#
# Exit codes, so a caller reads the refusal rather than a message:
#   0  --gate only: the refusals passed and nothing was dialed (a full run of this
#      build ends 9 by construction, because four steps have no vehicle yet)
#   2  usage, or a required tool is missing
#   3  the endpoint is not a Rex built-in HTTPS origin
#   4  the Spaceport binary is not an absolute executable
#   5  this platform cannot run the native window fixture
#   6  the sandbox catalog holds a device that is not this endpoint
#   7  the endpoint did not verify, or the read recorded nothing
#   8  the native window fixture did not reach its verdict
#   9  a journey step has no vehicle against a direct endpoint
#
# The script prints no address, path, ticket, account or terminal text: the
# private root it names is its own `mktemp` directory, and the qualification
# record is the app's own doctor report, which quotes no device.
set -euo pipefail
umask 077

readonly EXIT_USAGE=2
readonly EXIT_ENDPOINT=3
readonly EXIT_BINARY=4
readonly EXIT_PLATFORM=5
readonly EXIT_SANDBOX=6
readonly EXIT_IDENTITY=7
readonly EXIT_DEVICE=8
readonly EXIT_UNCOVERED=9

usage() {
  cat >&2 <<'USAGE'
Usage: probe-rex-direct.sh /absolute/path/to/spaceport https://<node>.<tailnet>.ts.net [--gate]

  --gate   Check the endpoint, the binary, the platform and the sandbox only.
           Nothing is dialed and no window opens.

The Spaceport binary must be built on macOS with --features integration-test,
because the window fixture the run drives is compiled only into that build.
The endpoint must be one Rex server's own Tailscale HTTPS origin: complete
MagicDNS name, port 443, no path, no user part. jq and cargo are required.
USAGE
}

frame() {
  printf '%s\n' "$*" >&2
}

# The client's own rule for a built-in Rex HTTPS origin (crates/spaceport-rex-client
# `tailnet_host`): the node's complete MagicDNS name, at least two labels, each
# one to 63 lowercase letters, digits or dashes, and no port, path or user part.
is_tailnet_origin() {
  local endpoint=$1 host name label
  local labels=()
  [[ $endpoint == https://* ]] || return 1
  host=${endpoint#https://}
  [[ $host == *.ts.net ]] || return 1
  (( ${#host} <= 253 )) || return 1
  name=${host%.ts.net}
  [[ $name == *.* ]] || return 1
  IFS=. read -r -a labels <<<"$name"
  for label in "${labels[@]}"; do
    (( ${#label} >= 1 && ${#label} <= 63 )) || return 1
    [[ $label != -* && $label != *- ]] || return 1
    [[ $label =~ ^[a-z0-9-]+$ ]] || return 1
  done
}

mode=full
if [[ $# != 2 && $# != 3 ]]; then
  usage
  exit $EXIT_USAGE
fi
if [[ $# == 3 ]]; then
  if [[ $3 != --gate ]]; then
    usage
    exit $EXIT_USAGE
  fi
  mode=gate
fi
app=$1
# The address the app saves: lowercase, with no trailing slash, and only when
# it is written `https://` — the app's own `device::address` normalizes nothing
# else. macOS ships bash 3.2, so the case fold goes through tr rather than
# ${var,,}.
url=$2
if [[ $url == https://* ]]; then
  url=$(printf '%s' "$url" | tr '[:upper:]' '[:lower:]')
  url=${url%/}
fi
if [[ $app != /* || ! -x $app || ! -f $app ]]; then
  frame 'The first argument must name an absolute Spaceport executable.'
  exit $EXIT_BINARY
fi
if ! is_tailnet_origin "$url"; then
  frame 'The endpoint is not a Rex built-in HTTPS origin: https://<node>.<tailnet>.ts.net, port 443 only.'
  exit $EXIT_ENDPOINT
fi
if [[ $(uname) != Darwin ]]; then
  frame 'The window fixture behind Add Device is compiled on macOS only. Run this on macOS.'
  exit $EXIT_PLATFORM
fi
if [[ $mode == full ]] && { ! command -v cargo >/dev/null || ! command -v jq >/dev/null; }; then
  usage
  exit $EXIT_USAGE
fi

tools=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$tools/../../.." && pwd)
root=$(mktemp -d /private/tmp/rxd.XXXXXX)
mkdir -p "$root/home" "$root/tmp" "$root/work" "$root/state" "$root/config" "$root/data" "$root/cache" "$root/logs" "$root/config/spaceport"
echo "Private root: $root"
cd "$root"

# The settings the fixture's own tests write: Rex on, and no name prompt in
# front of a creation. The Herdr daemon path stays unbound, so nothing this run
# starts can reach a user's Herdr (D58) or write outside this root.
printf 'rex_enabled = true\n' >"$root/config/spaceport/config.local.toml"
printf '[ui]\nprompt_new_tab_name = false\nprompt_new_workspace_name = false\n' >"$root/config/spaceport/view.toml"
printf 'onboarding = false\n' >"$root/config.toml"

app_env=(env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=/bin/sh TERM=xterm-256color PS1='RX> '
  HOME="$root/home" CFFIXED_USER_HOME="$root/home" TMPDIR="$root/tmp" XDG_RUNTIME_DIR="$root/work"
  XDG_CONFIG_HOME="$root/config" XDG_STATE_HOME="$root/state" XDG_DATA_HOME="$root/data"
  XDG_CACHE_HOME="$root/cache" HERDR_CONFIG_PATH="$root/config.toml"
  HERDR_SOCKET_PATH="$root/work/daemon.sock" HERDR_CLIENT_SOCKET_PATH="$root/work/no-herdr.sock")

window=''
cleanup() {
  if [[ -n $window ]]; then
    kill "$window" 2>/dev/null || true
    wait "$window" 2>/dev/null || true
  fi
}
trap cleanup EXIT

# The saved catalog this sandbox opens. One direct endpoint is this probe's own
# device; a local socket, a bare host or an SSH alias would open something else,
# so it is refused without naming it. Run before every stage that dials.
guard_catalog() {
  local catalog=$root/state/spaceport/rex-hosts.json target
  [[ -e $catalog ]] || return 0
  if [[ ! -f $catalog ]]; then
    frame "The sandbox catalog is not a file: $catalog"
    exit $EXIT_SANDBOX
  fi
  if ! jq -e 'type == "array"' "$catalog" >/dev/null 2>&1; then
    frame "The sandbox catalog is not the saved device list: $catalog"
    exit $EXIT_SANDBOX
  fi
  while IFS= read -r target; do
    if [[ $target != "$url" ]]; then
      frame 'The sandbox catalog holds a device that is not this endpoint. A direct probe opens only its own Tailscale origin.'
      exit $EXIT_SANDBOX
    fi
  done < <(jq -r '.[] | .target' "$catalog")
}

gate() {
  guard_catalog
  frame 'Gate passed: one Tailscale HTTPS origin, an explicit binary, a private root and no other device.'
}

# Both channels of the endpoint, verified against the client's own rules: the
# certificate, the published endpoint and the signed-in Tailscale user. This
# joins no session and sends no input.
identity() {
  local log=$root/logs/identity.log
  if ! ( cd "$repo" && SPACEPORT_REX_IDENTITY_TARGET="$url" cargo test --locked -p spaceport-rex-client --lib \
    device::tests::verify_identity_only -- --ignored --exact ) >"$log" 2>&1; then
    frame "The endpoint did not verify on both channels. Inspect $log"
    exit $EXIT_IDENTITY
  fi
}

# One native window launch. `add` fills the Add Device form, saves the device,
# connects, reads one roster, paints the passive screen and disconnects;
# `reconnect` opens the saved device again. The verdict is the app's own line.
fixture_step() {
  local step=$1 log=$root/logs/$step.log pid rc=0 deadline=$((SECONDS + 180))
  guard_catalog
  "${app_env[@]}" HERDR_TEST_LOCAL_CONTROLS_ONLY=1 SPACEPORT_REX_TEST_HOST="$url" \
    SPACEPORT_REX_TEST_STEP="$step" "$app" --sidebar-test >"$log" 2>&1 &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    if (( SECONDS >= deadline )); then
      kill "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
      frame "The $step window did not finish in 180 s. Was the app built with --features integration-test? Inspect $log"
      exit $EXIT_DEVICE
    fi
    sleep 0.5
  done
  wait "$pid" || rc=$?
  if (( rc != 0 )) || ! grep -qxF 'Rex device PASS' "$log"; then
    frame "The $step window did not reach its verdict. Inspect $log"
    exit $EXIT_DEVICE
  fi
}

# The app's own explanation of the saved device, one bounded read of it that
# joins no session: the transport, the server version, the api revision and the
# abilities this client negotiated. The report quotes no address.
record() {
  local log=$root/logs/record.log report=$root/doctor.json rc=0 deadline=$((SECONDS + 60))
  guard_catalog
  "${app_env[@]}" "$app" >>"$log" 2>&1 &
  window=$!
  while :; do
    rc=0
    "${app_env[@]}" "$app" rex doctor --json --probe >"$report" 2>>"$log" || rc=$?
    # 4 and 8 mean the window has not read the catalog yet: ask again.
    if (( rc == 0 )); then break; fi
    if (( rc == 1 || rc == 7 )) && jq -e 'has("verdict")' "$report" >/dev/null 2>&1; then break; fi
    if ! kill -0 "$window" 2>/dev/null || (( SECONDS >= deadline )); then
      frame "The window did not answer rex doctor. Inspect $log"
      exit $EXIT_IDENTITY
    fi
    sleep 0.2
  done
  if (( rc != 0 )) || ! jq -e '.devices | length == 1' "$report" >/dev/null 2>&1; then
    frame "The device did not answer the doctor's read. Inspect $report"
    exit $EXIT_IDENTITY
  fi
  if [[ $(jq -r '.devices[0].transport' "$report") != tailscale ]] ||
    ! jq -e '.devices[0].api_revision != null and .devices[0].rex_version != null' "$report" >/dev/null; then
    frame "The read recorded no Tailscale roster with a version and an api revision. Inspect $report"
    exit $EXIT_IDENTITY
  fi
  jq -r '.devices[0] | "transport=\(.transport) rex_version=\(.rex_version) api_revision=\(.api_revision) capability_gaps=\(.capability_gaps | join(",")) sessions=\(.sessions) blocks=\(.blocks)"' "$report"
  echo "Qualification record: $report"
  "${app_env[@]}" "$app" app quit --json >>"$log" 2>&1 || true
  deadline=$((SECONDS + 30))
  while kill -0 "$window" 2>/dev/null && (( SECONDS < deadline )); do sleep 0.2; done
  kill "$window" 2>/dev/null || true
  wait "$window" 2>/dev/null || true
  window=''
}

if [[ $mode == gate ]]; then
  gate
  echo 'Nothing was dialed. Run again without --gate to reach the endpoint.'
  exit 0
fi

gate
identity
fixture_step add
record
fixture_step reconnect

cat <<'STEPS'
step          result   why
add           pass     the Add Device form saved one device and connected to it
roster        pass     the window held one complete roster before it painted
first-paint   pass     a live passive screen with columns and a read-only pane
record        pass     transport, server version, api revision, abilities and the endpoint's counts
reconnect     pass     the saved device opened again after the first window disconnected
detach        partial  the window disconnected and the read still listed its sessions; no reader proves that shell itself survived
paste         not-run  the window fixture types keystrokes into two panes named by env, so it cannot paste into a pane this probe created
large-output  not-run  the sequence and its history drag need that same two-pane tab, which revision 31 cannot create through this client
shared-input  not-run  a second client typing beside this one needs a session this probe created and a second pane to hold it
create        not-run  session.create against a direct endpoint has no headless vehicle; the app's New Workspace needs a running window
STEPS
frame 'Verified the identity and the native device flow. The steps marked not-run have no direct-endpoint vehicle in this build.'
exit $EXIT_UNCOVERED
