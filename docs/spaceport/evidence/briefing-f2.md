# Briefing F2 — desktop correlated answer delivery evidence (#755)

Date: 2026-12-16. Worktree: `.worktrees/755-briefing-f2`, branch
`feat/755-briefing-f2`, based on `origin/main` `ff837f8865`.

The desktop question form now enters the review stage before it writes. A typed
answer, decline or cancel records a `briefing_confirmation::Confirmation` from
the chat's own session facts, confirms once, hands the answer to
`spaceport_chat_core::briefing_delivery::Answers`, and draws the settled
`Delivery` through `render_chat_delivery`. The dead-code allowances on
`Review`, `handoff`, `reviewed`, `receipts`, `stage`, the review panel and the
delivery result were removed; production code now calls them.

## Production identity and the authority gap

The review checks the identity the app actually has:

- Host: the chat target's `Route` mapped through `identity::Host`.
- Place: for Herdr, the current daemon snapshot's `boot_id` and the pane id;
  for herdr-core, the pane's `TerminalId`.
- Provider conversation: the session id from `briefing_pending::Pending::read`
  over the transcript; the request itself is the same pending projection's
  `BriefingRequest`.
- Stream epoch: the session cursor epoch (`Session::since`).
- Connection generation: the chat pane's counted connection generation.
- Provider incarnation: for an observed CLI binding, its pid and `/proc` start
  ticks; for a chat program, the endpoint id the program session started with.

**Gap:** the window has no provider OS process id for a program it reached
through an endpoint (`Source::Program`). The endpoint id is the only honest
identity it holds there: a new program session starts with another endpoint,
and a reconnect to the same program keeps it. Observed bindings do have a real
process incarnation (`pid` plus `started_ticks`), but question forms only sync
for composer panes, which are program sources, so that branch is not exercised
by the desktop form today. No authority was invented or faked.

## Behavior verified

`review_send.rs` drives the real window and fake chat program:

1. `a_reviewed_answer_is_written_once_after_its_confirmation` — Submit enters
   the review, nothing is handed over before Confirm, Confirm sends exactly one
   `AnswerQuestion` command, the session has no queued copy afterward, and the
   accepted result renders as `chat-delivery-0-accepted`.
2. `a_lost_acknowledgement_becomes_uncertain_and_is_never_retried` — the
   connection ends after a writer took the answer and before acknowledgement;
   the receipt is `Delivery::Uncertain`, `chat-delivery-0-uncertain` renders,
   and the reconnected session has nothing queued or in flight.
3. `a_late_acknowledgement_clears_no_newer_draft` — after the uncertain answer
   the program resolves and re-asks the same id; the late acknowledgement of the
   old command leaves the newer draft, its review stage and its result area
   untouched.
4. `a_replaced_generation_refuses_the_confirmation` — a connection restart
   leaves the old review refused with the confirmation-generation message, the
   form editable again, nothing in flight and nothing queued.
5. `keyboard_enter_confirms_the_review_once` — the review panel keeps the
   card's focus handle, Enter confirms through the same path as the pointer and
   writes once; a second Enter while the answer is in flight queues nothing.
6. `keyboard_escape_returns_to_editing_with_the_draft` — Escape releases the
   review, returns the form and keeps the ticked choice and typed text.
7. `a_confirm_on_an_edited_draft_reports_it_as_stale` — a draft edited after
   review to an invalid form is reported as the stale review, not as a field
   the person must fix, and writes nothing.

Existing behavior kept: `question_forms` validation, disconnect editing,
draft retention, delivery result and receipt tests all pass. One deliberate
case changed: a question holding an unsupported field now refuses every action
(Submit, Decline, Cancel), matching the core delivery's refusal of any answer
to an unshowable form; the window copy no longer invites a decline this client
cannot deliver. A draft whose edit count is spent also cannot be reviewed and
so sends nothing.

## Checks run

Run from the worktree root, verbatim:

- `cargo test --locked -p spaceport-chat-core` → 340 passed, 0 failed; doc-tests
  0 passed.
- `cargo test --locked -p spaceport-gpui --bin spaceport -- chat::tests::question_forms`
  → 94 passed, 0 failed, 5267 filtered out.
- `cargo test --locked -p spaceport-gpui --bin spaceport -- chat::` → 699
  passed, 0 failed, 4662 filtered out.
- `just check-file-size && just check-conventions && just check-sorted && just format-check`
  → all passed; `All source files are within 1000 lines`, conventions and
  keep-sorted tests passed, `cargo fmt --all -- --check` clean.
- `just check-i18n` → `2594 messages in 120 files are valid and used.`
- `cargo clippy --locked -p spaceport-chat-core -p spaceport-gpui --all-targets -- -D warnings`
  → finished clean.

## Not run (deferred to CI or opt-in)

- `just ci` and the full workspace test suite.
- Windows and Linux platform jobs.
- Native `live_gui` / `--features integration-test` opt-in legs.
- A reviewed mockup and fresh native before/after captures: the review panel,
  its confirmation copy and the delivery-result panel already existed and had
  their own tests and native captures from the prior slices; this change wires
  them into the form. A visible copy adjustment to the unsupported-field notice
  was made to match the already-shipped core refusal.
