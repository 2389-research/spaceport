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
  `initial snapshot ready` and everything after it carry it.
- One request dispatch: `request sent`, `command rejected` and the request
  timeout take the request id for the duration of that dispatch only.
- Per-connection event reader (the app's `herdr-client-io` counterpart): enters
  the same attempt's terms, so a retired connection's `Connection bridge
  disconnected` and `event reader drained` name that attempt, not the one the
  window has since selected.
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
- A user action that issues several requests has several operations, one per
  request; nothing groups them.
- With more than one app window open, the published selection is whichever
  window polled last. Each connection's own threads still name their own
  attempt.
- Records from threads with neither their own terms nor a published selection
  (for example a background executor while no connection is selected) carry no
  correlation.
- A41's remaining halves — unsupported, denied, stale and unknown outcomes, and
  the seeded-secret export — are unchanged and still unqualified.

## Checks run

At `origin/main` `56381a33`:

- `cargo test --locked -p spaceport-client --lib` — 700 passed, including
  `correlation::tests` (scope restore, precedence, epoch, serde shape, and a
  started connection's handle naming its own attempt).
- `cargo test --locked -p spaceport-diagnostics --lib` — 38 passed, including
  `tests::correlation` (stamped terms, omitted when empty, bounded terms,
  pre-correlation lines still parse).
- `cargo test --locked -p spaceport-gpui --bin spaceport -- connection:: endpoint:: control::client::local:: log_window:: log_targets::`
  — 332 passed, including `endpoint::tests::correlation`.
- `cargo test --locked -p spaceport-gpui --test cli` — 27 passed.
- `cargo clippy --locked -p spaceport-client -p spaceport-diagnostics --all-targets -- -D warnings`
  and `cargo clippy --locked -p spaceport-gpui --bin spaceport --tests -- -D warnings`
  — clean. `cargo fmt --all --check`, `scripts/check-file-size.sh`,
  `scripts/check-sorted.py`, `scripts/check-conventions.py`,
  `scripts/check-i18n.py` and `scripts/check-spec.sh` — passed.
