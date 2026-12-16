# AGENTS.md

Spaceport is a native GPUI client of Herdr 1 and herdr-core (Herdr 2), not a
TUI wrapper. The daemons own terminal processes and session state; closing or
detaching the GUI must leave them and their terminals running.

Run `just crates` for the architecture map (each crate's manifest
`description`), `just` for every recipe, and read the crate's own `//!` docs
before changing it. The fork's scope and task graph live in
[`docs/spaceport/`](docs/spaceport/START_HERE.md); run its tools from there.

## Working loop

- Keep an explicit next-work queue. Do not end a turn with only a status
  summary or while CI or review is pending.
- When a PR waits on CI, advance an independent implementation, review, or
  native-proof item. Do not poll; use the wait that matches the event and
  work another lane meanwhile.
- If no item is ready, run a grooming pass over open PRs, board tasks,
  unresolved reviews, missing native evidence, and stale board rows, then
  start the best next item.
- End a turn only when the remaining work is genuinely blocked on an external
  event or complete. State the blocker and what was checked.

## Machine-checked rules

`just ci` runs these; CI runs them on code pull requests, though the checks job
is skipped or trimmed for most Markdown-only changes — a docs edit can still
fail one, as removing a recipe from `docs/just-operations.md` fails
`just check-just-operations`. Read the failure and fix the cause. Never bypass
a hook or widen an allowance to get past one.

- Formatting, clippy with `-D warnings` (no `unwrap`/`expect` in production,
  no `Command::new`, function complexity and length ceilings), no `unsafe`.
- `just check-file-size`: no source file past 1,000 lines. Split by
  responsibility in the same change.
- `just check-sorted`: `keep-sorted` regions. Never mark a list whose order is
  shown to users or is a wire contract.
- `just check-conventions`: crate descriptions, workspace dependency versions,
  GPUI only in the UI crates, error exports, no inline test bodies, no string
  errors, no sleeping tests.
- The `commit-msg` hook (`just hooks`): conventional subjects that become the
  release changelog verbatim, and no AI attribution lines. The hook is not part
  of `just ci`; run `just hooks` once per clone and `just check-commits` to
  check a branch by hand.

A needed `#[allow]` is scoped to one item, dated, and says why.

## Never

- Modify or patch Herdr. It belongs to another team; sibling checkouts are
  read-only references.
- Bundle, install, stop, migrate, or upgrade a Herdr runtime. Explicit sockets
  are attach-only (decision D58).
- Reorder vendored bincode fields or enum variants in `spaceport-protocol`.
  Their order is the wire format.
- Point a test at a user's daemon, config, or home. Live tests take an explicit
  `HERDR_TEST_BINARY` and the shared sandbox in `crates/test-support`; kill and
  wait only for the exact children a test started.
- Commit secrets, private terminal output, or machine-local configuration.
- Put the mobile clients' builds (`mobile/`) into the desktop release pipeline.

## Design judgment

- Keep changes small and aimed at the root cause. Preserve other agents' edits.
- Dependencies point from UI to client to protocol. Define a shared type once,
  in the lowest crate that needs it; never mirror an enum or convert through
  strings.
- Give a new feature's failures a `thiserror` enum named `Error` in the
  module's `error.rs`, and wrap it once in the crate's root `Error`
  (`Feature(#[from] feature::Error)`). Match variants, never error text.
  Keep sources with `#[from]`/`#[source]`; don't flatten them with `to_string()`.
- Use enums for closed alternatives. Parse strings at the boundary.
- Keep APIs narrow: private by default, `pub(crate)` only where needed.
- Never assert hard-coded totals of lists that grow; compare against the
  source list. Declare each item of a growing list once.
- Shared state structs keep their fields sorted. Run initializers with effects
  in a `let` before the struct literal.

## Threads, protocol, and the UI

- The UI thread never blocks: no socket or disk I/O, process waits, or sleeps
  in app, window, or entity contexts. Use the existing workers or the
  background executor. Render from prepared state only.
- Preserve the single in-flight request, bounded queues, FIFO order, bounded
  write batches, and request correlation. No Tokio (cargo-deny bans it).
- Partial frames must survive read timeouts. Never mix snapshot metadata and
  surface cells across boot IDs or projection revisions.
- Cancellation never flushes queued work, replays commands, or joins a worker
  on the UI thread. Don't add automatic reconnect or replay in passing.
- Crossbeam receiver clones compete for events; they are not broadcast.
- Terminal content and daemon messages are untrusted. Never execute escapes,
  follow graphics file paths, or run displayed commands. The one exception:
  OSC 52 clipboard text, bounded and UTF-8 only.
- Activity dots come from the daemon's snapshot, never a client-local ledger.
- Time animations through `motion` (`motion::now()`, `motion::duration`), so
  QA > Slow Animations reaches them. Animate both ways when motion helps.
- A bare `#[test]` under `use gpui::*` resolves to GPUI's macro, which can
  overflow the compiler on Linux. Spell `#[::std::prelude::v1::test]` there.

## Tests

- Add a regression test for changed behavior. Put a feature's tests in a new
  topic file under the module's `tests/` directory, starting `use super::*;`.
- Never wait on the wall clock. Complete on a signal (a join, a channel
  receive, an executor the test advances), with a timeout only to fail a
  stuck run.
- Test malformed inputs and limits, not only valid fixtures.
- A `cfg` gate is only proven on the platform it names; rely on that
  platform's CI job.
- Locally, run the quick checks for what you touched; leave `just ci`, other
  platforms, and release builds to CI. Report what ran and what was deferred.
  Never claim a check passed that did not run.

## Command line

When a feature adds something an agent could ask the running app for, add a
`spaceport` command in the same change; follow "Adding a command" in
`docs/cli.md`. Never duplicate the `herdr` CLI or skip a confirmation dialog.

## Mockups and artifacts

- Before building a visible UI change, publish an interactive mockup as an artifact.
  Copy fixes and small spacing or color adjustments can skip the mockup.
  New or moved controls, new states, and changes to layout or navigation need one.
- Capture the current screen from the running Spaceport client using disposable hosts,
  sessions, and sample terminal output where they appear. Show it beside the proposed design.
- Cover the clients and layouts the change affects. For example, show a mobile terminal
  toolbar on both phone and iPad when its controls wrap differently.
  Let reviewers try the relevant interactions, such as keyboard navigation on desktop or swiping on mobile.
- Include states that change the experience, such as a disconnected session or a long pane title.
- Link the mockup in the PR before merge and in the GitHub issue when one exists.
  For every visible change, include before-and-after captures from the native client as the
  [PR template](.github/pull_request_template.md) requires, even for edits that skip the mockup.
- Ask another person or agent to review the mockup. Approval is optional.
  If someone approves it, name them in the PR.
- If the implementation differs, add an addendum explaining what shipped and why.
  Keep addenda newest first above the original mockup and preserve the reviewed design.
- Share reader-facing documentation, visual changes, reviews, and reports through artifact links.
  Keep repository documentation and skill files canonical in Git.

## Git

- Commit, push, or open a PR only when asked. Never amend, force-push, or
  discard others' work without explicit permission.
- Put task worktrees under the main checkout's `.worktrees/<task>`.
- A user-visible change ships as `feat` or `fix`; `chore`, `ci`, `test` and
  friends never reach the release page. Put the why in the commit body. A
  breaking change is the exception: `type!:` or a `BREAKING CHANGE:` footer
  publishes under Changed, whatever the commit's type.
- Follow `.github/pull_request_template.md` for PRs: exact checks run,
  screenshots of visible changes, unticked manual QA. No AI attribution.
