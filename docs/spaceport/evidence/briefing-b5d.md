# Briefing B5D: GPUI Briefing roster and observation age (#752)

Base `5274eadfe519375c1fd69cf127caff699908862a` (`origin/main`, after the merged
Android sibling #754), branch `feat/752-briefing-b5d`, worktree
`/Users/clint/code/spaceport/.worktrees/752-briefing-b5d`. The branch started
from `d12c887c4e` and was rebased onto `origin/main` before the final checks.
This change wires the existing desktop roster, list and selection components
(`crates/spaceport-gpui/src/briefing/{list,roster_list,selection,open}.rs`) into
the GPUI window's production flow, records the entry-gate decision for the
roster slice, adds a native capture of the wired window, and adds deterministic
window tests for stable-key selection, observation ages, each stated state and
the exact Terminal target. The detail and **Mark reviewed** are #758 and are not
built here.

## Mockup

Published interactive page (self-contained, synthetic data only, no network,
slug `spaceport-briefing-b5d`):

<https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5d/>

The page switches between **Before · existing navigation** and
**After · Briefing roster** across four synthetic states:

- **Duplicate names**: two rows both named Mira (`working` and
  `waiting for you`) with observation ages. Clicking the second row selects that
  row's stable key; Terminal is the separate target and opens that row's pane.
- **No agents**: the reading states
  “No agents are running on this machine. Open a terminal here and start an
  agent; Briefing lists it once it runs.” with no rows and no Terminal target.
- **Offline / retained**: “Showing what this device last reported. Its
  connection is down.” beside the rows with ages; Terminal refuses with
  “This window cannot verify the agent's pane, so no terminal opens.”
- **Stale selection**: after a daemon restart the old selection states
  “The agent you chose is no longer listed.” with no Terminal target and no
  substitute row.

It also states the before/after behavior, keyboard path (Tab, Enter/Space,
Escape), accessibility labels (agent name, status and observation age; no key
parts; Terminal names the agent and device) and that detail/Mark reviewed are
#758.

The page also embeds the two native frames as attachments (see **Review
follow-up**):

- before: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5d/@files/briefing-roster.png>
- after: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5d/@files/briefing-surface.png>

Read back after publishing (after adding the native frames):

```text
$ curl -fsS -o /tmp/b5d-readback3.html -w "%{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5d/
200 45168

$ artifact get spaceport-briefing-b5d
{
  "slug": "spaceport-briefing-b5d",
  "title": "#752 \u00b7 Briefing B5D \u2014 GPUI roster surface mockup",
  "owner": "clint@2389.ai",
  "visibility": "everyone",
  "kind": "page",
  "url": "https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5d/",
  "version": 2,
  "published": false
}
```

The initial publish read back as `200 43409` before the frames were attached.

## Decision: the entry gate for the roster slice

The previous gate said this window drew no Briefing
(`agent_entry::BRIEFING_DRAWN = false`), so a Briefing choice opened the pane the
row always opened (#823, D5D entry preference). With #752 the roster surface is
reachable, so that statement is no longer true:

- `BRIEFING_DRAWN` is `true`. The concept stays “this build draws an agent's
  Briefing”, not “the detail exists”: the roster is drawn here, the detail is
  #758 and wires its own surface next.
- `agent_entry::opens_pane(config, visit, briefing_drawn)` keeps its rule and
  its tests: an explicit Terminal shortcut and a restored window always answer
  `true`; a build with `briefing_drawn = false` always answers `true`; only a
  saved `AgentEntry::Briefing` choice with a selection on a build that draws
  Briefing answers `false`.
- Consequences in this build: `agent_entry = "existing"` (the shipped default)
  still opens the agent's pane from the sidebar as before. With
  `agent_entry = "briefing"` saved, clicking an agent row opens the Briefing
  roster surface with that session selected by its stable key, queues no focus
  request, reads no snapshot and reconnects nothing.
- The roster's Terminal control is a separate accessible target. It resolves the
  selected key through `briefing::open::selection_to_focus` (exact stable-key
  resolution first, then the existing verified-pane resolver against the
  snapshot the window shows) and dispatches through the existing
  `navigate_endpoint`, the same path a sidebar row uses. A stale key, a reading
  without a snapshot to verify against, an ambiguous pane and the other open
  refusals open nothing and state why; no substitute pane is focused.
- Opening or closing Briefing never writes terminal input, spawns a process,
  starts a preview or replacement session, replays a command or marks anything
  reviewed. Escape and **Back to terminal** return to the terminal the surface
  covered without queuing navigation.

## What changed

New files:

- `crates/spaceport-gpui/src/briefing/surface.rs`: the open Briefing surface
  state and window methods (`open_briefing`, `close_briefing`,
  `open_briefing_terminal`, `render_briefing_surface`, key handling). It reuses
  `RosterList` and `List::prepare`, keeps one `Selection` (the surface's one
  selection owner), names rows from the endpoint's own snapshot, shows the
  observation age through the existing `age_text`, and draws Terminal and
  **Back to terminal** as separate controls. The sidebar remains the agent list;
  no second permanent list or home screen is created.
- `crates/spaceport-gpui/src/briefing/tests/surface.rs`: six window tests
  (below).
- `crates/spaceport-gpui/src/endpoint/capture.rs` (only under
  `integration-test` on macOS): installs a synthetic polled snapshot for the
  native capture fixture.
- `crates/spaceport-gpui/src/smoke_briefing_surface.rs`: the opt-in
  `HERDR_TEST_BRIEFING_SURFACE_SHOT` `--sidebar-test` fixture that opens the
  roster in the real window and saves `briefing-surface.png`.
- `crates/spaceport-gpui/tests/live_gui/briefing_surface.rs`: the ignored
  native capture test and its two non-ignored sandbox-route tests.

Wired files:

- `crates/spaceport-gpui/src/window.rs`, `window/construct.rs`,
  `window/render.rs`: the window owns `briefing_surface: Option<BriefingSurface>`;
  while it is open, `render_body` draws it across the body with the sidebar
  intact.
- `crates/spaceport-gpui/src/sidebar/render/agent_rows.rs`,
  `sidebar/view/ambient.rs`: `visit_agent` now takes the window, opens the
  Briefing surface instead of the pane when the entry choice says so, and keeps
  the existing pane navigation otherwise (including the fleet-garden pointer
  shortcut).
- `crates/spaceport-gpui/src/window/commands.rs`, `endpoint.rs`: any navigation
  drops an open Briefing surface, and the Terminal action uses
  `navigate_endpoint`.
- `crates/spaceport-gpui/src/endpoint/list.rs`,
  `endpoint/briefing_open.rs`, `briefing/open.rs`: `briefing_selection`,
  `briefing_name`, `briefing_open_selection` and
  `open::selection_to_focus`. The entry criteria in `open.rs` now also resolve
  the exact stable key before verifying the pane. Dead-code allowances the wired
  surface now calls were removed (`briefing/list.rs`, `briefing/roster_list.rs`
  and the unused impl-level allowance in `endpoint/list.rs`; the remaining
  detail-slice methods keep dated per-item allowances for #758).
- `crates/spaceport-gpui/src/endpoint/fixtures.rs`: the deterministic test
  helper `read_snapshot_for_test` and `briefing_observed_at_for_test`, so window
  tests use an injected clock and no daemon.
- `crates/spaceport-gpui/src/agent_entry.rs`, `agent_entry/tests.rs`,
  `sidebar/layout_tests/agent_entry.rs`: the entry gate decision above and its
  updated assertions.
- `crates/spaceport-gpui/src/smoke.rs`,
  `crates/spaceport-gpui/src/smoke_roster.rs`,
  `crates/spaceport-gpui/tests/live_gui.rs`: fixture registration and harness
  plumbing for the new native capture; the existing isolated roster frame
  documentation now says the window draws the roster since #752.
- `crates/spaceport-i18n/locales/en-US/briefing.ftl`: the surface title, aria
  label, close and Terminal control labels, and one sentence per Terminal
  refusal.

Not touched: `crates/spaceport-settings*`, `crates/spaceport-settings-window*`,
ambient/sidebar order and Rex/control files owned by the other in-flight
workers; `mobile/` (the Apple #753 and Android #754 siblings are separate);
`docs/briefing-design.md`, `docs/briefing-rollout.md` (their rollout statements
remain true; no document stated the GPUI roster was wired).

Diff stat (before commit, excluding this evidence file):

```text
 crates/spaceport-gpui/src/agent_entry.rs           |  22 +-
 crates/spaceport-gpui/src/agent_entry/tests.rs     |   8 +-
 crates/spaceport-gpui/src/briefing.rs              |   2 +
 crates/spaceport-gpui/src/briefing/list.rs         |   5 -
 crates/spaceport-gpui/src/briefing/open.rs         |  31 +-
 crates/spaceport-gpui/src/briefing/roster_list.rs  |   5 -
 crates/spaceport-gpui/src/briefing/surface.rs      | 444 +++++++++++++++++++++
 crates/spaceport-gpui/src/briefing/tests.rs        |   1 +
 crates/spaceport-gpui/src/briefing/tests/open.rs   |  26 +-
 .../spaceport-gpui/src/briefing/tests/surface.rs   | 357 +++++++++++++++++
 crates/spaceport-gpui/src/endpoint.rs              |   5 +
 .../spaceport-gpui/src/endpoint/briefing_open.rs   |  16 +-
 crates/spaceport-gpui/src/endpoint/capture.rs      |  22 +
 crates/spaceport-gpui/src/endpoint/fixtures.rs     |  23 ++
 crates/spaceport-gpui/src/endpoint/list.rs         |  57 ++-
 crates/spaceport-gpui/src/sidebar/layout_tests.rs  |   1 +
 .../src/sidebar/layout_tests/agent_entry.rs        |  38 +-
 .../src/sidebar/render/agent_rows.rs               |  25 +-
 crates/spaceport-gpui/src/sidebar/view/ambient.rs  |   3 +-
 crates/spaceport-gpui/src/smoke.rs                 |   2 +
 .../spaceport-gpui/src/smoke_briefing_surface.rs   | 133 ++++++
 crates/spaceport-gpui/src/smoke_roster.rs          |   8 +-
 crates/spaceport-gpui/src/window.rs                |   3 +
 crates/spaceport-gpui/src/window/commands.rs       |   3 +
 crates/spaceport-gpui/src/window/construct.rs      |   1 +
 crates/spaceport-gpui/src/window/render.rs         |  10 +
 crates/spaceport-gpui/tests/live_gui.rs            |  44 +-
 .../tests/live_gui/briefing_surface.rs             |  54 +++
 crates/spaceport-i18n/locales/en-US/briefing.ftl   |  19 +
 29 files changed, 1309 insertions(+), 59 deletions(-)
```

## New deterministic regression tests

Desktop window and Briefing (`cargo test --locked -p spaceport-gpui --bin
spaceport -- briefing:: agent_entry:: sidebar::layout_tests::agent_entry::
window::`):

- `briefing::tests::surface::a_selected_duplicate_name_row_opens_its_own_exact_terminal`
  opens the surface for the first of two sessions both named Mira, checks both
  rows announce their own status and age (`reported 1 min ago` at the injected
  `observed + 90_000` clock), no key part is read out, the surface and Terminal
  control label their device/agent, clicking the second row selects that exact
  key without pending navigation, and the Terminal control queues
  `NavigationTarget::Pane("p1")` and returns the window body to the terminal.
- `briefing::tests::surface::a_device_that_listed_no_agent_states_it_and_offers_no_terminal`
  draws an empty reading: the machine's empty statement is announced, no row
  or Terminal control exists, and **Back to terminal** remains.
- `briefing::tests::surface::a_retained_reading_states_the_link_is_down_and_refuses_terminal`
  sets the endpoint link to a retained state, checks the retained sentence and
  rows with ages stay drawn, then removes the snapshot the verified open needs:
  Terminal states `briefing-open-unverified`, queues nothing and leaves the
  surface open.
- `briefing::tests::surface::a_restarted_daemon_leaves_the_old_selection_stale_and_distinct`
  replaces the reading with another daemon boot reusing the same pane id: the
  old stable-key selection is refused (`briefing-chosen-missing`), no Terminal
  target is offered, and no substitute row is chosen.
- `briefing::tests::surface::escape_closes_the_surface_without_navigating_or_writing_input`
  presses Escape on the open surface: it closes, queues no navigation, keeps
  the connection generation, and keeps the same snapshot.
- `sidebar::layout_tests::agent_entry::a_briefing_choice_opens_the_roster_surface`
  updates the previous fallback test: clicking the sidebar agent row with
  `AgentEntry::Briefing` opens `briefing_surface`, queues no focus request,
  reconnects nothing and reads no new snapshot. The checked-in existing-choice
  test still opens the pane unchanged.
- `agent_entry::tests::a_briefing_selection_opens_the_briefing_once_a_window_draws_one`
  pins the new build truth: `BRIEFING_DRAWN` is `true`, so a Briefing selection
  leaves the pane (`opens_pane == false`), while a `briefing_drawn = false`
  build still keeps the pane as the rollout fallback.
- `briefing::tests::open::a_selected_key_opens_its_own_pane_and_a_stale_key_opens_nothing`
  pins `selection_to_focus`: a key opens its own pane, a key from another boot
  reusing the pane id is refused as `Unlisted`, and no snapshot is
  `Unverified`.
- `sidebar::rail::tests::collapsed_sidebar_is_a_rail_in_every_layout_that_navigates`
  now clicks an agent mark under **both** entries: `AgentEntry::Existing` still
  queues `NavigationTarget::Pane("p1")`, while `AgentEntry::Briefing` opens
  `briefing_surface` with no pending navigation and keeps the sidebar collapsed.
- `sidebar::rail::tests::a_collapsed_rail_agent_mark_follows_the_briefing_entry_choice`
  is the focused regression test for the same path: Briefing choice opens the
  roster, existing choice keeps the pane.
- `briefing::tests::surface::a_dialog_keeps_briefing_closed_and_a_blocked_terminal_states_why`
  pins the `menu.page` guard on `open_briefing` and the blocked Terminal
  notice while a dialog owns the window.

The first-round combined selector (`briefing:: agent_entry::
sidebar::layout_tests::agent_entry:: window::`) had 1062 tests before this
branch's first change and 1068 after it. The review round adds `sidebar::rail::`
to the required selector and two more tests; the combined run below passed
1087 tests.

Extended helpers: `endpoint/fixtures.rs` gained `read_snapshot_for_test` and
`briefing_observed_at_for_test`; `smoke` gained the `briefing_surface` fixture
and the `endpoint/capture.rs` helper for it. `smoke_roster.rs`'s synthetic
roster and its existing frame are kept unchanged.

## Checks run

Run from `/Users/clint/code/spaceport/.worktrees/752-briefing-b5d` on macOS,
base `5274eadfe5`.

`cargo test --locked -p spaceport-gpui --bin spaceport -- briefing:: agent_entry:: sidebar::layout_tests::agent_entry:: sidebar::rail:: window::`

```text
test result: ok. 1087 passed; 0 failed; 0 ignored; 0 measured; 4508 filtered out; finished in 17.92s
```

`cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::`

```text
test result: ok. 412 passed; 0 failed; 0 ignored; 0 measured; 5183 filtered out; finished in 34.57s
```

`just check-file-size && just check-sorted && just check-conventions && just check-i18n && just format-check`

```text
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
Ran 12 tests in 0.018s

OK
python3 scripts/check-conventions.py
PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_check_i18n.py
..............
----------------------------------------------------------------------
Ran 14 tests in 0.001s

OK
python3 scripts/check-i18n.py
2663 messages in 122 files are valid and used.
cargo fmt --all -- --check
```

`cargo clippy --locked -p spaceport-gpui --all-targets -- -D warnings`

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 03s
```

No findings. The test binary's link still reports the existing macOS
`__eh_frame section too large` linker warning, which is not a clippy finding.
`cargo clippy --locked -p spaceport-gpui --all-targets --features integration-test -- -D warnings`
also finished clean for the capture fixture and route tests.

### Real native frames (WindowServer capture)

This machine has an active WindowServer and console session, so both
daemon-free `live_gui` frames ran for real in disposable sandboxes with an
unbound Core socket and no daemon.

Before: the existing isolated component frame (the real `RosterList` in its own
test window, synthetic reading, retained link, duplicate titles, chosen row):

```sh
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-752-captures-rev \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_roster_frame -- --ignored --nocapture --test-threads=1
```

```text
test roster::native_roster_frame ... ROSTER baseline saved: /tmp/spaceport-752-captures-rev/briefing-roster.png (420x241)
ROSTER native PASS: one real roster list: a retained link, duplicate titles and a chosen row
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 4.67s
```

After: the real `SpaceportWindow` with the Briefing surface open, the sidebar
still the agent list, two agents named Mira, Ellis, observation ages and the
second Mira selected by its stable key:

```sh
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-752-captures-rev \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_briefing_surface_frame -- --ignored --nocapture --test-threads=1
```

```text
test briefing_surface::native_briefing_surface_frame ... BRIEFING SURFACE baseline saved: /tmp/spaceport-752-captures-rev/briefing-surface.png (1200x781)
BRIEFING SURFACE native PASS: the real window with Briefing open: duplicate names, observation ages and a chosen row
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 47 filtered out; finished in 4.19s
```

Both PNGs were written to the private capture directory and also attached to
the mockup page (see **Review follow-up**); they are not committed.
`briefing-surface.png` drew the real window with the default dark
theme at 1200×781; the surface rows showed their ages as `reported just now`
because the fixture installs and polls the synthetic snapshot immediately
before the frame (the injected-clock window tests pin `reported 1 min ago`).

The sandbox-route tests for the new fixture also passed without a desktop:

```sh
cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui briefing_surface
```

```text
test briefing_surface::native_briefing_surface_frame ... ignored, requires macOS WindowServer; daemon-free in a disposable sandbox; an absolute HERDR_TEST_BASELINE_CAPTURE directory saves its frame
test briefing_surface::the_briefing_surface_route_names_the_directory_the_run_asked_for ... ok
test briefing_surface::the_briefing_surface_route_leaves_its_core_socket_inside_the_sandbox_unbound ... ok
test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 45 filtered out; finished in 0.00s
```

## Already published before this change

- Native roster/detail comparison v3 (16 Dec 2026), with the current macOS
  sidebar baseline and the isolated GPUI roster and roster-detail frames:
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/>
- Native design study: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing/>
- The desktop roster list (#942), detail component (#946), selection by stable
  key (#932), roster ingestion and the #823 entry preference, plus the CLI
  status/open/mark companions (#825/#828/#822), were already merged on
  `origin/main`. This change does not redo the comparison; it wires the
  components into the window and adds the window tests and native after frame.

## Failure cases found

No product defect was found in the wired roster slice:

- A selected terminal opens only after the separate Terminal action; selecting
  a row never queues navigation or opens a pane.
- A duplicate name keeps two rows with their own statuses, ages and actions;
  the second row opens its own pane.
- A device with no agents states that instead of showing an empty list or a
  terminal target.
- A retained read keeps the last rows and ages, and the verified open refuses
  when no snapshot can verify the place.
- A restarted daemon leaves an old selection refused as missing instead of
  choosing the replacement row; no substitute focus is queued.

Environment limits, not product defects:

- `cargo clippy --locked -p spaceport-gpui --all-targets --all-features -- -D warnings`
  could not run on this machine because `sparkle-updater`'s build script needs
  `Sparkle.framework` and `SPARKLE_FRAMEWORK_PATH`; `--features integration-test`
  was run instead and was clean. The default-feature command required by the
  task passed.
- The native capture runs draw a synthetic sandbox window only; no live daemon,
  real host, real terminal input or screen reader was exercised.

## Review follow-up

Review round on this branch (core surface/open/endpoint APPROVE with P2s;
wiring/tests/docs COMMENT with a P1). Fixed in the follow-up commit:

- **P1 — collapsed-rail agent marks now honour the entry choice.**
  `sidebar/rail/render.rs` routes an agent mark click through
  `visit_agent(&endpoint, &id, window, cx)` (the same path the expanded rows
  and fleet garden use) instead of `navigate_endpoint(Pane)`. Workspace marks
  keep their workspace navigation. `sidebar/rail/tests.rs` now covers both
  `AgentEntry::Existing` and `AgentEntry::Briefing` in the layout loop and adds
  `a_collapsed_rail_agent_mark_follows_the_briefing_entry_choice`. Other direct
  `NavigationTarget::Pane` paths checked: `overview.rs` opens a pane from the
  Overview page's own explicit row action, `window/status_bar.rs` opens the
  pane for the model picker after typing, and pane menus/devices tables are not
  sidebar agent entries; expanded rows, nested agent cells and the fleet garden
  already call `visit_agent`; workspace marks stay as they were.
- **P2a — failed Terminal actions no longer drop the surface silently.**
  `open_briefing_terminal` calls `cx.notify()` when the endpoint left the
  catalog; when `navigate_endpoint` returns `false` (e.g. the window could not
  select the host) it reinserts the surface with `Notice::Blocked` and states
  `briefing-open-blocked`; a dialog owning the window leaves the surface with
  that notice too. Regression test:
  `briefing::tests::surface::a_dialog_keeps_briefing_closed_and_a_blocked_terminal_states_why`.
- **P2b — dialog guard on opening.** `open_briefing` early-returns while
  `menu.page.is_some()`, matching the navigate paths; covered by the same test.
- **P2c — shareable native captures.** Both PNGs are attachments of the mockup
  page and embedded there as `@files/briefing-roster.png` and
  `@files/briefing-surface.png`; see the Mockup section for the attachment URLs
  and readback. They are not committed to Git.
- **P2d — notes.**
  - Pre-existing `Selection::drawn` Missing→Unidentified widening
    (`briefing/selection.rs:146-152`) is identical on `origin/main`; it is a
    forward follow-up, not changed in this branch.
  - `Endpoint::briefing_attachment` keeps its dated `dead_code` allowance; its
    reason text now says only tests read the attachment until row actions land
    in the detail slice (#758).
  - Branch base: the review brief named `d12c887c4e`; the branch was created
    from that commit and rebased onto `origin/main` `5274eadfe5` (after the
    merged Android #754 sibling) before the final checks and first commit; the
    review follow-up sits on the same `5274eadfe5` base.
  - Native captures were re-run after the fixes (same commands, capture
    directory `/tmp/spaceport-752-captures-rev`); both passed and the refreshed
    `briefing-surface.png` was re-attached (`sha256
    0e8a26c6e11af1d0fef2383526507f97f315409d7465180809d6834cb11a7e74`).
  - The false-`navigate_endpoint` branch that restores the surface with
    `Notice::Blocked` has no direct regression test; the dialog branch of the
    same notice is covered by the test above.
  - When the endpoint has left the catalog, the Terminal action drops the taken
    surface and calls `cx.notify()` without returning focus to `self.focus`,
    consistent with `render_briefing_surface` dropping the surface silently when
    its endpoint is gone.
  - CI follow-up (#1566): the Ubuntu `all` lint jobs failed on
    `open_briefing_for_capture` and `install_snapshot_for_capture` being
    compiled but unused there, because their only caller,
    `smoke_briefing_surface.rs`, is registered for macOS only. Both methods and
    the `endpoint::capture` module are now gated
    `#[cfg(all(feature = "integration-test", target_os = "macos"))]`. Locally
    (macOS) `cargo clippy --locked -p spaceport-gpui --features
    integration-test --all-targets -- -D warnings` and the default clippy ran
    clean; `--all-features` still cannot run here because the Sparkle framework
    is absent, so the Linux/Windows cfgs are reasoned from the gate and left to
    CI.

Review-round code and test diff stat (before the follow-up commit; the evidence
file's own diff is omitted):

```text
 crates/spaceport-gpui/src/briefing/surface.rs      |  58 +++++++++---
 .../spaceport-gpui/src/briefing/tests/surface.rs   |  51 ++++++++++
 crates/spaceport-gpui/src/endpoint/list.rs         |   2 +-
 crates/spaceport-gpui/src/sidebar/rail/render.rs   |   3 +-
 crates/spaceport-gpui/src/sidebar/rail/tests.rs    | 103 ++++++++++++++++++---
 crates/spaceport-i18n/locales/en-US/briefing.ftl   |   1 +
 6 files changed, 189 insertions(+), 29 deletions(-)
```

What ran in this review round, verbatim, is the **Checks run** and **Real
native frames** sections above (the combined selector now includes
`sidebar::rail::`; 1087 passed).

## Not run

- `just ci`, full workspace tests, release builds, Windows and Linux checks.
- The other native clients' runs for #753 (Apple) and #754 (Android), which are
  separate sibling changes and worktrees.
- Native keyboard/VoiceOver and large-text checks on the wired surface; the
  keyboard and accessibility assertions here are headless window tests and
  a11y-tree checks.
- The #758 detail screen and Mark reviewed, and #764's return record; those are
  later slices and stay gated or unused in this branch.
- Real multi-host, disabled, replaced-target, generation-restart, offline and
  duplicate-name journeys from `docs/briefing-rollout.md` (#770–#775); no daemon
  or terminal was launched.

## Limits

- The mockup and all fixtures are synthetic and daemon-free; the native after
  frame holds no personal terminal text, path or host name and writes to a
  private capture directory.
- The native after frame is one window width and the default dark theme, drawn
  at the real `now_ms()` poll time; the deterministic ages (`reported 1 min
  ago`) and the states live in the headless window tests and mockup, not in the
  PNG.
- Detail rendering is deliberately absent from this slice: selecting a row
  marks the chosen row and offers Terminal, and no catch-up or review control is
  drawn until #758.

## Links

- Issue #752: <https://github.com/2389-research/spaceport/issues/752>
- Mockup (slug `spaceport-briefing-b5d`):
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5d/>
- Native roster/detail comparison v3:
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/>
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>
