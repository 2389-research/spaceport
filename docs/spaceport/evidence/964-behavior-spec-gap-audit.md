<!-- ABOUTME: Audits which 2026-12-02 behavior-spec decisions are built on main. -->
<!-- ABOUTME: Lists what each decided package still owes, ranked by value. -->
# Behavior-spec decisions: gap audit

Read at `origin/main` `5587c243c2` against `origin/docs/behavior-spec`
`2d3a8ae965` on 2026-12-17 for #964.

## Correction (2026-12-17, #1156)

The first version of this audit listed CONN-046's doc statement as undecided.
It was already written. `crates/spaceport-gpui/README.md:93-103`, landed in
`5748b7d486` on 2026-12-15, says that only macOS watches network changes, and
that the two clocks recover connections after a sleep on macOS and Linux, run
the same check on Windows, and leave unverified whether a Windows sleep makes
that gap. The audit looked for that statement in `docs/` and missed the crate
README. The row is built, and #1156 closed on this record.

## Method

The spec's own status cannot answer "is it built": `behavior-spec.csv` still
carries `Decided target (2026-12-02, not built yet)` on every targeted row,
because nothing wrote the merged work back into that branch. So this audit
read the target for each of the 81 rows in `decided-targets.jsonl` and then
looked for the built behavior and its regression test at the cited seam on
`origin/main`, using the merged package PRs as the index of where to look.

## State of the 81 targeted rows

| Package | Rows | On main | Evidence on main |
| --- | --- | --- | --- |
| security | 9 | built | #408 (`2c6ae2e69b`): `acp/src/attach/tests/private_dir.rs`, `chat/page/tests.rs`, `control/server/app/tests/window_size.rs`, `diagnostics/src/tests.rs`, `endpoint/lifecycle_tests/background_clipboard.rs`, `textfield/src/search_input/tests/masked_input_method.rs`, `discovery/tests/session_not_utf8.rs`, `bundled::runnable`, `remote/src/host_script.rs` |
| cli-contract | 15 | built | #1109 and the earlier exit-code work: `control/client/settings/config.rs`, `settings.rs`, `events.rs` (`not_met`), `server/app.rs` (`refused`), `cli/control/hosts.rs` (`within_limits`), `server/hosts/ports.rs` (`Opening::Waiting`) |
| hosts | 9 | built | #1090: `menus/tests/check_for_updates.rs`, `endpoint/src/host/phase.rs`, `remote/src/setup/error.rs`, `menu/devices/host_menu/tests/outcome_unknown.rs`, `workspace_ui/member_open.rs` |
| core-lifecycle | 3 | built | `core_terminals/tests/ending.rs`, `tests/fallback_loss.rs`, `browser/src/store/tests/core_tree_recovery.rs` |
| sidebar | 8 | built | #999: `preferences`, `overview/marks.rs` (old key dropped once), `sidebar/reorder`, `chrome_focus` |
| tabs-and-menus | 10 | 9 built, 1 half | #995; NAV-042's pane half sends `label: null`, its tab half is refused by `menu/src/tab.rs::rename_params` |
| settings | 6 | built | #1089: `settings_window/tests/invalid_draft_close.rs`, `ui/number/tests.rs`, `settings_window/tests/accessibility.rs` |
| i18n | 3 | built | `pane_menu/tests/moves.rs` (`pane_move::Error::localize`), `jump_list.rs` (`fl!("devices-jump-list-show")`), `integrations.rs` (`Localize`) |
| app-lifecycle | 7 | built | #993 and #994: `app/tests.rs::only_a_plain_launch_hands_off_to_the_running_app`, `app/tests/window_targets.rs`, `launch_at_login/macos/tests.rs`, `motion` cursor blink |
| docs-and-spec | 10 | built | #1099 plus the earlier text; CONN-046's doc statement is in `crates/spaceport-gpui/README.md` (Correction) |
| native-checks | 1 | not run | #966 is open |

So 80 of 81 rows had their target behavior on `main` when this audit read it,
and the shortfall, CONN-046's doc statement, is documented too (Correction).
The CSV still shows 77 `Spec'd`, 2 `Verified` and 2 `Blocked` of those rows,
and 78 still name a `defects` entry the decisions told us to clear.

## Gaps, ranked

1. **The CSV was never reconciled (large, open).** Every targeted row still
   says `not built yet`, so the spec now misdescribes the code on 80 rows.
   `decided-changes.md` asks for the target note to be replaced with the built
   behavior, the defect cleared, and the row moved to `Verified` on its
   passing regression test. `origin/docs/behavior-spec` is 1 commit ahead of
   and 5621 behind `origin/main`, so it has to be rebased before any row is
   edited. Only #964 tracks this, and it is the issue's own acceptance text.
2. **NAV-042's tab half (small here, blocked upstream, untracked).** An empty
   tab name cannot clear a label: Herdr 0.9.5's `tab.rename` requires a
   string, so `menu/src/tab.rs` refuses a blank name with a comment and a
   pinning test. Nothing can be fixed in this repo without patching Herdr,
   which the rules forbid. Needs an upstream request, and the row should say
   so instead of carrying the decided target.
3. **NAV-091's native tab-tear-off check (small, tracked by #966).** No code
   change until someone drags a tab off the window on macOS, X11 and Wayland.
4. **The app-lifecycle native desktop checks (small each, untracked).** The
   plan says SYS-053, SYS-054, SYS-056 and SET-060 "stay unverified until one
   runs". They are built and covered headless, but no issue asks for the
   native pass; the open tng8 sessions (#969, #972, #978, #981) run the
   acceptance plan's A-rows, not these.

## Not gaps

The 12 rows decided "keep as is" with "No action", the 6 resolved before the
decisions, and the 5 keep-as-is rows whose text was already present (CHAT-040
in `acp/src/herdr.rs` and `docs/rich-chat.md`, SET-034 in `docs/i18n.md`,
CHAT-050 in `core_pane.rs`, CONN-046 in `crates/spaceport-gpui/README.md`) need
no work beyond the CSV edit in gap 1.
