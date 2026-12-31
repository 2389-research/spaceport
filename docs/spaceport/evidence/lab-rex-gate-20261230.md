# Lab-rex fixture gate — 2026-12-30

**The three gate commands from the lab host page ran on the disposable Ubuntu
guest `lab-rex` and all three passed.** This is the first run of the live #1053
fixture scenario against a real `rex` server, and the first run of
`spaceport-rex-client`'s live fixture tests on Linux. Evidence is recorded per
the template in [the failure harness](rex-failure-harness.md).

## The host

| Field | Value |
| --- | --- |
| Host | `lab-rex` (VM 210 on `pmx-04`), disposable, snapshot `provisioned`, 4 vCPU / 16 GiB |
| Platform | Ubuntu 24.04.5 LTS, `uname -sm` = `Linux x86_64`, kernel `6.8.0-155-generic #155-Ubuntu SMP PREEMPT_DYNAMIC Wed Dec 2 12:32:28 UTC 2026 x86_64` |
| Server | rex 1.0.1, `/bin/rex` root:root 0755, SHA-256 `302dffb09e4e0eb955bbc43119cf75357cc2955008f6137c1d690d15ebd8a32f`, commit `fd6318a2a8b1aeb29f554dc25d55aaaa8febbdb0`, built 2026-12-03T16:21:45Z, api revision 31 (supports 0 to 31) |
| Build | Spaceport `main` `8797c64d912d431d0fe3c9d4775b45e3a7332488`; rustc/cargo 1.100.0 (pinned toolchain), just 1.60.0; profile `debug` |
| Transport | `unix`, a private socket under the fixture root; no tunnel, port or tailnet |
| Environment | `SPACEPORT_REX_TEST_BINARY=/bin/rex`, `SPACEPORT_REX_TEST_TMPDIR=/tmp` (set in `/etc/environment` and `/etc/profile.d/lab-toolchain.sh`) |
| Checkout | cloned from a local `git bundle` of `main` into `/home/clint/spaceport` — nothing else was on the guest |

`rex version` is the version command; `rex --version` exits 2 on Rex 1.0.1, so
the fixture's printed `server=no --version line` is expected output. The client
accepted the binary and reported `platform=linux-x86_64 transport=unix`.

## The three gate commands

```sh
/bin/rex version
cargo test --locked -p spaceport-rex-client --lib control::tests::flood
SPACEPORT_REX_TEST_BINARY=/bin/rex SPACEPORT_REX_TEST_TMPDIR=/tmp \
  cargo test --locked -p spaceport-rex-client --test rex_fixture -- \
  --exact --ignored restarting_the_fixture_reconciles_the_sessions_it_holds --nocapture
```

1. `/bin/rex version` printed `rex 1.0.1`, commit
   `fd6318a2a8b1aeb29f554dc25d55aaaa8febbdb0`, `api: revision 31 (supports 0 to 31)`.
2. `control::tests::flood` — 5 passed, 0 failed, 0 ignored (0.01 s). This is the
   deterministic `flood-quiet-peer` scenario, run on Linux.
3. `restarting_the_fixture_reconciles_the_sessions_it_holds` — 1 passed, 0 failed;
   printed `platform=linux-x86_64 transport=unix server=no --version line` and
   `sessions_after_restart=0`; 0.18 s. This is `fixture-restart-reconcile`.

The wider crate runs also passed on the guest:

- `just test-rex-failures` (`--all-features --lib`) — 169 passed, 0 failed,
  1 ignored (the deterministic suite plus its checker tests).
- All four ignored live tests in `rex_fixture` (`-- --ignored --test-threads=1`):
  `restarting_the_fixture_reconciles_the_sessions_it_holds`,
  `ending_one_workspace_leaves_the_other_running` (#1723),
  `repeating_a_key_after_a_lost_receipt_names_the_first_workspace` (#1724) and
  `one_key_sent_twice_at_once_creates_one_workspace` (#1724) — 4 passed, 0 failed
  (0.40 s). Each started its own isolated `rex` server under a private `/tmp/rx…`
  root; the roots were removed on drop.

## Evidence blocks

| Field | `fixture-restart-reconcile` | `flood-quiet-peer` |
| --- | --- | --- |
| Scenario | `fixture-restart-reconcile` (RX17, RX19, control) | `flood-quiet-peer` (RX20, control) |
| Date | 2026-12-30 | 2026-12-30 |
| Build | `main` 8797c64d91, debug, `-p spaceport-rex-client` limited features | `main` 8797c64d91, debug, `--all-features` |
| Platform | Linux x86_64, Ubuntu 24.04.5, kernel 6.8.0-155-generic | same host |
| Transport | `unix` — the fixture's own 0600 socket under a 0700 root | paired Unix streams, no socket, no server |
| Server | rex 1.0.1, commit fd6318a2, api revision 31 | none |
| Fixture | one private `/tmp/rx…` root (`mktemp` pattern, removed on drop), two server starts (before and after the restart), cwd the root, cleared HOME/XDG/TMPDIR; workload: create one session, observe, restart, create once more | one thread flooding one connection's stream, the other reading a roster |
| Observation | the open observation ended in an error after one published frame; the restarted server was asked not to restore and held no session (`sessions_after_restart=0`); one creation against the restarted server yielded exactly one session and two connections agreed on the roster | the flooded connection refused at its local retention bound; the second connection's read landed inside the flood; the writer's bound failed the test rather than passing as a closed socket |
| Result | pass | pass |
| Redaction | nothing recorded from the fixture except the platform/transport/server line and the `sessions_after_restart` counter; the private root is quoted as a pattern | no capture committed |

## The SSH transport test

With a Rex 1.0.1 server listening on the guest at
`/run/user/1000/rex/server.sock` (started from `/bin/rex` with a private
state root, `--restore=false --no-fs`, uid 1000), the crate's SSH target ran from
the Mac client:

```sh
SPACEPORT_REX_TEST_HOST=clint@10.20.2.60 \
  cargo test --locked -p spaceport-rex-client --test ssh -- --ignored --nocapture
```

`passive_ssh` passed (1 passed, 0 failed, 1.52 s). It opened two real OpenSSH
channels to the guest, read the pin from both and required them to agree, read
one settled roster (instance and host id matched the pin), and closed without
requesting terminal contents or sending input. `socat` was installed on the
guest for this test (apt, not yet in the provisioning playbook). The server was
left running for follow-up SSH legs.

| Field | Value |
| --- | --- |
| Scenario | `tests/ssh.rs::passive_ssh` (SSH transport, read-only) |
| Date | 2026-12-30 |
| Build | `main` 8797c64d91, debug, `-p spaceport-rex-client --test ssh` |
| Platform | client macOS arm64 (indigo); server Linux x86_64, Ubuntu 24.04.5 |
| Transport | `ssh` — `BatchMode=yes`, `StrictHostKeyChecking=yes`, no forwarding, to `clint@10.20.2.60` |
| Server | rex 1.0.1, api revision 31, `unix:///run/user/1000/rex/server.sock` |
| Observation | both channels returned the same pin; one roster settled; guard activated; no terminal data or input |
| Result | pass |

## What this does and does not settle

- It settles the `fixture-restart-reconcile` live scenario on Linux over the
  local Unix socket, the four live fixture tests for #1723/#1724, and the
  read-only SSH transport test against a running Linux Rex.
- The `--restore=true` half, interrupted-SSH and network-switch legs
  (`probe-rex-ssh.sh` is macOS-only), overnight sleep, native window
  measurements and the two-machine/direct-HTTPS legs are still `not_run`; each
  needs a separate run on a fixture or a machine that provides it.
