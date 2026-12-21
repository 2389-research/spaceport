# Briefing B5K: Android Briefing roster and observation age (#754)

Base `d12c887c4ea8d3af1136840db0c3d75a8f4571d9` (`origin/main`), branch
`feat/754-briefing-b5k`, worktree
`/Users/clint/code/spaceport/.worktrees/754-briefing-b5k`. This change wires the
existing `BriefingRosterView` and the existing
`BriefingRoster`/`BriefingRosterItems`/`ViewRoster`/`BriefingVisit`/`BriefingRoute`
components into the Android app's production flow, records the entry-gate
decision for the roster slice, and adds deterministic JVM unit tests for the new
screen state. The agent detail is #760 and is not wired here.

## Mockup

Published page (interactive, self-contained, synthetic data only):

<https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5k/>

The page shows before/after side by side: Home's agent row tap on `main` opens
the terminal directly; with this change, and with **Settings → Agents → Open
agents in Briefing** saved, the same tap opens that session's Briefing roster.
Both phone and tablet widths are drawn with the Android palette, spacing and
48 dp touch targets. A fixture selector switches the roster through:

- **Fresh roster · duplicate names**: three rows in the daemon's order, two of
  them named alike (`Mira · blocked`, `Mira · working`, `Ellis · working`) with
  distinct ages (`Seen just now`, `Seen 1 minute ago`, `Seen 2 hours ago`).
  Tapping a row selects that row's stable key; the Terminal button then names
  and opens its exact pane.
- **No agent sessions listed yet**, and **Connection without a reading**
  (`Waiting for the first reading`).
- **Connection ended · kept report**: rows state `Last report 14 minutes ago`
  and the list is marked retained; Terminal is withheld with
  `Terminal needs an active, verified connection.`
- **Two listings of one session**: no row for the duplicated key and the note
  `2 readings could not be shown`.

The page also shows the Settings footer text before/after, the one-stop row
wording (`Mira, blocked, Seen 1 minute ago` / `…, Selected`), the
agent-specific Terminal `contentDescription`
(`Open the existing terminal for Mira`), and what is not in this change
(detail #760, return record #766, no device captures).

Read back after publishing:

```text
$ curl -fsS -o /tmp/b5k-readback.html -w "%{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5k/
200 53650

$ artifact get spaceport-briefing-b5k
{
  "slug": "spaceport-briefing-b5k",
  "title": "#754 \u00b7 Briefing B5K \u2014 Android Briefing roster and observation age",
  "owner": "clint@2389.ai",
  "visibility": "everyone",
  "kind": "page",
  "url": "https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5k/",
  "version": 1,
  "published": false
}
```

The served page is the uploaded HTML plus the artifact host's own page header;
the inline script passed `node --check` before upload (see checks below). The
host reported an existing sibling page `spaceport-briefing-b5i` (Apple #753).

## What changed

New files:

- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingRosterScreen.kt`:
  pure screen state for one roster visit: `BriefingOpened` (the Home row's boot
  and pane as the projection published them), `BriefingTerminalChoice` (ready
  walk row + route, withheld reason, nothing chosen, already visiting),
  `BriefingRosterScreen` (`prepare`, `selection`, `tap`, `openTerminal`), and
  three pure helpers: `briefingRowKey` (the projection's own reading for an
  opened boot and pane), `briefingAgentName` (the projection's own agent name
  for a row's pane, blank → `UNNAMED_AGENT`), and `briefingTerminalRow` (the
  existing walk's `AgentRow` for a verified destination). No Android types and
  no clock: `now`, `view` and `generation` are handed in.
- `mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingRosterScreenTest.kt`:
  17 JVM unit tests with synthetic fixtures (listed below).

Wired files:

- `mobile/android/app/src/main/java/ai/spaceport/mobile/MainActivity.kt`:
  - `visit(row)` now asks `VisitEntry.opensTerminalFromHomeRow()`; an `EXISTING`
    choice keeps `open(row.host, row)`, a `BRIEFING` choice calls
    `openBriefing(row)`.
  - `openBriefing(row)` opens the host's session through the existing `open`
    path with `BriefingOpened(row.boot, row.id)`; `openNow` stores
    `BriefingRosterScreen` in `RetainedPhone.briefing` (so rotation keeps the
    visit), sets `phone.pending = null`, and sends no focus request.
  - `render()` draws `drawBriefing(c, view)` instead of the terminal while a
    Briefing visit is open. `drawBriefing` prepares the roster from
    `SessionController.view` at `System.currentTimeMillis()` and
    `SessionController.connectionGeneration`, draws it with
    `BriefingRosterView(this, ::briefingName, ::onBriefingRow)` inside a
    `ScrollView`, and updates the bar's Terminal button (`isEnabled` only with a
    selected row; agent-specific `contentDescription`).
  - `onBriefingRow(key)` binds the tapped row through
    `BriefingRosterScreen.tap` (stable key + drawing generation) and redraws.
  - `openBriefingTerminal()` asks `BriefingRosterScreen.openTerminal`; a
    `Ready` result calls the existing `open(host, terminal.row)` walk (the
    ordinary interactive TUI; no preview, replacement, generated input or
    replay), a `Withheld` result shows `terminalWithheld(reason)`.
  - `clear()` drops the Briefing view references, `leaveHome()` ends the visit,
    and `launchShortcut` treats `"briefing"` as a session page an explicit
    Terminal shortcut may leave (explicit terminal destinations still bypass the
    entry choice).
- `mobile/android/app/src/main/java/ai/spaceport/mobile/SessionController.kt`:
  exposes `connectionGeneration` (reads the existing private `generation`).
- `mobile/android/app/src/main/java/ai/spaceport/mobile/RetainedPhone.kt`:
  `briefing: BriefingRosterScreen?` survives activity recreation.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/VisitEntry.kt` and
  `mobile/android/app/src/test/java/ai/spaceport/mobile/VisitEntryTest.kt`:
  entry gate updated (see the decision below).
- `mobile/android/app/src/main/java/ai/spaceport/mobile/SettingsScreen.kt`:
  the Agents switch footer now states what the switch does in this build
  (roster, then its Terminal control opens the existing terminal) instead of
  saying Briefing has not shipped.
- `mobile/README.md`: the Android paragraph of the entry-choice section updated
  to match the shipped roster; the iOS paragraph is untouched.

Not touched: `mobile/apple/` (g753), `mobile/rust/`, any crate under `crates/`,
the shared fixture `mobile/rust/tests/fixtures/briefing-roster.json`, the board
and claim records.

Diff stat (before commit):

```text
 mobile/README.md                                   |   3 +-
 .../ai/spaceport/mobile/BriefingRosterScreen.kt    | 189 ++++++++
 .../main/java/ai/spaceport/mobile/MainActivity.kt  | 143 +++++-
 .../main/java/ai/spaceport/mobile/RetainedPhone.kt |   2 +
 .../java/ai/spaceport/mobile/SessionController.kt  |   7 +
 .../main/java/ai/spaceport/mobile/SettingsScreen.kt|   5 +-
 .../main/java/ai/spaceport/mobile/VisitEntry.kt    |  22 +-
 .../spaceport/mobile/BriefingRosterScreenTest.kt   | 480 +++++++++++++++++++++
 .../java/ai/spaceport/mobile/VisitEntryTest.kt     |  34 +-
 9 files changed, 846 insertions(+), 39 deletions(-)
```

## Decision: the D4K/VisitEntry gate for the roster slice

The previous gate said no Android screen presented an agent's Briefing
(`AGENT_DETAIL_AVAILABLE = false`), so Home opened the terminal for either
saved choice (#826, D5K). With #754 a Briefing screen is reachable from Home's
agent row, so that statement is no longer true:

- `AGENT_DETAIL_AVAILABLE` is renamed to `AGENT_BRIEFING_AVAILABLE` and is
  `true`. The concept is "this build presents an agent's Briefing", not "the
  detail exists": the roster (#754) is drawn, the detail is #760 and wires its
  own surface.
- `VisitEntry.opensTerminal(briefingAvailable, explicitTerminal)` keeps its
  rule and its assertions: an explicit terminal request always opens the
  terminal, a build without a Briefing always opens the terminal, and only a
  saved `BRIEFING` choice on a build with a Briefing leaves it.
- Consequences in this build: `EXISTING` still opens the agent's own terminal
  from Home; `BRIEFING` opens the Briefing roster (not the terminal) with the
  tapped row preselected by the projection's own stable key; the roster's
  separate Terminal control opens the agent's exact existing TUI. Explicit
  Terminal destinations (Resume terminal, shortcut, widget, saved session row,
  Workspaces) never read the choice and open the terminal as before.
- `VisitEntryTest.kt` updates the two tests that asserted the old truth
  (`thisBuildOpensItsBriefingRosterForABriefingChoice`,
  `theHomeRowRuleIsThisBuildsGateAndTheSavedChoice`) and keeps every existing
  assertion, adding the "build without a Briefing keeps the terminal for either
  choice" leg. No assertion was deleted.

Terminal remains the exact existing interactive TUI: `TerminalScreen` and the
`open(host, agent)` → `confirmArrival` → `goTo` walk are unchanged. This change
adds no preview, replacement session, generated shell input or automatic
replay. Reading the roster and selecting a row focus nothing, resize nothing,
attach nothing and send nothing.

## Deterministic regression tests added

`mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingRosterScreenTest.kt`
(each test builds a synthetic `MobileView`; no daemon, host, clock or Android
device is read):

- `aVisitOpenedFromAHomeRowMarksThatSessionsOwnRowByItsStableKey` — the opened
  Home row's boot and pane resolve to the projection's own reading and key;
  only that row is chosen; Terminal returns the exact pane, tab, workspace and
  boot through the existing walk's `AgentRow`.
- `twoRowsTheCallerNamedAlikeStayTwoSessionsEachSelectedByItsOwnKey` — two
  rows with the same published name stay two sessions; tapping each selects
  its own key and opens its own pane.
- `aSelectedRowStaysMarkedByItsKeyWhenTheReadingReordersItsSessions` — a key
  holds the choice across a reordered reading; the old place is not marked and
  the old place's pane is not opened.
- `aReadingWithNoAgentSessionsDrawsItsNoteAndOpensNoTerminal` — an empty
  reading draws `No agent sessions listed yet` and no terminal.
- `aConnectionWithoutAReadingDrawsTheWaitingNoteAndOpensNoTerminal` — no
  snapshot draws `Waiting for the first reading` and no terminal.
- `aSessionTheProjectionNamesTwiceGetsNoRowAndNoSelection` — a duplicated key
  gets no row, counts two unshown readings, marks nothing and opens no
  terminal.
- `anOfflineReportIsStatedAsTheLastOneKeptAndWithholdsTheTerminal` — a kept
  report says `Last report 14 minutes ago` (not `Seen`), stays selectable, and
  Terminal is withheld `OFFLINE`.
- `aStaleReportAndAKeptOneStayApartInTheirWordsAndTheirTerminal` — a fresh
  report aged two hours says `Seen 2 hours ago` and still routes; the kept
  report of an ended connection is distinct and withholds Terminal.
- `anUnreadableClockStatesNoAgeRatherThanAFreshOne` — a clock earlier than the
  report states `Observation time unavailable`, never a fresh age.
- `aDaemonBootChangeMarksNoRowAndThePersonChoosesAgain` — after a daemon boot
  change the opened row marks nothing and no reused pane becomes a substitute;
  tapping the new generation's row opens that key.
- `aTapFromAnotherGenerationBindsNothingAndTheNewGenerationSelectsAgain` — a
  tap bound to an old drawing is refused `OTHER_GENERATION`; a fresh drawing
  selects the same key in the new generation.
- `aSelectedRowFromAnotherGenerationWithholdsTheTerminalWithItsReason` — a
  reconnect between selection and Terminal withholds `OTHER_GENERATION`.
- `anUnplacedPaneKeepsItsRowAndWithholdsTheTerminalWithItsReason` — a row with
  no placing tab/workspace stays readable and Terminal is withheld `UNPLACED`.
- `aSecondTerminalRequestWhileAVisitIsInHandChangesNothing` — a second request
  returns `AlreadyVisiting`.
- `aTapBeforeTheRosterWasPreparedNamesNoSession` — a tap with no prepared
  drawing is refused `ABSENT`.
- `theProjectionsOwnNameNamesEachRowAndAFlatNameBecomesUnnamedAgent` — names
  come from the projection's pane only; a blank name draws `Unnamed agent`; no
  row word contains any key part.
- `aDestinationTheProjectionDoesNotPlaceBuildsNoWalkRow` — the walk row is
  built only while the projection still places the destination.

`VisitEntryTest.kt` is updated for the gate (above). The shared Android
component tests (`BriefingRosterTest`, `BriefingRosterListTest`,
`BriefingRosterItemsTest`, `BriefingRosterRowsTest`, `BriefingRouteTest`,
`BriefingVisitTest`, `BriefingDetailTest`, `ViewRosterTest`) and the
instrumented `BriefingRosterRowsTest` are unchanged and still apply.

## Reproducible checks run

Run from `/Users/clint/code/spaceport/.worktrees/754-briefing-b5k` on macOS,
base `d12c887c4e`.

```text
$ just check-file-size && just check-sorted && just check-conventions && just format-check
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
Ran 12 tests in 0.029s

OK
python3 scripts/check-conventions.py
cargo fmt --all -- --check
exit=0
```

```text
$ git diff --check
exit=0

$ git rev-parse HEAD
d12c887c4ea8d3af1136840db0c3d75a8f4571d9

$ git rev-parse --abbrev-ref HEAD
feat/754-briefing-b5k

$ echo "ANDROID_HOME=${ANDROID_HOME:-<unset>} ANDROID_SDK_ROOT=${ANDROID_SDK_ROOT:-<unset>}"
ANDROID_HOME=<unset> ANDROID_SDK_ROOT=<unset>

$ java -version
The operation couldn’t be completed. Unable to locate a Java Runtime.
Please visit http://www.java.com for information on installing Java.

$ ls /Users/clint/Library/Android
ls: /Users/clint/Library/Android: No such file or directory
```

Static checks over the new Kotlin and the mockup script (what was possible
without a Kotlin compiler):

- Delimiter balance (`{}`, `()`, `[]`) over the changed and new Kotlin files,
  compared against `HEAD`: balanced, same offset as `HEAD` for
  `MainActivity.kt`.
- `node --check` on the mockup's inline `<script>`: syntax OK.
- Whole-file review of the new Kotlin against the existing component APIs and
  the fixed test/Android-test call sites; all call sites of
  `VisitEntry.opensTerminal`/`opensTerminalFromHomeRow` were updated.

The Kotlin sources were **not compiled**: this machine has no Android SDK and no
Java runtime, so Gradle, the Kotlin compiler and the JVM unit tests could not
run. See "Not run".

## Failure cases found

No product defect in the existing Briefing components was found for this
scope. The tests pin the failure cases the wiring must refuse rather than
substitute:

- A key the projection lists twice gets no row and no selection; two listings
  are counted (`2 readings could not be shown`).
- A reading naming no connection, boot or pane gets no row and no row is
  guessed.
- A tap bound to a previous drawing/generation is refused
  (`OTHER_GENERATION`); a selection recorded in another generation draws no
  chosen row and withholds Terminal with that reason.
- A daemon boot change refuses the opened Home row (`briefingRowKey` finds no
  reading for that boot) and never marks a reused pane id.
- An opened Home row is applied once against the projection that opened it;
  when the projection names its key twice or not at all, nothing is marked and
  no nearby row is offered.
- An unplaced pane keeps its row readable and withholds Terminal
  (`UNPLACED`); a kept/offline report keeps its row readable and withholds
  Terminal (`OFFLINE`).
- A second Terminal request while a visit is in hand changes nothing
  (`AlreadyVisiting`).

Environment limits, not product defects:

- **No Android SDK and no Java runtime on this machine.** `ANDROID_HOME` and
  `ANDROID_SDK_ROOT` are unset, `~/Library/Android` does not exist, and
  `/usr/bin/java` reports "Unable to locate a Java Runtime." (a Homebrew `adb`
  binary exists but the SDK/NDK are absent). Gradle could not run, so the new
  JVM unit tests and the existing Android tests were not compiled or executed.
- There is no CI job for Android JVM unit tests; they are compiled and run on a
  developer machine with JDK 17 and the Android SDK (`./mobile/build-android`,
  `./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest`).
- The live connected/terminal path (`open(host, row)` → `goTo` → terminal)
  was verified by source review and the unchanged existing tests, not on a
  device.

## Not run

- Gradle/Kotlin build and JVM unit tests:
  `./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest`
  (blocked by no Java runtime and no Android SDK above).
- Android instrumented tests, including the existing
  `BriefingRosterRowsTest` and `PagesTest`, and any new Activity-level check of
  the Briefing entry flow on a device or emulator.
- Native before/after device captures: no Android build could be installed, so
  the mockup's frames are component drawings, not screenshots. The existing
  optional `fixture-briefing-roster-rows.png` capture from
  `BriefingRosterRowsTest` was not re-run.
- TalkBack announcements, large text size, keyboard navigation on device, and
  tablet/fold layouts.
- iOS (`g753`), desktop, Windows and full `just ci` (deferred to their owners
  and CI).
- The shared fixture runner is untouched:
  `python3 scripts/test_briefing_fixtures.py` was not re-run because
  `docs/briefing-fixtures/` and `mobile/rust/tests/fixtures/briefing-roster.json`
  did not change.

## Links

- Issue #754: <https://github.com/2389-research/spaceport/issues/754>
- Mockup: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5k/>
- Sibling Apple roster mockup reported by the host:
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5i/>
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>
- Native roster/detail comparison v3:
  <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-native-comparison/>
- Prior evidence (`briefing-b4.md`), entry preference (#826) mockup:
  <https://artifacts.folk-fujita.ts.net/p/spaceport-826-briefing-entry-pref/>

## Review follow-up

Both reviewers approved with P2 notes only. This round is documentation only: no
`.kt` file changed.

- **File-size scanner and `MainActivity.kt`.** `scripts/check-file-size.sh`
  counts only `*.rs`, `*.py`, `*.sh` and `*.swift`, so it does not scan Kotlin.
  `MainActivity.kt` was already 1035 lines at base `d12c887c4e` and is 1154
  lines after this slice. Splitting `MainActivity` by responsibility is a
  forward item and is not done here.
- **P2 forward notes** (none blocks merge):
  - (a) Refused taps and `AlreadyVisiting` in `onBriefingRow` are silent (no
    toast or redraw); Terminal requests do toast `terminalWithheld(reason)`.
  - (b) Roster ages refresh only when a projection update fires `changed` and
    `drawBriefing` asks the clock; there is no separate age ticker.
  - (c) The `position` / `BriefingReturn` plumbing is unreachable until the
    return-to-roster slice (#760); the only `back()` path today is the
    null-row fallback in `BriefingRosterScreen.openTerminal`.
  - (d) Pre-existing `BriefingRosterView.kt` sets `row.isSelected` and also
    appends `, Selected` to the row label, which may double the announcement;
    left unchanged to keep the reviewed Kotlin untouched.
- **Compilation limit.** The Kotlin remains uncompiled and unrun here (no Java
  runtime, no Android SDK); the reviewer-verified test expectations against
  the existing component APIs stand.
