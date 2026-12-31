# Rex live matrix on lab-rex — g1611 (#1047 bullet 4)

**The bullet-4 live matrix ran from the Mac client against the disposable
`lab-rex` guest over SSH: an interrupted SSH transport ends the observation with
no reconnect or replay, and a restarted `rex` server changes the instance
identity so a pin held before the restart can no longer match.** Wake and
network-switch legs remain `not_run` (they need a real machine sleep or a second
network path).

## Host and fixture

- Client: macOS arm64 (indigo), `spaceport-rex-client` integration tests.
- Server: disposable Ubuntu 24.04 guest `lab-rex` (10.20.2.60), `rex 1.0.1` at
  `/bin/rex` (api revision 31), listening on
  `/run/user/1000/rex/server.sock` with its own state directory and
  `--restore=false`. No personal daemon, config or session.
- Transport: OpenSSH with `BatchMode=yes`, `StrictHostKeyChecking=yes`,
  `UpdateHostKeys=no`, no agent/X11 forwarding, no `ControlMaster`; two
  independent channels per connection (`ssh::connect_pending`).

## Legs

| Leg | How it ran | Observation | Result |
| --- | --- | --- | --- |
| **Interrupted SSH** | New ignored live test `an_interrupted_ssh_ends_the_observation_without_a_reconnect` in `crates/spaceport-rex-client/tests/ssh.rs`: connect, settle one roster and activate the guard, hold the observation open, cut the SSH channels on the guest (`pkill -x socat`), then wait for the outcome with a bound. Command: `SPACEPORT_REX_TEST_HOST=clint@10.20.2.60 cargo test --locked -p spaceport-rex-client --test ssh -- --ignored --test-threads=1` | At least one settled frame before the cut; the cut ends the observation **with an error** — no reconnect, no replay, no further publication. `passive_ssh` passes beside it (2 passed, ~3.5 s) | **pass** |
| **Restart** | Restarted the guest's `rex` (SIGTERM, then the same `rex server run … --restore=false` command); compared `rex … whoami --json` before and after; reran both SSH tests against the new instance | instance id `213ae2a5-…` → `eb9f05aa-…`; host id `f3402d84-…` unchanged; fresh SSH connect verifies the new pin; 2 passed after the restart | **pass** |
| **Identity mismatch** | Compare a pin held before the restart with the restarted server; deterministic proofs of the refusal path | Changed instance identity → a held pin cannot match and the restart is refused, never silently re-trusted (`crates/spaceport-rex-client/src/ssh/tests/mod.rs::reject_a_restart_between_independently_verified_channels`; `crates/spaceport-rex-client/src/tests/watch.rs::refuse_a_changed_source_or_older_view_before_publication`) | **pass** (refusal demonstrated; no silent re-trust) |
| **Wake** | needs a real machine sleep | `not_run` — a guest cannot supply a physical sleep; no clock may be injected for a live leg | **not_run** |
| **Network switch** | needs a second network path leaving one session | `not_run` — lab-rex had one path in this run; no second network to switch to | **not_run** |

## RX evidence this run records

- **RX02 Endpoint negotiation** — each SSH connect read the pin and enforced the
  endpoint, account, uid, gid and api revision (≥ 31) before any traffic; rex
  1.0.1 / api 31 recorded from the running server.
- **RX03 Trust refusal** — a changed instance identity after the server restart
  no longer matches a held pin and is refused (not replaced); unknown or changed
  SSH host keys are refused by the strict OpenSSH options (see
  [the failure harness](rex-failure-harness.md) `host-key-changed`).
- **RX04 Exact targets** — the target is bound to the daemon boot and pane; a
  target issued before a daemon restart names no row
  (`crates/spaceport-gpui/src/control/server/observe/tests.rs::a_target_from_before_a_daemon_restart_names_no_row`);
  the restarted instance is a new identity (above).
- **RX05 Observation handoff** — the observation settles exactly one frame and
  ends at the cut; the next connect is a fresh epoch with no replayed state.
- **RX16 Connection loss** — an interrupted SSH transport ends the epoch; there
  is no automatic reconnect and no replay.

## What changed

- `crates/spaceport-rex-client/tests/ssh.rs`: the new ignored live test above
  and a small `remote(host, command)` helper that runs one command over the
  same strict OpenSSH options (used only to cut the channels from the host
  side). `passive_ssh` is unchanged. No production code changed.
- `docs/spaceport/plan/acceptance.json`: `evidence/rex-live-matrix-lab-rex.md`
  added to the RX02–RX05 and RX16 legs (status stays `not_run`: each scenario
  has legs beyond this matrix).

## Not run / limits

- Wake and network-switch legs (above) stay `not_run`; the remaining `not_run`
  rows of [the failure harness](rex-failure-harness.md) are unchanged.
- The interrupted-SSH proof cuts the two forwarded sockets on the host
  (`socat`). The macOS `probe-rex-ssh.sh` forward/tunnel probe remains the
  separate scenario command for `ssh-tunnel-loss`.
- Evidence values are from the disposable guest; no labels, transcripts or
  tokens are included.
