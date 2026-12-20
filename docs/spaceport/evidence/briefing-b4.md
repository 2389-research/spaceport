# Briefing B4: native list and detail review (#729)

Base `ff837f8865` (`origin/main`), branch `feat/729-briefing-b4`. This change adds
no production code. It adds deterministic regression tests for long names in the
desktop Briefing components and records the comparison, the reproducible checks
and the items not run for B4.

## What is already published

The native roster and detail comparison v3 (updated 16 Dec 2026) is published:
<https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/>.
It compares the running macOS client's sidebar baseline with the native GPUI
roster and detail components on synthetic hosts and sessions, and shows SwiftUI
component renders at 393 and 820 points:

- Current macOS sidebar baseline: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/current.png>
- Native GPUI roster frame: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/briefing-roster.png>
- Native GPUI roster with one chosen row's detail: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/briefing-roster-detail.png>
- Existing sidebar and prototype study: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/desktop-briefing.png>
  and <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/desktop-cleared.png>
- Native design study: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing/>

The comparison page states its own limits: the SwiftUI images are component
renders at two widths, not screenshots from two devices; the GPUI frames are
real windows with different synthetic data, not a matched timing trial; and it
lists running the same long names, offline state and empty history in each
client, including mobile, as still to verify. This work does not redo the
comparison. It closes the desktop long-name gap in it with deterministic component tests; no native long-name frame was captured.

Related merged work already on `origin/main`: PR #942 (desktop roster), PR #947
(SwiftUI duplicate and offline roster renders), PR #950 (Android same-named row
tests) and PR #955 (Android selection separated from Terminal entry).

The Terminal destination is unchanged and is the existing interactive TUI:
`crates/spaceport-gpui/src/briefing/open.rs` resolves one exact live pane and
leaves dispatch to the window's existing navigation, and
`mobile/apple/Sources/BriefingDetailView.swift` offers Terminal only for a route
that verifies the drawn row. Nothing here adds a preview, replacement session,
generated input or replay.

## Comparison method and fixture

Every Briefing fixture here is synthetic. The desktop harnesses draw the merged
components under `crates/spaceport-gpui/src/briefing/` with `TestAppContext`, an
injected clock (`OBSERVED_MS + 90_000` or `+ 120_000`) and synthetic snapshots
from `tests.rs`; they read no daemon, terminal, saved default or wall clock.

The comparison fixture used by the new desktop tests:

- One long right-to-left agent name, `ليلى عبد الرحمن بنت محمد الهاشمي` repeated
  three times (`LONG_RTL_NAME` in `briefing/tests.rs`), wider than the rows and
  headings drawn at a narrow width.
- One long Latin agent name, `x` repeated 120 times.
- Two sessions sharing the one long right-to-left name, with different statuses.
- An offline (retained) reading and an empty history, each beside a long name.
- Narrow widths of 220 px for the roster list and detail, 240 px for the
  duplicate-name roster, and 260 px for the combined roster and detail, compared
  against an 800 px draw of the same rows.

Only synthetic snapshots are read. The real frames in the published comparison
and in the live capture check below come from disposable sandboxes that bind no
Core socket and launch no daemon.

## New deterministic regression tests

Desktop (`cargo test --locked -p spaceport-gpui --bin spaceport -- briefing::`):

- `briefing::tests::roster_list::long_names_cut_inside_their_rows_and_announce_whole_at_a_narrow_width`
  draws the long right-to-left and long Latin names at 800 px and at 220 px. Both
  rows keep their one-line height and stay inside the window instead of wrapping
  or widening; each row announces the whole name, its status and its age with no
  part of its key; a click on each truncated row hands back that row's own
  session; and with the link retained, the stopped link is stated beside the rows
  while the whole name is still announced.
- `briefing::tests::roster_list::two_sessions_with_one_long_name_stay_two_rows_and_two_selections`
  draws two sessions the caller names the same long string at 240 px. Both rows
  are announced with the shared whole name and their own status, only the chosen
  session's row is selected, both rows fit the window, and clicking each hands
  back its own key.
- `briefing::tests::detail::a_long_right_to_left_name_is_announced_whole_in_a_narrow_detail_with_no_history`
  draws a detail with empty records and the long right-to-left name at 800 px and
  at 220 px. The heading keeps its one-line height and fits the window, the group
  announces the whole name with the status, the absent-history gap is stated (not
  a quiet interval), and no key is read out.
- `briefing::tests::detail::a_retained_detail_of_a_long_name_keeps_its_facts_inside_a_narrow_window`
  draws a retained detail with the long right-to-left name at 220 px. The heading
  fits, the group announces the whole name, the retained state is stated, and the
  report's change stays drawn beside it.
- `briefing::tests::roster_detail::a_chosen_long_name_draws_its_own_detail_beside_a_same_named_row_at_a_narrow_width`
  clicks the second of two same-long-named rows in the combined roster and detail
  at 260 px, applies the row action and draws again. The second row is selected,
  the detail is drawn for that session's status rather than its same-named
  neighbour, the heading and both rows fit the window, the applied action is `Ok`
  and the visit is bound to the second session.

The shared `spoken` helper moved from `tests/roster_list.rs` to `briefing/tests.rs`
so the three test files announce rows with the same messages the components draw
with. `tests/roster_detail.rs`'s harness gained an injectable name function for
the duplicate-long-name case.

## Reproducible checks run

Run from `/Users/clint/code/spaceport/.worktrees/729-briefing-b4` on macOS, base
`ff837f8865`.

`cargo test --locked -p spaceport-gpui --bin spaceport -- briefing::`

```text
test result: ok. 175 passed; 0 failed; 0 ignored; 0 measured; 5184 filtered out; finished in 0.12s
```

The suite had 170 passing tests before this change; the five tests listed above
are the addition.

`cargo test --locked -p spaceport-gpui --bin spaceport -- roster`

```text
test result: ok. 64 passed; 0 failed; 0 ignored; 0 measured; 5295 filtered out; finished in 0.13s
```

`just check-file-size && just check-conventions && just check-sorted && just format-check`

```text
bash scripts/check-file-size.sh
All source files are within 1000 lines.
python3 scripts/test_check_conventions.py
............
----------------------------------------------------------------------
Ran 12 tests in 0.030s

OK
python3 scripts/check-conventions.py
python3 scripts/test_check_sorted.py
..........
----------------------------------------------------------------------
Ran 10 tests in 0.000s

OK
python3 scripts/check-sorted.py
All keep-sorted regions are sorted.
cargo fmt --all -- --check
```

`cargo clippy --locked -p spaceport-gpui --bin spaceport --tests -- -D warnings`

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 1m 28s
```

No warnings. (The test binary's link reported the existing macOS
`__eh_frame section too large` linker warning, which is not a clippy finding.)

### Real native frames (WindowServer capture)

This machine has an active WindowServer and a console session, so the daemon-free
`live_gui` roster and roster-detail fixtures ran for real:

```sh
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-729-captures \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_roster_frame -- --ignored --nocapture --test-threads=1
```

```text
test roster::native_roster_frame ... ROSTER baseline saved: /tmp/spaceport-729-captures/briefing-roster.png (420x241)
ROSTER native PASS: one real roster list: a retained link, duplicate titles and a chosen row
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 44 filtered out; finished in 5.64s
```

```sh
HERDR_TEST_BASELINE_CAPTURE=/tmp/spaceport-729-captures \
  cargo test --locked -p spaceport-gpui --features integration-test \
  --test live_gui native_roster_detail_frame -- --ignored --nocapture --test-threads=1
```

```text
test roster_detail::native_roster_detail_frame ... ROSTER DETAIL baseline saved: /tmp/spaceport-729-captures/briefing-roster-detail.png (420x441)
ROSTER DETAIL native PASS: one real roster list and the real detail of its chosen row
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 44 filtered out; finished in 4.84s
```

Both runs launched the built `spaceport` binary in a disposable sandbox with an
unbound Core socket and no daemon. The captured PNGs were real frames
(`briefing-roster.png` 420×241, `briefing-roster-detail.png` 420×441) written only
to the run's temporary capture directory; they are not committed and no new
production UI was changed.

## Failure cases found

No product defect was found in the desktop Briefing components for this scope:

- A long right-to-left or long Latin name truncates inside the row or detail
  heading on one line and does not widen it past the window at 220–260 px.
- The accessibility label carries the whole name, the status and the age, and
  never the key (host, boot, pane).
- Two sessions with one long name stay two rows with their own statuses,
  selection and row actions.
- Offline (retained) and empty-history states still state themselves beside a
  long name.

Environment failures, not product defects:

- **iOS simulator tests could not build on this machine.** `./mobile/build-apple`
  succeeded and generated the Xcode project, but `xcodebuild test` failed to
  compile the app target:

  ```text
  Cannot find 'toolbarVerticalEdge' in scope
  ** TEST FAILED **
  ```

  at `mobile/apple/Sources/TerminalHeader.swift:7` (`if #available(iOS 27.1, *)`).
  The local toolchain is Xcode 26.0.1 with `iphonesimulator26.0`; CI runs iPhone
  tests on `xcode-27`. No Swift test code was kept, because it could not be run
  here. The generated `mobile/.build`, `mobile/apple/Generated` and Xcode project
  were removed again.
- **No Android SDK on this machine.** `ANDROID_HOME` and `ANDROID_SDK_ROOT` are
  unset; `~/Library/Android`, `sdkmanager` and `emulator` are absent. No Kotlin
  test code was added.
- `Endpoint::sync_live` stamps a snapshot with the machine clock (`now_ms()`), so
  the combined roster/detail test (which draws at the injected `OBSERVED_MS +
  90_000`) sees the rows state `reported at an unknown time` rather than an age.
  This is the documented `Age::Unstated` behavior, not a defect; the test uses
  that wording rather than a real-clock age.

## Not run

- iOS unit tests on a simulator (blocked by the local Xcode 26.0.1 / iOS 27.1
  mismatch above).
- iPhone and iPad simulator/device captures of long names, offline and empty
  history, and the Android equivalents.
- VoiceOver and TalkBack announcements, keyboard navigation on device, and
  Dynamic Type / text-size checks.
- Android JVM tests (`./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest`).
- macOS/Linux/Windows D.2 journeys (#770–#775), the eight rollout cases in
  `docs/briefing-rollout.md`, and the matched journey baseline (#827).
- `just ci`, release builds, Windows checks and CI-only jobs (deferred to CI).

## Links

- Issue #729: <https://github.com/2389-research/spaceport/issues/729>
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>
- Native studies: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing/>
- Native roster/detail comparison v3: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/>
