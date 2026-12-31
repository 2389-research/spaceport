# Rex live matrix on lab-rex — g1611 (#1047 bullet 4)

**The bullet-4 live matrix ran from the Mac client against the disposable
`lab-rex` guest over SSH: an interrupted SSH transport and a network switch both
end the observation with no reconnect or replay, a fresh path on the second
network recovers with coherent state, and a restarted `rex` server changes the
instance identity so a pin held before the restart can no longer match.** The
wake leg remains `not_run` (it needs a real machine sleep).

## Host and fixture

- Client: macOS arm64 (indigo), `spaceport-rex-client` integration tests.
- Server: disposable Ubuntu 24.04 guest `lab-rex` (10.20.2.60), `rex 1.0.1` at
  `/bin/rex` (api revision 31), listening on
  `/run/user/1000/rex/server.sock` with its own state directory and
  `--restore=false`. No personal daemon, config or session.
- Transport: OpenSSH with `BatchMode=yes`, `StrictHostKeyChecking=yes`,
  `UpdateHostKeys=no`, no agent/X11 forwarding, no `ControlMaster`; two
  independent channels per connection (`ssh::connect_pending`).
- Second network path (added 2026-12-31, VM 210 snapshot `second-path`): guest
  `enp6s19` `10.99.40.10/24` on host-only bridge `vmbr1`; the Mac reaches it
  through the pmx-04 DNAT `10.20.2.132:2222` (local SSH alias `lab-rex-alt`,
  host key `[10.20.2.132]:2222`). The primary path (`eth0` `10.20.2.60`) is
  untouched.

## Legs

| Leg | How it ran | Observation | Result |
| --- | --- | --- | --- |
| **Interrupted SSH** | New ignored live test `an_interrupted_ssh_ends_the_observation_without_a_reconnect` in `crates/spaceport-rex-client/tests/ssh.rs`: connect, settle one roster and activate the guard, hold the observation open, cut the SSH channels on the guest (`pkill -x socat`), then wait for the outcome with a bound. Command: `SPACEPORT_REX_TEST_HOST=clint@10.20.2.60 cargo test --locked -p spaceport-rex-client --test ssh -- --ignored --test-threads=1` | At least one settled frame before the cut; the cut ends the observation **with an error** — no reconnect, no replay, no further publication. `passive_ssh` passes beside it (2 passed, ~3.5 s) | **pass** |
| **Restart** | Restarted the guest's `rex` (SIGTERM, then the same `rex server run … --restore=false` command); compared `rex … whoami --json` before and after; reran both SSH tests against the new instance | instance id `213ae2a5-…` → `eb9f05aa-…`; host id `f3402d84-…` unchanged; fresh SSH connect verifies the new pin; 2 passed after the restart | **pass** |
| **Identity mismatch** | Compare a pin held before the restart with the restarted server; deterministic proofs of the refusal path | Changed instance identity → a held pin cannot match and the restart is refused, never silently re-trusted (`crates/spaceport-rex-client/src/ssh/tests/mod.rs::reject_a_restart_between_independently_verified_channels`; `crates/spaceport-rex-client/src/tests/watch.rs::refuse_a_changed_source_or_older_view_before_publication`) | **pass** (refusal demonstrated; no silent re-trust) |
| **Network switch** | New ignored live test `a_network_switch_ends_the_observation_and_a_fresh_path_recovers` in `crates/spaceport-rex-client/tests/ssh.rs`: connect on the primary path and settle one frame, refuse this Mac's SSH packets on the guest's primary interface (`sudo -n iptables -I INPUT 1 -i eth0 -p tcp --dport 22 -s <mac> -j REJECT --reject-with tcp-reset`, installed and removed through the alternate path), confirm the primary path no longer answers, wait for the observation outcome, then connect fresh on the alternate path and settle a new frame. Command: `SPACEPORT_REX_TEST_HOST=clint@10.20.2.60 SPACEPORT_REX_TEST_HOST_ALT=lab-rex-alt cargo test --locked -p spaceport-rex-client --test ssh -- --ignored --test-threads=1` | One settled frame before the switch; the switched path ends the observation **with an error** (no reconnect, no replay); the alternate path answers throughout; a fresh connection reaches the same server (`instance_id`/`host_id` equal) and publishes a settled roster; the switch rule is removed and the primary path answers again. All three SSH tests passed in one run (3 passed, ~15.6 s); `iptables -S INPUT` had no leftover REJECT rule | **pass** |
| **Wake** | needs a real machine sleep | `not_run` — a guest cannot supply a physical sleep; no clock may be injected for a live leg | **not_run** |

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
  is no automatic reconnect and no replay. A network switch (the primary path
  refused while the session is open) ends the epoch the same way, and a fresh
  connection on the second path establishes coherent state for the same server
  with no old commands replayed.

## What changed

- `crates/spaceport-rex-client/tests/ssh.rs`: the two new ignored live tests
  above, a `strict_ssh` command builder shared by `remote(host, command)`,
  `remote_stdout(host, command)` and `reachable(host)` (used only to cut the
  channels or install the switch rule from the host side), and a `SwitchRule`
  guard that removes the rule on drop. `passive_ssh` is unchanged. No production
  code changed.
- `docs/spaceport/plan/acceptance.json`: `evidence/rex-live-matrix-lab-rex.md`
  was already cited by RX02–RX05 and RX16; no status change (each scenario has
  legs beyond this matrix).
- `docs/spaceport/plan/acceptance.json`: `evidence/rex-live-matrix-lab-rex.md`
  added to the RX02–RX05 and RX16 legs (status stays `not_run`: each scenario
  has legs beyond this matrix).

## Not run / limits

- The wake leg (above) stays `not_run`; the remaining `not_run` rows of
  [the failure harness](rex-failure-harness.md) are unchanged.
- The interrupted-SSH proof cuts the two forwarded sockets on the host
  (`socat`). The macOS `probe-rex-ssh.sh` forward/tunnel probe remains the
  separate scenario command for `ssh-tunnel-loss`.
- The network-switch leg uses a machine-local `lab-rex-alt` SSH alias for the
  DNAT path (kept in `~/.ssh/config`, not committed) and `SPACEPORT_REX_TEST_HOST_ALT`
  to name it. The switch rule is scoped to the primary interface and this Mac's
  source address and is removed in the same test via the alternate path, with a
  drop guard as backstop; the rule was confirmed absent after the run.
- Evidence values are from the disposable guest; no labels, transcripts or
  tokens are included.
