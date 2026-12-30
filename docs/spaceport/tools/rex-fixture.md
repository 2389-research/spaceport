# Rex fixture scenarios — #1053

**One isolated `rex` server per test, and one documented command per scenario.**
`crates/test-support/rex.rs` is the foundation; `crates/spaceport-rex-client/tests/rex_fixture.rs`
and the crate's `control::tests::flood` topic are the first two scenarios built on
it. Nothing here starts a Herdr daemon, reads a personal configuration, or names a
socket outside its own private root. Contract:
[Rex contract](../docs/09-rex-contract.md) · index of every scenario:
[failure harness](../evidence/rex-failure-harness.md).

## What a fixture is

- A private root under the platform temporary directory (or
  `SPACEPORT_REX_TEST_TMPDIR`), created `0700`, holding `init.lua`, `state/`,
  `home/`, `tmp/`, the XDG tree, `server.log` and one `server.sock`. It is removed
  when the fixture drops. The root is canonicalized first, because the client
  compares the endpoint the server reports with the path it was handed, and a
  symlinked parent (`/var` on macOS) would never match.
- One real `rex` server, named by `SPACEPORT_REX_TEST_BINARY` exactly as the
  Herdr harness names `HERDR_TEST_BINARY`: an absolute executable, or the test
  panics before starting anything.
  `rex server run --listen <socket> --state-dir <root>/state --restore=false --no-fs --config <root>/init.lua`
  under a cleared environment (`HOME`, `CFFIXED_USER_HOME`, `TMPDIR`, `XDG_*`,
  `REX_AUTOSTART=0`, `REX_CONFIG`, a fixed `PATH`), as the probes run it.
- The socket it owns is restricted to its owner after it appears, because the
  client refuses a socket another principal can reach.
- Only the exact child the fixture started is killed and waited for, and the
  socket path it owns is unlinked. A fixture started with `--restore=false` keeps
  no state across a restart, which is what makes the restart scenario repeatable.
- A test never waits on a clock. A watch of the server posts readiness and the
  server's exit on one channel, and the starting test blocks on that channel; a
  stop blocks on the same channel for the exit. Both deadlines (`STARTUP`,
  `STOP`) only bound a stuck run, and a `--version` probe that stalls is bounded
  and killed the same way. The watch's own retry of the cheap socket `stat` runs
  on its thread, because a socket's appearance is not a signal `std` blocks on.
- The fixture prints `platform=… transport=unix server=…` (the binary's own
  `--version` line when it prints one) and its private root, for the evidence
  block. The root is quoted as a pattern, never committed.

## `fixture-restart-reconcile` — live

```sh
SPACEPORT_REX_TEST_BINARY=/absolute/path/to/rex \
  cargo test --locked -p spaceport-rex-client --test rex_fixture -- \
  --exact --ignored restarting_the_fixture_reconciles_the_sessions_it_holds --nocapture
```

Starts one fixture, observes an empty roster, creates one session over a fresh
client-verified connection and observes it listed once with its one block. It
then holds a third observation open, stops the server under it, and asserts:

- the open observation ends in an error after exactly one published frame — the
  epoch ends at the restart instead of reconnecting, replaying or duplicating;
- the restarted server, asked not to restore, holds no session, so a fresh
  observation publishes nothing the client kept before the restart;
- one creation against the restarted server yields exactly one new session, and
  two separate connections agree on that roster, so convergence is checked
  against the server and not against the client's own memory.

`--restore=true` (the same state directory, sessions resurrected after the
restart) is a separate scenario below, `fixture-restart-restore`. This scenario
covers the no-replay and no-duplicate half of the acceptance box and reports
`sessions_after_restart=` so the evidence records what the server held.

## `fixture-restart-restore` — live

```sh
SPACEPORT_REX_TEST_BINARY=/absolute/path/to/rex \
  cargo test --locked -p spaceport-rex-client --test rex_fixture -- \
  --exact --ignored restoring_the_fixture_reuses_the_saved_session_and_block_ids --nocapture
```

Starts one fixture with `--restore=true` (`RexFixture::start_restoring`), creates
one session, stops the server cleanly, and starts a new server on the same
private root with `--restore=true`. The real `rex` 1.0.1 saves its sessions on a
clean stop and starts their blocks again on the next start; the test asserts:

- the restored server verifies a new instance identity, so no request crosses
  the restart unchanged;
- it holds the one saved session and its one block under the same session and
  block IDs (not a new session, not a duplicate);
- one more creation beside the restored session yields exactly one new session,
  and two separate connections agree on the roster.

It reports `sessions_after_restore=` and `blocks_after_restore=` for the
evidence block. A server started with `--restore=false` neither loads nor saves
a snapshot — `fixture-restart-reconcile` above relies on that.

## `flood-quiet-peer` — deterministic

```sh
cargo test --locked -p spaceport-rex-client --lib control::tests::flood
```

Two independent control connections over paired Unix streams, no server and no
clock. One thread keeps one connection's stream full of event frames — it waits
for room on the socket, not a timeout — while the main thread issues a roster
read on the other connection. That read is provably in flight during the flood:
the writer holds mid-stream until the read has landed, so the flood cannot have
ended first, and its server end answers only after the flood has passed its
first frames. A write that outlives its bound for room fails the test rather
than passing as a socket that closed. It asserts the flooded connection refuses
at the local queue bound (`RETENTION` event bodies, refused on the next) having
accepted its events in order up to that bound, that the quiet read completes on
its own first correlated reply with no event retained and no sequence consumed,
and that the server wrote past the bound, so the bound — not the end of the
script — stopped the reader.

The topic's other two tests hold the budgets it measures to named constants
instead of observations. Each bound carries a doc comment saying what it
protects and what a violation looks like: `RETENTION` (256) event bodies one
reply may retain before the queue refuses the next with `Backlog`; `CROSSING`
(1024) event frames one reply may pass over while storing no body at all;
`RETAINED_BYTES` (1 MiB, shared with `MAX_ROSTER_BYTES`) of retained bodies per
reply; and `MIN_MESSAGE_BYTES` (64 KiB) below which a server's advertised message
limit is refused at the handshake rather than read short. A quiet peer's read is
asserted to land with one whole retention budget of flood behind it
(`a_quiet_read_lands_inside_the_flooded_connections_retention_budget`, counted in
events, never in time), and the flooded connection's `overload()` report — the
bound it refused at and the newest seq it accepted — is asserted against a
connection that merely holds events
(`an_overload_report_tells_a_stalled_stream_from_an_idle_one`), so a UI can paint
a stalled stream and never confuse it with a quiet one.

Input on the second connection, and paint under the same flood, are not in this
scenario: they belong to the terminal attachment, and the existing
`data-flood-bound` (`control::attachment::tests::`) covers a full output batch
against an unsent click.

## The fixture foundation — deterministic

```sh
cargo test --locked -p spaceport-rex-client --test rex_fixture
```

Eleven tests over the fixture itself, none of which starts a server: the binary
rule (missing, relative, directory, accepted), the private root and its removal
on drop, the version-line parse, the scenario metadata, the readiness and exit
notices a watch posts for a server that serves and one that exits first, and the
bounded `--version` probe for a binary that prints a line and one that fails.

## Documented, not built in this slice

These need a physical event, a second device or a second host. The command is the
shape that would produce the evidence; none runs here.

- Cut one channel while another is shared: `bash docs/spaceport/tools/probe-rex-macos.sh /absolute/path/to/rex --terminal`
  (`ssh-channel-cut`, `pane-taken-by-second-client`).
- Cut an SSH forward or change its host key: `bash docs/spaceport/tools/probe-rex-ssh.sh /absolute/path/to/rex [user@]verified-test-host /run/user/UID/rex/server.sock`
  (`ssh-tunnel-loss`, `host-key-changed`).
- Switch networks mid-watch, or sleep the machine overnight: no fixture can supply
  either event; `network-switch` and `overnight-sleep` stay `not_run`.
- Paint and worker counts under a flood: `bash docs/spaceport/tools/probe-rex-macos.sh /absolute/path/to/rex --app`
  (`observation-under-flood`, `native-paint-latency`).

## Next slice

- Repeated restarts of one fixture with a reconnect between them, recording the
  client's own bounds — handoff depth, pending request, retry wait, tasks — after
  each cycle. This is the live half of "disconnect and reconnect the noisy peer
  repeatedly"; the offline half is pinned by
  `spaceport-rex-runtime`'s `session::tests` and `spaceport-rex-client`'s
  `control::tests::flood`. It needs
  a real binary, which no run here had.
- A `--restore=true` restart variant, once a real binary confirms the state file.
- A second client on one fixture session, to prove a removal revokes input against
  a live server instead of a scripted one.
- The fixture as the parent of the SSH probe's local target, so one command covers
  both transports with the same isolation contract.

## `fixture-end-workspace` — live

```sh
SPACEPORT_REX_TEST_BINARY=/absolute/path/to/rex \
  cargo test --locked -p spaceport-rex-client --test rex_fixture -- \
  --exact --ignored ending_one_workspace_leaves_the_other_running --nocapture
```

Creates two sessions on one fixture and ends the first through
`control::end_session`. The reply must confirm the end, and a fresh roster must
list only the second session with its one block. This covers the attach that Rex
requires before `session.destroy` in `control/layout.rs`.

## `fixture-create-key` — live

```sh
SPACEPORT_REX_TEST_BINARY=/absolute/path/to/rex \
  cargo test --locked -p spaceport-rex-client --test rex_fixture -- --ignored key --nocapture
```

Cuts the connection when the receipt for a creation arrives, creates a second
workspace from another client, then repeats the first key. The repeat must name
the first workspace and create nothing. A second test sends one key from four
connections at once and expects one workspace. This covers the key in
`control/session.rs`.
