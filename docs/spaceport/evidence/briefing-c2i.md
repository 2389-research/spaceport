# Briefing C2I: SwiftUI row and detail Terminal shortcuts (#762)

Issue [#762](https://github.com/2389-research/spaceport/issues/762), card `g762`,
part of [#711](https://github.com/2389-research/spaceport/issues/711). Base
`e2ca0dda82` (`origin/main` at branch creation), branch `feat/762-briefing-c2i`,
worktree `/Users/clint/code/spaceport/.worktrees/762-briefing-c2i`.

Mockup: [spaceport-briefing-c2i](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2i/)
(slug `spaceport-briefing-c2i`, version 1). It is interactive: fixture switch
(duplicate names, offline, missing row, listed twice), 393/820 width switch, row
selection opening the detail, the visible `⌘↩` key cap on both Terminal targets,
pressing **Terminal** or `⌘↩` to see the exact verified native pane walk or the
refusal that stays in Briefing, and the Before (B6I) / After (this branch)
`ImageRenderer` renders at 393 and 820 points.

Scope is the SwiftUI Briefing roster and detail Terminal shortcuts: one action
from the roster footer or the detail opens the selected row's exact existing
interactive TUI through the existing native navigation, and a missing or stale
pane stays in Briefing with the existing refusal wording. No preview, summary
overlay, replacement session, generated shell input, automatic replay or second
terminal connection. Android (#763) and desktop (#761) are outside this change.

## What changed

- `mobile/apple/Sources/BriefingTerminalShortcut.swift` (new) holds the one
  Terminal shortcut both surfaces share:
  - `BriefingTerminalShortcut.key` is `.return` with `.command` (`⌘↩`), so
    selecting a row never triggers the Terminal; `keyCap` is the visible
    `⌘↩` key cap and `hint` is the screen-reader hint
    (`Command-Return opens the terminal.`).
  - `BriefingTerminalActivation` is `.open(route)` for a verified route,
    `.stay(reason)` for a refusal, and `.nothing` when no row is chosen or the
    outcome names another row. `activation(for:)` maps the roster's
    `BriefingRosterOffer` and the detail's `BriefingDetailTerminal?` to it.
  - `run(_:open:)` calls `open` only for `.open(route)` and returns that route;
    a refusal or empty offer calls nothing, which keeps the person in Briefing.
  - `controlSpeech(_:location:)` owns the agent-and-location announcement used
    by both surfaces (`Terminal, Mira, default · laptop · laptop.example`, or
    `Terminal, Mira` with no location).
  - `BriefingTerminalKeyCap` draws the shortcut affordance beside the Terminal
    label (hidden from accessibility; the label and hint carry the words).
- `mobile/apple/Sources/BriefingRosterScreen.swift`: the pinned Terminal footer
  button now runs the shared activation (`activate(offer)`), carries
  `.keyboardShortcut(.return, modifiers: .command)`, the visible `⌘↩` key cap
  and `.accessibilityHint`, and keeps its agent-and-location
  `.accessibilityLabel` and `briefing.roster.terminal` identifier. Its refusal
  footer is unchanged (`briefing.roster.unavailable` with
  `BriefingRouteRefusal.statement`). `detailBody` passes the screen's `location`
  into the detail. `terminalSpeech(_:location:)` now delegates to
  `BriefingTerminalShortcut.controlSpeech`.
- `mobile/apple/Sources/BriefingDetailView.swift`: the detail's Terminal button
  runs the shared activation (`activate(terminal)`), carries the same
  keyboard shortcut, `⌘↩` key cap and hint, and keeps its
  `briefing.detail.terminal` identifier. The view gains an optional
  `location: String = ""` input so its Terminal announcement names the agent
  and the host when names collide; `terminalSpeech(_:location:)` defaults the
  location to empty, so the existing one-argument wording is unchanged. The
  detail's refused Terminal sentence gains
  `briefing.detail.terminal.unavailable`.
- Existing navigation is untouched: both shortcuts still reach
  `SessionScreen.openBriefingTerminal`, which revalidates the route against the
  live projection and runs `select` → `GoToSheet.Jump.begin` →
  `connection.goTo` for the exact verified pane. Selection, the detail, the
  review marker, the refusal wording and the native pane walk are unchanged.
- No new test class was added, so `.github/workflows/ios-pr-tests.yml` and
  `scripts/ios-fixture-images.py` are unchanged. No new capture name was
  exported.

### Before and after

Before: the roster footer and the detail each drew a plain **Terminal** control;
activating it opened the verified route, but there was no hardware-keyboard
shortcut for the selected row and no shortcut affordance, and the detail's
Terminal announcement named only the agent.

After: both the roster footer and the detail draw a **Terminal** control with a
`⌘↩` key cap and respond to Command-Return through the same shared activation,
which opens only the verified route through the existing pane walk. A missing,
replaced, duplicated, unplaced, offline or another-connection row stays in
Briefing and states the existing refusal sentence; no open callback runs, and
selection still focuses, attaches and writes nothing. The detail's Terminal
announcement also names the location so duplicate names on another host stay
distinguishable.

## New and updated tests

All cases live in existing test classes, so the CI allowlist does not change.
They use synthetic readings and an injected clock; no live connection, daemon,
host or wall clock is read.

`mobile/apple/Tests/BriefingRosterScreenTests.swift` (15 existing + 2 new):

- `testTheRowTerminalShortcutOpensTheExactPaneForTheSelectedKey`: the shortcut
  key is Command-Return with the `⌘↩` key cap and hint; each of two same-named
  `Mira` rows' Terminal shortcut opens that row's own exact
  `GoToPane(workspace, tab, pane)` for its stable key; activating focused,
  resized, attached and wrote nothing; no row chosen runs nothing.
- `testTheRowTerminalShortcutStaysInBriefingWhenThePaneIsMissingOrStale`: for
  another generation, another host, another daemon boot, a disconnected retained
  report, a missing projection, a session no longer listed, a duplicated
  observation and an unplaced pane, the shortcut returns `.stay(reason)` with
  the existing `reason.statement` and calls no open callback.

`mobile/apple/Tests/BriefingDetailViewTests.swift` (12 existing + 2 new):

- `testTheDetailTerminalShortcutOpensTheDrawnRowAndStaysOnRefusal`: the detail's
  Terminal shortcut opens the exact pane, stable key and caller anchor through
  the shared activation and leaves focus, input target and go-to pending
  untouched; a retained report returns `.stay(.offline)` with
  `Terminal needs an active, verified connection.` and calls nothing; an outcome
  that names another row offers no detail shortcut.
- `testTheDetailTerminalShortcutNamesTheAgentsLocation`: with a location
  the detail Terminal announcement is
  `Terminal, Mira, default · laptop · laptop.example`; a blank location and the
  default one-argument call keep `Terminal, Mira`.

The existing controls' tests (selection by stable key, detail evidence and gap,
mark reviewed, returning, refusals, Terminal speech, destination and entry
rules) are unchanged and still pass.

## Reproducible checks run

Run from `/Users/clint/code/spaceport/.worktrees/762-briefing-c2i` on macOS,
Xcode `26.0.1` (Build `17A400`), iOS Simulator SDK 26.0, simulator
`Spaceport-801` (`EC1B1A34-81F5-4A58-B485-BCB249C61DCC`, iOS 26.0).

### Rust libraries, bindings and Xcode project

```sh
./mobile/build-apple
```

```text
info: component rust-std for target aarch64-apple-ios-sim is up to date
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.33s
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.10s
xcframework successfully written out to: /Users/clint/code/spaceport/.worktrees/762-briefing-c2i/mobile/.build/package.lLwJ9O/SpaceportMobileCore.xcframework
⚙️  Generating plists...
⚙️  Generating project...
⚙️  Writing project...
Created project at /Users/clint/code/spaceport/.worktrees/762-briefing-c2i/mobile/apple/SpaceportMobile.xcodeproj
```

### Repository project test attempt (blocked by Xcode 26.0.1)

```sh
xcodebuild -project mobile/apple/SpaceportMobile.xcodeproj -scheme SpaceportMobile \
  -configuration Debug -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" \
  'SWIFT_ACTIVE_COMPILATION_CONDITIONS=$(inherited) DEBUG SPACEPORT_ALERT_FIXTURE' \
  -only-testing:SpaceportMobileTests/BriefingRosterScreenTests test
```

```text
mobile/apple/Sources/TerminalHeader.swift:7:45: error: cannot find 'toolbarVerticalEdge' in scope
        if #available(iOS 27.1, *) { return toolbarVerticalEdge != nil }
                                            ^~~~~~~~~~~~~~~~~~~
** TEST FAILED **
```

This is the same pre-existing Xcode 26.0.1 mismatch recorded in
`docs/spaceport/evidence/briefing-b4.md`, `briefing-b5i.md` and
`briefing-b6i.md`; CI `xcode-27` builds the app target and runs the suite.

### Minimal harness for the touched files (iPhone simulator, Xcode 26.0.1)

A `/tmp/c2i/harness` XcodeGen project named `SpaceportMobile` compiled the
production Briefing files unchanged against the worktree's built
`SpaceportMobileCore.xcframework`: `AgentMarks`, `BriefingDetailView`,
`BriefingEntry`, `BriefingReviewMark`, `BriefingRosterRows`,
`BriefingRosterScreen`, `BriefingRosterSelection`, `BriefingRosterView`,
`BriefingRoute`, `BriefingTerminalShortcut`, `BriefingVisit`, `CatalogReload`,
`HostProfiles`, `HomeAgent`, `SessionDestination`, the generated
`spaceport_mobile.swift`, and the eleven real Briefing/destination test files.
It keeps the same stand-ins for unrelated app types as B6I (`PaneActivity`,
`GoToPane`, `MobilePane.displayPaneTitle`, `TerminalPreferences`,
`TerminalAppearance`, `SyntheticDraftFixture`, `AgentCounts`,
`AgentWidgetSnapshot`, `SpaceportAppShortcuts`, `AgentQuery`,
`HostCatalog.lastOpenedSession`). `GoToPane` is the route's destination type;
CI `xcode-27` runs the same tests against the real type. The harness does not
compile `HostList` or `SessionScreen`, and it is not the repository project.

```sh
xcodebuild -project SpaceportMobile.xcodeproj -scheme SpaceportMobile -configuration Debug \
  -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" CODE_SIGNING_ALLOWED=NO test
```

```text
Test Suite 'BriefingDetailViewTests' passed at 2026-12-21 04:33:34.171.
	 Executed 14 tests, with 0 failures (0 unexpected) in 0.062 (0.077) seconds
Test Suite 'BriefingEntryTests' passed at 2026-12-21 04:33:34.571.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.397 (0.400) seconds
Test Suite 'BriefingRosterRowsTests' passed at 2026-12-21 04:33:34.585.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.011 (0.014) seconds
Test Suite 'BriefingRosterScreenTests' passed at 2026-12-21 04:33:34.664.
	 Executed 17 tests, with 0 failures (0 unexpected) in 0.073 (0.079) seconds
Test Suite 'BriefingRosterSelectionTests' passed at 2026-12-21 04:33:34.683.
	 Executed 7 tests, with 0 failures (0 unexpected) in 0.016 (0.019) seconds
Test Suite 'BriefingRosterTests' passed at 2026-12-21 04:33:34.693.
	 Executed 3 tests, with 0 failures (0 unexpected) in 0.008 (0.009) seconds
Test Suite 'BriefingRosterViewTests' passed at 2026-12-21 04:33:34.707.
	 Executed 9 tests, with 0 failures (0 unexpected) in 0.007 (0.014) seconds
Test Suite 'BriefingRouteTests' passed at 2026-12-21 04:33:34.735.
	 Executed 11 tests, with 0 failures (0 unexpected) in 0.008 (0.021) seconds
Test Suite 'BriefingVisitTests' passed at 2026-12-21 04:33:34.762.
	 Executed 10 tests, with 0 failures (0 unexpected) in 0.023 (0.027) seconds
Test Suite 'SessionDestinationTests' passed at 2026-12-21 04:33:34.771.
	 Executed 4 tests, with 0 failures (0 unexpected) in 0.003 (0.009) seconds
Test Suite 'SyntheticBriefingRosterFixtureTests' passed at 2026-12-21 04:33:34.865.
	 Executed 2 tests, with 0 failures (0 unexpected) in 0.092 (0.093) seconds
Test Suite 'SpaceportMobileTests.xctest' passed at 2026-12-21 04:33:34.865.
	 Executed 93 tests, with 0 failures (0 unexpected) in 0.700 (0.772) seconds
Test Suite 'All tests' passed at 2026-12-21 04:33:34.866.
	 Executed 93 tests, with 0 failures (0 unexpected) in 0.700 (0.773) seconds
** TEST SUCCEEDED **
```

The same harness rendered the Before (B6I sources) and After (this branch)
images embedded in the mockup through SwiftUI `ImageRenderer` at 393 and 820
points (`HarnessRenders testRenderStates`, `TEST SUCCEEDED`, 1 test, 0 failures
for each harness), using the same synthetic duplicate-names, offline and
missing-row readings.

### Swift parse and repository checks

```sh
SDK=$(xcrun --sdk iphonesimulator --show-sdk-path) &&
xcrun swiftc -parse -sdk "$SDK" -target arm64-apple-ios17.0-simulator \
  mobile/apple/Sources/BriefingTerminalShortcut.swift \
  mobile/apple/Sources/BriefingDetailView.swift \
  mobile/apple/Sources/BriefingRosterScreen.swift \
  mobile/apple/Sources/SessionScreen.swift \
  mobile/apple/Sources/HostList.swift \
  mobile/apple/Tests/BriefingRosterScreenTests.swift \
  mobile/apple/Tests/BriefingDetailViewTests.swift
```

Exit 0, no diagnostics.

```sh
just check-file-size && just check-sorted && just check-conventions && just format-check
```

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
Ran 12 tests in 0.020s

OK
python3 scripts/check-conventions.py
cargo fmt --all -- --check
```

```sh
just check-spec
```

```text
Ran 54 tests in 1.673s
OK
```

```sh
python3 -m unittest scripts/test_ios_fixture_images.py scripts/test_ios_failure_lines.py
```

```text
................................
----------------------------------------------------------------------
Ran 32 tests in 1.541s

OK
```

```sh
node --check /tmp/c2i/mockup.js
```

`NODE_OK` (exit 0).

Mockup publish and read-back:

```sh
curl -fsS -o /tmp/c2i/mockup-readback.html -w "%{http_code} %{size_download}\n" \
  https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2i/
```

```text
200 735243
```

`artifact get spaceport-briefing-c2i` (before publish: `no artifact
"spaceport-briefing-c2i"`; after: `"slug": "spaceport-briefing-c2i"`, `"title":
"#762 · Briefing C2I — SwiftUI row and detail Terminal shortcuts"`,
`"kind": "page"`, `"version": 1`, `"url":
"https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2i/"`).

## Failure cases found

No product defect was found in this scope:

- Each of two same-named rows opens its own verified pane; a row chosen on one
  connection, a restarted daemon boot, another host, a missing row, a
  disconnected retained report, a duplicated observation or an unplaced pane
  stays in Briefing with the existing refusal sentence and calls no open
  callback.
- The roster footer and the detail both carry the same shortcut and the same
  activation; a refusal in either surface replaces the Terminal action with the
  refusal wording rather than opening anything.
- The detail's Terminal announcement names the agent and, when the caller
  supplies it, the location, so duplicate names on another host stay
  distinguishable.
- Selection still focuses, resizes, attaches and writes nothing; only the
  person's shortcut or tap uses the existing pane walk.

Environment limits, not product defects (recorded above with exact output):
the repository simulator tests cannot build under Xcode 26.0.1 because
`TerminalHeader.swift` needs the iOS 27.1 SDK, and `SessionScreen.swift`'s
pre-existing `terminalContent` expression exceeds Xcode 26.0.1's type-check
budget (same as B4/B5I/B6I).

## Review follow-up

Both reviewers returned **APPROVE** on `feat/762-briefing-c2i` (no P0/P1; P2
notes only). This round addresses the P2s and records the remaining notes.

- **P2 (production) — duplicate `⌘↩` registration in the regular size class.**
  On iPad the roster footer Terminal and the detail Terminal are both on screen
  with the same `.keyboardShortcut(.return, modifiers: .command)`. The intent
  is now documented in `BriefingTerminalShortcut`'s doc comment: both surfaces
  deliberately carry the shortcut because both gates derive from the same
  `visit.route` outcome, so whichever one SwiftUI resolves opens the identical
  verified pane for the row the person chose. No behaviour changed.
- **P2 (tests) — test name promised more than its fixture constructs.**
  Renamed `testTheDetailTerminalShortcutNamesTheHostForDuplicateNames` to
  `testTheDetailTerminalShortcutNamesTheAgentsLocation`, which is what its
  single observation on one host checks. The roster's duplicate-name coverage
  is unchanged.
- **P2 notes.** Human verification of the interactive mockup is still
  outstanding (`spaceport-briefing-c2i`, v1; no visible change this round, so
  the mockup and renders were not republished). Device hardware-keyboard
  presses, VoiceOver announcements, Dynamic Type and the UI tests remain manual
  QA, and the repository app-target suite remains with CI `xcode-27`.

What ran this round (from `/Users/clint/code/spaceport/.worktrees/762-briefing-c2i`):

```sh
xcodebuild -project SpaceportMobile.xcodeproj -scheme SpaceportMobile -configuration Debug \
  -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" CODE_SIGNING_ALLOWED=NO test
```

(The minimal `/tmp/c2i/harness`; the render fixture was not rerun because no
production view code changed this round.)

```text
Test Suite 'BriefingDetailViewTests' passed at 2026-12-21 04:50:58.890.
	 Executed 14 tests, with 0 failures (0 unexpected) in 0.030 (0.035) seconds
Test Suite 'BriefingEntryTests' passed at 2026-12-21 04:50:58.928.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.034 (0.037) seconds
Test Suite 'BriefingRosterRowsTests' passed at 2026-12-21 04:50:58.945.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.011 (0.017) seconds
Test Suite 'BriefingRosterScreenTests' passed at 2026-12-21 04:50:59.020.
	 Executed 17 tests, with 0 failures (0 unexpected) in 0.068 (0.074) seconds
Test Suite 'BriefingRosterSelectionTests' passed at 2026-12-21 04:50:59.037.
	 Executed 7 tests, with 0 failures (0 unexpected) in 0.014 (0.017) seconds
Test Suite 'BriefingRosterTests' passed at 2026-12-21 04:50:59.047.
	 Executed 3 tests, with 0 failures (0 unexpected) in 0.008 (0.010) seconds
Test Suite 'BriefingRosterViewTests' passed at 2026-12-21 04:50:59.067.
	 Executed 9 tests, with 0 failures (0 unexpected) in 0.013 (0.020) seconds
Test Suite 'BriefingRouteTests' passed at 2026-12-21 04:50:59.097.
	 Executed 11 tests, with 0 failures (0 unexpected) in 0.014 (0.030) seconds
Test Suite 'BriefingVisitTests' passed at 2026-12-21 04:50:59.125.
	 Executed 10 tests, with 0 failures (0 unexpected) in 0.023 (0.027) seconds
Test Suite 'SessionDestinationTests' passed at 2026-12-21 04:50:59.135.
	 Executed 4 tests, with 0 failures (0 unexpected) in 0.009 (0.010) seconds
Test Suite 'SyntheticBriefingRosterFixtureTests' passed at 2026-12-21 04:50:59.219.
	 Executed 2 tests, with 0 failures (0 unexpected) in 0.082 (0.084) seconds
Test Suite 'SpaceportMobileTests.xctest' passed at 2026-12-21 04:50:59.219.
	 Executed 93 tests, with 0 failures (0 unexpected) in 0.307 (0.364) seconds
Test Suite 'All tests' passed at 2026-12-21 04:50:59.220.
	 Executed 93 tests, with 0 failures (0 unexpected) in 0.307 (0.365) seconds
** TEST SUCCEEDED **
```

`xcrun swiftc -parse` on the changed Swift files (`BriefingTerminalShortcut.swift`,
`BriefingDetailView.swift`, `BriefingRosterScreen.swift`,
`BriefingDetailViewTests.swift`, `BriefingRosterScreenTests.swift`): exit 0, no
diagnostics.

```sh
just check-file-size && just check-sorted && just check-conventions && just check-i18n && just format-check
```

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
Ran 12 tests in 0.026s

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

## Not run

- The repository iOS unit suite on a simulator (blocked by the Xcode 26.0.1 /
  iOS 27.1 mismatch above); CI `ios-pr-tests.yml` on `xcode-27` runs it,
  including all eleven Briefing/destination suites and the existing synthetic
  roster captures. No new capture name was exported.
- `BriefingEntryWorkflowTests`, `ShortcutWorkflowTests` and all UI tests (live
  simulator/device run); the roster and detail Terminal shortcut wiring was
  exercised in the mockup and harness tests, not in a live app.
- Real device captures, hardware-keyboard Command-Return presses, VoiceOver
  announcements and Dynamic Type (manual QA). The embedded Before/After renders
  are SwiftUI `ImageRenderer` component renders, not device screenshots.
- A live SSH session through the Briefing roster/detail Terminal walk and back
  (#765).
- Android (#763), desktop (#761), `just ci`, release builds and other CI-only
  jobs.
- The eight rollout cases in `docs/briefing-rollout.md` and the matched journey
  baseline (#827).
- Mockup review by another person/agent: not obtained in this worktree; the
  mockup is published for review and approval is optional.

## Limits

- Local Xcode is 26.0.1; the app target requires Xcode 27.1. The harness proves
  the touched Briefing files compile and the Briefing tests pass against the
  generated binding, but it uses stand-ins for app types outside the Briefing
  slice and is not the repository app target. CI `xcode-27` compiles the real
  `HostList` and `SessionScreen`. The harness does not compile `HostList` or
  `SessionScreen`.
- The mockup's embedded renders are SwiftUI `ImageRenderer` renders of the
  production components with the `ScrollView` wrapper omitted because
  `ImageRenderer` does not rasterize it; they are not screenshots from devices.
  Native device evidence remains manual QA; the CI `xcode-27` job runs the real
  suite.
- The shortcut is bound to the visible Terminal actions (Command-Return). When
  the chosen row has no verified route, no Terminal action is drawn and the
  refusal sentence is already stated in its place; the shared activation also
  returns `.stay(reason)` and calls nothing for a refusal.
- The detail's Terminal announcement includes the location only when the caller
  supplies it (`BriefingRosterScreen` does); the one-argument call keeps the
  previous `Terminal, <agent>` wording.
- No new test class was added, so no CI allowlist or fixture-capture change was
  needed.

## Links

- Issue #762: <https://github.com/2389-research/spaceport/issues/762>
- Mockup: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2i/>
- Prior slice B6I: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6i/> ·
  [`briefing-b6i.md`](briefing-b6i.md)
- Prior slice B5I: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5i/> ·
  [`briefing-b5i.md`](briefing-b5i.md)
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>
