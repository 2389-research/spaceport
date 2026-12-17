# A39 bounded inspection — Core catalog path (partial, Core leg)

Session `P2` (private Core). This is a partial attestation: the bounded-listing
assertions and the Core catalog/status path ran, but the row's
`spaceport processes --json` capture over a large fixture session did not, and
that subcommand asks the Herdr 1 CLI, not Core. The Core leg stays `not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` for `P2-a`; the two bounded-listing suites select no daemon at all |
| Commands | `P2-a`: `HERDR_CORE_TEST_BINARY=… cargo test --locked -p spaceport-core-client live -- --ignored --nocapture`; bounded listing: `cargo test --locked -p spaceport-gpui --bin spaceport -- processes:: listening_ports:: port_forward::tests`; Core pane processes: the same `cargo test` with `core_terminals::tests::pane_processes` |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | `P2-a` uses its own `tempfile` sandbox under `/tmp` (`hc*`); the two listing suites start no daemon and spawn only their own fixture children (`/bin/sh` stand-ins for `ssh -N`, and `sleep`), which they reap |
| Logs | [`logs/P2a-core-client-live.log`](logs/P2a-core-client-live.log), [`logs/A39-bounded-inspection.log`](logs/A39-bounded-inspection.log), [`logs/A39-core-pane-processes.log`](logs/A39-core-pane-processes.log) |

## Result

`P2-a` **18 passed, 0 failed**; the bounded listing suite **102 passed, 0
failed**; the Core pane-processes suite **5 passed, 0 failed**. The assertions
that speak to "bounded with its coverage stated":

- `the_row_limit_still_counts_hidden_processes_in_the_totals` — at
  `ROW_LIMIT = 200` (`crates/spaceport-gpui/src/processes.rs:45`) the listing
  keeps exactly the limit's rows, reports the **hidden count** (37) beside them,
  and the CPU/memory totals still include the hidden processes. Coverage is
  stated rather than silently dropped.
- `process_text_is_bounded_and_has_no_control_characters` — a command string is
  cut to `COMMAND_LIMIT = 512` and an escape sequence plus a newline are
  replaced, so a hostile process name cannot inject terminal control.
- `a_core_pid_lists_its_own_tree_and_kills_nothing_outside_it` — the Core
  source (`Source::Core { root, foreground, terminal }`) roots the tree at the
  pid Core reported and refuses to kill the root or a process outside it
  (`Refusal::Root`, `Refusal::Elsewhere`), with both children still running.
- The Core catalog/status path (`P2-a`'s
  `reported_status_and_unreported_process_are_distinct`) reads only
  `terminal.list` and `terminal.get` metadata — `terminal_get` is a single typed
  `terminal.get` call (`crates/spaceport-core-client/src/connection.rs:442`) and
  the listing carries no surface cells or transcript bytes.

## What this record does not prove

- **No `spaceport processes --json` capture**, and no large fixture session.
  `spaceport processes` asks the `herdr` CLI (`docs/cli.md`, "processes [--pane
  ID]"), so that capture needs a Herdr 1 daemon and a pane with a large process
  tree — a session `P1` prerequisite, not a Core one.
- **No model/embedding/summariser call on the default path** is shown by
  absence of such a call in `crates/spaceport-gpui/src/processes.rs` and its
  `processes/` modules (sysinfo only), which is a source reading, not a test.
- The `status --json` `core_catalog` slice already recorded in
  [`t09-core-catalog-status.md`](../t09-core-catalog-status.md) was not re-run;
  it notes its own gap of "no native CLI run or large-session budget
  measurement".
