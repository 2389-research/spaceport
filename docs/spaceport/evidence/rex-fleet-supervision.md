# Rex P1 · fleet supervision across connected servers · 2026-12-21

**The Agents view and `spaceport rex agents` now carry the process fields a
status report sends, keep every reported terminal as a row, show what a report
says it is doing, open the exact terminal from an attention event in one
action, and search reports and hosts across the fleet.**
Part of [#1049](https://github.com/2389-research/spaceport/issues/1049) (card
`g1049`), RX07/RX08 supervision state. No new Rex mutations were added and the
attached g1253 files were not touched.

## Pinned inputs

| Input | Value |
| --- | --- |
| Base | `origin/main` at `d12c887c4e` (`Merge pull request #1530 from 2389-research/refactor/1515-port-forward-slice`) |
| Branch | `feat/1049-rex-supervise` |
| Worktree | `/Users/clint/code/spaceport/.worktrees/1049-rex-supervise` |
| Date | 2026-12-21 (UTC) |
| Machine | Darwin 24.6.0, arm64 (Apple Silicon) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)` |
| Rex server | none. No Rex server, disposable socket, tunnel or native window was started; every check is in-process or fixture-driven |
| Platform | macOS only in this run; Linux, Windows and the full `just ci` are deferred to CI |

## Mockup

Published design mockup (before/after, interactive filters and inbox rows):

- Slug: `spaceport-rex-fleet-supervision`
- URL: <https://artifacts.folk-fujita.ts.net/a/spaceport-rex-fleet-supervision>
- Read back with `curl -fsS`: HTTP 200, 23125 bytes rendered.

The page is a design rendering of the existing sidebar and CLI shapes, not a
capture from a running native window (no disposable Rex server or live native
session was available).

## What changed

| File | Change |
| --- | --- |
| `crates/spaceport-rex-client/src/lib.rs` | `Record` keeps `app`, `owner {name, pid}`, `progress` and a bounded `Unknown` map (8 fields, 64-character keys, 256 bytes each; extra fields drop, the known record still decodes) |
| `crates/spaceport-rex-client/src/events.rs` | box the `Record` inside the event `Change` variant so the larger record stays small in the event enum |
| `crates/spaceport-rex-client/src/tests/roster.rs` | fixtures for process/owner/progress/unknown preservation and the unknown-field bounds |
| `crates/spaceport-gpui/src/rex/fleet.rs` | `Report` carries `app`/`owner`/`progress`/`unknown`, activity helpers, `Filter`/`StateFilter`, and `rex.fleet.v2` |
| `crates/spaceport-gpui/src/rex.rs` | `Row::matches` covers report text, state word, IDs, app and owner; `Row::activity` names the most urgent report that says what the terminal is doing |
| `crates/spaceport-gpui/src/sidebar/render/rex.rs` | every terminal with a state is an agent row, including one naming no program; the row shows the report title/reason in the pane slot |
| `crates/spaceport-gpui/src/sidebar/render/inbox.rs` | clicking an unread event row opens its exact pane via `select_rex_device_pane` (`target` empty → window surface); acknowledge and snooze stop propagation and stay separate |
| `crates/spaceport-gpui/src/sidebar/search.rs` | search matches report reason/kind/title/ID, app/owner, state word, host and native IDs; every matching terminal in a workspace is a hit; a workspace label still keeps one hit |
| `crates/spaceport-gpui/src/control/client/rex.rs` | `rex agents` text prints root activity, report title/reason, app, owner and progress; JSON carries the same rows; filters apply to the same answer |
| `crates/spaceport-gpui/src/cli/control.rs`, `cli/control/rex.rs`, `cli/control/rex.rs` `REX_USAGE`, `control/client.rs` | `rex agents [QUERY] [--state STATE] [--target TARGET]` parsing, help and dispatch |
| `crates/spaceport-gpui/src/control/server/rex.rs` | a named `rex focus` target the app does not hold is `not_found` ("No Rex device has that target") on the samples path too |
| Tests | `rex/fleet/tests.rs`, `rex/attention/tests/dedup.rs`, `sidebar/layout_tests/rex.rs`, `sidebar/layout_tests/rex_inbox.rs`, `sidebar/search/tests/rex.rs`, `control/client/tests/rex_agents.rs`, `control/client/tests/family_help.txt`, `control/client/tests/wire.rs`, `control/server/tests/rex.rs`, `control/server/tests/rex_attention.rs`, `control/server/tests/rex_watch.rs`, `cli/tests/control_commands.rs` |
| Docs | `docs/cli.md`, `skills/spaceport/SKILL.md`, `docs/spaceport/docs/09-rex-contract.md`, `docs/spaceport/docs/11-rex-runtime-interfaces.md` |

## Decisions

1. **Stable server-scoped agent ID.** An agent is identified by the composite
   `(device target, session_id, block_id)`; no separate `id` field is added. A
   report's hierarchical `id` path names its parent (`build/approve` is a child
   of `build`). This is documented in `docs/cli.md`, the `Agent` type and the
   runtime interface identity table.
2. **Schema bump.** Adding `app`, `owner`, `progress` and `unknown` to a report
   changes the fleet document shape, so the fleet schema is `rex.fleet.v2` and
   the watch line that carries the same agent rows is `rex.change.v2`. The
   control protocol version stays 54: request and response variants did not
   change, and a `Response::Rex` reply is already a JSON value.
3. **CLI filters stay local.** `--state` and `--target` are applied in the CLI
   process to the same read-only `rex agents` answer the app already returns,
   as `QUERY` was. `RexOp::Agents {}` and the protocol are unchanged; the text
   and JSON both show the filtered rows, and a state filter drops a device left
   with no matching agent. `--state` takes `blocked`, `error`, `working`, `done`,
   `idle`, `unknown` or `no-report`, keeping a terminal with no report apart
   from a reported unknown.
4. **Process, connection and agent state stay independent.** `app`, `owner`
   `{name, pid}` and `progress` travel beside a report's state as their own
   data; a process owner never selects or changes an agent's state, a stale
   connection keeps its rows, and the timeout/reconnect rules are unchanged.
5. **Unknown data is data.** Unknown record fields are kept in a bounded
   `Unknown` map (at most 8 fields, 64-character keys, 256 serialized bytes each;
   extra fields drop while the known record still decodes), preserved in the
   roster serialization and the fleet report, never printed as terminal text and
   never read as instructions. Rex revision 31 does not report a task, project
   or working directory; those stay unknown rather than being invented from
   screen text.
6. **Missing focus targets are named.** On the non-preview samples path,
   `rex focus --target` names a target the app does not hold and returns
   `not_found` with "No Rex device has that target" instead of falling through
   to "unavailable".

## Checks run (verbatim)

```
$ cargo test --locked -p spaceport-rex-client --lib
running 223 tests
test result: ok. 217 passed; 0 failed; 6 ignored; 0 measured; 0 filtered out; finished in 1.21s

$ cargo test --locked -p spaceport-rex-runtime --lib
test result: ok. 76 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo test --locked -p spaceport-control-protocol
test result: ok. 115 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.16s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo test --locked -p spaceport-gpui --bin spaceport -- rex:: sidebar::layout_tests::rex:: sidebar::layout_tests::rex_inbox:: control::client::tests::rex_agents control::client::tests::rex_attention control::server::tests::rex_watch control::server::tests::rex_attention
test result: ok. 381 passed; 0 failed; 0 ignored; 0 measured; 5229 filtered out; finished in 1.42s

$ cargo test --locked -p spaceport-gpui --test cli
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.95s

$ cargo clippy --locked -p spaceport-rex-client -p spaceport-gpui -p spaceport-control-protocol --all-targets -- -D warnings
Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.08s

$ just check-spec
Ran 54 tests in 1.499s
OK
... "result": "passed", "acceptance": 87, "tasks": 23, "decisions": 82 ...

$ just check-file-size
All source files are within 1000 lines.

$ just check-sorted
All keep-sorted regions are sorted.

$ just check-conventions
CONVENTIONS-OK

$ just check-i18n
2650 messages in 122 files are valid and used.

$ cargo fmt --all -- --check
FMT-CLEAN
```

## Not run / limits

- `docs/spaceport/tools/probe-rex-macos.sh` (any mode) and `probe-rex-ssh.sh`
  need a disposable Rex server and authorized Linux fixture; no Rex server was
  started here. New `app`/`owner`/`progress`/`unknown` fields were verified
  against captured revision 31 fixtures, not a live status response.
- Live GUI/Settings and `live_gui` ignored tests, Linux/Windows builds, and the
  full `just ci` are deferred to CI.
- No native window capture was possible; the artifact mockup is a design
  rendering with before/after panels.
- The fleet/attention restart tests are in-process (`Monitor::publish` under a
  fresh instance and inbox history), not an end-to-end app restart.
- The stable composite agent ID is documented rather than added as a JSON field;
  a reader must combine the device `target` with `session_id` and `block_id`.
- `rex.fleet.v2` / `rex.change.v2` is a schema declaration bump for external
  readers; the CLI and app ship as one binary and read the new shape together.
