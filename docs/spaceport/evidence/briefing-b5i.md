# Briefing B5I: SwiftUI roster and observation age (#753)

Issue [#753](https://github.com/2389-research/spaceport/issues/753), card `g753`,
part of [#710](https://github.com/2389-research/spaceport/issues/710). Base
`d12c887c4e` (`origin/main`), branch `feat/753-briefing-b5i`, worktree
`/Users/clint/code/spaceport/.worktrees/753-briefing-b5i`.

Mockup: [spaceport-briefing-b5i](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5i/)
(slug `spaceport-briefing-b5i`, version 3). It is interactive: entry choice,
duplicate names, offline, stale, no agents, unread, row selection by stable key,
the pinned Terminal footer and the simulated Terminal destination. It also
embeds the Before (B4 component) and After (this branch) SwiftUI renders at 393
and 820 points, and carries the review-round addendum.

Scope is the SwiftUI roster, observation age and selection by stable key. The
selected row's detail and mark-reviewed is #759. The rest of the row/detail
shortcut wiring is #762. Terminal stays the exact existing interactive TUI.

## What changed

- `mobile/apple/Sources/BriefingRosterScreen.swift` (new) is the production
  Briefing roster screen. It constructs `BriefingRosterView` from the session's
  `MobileView`, ages every row against the client clock (`now`, injectable) and
  selects a row by its `BriefingRosterKey` through `BriefingVisit`. It names a
  row from the projection's own pane labels (agent name, then terminal title,
  then pane title), never from the key or pane id. A `seed` selects the agent
  row a visit began at once the projection names that place
  (`BriefingRosterScreen.seeded`), and never a same-named or nearby row. The
  Terminal offer or refusal is a footer pinned below the scrolling list, so it
  stays reachable however many rows the list holds.
- `mobile/apple/Sources/SessionDestination.swift` (new) holds
  `SessionLanding` (`.terminal` or `.briefing(row: BriefingRosterSeed?)`),
  `BriefingRosterSeed` (the visiting row's daemon boot and pane) and
  `SessionDestination` (a visit token, the presented session, whether the screen
  starts on its ancestors, and the landing). `SessionDestination.replaces(_:)`
  says when an open replaces the session route last on the stack: another
  session or another landing replaces it, and any Briefing visit replaces an
  equal Briefing route with a fresh visit token so a repeat tap of the visited
  row recreates the screen after the terminal walk moved it; a terminal open of
  the same presentation and landing keeps the route it has.
- `BriefingRosterOffer` and `BriefingRosterScreen.offer(for:in:generation:at:name:)`
  answer what the roster offers the chosen row: no Terminal yet, the verified
  route to the exact live pane, or the reason that row has no Terminal. The
  roster asks the same `BriefingVisit.route(in:generation:)` the detail does, so
  a replaced, ended, duplicated or unplaced row stays in Briefing with the
  reason. `terminalSpeech` names the agent and location for duplicate names.
- `BriefingRosterView` gains an optional `selected` key, draws that row marked
  and announces it as selected, and keys each row's accessibility identifier by
  its pane. Row padding gives the selected mark room. Unselected rows keep the
  same wording and order.
- `BriefingRouteRefusal.statement` now owns the refusal wording once, and
  `BriefingDetailView.unavailableText(_:)` delegates to it.
- `SessionLanding` is carried through `SessionOpenRequest`, `HomeRoute.session`
  and `SessionScreen`. A Briefing landing opens the roster; the terminal is a
  separate step.
- `HostList.visit(_:)` reads the stored entry choice at the visit. With
  `briefing`, it opens the session with `landing: .briefing(row:)` seeded from
  the tapped `HomeAgent`'s boot and pane, and no agent focus; with `existing`, it
  still calls `open(row.profile, agent: row.agent)`. Explicit Terminal
  destinations, shortcuts and restored sessions keep `.terminal`.
  `openNow` replaces the path, carrying a fresh visit token, when
  `SessionDestination.replaces(path.last?.destination)` is true, and the session
  screen's `.id` is its `SessionDestination`. A Briefing tap in the in-session
  ancestor browser on the already-presented session therefore replaces its
  terminal route and lands on the roster with the visited row selected, instead
  of closing the browser with nothing shown; a repeat tap of the same row after
  the terminal walk still lands there because a Briefing visit always replaces
  the route.
- `SessionScreen` draws `BriefingRosterScreen` when the landing is `briefing`
  and the connection is ready, with the normal back button and a `Briefing`
  title. `openBriefingTerminal(_:)` checks the route again against the
  projection in hand, runs the existing in-session pane walk (`select` →
  `GoToSheet.Jump.begin` → `connection.goTo`), and switches `landing` to
  `.terminal` only after that walk is issued (`sidebarRequest != nil`); a
  refused jump keeps the person in Briefing with their selection. No preview,
  replacement session, generated input or replay is added.
- `BriefingEntry.landing(for:)` maps that decision to a `SessionLanding`; `BriefingEntry.presented` is now `true` and `BriefingEntry.Route.briefing`
  replaces `.briefingDetail` (the route names the Briefing surface; the detail
  lives inside it). `BriefingEntryTests` keeps every case (8 before and after)
  and states the new truth: the replaced fallback test's assertions are
  necessarily inverted (`presented` is `true`, and `.briefing` on an agent-row
  tap no longer opens the terminal), `.briefing` on an agent-row tap opens
  Briefing, and every other origin and `.existing` keep the terminal.
- `MobileSettings` footer and `mobile/README.md` now state what the switched-on
  entry opens. The Android paragraphs in `mobile/README.md` are unchanged.
- `.github/workflows/ios-pr-tests.yml` adds
  `SpaceportMobileTests/BriefingRosterScreenTests` and
  `SpaceportMobileTests/SessionDestinationTests` to the hermetic list. No new
  capture name was added, so `scripts/ios-fixture-images.py` is unchanged.
- `mobile/rust/tests/fixtures/briefing-roster.json` is unchanged; no new fixture
  case was needed. Duplicate names and stale ages come from the caller's names
  and the injected clock, not from the shared snapshot fixture.

### D5I entry decision for the roster slice

`BriefingEntry.presented` is `true` because this build presents an agent's
Briefing (the session roster) behind Home's agent row. A `briefing` choice now
opens the roster with no pane focus; the selected row's Terminal opens the exact
pane. Detail remains #759. Every other origin keeps the terminal, and an invalid
or missing stored value still reads as `existing` without being rewritten.

## New and updated tests

New `mobile/apple/Tests/BriefingRosterScreenTests.swift` (8 cases, synthetic
readings only):

- `testRowsAreNamedFromTheProjectionsOwnPaneLabels`: agent name, terminal title,
  pane title; an empty or id-like name lets the roster state `Unnamed agent`.
- `testDuplicateNamesStayTwoRowsAndSelectTheKeyedRow`: two `Mira` rows stay
  separate by stable key, each key's Terminal offer names its own pane, status
  and age, and a reordered reading keeps the key.
- `testNoAgentsStatesTheEmptyReadingAndOffersNothing`: the empty reading is not
  the unread sentence, there is no row to choose, and a missing key records no
  selection.
- `testARetainedReportShowsNotReachableAndRefusesTerminal`: an offline row keeps
  the last report's age, says `Not reachable` instead of the status it kept, and
  Terminal stays in Briefing with `Terminal needs an active, verified
  connection.`
- `testAStaleObservationKeepsItsReportedStatusAndStatesItsAge`: a stale current
  reading keeps its status and shows `2h`; a clock behind the report states no
  age; offline stays distinguishable from stale.
- `testAnOldSelectionStaysInBriefingAndStatesWhyThereIsNoTerminal`: another
  generation, boot, listing, duplicate, placement or missing projection refuses
  the Terminal and keeps the selection; a tap drawn in another generation
  records nothing.
- `testTheTerminalShortcutNamesItsAgentAndLocation`: the Terminal announcement
  includes the agent and location, or only the agent when no location is given.
- `testAVisitSeededAtARowSelectsThatRowByStableKey`: a visit seeded at the
  second of two same-named rows selects that exact row and its pane; a seed from
  another boot or for an unlisted pane selects nothing; an unread projection or
  an existing choice keeps the visit as it was.

New `mobile/apple/Tests/SessionDestinationTests.swift` (4 cases):

- `testABriefingTapOnThePresentedSessionReplacesItsTerminalRoute`: a Briefing
  landing replaces the terminal landing of the same presented session, changes
  the destination identity, carries the seed, and leaves the same presentation
  and terminal landing unchanged.
- `testARepeatBriefingTapReplacesAfterTheWalkMovedTheScreenToItsTerminal`: a
  repeat Briefing tap of the same seeded row replaces the equal Briefing route
  with a fresh visit token so the screen is recreated on the roster; a terminal
  open replaces the stale Briefing route, and a terminal route keeps itself.
- `testAnotherSessionOrAnotherBriefingRowReplacesTheRoute`: another session or
  another Briefing row replaces the route; no session route opens the
  destination.
- `testASeedNamesOnlyItsOwnBootAndPane`: a seed matches only its boot and pane,
  not another boot's pane id or a same-named neighbour; `briefingRow` reads only
  Briefing landings.

`BriefingEntryTests` keeps all 8 cases and states the new truth. The replaced
fallback test's assertions are inverted: `presented` is `true` and `.briefing`
on an agent-row tap opens Briefing rather than the terminal. The route, landing
and draft-preservation cases pin the updated truth, and the landing case now
also checks that a Briefing landing carries the visiting row's seed while every
other landing drops it.

## Before and after

Before: `BriefingEntry.presented == false`, so a `briefing` choice on Home's
agent row fell back to `open(row.profile, agent: row.agent)` and the terminal.
The roster existed only as the B4 component render.

After: a `briefing` choice opens the session screen on the Briefing roster. The
screen shows the location, each row's name, status and observation age, marks
the row chosen by stable key, and offers a separate Terminal target or states
why it cannot open one. The Settings footer and README say so.

The mockup includes real SwiftUI `ImageRenderer` renders at 393 and 820 points
from the iPhone simulator 26.0 runtime: B4 component renders as Before, and this
branch's rows named by `BriefingRosterScreen.name`, offered by
`BriefingRosterScreen.offer` and announced by `terminalSpeech` as After. These
are component/screen-content renders, not device screenshots; the screen's
`ScrollView` wrapper is omitted because `ImageRenderer` does not rasterize it.

## Review round 1 (production Swift)

The production Swift review returned REQUEST-CHANGES with three findings; all
three are fixed in this round.

- **P1 — Briefing tap in the in-session ancestor browser was a silent no-op.**
  With the Briefing choice on, tapping an agent row in the shared ancestor
  browser closed the browser and opened the already-presented session with
  `agent: nil`; `openNow` kept the existing route and `MobileConnection.present`
  returned early, so nothing was shown. Fixed by making the session screen's
  destination identity landing-aware (`SessionDestination` as the `.id`), by
  replacing the route when the presentation or landing differs
  (`SessionDestination.replaces`), and by seeding the Briefing landing with the
  tapped row's boot and pane so the roster selects that row by stable key.
  Terminal and existing-choice behaviour is unchanged: the same presentation
  and landing keep the route, and the existing choice still calls
  `open(row.profile, agent: row.agent)`.
- **P2 — landing flipped before the pane walk was issued.** `SessionScreen`
  now calls `select` first and switches `landing` to `.terminal` only when
  `sidebarRequest != nil`, so a refused jump keeps the person in Briefing with
  their selection.
- **P2 — Terminal offer could scroll off-screen.** `BriefingRosterScreen` now
  pins the Terminal offer or refusal in a footer below the scrolling rows, so
  it stays reachable with many rows. The published mockup was updated to
  version 3 with a review-round addendum, the interactive frames now pin the
  footer, and the embedded After renders show the pinned footer and the seeded
  selection.

What ran this round: the minimal `/tmp` harness rerun for the touched tests
(79 tests, 0 failures, including the new `SessionDestinationTests` and the seed
case in `BriefingRosterScreenTests`), `xcrun swiftc -parse` on all changed Swift
files, `just check-file-size`, `just check-sorted`, `just check-conventions`,
`just format-check`, `just check-spec` and the iOS fixture-script tests. The
repository app target and hermetic suite still need CI `xcode-27` (local Xcode
26.0.1 cannot build the app target).

## Delta review (production Swift)

The delta review verified the P1 and both P2 fixes and returned COMMENT with one
P2 residual of the same no-op family; it is fixed in this round.

- **P2 residual — route and screen landing disagree after Terminal-from-Briefing.**
  `SessionScreen.openBriefingTerminal` flips only the screen's own `@State`
  landing to `.terminal`; the pushed route still says `.briefing(row: X)`.
  Tapping the same row X again in the ancestor browser therefore compared equal
  in `SessionDestination.replaces` (same presentation and same `.briefing(X)`
  seed), kept the route, left the screen's landing at `.terminal`, and showed
  nothing. Fixed by giving each replaced route a `SessionDestination.visit` UUID
  (also part of the screen's `.id`) and making any Briefing visit replace an
  equal Briefing route, so a repeat tap of row X creates a new destination,
  recreates the screen, and lands on the roster with row X seeded again. The
  walk is not reset and back navigation is untouched: the route is not rewritten
  while the walk runs; only a later Briefing visit replaces it, and a terminal
  open of the same presentation and landing still keeps its route (an explicit
  terminal open over a stale Briefing route replaces it to bring the two in
  step). Added `testARepeatBriefingTapReplacesAfterTheWalkMovedTheScreenToItsTerminal`;
  the other destination cases now include the visit token and the replaced-route
  rule. No visible change, so the mockup stays at version 3.

What ran this round: the minimal `/tmp` harness rerun for the touched tests
(80 tests, 0 failures, including `SessionDestinationTests` 4/4),
`xcrun swiftc -parse` on all changed Swift files, and
`just check-file-size && just check-sorted && just check-conventions && just format-check`.
`HostList` and `SessionScreen` still need CI `xcode-27` to type-check and run
the repository suite (local Xcode 26.0.1 cannot build the app target).

## Native evidence and captures

Local Xcode 26.0.1 cannot build the iOS app target (`TerminalHeader.swift:7`
needs the iOS 27.1 `toolbarVerticalEdge` symbol, and `SessionScreen.swift`'s
pre-existing `terminalContent` body exceeds the local type-check budget). The
native evidence for this branch is therefore finished on CI. The pull request's
`ios-pr-tests.yml` workflow runs on `xcode-27`: it runs the hermetic suite
including `BriefingRosterScreenTests` and exports the simulator-rendered
synthetic roster PNGs from `SyntheticBriefingRosterFixtureTests` as the
`ios-fixture-images-<run_id>` artifact — duplicate names and offline, each at
phone and iPad widths. Those images are attached to the PR before merge.

The images embedded in the mockup are SwiftUI `ImageRenderer` renders of real
production components at 393 and 820 points, with the disclosed `ScrollView`
omission, not device screenshots. Real device captures, VoiceOver
announcements, keyboard navigation and Dynamic Type remain manual QA.

## Reproducible checks run

Run from `/Users/clint/code/spaceport/.worktrees/753-briefing-b5i` on macOS,
Xcode `26.0.1` (Build `17A400`), iOS Simulator SDK 26.0, simulator
`Spaceport-801` (`EC1B1A34-81F5-4A58-B485-BCB249C61DCC`, iOS 26.0).

### Rust libraries, bindings and Xcode project

```sh
./mobile/build-apple
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 16.85s
xcframework successfully written out to: /Users/clint/code/spaceport/.worktrees/753-briefing-b5i/mobile/.build/package.aNuFuJ/SpaceportMobileCore.xcframework
⚙️  Generating plists...
⚙️  Generating project...
⚙️  Writing project...
Created project at /Users/clint/code/spaceport/.worktrees/753-briefing-b5i/mobile/apple/SpaceportMobile.xcodeproj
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

CI runs this suite on `xcode-27`. A temporary local workaround for that
unrelated iOS 27.1 symbol (reverted, not in this branch) reached the second
pre-existing Xcode 26.0.1 failure in the untouched `terminalContent` body. The
error was captured mid-development, when the branch's lines above that body were
shorter; at the branch tip `VStack(spacing: 0) {` is `SessionScreen.swift:552`.
The quoted text is from the local Xcode 26.0.1 run:

```text
SessionScreen.swift: error: the compiler is unable to type-check this expression in reasonable time; try breaking up the expression into distinct sub-expressions
        VStack(spacing: 0) {
        ^~~~~~~~~~~~~~~~~~~~
** TEST FAILED **
```

This is the same pre-existing Xcode 26.0.1 limit recorded in
`docs/spaceport/evidence/briefing-b4.md` and `briefing-h2.md`.

### Minimal harness for the touched files (iPhone simulator, Xcode 26.0.1)

Because the repository app target needs Xcode 27.1, a minimal `/tmp/b5i/harness`
XcodeGen project named `SpaceportMobile` compiled these production files
unchanged: `BriefingEntry`, `BriefingRosterRows`, `BriefingRosterSelection`,
`BriefingRosterView`, `BriefingRoute`, `BriefingVisit`, `BriefingDetailView`,
`BriefingRosterScreen`, `SessionDestination`, the generated
`spaceport_mobile.swift` and the built `SpaceportMobileCore.xcframework`. It
added stand-ins for app types outside the
Briefing slice: `PaneActivity`, `HomeAgent.idleLabel`/`milliseconds`, `GoToPane`,
`MobilePane.displayPaneTitle`, `TerminalPreferences`, `TerminalAppearance` and
`SyntheticDraftFixture`. `GoToPane` is the route's destination type, not an
unrelated helper: the local route tests exercised the stand-in's `Equatable` and
initializer semantics, and CI `xcode-27` runs the same tests against the real
type. The harness ran the eleven real Briefing and destination test files,
including the new `BriefingRosterScreenTests` and `SessionDestinationTests` and
the updated `BriefingEntryTests`. The harness is not the repository project.

```sh
xcodebuild -project SpaceportMobile.xcodeproj -scheme SpaceportMobile -configuration Debug \
  -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" CODE_SIGNING_ALLOWED=NO test
```

```text
Test Suite 'BriefingDetailViewTests' passed at 2026-12-20 23:15:55.957.
	 Executed 11 tests, with 0 failures (0 unexpected) in 0.012 (0.028) seconds
Test Suite 'BriefingEntryTests' passed at 2026-12-20 23:15:55.995.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.035 (0.038) seconds
Test Suite 'BriefingRosterRowsTests' passed at 2026-12-20 23:15:56.022.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.017 (0.027) seconds
Test Suite 'BriefingRosterScreenTests' passed at 2026-12-20 23:15:56.037.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.007 (0.015) seconds
Test Suite 'BriefingRosterSelectionTests' passed at 2026-12-20 23:15:56.059.
	 Executed 7 tests, with 0 failures (0 unexpected) in 0.010 (0.016) seconds
Test Suite 'BriefingRosterTests' passed at 2026-12-20 23:15:56.069.
	 Executed 3 tests, with 0 failures (0 unexpected) in 0.008 (0.009) seconds
Test Suite 'BriefingRosterViewTests' passed at 2026-12-20 23:15:56.079.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.006 (0.010) seconds
Test Suite 'BriefingRouteTests' passed at 2026-12-20 23:15:56.100.
	 Executed 11 tests, with 0 failures (0 unexpected) in 0.015 (0.021) seconds
Test Suite 'BriefingVisitTests' passed at 2026-12-20 23:15:56.122.
	 Executed 10 tests, with 0 failures (0 unexpected) in 0.018 (0.022) seconds
Test Suite 'SessionDestinationTests' passed at 2026-12-20 23:15:56.129.
	 Executed 4 tests, with 0 failures (0 unexpected) in 0.005 (0.007) seconds
Test Suite 'SyntheticBriefingRosterFixtureTests' passed at 2026-12-20 23:15:56.228.
	 Executed 2 tests, with 0 failures (0 unexpected) in 0.095 (0.096) seconds
Test Suite 'SpaceportMobileTests.xctest' passed at 2026-12-20 23:15:56.229.
	 Executed 80 tests, with 0 failures (0 unexpected) in 0.228 (0.299) seconds
Test Suite 'All tests' passed at 2026-12-20 23:15:56.229.
	 Executed 80 tests, with 0 failures (0 unexpected) in 0.228 (0.300) seconds
** TEST SUCCEEDED **
```

The same harness rendered the After images in the mockup through SwiftUI
`ImageRenderer` at 393 and 820 points (`HarnessRenders testRenderStates` —
`TEST SUCCEEDED`); the renders were refreshed in review round 1 for the pinned
footer and the seeded selection.

### Repository checks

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
Ran 12 tests in 0.021s

OK
python3 scripts/check-conventions.py
cargo fmt --all -- --check
```

`python3 -m unittest scripts/test_ios_fixture_images.py scripts/test_ios_failure_lines.py`

```text
Ran 32 tests in 1.199s

OK
```

`xcrun swiftc -parse -sdk iphonesimulator -target arm64-apple-ios17.0-simulator <changed Swift files>`
— exit 0, no diagnostics.

## Failure cases found

No product defect was found in this scope:

- Duplicate names stay separate rows keyed by `BriefingRosterKey`; the Terminal
  offer for each key names that row's own pane, status and age, and a reordered
  reading keeps the key.
- No agents states `No agents are running in this session.` and offers no row.
- A retained report states `Not reachable` and the age of the last report, not
  the status it kept; Terminal stays in Briefing and states why.
- A stale current reading keeps its reported status and shows its age; a clock
  behind the report states no age.
- Another generation, boot, listing, duplicate, placement or missing projection
  refuses Terminal and keeps the selection.

Environment limits, not product defects (recorded above with their exact
output): the repository simulator tests cannot build under Xcode 26.0.1 because
`TerminalHeader.swift` needs the iOS 27.1 SDK and `SessionScreen.swift`'s
pre-existing `terminalContent` expression exceeds Xcode 26.0.1's type-check
budget.

## Not run

- The repository iOS unit suite on a simulator (blocked by the Xcode 26.0.1 /
  iOS 27.1 mismatch above); CI `ios-pr-tests.yml` on `xcode-27` runs it,
  including `BriefingRosterScreenTests` and `SessionDestinationTests`, and
  exports the simulator-rendered synthetic roster PNGs (`ios-fixture-images-<run_id>`
  artifact: duplicate names and offline at phone and iPad).
- `BriefingEntryWorkflowTests` and all UI tests (live simulator/device run).
- Real device captures of the Briefing roster, VoiceOver announcements, keyboard
  navigation and Dynamic Type (manual QA). The simulator-rendered synthetic
  roster PNGs come from the CI artifact noted in "Native evidence and captures".
- A real live SSH session through the Briefing screen, including the Terminal
  walk from the roster.
- Android, desktop GPUI, `just ci`, release builds and other CI-only jobs.
- The eight rollout cases in `docs/briefing-rollout.md` and the matched journey
  baseline (#827).

## Limits

- Local Xcode is 26.0.1; the app target requires Xcode 27.1. The harness proves
  the touched files compile and the Briefing tests pass against the generated
  binding, but it uses stand-ins for app types outside the Briefing slice
  (including `GoToPane`, the route's destination type, whose `Equatable` and
  initializer semantics the local route tests exercised) and is not the
  repository app target. CI `xcode-27` compiles and tests the real types.
- The mockup's embedded After images are SwiftUI `ImageRenderer` renders of the
  production rows and roster offer at two widths, with the screen's `ScrollView`
  wrapper omitted because `ImageRenderer` does not rasterize it; they are not
  screenshots from devices. The simulator-rendered synthetic roster PNGs come
  from the CI artifact; real device evidence remains manual QA.
- The addendum in the mockup records what shipped.

## Links

- Issue #753: <https://github.com/2389-research/spaceport/issues/753>
- Mockup: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5i/>
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>
- Native comparison v3 (B4): <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/>
- Briefing B4 evidence: [`briefing-b4.md`](briefing-b4.md)
