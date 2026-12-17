# SP-021 log correlation: connection and operation on every record

Status: implemented, unit-tested, and not a qualification of A41. A41's legs stay
`not_run`; this record covers one input the scenario names — correlation across
reconnects — and says what remains outside it.

The #591 A38/A41 audit found that a log record carried its level, target,
message, fields and span names, but nothing that said *which connection attempt*
it came from or *which client action* it belonged to. After a reconnect, two
attempts at the same daemon were separated only by reading consecutive lines.
SP-021 asks for correlation of client actions with exact targets, the connection
epoch and available backend observations.

## Settled semantics

The design question this issue raised — what an operation is, and whether an
epoch is per connection or per daemon boot — was answered for #1020: an
operation is **one command dispatch**, an epoch is **one connection**, and the
protocol's `boot_id` stays on the record as the daemon-side join. The code
follows that and says so where it is set:

- **Epoch = one connection.** Taken in `spawn_connection`, once per attempt a
  worker starts. Two connections to the same daemon — before and after a
  reconnect — never share one. It is not per daemon boot and not per selected
  endpoint. The same daemon reached again keeps its boot id and takes a new
  epoch; a restarted daemon brings a new boot.
- **Operation = one command dispatch.** The id is the wire's own request id
  (`gpui-<n>`), minted at the single in-flight request point
  (`ClientHandle::request`) and entered at each end of that dispatch,
  separately: when the command goes out (`request sent`, `command rejected`),
  when its answer resolves (`API request completed`, `slow API request
  completed`, `API request failed`, and a pipelined activation the daemon
  refused unprocessed: `surface activation resent after focus`), and when its
  deadline fires (the request timeout). The send-side scope is never held
  across the wait, so input written meanwhile is not stamped with it; the
  response side enters the id again. A user action that issues several
  commands names several operations, one each, and nothing groups them; no
  record captured outside a dispatch names one.
- **Boot = the daemon's own id**, unchanged from the handshake snapshot: the
  join to the daemon's side of the story, not part of the client's epoch.

## Fields

A record now carries an optional `correlation` object. It is omitted from the
file and from the text line when it names neither term, so a record captured
before any connection exists reads exactly as it did before.

| JSON field | Text form | Meaning |
| --- | --- | --- |
| `correlation.connection.endpoint` | `correlation.endpoint=local` | The endpoint the attempt belongs to, as the window names it (`local`, `ssh:<id>`, `wsl:<distro>`). Absent for a record the socket worker captures, because the worker starts an attempt before any window has named it. |
| `correlation.connection.epoch` | `correlation.epoch=4` | The connection epoch: one number for every attempt this process starts, from a process-wide counter taken before the socket worker spawns. Two attempts never share one, so a record belongs to exactly one attempt without comparing timestamps. It is a client-side number; a process restart starts again at one. |
| `correlation.connection.boot` | `correlation.boot=1f2c…` | The daemon's own boot id, from the handshake snapshot. This is the backend observation: the same epoch with a new boot is the same client attempt reconnecting to a restarted daemon, and the same boot with a new epoch is the same daemon reached again. Absent until the attempt's handshake names one. |
| `correlation.operation` | `correlation.operation=gpui-7` | The API request id of the command being handled (`gpui-<n>`, the id the wire carries), captured during that one dispatch. It is the correlation id the daemon's response carries, so a record can be joined to the request and response it belongs to. Absent between client actions. |

The epoch is minted by `spaceport_client::correlation` in `spawn_connection` and
stored on `ClientHandle`, so `ClientHandle::epoch()` names the attempt a handle
belongs to. The app's own per-endpoint connection generation
(`Endpoint::generation`) is a separate, earlier number for the same attempts; it
invents no log field and stays the fence term it was.

## Where each term is set

- Socket worker thread (`herdr-client-io`): enters its attempt's terms for the
  whole connection (`spawn_connection`), so `connection starting`,
  `endpoint handshake accepted`, `request sent`, `command rejected` and
  `connection ended with transport or protocol failure` all name the attempt.
- First snapshot of that connection: names the daemon boot (`session`), so
  `initial snapshot ready` and everything after it *on the worker thread* carry
  it. The app's reader thread keeps the boot it entered at spawn (none): it
  reads the snapshot but does not name it.
- One dispatch, at both ends: `request sent` and `command rejected` name the
  request while the command goes out, and the response's own records
  (`barrier`) name it again when the answer resolves; the request timeout names
  the pending whose deadline fires, which may be the pipelined activation the
  barrier holds rather than the focus request in the slot.
- Per-connection event reader (`herdr-gui-events`): enters the same attempt's
  terms, so a retired connection's `Connection bridge disconnected` and `event
  reader drained` name that attempt, not the one the window has since selected.
- Every window poll publishes the connection it has selected, for records
  captured by threads that know no connection of their own. A thread's own terms
  win over the published selection.

## Bounds and redaction

`endpoint` and `boot` are bounded to 128 bytes each and `operation` to 64,
counted in the same `Bounded` copy every field goes through: control characters
become spaces, a term that does not fit is cut, and the record is marked
`truncated`. Nothing here reads a transcript, a prompt, or a file path beyond
what a record already named.

## What this does not prove

- No wire, bincode or protocol change: every field is client-local.
- Input frames — keystrokes, paste, images — are not API commands: they carry no
  id on the wire and emit no record of their own, so no operation is attached to
  them. A client-local id would name nothing the daemon, or a later record,
  could join to; attaching one is not reachable without a wire change.
- An attempt refused before its worker starts (invalid geometry, an SSH or WSL
  target rejected during validation) names no epoch, because no connection was
  made. A target refused later, inside `open()` on the already-started worker,
  does name its epoch: that attempt began.
- With more than one app window open, the published selection is whichever
  window polled last. Each connection's own threads still name their own
  attempt.
- Records from threads with neither their own terms nor a published selection
  (for example a background executor while no connection is selected) carry no
  correlation.
- No end-to-end test asserts that a real worker run stamps its records: the
  socket-worker and reader wiring (`spawn_connection`'s scope, `set_boot` on the
  first snapshot, the reader's spawn scope) is covered by unit tests of the
  scopes and of the response side, not by capturing a live `run_connection`.
- A41's remaining halves — unsupported, denied, stale and unknown outcomes, and
  the seeded-secret export — are unchanged and still unqualified.

## Checks run

At `origin/main` `56381a33`:

- `cargo test --locked -p spaceport-client --lib` — 703 passed, including
  `correlation::tests` (scope restore, precedence, serde shape, and two
  connections to one target taking different epochs),
  `session::barrier::tests` (a resolved response names the request it answers,
  and a mismatched one names nothing), and `tests::session_deadline` (the
  deadline names the pending due first, focus or barrier-held activation).
- `cargo test --locked -p spaceport-diagnostics --lib` — 38 passed, including
  `tests::correlation` (stamped terms, omitted when empty, bounded terms,
  pre-correlation lines still parse).
- `cargo test --locked -p spaceport-gpui --bin spaceport -- connection:: endpoint:: group_terminals::`
  — 303 passed, including `endpoint::tests::correlation`.
- `cargo test --locked -p spaceport-gpui --test cli` — 27 passed.
- `cargo clippy --locked -p spaceport-client -p spaceport-diagnostics --all-targets -- -D warnings`
  and `cargo clippy --locked -p spaceport-gpui --bin spaceport --tests -- -D warnings`
  — clean. `cargo fmt --all --check`, `scripts/check-file-size.sh`,
  `scripts/check-sorted.py`, `scripts/check-conventions.py`,
  `scripts/check-i18n.py` and `scripts/check-spec.sh` — passed.
