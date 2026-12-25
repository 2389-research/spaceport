# Rex P1 — mutation identity, reconciliation and the fault cases

Issue [#1050](https://github.com/2389-research/spaceport/issues/1050), part of
[#1037](https://github.com/2389-research/spaceport/issues/1037) stream C (RX12, RX19) and
[#551](https://github.com/2389-research/spaceport/issues/551). Recorded against
[#546](https://github.com/2389-research/spaceport/issues/546). Interfaces:
[shared runtime interfaces](../docs/11-rex-runtime-interfaces.md) §3, §5, §9,
§13. Contract: [Rex contract](../docs/09-rex-contract.md).

Only `session.create` and `session.destroy` are supported Rex mutations. Attachment
writes (`input`, `resize`, `detach`, `client.action`) are fire-and-forget and cannot
be reconciled. Rename, close, split, move, float, focus and terminate have no client
request and stay refused as `Refusal::Unverified` (R4). The one exception is ending a
workspace, added in slice 1 of
[#1051](https://github.com/2389-research/spaceport/issues/1051): its sidebar
confirmation and `spaceport rex end` send `session.destroy`, never resend a lost
request, and keep a tracked receipt.

## What changed

- **Operation identity on the receipt.** `operation::Intent` records, before
  dispatch, the exact verified target, a run-local operation identity (`opN`,
  minted once per recorded request and never reused while the run lasts), the
  intended effect (`Effect::CreateWorkspace`) and the fleet baseline. The
  receipt carries the operation as `Receipt.operation { id, effect, target }`:
  `target` is a 16-hex FNV-1a fingerprint of the saved address and the verified
  identity, never the address, account, path or label. `RECEIPT_SCHEMA` was 2
  for this change; slice 1 of #1051 below bumps it to 3 with the optional
  `subject` field, and a schema-2 record still decodes. The `operation` field is
  optional and additive, and a schema-1 record still decodes. An in-flight
  receipt names the operation, a settled receipt keeps the
  same identity, and a local refusal or a run that asked for nothing names none.
- **CLI.** `spaceport rex receipt` prints `operation  ID  effect  target
  FINGERPRINT` above the workspace and keeps the same JSON, now carrying
  `operation`. `docs/cli.md` and the help snapshot match.
- **Idempotency.** This change sent no key and never repeated a creation, because
  it assumed Rex had none. Issue #1714 below corrects that.

## Issue #1051 slice 1 — end a Rex workspace

Interactive mockup: [spaceport-rex-end-workspace](https://artifacts.folk-fujita.ts.net/p/spaceport-rex-end-workspace/).

- **Effect-aware ledger.** `Effect` now has `EndWorkspace`, `Outcome` has `Applied`,
  and `Receipt.subject` names the session an end targeted. `RECEIPT_SCHEMA` is 3;
  the added fields are optional, so a schema-2 record still decodes.
- **One dispatcher.** `operation::apply` matches the recorded effect: a creation
  calls the one `session.create`, an end calls the one `session.destroy`. Both use
  the same fresh verified connection, saved pin, cancellation check and bounded
  timeout; a lost or cut reply becomes `CreationUnknown` or `EndUnknown` and is
  settled against a fresh roster, never resent.
- **Non-create settle rule.** `Intent::settle` matches the effect. A creation is one
  new workspace by ID; an end is confirmed only when its target session is absent
  from a fresh roster. Anything absent or ambiguous is `NeedsReview`; the creation
  rule is not reused for an end.
- **UI and CLI.** The sidebar Rex workspace row offers **End Workspace…**, which
  always opens a confirmation with Cancel as the default and a destructive label;
  cancelling asks Rex nothing. `spaceport rex end SESSION_ID [--target TARGET]`
  dispatches the same operation and prints the in-flight receipt; `rex receipt`
  prints the operation identity, effect, target and subject.
- **Schema capture gate.** `docs/spaceport/tools/probe-rex-macos.sh --mutations`
  captures `api list` and `api describe` for the layout methods plus the
  window-create method `api list` names. See
  [the layout request note](rex-layout-requests.md) for the proven payloads and the
  payloads that stay unknown until that capture runs.

## Issue #1713 — an end needs an attached client

Recorded on 24 December 2026 on macOS arm64 against Rex 1.0.1 (`fd6318a2`), in
the disposable fixture from `crates/test-support/rex.rs`.

- **Before.** `end_session` sent `session.destroy` from a connection that never
  attached. Rex answered `conflict`, the client reported `EndUnknown`, and both
  fixture workspaces stayed in the roster. End Workspace never worked live.
- **After.** The same connection sends `session.attach` first. The target left
  the roster and the second workspace kept its terminal.
- **When attaching fails.** No `session.destroy` is sent. A refusal is
  `Rejected`, a lost connection is `Undispatched`, and a target already gone is
  settled from a fresh roster.
- **When the end is cancelled or refused after attaching.** The client sends
  `session.detach`. After a lost reply it sends nothing more.
- **Limit.** A `conflict` reply to the attach or the end settles from the
  roster as `NeedsReview`, because the client reads `conflict` and `not_found`
  as one error. Rex 1.0.1 was not seen to send one to an attached client.
- **When Rex closes the connection after the end was sent.** The outcome is
  unknown, even for a policy close, because no reply answered the request.

Proof: `ending_one_workspace_leaves_the_other_running` in
`crates/spaceport-rex-client/tests/rex_fixture.rs`. The fake server in
`control/tests/layout.rs` now refuses an end from an unattached client too.

## Issue #1714 — repeat a lost creation with its key

Recorded on 24 December 2026 on macOS arm64 against Rex 1.0.1 (`fd6318a2`), in
the disposable fixture. The captured `session.create` schema has
`idempotency_key`. Without it, both live tests below fail.

| Question | Result | Proof in `tests/rex_fixture.rs` |
| --- | --- | --- |
| Repeat after a lost receipt, with another client's workspace created in between | the first workspace, and nothing created | `repeating_a_key_after_a_lost_receipt_names_the_first_workspace` |
| Four requests with one key at the same time | one workspace, named by all four replies | `one_key_sent_twice_at_once_creates_one_workspace` |
| How long a key lasts | at least 240 seconds, the longest age tried | one manual run, not a test |
| Repeat after a server restart | not sent: the instance in the verified pin changes | `restarting_the_fixture_reconciles_the_sessions_it_holds` and the pin check in `operation::ask_creation` |

`operation::create` repeats a lost creation once, within `REPEAT_WITHIN` (15
seconds) of the first request. It checks the limit just before sending. If the
repeat gives no workspace, the roster read below still decides.

## Effects and settle rules

| Effect | Wire request | Confirmed settle rule | Anything else |
| --- | --- | --- | --- |
| `CreateWorkspace` | `session.create` with the default shell and a retry key, repeated at most once | exactly one session by ID that was not in the baseline, holding one live terminal | two new sessions = `Unsettled`; one new without one terminal = `Partial`; absent = `Unsettled` |
| `EndWorkspace` | `session.attach`, then `session.destroy`, both with `session_id` | target session absent from a fresh roster = `Applied` | target still listed or roster unreadable = `NeedsReview`; a non-create effect never produces `Partial` |

Every effect keeps one operation identity from the in-flight receipt to the
resolved receipt, and a pending operation still dies with its epoch. The required
tests are `operation::tests::an_end_settles_only_when_its_session_leaves_the_roster`,
`an_end_that_leaves_the_session_is_needs_review` and
`every_effect_keeps_one_operation_identity`.

## Fault matrix — fixture only, no server started

Each row runs deterministically on paired Unix streams or in the runtime
ledger. No row reads a clock, a personal daemon or a real server.

| Fault | Fixture | What happens | Receipt / ledger answer | Proof |
| --- | --- | --- | --- | --- |
| Drop before send (cancelled after verification) | fake Rex on a paired stream | 0 `session.create` written | `Cancelled` → `Undispatched`; a cancelled dispatch records no receipt (the slot was released before it settled), while a local validation refusal names no operation | `spaceport-rex-client` `control::tests::mutation::a_cancelled_create_writes_no_session_request` |
| Drop before send (another identity) | fake Rex answers as another account | 0 `session.create` written | `Identity` → `Undispatched` | `control::tests::mutation::a_create_for_another_identity_writes_nothing` |
| Duplicate after lost reply | fake Rex drops the reply, new connection reads one roster | 1 + 0 `session.create`, never a second | `CreationUnknown` → reconcile reads one roster → `Created` / `Partial` / `NeedsReview` | `control::tests::mutation::a_lost_reply_and_its_reconcile_write_at_most_one_create`; runtime `operation::tests::every_lost_reply_outcome_keeps_the_same_operation_identity` |
| Drop after server execution, before receipt | fake Rex reads the create and closes | 1 `session.create` | `CreationUnknown`; same operation identity on the settled receipt | `control::tests::mutation::a_lost_create_reply_is_unknown_and_never_resent`; runtime `operation::tests::a_request_that_never_left_is_undispatched_and_keeps_its_operation` |
| Truncated reply | fake Rex sends the first half of the reply JSON, then closes | 1 `session.create` | `CreationUnknown`, never a creation | `control::tests::mutation::a_truncated_create_reply_is_an_unknown_outcome` |
| Server refusal | fake Rex answers `refused` 403 | 1 `session.create`, no retry | `Denied` → `Rejected` | `control::tests::mutation::a_refused_create_names_the_refusal_and_stops` |
| Matching label is not proof | runtime roster with an existing session labelled like a new workspace | no request sent | baseline session stays `Unsettled`; a new session settles by ID, not label | runtime `operation::tests::a_matching_label_is_not_proof_of_the_creation` |
| Stale generation settle | runtime ledger opened on a new generation | no request sent | stale settle changes neither the pending ticket nor the report | runtime `operation::tests::a_settle_from_a_replaced_generation_changes_nothing` |
| Confirmed creation | fake Rex answers one session and block | 1 `session.create` | `Created` with `s9` / `b9` | `control::tests::mutation::a_confirmed_create_names_its_workspace_and_terminal_once` |

The scenario index carries four of these cases as deterministic entries
(`creation-cancelled-before-send`, `creation-refused`,
`creation-truncated-reply`, `creation-sent-once-across-reconcile`) and the
checker test `spaceport-rex-client` `tests::scenarios::` verifies them.

## Restart during uncertainty — gap, not implemented

**Decision: not implemented in this change.** The contract is explicit that no
operation record survives an epoch end or a restart: [shared runtime
interfaces](../docs/11-rex-runtime-interfaces.md) §3 lists the operation receipt
as one mutation to its resolution, and §5 says "no partial roster, cell or
pending operation survives one". A process restart ends the pending operation.
The runtime test `operation::tests::a_restart_holds_no_pending_operation_and_no_key_to_reuse`
pins that: the next run holds no pending ticket, no stored key and a `none`
receipt, and must ask again rather than resend.

The acceptance bullet "restart the client during uncertainty" needs a product
and contract decision that changes §3/§5/§9 and adds a state file. The smallest
design to decide:

1. One bounded record, not a journal: `rex-pending-operation.json` under the app
   state directory, written with the same private-file writer as `rex-hosts.json`
   before the request leaves. Fields: format version, operation id, effect,
   saved target, exact verified identity fields, and the baseline session IDs
   capped at a fixed bound.
2. Read back only after a fresh verified roster for the same saved target and
   identity. If the identity differs (server restart, account change), the
   record is cleared without settling anything.
3. Settle with the existing `Intent::settle` rules: one new session confirms it;
   a new session that cannot be proved is `Partial`; absent or ambiguous is
   `NeedsReview`. Never resend the write. Clear the record after reporting.
4. An unreadable or malformed record is ignored and cleared, so a restart never
   blocks a device. It is never a retry token: #1714 keeps the retry key
   in memory only.

Until that is approved, restart during uncertainty stays `not_run` for a live
proof.

**Residual risk (roster read).** `Intent::record` takes the baseline
from the monitor's last observed roster, so the baseline is only as fresh as
that roster tick. A workspace another client creates between that tick and the
write can be reconciled as this request's `Created`, naming the wrong workspace
and suppressing the "may still be running" caution. Since #1714 this
needs the repeat to fail as well as the first receipt.

## What ran — issue #1050

Commands were run in worktree `.worktrees/1050-rex-mutations` on branch
`feat/1050-rex-mutations`, with no Rex server, daemon, tunnel or window started.

- `cargo test --locked -p spaceport-rex-runtime` — passed.
- `cargo test --locked -p spaceport-rex-client --all-features` — passed.
- `cargo test --locked -p spaceport-control-protocol` — passed.
- `cargo test --locked -p spaceport-gpui --bin spaceport -- rex::` — passed.
- `cargo test --locked -p spaceport-gpui --bin spaceport -- control::` — passed.
- `cargo test --locked -p spaceport-gpui --test cli` — passed.
- `just check-file-size && just check-conventions && just check-sorted && just format-check` — passed.
- `cargo clippy --locked -p spaceport-rex-runtime -p spaceport-rex-client -p spaceport-control-protocol -p spaceport-gpui --all-targets -- -D warnings` — passed.

## What ran — issue #1051 slice 1

Commands were run in worktree `.worktrees/1051-rex-end` on branch
`feat/1051-rex-end`, with no Rex server, daemon, tunnel or window started:

- `cargo test --locked -p spaceport-rex-client --lib` — passed.
- `cargo test --locked -p spaceport-rex-runtime --lib` — passed.
- `cargo test --locked -p spaceport-control-protocol` — passed.
- `cargo test --locked -p spaceport-gpui --bin spaceport -- rex:: sidebar::layout_tests::rex:: control::client::tests:: control::server::tests:: control::server::app::tests::rex_actions:: control::server::app::tests::rex_end:: close_modal::` — passed.
- `cargo test --locked -p spaceport-gpui --test cli` — passed.
- `just check-spec && just check-file-size && just check-sorted && just check-conventions && just check-i18n && just format-check` — passed.
- `cargo clippy --locked -p spaceport-rex-client -p spaceport-rex-runtime -p spaceport-control-protocol -p spaceport-gpui --all-targets -- -D warnings` — passed.
- `bash -n docs/spaceport/tools/probe-rex-macos.sh` — passed.

This slice did not run `probe-rex-macos.sh --mutations` or a live
`session.destroy`; both need a disposable Rex binary. Windows compilation is
left to the CI leg that names it.

The branch was then rebased over `origin/main` containing
[#1571](https://github.com/2389-research/spaceport/issues/1571) and neighboring
#1572-era changes. #1571 moved the replay harness behind `cfg(test)` and removed
the release-CLI `rex inspect`, `sanitize` and `replay` verbs,
`RexReplayCommand`/`ReplayPlan`, their usage lines, help-snapshot rows and
`docs/cli.md` paragraphs. The rebase keeps those removals and keeps only this
slice's `rex end` verb, receipt wording and `family_help.txt` snapshot change.

## What stayed `not_run`

| Check | Why it did not run |
| --- | --- |
| Drop/reconcile through `operation::create` and `operation::reconcile` on a real Rex socket | Needs a disposable Rex server. `device::connect_pending` verifies a peer process named `rex`, so a paired stream cannot stand in. The ignored test `restarting_the_fixture_reconciles_the_sessions_it_holds` covers the fixture side when given `SPACEPORT_REX_TEST_BINARY`. |
| Restart during uncertainty, end to end | Not implemented (gap above); needs the contract decision. |
| `live_gui` native checks | Needs a native window and a disposable fixture server. |
| Windows, `just ci`, release builds | Left to CI on the named platforms. |

## Redaction

No fixture server, personal daemon, personal configuration or real terminal
output was read or recorded. Every fixture uses the committed test identities
(`account`, `host`, `instance`, `unix:///run/user/1000/rex/server.sock`). The
receipt carries only an opaque target fingerprint, and the runtime test
`operation::tests::a_target_fingerprint_names_the_verified_target_without_quoting_it`
checks that no address, account, path or label appears in the receipt JSON.
