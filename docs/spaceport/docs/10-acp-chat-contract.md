# Native chat conversation contract (ACP C0)

Implements SP-009, SP-010, SP-013, SP-018 and SP-020 for the host-side chat.
Records what the code does now; it changes no behavior. Part of
[#556](https://github.com/2389-research/spaceport/issues/556) with
[#557](https://github.com/2389-research/spaceport/issues/557) as the C0 issue.
Where this document and the code disagree, the code is the bug to file and this
document is the claim to re-derive.

## 1. Pinned inputs

| Input | Pin | Where |
| --- | --- | --- |
| ACP wire types | `agent-client-protocol-schema` declared `1.12`, locked `1.24.0` | `Cargo.toml`, `Cargo.lock` |
| Attach wire | `VERSION = 1`, `REVISION = 1` | `crates/spaceport-chat-protocol/src/wire.rs` |
| Chat program | `spaceport-acp` `0.1.0`, binary `sheprd-acp` | `crates/spaceport-acp/Cargo.toml` |
| Claude Code | not recorded here | capture with `claude --version` on the fixture host |
| Codex | not recorded here | capture with `codex --version` on the fixture host |
| pi | not recorded here | capture with `pi --version` on the fixture host |

No agent CLI was started for this document, so its three versions stay
explicitly unknown rather than guessed from an adapter's argument list. The
adapters' own program names and arguments are cited below as source, which is
what pins the protocol generation each one targets.

## 2. Identity

| Identifier | Owner | Lifetime | Authoritative for | Never used for |
| --- | --- | --- | --- | --- |
| Runtime process | The daemon that launched it | One agent program run | Which process a prompt is written to | Deciding which conversation is on screen |
| Provider session generation | The agent (`session/new`, `session/load`, `--resume`, `thread/resume`, `--session`) | Until the agent starts over or the chat is resumed elsewhere | What the provider remembers of the conversation | Retention, resume or approval policy |
| Conversation epoch | The chat program, `Session::epoch` | One program session, through every reconnect | Which stream a client's cursor belongs to | Which client may answer a question |
| Pane | The daemon's pane list (`Config::pane`, `Welcome::pane`) | The pane's lifetime | Where a chat is drawn, and which endpoint a client dials | Proving which provider session answered |
| Connection | The chat program, `ConnId(u64)` | One client connection | Where that client's messages go | Ownership of accepted work |
| Command id | The client, `CommandId(uuid)` | One command, across resends | Correlating one acknowledgement; recognising a resend | Backend idempotency guarantees (SP-018) |
| Turn id | The chat program, `Session::next_request` (ACP request id) | One prompt turn | Which reply ends which turn | Showing a turn to the user |
| Client-local draft | The client's composer | Until it is submitted or discarded | Nothing outside that window | Carrying words across a window close |

Details that follow from the table:

- The epoch is a `Uuid` created in `Session::new` and stamped into every
  `Cursor`. `Cursor::epoch` "changes whenever the program starts or reloads its
  session" (`wire.rs`), so a client that reconnects to a different program
  session receives a snapshot with a new epoch and refuses commands it composed
  for the old one (`Refusal::SessionChanged` in
  `crates/spaceport-chat-core/src/session.rs`).
- A provider session generation is the agent's own `wire::SessionId`, held in
  `Phase::{Opening, Loading, Ready}` (`crates/spaceport-acp/src/session.rs`).
  It changes without the epoch changing when the agent starts over in place:
  `harness::reset::METHOD` (`herdr/conversation_reset`) marks the transcript and
  continues the new session id. Adapters resume with `--resume`/`--session-id`
  (Claude), `thread/resume` (Codex) and `--session` (pi).
- Routing is by pane and endpoint, never by display title or PID: the GUI dials
  `Source::Program(EndpointId)` at `endpoint_address(id)` or
  `Source::Observed(binding)` through the observer
  (`crates/spaceport-gpui/src/chat/chats.rs::dial`). A `read_only` transcript
  comes from observation and refuses every command
  (`crates/spaceport-chat-core/src/session.rs::submit`, `Error::ReadOnly`).
- A turn id is program-local and never crosses the wire. The transcript shows
  `Turn { started_ms }`, which clients on one machine use for elapsed time; it
  is display state, not identity.
- The composer draft is pure client state (`MultilineInput`, `chat/window.rs`).
  Only `Command::Prompt { text, attachments }` crosses the wire, so no draft,
  selection or typed text is ever recoverable from the program or its logs.
- A draft and an unconfirmed prompt's payload outlive their pane inside this
  app process: `chat/chats.rs::Chats::reconcile` keeps them keyed by the exact
  target they were made for, and gives them back only when that same target
  returns. Nothing survives the window or the process, and nothing crosses to a
  replacement session in the same pane (`chat/outgoing.rs`).

## 3. Command, acknowledgement and delivery

One command's path, as both halves implement it:

| Stage | Client (`spaceport-chat-core`) | Program (`spaceport-acp`) |
| --- | --- | --- |
| Compose | `Session::submit` assigns a `CommandId`, refuses a read-only or unsynced session, caps `MAX_PENDING` | — |
| Queue | `Stage::Queued`, in memory only | — |
| Write | `resend` returns queued commands and marks them `Stage::Writing`; the link's writer reports `WriteOutcome::Written` or `Uncertain` | `Input::Command` on one `ConnId` |
| Dedupe | — | `handled: VecDeque<(CommandId, Option<Rejection>)>`, `HANDLED = 256`; a resent id is acknowledged again without running twice |
| Answer | `Ack { id, rejected }` clears the pending entry and reports a `Delivery` for it; a refusal becomes `Refusal::Remote` | `ack()` after the command ran or was refused |

Consequences worth stating because they are easy to get wrong:

- A `CommandId` is client memory, not backend idempotency. The dedupe cache is
  bounded, so a resend after 256 further commands could run twice; the client's
  own rule is what prevents that, by never resending a command whose frame was
  written (`Stage::AwaitingAck` becomes an uncertainty notice, not a resend).
  `spaceport-acp/src/session/tests/lost_reply.rs` pins both halves: a prompt
  refused before it is sent writes nothing to the agent, and one written once is
  asked for exactly once after its acknowledgement is lost, the dedupe history
  evicts its id and the client reconnects. The window's half, the kept payload
  and the untouched newer draft, is
  `spaceport-gpui/src/chat/tests/attachment_delivery.rs`.
- `Session::take_concluded` reports each command whose delivery settled, as a
  `Delivery`: `Accepted` (the program answered), `Refused(Refusal)` (it said no,
  or the conversation changed), or `Uncertain` (the write may have arrived).
  `chat/outgoing.rs::Outbox` holds a submitted prompt's exact words, files,
  `CommandId`, conversation epoch and target against that record, so what the
  composer gave up on submit is never lost.
- A prompt that was refused or may have run keeps its payload until a person
  takes it back. Recalling its words from the composer's history restores its
  files too, and only from an empty draft; a draft of its own is never
  overwritten. Nothing is resent on its own, and a payload is only ever
  restored into the same target it was addressed to, never a replacement pane,
  program or host.
- Local refusals are distinct from the program's: `Refusal::DeliveryUnconfirmed`
  (the frame may have arrived), `Refusal::SessionChanged` (another epoch) and
  `Refusal::Remote(Rejection)` (the program said no). Only the last is the
  program's decision.
- An acknowledgement for an unknown id changes nothing on the client
  (`acknowledgements_correlate_and_can_arrive_before_the_writer_receipt`), and
  `Rejection::UnknownPermission` is not shown as a refusal: another client may
  have answered that question first.
- The program answers even a command it does not know
  (`Input::Unsupported` → `Rejection::Unsupported`), so a newer client cannot
  hang waiting for an answer.

## 4. Provider write

- A prompt is one `session/prompt` request naming the open `wire::SessionId` and
  the text block plus each attachment's block
  (`crates/spaceport-acp/src/session/commands.rs::send_prompt`). Only a request
  that the outbox accepted is reported for the pane and starts a `Turn`.
- Cancel is `session/cancel`, a notification: there is no id to correlate, so
  the client's `Command::Cancel` is acknowledged once the program accepted the
  notification, not when the agent stops.
- A setting or mode change is its own request (`session/set_mode`,
  `session/set_config_option`); an answer is a response to the pending
  permission request.
- The outbox is bounded (`rpc::OUTBOX = 1024` lines). A write that cannot be
  queued is `Error::AgentStalled` and fails the session rather than blocking:
  a provider that stopped reading is reported, never waited on.
- Starting the agent is the one wait that carries a deadline: the handshake,
  `session/new` and `session/load` each get `session/startup.rs::GRACE_MS`
  (20 s), and a running turn gets none — an agent that thinks for a long time
  is working, not stalled. A startup the agent never answers ends its
  generation: the session reports what was never answered and that what the
  agent received is unknown, keeps the prompts it accepted, and forgets the
  unanswered request, so an answer arriving later changes nothing. Nothing is
  restarted by itself and nothing is replayed. A chat that can start its agent
  again does so on the next prompt, continuing the session it had open when it
  opened one; a headless chat names each prompt the stall left waiting.
- A starting agent is the chat's alone: `app.rs::Starter::start` stops the
  process it replaces before spawning the next one, so an agent that never
  answered never runs beside its replacement. Each started process is numbered
  (`app.rs::Current`), and what a process still writes to its own pipes, or
  reports as it exits, is dropped once a later process holds the chat — the
  session never hears the replaced one as the one now running.

## 5. Projection and cursor

- Every change is applied to the program's own transcript first, then appended
  to a bounded log (`LOG = 8192` changes, `LOG_BYTES = 32 MiB`) with
  `seq += 1`, then offered to each subscriber with `try_send`
  (`Session::emit`).
- A subscriber that cannot take the change is dropped, and the change is
  `Change::Clients { count }`. Its connection closes and it reconnects with its
  cursor, which is the only recovery path; nothing buffers for a slow client.
- A client applies a change only if it follows its cursor
  (`Replica::follow`). A gap, a repeated change or one that does not fit is not
  applied: the client keeps what it showed, forgets its position and asks for a
  snapshot next time (`Error::Stream`, `Error::Apply`, `replica.lose()`).
- A reconnect whose cursor the log still covers replays changes; otherwise the
  program sends a snapshot, which replaces the client's transcript whole.
- A cursor is also reconciled against the conversation generation: the program
  remembers the first change it makes in the generation it holds
  (`Session::generation_floor`), so a cursor from before it is answered with a
  snapshot of what the chat holds now rather than with the changes after it —
  including a cursor at the last change of the generation before. The
  transcript above the boundary stays, so a client that resyncs keeps the
  conversation it showed.

## 6. Queues and bounds

| Bound | Value | Source |
| --- | --- | --- |
| Prompts waiting for the turn | 32 prompts, 1 MiB of text | `session/commands.rs::MAX_QUEUED`, `MAX_QUEUED_TEXT` |
| Client commands awaiting acknowledgement | 32 | `spaceport-chat-core::MAX_PENDING` |
| Commands queued for the link's writer | 64 | `link::MAX_COMMANDS` |
| Messages the link holds before giving the connection up | 1024 | `spaceport-chat-core::MAX_EVENTS` |
| Messages polled per tick | 512 | `chat/chats.rs::POLL_BUDGET` |
| Lines the program may queue for the agent | 1024 | `rpc::OUTBOX` |
| Prompt size | 256 KiB | `wire::MAX_PROMPT_SIZE` |
| Unanswered prompt payloads kept per chat | 8 | `chat/outgoing.rs::MAX_UNANSWERED` |
| Chats whose left-behind drafts and payloads are kept | 16 | `chat/chats.rs::MAX_RETAINED` |
| Attachments per prompt | 10 | `model::MAX_ATTACHMENTS` |
| Transcript entries / text / media | 2000 / 2 MiB / 8 MiB | `session::MAX_ENTRIES`, `MAX_TRANSCRIPT_TEXT`, `MAX_TRANSCRIPT_MEDIA` |

The queued prompts of a chat are part of the transcript (`Transcript::queued`),
so they are runtime-owned: they live in the program, appear in every snapshot,
and are dropped with a warning naming each one if the session cannot send them
(`Session::drop_queue`).

Performance is budgeted separately, because a bound says what a queue may hold
and not what a path may cost: the measured baseline and the chat budgets live in
[`evidence/acp-c0c-baseline.md`](../evidence/acp-c0c-baseline.md), and
`just test-chat-perf` asserts them. Nothing in ordinary CI enters a wall-clock
gate.

## 7. Questions and approvals

- A question is an ACP `session/request_permission`; anything else an agent asks
  is answered `method_not_found`, because the program advertises no file system,
  terminal or elicitation support.
- The program assigns `PermissionId(u64)`, records the accepted option ids
  (`Asked`), and shows `Change::PermissionAsked` with a title and the options as
  ACP kinds. An answer naming an unknown id or option is refused
  (`Rejection::UnknownPermission`, `Rejection::UnknownOption`).
- Auto-accept answers the waiting requests with their allow option and keeps
  answering new ones. An option the adapter marks `herdr.manual`
  (`harness/out.rs::MANUAL`) is never chosen by auto-accept: questions, extra
  grants and broader scopes wait for a person.
- Withdrawing a question resolves it as cancelled (`resolve(.., None)`) and tells
  the agent; closing the session clears every open question.
- Identity discipline: an answer names the program's `PermissionId`, which is
  program-local. Two clients attached to one conversation see one question and
  race to answer it; the program accepts the first answer and refuses the second
  with `UnknownPermission`, which the client does not show as an error. There is
  no local approval cache to drift from that.
- A conversation that restarts — a reset in place, or another process
  continuing the session (`session/generation.rs::next_generation`) — withdraws
  what the earlier one left in flight. An approval it was asked is answered
  cancelled once and leaves every client's transcript, so a `Command::Answer`
  composed for the old conversation is refused `UnknownPermission` and no
  second response reaches the agent. A setting change the earlier generation
  never answered is forgotten rather than applied to the session that replaced
  it. The running turn's own request stays, because its answer is what ends it.

## 8. Attachments

- `Attachment { path }` must be an absolute path to a regular file
  (`files::readable`) or the prompt is refused `Rejection::UnknownFile`. Files
  are read when the prompt goes out, bounded: an image up to
  `MAX_IMAGE_DATA / 4 * 3` bytes, text up to 256 KiB, anything else a link.
- What an attachment becomes depends on the handshake's
  `agentCapabilities.promptCapabilities` (`files::Accepts { embedded, image }`):
  an image as an image block, a text file as embedded text, a file the agent
  cannot embed as a resource link. A file that cannot be read at send time
  becomes a link rather than failing the turn.
- The transcript shows the text, then one line per file marked `ATTACHED`
  (`"📎 "` in `model.rs`) with the file's name, then the pictures, so a client
  that only sees changes never needs the file itself.

## 9. Reconnection and history

- The GUI keeps one connection per pane (`ChatPane::phase`). It reconnects with
  its cursor and backs off from 250 ms to 5 s (`chat/chats.rs`); a desynced
  stream reconnects at once for a snapshot. A permanent error never reconnects,
  and after `MAX_FAILURES = 3` failures in a row the pane is no longer available
  and shows its terminal again.
- A greeting alone does not prove the epoch: the client only becomes `live()`
  once a snapshot or change arrives (`Session::live`), and only then resends.
- Continuing a session: an ACP agent replays its own history on
  `session/load`. Claude and Codex keep their transcript in their own logs and
  send none of it, so the program reads that one session's log itself
  (`spaceport-acp/src/history.rs`, `app.rs::native_history`) and seeds the
  transcript with `Config::history`. pi's continued session (`--session`) is not
  read this way, so a continued pi chat starts from what the agent sends.

## 10. Open decision: disconnected composition against SP-013

SP-013 forbids an offline mutation queue: "after disconnection, disable backend
mutations"; "reconnection starts from a fresh authoritative snapshot". The
shipped client does something narrower that still crosses that line:

- A prompt submitted while no connection carries the client stays in
  `Session::pending` in memory and goes out on the next connection that
  confirms the same epoch (`chat-core session::submit`/`resend`;
  `ChatPane::send`, whose comment says so).
- It is not a persistent queue: nothing is written to disk, and the draft dies
  with the pane or the process. It never replays a frame that was written, and
  it is fenced by the epoch, so a command composed for a replaced conversation is
  refused (`Refusal::SessionChanged`) rather than delivered.

Neither reading is free: deleting the behavior removes a journey users rely on,
and keeping it means SP-013's wording needs narrowing. Recorded, not decided:

| Option | Behavior | Cost |
| --- | --- | --- |
| A. Narrow SP-013 | Keep the in-memory, epoch-fenced composition queue; amend SP-013 to forbid persistent queues and offline reads only | Needs owner sign-off and a decision record; SP-013 text changes |
| B. Compose-inert while disconnected | `submit` refuses while not live and the composer keeps the text; the user sends again after reconnecting | Flips `a_command_sent_while_away_goes_out_on_reconnect`; the draft stays client-local, which is still within SP-013 |
| C. Explicit resend | Keep the queue, but only send it after the person confirms on reconnect | New UI state and string work; also flips that test's default path |

Both existing tests are kept as evidence of today's behavior and must not be
flipped without the owner's decision:

- `crates/spaceport-gpui/src/chat/tests/chats.rs::a_command_sent_while_away_goes_out_on_reconnect`
  (current: the command goes out).
- `crates/spaceport-acp/src/session/tests/contract.rs::a_prompt_kept_across_a_disconnect_goes_out_whole_once`
  (current: the whole payload crosses once, under the same epoch).

Already-accepted work stays runtime-owned either way: prompts in
`Transcript::queued`, a running turn and open questions belong to the program and
survive the client detaching. `a_prompt_composed_for_an_older_conversation_is_refused`
pins the other half: nothing composed for one epoch is delivered to another.

## 11. Capability matrix

Source-observed only. "Unknown" means no source or test in this repository
establishes the claim.

| Capability | Claude (native `claude` stream-json) | Codex (native `codex app-server`) | pi (native `pi --mode rpc`) | Native ACP fixture |
| --- | --- | --- | --- | --- |
| Question types | `can_use_tool` control requests; a question tool's `questions[]`, each of its choices, several choices or text | `item/commandExecution`, `item/fileChange`, `item/permissions` approval requests; `item/tool/requestUserInput`, each of its `questions[]` choices | Extension `select` and `confirm` dialogs; free-text dialog input is cancelled | Any `session/request_permission` |
| Options offered | Yes / always (when Claude suggests a rule) / no; a question is the shared model's form, not an option | Accept / accept-for-session / decline; a question is the shared model's form, not an option | Dialog options, or yes / no; unknown dialog methods are cancelled | Whatever the fixture sends |
| Approvals beyond per-call | Permission modes `default`, `acceptEdits`, `plan`, `bypassPermissions` | Presets `read-only`, `auto`, `full-access` | None of its own: only extension questions | `Command::SetAutoAccept` |
| Attachments | Text, image, embedded text file, `@path` link | Text, image (data URL), embedded text file, `mention` link | Text, image (bounded by the program's own extension), embedded text file, `@path` link | Text, image, embedded text, link |
| Models and settings | Models and effort levels from the `initialize` handshake | Models and reasoning efforts from `model/list` | Models from `get_available_models`, plus thinking level | Whatever the fixture advertises |
| Modes list | Four permission modes | Three approval presets | Not offered | Whatever the fixture sends |
| Cancel | `interrupt` control | `turn/interrupt` | `abort` command | `session/cancel` |
| Resume | `--resume <id>` | `thread/resume` | `--session <id>` | `session/load` |
| History when resumed | Read from Claude's own log | Read from Codex's own log | Not read here: unknown | Replayed by the agent on `session/load` |
| Replay of streamed text after reconnect | Client-side: cached changes or a snapshot | Same | Same | Same |

A question is answered only on the Anthropic SDK control pipe and OpenAI's
experimental app-server request, in each provider's own response shape: Claude's
`answers` keyed by question text, and Codex's `answers` keyed by question id. A
question of a kind the shared model does not carry (`number`, a secret, a
free-form answer beside Codex's choices) is refused rather than shown as
something else.

Not claimed: parity between the three native adapters and the ACP path, any
approval option a provider does not send, and any resume behavior the provider
does not document. Claude and Codex speak unpublished shapes (Anthropic's SDK
control messages, OpenAI's experimental app server), so an unknown message kind
is skipped rather than failing the chat, and `--acp` keeps the ACP adapter
available for each.

## 12. Deterministic harness

`crates/spaceport-acp/src/session/tests.rs` holds the scripted conversation,
`session/tests/contract.rs` the journeys and `session/tests/generations.rs` the
startup bound and the conversation generations it changes. No socket, process,
personal session or sleep: a bounded `crossbeam_channel` stands in for the
provider's pipes, and the client half is the real `spaceport_chat_core::session::Session`.

| Knob | Stands for |
| --- | --- |
| `Harness::stop_reading` | The provider's input pipe gone (a full queue is `tests/flow.rs::a_stalled_agent_fails_the_session_instead_of_blocking`) |
| `Harness::agent_read_failed` | The provider's output unreadable |
| `Harness::subscribe_bounded(.., capacity)` | A client with little room to fall behind |
| `Harness::connect` / `Client::{pump, outbox, send, write, lost, reconnect}` | One GUI link, including a lost acknowledgement |
| A second `ready()` | A new program session, so a new epoch and a new provider session |

| Journey | Test | Behavior it pins |
| --- | --- | --- |
| Refusal | `a_refused_prompt_crosses_whole_and_keeps_its_identity` | The whole payload crosses, the ack names the command id, no provider write |
| Lost ack | `a_lost_acknowledgement_is_uncertain_and_never_replayed` | Uncertain, never resent, the provider ran it once |
| Provider read failure | `a_provider_read_failure_ends_the_turn_and_withdraws_its_question` | Failed status, question withdrawn, next prompt refused `NotReady` |
| Provider write failure | `a_provider_write_failure_fails_the_session_and_answers_the_command` | Failed status instead of a wait; the command is answered `AgentUnavailable` |
| Authentication | `an_authentication_failure_explains_the_sign_in_and_refuses_prompts` | Sign-in wording, prompts refused, nothing sent |
| Stale epoch | `a_prompt_composed_for_an_older_conversation_is_refused` | `SessionChanged`, nothing crosses |
| Disconnect | `a_prompt_kept_across_a_disconnect_goes_out_whole_once` | Whole payload once, same epoch (see §10) |
| Two clients, large stream | `a_client_too_far_behind_is_dropped_and_catches_up` | Dropped subscriber, cursor replay, no duplicate card |
| Startup never answered | `an_unanswered_handshake_is_reported_and_leaves_the_queue_for_the_next_prompt` | Stalled startup named, prompts kept, nothing restarted |
| Startup answered late | `an_answer_to_a_handshake_the_session_gave_up_on_changes_nothing` | No session opened, nothing replayed |
| Turn never bounded | `a_running_turn_is_never_bounded` | A deadline reaches a working turn and changes nothing |
| Retry after a stall | `a_stalled_start_goes_out_once_when_the_next_prompt_starts_the_agent_again` | Next prompt starts it, each queued prompt once |
| Session it continues | `an_unanswered_session_load_is_reported_and_the_next_prompt_continues_it` | The load it never answered lands nowhere; the retry continues its session |
| Cursor from before a restart | `a_client_that_was_away_when_the_conversation_restarted_is_given_a_snapshot` | A snapshot, and the conversation above kept once |
| Cursor past a restart | `a_client_that_kept_up_through_a_restart_is_replayed_not_snapshotted` | Changes, not a snapshot |
| Cursor at the boundary | `a_client_at_the_last_change_before_the_conversation_restarted_is_given_a_snapshot` | A snapshot, not a replay of the generation before it |
| Snapshot applied late | `a_snapshot_applied_after_the_conversation_restarted_still_reconciles` | The stream after it reconciles the held conversation |
| Late approval | `an_approval_asked_before_the_conversation_restarted_is_withdrawn_and_refused` | Cancelled once, refused `UnknownPermission`, no second answer |
| Stale settings change | `a_setting_change_the_earlier_generation_never_answered_changes_nothing` | The old session's answer is not applied to the new one |
| Two clients across a restart | `two_clients_see_one_conversation_across_a_restart` | Both transcripts equal, the prompt sent once |

Traces stay synthetic: fixtures use invented pane ids, agent names, prompts and
session ids. A new journey belongs in `contract.rs`, and a fault that must not
recur in `fault_matrix.rs`, because a trace of a real session is not a fixture.

## 13. Open questions

1. Which owner signs off §10, and with which option? Until then both tests stay.
2. Runtime CLI versions for Claude, Codex and pi, and their schema revisions, are
   not recorded in this repository (§1).
3. pi's continued-session history and Codex's resumed-thread replay are unproven
   from source here; a real-agent run on an isolated fixture is what would decide
   them.
4. Mobile chat stays gated (#329) and is out of scope for this contract; it
   reuses these wire types only if that issue reopens.
