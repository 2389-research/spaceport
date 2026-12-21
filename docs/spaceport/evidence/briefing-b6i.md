# Briefing B6I: SwiftUI detail and mark reviewed (#759)

Issue [#759](https://github.com/2389-research/spaceport/issues/759), card `g759`,
part of [#710](https://github.com/2389-research/spaceport/issues/710). Base
`8d8f8b7484` (`origin/main` at branch creation), branch `feat/759-briefing-b6i`,
worktree `/Users/clint/code/spaceport/.worktrees/759-briefing-b6i`. Rebased onto
`ca0c94502d` (`origin/main`) before the final checks; no `mobile/apple` or
`mobile/rust` file changed between those two commits.

Mockup: [spaceport-briefing-b6i](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6i/)
(slug `spaceport-briefing-b6i`, version 1). It is interactive: fixture switch
(duplicate names, offline, stale reading, waiting), row selection opening the
detail (393) and the list beside the detail (820), the evidence/no-history gap,
the marker on one row, `Mark reviewed` changing only that row, returning without
moving another row's marker, and the simulated Terminal target. It embeds the
Before (B5I roster, selection only) and After (this branch) SwiftUI renders at
393 and 820 points.

Scope is the SwiftUI Briefing detail, the local review marker path and returning
to the roster. Terminal remains the exact existing interactive TUI through the
existing pane walk. Android, desktop, `mobile/rust` and the return-after-Terminal
record (#765) are outside this change.

## What the detail shows

The phone projection (`mobile/rust/src/projection/observations.rs`) publishes
one reading per agent session: the daemon's status, whether the reading is
current or retained (`reading`), whether any interval changes were kept
(`coverage`), and the observed/last-seen times. It retains no change history.
The detail therefore states exactly the facts the projection holds through the
existing `BriefingDetailView` components:

- the caller's own pane-derived name (`BriefingRosterScreen.name`), the status
  word (`BriefingRosterStatus.title`) and the age from the injected clock;
- evidence: `BriefingDetailView.currentReadingText` (`Latest report for this
  session.`) or, for a retained report, `retainedReadingText` (`Offline.
  Showing the last report.`);
- the gap: `BriefingDetailView.noHistoryText` (`This session has no change
  history to show.`), so an absent history is stated rather than drawn as a
  quiet interval.

No summary, suggestion, question, draft, excerpt or generated change is made
up. A stale but current reading keeps its reported status and shows its age; a
clock behind the report states no age.

## What changed

- `mobile/apple/Sources/BriefingDetailView.swift` adds
  `BriefingReviewOffer` (`.none`, `.mark(key)`, `.marked(key)`), optional
  `review` and `markReviewed` inputs with `.none`/no-op defaults, the
  `Mark reviewed` action and the read-only `Reviewed` marker. The buttons carry
  `briefing.detail.markReviewed` and `briefing.detail.reviewed` identifiers and
  agent-naming accessibility labels (`Mark reviewed, Mira` / `Mira, Reviewed`).
  Drawing or reading the detail still marks nothing; only the caller's deliberate
  callback moves the marker.
- `mobile/apple/Sources/BriefingRosterScreen.swift` now presents the chosen
  row's `BriefingDetailView` from the same `BriefingVisit` selection owner. On
  compact width a row tap opens the detail and `Roster` returns without changing
  the selection; on regular width the roster is drawn beside the detail. The
  pinned Terminal footer stays on the roster and the detail keeps its own
  Terminal target; both use the existing verified route and
  `SessionScreen.openBriefingTerminal` walk. `reviewOffer` offers `.mark` only
  for current finished work whose row the projection in hand still verifies;
  another generation, boot or host, a retained report, a missing or duplicated
  row offers no action and moves no marker (a marker already on the row is still
  reported as `.marked`). `markReviewed(_:using:)` invokes the caller's marker
  callback for that one key and nothing for any other offer. Selection still
  focuses, resizes, attaches and writes nothing.
- `mobile/apple/Sources/BriefingRosterView.swift` gains an optional `reviewed`
  closure (default false), draws the `Reviewed` marker beside the row's status
  words and announces it through `BriefingRosterItem.spoken(reviewed:)`. Existing
  row wording, order, keys and identifiers are unchanged when no row is marked.
- `mobile/apple/Sources/SessionScreen.swift` passes `briefingReviewed` and
  `markBriefingReviewed` closures (default no markers) into
  `BriefingRosterScreen`; its init keeps defaults so existing callers compile.
  The mark callback carries the live `MobileAgentObservation` looked up from
  `connection.view` at tap time, so the marker path can revalidate the live row.
- `mobile/apple/Sources/HostList.swift` supplies those closures from the saved
  catalog. `briefingReviewed` reads `HomeAgent.agent.marks?.settled` for the
  exact `(profile.id, bootId, paneId)`; `markBriefingReviewed` delegates to
  `ProfileStore.markBriefingReviewed(_:on:live:)`, reloads only after it
  succeeds, and surfaces `ProfileError.missingAgent` as a notice otherwise. No
  other row's marker changes and no terminal is written.
- `mobile/apple/Sources/BriefingReviewMark.swift` (new) holds the guarded mark
  path. It refuses with `ProfileError.missingAgent` when the live status is not
  `done` or its report is retained, when the saved row is not `done` or its
  state-change sequence differs from the live reading, or when the saved row is
  missing; it then reads the catalog back and refuses if `settled` was not
  recorded. This closes the silent no-op where `reviewOffer` saw live `done`
  while `AgentMarks.apply(.settle(true), status:)` wrote nothing against a
  saved snapshot that had moved off `done`. The existing
  `ProfileStore.mark(.settle(true), row:)` (`AgentMarks.settled`) remains the
  only write.
- `mobile/apple/Sources/CatalogReload.swift` adds
  `CatalogReload.adoptsWhileInSession(_:over:)` for the rule that a catalog
  whose hosts and profiles are unchanged updates the saved status or local
  review marker without reconciling retained connections or their drafts;
  `HostList.reload(whileInSession:)` uses it.
- Reused existing local review behavior: `AgentMarks.apply(.settle(true),
  status:)` only records settled work for the daemon's `done` status, and a new
  status or state-change sequence clears it. The detail therefore offers the
  local marker only for `.finished` current readings; waiting, working, idle,
  unknown and retained offline readings stay readable without offering it. The
  phone projection has no review boundary or change history, so the marker is
  this client's existing local per-agent marker, not a desktop boundary.

No new test class was added, so `.github/workflows/ios-pr-tests.yml` and
`scripts/ios-fixture-images.py` are unchanged. No new capture name was
exported; the existing synthetic roster fixture still compiles and passes.

### Before and after

Before: choosing a row in the Briefing roster only selected it (by stable key)
and offered its Terminal; the detail existed as a component with no screen
wiring, and no review action was reachable. A briefing tap from Home seeded the
roster row.

After: choosing a row opens that agent's `BriefingDetailView` with the prepared
reading's evidence and stated gap, a `Mark reviewed` action for current finished
work, and the reviewed marker. Marking one row moves only that stable key's
marker; returning keeps the selection and every other row's marker as it was.
Terminal is unchanged: exact verified pane through the existing walk.

## New and updated tests

All cases live in existing test classes, so the CI allowlist does not change.
They use synthetic readings, an injected clock, `AgentMarks` values and an
isolated `UserDefaults` suite for the mark-path test; no live connection,
daemon, host or wall clock is read.

`mobile/apple/Tests/BriefingRosterScreenTests.swift` (8 existing + 7 new):

- `testTheDetailShowsTheChosenRowsEvidenceAndGaps`: the chosen finished row's
  detail carries its own name, status, age, latest-report evidence and
  no-history gap; a retained offline report states its retained reading and the
  same gap; another row is not drawn for the chosen key.
- `testMarkingOneRowReviewedLeavesEveryOtherRowsMarkerUnchanged`: with two
  same-named finished `Mira` rows and a finished `Ellis`, the offer is `.mark`
  for the chosen key; applying it through `AgentMarks` leaves the other two rows
  unmarked and `.mark`-able; the roster reports only the marked key; re-marking
  a `.marked` row invokes no write.
- `testReturningFromTheDetailKeepsTheSelectionAndOtherMarkers`: reading the
  detail and returning keeps `BriefingVisit.chosen`, keeps the chosen row's
  Terminal route verified, leaves the waiting row's marker unset, and a seeded
  visit selects the same key and marker state without a neighbour.
- `testAnOldOrChangedSelectionOffersNoReviewOrTerminal`: another generation,
  another boot, a retained/offline report, no projection, a removed row and a
  duplicated row each offer no review action; a marker already on a retained row
  is reported unchanged; Terminal states its existing refusal; a waiting row is
  readable without a review action.
- `testTheTerminalStillOpensTheChosenRowsExactPane`: the finished row's Terminal
  offer is the verified `fixture-workspace-1`/`fixture-tab-2`/`fixture-pane-3`
  route, and offering it leaves focus, input target and go-to pending untouched.
- `testTheMarkPathRecordsOnlyOneFinishedRowAndRefusesAStaleSavedRow` (review
  fix): with a real `ProfileStore` in an isolated defaults suite and two saved
  done `Mira` rows, `store.markBriefingReviewed` marks only the tapped row;
  it refuses and writes nothing when the live reading is not done, when the
  saved snapshot moved off done while live is done, when the state-change
  sequence differs, or when the saved row is missing, and the already-reviewed
  row keeps its marker.
- `testTheInSessionReloadAdoptsOnlyAnUnchangedHostAndProfiles` (review fix):
  `CatalogReload.adoptsWhileInSession` adopts a catalog whose only change is a
  session's saved status, and refuses a retagged host or renamed session.

`mobile/apple/Tests/BriefingDetailViewTests.swift` (11 existing + 1 new):

- `testTheReviewActionAndMarkerNameTheDrawnAgent`: `Mark reviewed`/`Reviewed`
  wording, `Mark reviewed, Mira`/`Mira, Reviewed` announcements, key parts
  absent, and reading the detail focuses nothing and writes nothing.

`mobile/apple/Tests/BriefingRosterViewTests.swift` (8 existing + 1 new):

- `testAReviewMarkerIsAnnouncedBesideTheRowsOwnWords`: the row's existing spoken
  words are unchanged unmarked; the reviewed form appends `, Reviewed` without
  changing the status, age or key secrecy.

## Reproducible checks run

Run from `/Users/clint/code/spaceport/.worktrees/759-briefing-b6i` on macOS,
Xcode `26.0.1` (Build `17A400`), iOS Simulator SDK 26.0, simulator
`Spaceport-801` (`EC1B1A34-81F5-4A58-B485-BCB249C61DCC`, iOS 26.0).

### Rust libraries, bindings and Xcode project

```sh
./mobile/build-apple
```

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.25s
xcframework successfully written out to: /Users/clint/code/spaceport/.worktrees/759-briefing-b6i/mobile/.build/package.E8wmcb/SpaceportMobileCore.xcframework
⚙️  Generating plists...
⚙️  Generating project...
⚙️  Writing project...
Created project at /Users/clint/code/spaceport/.worktrees/759-briefing-b6i/mobile/apple/SpaceportMobile.xcodeproj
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

A temporary local workaround for that unrelated iOS 27.1 symbol (reverted, not in
this branch) reached the pre-existing Xcode 26.0.1 type-check limit in the
untouched `terminalContent` body:

```text
/Users/clint/code/spaceport/.worktrees/759-briefing-b6i/mobile/apple/Sources/SessionScreen.swift:559:9: error: the compiler is unable to type-check this expression in reasonable time; try breaking up the expression into distinct sub-expressions
        VStack(spacing: 0) {
        ^~~~~~~~~~~~~~~~~~~~
```

This is the same pre-existing limit recorded in
`docs/spaceport/evidence/briefing-b4.md` and `briefing-b5i.md`.

### Minimal harness for the touched files (iPhone simulator, Xcode 26.0.1)

A `/tmp/b6i/harness` XcodeGen project named `SpaceportMobile` compiled these
production files unchanged against the worktree's built
`SpaceportMobileCore.xcframework`: `AgentMarks`, `BriefingDetailView`,
`BriefingEntry`, `BriefingRosterRows`, `BriefingRosterScreen`,
`BriefingRosterSelection`, `BriefingRosterView`, `BriefingRoute`,
`BriefingVisit`, `BriefingReviewMark`, `CatalogReload`, `HostProfiles`,
`HomeAgent`, `SessionDestination`, the generated `spaceport_mobile.swift`,
and the eleven real Briefing/destination test files. It adds stand-ins for app
types outside the Briefing slice: `PaneActivity`, `GoToPane`,
`MobilePane.displayPaneTitle`, `TerminalPreferences`, `TerminalAppearance`,
`SyntheticDraftFixture`, `AgentCounts`, `AgentWidgetSnapshot`,
`SpaceportAppShortcuts`, `AgentQuery` and `HostCatalog.lastOpenedSession`.
`GoToPane` is the route's destination type, not an unrelated helper; CI
`xcode-27` runs the same tests against the real type. The harness compiles
`HostProfiles`/`HomeAgent`/`ProfileStore` so the new mark-path guard is exercised
against the real store; it still does not compile `HostList` or `SessionScreen`,
and it is not the repository project.

```sh
xcodebuild -project SpaceportMobile.xcodeproj -scheme SpaceportMobile -configuration Debug \
  -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" CODE_SIGNING_ALLOWED=NO test
```

```text
Test Suite 'BriefingDetailViewTests' passed at 2026-12-21 03:29:49.083.
	 Executed 12 tests, with 0 failures (0 unexpected) in 0.011 (0.023) seconds
Test Suite 'BriefingEntryTests' passed at 2026-12-21 03:29:49.119.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.033 (0.036) seconds
Test Suite 'BriefingRosterRowsTests' passed at 2026-12-21 03:29:49.132.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.011 (0.013) seconds
Test Suite 'BriefingRosterScreenTests' passed at 2026-12-21 03:29:49.192.
	 Executed 15 tests, with 0 failures (0 unexpected) in 0.054 (0.059) seconds
Test Suite 'BriefingRosterSelectionTests' passed at 2026-12-21 03:29:49.207.
	 Executed 7 tests, with 0 failures (0 unexpected) in 0.012 (0.015) seconds
Test Suite 'BriefingRosterTests' passed at 2026-12-21 03:29:49.216.
	 Executed 3 tests, with 0 failures (0 unexpected) in 0.008 (0.009) seconds
Test Suite 'BriefingRosterViewTests' passed at 2026-12-21 03:29:49.232.
	 Executed 9 tests, with 0 failures (0 unexpected) in 0.007 (0.016) seconds
Test Suite 'BriefingRouteTests' passed at 2026-12-21 03:29:49.253.
	 Executed 11 tests, with 0 failures (0 unexpected) in 0.012 (0.021) seconds
Test Suite 'BriefingVisitTests' passed at 2026-12-21 03:29:49.278.
	 Executed 10 tests, with 0 failures (0 unexpected) in 0.011 (0.024) seconds
Test Suite 'SessionDestinationTests' passed at 2026-12-21 03:29:49.290.
	 Executed 4 tests, with 0 failures (0 unexpected) in 0.010 (0.011) seconds
Test Suite 'SyntheticBriefingRosterFixtureTests' passed at 2026-12-21 03:29:49.378.
	 Executed 2 tests, with 0 failures (0 unexpected) in 0.088 (0.088) seconds
Test Suite 'SpaceportMobileTests.xctest' passed at 2026-12-21 03:29:49.379.
	 Executed 89 tests, with 0 failures (0 unexpected) in 0.256 (0.319) seconds
Test Suite 'All tests' passed at 2026-12-21 03:29:49.379.
	 Executed 89 tests, with 0 failures (0 unexpected) in 0.256 (0.321) seconds
** TEST SUCCEEDED **
```

The same harness rendered the After images embedded in the mockup through
SwiftUI `ImageRenderer` at 393 and 820 points (`HarnessRenders
testRenderStates` — `TEST SUCCEEDED`, 1 test, 0 failures), using the same
synthetic duplicate-names, finished/waiting, offline and stale readings.

### Swift parse and repository checks

```sh
SDK=$(xcrun --sdk iphonesimulator --show-sdk-path) &&
xcrun swiftc -parse -sdk "$SDK" -target arm64-apple-ios17.0-simulator \
  mobile/apple/Sources/BriefingRosterScreen.swift \
  mobile/apple/Sources/BriefingDetailView.swift \
  mobile/apple/Sources/BriefingRosterView.swift \
  mobile/apple/Sources/BriefingReviewMark.swift \
  mobile/apple/Sources/CatalogReload.swift \
  mobile/apple/Sources/SessionScreen.swift \
  mobile/apple/Sources/HostList.swift \
  mobile/apple/Tests/BriefingRosterScreenTests.swift \
  mobile/apple/Tests/BriefingDetailViewTests.swift \
  mobile/apple/Tests/BriefingRosterViewTests.swift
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
Ran 12 tests in 0.017s

OK
python3 scripts/check-conventions.py
cargo fmt --all -- --check
```

```sh
just check-spec
```

```text
......................................................
----------------------------------------------------------------------
Ran 54 tests in 1.491s

OK
```

```sh
python3 -m unittest scripts/test_ios_fixture_images.py scripts/test_ios_failure_lines.py
```

```text
................................
----------------------------------------------------------------------
Ran 32 tests in 1.185s

OK
```

```sh
node --check /tmp/b6i/mockup.js
```

`NODE_OK` (exit 0).

Mockup publish and read-back:

```sh
curl -fsS -o /tmp/b6i/mockup-readback.html -w "%{http_code} %{size_download}\n" \
  https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6i/
```

```text
200 285369
```

`artifact get spaceport-briefing-b6i` (before publish: `no artifact
"spaceport-briefing-b6i"`; after: `"slug": "spaceport-briefing-b6i"`, `"title":
"#759 · Briefing B6I — SwiftUI detail and mark reviewed"`, `"kind": "page"`,
`"version": 1`, `"url":
"https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6i/"`, one
`index.html` file, 261912 bytes).

## Failure cases found

The review round's P2 silent no-op is fixed below; no other product defect was
found in this scope:

- One of two same-named finished rows can be marked reviewed; the other row's
  marker is unchanged and re-marking a marked row writes nothing.
- A retained/offline report is readable, states it is not current and the
  no-history gap, offers no review action, and refuses Terminal with
  `Terminal needs an active, verified connection.` A marker already on that row
  stays stated without moving.
- Another generation, another daemon boot, another host, a missing row or a
  duplicated row offers no review action and refuses Terminal with its own
  reason; selection stays where it was.
- A non-finished row (waiting/working/idle/unknown) is readable without
  offering the local review marker; the existing `AgentMarks.settle` path only
  records `done` work.
- A stale but current reading keeps its reported status and its age; a clock
  behind the report states no age.

Environment limits, not product defects (recorded above with exact output):
the repository simulator tests cannot build under Xcode 26.0.1 because
`TerminalHeader.swift` needs the iOS 27.1 SDK and `SessionScreen.swift`'s
pre-existing `terminalContent` expression exceeds Xcode 26.0.1's type-check
budget.

## Review follow-up

Both reviewers returned on the B6I branch: **production: APPROVE** (P2s) and
**tests/evidence: COMMENT** (P2s only, no P0/P1). This round addresses the P2s
and records the remaining notes.

- **P2 (production) — `Mark reviewed` could be a silent no-op.** `reviewOffer`
  gates on the live projection (`done`), while `AgentMarks.apply(.settle(true),
  status:)` gates on the saved snapshot's status. If the saved snapshot had
  moved off `done` since the last `recordLastSeen` write (or the saved row was
  missing), `store.mark` could succeed writing nothing and the offer recomputed
  to `.mark` again. Fixed by carrying the live `MobileAgentObservation` from
  `SessionScreen` and guarding the write in
  `ProfileStore.markBriefingReviewed(_:on:live:)`: live status must be `done`
  with a reported reading, the saved row must be `done` with the same
  state-change sequence, and the catalog is read back to confirm `settled` was
  recorded. Every refusal throws `ProfileError.missingAgent`, which
  `HostList` shows as a notice rather than a silent no-op; fail-closed behaviour
  is kept. Added `testTheMarkPathRecordsOnlyOneFinishedRowAndRefusesAStaleSavedRow`.
- **P2 (tests/evidence) — CI coverage sentence overstated.** CI `xcode-27`
  compiles `HostList` and `SessionScreen`; the new mark-path guard is covered by
  `BriefingRosterScreenTests.testTheMarkPathRecordsOnlyOneFinishedRowAndRefusesAStaleSavedRow`
  through the real `ProfileStore`, and the reload adoption rule by
  `testTheInSessionReloadAdoptsOnlyAnUnchangedHostAndProfiles` through
  `CatalogReload.adoptsWhileInSession`. `HostList`'s private callback wiring
  (`briefingReviewed` / `markBriefingReviewed` invocation and the `reload()`
  call) is compiled by CI but still has no HostList-targeted test until one
  lands. The local harness now also compiles `HostProfiles`, `HomeAgent`,
  `AgentMarks`, `CatalogReload` and `BriefingReviewMark` with stand-ins for
  unrelated app types (`AgentCounts`, `AgentWidgetSnapshot`,
  `SpaceportAppShortcuts`, `AgentQuery`, `lastOpenedSession`), while still not
  compiling `HostList` or `SessionScreen`.
- **P2 notes — line ceiling, mockup verification, device checks.**
  `HostList.swift` is 973/1000 lines; the next Briefing slice will hit the
  ceiling and should split its HostList additions. Human verification of the
  interactive mockup is still outstanding (`spaceport-briefing-b6i`, v1; no
  visible change this round). Device VoiceOver, Dynamic Type and UI tests were
  not run.

## Not run

- The repository iOS unit suite on a simulator (blocked by the Xcode 26.0.1 /
  iOS 27.1 mismatch above); CI `ios-pr-tests.yml` on `xcode-27` runs it,
  including all eleven Briefing/destination suites and the existing synthetic
  roster captures. No new capture name was exported.
- `BriefingEntryWorkflowTests` and all UI tests (live simulator/device run); the
  Briefing roster/detail workflow was exercised in the mockup and harness tests,
  not in a live app.
- Real device captures of the Briefing detail, VoiceOver announcements,
  keyboard navigation and Dynamic Type (manual QA). The embedded After renders
  are SwiftUI `ImageRenderer` component renders, not device screenshots.
- A live SSH session through the Briefing detail's Terminal walk and back (#765).
- Android (#760), desktop (#758), `just ci`, release builds and other CI-only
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
  `HostList` and `SessionScreen`; the mark-path guard and reload-adoption rule
  are covered through `ProfileStore.markBriefingReviewed` and
  `CatalogReload.adoptsWhileInSession` tests in `BriefingRosterScreenTests`,
  while HostList's private callback wiring itself is only compiled until a
  HostList-targeted test lands. The local harness does not compile `HostList`
  or `SessionScreen`.
- The phone projection retains no change history or review boundary, so the
  detail states the latest report and the no-history gap and the review marker
  is the client's existing local `AgentMarks.settled` per-agent marker. A
  `done` row beyond the existing bounded saved-agent cache (`SeenAgent.cacheLimit
  = 32`, plus marked rows) fails closed with `missingAgent` through
  `ProfileStore.mark`, like Home's own agent marks.
- The mockup's embedded renders are SwiftUI `ImageRenderer` renders of the
  production components with the `ScrollView` wrapper omitted because
  `ImageRenderer` does not rasterize it; they are not screenshots from devices.
  Native device evidence remains manual QA; the CI `xcode-27` job runs the real
  suite.

## Links

- Issue #759: <https://github.com/2389-research/spaceport/issues/759>
- Mockup: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6i/>
- Prior slice B5I: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5i/> ·
  [`briefing-b5i.md`](briefing-b5i.md)
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>
