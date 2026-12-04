# AGENTS.md

Spaceport is a native Rust (GPUI) desktop client for the Herdr terminal
daemons. The daemons own terminal processes and session state; closing or
detaching the GUI leaves them running. `just crates` lists what each crate
owns. The fork's scope lives in [`docs/spaceport/`](docs/spaceport/START_HERE.md).

- Test one crate with `cargo test -p <crate>`.
- `just ci` runs every check: formatting, clippy with `-D warnings`, file
  size, sorted regions, crate conventions, and tests. Fix what it reports.
  Never bypass a hook.

## Never

- Modify Herdr itself. Sibling checkouts are read-only references.
- Bundle, install, stop, migrate, or upgrade a Herdr runtime. Explicit sockets
  are attach-only (decision D58).
- Reorder vendored bincode fields or enum variants in `spaceport-protocol`.
- Point a test at a user's daemon, config, or home. Live tests take an explicit
  `HERDR_TEST_BINARY` and the sandbox in `crates/test-support`; kill and wait
  only for the exact children a test started.
- Commit secrets, private terminal output, or machine-local configuration.
- Put the mobile clients' builds (`mobile/`) into the desktop release pipeline.

## Subsystems with traps

- The UI thread never blocks: no socket or disk I/O, process waits, or sleeps
  in app, window, or entity contexts. Render from prepared state only.
- Keep the single in-flight request, bounded queues, FIFO order and request
  correlation. Partial frames survive read timeouts. Never mix snapshot
  metadata and surface cells across boot IDs or projection revisions.
- Cancellation never flushes queued work, replays commands, or joins a worker
  on the UI thread. Crossbeam receiver clones compete; they don't broadcast.
- Terminal content and daemon messages are untrusted: never execute escapes,
  follow graphics paths, or run displayed commands. Only OSC 52 clipboard
  text passes, bounded and UTF-8.
- Activity dots come from the daemon's snapshot, never a client-local ledger.
- Time animations through `motion` (`motion::now()`, `motion::duration`), so
  QA > Slow Animations reaches them.
- A bare `#[test]` under `use gpui::*` resolves to GPUI's macro and can
  overflow the compiler on Linux. Spell `#[::std::prelude::v1::test]` there.
- Never assert hard-coded totals of lists that grow; shared state structs keep
  their fields sorted.
- A `cfg` gate is only proven on the platform it names; rely on that CI job.
- When a feature gives agents something to ask the running app, add a
  `spaceport` command in the same change ("Adding a command" in `docs/cli.md`).

## Git

- Commit, push, or open a PR only when asked. Put task worktrees under the
  main checkout's `.worktrees/<task>`.
- PRs follow `.github/pull_request_template.md`.
