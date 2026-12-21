# Briefing C4D: GPUI restore the visit after Terminal (#764)

Issue [#764](https://github.com/2389-research/spaceport/issues/764), card `g764`
("Briefing C4D — GPUI · Restore the original list and detail after Terminal"),
part of [#713](https://github.com/2389-research/spaceport/issues/713). Base
`5f36246027d6488996928363c5be295c8c12321c` (`origin/main`, after the merged
C2D #1586 and i18n B3 #1587), branch `feat/764-briefing-c4d`, worktree
`/Users/clint/code/spaceport/.worktrees/764-briefing-c4d`. `git fetch origin`
reported no newer `origin/main`, so no rebase was needed. GPUI/desktop only:
`crates/spaceport-settings*`, `mobile/`, `control/` and `cli/` are not touched.

This change wires the existing desktop return record
(`briefing/return_path.rs`, added by C3 #731 and kept behind one dated
`#764` allowance) into the GPUI window. Opening the chosen row's **Terminal**
from Briefing now records the visit the person leaves: the chosen row's stable
session key, the connection generation it was read in, the list's reading
position and the pixels the detail had scrolled. The next Briefing open reads
that record once and puts back what the live reading still keeps: the chosen
row by its stable key (a same-named neighbour's sidebar row never substitutes
for the session left), its prepared detail and the reading position, anchored
to the same row when the list moved. Another host, daemon boot or connection
generation resolves no part of it, and the clicked row seeds a fresh visit
instead. Terminal still opens the exact existing interactive TUI: no preview,
replacement session, second connection, generated shell input or automatic
replay.

## Mockup

Published interactive page (self-contained, synthetic data only, no network,
slug `spaceport-briefing-c4d`, version 3, `kind: page`, `visibility: everyone`,
`comments: on`, with the four native frames attached; see **Real native
frames** below):

<https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/>

The page switches between **Before · main (no return record)** and **After ·
C4D (restore the visit)** across six synthetic cases:

- **Round-trip · second Mira (p1)**: choose the second of two same-named Mira
  rows, leave for its terminal, return through its sidebar row. After restores
  the second Mira row, its waiting detail and the reading position; Before
  re-seeds the clicked row at the top of the list.
- **Round-trip · first Mira (p0)**: the same trip for the first Mira, showing
  each same-named session returning to its own row and pane.
- **Same-name neighbour · visit's own row (p0 clicked)**: leave with the second
  Mira chosen, then return through the first Mira's sidebar row. After restores
  the visit's own row (the second Mira) by its stable key; Before chooses the
  clicked neighbour. The record is spent, so the next open seeds the clicked
  row.
- **Changed generation · withheld (same daemon)**: reconnect (connection
  generation + 1; the daemon, boot and session keys stay the same) before
  returning. After withholds the selection, reading position, detail and any
  draft target and seeds the clicked row fresh; no input is written or
  replayed.
- **Restarted daemon · withheld (new boot)**: restart the daemon (new boot,
  same pane ids relisted as new session keys) before returning. The old visit's
  keys name no row of the new reading, so it is withheld the same way. The
  generation and the boot are separate cases.
- **Draft target · parity**: a conversation-bearing draft target (synthetic) is
  restored on the unchanged generation and withheld on a changed one. The page
  states that GPUI keeps no unsent terminal input for a pane and Herdr 1 rows
  name no conversation, so this build records no draft at all.

The inspection ledger under the stage shows the view, case, chosen stable key,
connection generation and boot, reading position (row key + pixels past its
start), pending return record, return result (restored vs withheld), detail on
display, draft target, queued navigation, input writes and replays, review
markers and a consistency check, with an event log proving each step. The page
also states what is restored, what never happens on return, and the checks and
limits.

Inline script parse check:

```text
$ node -e "const fs=require('fs');const s=fs.readFileSync('/tmp/spaceport-briefing-c4d.html','utf8');const m=s.match(/<script>([\s\S]*?)<\/script>/);new Function(m[1]);console.log('inline script parses')"
inline script parses
```

Read back after publishing version 3 and attaching the frames:

```text
$ artifact get spaceport-briefing-c4d
{
  "slug": "spaceport-briefing-c4d",
  "title": "#764 · Briefing C4D — GPUI restore the visit after Terminal",
  "owner": "clint@2389.ai",
  "visibility": "everyone",
  "kind": "page",
  "comments": "on",
  "version": 3
}

$ artifact get spaceport-briefing-c4d --json | ...
3 ['briefing-return-after.png', 'briefing-return-before.png', 'briefing-surface-after.png', 'briefing-surface-before.png']

$ curl -fsS -o /tmp/c4d-readback.html -w "page %{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/
page 200 61873

$ grep -c "briefing-return-after.png" /tmp/c4d-readback.html
1

$ grep -c "Restarted daemon" /tmp/c4d-readback.html
1

$ for n in briefing-return-before.png briefing-return-after.png briefing-surface-before.png briefing-surface-after.png; do curl -fsS -o /dev/null -w "$n %{http_code} %{size_download}\n" "https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/@files/$n"; done
briefing-return-before.png 200 153037
briefing-return-after.png 200 149814
briefing-surface-before.png 200 84053
briefing-surface-after.png 200 84089
```

## Decision: record on Terminal, restore by stable key, spend once

- **Where the record lives.** One window owns one
  `briefing::return_path::DesktopReturn` (`ReturnPath<ConnectTarget, Unnamed,
  Unnamed>`), a field beside `briefing_surface`. `DesktopVisit` is
  `VisitReturn<ConnectTarget, Unnamed, Unnamed>`: Herdr 1 rows name no
  herdr-core terminal and no provider conversation, so both parts are
  `Unnamed`. The record lives only in memory; a restart loses it.
- **The leave is the explicit Terminal open.** Only `open_briefing_terminal`
  records a visit, and only after `navigate_endpoint` accepted the navigation
  (a blocked dialog, a refused row or a refused verified open keeps the surface
  and records nothing). All Terminal paths — the **Terminal** control, the
  `cmd-enter`/`ctrl-enter` chord from the detail or a header control, and the
  row chord — end in that one function. Escape and **Back to terminal** close
  the surface back to the terminal it covered without recording a visit.
- **What is recorded.** The chosen row's stable key as the visit's session and
  selection (`VisitReturn::with_selection`), the connection generation from
  `endpoint.briefing_attachment().generation()`, the list anchor
  (`ListAnchor::new(top_row_key, pixels_past_its_start)`) and, while the
  viewport top was inside the detail, the whole pixels the detail had scrolled
  past its start (`None` while the person was reading the roster rows or above
  them, so a detailed offset of zero at the detail's own start is kept apart
  from the list's top). No text, cells or input are recorded; no draft target is
  named because the window keeps none.
- **How the reading position is observed.** The roster rows and the chosen
  row's detail are drawn in one scroll column. `RosterList` records the window
  bounds of every row its last frame laid out (keyed by the row's session), and
  `RosterDetail` records the detail's bounds, both from
  `on_children_prepainted`; the surface's `ScrollHandle` is tracked on
  `briefing-roster-scroll`. `Reading::observe` turns the viewport top, row
  bounds and detail bounds into the place the person was reading, in whole
  window pixels: the row the viewport top was in and the pixels past its start,
  or the pixels the detail had scrolled past its start. A viewport top above
  the first row is the list's start and names no row.
- **The return is the next Briefing open.** `prepare_briefing` calls
  `ReturnPath::restore(&live, generation)` with the endpoint's live row keys in
  list order (`Endpoint::briefing_keys`) and its connection generation. The
  record is spent by the read. `restored_reading` takes the returned selection
  index, its anchor row key and its detail offset: a recorded detail offset
  (zero included, the detail's own start) is where the person was reading in the
  detail and wins over the list anchor; otherwise the anchor row is the place.
  `VisitController::choose_row` opens the restored row's visit on the current
  reading and prepares its detail again, so the chosen detail comes back with
  its own row and no marker moves; the reading position is kept only when that
  row opens, so a refused row takes no scroll spot with it.
- **The clicked row seeds only what the record does not restore.** When the
  record resolves no selection (no visit waited, another generation, another
  host or boot, a missing or ambiguous row), the clicked sidebar row's
  `briefing_selection(pane)` seeds a fresh visit exactly as before. A returning
  open whose entry row is a same-named neighbour still restores the session the
  person left, by stable key.
- **Applying the reading position.** `render_briefing_surface` calls
  `settle_restored` before drawing. The frame that restores a row has no bounds
  of its own to settle over, so the surface waits one frame, asks for it with
  `cx.notify()`, and on the next frame computes the offset with
  `Spot::offset_in` — keeping the named row (or the detail) at the same
  distance under the viewport top, clamped to the scroll's limits — and sets it
  on the surface's `ScrollHandle`. A place the restored frame did not lay out
  is dropped rather than guessed at.
- **A changed generation or daemon boot inherits nothing.** The client's
  `SessionKey::revalidate` marks every part stale in another generation, another
  host or another daemon boot, so `restore` returns no session, selection,
  anchor or draft, and `Returned.detail` is unset. The window falls back to the
  clicked row: fresh visit, top of the list, detail prepared from the new
  reading. No input is written, no record is replayed and no draft exists to
  carry.
- **Draft, honestly.** GPUI's main window keeps no unsent terminal input for a
  pane: terminal keys are forwarded to the daemon as they are typed, beyond the
  existing bounded projection-gap hold queue (`window/pending_input.rs`, at
  most 256 transient events that leave only for the focused target when a gap
  closes), which is not a draft store. The Briefing rows carry no provider
  conversation (`SessionKey<ConnectTarget, Unnamed, Unnamed>`). This slice therefore records
  no draft target; the client record's withholding is pinned at the
  `return_path` layer with a conversation-bearing key (`with_draft` resolves no
  draft for a Herdr 1 key on the same generation and none on another
  generation). The chat composer draft store is herdr-acp chat state keyed by a
  chat target, not a Briefing visit.
- **Never on return.** Restoring queues no navigation, writes no input, opens
  no preview or replacement session, makes no second connection and advances no
  review marker. The surface still takes the keyboard as it did before.

## What changed

New files:

- `crates/spaceport-gpui/src/briefing/tests/return_path.rs`: the window-level
  return tests (7 tests) in a new topic file, starting `use super::*;`.
- `docs/spaceport/evidence/briefing-c4d.md`: this evidence record.

Modified files:

- `crates/spaceport-gpui/src/briefing.rs`: removed the dated `#764` dead-code
  allowance on `mod return_path` (the module is now called by the window).
- `crates/spaceport-gpui/src/briefing/return_path.rs`: added
  `DesktopVisit`/`DesktopReturn` aliases, `Reading` (`observe`, `detail`,
  `visit`), `Spot` (`offset_in`) and the whole-pixel helpers; docs now describe
  the desktop surface's observed positions and that this window records no
  draft. `ReturnPath::leave`/`restore` are unchanged.
- `crates/spaceport-gpui/src/briefing/roster_list.rs`: `RosterList` records the
  rows its last frame laid out (`on_children_prepainted` on the rows list,
  cleared at the start of each render) and exposes them as `drawn()`.
- `crates/spaceport-gpui/src/briefing/roster_detail.rs`: `RosterDetail` records
  the drawn detail's bounds (`on_children_prepainted` on the roster-detail
  section) and exposes `drawn_rows()`/`detail_bounds()`.
- `crates/spaceport-gpui/src/briefing/surface.rs`: `BriefingSurface` gains the
  tracked `ScrollHandle`, the pending `Spot`, the one-frame settle and
  `leaving`; `prepare_briefing` reads the waiting visit and restores or seeds
  from the clicked row; `open_briefing_terminal` records the visit after a
  successful navigation; `render_briefing_surface` tracks the scroll, settles
  the restored position and adds the module's return paragraph; two
  `#[cfg(test)]` accessors expose the scroll handle and drawn frame for tests.
- `crates/spaceport-gpui/src/briefing/tests.rs`: declares `mod return_path;`.
- `crates/spaceport-gpui/src/briefing/return_path/tests.rs`: 10 new unit tests
  added to the existing 15 (25 total at the first commit; 26 after the
  follow-up's detail-start test) for the observed reading, the restored spot
  (row, detail, missing place, limits), a moved list resolving its own session,
  and a desktop key carrying no draft.
- `crates/spaceport-gpui/src/endpoint/list.rs`: `Endpoint::briefing_keys`, the
  live row keys in list order for a return.
- `crates/spaceport-gpui/src/window.rs`: the window's `briefing_return` field.
- `crates/spaceport-gpui/src/window/construct.rs`,
  `crates/spaceport-gpui/src/sidebar/layout_tests.rs`: initialise the field.

Not touched: `spaceport-client` (the return model, `VisitReturn`, `Restored`,
`ListAnchor` and `SessionKey::revalidate` are used as they are), the i18n
catalog (no new visible words), `mobile/`, `control/` and `cli/`. The existing
open-frame fixtures are unchanged; the follow-up adds the return-trip capture
fixture (see **Review follow-up** and **Real native frames**).

Diff stat (before this evidence file; the new test file is untracked):

```text
 crates/spaceport-gpui/src/briefing.rs              |   4 -
 crates/spaceport-gpui/src/briefing/return_path.rs  | 163 ++++++++++++-
 .../src/briefing/return_path/tests.rs              | 256 +++++++++++++++++++++
 .../spaceport-gpui/src/briefing/roster_detail.rs   |  28 ++-
 crates/spaceport-gpui/src/briefing/roster_list.rs  |  23 ++
 crates/spaceport-gpui/src/briefing/surface.rs      | 153 +++++++++++-
 crates/spaceport-gpui/src/briefing/tests.rs        |   1 +
 crates/spaceport-gpui/src/endpoint/list.rs         |  17 ++
 crates/spaceport-gpui/src/sidebar/layout_tests.rs  |   1 +
 crates/spaceport-gpui/src/window.rs                |   3 +
 crates/spaceport-gpui/src/window/construct.rs      |   1 +
 11 files changed, 634 insertions(+), 16 deletions(-)
```

New files not in that diff stat: `briefing/tests/return_path.rs` (711 lines)
and this evidence file.

## New deterministic regression tests

All synthetic fixtures, the injected Briefing clock (`set_briefing_clock_for_test`),
no sleeps and no daemon.

Window tests (`briefing::tests::return_path`, 7):

- `each_same_named_session_round_trips_to_its_own_row_detail_and_pane`: two
  Mira rows (working, waiting). Terminal from the first Mira opens `Pane("p0")`
  in one endpoint and the same generation; returning through the sidebar row
  restores the first Mira's row, detail and pane. Choosing the second Mira and
  repeating the trip restores the second Mira's row and waiting detail, and its
  Terminal opens `Pane("p1")`. No input is queued, no second connection is made,
  the snapshot pointer and generation stay, and both markers stay unread.
- `a_return_through_the_same_named_neighbour_restores_the_visit_left_and_spends_it`:
  choose the second Mira, Terminal (`Pane("p1")`), then return through the
  first Mira's sidebar row. The restored row is the second Mira (by its stable
  key), with its waiting detail; the return queues no navigation and writes no
  input. After Escape, the next open is the clicked first Mira's fresh visit:
  the record was spent.
- `a_terminal_trip_keeps_the_list_reading_position`: 24 rows and a scrolled
  roster (`-150px`). The viewport top's row key and pixels-past-start return
  exactly to the same place after Terminal and the return; chosen row, detail
  and markers restored; no navigation or input on the return.
- `a_terminal_trip_keeps_the_detail_reading_position`: 17 readings make the
  detail taller than a 900×300 window; scrolling to the end puts the viewport
  top inside the detail. The detail offset (pixels past the detail's start) and
  the scroll offset come back after the Terminal trip.
- `a_return_anchors_the_reading_position_to_the_same_row_when_the_list_moves`:
  the same scrolled roster, then a newer reading (revision 8) drops the first
  session while the person is in the terminal. The return scrolls further down
  so the same row stays at the same pixels-past-start under the viewport top,
  and the restored selection is the second Mira.
- `a_changed_connection_generation_restores_no_part_of_the_visit`: after the
  Terminal trip, the endpoint counts another connection start with the same
  rows. Returning through the first Mira's row restores nothing: the clicked
  row seeds a fresh visit, its working detail, the top of the list (no reading
  position), no input, no navigation, markers untouched.
- `a_restarted_daemon_lists_new_sessions_so_the_old_visit_is_withheld`: another
  daemon boot relists the panes (the second Mira reported idle). Returning
  through its row shows the new boot's own reading and detail, at the top of
  the list, with no old selection, position, draft or marker.

Record-layer tests (`briefing::return_path::tests`: 10 added to the existing
15 = 25 at the first commit; the follow-up adds
`a_reading_at_the_detail_start_comes_back_at_the_detail_not_the_list_top`, 26
total = 15 existing + 11):

- `a_reading_above_the_first_row_names_no_row`,
  `a_reading_inside_a_row_keeps_the_row_and_pixels_past_its_start`,
  `a_reading_past_every_row_holds_the_last_row_at_its_end`,
  `a_reading_inside_the_detail_keeps_the_detail_pixels_past_its_start`: the
  observed reading, including clamping the detail offset to its height.
- `a_reading_at_the_detail_start_comes_back_at_the_detail_not_the_list_top`
  (follow-up): a viewport top exactly at the detail's start records
  `detail: Some(0), row: None`, comes back as `Returned.detail = Some(0)` with
  its row, and `Spot::Detail { past: 0 }` scrolls to the detail's own start
  rather than the list's top.
- `a_spot_puts_the_same_row_back_at_the_same_place`,
  `a_spot_puts_the_detail_back_at_its_own_offset`,
  `a_spot_is_dropped_when_its_place_is_not_laid_out`,
  `a_spot_clamps_to_the_surface_limits`: `Spot::offset_in` anchors by row key
  (a row added above moves the offset by 25px), restores the detail offset, and
  drops or clamps what the layout does not hold.
- `a_desktop_return_resolves_its_own_session_after_the_list_moves`: after the
  two sessions swap order, the restored selection and anchor resolve to their
  own rows, not their old indexes.
- `a_desktop_row_names_no_conversation_so_it_carries_no_draft`: a Herdr 1 key
  with `with_draft` restores its selection and no draft, and a changed
  generation restores nothing at all (`Match::Stale`).

Existing tests still pass, including the 13 surface tests, 8 shortcut tests,
roster list/detail tests and both existing return-path draft tests.

## Checks run

Run from `/Users/clint/code/spaceport/.worktrees/764-briefing-c4d` on macOS
(arm64), base `5f36246027`, tip `db0cd095ce` plus this follow-up.

`cargo test --locked -p spaceport-gpui --bin spaceport -- briefing:: endpoint:: sidebar::layout_tests::agent_entry:: window:: agent_entry::`

```text
test result: ok. 1354 passed; 0 failed; 0 ignored; 0 measured; 4250 filtered out; finished in 14.26s
```

`cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::`

```text
test result: ok. 427 passed; 0 failed; 0 ignored; 0 measured; 5177 filtered out; finished in 18.20s
```

`just check-spec && just check-file-size && just check-sorted && just check-conventions && just check-i18n && just format-check`

```text
scripts/check-spec.sh
......................................................
----------------------------------------------------------------------
Ran 54 tests in 1.481s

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
  "local_file_links_checked": 660,
  "schema_validation": "not_run",
  "schema_examples": 0,
  "application_scenarios_executed": 10,
  "application_legs_executed": 10,
  "adapter_journey_cells": 5,
  "adapter_journey_cells_qualified": 0,
  "checked_at_utc": "2026-12-21T13:37:17.268113+00:00"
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
Ran 12 tests in 0.026s

OK
python3 scripts/check-conventions.py
PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_check_i18n.py
...................
----------------------------------------------------------------------
Ran 19 tests in 0.004s

OK
python3 scripts/check-i18n.py
2558 messages in 116 files are valid and used.
cargo fmt --all -- --check
```

`cargo clippy --locked -p spaceport-gpui --all-targets -- -D warnings`

```text
    Checking spaceport-gpui v0.1.0 (/Users/clint/code/spaceport/.worktrees/764-briefing-c4d/crates/spaceport-gpui)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.14s
```

No findings. (The test binary's link prints the existing macOS `__eh_frame
section too large` linker warning, which is not a clippy finding.)

### Real native frames (WindowServer capture)

This machine has an active WindowServer and console session. Two daemon-free
fixtures ran before (base `5f36246027`, with the branch's production files
reverted to base and the fixture code kept) and after (this branch):

- `native_briefing_surface_frame` — the existing static first-open frame. Its
  Briefing region is byte-identical between base and branch.
- `native_briefing_return_frame` — the **return trip**: the same fixture code
  opens Briefing on the second Mira of two same-named sessions, scrolls the
  roster, leaves for that row's existing terminal through the window's own
  `open_briefing_terminal`, draws the terminal frame, returns to Briefing
  through the first Mira's row and saves what the return shows. On base the
  clicked first Mira is chosen at the top of the list with no detail in view; on
  this branch the visit left is restored by its stable key — the second Mira
  (waiting) is chosen, its detail shows and the scrolled reading position is
  back.

Before (base `5f36246027`):

```sh
# production files reverted to base for this run, then restored from HEAD
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-764-captures/return/before \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_briefing_return_frame -- --ignored --nocapture --test-threads=1

HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-764-captures/before \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_briefing_surface_frame -- --ignored --nocapture --test-threads=1
```

```text
test briefing_return::native_briefing_return_frame ... BRIEFING RETURN baseline saved: /tmp/spaceport-764-captures/return/before/briefing-return.png (1200x781)
BRIEFING RETURN native PASS: the real window back in Briefing after its terminal: the same-named visit, its detail and the reading position

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 3.03s

test briefing_surface::native_briefing_surface_frame ... BRIEFING SURFACE baseline saved: /tmp/spaceport-764-captures/before/briefing-surface.png (1200x781)
BRIEFING SURFACE native PASS: the real window with Briefing open: duplicate names, observation ages, a chosen row and its detail

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 2.90s
```

After (this branch):

```sh
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-764-captures/return/after \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_briefing_return_frame -- --ignored --nocapture --test-threads=1

HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-764-captures/after \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_briefing_surface_frame -- --ignored --nocapture --test-threads=1

cargo test --locked -p spaceport-gpui --features integration-test --test live_gui briefing_return
```

```text
test briefing_return::native_briefing_return_frame ... BRIEFING RETURN baseline saved: /tmp/spaceport-764-captures/return/after/briefing-return.png (1200x781)
BRIEFING RETURN native PASS: the real window back in Briefing after its terminal: the same-named visit, its detail and the reading position

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 2.90s

test briefing_surface::native_briefing_surface_frame ... BRIEFING SURFACE baseline saved: /tmp/spaceport-764-captures/after/briefing-surface.png (1200x781)
BRIEFING SURFACE native PASS: the real window with Briefing open: duplicate names, observation ages, a chosen row and its detail

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 50 filtered out; finished in 2.94s

test briefing_return::the_briefing_return_route_leaves_its_core_socket_inside_the_sandbox_unbound ... ok
test briefing_return::the_briefing_return_route_names_the_directory_the_run_asked_for ... ok

test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 48 filtered out; finished in 0.01s
```

PNG SHA-256 and pixel comparison (synthetic 1200×781 frames, private capture
directory):

```text
open-before   (1200, 781) 8f02ff58c5806763349c3c19b539c9b0c7020bfaac536bab55ea5fa4f4118227
open-after    (1200, 781) 535872e7fa196903a8097a86bb68b9d98f2619c7904d94413af03b985acacba2
return-before (1200, 781) b97f2a5662f0acfa370f2d0fbe1b9ba058e1f11e612bb8fe31bc1714f899296e
return-after  (1200, 781) 02e18ab313f31fd1583b16ebb82f28182342db2aa3ec53522b407f7846d5b819

open frame before vs after: differing pixels: 76
  bbox: 52 94 59 510
open frame Briefing region x>=275 identical: True
return frame before vs after: differing pixels: 80425
  bbox: 52 94 1191 736
open-before (1200, 781) 8f02ff58c5806763349c3c19b539c9b0c7020bfaac536bab55ea5fa4f4118227
open-after (1200, 781) 535872e7fa196903a8097a86bb68b9d98f2619c7904d94413af03b985acacba2
return-before (1200, 781) b97f2a5662f0acfa370f2d0fbe1b9ba058e1f11e612bb8fe31bc1714f899296e
return-after (1200, 781) 02e18ab313f31fd1583b16ebb82f28182342db2aa3ec53522b407f7846d5b819
```

The open frame is unchanged (the Briefing region x ≥ 275 is byte-identical;
the only differing pixels are the sidebar's own mark column, which also differs
between two runs of one build). The return frame differs across the Briefing
surface: before shows the clicked first Mira chosen at the top of the roster
with no detail visible; after shows the roster still scrolled (from Agent 4),
the second Mira chosen by its stable key and its waiting detail drawn below the
rows.

All four PNGs were uploaded to the mockup page through the artifact-host
attachments endpoint and linked from the page:

```sh
curl -sS -X PUT "https://artifacts.folk-fujita.ts.net/api/v1/artifacts/spaceport-briefing-c4d/attachments/<name>" \
  -H 'Content-Type: image/png' --data-binary @<file>
```

```text
briefing-return-before.png  -> 201, 153037 bytes, sha256 b97f2a5662f0acfa370f2d0fbe1b9ba058e1f11e612bb8fe31bc1714f899296e
briefing-return-after.png   -> 201, 149814 bytes, sha256 02e18ab313f31fd1583b16ebb82f28182342db2aa3ec53522b407f7846d5b819
briefing-surface-before.png -> 201,  84053 bytes, sha256 8f02ff58c5806763349c3c19b539c9b0c7020bfaac536bab55ea5fa4f4118227
briefing-surface-after.png  -> 201,  84089 bytes, sha256 535872e7fa196903a8097a86bb68b9d98f2619c7904d94413af03b985acacba2
```

Page links (all read back 200, sizes above):

- <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/@files/briefing-return-before.png>
- <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/@files/briefing-return-after.png>
- <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/@files/briefing-surface-before.png>
- <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/@files/briefing-surface-after.png>

The captured PNGs also stay in the private capture directory and are not
committed.

## Failure cases found

No product defect was found in this slice; the new and existing tests pin:

- **Same-named sessions.** Both Mira rows round-trip to their own row, detail
  and exact pane; returning through the first Mira's row restores the second
  Mira's visit (by stable key) rather than the clicked neighbour, and its
  Terminal still opens `Pane("p1")`.
- **Changed generation.** Another connection start with identical rows restores
  no selection, no reading position and no detail; the clicked row seeds a
  fresh visit and no input is written or replayed.
- **Restarted daemon.** A new daemon boot relisting the same pane ids restores
  nothing of the old visit: the new reading's own session and detail show, at
  the top of the list, and the old marker is gone.
- **Moved list.** A newer reading that drops an earlier row shifts the restored
  scroll offset so the anchored row stays at the same distance under the
  viewport top; the restored selection is the session left, not its old index.
- **Spend once.** A return through another row still reads the record; the next
  open after that seeds the clicked row, so a returned visit is never offered
  twice.
- **No preview, replacement, replay or marker move.** Every successful trip
  records one `NavigationTarget::Pane(exact pane)`, drops the surface for the
  terminal, keeps one endpoint, the same generation and the same snapshot
  pointer, writes and queues no input, and leaves both markers unread.
- **Dropped places.** A `Spot` whose row or detail the restored frame did not
  lay out restores no offset; the detail offset is clamped to the detail's
  height and the scroll offset to the surface's limits.

Environment/coverage limits, not product defects:

- The return capture drives the real window through the window's own
  `open_briefing_terminal` and `open_briefing_for_capture` accessors rather than
  a synthetic click; the visible result in the returned frame is the same row,
  detail and reading position the window tests pin.
- The mockup was published (version 3, with the native frames attached and
  linked) and awaits a human/peer mockup review; the work itself was reviewed
  (see **Review follow-up**).
- `cargo clippy --features integration-test --all-targets` was not run; the
  default `--all-targets` clippy run is clean and the integration-test test
  binary compiled and ran.

## Not run

- Full `just ci`, full workspace tests, release builds, Windows and Linux
  checks, and `--all-features` clippy (`Sparkle.framework` absent locally).
- Live keyboard, VoiceOver / AccessKit announcements, large-text and RTL layout
  checks on the return; the assertions here are headless window tests, a11y
  tree checks and the interactive mockup.
- Real multi-host, disabled, replaced-target, offline and duplicate-name
  journeys from `docs/briefing-rollout.md` (#770–#775); no daemon or real
  terminal was launched.
- Live interaction with a real terminal's own scrollback or input across the
  trip; the terminal is only navigated to by the existing `navigate_endpoint`.

## Limits

- The mockup, fixtures and native frames are synthetic and daemon-free; the
  frames hold no personal terminal text, path or host name and were written to
  a private capture directory.
- The record is in memory only and lives for one window's lifetime; a restart
  loses it, as the client model states.
- The desktop window records no draft target: it keeps no unsent terminal input
  for a pane and its Herdr 1 rows name no provider conversation. The client
  record's draft restore and withholding are pinned at the record layer, not
  demonstrated in this window.
- The reading position is observed in whole window pixels from the last drawn
  frame's row and detail bounds. A leave before the surface has drawn a frame
  records the chosen row alone (so the row still returns, at the top of the
  list), and a viewport top above the first row records no row. A viewport top
  at the detail's start records `detail: Some(0), row: None` and comes back at
  the detail's start, not the list's top.
- The detail's offset is applied over the restored frame one frame after the
  restore (the surface asks for that frame), because the restored frame's rows
  and detail have no bounds before it lays out.
- The native frames are one window width (1200×781) and the default dark theme;
  the return frame uses synthetic names, panes, keys and times only.
- The record is memory-only, the GPUI window carries no draft target by design
  (no unsent terminal input store for a pane; Herdr 1 rows name no
  conversation), and Windows/Linux, `--all-features` clippy, full `just ci`,
  live keyboard/VoiceOver/large-text/RTL and the live multi-host rollout
  journeys (#770–#775) remain deferred or human checks.

## Links

- Issue #764: <https://github.com/2389-research/spaceport/issues/764>
- Mockup (slug `spaceport-briefing-c4d`):
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/>
- Native return frames:
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/@files/briefing-return-before.png>,
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4d/@files/briefing-return-after.png>
- Sibling evidence: `docs/spaceport/evidence/briefing-b6d.md` (detail and Mark
  reviewed, #758), `docs/spaceport/evidence/briefing-c2d.md` (terminal chord,
  #761), `docs/spaceport/evidence/briefing-b5d.md` (roster surface, #752)

## Review follow-up

Review round on `db0cd095ce`: **core APPROVE** with P2s only, and
**tests/evidence COMMENT** with one P1 (process/capture) and P2s. This
follow-up resolves them:

- **P1 — the restored frame had no native capture; PNGs only in `/tmp`.**
  Resolved (option a). Added the opt-in daemon-free fixture
  `smoke_briefing_return.rs` (`HERDR_TEST_BRIEFING_RETURN_SHOT`, frame
  `briefing-return.png`), registered in `smoke.rs`'s `fixtures!` table and
  routed through `live_gui.rs` (`Fixture::BriefingReturnShot`, with route tests
  in `tests/live_gui/briefing_return.rs`). It drives the real window: open
  Briefing on the second Mira, scroll the roster, leave for that row's terminal
  through `open_briefing_terminal`, draw the terminal frame, return through the
  first Mira's row and save the returned surface. It uses only APIs that exist
  on base, so the same fixture ran on base `5f36246027` (before) and this branch
  (after). The visible difference is the restored visit: before shows the
  clicked first Mira at the top of the list with no detail; after shows the
  roster still scrolled, the second Mira chosen by its stable key and its
  waiting detail. All four PNGs (return before/after and open-frame
  before/after) were attached to the mockup through the artifact-host
  attachments API (`PUT /api/v1/artifacts/spaceport-briefing-c4d/attachments/
  <name>`, 201 each), embedded in page version 3 and read back 200 from
  `@files/<name>`; see **Real native frames**.
- **P2.1 — evidence test counts.** Corrected: `return_path/tests.rs` held 25
  tests at `db0cd095ce` (15 existing + 10 added by this lane, not 12 added to
  17). This follow-up adds one more
  (`a_reading_at_the_detail_start_comes_back_at_the_detail_not_the_list_top`),
  for 26 total (15 existing + 11).
- **P2.2 — evidence wording on terminal input.** Qualified: the window keeps no
  unsent terminal input for a pane beyond the existing bounded projection-gap
  hold queue (`window/pending_input.rs`, at most 256 transient events that leave
  only for the focused target when a gap closes), which is not a draft store.
- **P2.3 — reading position kept when `choose_row` refuses.** The restore
  branch now sets `surface.restored = spot` only when
  `VisitController::choose_row` returns `Ok`; a refused row takes no scroll spot
  with it. No window fixture reaches that refusal (the restored selection is
  read from the same live roster the visit opens against, and `Visit::open`'s
  attachment/records/resolution checks hold for it), so the guard is pinned by
  the code path rather than a test; the existing refused-row notices and
  behavior are unchanged.
- **P2.4 — viewport top exactly at `detail.top()` restored at the list top.**
  Fixed rather than only documented: `ReturnPath::leave` now takes
  `detail: Option<u32>` (and `Reading`/`Returned` carry `Option<u32>`), where
  `None` is a leave reading the rows or above them and `Some(past)` is a leave
  reading the detail, zero at its own start. `restored_reading` treats any
  recorded detail offset (zero included) as the detail's position, so the
  return scrolls to the detail's start. Pinned by the new record-layer test and
  the existing detail-offset tests.
- **P2.5 — mockup conflated generation and boot.** Split in page version 3:
  **Changed generation · withheld (same daemon)** reconnects (generation + 1,
  same boot and keys) and **Restarted daemon · withheld (new boot)** relists the
  panes as new session keys; the action bar and event log distinguish them, and
  the evidence's mockup case list notes the split.
- **P2.6 — review follow-up and limits.** This section records both verdicts,
  these dispositions, the capture resolution and the standing limits
  (memory-only record; no GPUI draft target by design; Windows/Linux,
  `--all-features` clippy and full `just ci` deferred; live keyboard/VoiceOver/
  large-text/RTL and the rollout journeys are human checks).

Follow-up files (before this evidence update):

```text
 crates/spaceport-gpui/src/briefing/return_path.rs  | 40 +++++++++-------
 .../src/briefing/return_path/tests.rs              | 56 ++++++++++++++++++----
 crates/spaceport-gpui/src/briefing/surface.rs      | 25 ++++++----
 crates/spaceport-gpui/src/smoke.rs                 |  2 +
 crates/spaceport-gpui/tests/live_gui.rs            | 40 ++++++++++++++++
 5 files changed, 129 insertions(+), 34 deletions(-)
```

(stats from `git diff --stat -- . ':(exclude)docs/spaceport/evidence/briefing-c4d.md'`
before this evidence update)

New files not in that diff stat: `crates/spaceport-gpui/src/smoke_briefing_return.rs`
(202 lines) and `crates/spaceport-gpui/tests/live_gui/briefing_return.rs` (54
lines).

Re-run after the follow-up (verbatim in **Checks run** above): the `briefing::
endpoint:: sidebar::layout_tests::agent_entry:: window:: agent_entry::` suite
(1354 passed), the `sidebar::` suite (427 passed), `just check-spec && just
check-file-size && just check-sorted && just check-conventions && just
check-i18n && just format-check` (all pass), `cargo clippy --locked -p
spaceport-gpui --all-targets -- -D warnings` (clean), the two native captures
(before/after) and the `briefing_return` route tests (2 passed).
