# Briefing C4I: SwiftUI restore the visit after the Terminal (#765)

Issue [#765](https://github.com/2389-research/spaceport/issues/765), card `g765`,
part of [#713](https://github.com/2389-research/spaceport/issues/713). Base
`5f36246027d6488996928363c5be295c8c12321c` (`origin/main` at branch creation,
after B6I #1582, C2I #1584, C3 #731, B7 #825, B8 #828 and C6 #822),
branch `feat/765-briefing-c4i`, worktree
`/Users/clint/code/spaceport/.worktrees/765-briefing-c4i`. Rebased onto
`de18bee612` (`origin/main`, #1589 refreshed `mobile/rust/Cargo.lock` after
#1587); no Swift file changed between the two bases, and every check below was
rerun on the rebased branch.

Mockup: [spaceport-briefing-c4i](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4i/)
(slug `spaceport-briefing-c4i`, version 1, `kind: page`, `visibility: everyone`,
`comments: on`). It is interactive: a Before (origin/main) / After (this branch)
switch, a same-generation / changed-generation return condition, **Open Terminal
(⌘↩)** and **Return via agent row (tap Ellis)** steps, the 393 and 820 layouts,
the two same-named `Mira` rows with a reading-position marker, the chosen detail,
the connection's draft card (restored/sendable vs withheld), a return-record
inspection ledger and an event log. It embeds the Before and After SwiftUI
`ImageRenderer` renders at 393 and 820 points.

Scope is the SwiftUI Briefing visit's memory-only return after the Terminal:
the chosen row, its detail, the roster reading position and the conversation an
unsent draft belongs to. Android (#766), desktop (#764), `mobile/rust` and
`mobile/android` are outside this change. Terminal remains the exact existing
interactive TUI through `SessionScreen.openBriefingTerminal`'s verified pane
walk: no preview, replacement session, generated shell input or automatic
replay.

## What changed

- `mobile/apple/Sources/BriefingReturn.swift` (new) holds the memory-only return
  record and the one path that keeps it:
  - `BriefingReturn` is the Swift counterpart of
    `spaceport_client::briefing_return::VisitReturn` and the desktop
    `briefing::return_path`, with the phone projection's own stable key (saved
    connection, daemon boot and pane) in place of the provider conversation
    identity the phone does not publish. It holds the connection generation it
    was read in, the chosen row's stable key, the roster reading position (the
    top row's key), whether the compact detail was showing, and the pane key an
    unsent draft belongs to. It holds no draft text and no terminal cells and is
    never written anywhere.
  - `notingDraft(_:in:)` names the draft only when the connection's
    `TerminalDraft` is non-empty and addressed to the visit's own pane, with no
    popup, in the same daemon boot. Another pane, popup, boot or an empty draft
    names nothing; the text stays with the connection's own draft.
  - `restore(in:generation:)` resolves each part on its own key against the
    projection in hand. Another connection generation, another host or boot, a
    roster reading not yet taken (`rosterObservedAtMs` nil or zero), or a place
    listed zero or more than once keeps nothing: no selection, position, detail
    or draft target is carried to a neighbour, and a changed generation or boot
    never inherits a sendable draft target. The detail flag comes back only with
    the selection it belonged to; the anchor and draft resolve independently, as
    in the shared model.
  - `BriefingReturnPath` keeps the one visit a connection left for a Terminal. A
    later leave replaces the earlier visit, `take()` spends the record so a
    second return cannot offer the same visit again, and `forget()` ends a leave
    whose Terminal never opened.
- `mobile/apple/Sources/BriefingRosterScreen.swift`:
  - Tracks the roster's reading position in `@State anchor` through
    `ScrollView.scrollPosition(id:)` on the rows' stable keys (the rows are the
    scroll targets, marked in `BriefingRosterView`). Choosing a row now carries
    that reading position as the visit anchor instead of the previously chosen
    key.
  - Adds `leave` and `takeReturn` inputs. Opening the chosen row's Terminal from
    the roster footer, the detail or `⌘↩` hands the checked route's visit record
    to `leave`; a refusal in the shared activation leaves the visit untouched.
  - On appearance (and when the projection first arrives) the screen takes the
    pending record once and applies it through `returned(_:to:in:generation:
    anchor:detail:)`: the restored row is chosen again by its stable key in the
    current view and generation, the reading position is put back and the
    compact detail comes back with its row. A stale or replaced part leaves the
    visit, position and detail as they were; `chooseSeed` then selects the
    existing entry's tapped row, as before.
- `mobile/apple/Sources/BriefingRosterView.swift`: the rows container carries
  `scrollTargetLayout()` so the roster's `scrollPosition(id:)` names one
  session's stable key rather than a row number. Row wording, order, selection
  and accessibility are unchanged.
- `mobile/apple/Sources/SessionScreen.swift`: passes `leave` (naming the
  connection's draft through `notingDraft`) and `takeReturn` (spending
  `connection.briefingReturn`) into `BriefingRosterScreen`. `openBriefingTerminal`
  clears the just-left record with `forget()` when its revalidation or the pane
  walk is refused, so a refused Terminal leaves no visit waiting for a return.
  The existing `select` → `GoToSheet.Jump.begin` → `connection.goTo` walk and
  `landing = .terminal` are unchanged.
- `mobile/apple/Sources/MobileConnection.swift`: holds the connection's
  `BriefingReturnPath` in memory (`var briefingReturn`), and clears it in
  `leave()` with the connection's draft. A recreated connection has none, and a
  parked or reconnected connection has a new generation, so a stale record
  resolves to nothing.
- `mobile/apple/Tests/BriefingReturnTests.swift` (new class) and
  `mobile/apple/Tests/BriefingRosterScreenTests.swift` cover the model and the
  screen's returned state; `BriefingReturnTests` is added to the hermetic list
  in `.github/workflows/ios-pr-tests.yml`. No new capture name was exported, so
  `scripts/ios-fixture-images.py` is unchanged.

### Before and after

Before: opening the Terminal from Briefing and returning through the existing
entry (the in-session ancestor browser's agent row, `HostList.visit` with
`landing: .briefing(row: seed)`) recreated the Briefing screen seeded only to
the tapped row. The previously chosen row, its detail and the roster's reading
position were lost; the connection's draft was kept.

After: leaving for the Terminal keeps the visit in memory on the connection
(selection, reading position, compact detail, and the pane an unsent draft
belongs to). Returning to Briefing through the same entry spends the record once
and restores the chosen row by its stable key, its detail and the reading
position while the projection in hand still keeps them in the same connection
generation and boot. Two same-named sessions round-trip to their own rows and
panes. A changed generation or daemon boot restores nothing and inherits no
draft target; the existing entry's seed selects the tapped row instead. The
draft's own `TerminalDraft.canSend(to:)` gate still blocks sending to a target
that changed, and the restored visit focuses, attaches, sends, replays, previews
and replaces nothing.

## New and updated tests

All cases use synthetic readings, an injected clock and synthetic draft targets;
no live connection, daemon, host, wall clock or sleep is read.

`mobile/apple/Tests/BriefingReturnTests.swift` (new class, 7 cases; added to the
CI allowlist):

- `testAnUnchangedVisitComesBackWithItsRowPositionDetailAndDraft`: the chosen
  second same-named `Mira` row comes back by its stable key with the reading
  position, detail flag and draft key after a status change and reorder; its
  route verifies the exact `fixture-pane-2`; no focus or input target is set;
  the draft text stays with the connection's draft and is sendable only to the
  same live target.
- `testTwoSameNamedRowsRoundTripToTheirOwnRowAndPane`: both `Mira` rows round-
  trip to their own key, reading position, draft and verified pane
  (`fixture-pane-1` / `fixture-pane-2`) and never to the neighbour.
- `testAnotherConnectionGenerationKeepsNothingAndTheDraftIsNotSendable`: another
  generation restores no selection, anchor, detail or draft target; the same
  draft is not sendable to the new connection's target or to the pane id reused
  by another daemon boot, and its text is untouched.
- `testAnotherBootHostOrMissingRowKeepsOnlyThePartsTheReadingStillNames`: a
  rebooted daemon, another host, a duplicated listing, a missing row, an unread
  projection (`rosterObservedAtMs` nil or zero) and no projection keep nothing
  for the replaced part (a position whose row is still listed once returns
  alone); a retained offline report still restores the row and its detail while
  the Terminal stays refused `.offline` and the draft cannot send.
- `testTheDraftIsNamedOnlyForTheVisitsOwnPaneAndBoot`: another pane, a popup,
  another boot and an empty draft name nothing; the visit's own pane in the
  boot it was read in is named.
- `testAReturnIsAnsweredOnceAndALaterLeaveReplacesTheEarlierVisit`: the path
  answers nil until a leave, a later leave replaces an earlier visit, `take()`
  spends the record and `forget()` ends a leave whose Terminal never opened.
- `testThePartsComeBackOnlyWithTheirOwnRow`: a replaced chosen row restores only
  its still-listed position (no selection, detail or draft); a gone position row
  restores only the selection, its detail and its draft, never a substitute row.

`mobile/apple/Tests/BriefingRosterScreenTests.swift` (17 existing + 2 new):

- `testAReturnToBriefingPutsBackTheSameRowItsDetailAndItsReadingPosition`: a
  fresh screen's `returned` state from a left record selects the second `Mira`
  by its stable key, keeps the first `Mira` as the reading position and restores
  the compact detail; the returned row's Terminal is its own verified
  `fixture-pane-2`; the return sets no focus or input target and queues no
  navigation; the existing return entry's seed (the first `Mira`/Ellis) does not
  replace the restored row.
- `testAReturnOnAnotherGenerationOrBootLeavesTheEntryToItsSeed`: another
  generation and a restarted daemon restore nothing; the visit stays empty and
  the existing seed selects the tapped row by its stable key, while a seed from
  the old boot selects no row in the rebooted reading.

The existing Briefing, selection, route, visit, destination and fixture tests
are unchanged and still pass.

## Reproducible checks run

Run from `/Users/clint/code/spaceport/.worktrees/765-briefing-c4i` on macOS,
Xcode `26.0.1` (Build `17A400`), iOS Simulator SDK 26.0, simulator
`Spaceport-801` (`EC1B1A34-81F5-4A58-B485-BCB249C61DCC`, iOS 26.0).

### Rust libraries, bindings and Xcode project

```sh
./mobile/build-apple
```

```text
   Compiling spaceport-mobile v0.1.0 (/Users/clint/code/spaceport/.worktrees/765-briefing-c4i/mobile/rust)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 14.59s
xcframework successfully written out to: /Users/clint/code/spaceport/.worktrees/765-briefing-c4i/mobile/.build/package.bS7Tdt/SpaceportMobileCore.xcframework
⚙️  Generating plists...
⚙️  Generating project...
⚙️  Writing project...
Created project at /Users/clint/code/spaceport/.worktrees/765-briefing-c4i/mobile/apple/SpaceportMobile.xcodeproj
```

Exit 0 on the rebased base. Before #1589 merged, the same command failed at
`cargo build --locked` because `origin/main`'s `mobile/rust/Cargo.lock` was stale
after #1587 removed the `spaceport-i18n` edge from `spaceport-protocol`; that
lock fix landed separately and is in the rebased base. The harness below uses
this worktree's own built `SpaceportMobileCore.xcframework` and generated
binding.

### Repository project test attempt (blocked by Xcode 26.0.1)

```sh
xcodebuild -project mobile/apple/SpaceportMobile.xcodeproj -scheme SpaceportMobile \
  -configuration Debug -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" \
  'SWIFT_ACTIVE_COMPILATION_CONDITIONS=$(inherited) DEBUG SPACEPORT_ALERT_FIXTURE' \
  -only-testing:SpaceportMobileTests/BriefingReturnTests test
```

```text
/Users/clint/code/spaceport/.worktrees/765-briefing-c4i/mobile/apple/Sources/TerminalHeader.swift:7:45: error: cannot find 'toolbarVerticalEdge' in scope
** TEST FAILED **
```

Exit 65. This is the same pre-existing Xcode 26.0.1 mismatch recorded in
`docs/spaceport/evidence/briefing-b4.md`, `briefing-b5i.md`, `briefing-b6i.md`
and `briefing-c2i.md`; CI `xcode-27` builds the app target and runs the suite.

### Minimal harness for the touched files (iPhone simulator, Xcode 26.0.1)

A `/tmp/c4i/harness` XcodeGen project named `SpaceportMobile` compiled the
production files unchanged against this worktree's built
`SpaceportMobileCore.xcframework` and generated `spaceport_mobile.swift`:
`AgentMarks`, `BriefingDetailView`, `BriefingEntry`, `BriefingReturn`,
`BriefingReviewMark`, `BriefingRosterRows`,
`BriefingRosterScreen`, `BriefingRosterSelection`, `BriefingRosterView`,
`BriefingRoute`, `BriefingTerminalShortcut`, `BriefingVisit`, `CatalogReload`,
`HostProfiles`, `HomeAgent`, `SessionDestination`, `TerminalDraft`,
`DraftImage`, `DraftFile`, the generated `spaceport_mobile.swift`, and the
twelve real Briefing/destination test files (including the new
`BriefingReturnTests`). It keeps the same stand-ins for app types outside the
Briefing slice as B6I/C2I (`PaneActivity`, `GoToPane`,
`MobilePane.displayPaneTitle`, `TerminalPreferences`, `TerminalAppearance`,
`SyntheticDraftFixture`, `AgentCounts`, `AgentWidgetSnapshot`,
`SpaceportAppShortcuts`, `AgentQuery`, `HostCatalog.lastOpenedSession`).
`GoToPane` is the route's destination type, not an unrelated helper; CI
`xcode-27` runs the same tests against the real type. The harness does not
compile `HostList` or `SessionScreen` and it is not the repository project.

```sh
xcodebuild -project SpaceportMobile.xcodeproj -scheme SpaceportMobile -configuration Debug \
  -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" CODE_SIGNING_ALLOWED=NO test
```

```text
Test Suite 'BriefingDetailViewTests' passed at 2026-12-21 07:11:47.081.
	 Executed 14 tests, with 0 failures (0 unexpected) in 0.018 (0.076) seconds
Test Suite 'BriefingEntryTests' passed at 2026-12-21 07:11:47.191.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.080 (0.110) seconds
Test Suite 'BriefingReturnTests' passed at 2026-12-21 07:11:47.219.
	 Executed 7 tests, with 0 failures (0 unexpected) in 0.014 (0.016) seconds
Test Suite 'BriefingRosterRowsTests' passed at 2026-12-21 07:11:47.232.
	 Executed 8 tests, with 0 failures (0 unexpected) in 0.009 (0.013) seconds
Test Suite 'BriefingRosterScreenTests' passed at 2026-12-21 07:11:47.279.
	 Executed 19 tests, with 0 failures (0 unexpected) in 0.037 (0.046) seconds
Test Suite 'BriefingRosterSelectionTests' passed at 2026-12-21 07:11:47.288.
	 Executed 7 tests, with 0 failures (0 unexpected) in 0.006 (0.008) seconds
Test Suite 'BriefingRosterTests' passed at 2026-12-21 07:11:47.294.
	 Executed 3 tests, with 0 failures (0 unexpected) in 0.006 (0.006) seconds
Test Suite 'BriefingRosterViewTests' passed at 2026-12-21 07:11:47.309.
	 Executed 9 tests, with 0 failures (0 unexpected) in 0.006 (0.014) seconds
Test Suite 'BriefingRouteTests' passed at 2026-12-21 07:11:47.322.
	 Executed 11 tests, with 0 failures (0 unexpected) in 0.007 (0.013) seconds
Test Suite 'BriefingVisitTests' passed at 2026-12-21 07:11:47.345.
	 Executed 10 tests, with 0 failures (0 unexpected) in 0.010 (0.023) seconds
Test Suite 'SessionDestinationTests' passed at 2026-12-21 07:11:47.354.
	 Executed 4 tests, with 0 failures (0 unexpected) in 0.007 (0.009) seconds
Test Suite 'SyntheticBriefingRosterFixtureTests' passed at 2026-12-21 07:11:47.459.
	 Executed 2 tests, with 0 failures (0 unexpected) in 0.102 (0.104) seconds
Test Suite 'SpaceportMobileTests.xctest' passed at 2026-12-21 07:11:47.459.
	 Executed 102 tests, with 0 failures (0 unexpected) in 0.303 (0.454) seconds
Test Suite 'All tests' passed at 2026-12-21 07:11:47.459.
	 Executed 102 tests, with 0 failures (0 unexpected) in 0.303 (0.455) seconds
** TEST SUCCEEDED **
```

### Renders for the mockup (harness, Before and After)

Two throwaway harness copies rendered the production components through SwiftUI
`ImageRenderer` at 393 and 820 points: the After harness at the branch tip and
the Before harness with `BriefingRosterScreen.swift` and `BriefingRosterView.swift`
from `git show HEAD` (and without `BriefingReturn.swift`). Both are component
renders, not device screenshots.

```sh
xcodebuild -project SpaceportMobile.xcodeproj -scheme SpaceportMobile -configuration Debug \
  -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" CODE_SIGNING_ALLOWED=NO test \
  -only-testing:SpaceportMobileTests/HarnessRenders
```

```text
Test Case '-[SpaceportMobileTests.HarnessRenders testRenderStates]' passed (0.179 seconds).
	 Executed 1 test, with 0 failures (0 unexpected) in 0.179 (0.180) seconds
** TEST SUCCEEDED **
```

Before harness (all tests):

```text
Test Case '-[SpaceportMobileTests.HarnessRenders testRenderStates]' passed (0.119 seconds).
	 Executed 1 test, with 0 failures (0 unexpected) in 0.119 (0.120) seconds
** TEST SUCCEEDED **
```

PNG SHA-256 (written to `/tmp/c4i/renders`, not committed):

```text
fb22d29b86bd845ce331e118e9025ace8fa58d59ffe80edd16002eee420b9f1c  after-detail-phone.png
5a81afcd5e2d5b8416b1665d88b3f329da4c2e4c221b09a093cee9457a302b8b  after-roster-phone.png
f154c7ee25b937726f548cab1e45d609e1dc9541fc218bf002c75bf5161e1c82  after-split-ipad.png
443c0b3c7b21eea057fed2f1b973ac79116c079459bbaeb923a7daf65a23af5f  after-stale-roster-phone.png
c8b872c14bcb316e1499d54c281cb50753bc60cb505d3c3f04c0044cec9ab5de  after-stale-split-ipad.png
443c0b3c7b21eea057fed2f1b973ac79116c079459bbaeb923a7daf65a23af5f  before-roster-phone.png
c8b872c14bcb316e1499d54c281cb50753bc60cb505d3c3f04c0044cec9ab5de  before-split-ipad.png
```

The changed-generation After renders match the Before renders because a changed
generation restores nothing and falls back to the existing entry's seeded row.

### Swift parse and repository checks

```sh
SDK=$(xcrun --sdk iphonesimulator --show-sdk-path) &&
xcrun swiftc -parse -sdk "$SDK" -target arm64-apple-ios17.0-simulator \
  mobile/apple/Sources/BriefingReturn.swift \
  mobile/apple/Sources/BriefingRosterScreen.swift \
  mobile/apple/Sources/BriefingRosterView.swift \
  mobile/apple/Sources/SessionScreen.swift \
  mobile/apple/Sources/MobileConnection.swift \
  mobile/apple/Sources/BriefingDetailView.swift \
  mobile/apple/Sources/BriefingTerminalShortcut.swift \
  mobile/apple/Tests/BriefingReturnTests.swift \
  mobile/apple/Tests/BriefingRosterScreenTests.swift
```

Exit 0, no diagnostics.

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
Ran 12 tests in 0.015s

OK
python3 scripts/check-conventions.py
PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_check_i18n.py
...................
----------------------------------------------------------------------
Ran 19 tests in 0.003s

OK
python3 scripts/check-i18n.py
2558 messages in 116 files are valid and used.
cargo fmt --all -- --check
```

```sh
just check-spec
```

```text
scripts/check-spec.sh
......................................................
----------------------------------------------------------------------
Ran 54 tests in 1.490s

OK
{
  "scope": "Specification-package integrity only; no application conformance",
  "result": "passed",
  ...
  "local_file_links_checked": 660,
  "schema_validation": "not_run",
  ...
  "checked_at_utc": "2026-12-21T13:12:46.608281+00:00"
}
```

```sh
python3 -m unittest scripts/test_ios_fixture_images.py scripts/test_ios_failure_lines.py
```

```text
................................
----------------------------------------------------------------------
Ran 32 tests in 1.217s

OK
```

```sh
node --check /tmp/c4i/inline.js
```

`NODE_OK` (exit 0). The inline script also ran against a minimal Node DOM stub:
initial briefing render, open Terminal, and return via agent row each produced
the expected device, ledger and event-log HTML without exceptions.

Mockup publish and read-back:

```sh
artifact put spaceport-briefing-c4i --file /tmp/c4i/index.html \
  --content-type text/html --kind page --visibility everyone --comments on
```

`artifact get spaceport-briefing-c4i --json` before publish: `no artifact
"spaceport-briefing-c4i"`. After publish: `"slug": "spaceport-briefing-c4i"`,
`"title": "#765 · Briefing C4I — SwiftUI restore the visit after the Terminal"`,
`"kind": "page"`, `"visibility": "everyone"`, `"comments": "on"`, `"version":
1`, `"url": "https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4i/"`,
one `index.html` file, 559543 bytes.

```sh
curl -fsS -o /tmp/c4i/mockup-readback.html -w "%{http_code} %{size_download}\n" \
  https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4i/
```

```text
200 583060
```

(The read-back is larger because the host injects its page scripts; the title
and content were checked in the read-back.)

## Failure cases found

No product defect was found in this scope. The tests pin the failure cases the
acceptance names:

- Two same-named `Mira` rows round-trip to their own rows and panes by stable
  key (`fixture-pane-1` and `fixture-pane-2`); neither is chosen or opened in the
  other's place.
- Another connection generation, another host, a restarted daemon boot, a
  duplicated listing, a missing row, an unread projection or no projection keeps
  nothing; the existing entry's seed selects the tapped row by its stable key
  and a seed from the old boot selects no row in the rebooted reading.
- A changed connection generation or boot never inherits a sendable draft
  target: the record resolves to no draft, and the connection's own draft fails
  `TerminalDraft.canSend(to:)` against the new connection's target and against a
  pane id reused by another boot, while the text remains unsent in the draft.
- A retained offline report (same generation) still restores the row, position
  and detail, while the Terminal stays refused with `Terminal needs an active,
  verified connection.` and the draft cannot send with no live input target.
- The restored row is never a substitute for a replaced one: a gone selection
  restores only a still-listed anchor, and a gone anchor restores only the
  selection, its detail and its draft.
- A return is answered once and a later leave replaces the earlier visit; the
  path's `forget()` semantics are tested by `BriefingReturnTests`, while the
  `SessionScreen.openBriefingTerminal` call sites that clear the just-left
  record on a refused walk are parse-checked locally and compiled by CI
  (`SessionScreen` is excluded from the harness and no SessionScreen suite is
  in the CI hermetic list).
- Restoring focuses, resizes, attaches, sends, replays, previews and replaces
  nothing; Terminal still requires the person's own tap or `⌘↩` and still runs
  the existing verified pane walk for the exact TUI.

Environment limits, not product defects (recorded above with exact output):
the repository app target cannot build under Xcode 26.0.1 because
`TerminalHeader.swift` needs the iOS 27.1 SDK. `./mobile/build-apple` succeeds
on the rebased base (#1589).

## Review follow-up

Both reviewers returned **APPROVE** on `feat/765-briefing-c4i` (production
APPROVE with P2s; tests/evidence APPROVE with P2s; no P0/P1). This docs-only
round records their P2 notes in this evidence file; no Swift, test, CI or
mockup change was made, so the harness, renders and native checks above were
not rerun. `just check-spec` (local file links) passed on the edited file.

- **P2 (production) — `Restored.draft` has no production consumer yet.** The
  draft text never leaves `connection.draft`, and `TerminalDraft.canSend(to:)`
  on the live input target is what gates delivery. The restored draft pane key
  is parity with the shared return model until a follow-up consumes it; it is
  not read by any view path today.
- **P2 (production) — two clearing paths have no unit test.**
  `MobileConnection.leave()` clearing `briefingReturn` and
  `SessionScreen.openBriefingTerminal`'s forget-on-refusal are not exercised by
  a compiled test: the harness excludes `MobileConnection` and `SessionScreen`
  and no SessionScreen suite is in the CI hermetic list. CI `xcode-27` compiles
  both call sites; the underlying `BriefingReturnPath` semantics (`take()`,
  `forget()`, replace-on-leave) are tested in `BriefingReturnTests`.
- **P2 (production) — semantic narrowing against the Rust `VisitReturn`.** The
  shared model restores a draft naming a conversation other than the selected
  row; Swift `notingDraft(_:in:)` records a draft only when it is addressed to
  the visit's own pane in the same boot. That narrowing is documented under
  Limits and remains a parity item for a follow-up.
- **P2 (tests) — `scrollPosition(id:)` anchor is not live-exercised.** The
  anchor model is unit-tested and the `scrollPosition(id:)` modifier compiles
  in the harness, but restoring the roster's scroll position in a running app
  remains manual QA (see Not run and Limits).
- **P2 (tests) — host-agreement guard is stricter than "listed exactly once".**
  `BriefingReturn.restore` requires every observation in the projection to
  share the selection's host, not only that the row is listed exactly once.
  That is safe under the phone's one-host-per-connection projection and refuses
  a mixed-host view rather than resolving a row from it; noted here for the
  record.

## Not run

- The repository iOS unit suite on a simulator (blocked by the Xcode 26.0.1 /
  iOS 27.1 mismatch above); CI `ios-pr-tests.yml` on `xcode-27` compiles the
  real app target (including `HostList` and `SessionScreen`) and runs the suite,
  including the new `BriefingReturnTests` class and the two new
  `BriefingRosterScreenTests` cases. No new capture name was exported.
- `BriefingEntryWorkflowTests` and all UI tests (live simulator/device run); the
  return flow was exercised in the mockup and harness tests, not in a live app.
- Real device captures, VoiceOver announcements, Dynamic Type and hardware
  keyboard presses (manual QA). The embedded renders are SwiftUI `ImageRenderer`
  component renders, not device screenshots. In particular the
  `ScrollView.scrollPosition(id:)` scroll restoration is compiled in the harness
  and its anchor model is tested, but it was not exercised in a live app.
- A live SSH session through Briefing → Terminal → return on a real host, and
  the two-client / host-restart acceptance run (#770/#773/#774).
- Android (#766), desktop (#764), `just ci`, release builds and other CI-only
  jobs.
- The eight rollout cases in `docs/briefing-rollout.md` and the matched journey
  baseline (#827).
- Mockup review by another person/agent: not obtained in this worktree; the
  mockup is published for review and approval is optional.

## Limits

- Local Xcode is 26.0.1; the app target requires Xcode 27.1. The harness proves
  the touched Briefing model and screen compile and the Briefing tests pass
  against the generated binding, but it uses stand-ins for app types outside the
  Briefing slice and does not compile `HostList` or `SessionScreen`. Those two
  files are parse-checked locally and compiled by CI `xcode-27`.
- The mockup's embedded renders are SwiftUI `ImageRenderer` renders of the
  production components with the `ScrollView` wrapper omitted because
  `ImageRenderer` does not rasterize it; they are not screenshots from devices.
  Native device evidence remains manual QA; the CI `xcode-27` job runs the real
  suite.
- The phone projection publishes no provider conversation identity, so the
  return record names a row by its saved connection, daemon boot and pane key
  rather than by conversation identity. The draft target is named only when the
  connection's draft is addressed to the visit's own pane in the same boot; a
  draft for another pane stays with the connection's draft unchanged.
- The roster's reading position is the top row's stable key from
  `ScrollView.scrollPosition(id:)`; a whole-row pixel offset is not tracked on
  the phone. The anchor returns only when its row is still listed once in the
  same generation and boot, and is dropped with the row.
- `MobileConnection` keeps the pending record in memory only; a restart loses
  it, and a parked, reconnected or recreated connection has a new generation or
  none of the record, so a stale visit never restores.

## Links

- Issue #765: <https://github.com/2389-research/spaceport/issues/765>
- Mockup: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4i/>
- Shared return model (`spaceport-client`):
  `crates/spaceport-client/src/briefing_return.rs`; desktop return path:
  `origin/briefing/764-return` (`crates/spaceport-gpui/src/briefing/return_path.rs`)
- Prior slice C2I: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2i/> ·
  [`briefing-c2i.md`](briefing-c2i.md)
- Prior slice B6I: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6i/> ·
  [`briefing-b6i.md`](briefing-b6i.md)
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>

## Clearing the return record tests (#1738)

Issue [#1738](https://github.com/2389-research/spaceport/issues/1738) closes the
tests/evidence P2 named under [Review follow-up](#review-follow-up): the two
clearing paths (`MobileConnection.leave` and
`SessionScreen.openBriefingTerminal`'s forget-on-refusal) now have app-target
tests. `BriefingReturnTests` and the rest of the C4I suite above are unchanged.

`mobile/apple/Tests/BriefingReturnClearingTests.swift` (new class, 2 cases; added
to the hermetic list in `.github/workflows/ios-pr-tests.yml`):

- `testLeavingTheSessionClearsTheVisitWaitingForItsReturn`: a real
  `MobileConnection` holds a visit left for the Terminal — the chosen second
  `Mira` row, the first row as the reading position, the compact detail, and the
  connection's own unsent text named through `notingDraft`. The record resolves
  its row before the leave; `leave()` then leaves `briefingReturn.pending` nil
  and `take()` nil, so the next Briefing visit restores no row or draft. The
  connection's generation also changed, which keeps nothing on its own, and the
  draft went with the record.
- `testARefusedTerminalForgetsTheVisitWaitingForItsReturn`: the same pending
  record on a real connection, and the route `BriefingRouteOutcome` verifies for
  that row in a synthetic projection. The connection holds no projection and
  cannot accept the walk, so `SessionScreen.openBriefingTerminal` refuses it:
  `pending` is nil and `take()` nil, no projection or connection was taken, and
  the connection's draft is untouched — the refusal ends only the return record.

Reaching the wiring: the test constructs the real `MobileConnection` and the real
`SessionScreen` (its own callbacks stubbed; the screen is never rendered) and
calls `openBriefingTerminal` on it. `openBriefingTerminal` is now `internal`
rather than `private` — the smallest change that lets the app test target call
it, with its checks, `select` walk, `forget()` calls and `landing` unchanged.

Missing native coverage, recorded here: the refusal case is reached through the
first guard, where the connection holds no projection (`MobileConnection.view`
is set only by a completed attach, so no hermetic unit test can produce a
`.ready` connection). The second clearing branch — `select` issuing no jump, so
`sidebarRequest == nil` after the walk — and the `landing = .terminal` success
path both need that `.ready` connection and remain compiled by CI `xcode-27`
(`ios-pr-tests.yml`) plus manual QA, not exercised by a unit test. The leave
through the screen (`SessionScreen.briefingLeave`) is likewise only reached with
a rendered screen; the test stages the record through the real
`BriefingReturnPath.leave` with the connection's own draft instead.

Run locally on this checkout (macOS, no simulator device and no built Rust
xcframework, so the app target cannot be built or run here):

```sh
SDK=$(xcrun --sdk iphoneos --show-sdk-path) &&
xcrun swiftc -parse -sdk "$SDK" -target arm64-apple-ios17.0 \
  mobile/apple/Sources/SessionScreen.swift \
  mobile/apple/Sources/MobileConnection.swift \
  mobile/apple/Sources/BriefingReturn.swift \
  mobile/apple/Tests/BriefingReturnClearingTests.swift
```

Exit 0, no diagnostics. `just check-file-size`, `just check-sorted`,
`just check-conventions` and `just check-spec` passed; the real run is the
`iOS PR tests` workflow, which now lists
`-only-testing:SpaceportMobileTests/BriefingReturnClearingTests`.
