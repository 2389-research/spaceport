# Shared Rex runtime interfaces (RX01–RX06)

Implements SP-028, SP-004, SP-018 and SP-020 for the shared Rex runtime. Part of
[#1037](https://github.com/2389-research/spaceport/issues/1037) stream A, with
[#1045](https://github.com/2389-research/spaceport/issues/1045) as the contract issue and
[#1046](https://github.com/2389-research/spaceport/issues/1046) as the move that acts on it.

This document owns how the desktop, the CLI and later mobile clients consume one Rex runtime:
who owns which responsibility, what an identity and a connection generation are, how capabilities
and errors are spelled, where a snapshot ends and an event applies, cancellation, queues, memory
budgets, shutdown and operation receipts. The wire behavior stays in the
[Rex contract](09-rex-contract.md); the captured findings stay in
[the R0 note](../evidence/rex-r0.md). Where this document and the code disagree, the code is the
bug to file and this document is the claim to re-derive.

## 1. Pinned inputs

| Input | Pin | Where |
| --- | --- | --- |
| Control protocol | `rex.control.v1` | `crates/spaceport-rex-client/src/control/mod.rs` |
| Terminal data protocol | `rex.data.terminal.v1` | `crates/spaceport-rex-client/src/control/attachment.rs` |
| API revision | `31`, agreed in the handshake | `API_REVISION` in `crates/spaceport-rex-client/src/lib.rs`; `Control::open_reading` |
| Server version | any text of 1 to 128 bytes with no control characters; `1.0.1` and `1.1.0-preview.4` are checked | `TESTED_SERVER_VERSIONS` in `crates/spaceport-control-protocol/src/protocol/rex.rs` |
| Terminal snapshot | Ghostty snapshot v1, primary screen | `crates/spaceport-rex-client/src/surface/snapshot.rs` |
| Recorded capture | `replay::fixture::FORMAT` = 1 (test-only harness) | `crates/spaceport-rex-client/src/replay/fixture.rs` |
| Doctor report | `DOCTOR_SCHEMA` = 4 | `crates/spaceport-control-protocol/src/protocol/rex.rs` |
| Fleet report | `rex.fleet.v2` | `crates/spaceport-gpui/src/rex/fleet.rs` |
| Watch change line | `rex.change.v3` | `crates/spaceport-gpui/src/control/client/rex/watch.rs` |

Negotiation is per device, not per app run: one window can observe a device on this build, one
upgraded first and one still behind, and each answers for itself. A device that does not serve
revision 31, or lacks a method, is `incompatible_api` for that device alone. A newer server
may advertise a higher maximum. If the handshake agrees on 31, a build change alone allows automatic recovery.
Verify the saved identity again and require a fresh selection on a different instance. See [the version matrix](../evidence/rex-version-matrix.md#newer-servers--1715).

## 2. One owner per responsibility

| Concern | Owner | Where | It may never |
| --- | --- | --- | --- |
| Endpoint choice and transport | `spaceport-rex-client` | `device/mod.rs` (`Target::parse`), `local.rs`, `ssh/`, `device/channel.rs` | fall back to another transport, open an implicit listener, or hold UI state |
| Identity verification | `control::Pin`, compared by the saved record | `control/projection.rs`, `crates/spaceport-gpui/src/rex/hosts.rs` (`Host::verify`, `hosts::readdress`) | accept a pin that differs from the saved one; replace a saved record with one that answers as another server |
| Roster decode and layout projection | `spaceport-rex-client::control` | `lib.rs` (`Roster::decode`), `control/projection.rs` | publish a mixed or partial read |
| Terminal decode | `spaceport-rex-client::surface` | `surface/`, macOS and Linux only | answer a terminal query on an observing stream |
| Connection record | the runtime: `session::Session`, one per device, held by `registry::Registry<V: HasSession>` | `crates/spaceport-rex-runtime/src/session.rs`, `registry.rs`; the window's `rex::Monitor` is its view | depend on GPUI, hold a window or spawn a task |
| Terminal attachment | the runtime: `terminal::Attachment`, one per requested pane, reached through `spaceport-backend::Backend` | `crates/spaceport-rex-runtime/src/terminal.rs`; the window's `rex::input::Device` is its `Backend` | open a stream under a generation the device has left, or hold a window |
| Executor that waits a backoff and opens the device again | `rex/recovery.rs` today, the runtime's after #1047 | `crates/spaceport-gpui/src/rex/recovery.rs` | decide the curve itself: it reads the schedule the connection record holds |
| Fleet budgets | `spaceport-rex-runtime::budget` | `crates/spaceport-rex-runtime/src/budget.rs`; `crates/spaceport-gpui/src/rex/budget.rs` re-exports | hold a connection record, or render anything |
| Session and agent state | the runtime projects it; `rex/spaces.rs`, `rex/fleet.rs` and `rex/attention.rs` shape it for the window, keeping app, owner and progress beside it and unknown record fields bounded | `crates/spaceport-rex-client/src/control/projection.rs`, `lib.rs` (`Record`) | infer state from screen text, a process owner or unknown fields |
| Operation tracking | the runtime: `operation::Ledger`, one per device, in `session::Session` | `crates/spaceport-rex-runtime/src/operation.rs`; `rex/workspace.rs` keeps the reservation and the window's presentation | repeat a write whose outcome is unknown |
| Rendering and input translation | `spaceport-gpui` | `rex/input.rs`, `rex/panes.rs`, `core_terminals/`, `spaceport-terminal` | send input without a verified destination |
| Types the CLI and window share | `spaceport-control-protocol` | `protocol/rex.rs` | carry GPUI, executor or transport types |
| Terminal worker seam | `spaceport-backend` | `lib.rs` (`Backend`, `Terminal`) | know about Rex |

Dependencies point from UI to runtime to client to protocol. GPUI and executor types never enter a
shared type: `spaceport-control-protocol::protocol::rex` is `serde` plus `thiserror` only, which is
what lets `spaceport rex` answer without starting a window.

## 3. Identities and generations

| Identity | Spelling | Owner | Lifetime | Never used for |
| --- | --- | --- | --- | --- |
| Device | the saved target string, `Host::target` | the saved catalog, `rex-hosts.json` (64 records, 256 KiB) | until the record is forgotten or its address is checked and changed | naming a device to a person; labels are display only and may repeat |
| Run-local device number | `d1`, `d2`, … (`protocol::rex::Device::id`) | the running app, for one report | one `spaceport rex doctor` answer | any routing or lookup |
| Verified pin | `control::Pin`: account, api revision, endpoint, host, instance, principal, server version | the device's last verification | one connection, checked again on every attempt | proving a key reached a shell |
| Connection generation | `epoch::Epoch { device, generation }`, minted only by `subscription::open` from a process-global monotonic counter, so a generation is never reused for an address within one run | `session::Session` | one verified connection | anything the server saw |
| Terminal attachment | `Attachment` = `(Epoch, Key, window)`: the generation its pane was requested under, the session and block it opens, the window that block must still sit in | `terminal::Attachment` | one requested attachment, until its worker stops or the device releases it | opening a stream after the device has left that generation |
| Session, block | `Session::session_id`, `Block::block_id`, `Key = (Arc<str>, Arc<str>)` | the server | until Rex removes it | identifying a pane without its device |
| Agent | composite of device `target`, `session_id` and `block_id` | the fleet report (`rex.fleet.v2`) | while the server reports the terminal | a routing key without its device, or a replacement for a report's hierarchical `id` |
| View revision | `Session::revision` | the server | one session view | standing in for the connection sequence |
| Observation time | `Observation::observed_at`, unix seconds | the runtime | one published roster | proving liveness |
| Operation receipt | local, paired with the device and generation | the runtime: `operation::Ledger` | one mutation, to its resolution; a pending operation ends with its epoch while the last reported receipt stands | a saved retry key: a creation's key lives with its pending operation and is never reported |

Rules that follow from the table:

1. Every event, snapshot and receipt carries its device and generation. Anything arriving under a
   generation the runtime has already ended is dropped before it can change state, which is what
   keeps a stale target from acting on replacement work (RX04).
2. Selection, focus, drafts and scroll positions are kept per device and generation, and restored
   only after the native IDs match again (#1038, #1039, #1043 are the shipped fixes for the
   keyboard cases).
3. Request correlation is per connection, never per device: a reply that does not match the one
   pending request ends that connection with `control::Error::Correlation` instead of applying.
4. Nothing routes by display label, PID, title or arrival time. `Key` is unique within one device
   only, so a key is always handed over with the device that owns it.
5. No input write carries a generation of its own: a write goes to the live stream the attachment's
   guard owns, and a late input result cannot act. A terminal stream opens only under the
   generation its attachment was requested with, so a stale request never has a stream to write
   to.

## 4. Capabilities and refusals

`Action`, `Ability`, `Refusal` and `Gap` in `crates/spaceport-control-protocol/src/protocol/rex.rs`
are the single spelling of what a person can ask one device for, and of which proof is missing.
The runtime computes them from proofs it holds now; the CLI renders them; the picker gates its
buttons on the same values. Three rules:

- An advertisement is not a capability. `rex api list --json` is a claim; no read or write is
  allowed because of it.
- One proof never substitutes for another: a roster is not proof that a key reaches a shell, so
  `input`, `resize` and `history` answer `no_attachment` on a device that can only be read.
- A missing method, or a server that does not serve our revision, is `incompatible_api` for that
  device, not a partly working device with a smaller action list.

## 5. Errors

Two typed enums sit at the client boundary — `spaceport_rex_client::Error` and
`spaceport_rex_client::control::Error` — and one diagnosis at the runtime boundary,
`protocol::rex::Failure`. The only mapping between them is `rex::doctor::failure`, matched on
variants:

| Diagnosis | Comes from | What the app does |
| --- | --- | --- |
| `ChangedIdentity` | `Error::Untrusted`, `Error::Identity` | keeps the last verified state and asks the user to connect again |
| `AuthorizationDenied` | `control::Error::Denied`, `Refused(401 \| 403)` | the same |
| `IncompatibleApi` | `Incompatible`, `NoSharedRevision`, `MissingMethod`, `Unsupported` | the same |
| `Unreachable` | every other error | a first attempt that verified nothing waits for the user; one that follows a roster is the retry below |
| `StaleRoster` | a loss after a roster stood | keeps the cells, retries on the recovery rule |
| `TerminalOnly` | the screen or input channel, not the roster | keeps the device, repairs the pane |

No code matches error text, and no reply body reaches a person: `Error::Malformed` carries the
parse failure, not the payload, and the doctor's `next_steps` are the app's own sentences so a
caller cannot quote a device with them. A revision refusal names the range the server speaks in
its close reason; `Span::from_close_reason` in `crates/spaceport-backend/src/revision.rs` keeps
those two bounded numbers and drops the rest of that untrusted text, `Error::NoSharedRevision`
carries them, and the doctor reports them as `speaks` so its next step can say which side to
update. An error ends the epoch — no partial roster, cell or
pending operation survives one: the pending operation dies with its epoch ("no operation record
survives one") and its ticket cancels the request that sent it. The last reported receipt is the
one thing that stands: it reports what a person read, and the CLI quotes it (`spaceport rex
receipt`), so a lost device or a replaced epoch does not erase it — wiping it would make the CLI
claim nothing happened after a drop. That receipt belongs to this run: quitting drops the fleet
with its ledgers, so the next launch answers `none` until it asks a device again. One pending
operation per device: a second request is refused while one is pending, and a settle from a
replaced generation or a released ticket writes nothing. A settle records the receipt but holds
the reservation until the device releases it, so nothing is asked twice while the answer is
followed to its terminal.

## 6. Subscriptions, snapshot boundary and ordering

- One subscription per epoch, requested once, before the first scan (`session.attach_all` with
  scope `all` for the observer). It is never replayed on a retry of the same connection.
- A shared input connection never subscribes to every session; it joins only the selected session,
  because a subscription would let it act after leaving.
- A roster is published only when a scan settles. The catalog is read, then each session's view
  revision and terminal records are re-read on the same connection; any disagreement discards the
  whole read and retries while the connection stays healthy (`MOVING_RETRIES` 64, 5 ms doubling to
  an 80 ms cap). A mixed snapshot never reaches the window.
- Events apply in connection order, and only above the sequence of the response the snapshot came
  from. Each terminal's status carries its own sequence. A gap, an overflow or `event_dropped` ends
  the epoch rather than being filled in.
- `Observed::Refreshing` publishes no roster: the last complete frame stands until a scan settles,
  and a scrolling layout never blanks the panes.
- The window coalesces: the newest complete roster replaces one it has not taken, and that backlog
  is not loss. Two independent CLI streams are never merged by arrival time.
- Events apply for as long as the connection stands. A full catalog pass runs only for creation,
  removal and reordering (`Outcome::Refresh`), a spent rescan burst, or the reconcile cadence:
  every 30 s while a window shows the device, four times less often while none does
  (`control::Visibility::reconcile_after`). The cache belongs to one connection generation: the
  sequence its catalog pass came from, each terminal's own status boundary, and each session's
  published revision.
- Request deadlines are 4 s; partial frames survive idle timeouts, and a timeout on a pending
  request ends that connection.

## 7. Cancellation, bounded queues, memory budgets and shutdown

| Bound | Value | Owner | Bounds |
| --- | --- | --- | --- |
| Roster message | `MAX_ROSTER_BYTES` 1 MiB | `spaceport-rex-client` | one roster read, before anything parses it |
| Status records | 256 per terminal, 4096 snapshot records, 10 000 history lines | `spaceport-rex-client` | one terminal's records and history |
| Terminal snapshot | 4 MiB records, 32 MiB pixels | `surface/snapshot.rs` | one first paint or resume |
| Watch history | 4096 session IDs, 1 MiB of ID bytes | `spaceport-rex-client` | hidden sessions kept for a return |
| Queued rosters | 1 per device (newest replaces) | `spaceport-rex-runtime::subscription` | a flood's cost to the window |
| Parked streams | 4 together, 2 per device | `spaceport-rex-runtime::budget` | attachments kept for the next tab |
| Input workers | `INPUT_WORKERS` = `PARKED_STREAMS` + `FOREGROUND_ATTACHMENTS`, so 6 | `spaceport-rex-runtime::budget` | concurrent attachments, including the ones still detaching |
| Foreground reservation | `FOREGROUND_RESERVED` = 2 parked streams, `FOREGROUND_ATTACHMENTS` = 2 attachments | `spaceport-rex-runtime::budget` | the device the user opens: `evict` charges another device first, so a full pool never takes its room, and its control reply path is its own connection's inbox (`RETENTION`, `RETAINED_BYTES`), which another connection's flood cannot grow |
| Recovery records | `MAX_RECOVERY` 8 per device | `protocol/rex.rs` | one doctor answer |
| Unknown record fields | 8 fields, 64-character keys, 256 bytes each | `spaceport-rex-client` | one status record; extra fields drop, the known record still decodes |
| Silent reconciliation | 30 s shown, 120 s hidden | `spaceport-rex-client` (`control::Visibility::reconcile_after`) | the wait between two full catalog passes with no catalog change; events still apply at once |

The terminal worker thread and its `Mailbox` stay in `spaceport-gpui`'s `core_terminals` over the
`spaceport-backend` seam; the runtime's `terminal::Attachment` owns who may open the stream, not
the thread that drains it.

Cancellation rules:

- One `Weak<()>` ticket per request that can be abandoned. Dropping the owning half cancels at the
  next check, which happens after the peer is verified and before any write
  (`control::session::create_session`).
- `ssh::Guard` owns every stream a connection opened, and the one setup deadline that covers
  lookup, verification and the first frame. Dropping the guard revokes writes; a detach is a drop
  plus `session.detach`, never a flush.
- Nothing is replayed: not a key, a paste, a resize or an unconfirmed operation. Cancellation never
  joins a worker on the UI thread.

Shutdown: closing the view detaches and leaves the session running; disconnecting drops that
device's guard; quitting shuts the observation socket and releases every attachment. No path sends
terminate, restart or resume (RX15). Only Rex resumes work after a restart, and it decides what the
resumed program is (RX17).

## 8. Recovery and reconnect

This section resolves the rule the earlier contract stated as "require Reconnect". A loss ends the
epoch, and what happens next depends on one diagnosis:

| Outcome | Diagnoses | What the app does |
| --- | --- | --- |
| Retry alone | `Unreachable`, `StaleRoster`, `TerminalOnly` | opens the device again on its own, 500 ms doubling to a 30 s cap, staggered up to a quarter either way per device so peers that lost one network do not retry together; one recheck is forced by a wake or a network change |
| Review only | `ChangedIdentity`, `AuthorizationDenied`, `IncompatibleApi` | no further attempt; the last verified state stands and only the user's Connect re-verifies |
| Stop | explicit disconnect, Rex turned off, quit, last window closed | drops the device, its streams and its retries |

Two conditions are part of the rule, not of the implementation:

- Only a device that verified a roster before is retried by the app. A first attempt that verified
  nothing is the user's to repeat from the picker, because nothing was ever trusted to keep.
- A retry is refused by the same rules a person's Connect follows, so the two can never run at
  once, and no attempt takes keyboard focus from another control.

Never, under any of these outcomes: replay input, a paste, a resume or an unconfirmed mutation;
switch transport; adopt a changed identity; or hand the keyboard to another backend. A shared
window whose device went stale keeps its Rex surface without a destination rather than showing
Herdr behind it. Herdr 1 and Core are untouched by any of this (D58, D71): their recovery is their
own, and a Rex loss never changes a Herdr endpoint.

Each device recovers on its own schedule, threads and stream guard, so one failing host cannot
stall another (RX20).

## 9. Operation receipts

| State | Meaning | What follows |
| --- | --- | --- |
| Refused before send | local validation or a cancellation check said no | nothing was written; the caller may ask again |
| Rejected | the server answered a refusal (`control::Error::Refused`) | the action did not happen; report it, never retry blindly |
| Confirmed | the receipt decoded and named what it made or removed | follow the receipt only while the original device and selection remain |
| Unknown | the write was accepted and the reply was lost | `control::Error::CreationUnknown` or `EndUnknown`: reconcile before another attempt |

Creation is the reference implementation (`control::session::create_session`): a fresh connection,
the verified pin, one submit with an optional retry key, and a receipt carrying the session and block IDs. Ending a
workspace is the first non-create effect (`control::layout::end_session`): the same fresh verified
connection, one `session.attach` and one `session.destroy`, with a lost reply read back from a fresh
roster. Rex answers `conflict` to an end from a client that never attached. A failed attach sends no
end. Cancellation is checked before the attach and again before the end. A
not-found reply on an end is treated the same way as a lost reply, so a target already gone settles
as `Applied` from the roster rather than as `Rejected`. A lost or invalid receipt is an unknown
outcome, not a refusal and not a success. Reconciliation reads the
roster for the exact target and looks for the intended effect; a matching label is not proof. A
partial outcome stays visible, and nothing is rolled back automatically.

Every receipt answers one operation, recorded in `operation::Intent` before dispatch: a run-local
identity (`opN`, never reused while the run lasts), the intended effect (`Effect::CreateWorkspace`
or `Effect::EndWorkspace`) and an opaque fingerprint of the verified target (the saved address and
verified identity hashed, never spelled out). `Operation::apply` dispatches by the recorded effect.
Only a creation receipt confirms the session and block. A single new session in the roster is `Partial`.
No candidate or multiple candidates mean `NeedsReview`. Never follow a candidate automatically.
An end settles only when its target session is absent from a fresh roster.
`Receipt.operation` and `Receipt.subject` are optional and additive on the wire (`RECEIPT_SCHEMA`
3; a schema-2 record still decodes); a local refusal and a run that asked for nothing carry none.
An end names its target session as `subject` with `Outcome::Applied`, while only a creation or one
workspace that appeared without proof carries `session_id`. Only a creation on a qualified build
(Rex 1.0.1 or 1.1.0-preview.4) gets a random `idempotency_key` before dispatch.
After a lost receipt, `operation::create` may repeat that request once with the same key.
It checks the full pin and `REPEAT_WITHIN` again before sending.
Other builds get one request without a key. Without a confirmed receipt, read the roster.
`session.destroy` has no key, so `end` never resends. The operation identity labels a
request and is never the key. A
pending operation ends with its epoch and the last receipt stands. Nothing persists a pending
operation across an app restart; the gap and the smallest safe design are in
[the mutation note](../evidence/rex-p1-mutation-reconciliation.md).

## 10. Fixture hooks

| Hook | Proves | Run it with |
| --- | --- | --- |
| Committed replay captures (`replay::Fixture`, `Fault`, `Plan`; test-only harness) | one exchange, replayed through the real client, with seven named faults | `just test-rex-failures` (unit tests only; no CLI verb) |
| Scenario index (`evidence/rex-failure-scenarios.json`) | every failure and load scenario #1053 names, one command each | machine-checked by `tests::scenarios`; see the [harness note](../evidence/rex-failure-harness.md) |
| Decoder baselines | first paint, live paint, reconnect, roster read, pane projection | `just test-perf-rex`; budgets in the [baseline note](../evidence/rex-p1-perf-baselines.md) |
| Local disposable server | identity, methods, passive screens, typing, splits, detach | `docs/spaceport/tools/probe-rex-macos.sh` with `--devices`, `--startup`, `--terminal`, `--app`, `--desktop`, `--spaces`, `--mixed` |
| Remote disposable server | the same over an SSH forward, plus trust refusals | `docs/spaceport/tools/probe-rex-ssh.sh` with `--spaces`, `--terminal`, `--trust`, `--exercise`, `--check-terminal` |
| Native desktop checks | the real window, keyboard routing and captures | the `live_gui` `rex_device::` tests, each `#[ignore]`d and opt-in |

The environment variables a fixture uses are named in the task instructions and the client README:
`SPACEPORT_REX_TEST_HOST`, `_SESSION`, `_BLOCK`, `_SECOND`, `_GRAPHICS`, `_LINKS`, `_HOST_TWO`,
`_OTHER_SESSION`, `SPACEPORT_REX_IDENTITY_TARGET`, `SPACEPORT_REX_PREVIEW`,
`SPACEPORT_REX_SCREENS`, `HERDR_TEST_LOCAL_CONTROLS_CAPTURE`.

Isolation is part of the hook, not advice: a fixture is an isolated server, home, state directory
and control socket; the app attaches only, starts no daemon and stops only the children a probe
started. No test reads a personal daemon, a real transcript or real credentials, and no capture is
committed before `replay::sanitize` and the credential check accept it; both helpers are test-only
and run with `just test-rex-failures`.

## 11. Acceptance owners for streams A–D

| Stream | Issues | Plan tasks | Acceptance it owns | First fixture |
| --- | --- | --- | --- | --- |
| A — runtime, supervision, identity, recovery | #1045, #1046, #1047, #1060, #1061, #1062, #1064, #1038, #1039 | R0, RA | RX01–RX06, RX15–RX17, RX28 | replay faults, `probe-rex-macos.sh --devices`, `--trust` |
| B — roster, agent state, search, inspection | #1048, #1049, #1063, #1066, #1042, #1040, #1043 | R1, R2 | RX05, RX07, RX08, RX20, RX27 | `tests::watch`, `probe-rex-macos.sh --startup`, `--spaces` |
| C — terminal fidelity, input, operations, receipts | #1050, #1051, #1052, #1065, #1067, #1069, #1041, #1044 | R3, R4 | RX09–RX14, RX18–RX20, RX27 | attachment and replay tests, `--terminal`, `--desktop`, `--check-terminal` |
| D — fixtures, failure injection, performance, soak | #1053, #1054, #1068, #1070, #1071, #1072 | R0, R7 | RX06, RX12, RX16, RX20, RX26 | the [scenario index](../evidence/rex-failure-scenarios.json) and the probes |

A stream that needs an interface this document does not define stops and asks here rather than
inventing a type, because the shared spelling is what keeps the CLI, the window and the later
mobile clients reporting the same thing.

## 12. Two examples

### Inspect a running app's Rex state

`spaceport rex list --json` answers from state the run already holds and starts nothing:

```console
$ spaceport rex list --json
{"state":"live","observed_at":1766000000,"overloaded":false,"roster":{…},
 "devices":[{"label":"Lab","target":"local://","state":"live","sessions":2}]}
```

`roster` is one `Roster` (§3) and is elided here; `state` is the device's health, `overloaded`
says the window is behind by more than eight complete rosters, and each entry of `devices` names a
saved record with the connection state the run holds for it. `target` and `selected` appear only
while the window holds that state. What one device can do now is `spaceport rex doctor`, which
carries the same `Ability` values the picker uses; one entry of `devices[].abilities` is exactly:

```json
{"action":"input","refusal":"no_attachment"}
```

The doctor's report redacts: it names a device by a run-local ID or a saved label, and never its
address, account, path or a session label.

### A late event after the device was replaced

1. `local://` verifies instance `i1` and publishes a roster. Generation 1 is live; keys go to
   session `S`, block `B`.
2. A different host takes over the socket and serves instance `i2`. The control stream ends.
   The epoch ends as `StaleRoster`. The panes keep their last verified cells and release input.
3. The app retries once and finds a different host ID. That mismatch triggers `ChangedIdentity`.
   The app stops retrying and offers Reconnect. A new instance ID alone would pass this check.
4. A data frame or a receipt from generation 1 arrives late. It carries `(local://, 1)`, the
   runtime's current generation for that device is 2 or none, so it is dropped before it touches a
   cell, a selection or an operation record. A late reply also cannot be matched to the new
   connection's pending request, because correlation is per connection.
5. If the saved host returns and the user reconnects, generation 3 starts with a fresh roster.
   A new instance needs a fresh selection. The app never replays input or requests from generation 1.

## 13. Settled here, and what stays open

Settled by this document: the owner map, the identity and generation rules, the capability and
error spelling, the snapshot and ordering boundary, the budgets, the recovery and stop conditions,
the receipt states, the fixture hooks and the acceptance owners for A–D.

Left open, with its owner:

- The generation type is `epoch::Epoch { device, generation }`. Only
  `subscription::open` mints one, from a process-global monotonic counter, so a generation is
  never reused for an address within one run; GPUI never mints one, and every event carries it.
- Each device's connection record is the runtime's `session::Session`, and one window's fleet is
  `registry::Registry<V: HasSession>`; `rex::Monitor` stays the window's view of one record,
  gains a `session`, and the registry is installed as the GPUI global. The fleet stream pools
  moved to `spaceport-rex-runtime::budget` in slice 2 of #1046; `rex/budget.rs` re-exports them.
  Slice 3a of #1046 moved operation tracking to the runtime:
  `spaceport-rex-runtime::operation` holds `Intent`, `Settled`, `Receipt`, the receipt helpers,
  `create`/`reconcile` and the per-device `Ledger` (the one pending `Ticket` and the last
  reported `Record`) held by `session::Session`. `rex/workspace.rs` keeps the reservation and the
  window's presentation, and `Monitor::workspace_receipt()` delegates to the ledger's `report()`.
  Terminal attachments moved to `spaceport-rex-runtime::terminal` in slice 3b of #1046:
  `Attachment` owns who may open a terminal stream and under which generation, and GPUI's
  `rex::input::Device` is a thin `spaceport-backend::Backend` over it holding the
  `Arc<Attachment>` and a `Session` snapshot of the generation the request was made under. The
  worker thread cannot read `rex::Monitor` (a GPUI global needs the UI thread), so GPUI's live
  invalidation stays the cancel ticket and the mailbox stop; the runtime's stale-generation
  refusal is the contract for a caller that holds the session. Slice 2 of #1047 moved the retry
  supervisor to `spaceport-rex-runtime::supervisor`: `arm` takes a device's one armed flag,
  `step` reads a `Reading` (the time, and the `slept`/`moved` wake signals) against the schedule
  and answers `Step::Wait`, `Step::Open` or `Step::Stop`, and `supervise` runs the same loop with
  the caller's `Clock` and `Opened` answer. `rex/recovery.rs` is the window's adapter: it awaits
  `supervisor::TICK` on the executor, feeds the clock reading (`SleepClock`, `NetworkChanges`) and
  opens the device through `recover_rex`, and makes no decision of its own. What stays in GPUI
  for now: the terminal worker thread and `Mailbox` (`core_terminals/`) and that executor
  adapter. Slice 3 of #1047 gave supervision a windowless run: a `spaceport rex watch` process
  holds a `Session` per eligible saved device the app does not hold (saved, automatic and
  confirmed, with an address the client can parse) and drives `supervisor::arm` / `step` on its
  own thread with a real clock (one `TICK`, with the same sleep and network readings) over
  `spaceport-rex-client`'s verified connection — `control/client/rex/watch/recover.rs`. A
  review-only end prints the device's `failure` on its change line and stops that device alone;
  the watch hands a device back the moment the app's fleet holds it, and nothing is replayed.
  `rex.change.v3` adds that `failure` to a device line, and the watch mints its own cursor
  (`instance` and revision) instead of the app's `Ticker`.
  Slice 4 of #1046 settled the CLI read path: `rex list`, `agents`, `doctor`, `receipt` and
  `watch` answer from state the run already holds, with no window and nothing started (except
  that `watch` recovers a saved device the app does not hold, above), and
  `Unsupported` now means exactly one thing — Rex is off in this run (no saved device catalog and
  an empty fleet registry). A run with Rex on and nothing registered answers instead: the empty
  `rex.fleet.v1` document from `agents`, a `watch` first wake on the empty fleet, the runtime's own
  `operation::Ledger::default().report()` (`receipt::none`) from `receipt`, and an `Unknown`
  verdict from `doctor`. `rex::informed` is the one predicate those reads share, so they cannot
  disagree about whether Rex is on. One catalog walk (`rex/catalog.rs`) over the saved catalog and
  the registered devices gives `rex list` and `rex doctor` the same state and abilities per
  device.
- Mobile consumption of the runtime is #552's, under its own build, trust and release rules; the
  shared types here are the ones it may use.
- Direct Tailscale HTTPS has no recorded live qualification yet (#1068), and no live mixed-version
  fleet run is recorded; both stay fixture-only claims.
- No fleet-wide concurrency bound exists: each connection keeps one request in flight and one
  observer thread, and the signal work bounds scans per device, but nothing limits how many
  devices read at once. #1048 records the gap; a cross-device limit needs a shared design.
- `spaceport rex capture` does not exist. A live recording needs a disposable server, so
  committed captures come from the probes. The replay harness is compiled only for the
  `spaceport-rex-client` unit tests (`#[cfg(test)]`), with no inspect, sanitize, replay or
  capture CLI verb; `just test-rex-failures` replays every committed capture and checks that
  sanitizing it changes nothing.
