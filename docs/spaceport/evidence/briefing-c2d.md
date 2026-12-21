# Briefing C2D: GPUI row and detail terminal shortcut (#761)

Issue [#761](https://github.com/2389-research/spaceport/issues/761), card `g761`
("Briefing C2D — GPUI · Wire row and detail shortcuts to existing native terminal
navigation"), part of [#711](https://github.com/2389-research/spaceport/issues/711).
Base `e2ca0dda828258a1e5e27bf81b741faccce233a4` (`origin/main`, after the merged
B6D #1583, B6I #1582 and B6K #1581); branch `feat/761-briefing-c2d`; worktree
`/Users/clint/code/spaceport/.worktrees/761-briefing-c2d`. `git fetch origin`
reported no newer `origin/main`, so no rebase was needed. GPUI/desktop only:
`crates/spaceport-settings*`, `mobile/`, `control/` and `cli/` are not touched.

This change adds one explicit keyboard chord, `cmd-enter` on macOS and
`ctrl-enter` on Linux and Windows, that opens the chosen row's **existing
interactive TUI** from a focused roster row and from the detail. Both paths
resolve the selected row's stable key through the same verified route the
Terminal control already uses (`Endpoint::briefing_open_selection` → exact
pane → `navigate_endpoint(Pane)`). A refused open stays in Briefing and states
the existing refusal wording. No preview, summary overlay, replacement session,
second terminal connection, generated shell input or automatic replay is added.

## Mockup

Published interactive page (self-contained, synthetic data only, no network, slug
`spaceport-briefing-c2d`, version 1, `kind: page`, `visibility: everyone`,
`comments: on`):

<https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2d/>

The page switches between **Before · #758 (no shortcut)** and **After · C2D
(cmd-enter)** across five synthetic states:

- **Duplicate names · focused second Mira**: before, Enter/Space only chooses a
  row and the header shows a plain `Terminal` control; after, the Terminal
  control shows `cmd-enter`, a focused second Mira row shows the chord, and
  pressing it opens the second Mira's own pane (not the chosen first Mira's).
- **Detail · chosen second Mira**: before, keyboard reach is Tab to Terminal;
  after, pressing the chord while the detail holds the surface opens the chosen
  row's exact pane.
- **Retained link · unverified**: the chord stays in Briefing and states
  “This window cannot verify the agent's pane, so no terminal opens.”
- **Restarted daemon · stale selection**: the selection states “The agent you
  chose is no longer listed.” and the chord states “This agent is no longer
  listed on this device, so no terminal opens.” with no substitute row.
- **Dialog open · blocked**: the chord stays in Briefing and states “This window
  could not open the terminal now, so no terminal opens.”

An inspection ledger below the stage shows the view, case, chosen stable key,
keyboard focus, connection generation, endpoints/connections, review markers,
pending navigation, surface state and dialog state, with an event log proving
each step: choosing a row queues nothing; the chord queues one
`navigate_endpoint(local, Pane(pN))` and keeps generation, snapshot and
endpoint count unchanged; refusals stay in Briefing. The page also shows the
keyboard path, the failure cases, the terminal target and the native
before/after frames.

Inline script parse check:

```text
$ node -e "const fs=require('fs');const s=fs.readFileSync('/tmp/spaceport-briefing-c2d.html','utf8');const m=s.match(/<script>([\s\S]*?)<\/script>/);new Function(m[1]);console.log('inline script parses')"
inline script parses
```

Read back after publishing and attaching the frames:

```text
$ curl -fsS -o /tmp/c2d-readback.html -w "page %{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2d/
page 200 53212

$ grep -c "cmd-enter" /tmp/c2d-readback.html
12

$ curl -fsS -o /dev/null -w "before %{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2d/@files/briefing-surface-before.png
before 200 82846

$ curl -fsS -o /dev/null -w "after %{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2d/@files/briefing-surface-after.png
after 200 84035

$ artifact get spaceport-briefing-c2d
# reported: slug spaceport-briefing-c2d, title "#761 · Briefing C2D — GPUI row
# and detail terminal shortcut", kind page, visibility everyone, version 1,
# attachments [briefing-surface-after.png, briefing-surface-before.png]
```

## Decision: one surface-local chord, two entry points

- **The chord.** `cmd-enter` (macOS) / `ctrl-enter` (Linux and Windows), the
  platform's primary modifier plus Enter, with no other modifier. It is named
  once in `briefing/keys.rs` in keymap spelling, the way the menu bar and the
  keyboard-shortcuts page spell a shortcut. No catalog command or default
  keybinding was added: Briefing's keys are surface-local like Escape and Tab,
  and `cmd-enter` is not bound by the catalog. A user keymap binding on the
  same chord still wins because action dispatch precedes raw key handling. The
  chord does not intercept any normal TUI key: the Briefing surface covers the
  terminal and holds the keyboard until it closes.
- **From a roster row.** The row element already handled plain Enter and Space
  (choose the row). It now also recognizes the chord and hands the row's
  `Selection` to a separate `on_terminal` callback, without calling the
  choose-only path. `RosterDetail` wraps that selection into the existing
  `RowAction` (endpoint instance + attachment + stable key), so a row action
  drawn before a reconnect or endpoint replacement is refused as stale or
  elsewhere exactly as a click is.
- **From the detail.** The Briefing surface body already holds focus when
  Briefing opens and the detail is on display. Its key handler now answers the
  chord by calling `open_briefing_terminal`, which resolves the chosen row's
  verified pane and dispatches one `navigate_endpoint(Pane)`. The same handler
  receives the chord when a header control (Terminal, Mark reviewed, Back to
  terminal) or a row has focus and did not consume it.
- **Row shortcut opens the row it is on.** `open_briefing_row_terminal` applies
  the exact `RowAction` to the window's one selection owner (`VisitController`)
  first, then runs the chosen row's open through the Terminal control's own
  path. With duplicate names, a chord on the second Mira row opens the second
  Mira's pane even while the first Mira is the chosen row. Applying a row is a
  read-only choose (`choose_row` prepares the detail and marks nothing); the
  explicit open is the only navigation.
- **Refusals stay in Briefing.** A dialog holding the window sets the existing
  blocked notice (`briefing-open-blocked`); a refused `RowAction` keeps the
  existing `briefing-choice-*` wording; a refused verified open keeps
  `briefing-open-*` wording (`briefing-open-unverified` for a reading with no
  snapshot, `briefing-open-unlisted` for a stale selection the restarted daemon
  no longer names, and the other existing cases). No pending navigation and no
  focus request is queued on any refusal.
- **Visible copy and accessibility.** The Terminal control now draws
  `Terminal` beside the chord in muted text (macOS: `cmd-enter`; elsewhere:
  `ctrl-enter`) and carries `aria_keyshortcuts` with that chord; its existing
  `aria_label` still names the agent and the host ("Open the terminal for Mira
  on Local"). Each roster row also carries `aria_keyshortcuts`, so a screen
  reader hears the chord with the row's own agent-specific label. The detail
  component is untouched: it still offers no action of its own.
- **What does not change.** One selection owner, the Terminal/Mark
  reviewed/Back to terminal controls, Escape and Tab/Shift-Tab behavior, the
  detail rendering, Mark reviewed's display-only boundary, and the no-preview /
  no-second-connection guarantee. No clock is read and no sleeps are used.

## What changed

New files:

- `crates/spaceport-gpui/src/briefing/keys.rs`: `OPEN_TERMINAL` (keymap
  spelling per platform) and `opens_terminal`, the one predicate shared by the
  surface body and the roster rows.
- `crates/spaceport-gpui/src/briefing/tests/shortcut.rs`: the shortcut test
  topic file (row chord, detail chord, header-control chord, refusals,
  no-selection fall-through, dialog-blocked row chord); it holds the new
  shortcut tests and the held-key test moved from `roster_list.rs`, and starts
  `use super::*;`.
- `docs/spaceport/evidence/briefing-c2d.md`: this evidence record.

Modified files:

- `crates/spaceport-gpui/src/briefing.rs`: declares `mod keys`.
- `crates/spaceport-gpui/src/briefing/roster_list.rs`: `RosterList::render`
  and `row` take an `on_terminal` callback; a row's key handler consumes the
  open-terminal chord (held repeats consume but act on nothing) and hands its
  exact `Selection` to that callback; rows carry `aria_keyshortcuts`. Module
  and render docs updated.
- `crates/spaceport-gpui/src/briefing/roster_detail.rs`: `RosterDetail::render`
  passes `on_terminal` through as a `RowAction` with the same endpoint instance
  and attachment binding as `on_row`; doc updated.
- `crates/spaceport-gpui/src/briefing/surface.rs`:
  - `apply_briefing_row` answers whether the row became the chosen row.
  - `open_briefing_row_terminal` refuses under a dialog, applies the row action
    and then runs `open_briefing_terminal` (existing refusals unchanged).
  - `briefing_surface_key` answers the open-terminal chord from the detail or
    any surface control that did not consume it, only while a row is chosen;
    with no chosen row the chord falls through unconsumed, and held repeats act
    on nothing.
  - `render_briefing_surface` passes the `on_terminal` closure; the title bar is
    extracted to `briefing_header` (unchanged output) so the render function
    stays within the clippy length ceiling.
  - `briefing_controls` draws the chord beside `Terminal` and adds
    `aria_keyshortcuts`.
  - Module and key-handler docs updated.
- `crates/spaceport-gpui/src/briefing/tests.rs`: declares `mod shortcut`.
- `crates/spaceport-gpui/src/briefing/tests/roster_list.rs`: the test harness
  records the terminal callback's exact sessions (`terminal`); the held-key
  test (`a_held_or_modified_key_never_uses_the_focused_row`) moved to
  `shortcut.rs`; the a11y test asserts each row announces the chord; the test
  helpers needed by `shortcut.rs` are `pub(super)`.
- `crates/spaceport-gpui/src/briefing/tests/surface.rs`: the a11y test asserts
  the Terminal control announces the chord; the new shortcut tests live in
  `shortcut.rs`; the shared surface helpers are `pub(super)`.
- `crates/spaceport-gpui/src/smoke_roster.rs`,
  `crates/spaceport-gpui/src/smoke_roster_detail.rs`: pass the no-op
  `on_terminal` callback to the new `RosterList::render` parameter.

Diff stat:

```text
 crates/spaceport-gpui/src/briefing.rs              |   1 +
 .../spaceport-gpui/src/briefing/roster_detail.rs   |  18 ++-
 .../spaceport-gpui/src/briefing/roster_list.rs     |  37 ++++--
 .../spaceport-gpui/src/briefing/surface.rs         | 130 ++++++++++++++++-----
 .../spaceport-gpui/src/briefing/tests.rs           |   1 +
 .../src/briefing/tests/roster_detail.rs            |   6 +
 .../src/briefing/tests/roster_list.rs              |  89 +++-----------
 .../src/briefing/tests/surface.rs                  |  35 ++++--
 crates/spaceport-gpui/src/smoke_roster.rs          |   2 +-
 crates/spaceport-gpui/src/smoke_roster_detail.rs   |   2 +-
 10 files changed, 195 insertions(+), 126 deletions(-)
```

New files not in that diff stat: `briefing/keys.rs` (33 lines),
`briefing/tests/shortcut.rs` (390 lines), and this evidence file.

## New deterministic regression tests

All synthetic fixtures, the injected Briefing clock, no sleeps, and no daemon.
The topic file `briefing/tests/shortcut.rs` holds eight window tests: seven new
shortcut tests and the held-key test moved from `roster_list.rs`.
`briefing/tests/roster_list.rs` and `briefing/tests/surface.rs` keep their
existing tests with one added a11y assertion each.

- `the_row_shortcut_opens_the_focused_duplicate_names_own_pane`: a two-Mira
  window (p0 working, p1 waiting for you) with p0 chosen. Five Tabs walk the
  surface stops (Terminal, Mark reviewed, Back to terminal, Mira 0, Mira 1) to
  focus the second Mira without choosing it. The chosen row is still p0 in the
  a11y tree. One chord opens `NavigationTarget::Pane("p1")` (not p0), closes
  the surface, keeps one endpoint and the same attachment generation, keeps the
  snapshot pointer, and moves no review marker (both rows unread 1).
- `the_detail_shortcut_opens_the_chosen_rows_exact_pane`: p1 chosen with its
  waiting detail on display and the surface holding focus. The chord queues one
  `Pane("p1")`, closes the surface (no preview or overlay), keeps one endpoint,
  generation and snapshot, and leaves both markers unread.
- `the_chord_opens_the_chosen_terminal_from_a_header_control`: one Tab focuses
  the Terminal control; the chord still reaches the surface handler, queues
  exactly `Pane("p0")` once, closes the surface and marks nothing.
- `the_shortcut_stays_in_briefing_and_explains_a_missing_or_unverified_pane`:
  (a) with the live snapshot cleared, the chord states
  `briefing-open-unverified`, queues nothing and keeps the surface; (b) after a
  daemon restart relists the pane under another boot, the chord states
  `briefing-open-unlisted` beside the roster's `briefing-chosen-missing`,
  queues nothing and keeps the surface (no substitute pane).
- `the_open_terminal_chord_hands_the_focused_row_to_its_terminal_action` (new,
  at the `roster_list` layer): the focused row hands its own stable key to the
  terminal callback and not the choice callback; a held chord is consumed and
  opens nothing; Shift-Enter, Alt-Enter and the other platform's primary chord
  still propagate; plain Enter still chooses.
- `the_chord_falls_through_when_the_surface_has_no_chosen_row` (review
  follow-up): a visit whose seed names a pane the reading does not list opens
  the surface with no chosen row and no Terminal target; dispatching the chord
  answers `propagate == true` and `default_prevented == false`, queues nothing,
  keeps the surface open and draws no refusal notice.
- `a_dialog_blocks_the_row_chord_before_it_chooses` (review follow-up): with
  the second Mira row focused and a dialog open, the row's chord is consumed,
  states `briefing-open-blocked`, leaves the first Mira as the chosen row (the
  guard refuses before applying the row), queues nothing and keeps the surface.
- `a_held_or_modified_key_never_uses_the_focused_row` (moved from
  `roster_list.rs`, unchanged behavior): held Enter/Space and other chords
  never choose the row.
- The drawn a11y tree now asserts the Terminal control and each roster row
  carry `keyboard_shortcut` equal to `OPEN_TERMINAL`.

Existing controls untouched: the original 13 surface tests and 17 roster-list
tests still pass with their assertions, including duplicate-name click
selection, Terminal control opening the chosen pane, retained link refusals,
restarted-daemon stale selection, Escape no-navigation/no-input, blocked dialog,
detail changes and the review-marker boundary.

## Checks run

Run from `/Users/clint/code/spaceport/.worktrees/761-briefing-c2d` on macOS,
base `e2ca0dda82`.

`cargo test --locked -p spaceport-gpui --bin spaceport -- briefing:: sidebar::layout_tests::agent_entry:: window:: agent_entry::`

```text
test result: ok. 1084 passed; 0 failed; 0 ignored; 0 measured; 4503 filtered out; finished in 15.54s
```

`cargo test --locked -p spaceport-gpui --bin spaceport -- briefing::`

```text
test result: ok. 196 passed; 0 failed; 0 ignored; 0 measured; 5391 filtered out; finished in 0.22s
```

`cargo test --locked -p spaceport-gpui --bin spaceport -- briefing::tests::shortcut::`

```text
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 5579 filtered out; finished in 0.13s
```

`cargo test --locked -p spaceport-commands -p spaceport-gpui --test cli` (run
although no catalog command or default shortcut changed)

```text
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 15.35s
```

`cargo test --locked -p spaceport-commands`

```text
test result: ok. 30 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

`just check-spec && just check-file-size && just check-sorted && just check-conventions && just check-i18n && just format-check`

```text
scripts/check-spec.sh
......................................................
----------------------------------------------------------------------
Ran 54 tests in 1.523s

OK
{
  "scope": "Specification-package integrity only; no application conformance",
  "result": "passed",
  "counts": {
    "decisions": 82,
    "tasks": 23,
    "acceptance": 87,
    "gaps": 17,
    "sources": 16,
    "capabilities": 16,
    "removals": 19,
    "requirements": 28
  },
  "strict_json_files": 10,
  "local_file_links_checked": 656,
  "schema_validation": "not_run",
  "schema_examples": 0,
  "application_scenarios_executed": 10,
  "application_legs_executed": 10,
  "adapter_journey_cells": 5,
  "adapter_journey_cells_qualified": 0,
  "checked_at_utc": "2026-12-21T11:14:53.535482+00:00"
}
bash scripts/check-file-size.sh
All source files are within 1000 lines.
python3 scripts/test_check_sorted.py
..........
----------------------------------------------------------------------
Ran 10 tests in 0.000s

OK
python3 scripts/check-sorted.py
All keep-sorted regions are sorted.
python3 scripts/test_check_conventions.py
............
----------------------------------------------------------------------
Ran 12 tests in 0.016s

OK
python3 scripts/check-conventions.py
PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_check_i18n.py
...................
----------------------------------------------------------------------
Ran 19 tests in 0.003s

OK
python3 scripts/check-i18n.py
2666 messages in 122 files are valid and used.
cargo fmt --all -- --check
```

`cargo clippy --locked -p spaceport-gpui -p spaceport-commands --all-targets -- -D warnings`

```text
    Checking spaceport-gpui v0.1.0 (/Users/clint/code/spaceport/.worktrees/761-briefing-c2d)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.54s
```

No findings. (The test binary's link prints the existing macOS `__eh_frame
section too large` linker warning, which is not a clippy finding.)

### Real native frames (WindowServer capture)

This machine has an active WindowServer and console session. Both daemon-free
`live_gui` frames ran in disposable sandboxes with an unbound Core socket and no
daemon; the fixture is the one synthetic reading and 1200×781 window B6D used.

Before (base `e2ca0dda82`; the branch changes were stashed for the capture, then
restored):

```sh
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-761-captures/before \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_briefing_surface_frame -- --ignored --nocapture --test-threads=1
```

```text
test briefing_surface::native_briefing_surface_frame ... BRIEFING SURFACE baseline saved: /tmp/spaceport-761-captures/before/briefing-surface.png (1200x781)
BRIEFING SURFACE native PASS: the real window with Briefing open: duplicate names, observation ages, a chosen row and its detail

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 3.15s
```

After (this branch):

```sh
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-761-captures/after \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_briefing_surface_frame -- --ignored --nocapture --test-threads=1
```

```text
test briefing_surface::native_briefing_surface_frame ... BRIEFING SURFACE baseline saved: /tmp/spaceport-761-captures/after/briefing-surface.png (1200x781)
BRIEFING SURFACE native PASS: the real window with Briefing open: duplicate names, observation ages, a chosen row and its detail

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 3.55s
```

PNG SHA-256:

```text
8ac2fc0585700f333a19023a3539278d610611168c88ef8c24ecbe991d677b4a  /tmp/spaceport-761-captures/before/briefing-surface.png
9e0416909ae9c4bb688db13e613a263f915143f6b54b89ab35ec2d8dd06dced9  /tmp/spaceport-761-captures/after/briefing-surface.png
```

Both PNGs were written to the private capture directory and attached to the
mockup page; they are not committed. `briefing-surface-before.png` shows the
base window with the two Mira rows, Ellis, the chosen second Mira and its detail,
and the header controls `Terminal` / `Mark reviewed` / `Back to terminal` with
no chord. `briefing-surface-after.png` shows the same reading and controls with
the Terminal control now reading `Terminal cmd-enter` (the host's `Local` label
is unchanged); the rest of the surface is unchanged.

The sandbox-route tests for the fixture also passed as part of the suite:

```sh
cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui briefing_surface
```

(Their assertions are compiled in the `--features integration-test` build used
above; the full live_gui run was not run.)

## Failure cases found

No product defect was found in this slice; the new and existing tests pin:

- **Wrong-target prevention (duplicate names).** A chord on the second Mira row
  opens `Pane("p1")` even while the first Mira is the chosen row: the row hands
  its own stable key, and `open_briefing_row_terminal` applies that row before
  the verified open. A stale or elsewhere row action is refused by the existing
  `RowAction::apply` and opens nothing.
- **Missing/stale pane stays in Briefing.** A reading with no live snapshot
  refuses as `briefing-open-unverified`; a restarted daemon that no longer names
  the chosen key refuses as `briefing-open-unlisted` beside the roster's
  `briefing-chosen-missing`; a dialog holding the window refuses as
  `briefing-open-blocked`. Every refusal queues `pending_navigation = None` and
  keeps the surface. No substitute pane is opened.
- **Held repeat.** An auto-repeated chord is consumed by the row/surface but
  opens nothing, as a held Enter/Space already chooses nothing.
- **Modifier discipline.** Shift-Enter, Alt-Enter, Alt-Space and the other
  platform's primary chord still propagate to their own commands and keep the
  platform default; plain Enter/Space still only choose the row.
- **No preview or second connection.** Every successful shortcut path records
  one `NavigationTarget::Pane(exact pane)`, closes the surface, keeps the
  endpoint count, the attachment generation and the snapshot pointer unchanged,
  and leaves both Mira rows' review markers unread.
- **Existing controls and keys.** Terminal, Mark reviewed, Back to terminal,
  Escape, Tab and Shift-Tab keep their behavior; Mark reviewed still marks only
  the displayed detail.

Environment/coverage limits, not product defects:

- The visible native change is the chord copy on the Terminal control; the row
  and detail shortcuts themselves are keyboard behavior, pinned by the headless
  window tests (a11y tree + simulated keystrokes), not by a live keyboard or
  VoiceOver session.
- `cargo clippy --features integration-test --all-targets` was not run; the
  default `--all-targets` clippy run above is clean and the
  `--features integration-test` test binary compiled and ran.
- No documentation help table lists Briefing's surface-local keys (Escape and
  Tab are not listed either); no table was changed, and no catalog command was
  added, so no command catalog or CLI docs changed.

## Review follow-up

Both reviewers returned on the first commit (`56253d9492`): **core APPROVE**
with P2s only, and **tests/evidence COMMENT** with P2s only; no P0/P1. This
follow-up commit addresses the P2s:

- **P2 (both reviewers, shared) — chord swallowed with no chosen selection.**
  `briefing_surface_key` consumed `cmd/ctrl-enter` unconditionally, including
  when the open surface held no selection (possible when the visit's seed names
  a pane the reading does not list); `open_briefing_terminal` then restored the
  surface with no notice, so the key was silently swallowed. Fixed in the
  preferred smallest way: the chord falls through unconsumed when
  `VisitController::selection()` is `None`. Pinned by
  `the_chord_falls_through_when_the_surface_has_no_chosen_row`.
- **P2 (tests) — row-path `Blocked` guard untested.** The `menu.page` guard in
  `open_briefing_row_terminal` had no test. Added
  `a_dialog_blocks_the_row_chord_before_it_chooses`, which also pins that the
  guard refuses before applying the row (the previously chosen Mira stays
  chosen). Note the surface-level dialog block is already covered by the
  existing `a_dialog_keeps_briefing_closed_and_a_blocked_terminal_states_why`
  for the Terminal control and by the shared `open_briefing_terminal` path;
  this new test covers the row-chord dispatch into `open_briefing_row_terminal`.
- **P2 (evidence) — wording overstated a move.** The evidence now says
  `the_open_terminal_chord_hands_the_focused_row_to_its_terminal_action` is
  new at the `roster_list` layer (the `on_terminal` callback is introduced by
  this branch) and that only `a_held_or_modified_key_never_uses_the_focused_row`
  moved to `shortcut.rs`.
- **Caveat retained.** The chord is surface-local like Escape and Tab and not a
  `[keybindings]` catalog command; a user keymap binding on the same chord wins
  because action dispatch precedes raw key handling. This is documented in
  **Decision** and **Limits**.
- **Native frames.** Not re-captured for this follow-up: the fall-through fix
  and the row-path guard change no visible pixel (no drawn state changes), so
  the before/after frames attached to the mockup remain the ones from the
  first commit.
- **Follow-up files.** `crates/spaceport-gpui/src/briefing/surface.rs`,
  `crates/spaceport-gpui/src/briefing/tests/shortcut.rs`, and this evidence
  file.
- **Deferred to other lanes / CI.** Live keyboard, VoiceOver/AccessKit
  announcements and large-text/RTL checks on the shortcut remain human checks.
  Windows and Linux runs, `--all-features` clippy (`Sparkle.framework` absent),
  and full `just ci` remain deferred to CI.

## Not run

- Full `just ci`, full workspace tests, release builds, Windows and Linux
  checks, and `--all-features` clippy (`Sparkle.framework` absent locally).
- Live keyboard, VoiceOver / AccessKit platform announcements, large-text and
  RTL layout checks on the shortcut; the assertions here are headless window
  tests and a11y-tree checks.
- Real multi-host, disabled, replaced-target, offline and duplicate-name
  journeys from `docs/briefing-rollout.md` (#770–#775); no daemon or real
  terminal was launched. A user keymap binding on `cmd-enter`/`ctrl-enter` is
  expected to win over the surface chord (action dispatch precedes raw key
  handling) and was not exercised in a live config.
- The `live_gui briefing_surface` route tests were not run as their own command
  in this pass; their crate was compiled with `--features integration-test`.

## Limits

- The mockup, fixtures and native frames are synthetic and daemon-free; the
  frames hold no personal terminal text, path or host name and were written to
  a private capture directory.
- The native frames are one window width (1200×781) and the default dark theme
  on macOS.
- The chord is not configurable: it is a surface-local key like Escape and Tab,
  not a `[keybindings]` catalog command. It is spelled `cmd-enter` /
  `ctrl-enter`, matching the keymap spelling the menu bar uses.
- `live_gui native_briefing_surface_frame` is a static frame; the keyboard
  behavior is covered by the deterministic window tests in
  `briefing/tests/shortcut.rs`.

## Links

- Issue #761: <https://github.com/2389-research/spaceport/issues/761>
- Mockup (slug `spaceport-briefing-c2d`):
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2d/>
- Sibling evidence: `docs/spaceport/evidence/briefing-b6d.md` (detail and Mark
  reviewed, #758), `docs/spaceport/evidence/briefing-b5d.md` (roster surface
  and Terminal control, #752).
