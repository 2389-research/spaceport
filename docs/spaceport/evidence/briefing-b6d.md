# Briefing B6D: GPUI detail and Mark reviewed (#758)

Base `ca0c94502d` (`origin/main`, after the merged port-forward sibling #1579),
branch `feat/758-briefing-b6d`, worktree
`/Users/clint/code/spaceport/.worktrees/758-briefing-b6d`. The branch started
from `8d8f8b7484` and was rebased onto `origin/main` `ca0c94502d` before the
final checks. This change wires the existing roster-detail component
(`briefing/roster_detail.rs`), prepared detail (`briefing/detail.rs`), visit
controller (`endpoint/visit_controller.rs`) and visit/review boundary
(`briefing/visit.rs`, `endpoint/visit.rs`) into the GPUI Briefing surface. A
chosen row now shows what changed and every gap from its prepared state;
**Mark reviewed** advances only that one session's marker through the detail on
display; and returning to the terminal or choosing another row leaves every
other row's marker unchanged. Terminal remains the exact existing pane
navigation.

## Mockup

Published interactive page (self-contained, synthetic data only, no network,
slug `spaceport-briefing-b6d`):

<https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6d/>

The page switches between **Before · roster only** (#752) and **After · detail +
Mark reviewed** (#758) across five synthetic states:

- **Fresh · duplicate names**: two rows both named Mira and Ellis, with
  observation ages. Choosing either Mira row shows that row's own detail; **Mark
  reviewed** moves only its marker; the other Mira's marker and Ellis's stay as
  they were. Terminal opens the selected row's exact pane through the existing
  navigation.
- **Missing history**: the chosen row's detail states “No history for this agent
  yet: nothing before now was kept.” with no invented change, and marking says
  it was already reviewed as of what was shown.
- **Offline · retained**: rows and detail state “Showing what this device last
  reported. Its connection is down.”; Terminal refuses with “This window cannot
  verify the agent's pane, so no terminal opens.”
- **Restarted daemon**: the old selection states “The agent you chose is no
  longer listed.” with no detail, no Mark reviewed and no substitute row; a fresh
  row click recovers.
- **Connection changed**: the old detail is not drawn and the surface states
  “The device's connection changed, so this agent's detail is not shown. Choose
  the agent again.”; a fresh row choice prepares the new connection's detail.

A synthetic inspection ledger under the stage shows each session's unread count
and marker state, with a return log proving that closing to the terminal and
reopening Briefing, or choosing another row, moves no other marker. The page
also shows the keyboard path, the review boundary (“as of what you saw”), the
Terminal target wording, and the native before/after frames:

- before: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6d/@files/briefing-surface-before.png>
- after: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6d/@files/briefing-surface-after.png>

The inline script passed `node` parsing before upload (see **Checks run**).
Read back after publishing and attaching the frames:

```text
$ curl -fsS -o /tmp/b6d-readback.html -w "%{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6d/
200 52438

$ curl -fsS -o /dev/null -w "before %{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6d/@files/briefing-surface-before.png
before 200 73371

$ curl -fsS -o /dev/null -w "after %{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6d/@files/briefing-surface-after.png
after 200 83062
```

`artifact get spaceport-briefing-b6d` reports version `1`, title
`#758 · Briefing B6D — GPUI detail and Mark reviewed mockup`, owner
`clint@2389.ai`, visibility `everyone`, kind `page`, with attachments
`briefing-surface-before.png` (`sha256 cdd3f8b5...`) and
`briefing-surface-after.png` (`sha256 ee1104ee...`). The host also reported an
existing similar page `spaceport-briefing-b5d` (`score 0.954`) — the #752
sibling mockup — as a duplicate prompt, not a refusal.

## Decision: one selection owner and the review boundary

- The open surface's one selection owner is now `VisitController`
  (`endpoint/visit_controller.rs`). `BriefingSurface` no longer keeps a second
  `Selection`; the visit holds the exact row's stable key, the prepared detail
  and its display acknowledgement. `RosterDetail` draws the rows and detail from
  one `RosterFrame { endpoint, visit }`, so rows and detail cannot disagree about
  which session is open.
- Opening the surface from an agent row still selects that pane's stable key and
  now opens its visit and prepares its detail. Choosing a roster row applies the
  exact handed-back `RowAction` (endpoint instance, attachment, selection) to the
  endpoint and visit controller; a stale or elsewhere action states why and
  chooses nothing.
- The detail is the existing `briefing::detail` render of the prepared catch-up:
  label, last report, every change since the last marker and every unknown
  interval (no history, replaced record, lost stretch, read without a fresh
  report, unrecorded reading). Drawing acknowledges display only; it marks
  nothing.
- **Mark reviewed** is the one explicit review control. It calls
  `VisitController::display` for the prepared detail (when the reading in hand
  still has one) and then `VisitController::review`, which marks through
  `Records::mark_reviewed(selection.key(), detail.shown())` — the same review
  marker path and boundary semantics `briefing mark` uses: only what the detail
  on display showed, never the newest fact if a newer reading arrived after the
  frame. Marking twice returns `Marked::Unchanged`; a gap stays visible and
  `Marked::AfterGap` says part of the interval was not kept.
- The surface states row-action refusals, detail connection/instance refusals,
  review refusals and review outcomes in the existing notice line with new
  Fluent messages (`briefing-review*`, `briefing-choice-*`,
  `briefing-detail-detached`, `briefing-detail-elsewhere`).
- Terminal is unchanged: it resolves `VisitController::selection()` through
  `Endpoint::briefing_open_selection` and dispatches the exact verified pane via
  `navigate_endpoint`. Selecting, drawing, marking and closing queue no
  navigation, focus request, input write, process spawn, preview, replacement
  session or command replay.

## What changed

New files:

- `docs/spaceport/evidence/briefing-b6d.md`: this evidence record.

Wired files:

- `crates/spaceport-gpui/src/briefing/surface.rs`: `BriefingSurface` now owns
  `VisitController` and `RosterDetail`; `prepare_briefing` opens the selected
  row's visit; `apply_briefing_row` applies `RowAction`; `review_briefing_row`
  acknowledges the displayed detail and reviews it; `show_detail` refreshes a
  newer reading and acknowledges the frame's detail; `render_briefing_surface`
  draws the combined roster/detail surface, adds the **Mark reviewed** control
  when a detail is displayed, and states row/review/connection notices.
- `crates/spaceport-gpui/src/briefing/tests/surface.rs`: seven new window tests
  and the updated retained-reading assertion (see below).
- `crates/spaceport-gpui/src/briefing/tests.rs`: added the `announced` helper
  for assertions where both the roster and the detail state the same sentence.
- `crates/spaceport-i18n/locales/en-US/briefing.ftl`: the **Mark reviewed**
  control and aria label, review outcomes/refusals, row-choice refusals and
  hidden-detail notices.
- `crates/spaceport-gpui/src/briefing/roster_detail.rs`: removed its module-wide
  `#758` `dead_code` allowance (now drawn by the window); relaxed `render`'s
  name closure lifetime bound (the listener never stores it); kept one dated
  item allowance on `RowAction::selection` because only tests read a
  handed-back row's selection now that the window applies the action whole.
- `crates/spaceport-gpui/src/briefing/detail.rs`, `briefing.rs`,
  `briefing/visit.rs`, `endpoint.rs`, `endpoint/visit.rs`, `endpoint/list.rs`:
  removed the `#758` dead-code allowances whose items the window now calls
  (`detail`, `Roster::attachment`, `Visit` and its impl, `visit_controller`
  module, `briefing_attachment`, `briefing_identity`, `briefing_revision`).
  Kept honest dated allowances only where no window calls the item yet:
  `Visit::status` and `Endpoint::visit_status` (#825: no window reports one
  visit's status; the status command narrows the endpoint reading) and
  `return_path` (#764's desktop return record).
- `crates/spaceport-gpui/src/briefing/roster_list.rs`: exposed
  `refusal_text` as `pub(crate)` so surface row refusals reuse the list's
  existing chosen-refusal wording.
- `crates/spaceport-gpui/src/agent_entry.rs`, `window.rs`,
  `sidebar/render/agent_rows.rs`, `smoke_briefing_surface.rs`: updated docs that
  said the detail was still #758; the capture fixture's conclude line now names
  the chosen row's detail. Its synthetic reading and frame size are unchanged so
  the before/after PNGs compare the same reading.
- `crates/spaceport-gpui/src/briefing/tests/surface.rs` retained-reading test:
  the retained sentence is now announced twice (roster statement and detail
  statement), so it asserts `announced == 2` instead of `named == 1`.

Not touched: `crates/spaceport-settings*`, `crates/spaceport-settings-window*`,
`control/` or `cli/` (the existing `briefing status|open|mark` path already
exists), `mobile/`, other briefing clients, and the #764 return record.

Diff stat (before this evidence file):

```text
 crates/spaceport-gpui/src/agent_entry.rs           |  10 +-
 crates/spaceport-gpui/src/briefing.rs              |   4 -
 crates/spaceport-gpui/src/briefing/detail.rs       |   2 -
 .../spaceport-gpui/src/briefing/roster_detail.rs   |  11 +-
 .../spaceport-gpui/src/briefing/roster_list.rs     |   2 +-
 crates/spaceport-gpui/src/briefing/surface.rs      | 386 ++++++++++++++----
 crates/spaceport-gpui/src/briefing/tests.rs        |  12 +
 .../spaceport-gpui/src/briefing/tests/surface.rs   | 434 ++++++++++++++++++++-
 crates/spaceport-gpui/src/briefing/visit.rs        |  20 +-
 crates/spaceport-gpui/src/endpoint.rs              |   4 -
 crates/spaceport-gpui/src/endpoint/list.rs         |  12 -
 crates/spaceport-gpui/src/endpoint/visit.rs        |   8 +-
 .../src/sidebar/render/agent_rows.rs               |   4 +-
 .../spaceport-gpui/src/smoke_briefing_surface.rs   |  19 +-
 crates/spaceport-gpui/src/window.rs                |   4 +-
 crates/spaceport-i18n/locales/en-US/briefing.ftl   |  27 ++
 16 files changed, 806 insertions(+), 153 deletions(-)
```

## New deterministic regression tests

All use synthetic snapshots, an injected clock (`set_briefing_clock_for_test`)
and no sleeps. Run in the desktop window bin (`briefing::tests::surface::`,
13 tests total: 6 pre-existing + 7 added in this change):

- `the_chosen_rows_detail_shows_its_change_and_no_frame_marks_it`: choosing the
  first of two Mira rows draws its detail (`briefing-detail`, detail aria Group,
  heading label, change line `working, reported 1 min ago`), no quiet/gap
  sentence, both rows still unread (1/1) and no pending navigation.
- `review_moves_one_rows_marker_and_terminal_opens_its_exact_pane`: clicking
  **Mark reviewed** moves only the chosen row's unread marker from 1 to 0 while
  the same-named neighbour stays 1; the detail becomes quiet and states
  `briefing-review-done`; a second mark states `briefing-review-unchanged` and
  moves nothing; choosing the second row draws its own waiting detail and keeps
  p0=0/p1=1; Terminal opens `NavigationTarget::Pane("p1")`, closes the surface
  and moves no marker.
- `returning_to_the_terminal_and_reopening_keeps_each_rows_marker`: marks Mira,
  presses Escape (closes, queues no navigation), reopens Sol and Mira; Sol's
  change stays unread (p1=1), Mira's detail stays quiet (p0=0), and markers are
  preserved across both returns.
- `a_chosen_session_without_a_kept_record_states_its_gap`: a 65-agent synthetic
  roster past `MAX_SESSIONS` leaves the first row without a kept record; its
  detail states `briefing-detail-no-record`, draws no invented change and has
  0 unread.
- `a_connection_start_hides_the_old_detail_and_a_fresh_choice_prepares_the_new_one`:
  bumping the endpoint generation with the same daemon rows hides the old
  detail, hides **Mark reviewed**, states `briefing-detail-detached`; a fresh
  row click prepares the new connection's detail and marks only it (unread 0).
- `a_change_that_arrived_after_the_frame_stays_unread_after_marking`: after a
  frame shows `working`, a newer revision 8 changes Mira to `blocked` before the
  mark acts; the mark reaches only the displayed fact, leaving 1 unread, and the
  refreshed detail states the new waiting change in `briefing-detail-changes`.
- `a_marker_the_record_cannot_account_for_says_nothing_was_marked` (review
  follow-up): a reading drops the chosen session and a later reading re-lists it,
  replacing its record and marker issuer between the displayed frame and the
  mark; the review returns `Marked::Refused`, the notice states
  `briefing-review-refused`, the new record stays unread (1) and no other row's
  marker moves.

Updated B5D tests: the remaining six surface tests still pin duplicate-name
selection/Terminal, empty device, retained link + Terminal refusal, restarted
boot stale selection, Escape no-input, and dialog/blocked Terminal; the retained
test now asserts both the roster and the detail announce the retained sentence.

## Checks run

Run from `/Users/clint/code/spaceport/.worktrees/758-briefing-b6d` on macOS,
base `ca0c94502d`.

`cargo test --locked -p spaceport-gpui --bin spaceport -- briefing:: endpoint:: agent_entry:: sidebar::layout_tests::agent_entry:: sidebar::rail:: window::`

```text
test result: ok. 1348 passed; 0 failed; 0 ignored; 0 measured; 4232 filtered out; finished in 20.77s
```

`cargo test --locked -p spaceport-gpui --bin spaceport -- briefing::`

```text
test result: ok. 189 passed; 0 failed; 0 ignored; 0 measured; 5391 filtered out; finished in 0.21s
```

`cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::`

```text
test result: ok. 427 passed; 0 failed; 0 ignored; 0 measured; 5153 filtered out; finished in 25.31s
```

`cargo test --locked -p spaceport-gpui --test cli` (run although the CLI/command
surface did not change)

```text
test result: ok. 36 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 14.33s
```

`just check-spec && just check-file-size && just check-sorted && just check-conventions && just check-i18n && just format-check`

```text
scripts/check-spec.sh
......................................................
----------------------------------------------------------------------
Ran 54 tests in 1.479s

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
  "local_file_links_checked": 654,
  "schema_validation": "not_run",
  "schema_examples": 0,
  "application_scenarios_executed": 10,
  "application_legs_executed": 10,
  "adapter_journey_cells": 5,
  "adapter_journey_cells_qualified": 0,
  "checked_at_utc": "2026-12-21T09:30:33.130272+00:00"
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
Ran 12 tests in 0.019s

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

`cargo clippy --locked -p spaceport-gpui --all-targets -- -D warnings`

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 20.49s
```

No findings. The test binary's link reports the existing macOS `__eh_frame
section too large` linker warning, which is not a clippy finding.

Mockup script parse check:

```text
$ node -e "const fs=require('fs');const s=fs.readFileSync('/tmp/spaceport-briefing-b6d.html','utf8');const m=s.match(/<script>([\s\S]*?)<\/script>/);new Function(m[1]);console.log('inline script parses')"
inline script parses
```

### Real native frames (WindowServer capture)

This machine has an active WindowServer and console session. Both daemon-free
`live_gui` frames ran in disposable sandboxes with an unbound Core socket and no
daemon.

Before (this branch before the change, the #752 roster surface):

```sh
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-758-captures/before \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_briefing_surface_frame -- --ignored --nocapture --test-threads=1
```

```text
test briefing_surface::native_briefing_surface_frame ... BRIEFING SURFACE baseline saved: /tmp/spaceport-758-captures/before/briefing-surface.png (1200x781)
BRIEFING SURFACE native PASS: the real window with Briefing open: duplicate names, observation ages and a chosen row

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 2.87s
```

After (the same fixture and synthetic reading with the chosen row's detail and
**Mark reviewed**):

```sh
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-758-captures/after \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_briefing_surface_frame -- --ignored --nocapture --test-threads=1
```

```text
test briefing_surface::native_briefing_surface_frame ... BRIEFING SURFACE baseline saved: /tmp/spaceport-758-captures/after/briefing-surface.png (1200x781)
BRIEFING SURFACE native PASS: the real window with Briefing open: duplicate names, observation ages, a chosen row and its detail

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 3.01s
```

PNG SHA-256:

```text
cdd3f8b5a5ec567ac4c138cb775c5ec7de406f2ead4115756dbbd58e9d02de0d  /tmp/spaceport-758-captures/before/briefing-surface.png
ee1104eeb51c31638f1fa7c736143e8656d551ef4cbf9e741d751c2acd2bd34b  /tmp/spaceport-758-captures/after/briefing-surface.png
```

Both PNGs were written to the private capture directory and attached to the
mockup page; they are not committed. `briefing-surface-after.png` shows the
real window at 1200×781 with the sidebar still the agent list, the two Mira rows
and Ellis, the second Mira selected, the header controls Terminal / Mark
reviewed / Back to terminal, and the chosen Mira's detail: heading
`Mira · waiting for you`, `reported just now`, and the change
`blocked, reported just now`. Ages are `reported just now` because the fixture
polls its synthetic snapshot immediately before the frame; the injected-clock
window tests pin `reported 1 min ago`.

The sandbox-route tests for the fixture also passed:

```sh
cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui briefing_surface
```

```text
test briefing_surface::native_briefing_surface_frame ... ignored, requires macOS WindowServer; daemon-free in a disposable sandbox; an absolute HERDR_TEST_BASELINE_CAPTURE directory saves its frame
test briefing_surface::the_briefing_surface_route_leaves_its_core_socket_inside_the_sandbox_unbound ... ok
test briefing_surface::the_briefing_surface_route_names_the_directory_the_run_asked_for ... ok
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 45 filtered out; finished in 0.00s
```

## Failure cases found

No product defect was found in the wired detail/review slice; the tests pin the
decisions above:

- A duplicate name keeps two rows with their own details and markers; marking
  one Mira leaves the other Mira and Ellis unread.
- A session whose record was never kept states its gap (`NoRecord`) instead of
  “Nothing changed”; a second mark reports unchanged and leaves the gap.
- A newer reading that arrives after the displayed frame does not get marked by
  the person's click: the mark reaches only `detail.shown()` from the frame, and
  the new change stays unread until displayed and marked.
- A connection start hides the old detail, hides **Mark reviewed**, states
  `briefing-detail-detached`, and a fresh row click prepares the new connection's
  detail; a stale daemon boot keeps the old selection refused as missing
  (`briefing-chosen-missing`) with no substitute row or terminal.
- A retained link states retained in both the roster and the detail and refuses
  Terminal when no snapshot verifies the pane.
- Enabling the detail did not change Terminal: it still dispatches the selected
  row's exact pane through `navigate_endpoint` and queues no focus/input on
  selection, marking or closing.

Environment limits, not product defects:

- `cargo clippy --locked -p spaceport-gpui --all-targets --all-features -- -D warnings`
  could not run on this machine because `sparkle-updater`'s build script needs
  `Sparkle.framework`; the default features and `--features integration-test`
  clippy runs were clean (the default `--all-targets` run is above; the
  integration-test route tests compiled and passed).
- The native capture runs draw a synthetic sandbox window only; no live daemon,
  real host, real terminal input or screen reader was exercised.

## Review follow-up

Both reviewers APPROVE `feat/758-briefing-b6d` with no P0/P1. P2 notes recorded
and addressed in the follow-up commit:

- **P2 — `Marked::Refused` wording.** `reviewed_text` previously mapped
  `Marked::Refused` to `briefing-review-unchanged` ("{name} was already reviewed
  as of what you saw."), which was false: `Refused` means the offered marker was
  never issued by the record in hand, so nothing was marked. `Marked::Refused`
  now has its own sentence, `briefing-review-refused` ("The review record for
  { $name } could not account for what you saw, so nothing was marked."), while
  `Marked::Unchanged` keeps the already-reviewed wording. The inline comment is
  updated, and
  `briefing::tests::surface::a_marker_the_record_cannot_account_for_says_nothing_was_marked`
  pins the refused wording, the unread new record and unchanged other rows.
- **P2 — evidence test counts.** The surface total was corrected from 11 to 12
  before the follow-up test (6 pre-existing + 6 new), and "the remaining five
  surface tests" was corrected to six. The follow-up test above brings the
  suite to 13 tests (6 pre-existing + 7 added in this change), as reflected in
  **New deterministic regression tests**.
- **P2 — coverage and notes recorded.** Several new refusal wordings have no
  window-level test — `briefing-choice-stale`, `briefing-choice-elsewhere`,
  `briefing-review-undisplayed`, `briefing-detail-elsewhere` and
  `briefing-review-after-gap`; their underlying states are covered at the
  records/visit layer, and a follow-up `AfterGap` window test would close the
  largest gap. A later cleanup removed the refusal wordings that never reached
  a drawn frame; a review refused by a changed connection now states
  `briefing-detail-detached`, and `briefing-review-undisplayed` stays pinned by
  `briefing/tests/notices.rs`. The `briefing.rs` module doc still
  promises `return_path` keeps a visit until the person returns, while this slice
  drops the visit on Escape/Terminal (#764 owns that return record).
  `--all-features` clippy (Sparkle.framework absent), Windows/Linux checks and
  full `just ci` remain deferred to CI.

## Not run

- Full `just ci`, full workspace tests, release builds, Windows and Linux
  checks, and `--all-features` clippy (Sparkle.framework absent locally).
- Native keyboard/VoiceOver and large-text checks on the wired detail/review
  surface; the keyboard and accessibility assertions here are headless window
  tests and a11y-tree checks.
- Real multi-host, disabled, replaced-target, generation-restart, offline and
  duplicate-name journeys from `docs/briefing-rollout.md` (#770–#775); no daemon
  or terminal was launched.
- The #764 desktop return record (selection/scroll offsets/draft restore); this
  slice keeps the existing marker records across closing/reopening but does not
  restore the prior selection or scroll.

## Limits

- The mockup and all fixtures are synthetic and daemon-free; the native frames
  hold no personal terminal text, path or host name and write to a private
  capture directory.
- The native frames are one window width (1200×781) and the default dark theme;
  the injected-clock window tests pin exact ages, all gap/review refusals and
  the marker arithmetic.
- The `Mark reviewed` control is shown while a detail is displayed; marking an
  already-reviewed interval is harmless (`Marked::Unchanged`) and states so.
  Hiding or disabling it on a quiet interval is not part of this slice.

## Links

- Issue #758: <https://github.com/2389-research/spaceport/issues/758>
- Mockup (slug `spaceport-briefing-b6d`):
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6d/>
- Sibling B5D evidence: `docs/spaceport/evidence/briefing-b5d.md`
