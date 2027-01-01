# Rex failure harness — #1053

**Every failure and load scenario #1053 names is listed once, with one command
to run it. Twenty-seven of them are deterministic and run offline in this crate; the
other eleven need a live fixture server, a native window or a physical event, and
are `not_run` below with the reason and the command that would run them.**
The deterministic run itself starts no Rex server, socket, tunnel or window, and
reads no personal daemon or configuration. The two live scenarios with a built
test, `fixture-restart-reconcile` and `fixture-restart-restore`, start an isolated
fixture server from `SPACEPORT_REX_TEST_BINARY` and stay `#[ignore]`d; both
passed on the disposable lab-rex guest on 2026-12-30
([lab-rex gate](lab-rex-gate-20261230.md), [lab-rex restore](lab-rex-restore-20261230.md)).

The machine-readable index is
[`rex-failure-scenarios.json`](rex-failure-scenarios.json); a test in
`spaceport-rex-client` fails when the two disagree. Contract:
[Rex contract](../docs/09-rex-contract.md) · Stream D of
[#1037](https://github.com/2389-research/spaceport/issues/1037) · decoder costs
in the [performance baselines](rex-p1-perf-baselines.md).

## The everyday run

```sh
just test-rex-failures
```

That is one `cargo test --locked -p spaceport-rex-client --all-features --lib` over the crate's
control, attachment, replay, watch and performance topics — the same command each scenario below
quotes, `--all-features` included: they all pass, the 3 live ones stay `#[ignore]`d, and the
test run itself takes about a second. It starts no server, no socket, no window
and reads no clock. It is the check to run after touching the control channel,
the terminal attachment, a replay fault or the watch loop.

Each scenario below also runs alone, with the command it names. The
checker test `tests::scenarios::every_scenario_names_one_documented_command`
runs with the crate's own suite, so CI catches an index entry whose command no
longer matches a test.

## Deterministic scenarios

These run in one process on paired Unix streams or on a committed replay
capture. `control` is the revision 31 WebSocket, `data` is the ticketed terminal
stream, `watch` is the Lua roster stream, and `in-process` measures a decoder
with no transport at all.

- `control-stream-loss` · RX16 · control — a closed control stream ends the
  epoch instead of reconnecting, and the last observation is stale.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::settle::transport_loss_ends_the_epoch -- --exact`
- `control-half-open` · RX16 · control — a stream that stays open and silent
  ends the pending request on its own deadline and publishes nothing.
  `cargo test --locked -p spaceport-rex-client --all-features --lib replay::tests::faults::a_half_open_stream_leaves_the_client_waiting_on_nothing -- --exact`
- `control-late-receipt` · RX16 · control — a receipt one turn late is still
  unread when the epoch ends on the request's own deadline, and nothing is
  published.
  `cargo test --locked -p spaceport-rex-client --all-features --lib replay::tests::faults::a_late_receipt_is_still_unread_when_the_epoch_ends -- --exact`
- `control-truncated-frame` · RX06 · control — a frame cut short ends the
  stream mid-message, so no partial reply reaches a reader.
  `cargo test --locked -p spaceport-rex-client --all-features --lib replay::tests::faults::a_truncated_frame_ends_the_stream_mid_message -- --exact`
- `control-reordered-reply` · RX05 · control — two server frames in the other
  order are refused by request correlation after one handshake.
  `cargo test --locked -p spaceport-rex-client --all-features --lib replay::tests::faults::a_reordered_reply_is_refused_by_request_correlation -- --exact`
- `control-event-gap` · RX05 · RX16 · control — a gap in the connection
  sequence ends the epoch; no event after the gap is applied.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::settle::a_sequence_gap_ends_the_epoch -- --exact`
- `control-keepalive-deadline` · RX16 · control — a ping does not extend a
  pending request, and an unanswered request stays fenced.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::deadline::keepalive_cannot_extend_a_pending_request -- --exact`
- `access-refused` · RX03 · control — a refused request ends observation and the
  client makes no further automatic attempt.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::settle::a_refusal_ends_the_epoch -- --exact`
- `identity-changed` · RX03 · RX17 · watch — a changed account, host, instance,
  endpoint or principal ends the watch before the next roster is published.
  `cargo test --locked -p spaceport-rex-client --all-features --lib tests::watch::refuse_a_changed_source_or_older_view_before_publication -- --exact`
- `fixture-restart` · RX16 · RX17 · control — a connection that ends at a
  restart ends the epoch; no reconnect, replay or duplicate request follows.
  `cargo test --locked -p spaceport-rex-client --all-features --lib replay::tests::faults::a_server_restart_ends_the_epoch_without_a_reconnect -- --exact`
- `write-lost-after-send` · RX12 · control — a write the server accepted and
  lost fences the request, so no second command is transmitted.
  `cargo test --locked -p spaceport-rex-client --all-features --lib replay::tests::faults::a_write_lost_after_it_is_sent_fences_the_request -- --exact`
- `write-lost-before-send` · RX12 · control — a write the transport refused is
  never retried.
  `cargo test --locked -p spaceport-rex-client --all-features --lib replay::tests::faults::a_write_lost_before_it_is_sent_is_never_retried -- --exact`
- `creation-receipt-lost` · RX12 · RX19 · control — creation reports an unknown
  outcome when its receipt is lost, rather than refusing or repeating it.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::session::creation_distinguishes_refusal_and_lost_receipt -- --exact`
- `creation-cancelled-before-send` · RX12 · control — a creation cancelled
  before its write sends no `session.create`.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::mutation::a_cancelled_create_writes_no_session_request -- --exact`
- `creation-refused` · RX12 · control — a refusal is the server's answer, sent
  once, and never retried.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::mutation::a_refused_create_names_the_refusal_and_stops -- --exact`
- `creation-truncated-reply` · RX12 · control — a creation reply cut short is an
  unknown outcome with one create sent.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::mutation::a_truncated_create_reply_is_an_unknown_outcome -- --exact`
- `creation-sent-once-across-reconcile` · RX12 · RX19 · control — a lost
  creation reply plus the roster read that reconciles it put at most one
  `session.create` on the wire.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::mutation::a_lost_reply_and_its_reconcile_write_at_most_one_create -- --exact`
- `data-cut-before-input` · RX16 · data — a lost data channel stops input before
  any control write leaves the client.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::attachment::tests::data_loss_before_an_input_prevents_any_control_write -- --exact`
- `paste-receipt-short` · RX11 · RX12 · data — a paste whose receipt is short or
  missing fails without retrying the same text.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::attachment::tests::shared::short_or_missing_receipts_fail_without_retry -- --exact`
- `replacement-pane` · RX14 · RX18 · data — a block another fixture client took
  refuses input, and no write reaches the block that replaced it.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::attachment::tests::ownership::removed_pane_refuses_input_instead_of_writing_to_its_replacement -- --exact`
- `control-event-flood` · RX20 · control — an unanswered event flood is refused
  at the local bound instead of growing without limit.
  `cargo test --locked -p spaceport-rex-client --all-features --lib tests::control::bounded_handoff_rejects_an_unanswered_event_flood -- --exact`
- `flood-quiet-peer` · RX20 · control — one connection's event flood stops at the
  local queue bound while a second connection's roster read completes on its own
  first reply, with no event of the flood retained.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::flood::a_flooded_connection_cannot_delay_another_connections_read -- --exact`
- `reconnect-loop-bounds` · RX16 · RX20 · control — eight rounds flood a fresh
  connection to its retained-event bound and drop it; a replacement connection
  begins with no retained event, reports no overload and answers its own
  correlated reply. The quiet-peer half of this box is pinned by the runtime's
  session tests, which this checker cannot cite.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::tests::flood::a_reconnected_connection_gets_its_whole_budget_back -- --exact`
- `data-flood-bound` · RX20 · data — a full output batch yields to paint, still
  delivers the next frame, and cannot starve an unsent click.
  `cargo test --locked -p spaceport-rex-client --all-features --lib control::attachment::tests::`
- `seeded-fault-corpus` · RX05 · RX16 · control — seeded faults over every
  committed capture either converge or end without a stray write, and repeat for
  the same seed.
  `cargo test --locked -p spaceport-rex-client --all-features --lib replay::tests::corpus_checks::`
- `decoder-load-budgets` · RX20 · in-process — five decode paths print p50 and
  p95 and fail only against a budget that names microseconds.
  `cargo test --locked --release -p spaceport-rex-client --all-features --lib performance -- --nocapture --test-threads=1`
- `compat-mixed-versions` · RX26 · in-process — unknown fields are tolerated, a
  missing method or unsupported revision is refused by its own name, and two
  builds side by side each decode on their own.
  `cargo test --locked -p spaceport-rex-client --all-features --lib tests::compat::`

`data-flood-bound` runs its whole topic because both cases are the same claim
from two directions: a batch that keeps arriving, and a click queued behind it.

## Scenarios that are `not_run`

Each needs something one offline process cannot supply. The command is the one
that would produce the evidence; the reason says why it did not run here.

- `ssh-tunnel-loss` · RX16 · ssh — closing the forward during a watch leaves
  stale state, and the same server still answers afterwards. Needs an
  authorized Linux fixture and a real OpenSSH forward.
  `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/rex [user@]verified-test-host /run/user/UID/rex/server.sock`
- `ssh-channel-cut` · RX16 · data — ending the data channel while another client
  shares the terminal revokes writes and leaves the shell running. Needs a live
  fixture server with a ticket.
  `bash docs/spaceport/tools/probe-rex-macos.sh /absolute/path/to/rex --terminal`
- `host-key-changed` · RX03 · ssh — an unknown or changed host key, an altered
  identity or a missing listener refuses the route without offering credentials.
  Needs an ED25519 host key and `systemd-socket-activate` on the fixture.
  `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/rex [user@]verified-test-host /run/user/UID/rex/server.sock --trust`
- `fixture-restart-reconcile` · RX17 · RX19 · control — after the fixture
  restarts, the client ends the old observation, targets no stale session, and
  lists only the session it asked the restarted server for. Built as an ignored
  live test over `crates/test-support/rex.rs`. Passed on lab-rex over the local
  Unix socket on 2026-12-30 ([lab-rex gate](lab-rex-gate-20261230.md)); the
  `--restore=true` half is `fixture-restart-restore` below.
  `SPACEPORT_REX_TEST_BINARY=/absolute/path/to/rex cargo test --locked -p spaceport-rex-client --all-features --test rex_fixture -- --exact --ignored restarting_the_fixture_reconciles_the_sessions_it_holds --nocapture`
- `fixture-restart-restore` · RX17 · RX19 · control — a clean stop with
  `--restore=true` saves the session, and the next server on the same root
  restores the one saved session and block under the same IDs while the restart
  changes the instance identity. Built as an ignored live test over
  `crates/test-support/rex.rs`; passed on lab-rex over the local Unix socket on
  2026-12-30 ([lab-rex restore](lab-rex-restore-20261230.md)).
  `SPACEPORT_REX_TEST_BINARY=/absolute/path/to/rex cargo test --locked -p spaceport-rex-client --all-features --test rex_fixture -- --exact --ignored restoring_the_fixture_reuses_the_saved_session_and_block_ids --nocapture`
- `pane-taken-by-second-client` · RX14 · RX18 · data — a block removed or taken
  by the second client stops input, and a replacement block receives nothing.
  Needs a second live client on one fixture session.
  `bash docs/spaceport/tools/probe-rex-macos.sh /absolute/path/to/rex --terminal`
- `observation-under-flood` · RX20 · native — a flood while typing and switching
  keeps queues bounded, and the recorded captures still show the same panes.
  Needs the native window and a live fixture server.
  `bash docs/spaceport/tools/probe-rex-macos.sh /absolute/path/to/rex --app`
- `native-paint-latency` · RX09 · RX20 · native — key-to-paint and first-paint
  latency measured in the running client, with calls, memory and worker counts
  recorded. No native Rex latency fixture exists; the desktop probe captures
  screens and the decoder half is measured offline.
  `bash docs/spaceport/tools/probe-rex-macos.sh /absolute/path/to/rex --interactive`
- `network-switch` · RX16 · ssh — switching networks mid-watch leaves stale state
  and stops instead of retrying silently. Built as an ignored live test over two
  network paths; passed on `lab-rex` on 2026-12-31
  ([live matrix](rex-live-matrix-lab-rex.md), PR #1932).
  `SPACEPORT_REX_TEST_HOST=clint@10.20.2.60 SPACEPORT_REX_TEST_HOST_ALT=lab-rex-alt cargo test --locked -p spaceport-rex-client --test ssh -- --ignored --test-threads=1 a_network_switch_ends_the_observation_and_a_fresh_path_recovers`
- `flood-quiet-peer-live` · RX20 · data — a quiet peer's key-to-paint, roster lag
  and queue depth stay usable while one connection floods the server with a
  large output program, and its queues never pass the device budgets. Built as
  an ignored live test over `crates/test-support/rex.rs`; passed on `lab-rex`
  over the local Unix socket on 2026-12-31
  ([device budgets](rex-p0-device-budgets.md), Flood-vs-quiet live run).
  `SPACEPORT_REX_TEST_BINARY=/absolute/path/to/rex SPACEPORT_REX_TEST_TMPDIR=/tmp cargo test --locked -p spaceport-rex-client --test flood_peer -- --ignored --nocapture quiet_peer_holds_up_while_one_connection_floods`
- `overnight-sleep` · RX16 · RX20 · watch — after a sleep, the next observation
  is fresh or explicitly stale, and no queued command replays. Requires an
  actual overnight sleep of the machine.
  `bash docs/spaceport/tools/probe-rex-macos.sh /absolute/path/to/rex --app`
- `direct-https-interactive` · RX02 · RX08 · RX09 · RX10 · RX12 · RX14 · RX15 ·
  native — one direct Tailscale origin verifies on both channels and then
  carries Add Device, the saved device, the roster, first paint and a reconnect
  in a private sandbox, with the transport, server version, api revision and
  negotiated abilities recorded. Needs one verified `*.ts.net` Rex endpoint and
  the native window; the first real run is slice 3. Paste, large output, shared
  input and create have no vehicle against a direct endpoint yet, so the probe
  names them and exits 9.
  `bash docs/spaceport/tools/probe-rex-direct.sh /absolute/path/to/spaceport https://<node>.<tailnet>.ts.net`

An offline result never stands in for one of these. D81 records each Rex
platform leg separately, so a replay that passes here says nothing about a
`rex.macos` or `rex.linux` leg.

## Isolation contract

Every live scenario above runs either the probes in `docs/spaceport/tools/` or the
Rust fixture in `crates/test-support/rex.rs`
([fixture scenarios](../tools/rex-fixture.md)). Both hold one shape:

- A private root, holding the socket, the state directory, the logs and the
  identity file: `mktemp -d` under `/private/tmp` with `umask 077` for a probe, a
  `0700` directory under the platform temporary directory for the Rust fixture. It
  is printed so the operator can inspect it, and never committed.
- A private `HOME`, `CFFIXED_USER_HOME`, `TMPDIR` and `XDG_*` tree inside that
  root, so no user configuration, credential or shell profile is read.
- An explicit socket path and `--autostart=false`. Nothing connects to a default
  or discovered socket, and socket activation is refused.
- `env -i` with a fixed `PATH`, and on macOS `sandbox-exec` denying network
  except the fixture socket and denying writes outside the root. The Rust fixture
  clears the environment the same way and restricts its socket to its owner, which
  the client requires.
- The direct probe opens no socket at all and runs no `sandbox-exec`: its
  transport is one verified Tailscale origin, which is its network egress, so
  its private root holds the state, the logs and the qualification record, and
  the signed-in tailnet user decides whether the endpoint answers. It starts no
  Rex server and reads no address from a user's catalog.
- SSH with `BatchMode=yes`, `StrictHostKeyChecking=yes` against a private
  `UserKnownHostsFile`, no agent or X11 forwarding, `ControlMaster=no`, no
  configured forwards and no remote command.
- Only the exact children a run started are killed and waited for. A probe stops
  its fixture server with `SIGTERM` and requires that it leave no socket behind;
  the Rust fixture kills the child it started and unlinks the socket path it owns,
  inside its own private root.
- Herdr 1 and Herdr Core are never started by these scenarios. The one command
  that touches both runtimes is `probe-rex-macos.sh --mixed`, and Herdr
  regressions stay in the Herdr suites.

## Evidence template

Record one block per scenario run, against
[#546](https://github.com/2389-research/spaceport/issues/546). Every field is
either observed or `not_run` with a reason; nothing is inferred from a similar
run.

| Field | What it holds |
| --- | --- |
| Scenario | The index id, for example `ssh-tunnel-loss` |
| Date | Local date and the session length if it spanned time |
| Build | Commit, `profile` (debug or release) and the cargo features |
| Platform | `uname -sm`, architecture, kernel build; for a phone, the OS version |
| Transport | `unix`, `ssh` or `tailscale`, with the socket shape, never the socket path of a personal daemon |
| Server | Rex version and API revision from `whoami`; instance id redacted |
| Fixture | The private root's `mktemp` pattern, the number of processes started, and the workload: what was typed, printed, pasted or created |
| Observation | The bounded result: which channel was cut, how long until input gated closed, what the client showed, and which counters moved |
| Result | `pass`, `fail` or `not_run`, with the first divergence for a failure |
| Redaction | What was rewritten and by which tool |

A failure names its own reproduction: the scenario id, the command, and for a
replay the fault, checkpoint and seed the report printed. A live failure keeps
its receipt in the private root and is reduced to a committed replay capture
before it becomes a regression.

## Redaction

- A recorded control exchange is sanitized with the test-only `replay::sanitize`
  helper before it is committed, and `Fixture::summary` shows what a reader would
  get; both are reachable only from `spaceport-rex-client` unit tests. A capture
  carrying a credential field, a token prefix or key material is refused
  outright.
- Account, host id, instance id, user, uid, gid and home directory are rewritten;
  a probe's private directory is quoted as its `mktemp` pattern, not its path.
- Terminal output, session labels and block labels come from disposable
  fixtures. Never paste output from a real session into an issue.

## What needs a physical event or another device

| Check | Why it cannot run here |
| --- | --- |
| Overnight sleep | Needs a real machine sleep, not a simulated clock |
| Network switch | Needs a second network path leaving one SSH forward |
| Second device | No Rex mobile client exists yet; RX21 and RX22 stay `not_run` until one does |
| Second host | Needs two authorized fixtures on one disposable session (`SPACEPORT_REX_TEST_HOST_TWO`) |
| Long soak and fleet sizes | Optional in [#1054](https://github.com/2389-research/spaceport/issues/1054); no fleet size or duration gates delivery |

## Herdr separation

Herdr 1, Herdr Core and Rex share the desktop client but not these checks. No
deterministic scenario above starts a daemon of any kind, and `probe-rex-macos.sh`
runs isolated Rex fixtures only. A Herdr regression belongs in the Herdr live
suites and the `--mixed` probe, where both servers are private fixtures, and it
must not be recorded as Rex evidence.

## Adding or changing a scenario

1. Add the scenario to [`rex-failure-scenarios.json`](rex-failure-scenarios.json)
   with one `command`, the `rx` ids it serves and the `expect` text.
2. Add its bullet here with the same id and the same command verbatim.
3. Give a deterministic scenario at least one `proofs` entry naming a test the
   crate declares and that is not `#[ignore]`d; a scenario without one is
   `live`, `native` or `physical` and carries a `reason` instead.
4. Run `just test-rex-failures`. The checker test fails if a proof is missing, if
   a command names no proof, if an id or command is absent from this note, or if
   a `not_run` scenario lost its reason.

## Verification

- `just test-rex-failures` passed 146 tests with 3 ignored live ones in 1.2 s of
test time, with no server or socket.
- `cargo test --locked -p spaceport-rex-client` passed 233 tests with 6 ignored
  in the library and 11 tests with 1 ignored in its `rex_fixture` target (its
  `ssh` target stays ignored); `--all-features --lib` passed the same 233 with 6
  ignored. The ignored ones are the live fixture tests these scenarios record as
  `not_run`.
- `cargo clippy --locked -p spaceport-rex-client --all-targets --all-features -- -D warnings`
  and the same command without `--all-features` passed, and so did
  `cargo fmt --all -- --check`.
- `just check-file-size`, `just check-sorted`, `just check-conventions`,
  `just check-i18n`, `just check-just-operations` and `just check-spec` passed.
- The checker was proven in the failing direction once by hand: renaming a proof
  to a test the crate does not declare fails with `cites …, which this crate
  does not declare`, and `the_checker_rejects_a_command_that_selects_nothing_it_names`
  covers the filter and ignored-test rules without touching the index.
- On 2026-12-30, on the disposable Ubuntu 24.04 guest `lab-rex` (rex 1.0.1 at
  `/bin/rex`, Linux x86_64): `just test-rex-failures` passed 169 tests with 1
  ignored; the `control::tests::flood` topics passed 5 tests; and all four
  ignored live tests in `rex_fixture` passed, with
  `sessions_after_restart=0` in the restart scenario
  ([lab-rex gate](lab-rex-gate-20261230.md)). The new
  `restoring_the_fixture_reuses_the_saved_session_and_block_ids` live test then
  passed there too (`sessions_after_restore=1`, `blocks_after_restore=1`), and
  the full ignored `rex_fixture` target passed 5 tests
  ([lab-rex restore](lab-rex-restore-20261230.md)).

The live and native rows above are the honest gap: this slice built the index,
the commands, the isolation contract and the offline proofs, and it recorded the
half that needs a server or a window as `not_run` rather than inferring it. A
later slice added the private server fixture in `crates/test-support/rex.rs` and
the two scenarios built on it
([fixture scenarios](../tools/rex-fixture.md)); it ran no server either, so
`fixture-restart-reconcile` stayed `not_run` with a built, ignored test behind it.
On 2026-12-30 the disposable Ubuntu guest `lab-rex` ran that test against a real
`rex` 1.0.1 and it passed, together with the three other ignored live fixture
tests (#1723, #1724); see [the lab-rex gate](lab-rex-gate-20261230.md). The
`--restore=true` half is now built as `fixture-restart-restore` and passed on the
same guest ([lab-rex restore](lab-rex-restore-20261230.md)).

The direct-transport slice added `direct-https-interactive` and
[`probe-rex-direct.sh`](../tools/probe-rex-direct.sh). It ran that probe's
`--gate` only, which dials nothing: the refusals for a non-tailnet origin, a
relative binary and a bad flag each returned their own code, and the sandbox
started from a private root with no saved device. No Tailscale endpoint was
dialed for this slice, so the scenario stays `not_run` with the command above
behind it, and the paste, large-output, shared-input and create steps have no
direct-endpoint vehicle yet.
