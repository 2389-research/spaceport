# Rex P0 · the CLI read path answers without a window · 2026-12-21

**The five read commands now answer from state the run holds even when no Rex
surface was ever opened, and `Unsupported` (exit 8) means exactly one thing: Rex
is off in this run.**
Part of [#1046](https://github.com/2389-research/spaceport/issues/1046) ·
slice 4 · [#1549](https://github.com/2389-research/spaceport/issues/1549). Base
`d12c887c4e`; branch `feat/1549-rex-cli-windowless`. No Rex server, socket,
tunnel or native window was started: every check below is in-process.

## What was false before

A run with Rex on and nothing registered answered three of the five reads with
`Unsupported` — "Rex observation is disabled":

| Read | Before | Now |
| --- | --- | --- |
| `rex list` | answered from the catalog | unchanged |
| `rex agents` | `Unsupported` with an empty registry | the empty `rex.fleet.v2` document, exit 0, and one text line "No Rex device is connected" |
| `rex watch` | `Unsupported` with an empty registry | parks and wakes on the empty fleet; a reader with no cursor is answered by the first wake |
| `rex receipt` | `Unsupported` with no current device | `spaceport_rex_runtime::operation::Ledger::default().report()` — the runtime's own `receipt::none` |
| `rex doctor` | answered from the catalog | unchanged |
| `rex focus` | needs a window | unchanged: it still needs one |

`rex::informed` is now the one predicate all five share: the saved device
catalog global is present, or the fleet registry is non-empty. Only a run with
neither is off.

## The exit-code correction

`rex agents` on a connected-but-empty fleet was exit 8. It is now exit 0 with an
empty `devices` list, and `rex receipt` answers `none` rather than refusing.
This is deliberate, per §12 of the contract ("state the run already holds") and
#1049's "matching structured CLI results": exit 8 keeps its one meaning, Rex is
off in this run. A script that keys on 8 for "Rex off" is unaffected, because
that run still refuses; only a script that keyed on 8 for "Rex on, nothing
connected" sees the correction — which is the rename of a falsehood.

## The catalog walk

`rex list` (`Devices::report`) and `rex doctor` (`diagnose_at`) each walked the
saved catalog and the registry themselves, so one device's state or abilities
could differ between them. They now share one walk,
`crates/spaceport-gpui/src/rex/catalog.rs`: saved records in catalog order, then
registered devices the catalog does not hold, by target; `Proof` and the
`Ability` list are computed once per candidate. Contract §4 forbids the two
reads disagreeing about a device.

## Checks run

Run on the worktree branch, on this Linux development host (no Rex fixture):

| Command | Result |
| --- | --- |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- rex:: control::` | passed: 621 tests |
| `cargo test --locked -p spaceport-gpui --test cli` | passed: 34 tests |
| `cargo clippy --locked -p spaceport-gpui --all-targets -- -D warnings` | passed |
| `bash scripts/check-spec.sh` (`just check-spec`) | passed: 54 tool tests, package check passed |
| `cargo fmt` on the touched files | passed |

New tests:

| Test | What it pins |
| --- | --- |
| `control::server::tests::rex_windowless::a_run_with_rex_off_refuses_every_read` | Rex off refuses all five reads and `focus` |
| `…::a_run_with_rex_on_and_nothing_connected_answers_every_read` | `list` catalog, `agents` empty document, `watch` first wake, `receipt` none, `doctor` Unknown |
| `…::a_saved_device_answers_list_and_receipt_without_a_window` | `list` shows the saved device's state; `receipt` quotes its ledger |
| `…::two_devices_with_the_same_native_ids_keep_their_own_rows` | overlapping session/block IDs stay two devices, in `agents` and in `doctor` |
| `control::client::tests::rex_agents::an_empty_fleet_says_no_device_is_connected` | empty text output is one honest line, JSON still the empty fleet |

## Environment notes

Two host quirks affected how these checks ran here; neither is a code change,
and CI images carry the development packages, so neither applies there:

- Tests assume `umask 022`. `tempfile::tempdir()` under `umask 0002` makes a
  group-writable directory, which `rex::hosts`'s `check_directory` rightly
  refuses with `UnsafePath`. With `umask 022` the `rex::hosts` and
  `rex::restore` suites pass unchanged on this tree.
- `tests/cli.rs` spawns the built executable, which needs the development
  libraries this host has only as runtime objects. Linking used a local shim;
  the child processes were given `LD_LIBRARY_PATH` so the dynamic loader found
  them. Neither flag is committed.

Not run: the RX01/02/04/05/06/16 live legs (`not_run`, #1053's harness owns
them), the macOS and Windows CI lanes, and the supervisor/backoff executor,
which stays [#1047](https://github.com/2389-research/spaceport/issues/1047)'s.
