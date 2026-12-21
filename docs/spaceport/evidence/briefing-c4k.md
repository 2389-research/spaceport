# Briefing C4K: Android restore the list and detail after Terminal (#766)

Issue [#766](https://github.com/2389-research/spaceport/issues/766), card `g766`
("Briefing C4K — Android Views · Restore the original list and detail after Terminal"), part of
[#713](https://github.com/2389-research/spaceport/issues/713). Base `5f36246027`
(`origin/main` when the branch was cut and fetched; `git fetch origin` reported no move); branch
`feat/766-briefing-c4k`; worktree
`/Users/clint/code/spaceport/.worktrees/766-briefing-c4k`. Android/Kotlin only:
`mobile/apple/` and `mobile/rust/` are not touched.

This change makes the Briefing visit survive a trip to the existing interactive terminal. The row
the person chose, the open detail, the reading place and the existing unsent draft for that row come
back when they return. Two sessions named alike stay two sessions by their stable key. A changed
connection generation or daemon boot never inherits a sendable draft. Terminal still opens the exact
existing interactive TUI through `open(host, row)`: no preview, replacement session, generated shell
input or automatic replay is added.

## Mockup

Published interactive page (self-contained, synthetic data only):

<https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4k/>

Slug `spaceport-briefing-c4k`, version 1, `kind: page`, `visibility: everyone`, `comments: on`.
The page shows before (main / C2K: Back from Terminal goes Home and parks; the existing Briefing
entry reopens fresh, losing the detail and place and leaving the parked draft unsendable) and after
(this change) at phone and tablet widths, drawn with the Android palette, spacing and 48 dp touch
targets. It is interactive and switches through:

- **Same generation · draft restored**: Terminal opens the second Mira's detail target; Back returns
  to Briefing in place, restoring the second Mira's row, open detail, 240 px place and the unsent
  draft for `pane-2` as sendable.
- **Changed generation · reconnect**: the connection restarted on generation 4 (same boot and pane);
  Back restores the row, detail and place by stable key and withholds the draft (`Send` disabled;
  `Use selected` required).
- **Home leave · parked, reopened by the Briefing entry**: the same restore-by-key result through the
  existing Home row entry, with the draft withheld on the new generation and input epoch.
- **Changed daemon boot · nothing restored**: the old key names no row in `boot-b`; nothing
  restores and the same-named neighbour is never selected.
- **Chosen row gone** and **key listed twice**: nothing restores, no substitute row appears, and the
  roster states its own note.
- **Connection ended · kept report**: the retained report restores the row, detail and place;
  Terminal stays withheld with `Terminal needs an active, verified connection.` and the draft is
  withheld with the connection.
- **Play the round trip** steps through 1 · Briefing before Terminal, 2 · Terminal (existing TUI, no
  preview/replacement/generated input/replay), and 3 · Return to Briefing; the Terminal frame's Back
  control returns to Briefing. A synthetic DOM smoke check runs in headless Chrome (see checks).

Read back after publishing:

```text
$ curl -fsS -o /tmp/c4k-readback.html -w "%{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4k/
200 55189

$ grep -c "Briefing C4K" /tmp/c4k-readback.html
6

$ grep -c "Draft withheld" /tmp/c4k-readback.html
4

$ artifact get spaceport-briefing-c4k | python3 -c "import json,sys; d=json.load(sys.stdin); print(json.dumps({k:d.get(k) for k in ['slug','title','owner','visibility','kind','url','version','published']}, indent=2))"
{
  "slug": "spaceport-briefing-c4k",
  "title": "#766 \u00b7 Briefing C4K \u2014 Android Views \u00b7 Restore the original list and detail after Terminal",
  "owner": "clint@2389.ai",
  "visibility": "everyone",
  "kind": "page",
  "url": "https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4k/",
  "version": 1,
  "published": false
}
```

As on the sibling pages, `published: false` is the open-internet flag on this host, not an upload
or draft flag: the `curl` readback returned 200 from the tailnet, so the page is live at the URL
above. The inline script passed `node --check` before upload and the page's own self-check passed in
headless Chrome (see checks below). The mockup's frames are Android component drawings, not native
device captures.

## What changed

Modified files:

- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingVisit.kt`:
  - `BriefingReturn` now carries the row it left (`selection`), whether the detail was open
    (`detail`) and the unsent draft's destination at the leave (`draft`), beside the existing
    `route` and verbatim `position`; its `toString` redacts the selection and draft target.
  - `openTerminal` and `openTerminalFor` accept trailing `detail` and `draft` parameters (defaults
    keep every existing call site compiling) and keep them in the in-hand visit only when the route
    is `Ready`; a refused route still holds nothing.
  - `awaitingReturn()` answers whether a terminal visit is in hand, and `forget()` clears the chosen
    row and any visit in hand so a return that restores nothing leaves no stale selection.
  - `back(view, generation)` returns the same `BriefingReturn` with the recorded selection, detail
    and draft destination; the existing route validation, position verbatim rule and redaction are
    unchanged.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingRosterScreen.kt`:
  - `openTerminal` records `detail = detail != null` and the caller's `draft` destination;
    `openTerminalFor` records `detail = detail?.key == key` and the same `draft`; both pass it
    through `BriefingVisit`.
  - `reopen(opened)` stores the Home row a fresh Briefing entry tapped and resets the seed so it is
    applied only when a return restores nothing.
  - `awaitingReturn()` exposes whether the visit is in hand.
  - `resume(view, generation, draft)` ends the visit (`visit.back`), rebinds the recorded key to the
    generation now running through the existing selection rule (`visit.select`), and answers a
    `BriefingResumed` with the restored row, reopened detail (only when it was open), verbatim
    place and the draft destination allowed by `briefingRestoredDraft`. A key the reading no longer
    names (another host, another boot, absent or listed twice, no reading) clears the detail, calls
    `visit.forget()` and returns nothing restored; the visit is spent once.
  - New `BriefingReturning(host, screen)` (memory-only holder), `BriefingOpenResult` and
    `briefingOpenResult(leaving, briefing, pending, host)` (the precise keep/adopt/drop decision for
    the return record), `BriefingResumed` and `briefingRestoredDraft(back, draft, live)` with the
    live send-gate cross-links.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingShortcut.kt`: both shortcut helpers
  accept a trailing `draft: InputTarget? = null` and pass it to the same Terminal request the
  controls use.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/RetainedPhone.kt`: keeps the memory-only
  return record across activity recreation: `briefingReturn` (the left screen and host),
  `briefingReturnPending` and `briefingReturnScroll`.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/MainActivity.kt`:
  - `openNow` asks `briefingOpenResult(phone.briefing, briefing, phone.briefingReturn, host)` for
    the screen and return record: the visit's own Terminal continuation keeps its screen, a same-host
    Briefing entry adopts it (`reopen`) and consumes the record, and every other open drops a stale
    record; `openNow` then sets the pending flag for `drawBriefing`.
  - `drawBriefing` applies the pending return through `screen.resume(view, generation, c.draft)`
    before drawing, and `applyBriefingScroll` restores the caller's place once after the roster or
    detail is drawn (clamped by the ScrollView; never recomputed from row order).
  - The system Back callback returns from a terminal opened from Briefing to the retained Briefing
    screen in place (`returnToBriefing`), without parking the session or changing the connection
    generation. Every other Back path (including a terminal opened from Home) still goes Home.
  - `openBriefingTerminal` and `dispatchKeyEvent` pass the retained session's unsent draft
    destination (`c.draft.destination?.takeIf { !c.draft.isEmpty }`) with the Terminal request.
- `mobile/README.md`: the Android Briefing paragraph gains one sentence for the return, its draft
  rule and the changed-generation and changed-boot refusals.

New files:

- `mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingReturnTest.kt`: 15 JVM unit tests
  with synthetic projections, `InputTarget` and `SessionDraft` fixtures; no daemon, host, clock,
  Android context or device is read.
- `docs/spaceport/evidence/briefing-c4k.md`: this evidence file.

Not touched: `mobile/apple/` (#765), `mobile/rust/`, `crates/`, the shared fixture
`mobile/rust/tests/fixtures/briefing-roster.json`, the androidTest `BriefingRosterRowsTest.kt`, the
board and claim records, and any other slice's files.

## How the return and its draft work

- **Return entries.** Android **Back** from a terminal opened from Briefing returns to the retained
  Briefing screen in place: the session stays connected and the connection generation is unchanged,
  so the chosen row, its open detail, the place it was reading and the unsent draft for that row come
  back. **Home → the existing Briefing entry** (a Home agent row with *Open agents in Briefing*)
  leaves the terminal with Home, which parks the session; the existing entry reuses the retained
  screen. The parked resume is a new generation and input epoch, so the row is rebound by its stable
  key when the reading still names the same host, boot and pane, the detail and place restore with
  it, and no sendable draft is inherited. Another session, a changed daemon boot, a key listed twice
  or absent, and a projection with no reading restore nothing and never select a same-named
  neighbour. A later Briefing leave replaces the one pending record, and a return is answered at most
  once. Any open that is not the visit's own Terminal continuation or a same-host Briefing entry
  drops a stale record, so a plain terminal open after an explicit Home leave leaves Back going
  Home; the backgrounded RESUME shortcut keeps the record because it does not open at all.
- **Selection by stable key.** `BriefingRosterScreen.resume` rebinds the recorded key through the
  existing `BriefingVisit.select` rule, so the selection is the saved connection, daemon boot and
  pane the projection published, never a display name, status, row index or focused pane. Two
  `Mira` rows stay two sessions in both directions; the roster's `prepare` marks the restored key
  wherever the next reading lists it and never a same-named neighbour.
- **Detail and place.** The open detail returns only when the person left from it and its row
  restores; when the row does not restore the detail closes and the place is unset rather than
  moved to whatever row is now at that offset. A reordered or retitled reading restores the row by
  key and the place verbatim. `applyBriefingScroll` posts the offset once after the restored roster
  or detail is drawn.
- **Draft target, never draft text.** The return record holds only the unsent draft's `InputTarget`
  destination at the leave, never its note, file or screenshot; the text stays in the session's
  existing `SessionDraft`. `briefingRestoredDraft` answers that destination only when the route is
  `Ready` in the same generation, the recorded target names the restored row's exact boot and pane
  (not a popup), the same `SessionDraft` is still non-empty for that destination, the live
  `MobileView.inputTarget` is exactly that connection/boot/pane/popup/input epoch, and
  `SessionDraft.canSend` agrees. A changed generation, boot, input epoch, another pane, a retargeted
  or cleared draft and an empty draft each answer null: no sendable draft is inherited on a changed
  generation, and the existing `SessionDraft` + `CanSend` gate continues to refuse sending until the
  person explicitly uses *Use selected*. Nothing retargets, clears, sends or replays in the return.
- **Offline reports.** An ended connection in the same generation still restores the row, its detail
  and the place (the retained reading names the same key), while Terminal stays withheld with the
  existing words and the draft is withheld with the connection.
- **Memory only.** `RetainedPhone` holds the left screen, the pending flag and the one place to
  restore across rotation; nothing is persisted, so a process death loses the return. The record
  stores no terminal cells.
- **Exact existing terminal.** Terminal still asks `BriefingVisit.openTerminal`/`openTerminalFor` →
  `BriefingRoute.validate` and hands a ready answer to the existing `open(host, row)` walk, which
  shows the ordinary interactive TUI for that exact pane. The return and all its tests focus,
  resize, attach to, spawn, connect, send and replay nothing, and add no preview, replacement
  session or generated shell input.

## Deterministic regression tests added

`mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingReturnTest.kt` (15 JVM unit tests;
synthetic projections and fixtures only):

- `returningRestoresTheChosenDetailAndPlaceByItsStableKey` — the second of two same-named rows opens
  its exact pane through the detail's Terminal target, then the return puts back the second Mira's
  key, open detail, 240 px place and the draft destination; the prepared roster marks the second
  row alone and the restored detail draws its own facts and Terminal target.
- `aRosterSelectionReturnsWithoutADetailAndSpendsItsVisitOnce` — a Home-seeded roster selection and
  the focused-row shortcut each return without opening a detail, with their own places; a second
  return with no visit in hand answers null; a fresh Terminal request records a new place.
- `twoSameNamedSessionsRoundTripToTheirOwnRowsAndPanes` — the first and second Mira each round trip
  to their own pane/tab and reopen their own detail, with both names `Mira` and the rows still
  separate.
- `anUnchangedGenerationKeepsTheExistingDraftForItsOwnRow` — the same draft for the restored row and
  live target comes back sendable with its note unchanged; a draft for another pane, a popup target,
  a draft retargeted during the visit and an empty draft each restore no draft, and the retargeted
  draft keeps its own target and note.
- `aChangedGenerationRestoresTheRowButNeverASendableDraft` — on a reconnect (same host, boot and
  pane, generation 4 and new live target) the row, detail and place return by stable key, the draft
  answers null, the same `SessionDraft` refuses `canSend(later.inputTarget)` and its destination and
  text are unchanged.
- `aChangedInputEpochAtTheSameGenerationWithholdsTheDraft` — same generation, boot and pane but a
  new live input epoch (8): the row, detail and place return, the draft answers null,
  `SessionDraft.canSend(live.inputTarget)` is false and its destination and note are unchanged.
- `aChangedDaemonBootRestoresNothingAndNeverTheSameNamedNeighbour` — a restarted daemon's reused
  pane ids under another boot restore no row, detail, place or draft; the stale selection is
  forgotten, the roster marks no row and no same-named neighbour is selected.
- `aReturnWhoseRowIsGoneOrDuplicatedRestoresNothingAndNoSubstitute` — a removed chosen row with a
  same-named neighbour left, a key listed twice, another host's reading and a projection with no
  reading each restore nothing, keep the detail closed and mark no substitute row.
- `anEndedConnectionKeepsTheRowAndDetailAndWithholdsTheDraft` — a retained report restores the row,
  detail and place; the roster stays retained and the detail states the withheld Terminal; the
  draft answers null.
- `aRefusedTerminalRequestRecordsNoReturnAndRestoresNothing` — an OFFLINE Terminal refusal holds no
  visit in hand and answers no return.
- `aReopenedScreenRestoresTheVisitAndLeavesTheNewEntrysSeedForAFailedReturn` — a reused screen
  restores the old visit's own row over a newly tapped Home seed; when the return restores nothing,
  the new entry's tapped row is selected instead and no stale selection remains.
- `aPlainTerminalOpenAfterHomeDropsTheStaleBriefingReturn` — after an explicit Home leave, a plain
  terminal open of the same host (`briefing` null, no Briefing screen in hand) drops the stale
  record so Back goes Home; a Briefing entry for the same host adopts and consumes it; another
  host's Briefing entry drops it instead.
- `aTerminalContinuationKeepsItsRecordAndABriefingWithoutAVisitDropsAStaleOne` — a Terminal request
  from a Briefing screen whose visit is in hand keeps that screen as the record; a Briefing screen
  with no visit in hand drops an old record.
- `theReturnRestoresThePlaceWhereverTheNextReadingPutsTheRow` — a reordered reading restores the
  chosen key at its new index with the same 37 px place.
- `nothingTheReturnAnswersPrintsWhatItNames` — `BriefingReturn`, its route, `BriefingResumed` and
  `BriefingReturning` print no host, boot, workspace, tab, pane or draft note while the sendable
  draft still resolves.

The existing `BriefingDetailScreenTest`, `BriefingDetailTest`, `BriefingReviewTest`,
`BriefingRosterItemsTest`, `BriefingRosterListTest`, `BriefingRosterScreenTest`,
`BriefingRosterTest`, `BriefingRouteTest`, `BriefingShortcutTest`, `BriefingVisitTest`,
`ViewRosterTest` and `VisitEntryTest` cases keep every assertion and call site (the new parameters
are trailing defaults, and existing tests never construct `BriefingReturn`). The instrumented
`BriefingRosterRowsTest.kt` and `PagesTest` are unchanged.

## Reproducible checks run

Run from `/Users/clint/code/spaceport/.worktrees/766-briefing-c4k` on macOS, base
`5f36246027` (`origin/main`; `git fetch origin` reported no move).

```text
$ git fetch origin
exit=0

$ git diff --check
exit=0

$ just check-file-size && just check-sorted && just check-conventions && just check-i18n && just format-check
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
Ran 12 tests in 0.023s

OK
python3 scripts/check-conventions.py
PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_check_i18n.py
...................
----------------------------------------------------------------------
Ran 19 tests in 0.010s

OK
python3 scripts/check-i18n.py
2558 messages in 116 files are valid and used.
cargo fmt --all -- --check
exit=0
```

Static checks over the changed and new Kotlin and the mockup script (what was possible without a
Kotlin compiler):

- Delimiter balance (`{}`, `()`, `[]`) over the changed and new Kotlin files, with strings and
  comments stripped:

  ```text
  BriefingVisit.kt balanced
  BriefingRosterScreen.kt balanced
  BriefingShortcut.kt balanced
  MainActivity.kt balanced
  RetainedPhone.kt balanced
  BriefingReturnTest.kt balanced
  ```

- Trailing-whitespace scan of the changed and new Kotlin files: `count 0` for each.
- `node --check` on the mockup's inline `<script>`: `node-check-exit=0`.
- Headless Chrome synthetic DOM check of the mockup file uploaded to the artifact host (the same
  `file:///tmp/c4k-mockup.html?scenario=same&step=3&selfcheck=1` page, not device evidence):

  ```text
  PASS same generation: restored detail for second Mira
  PASS same generation: draft stays sendable
  PASS same generation: draft is not reported withheld
  PASS changed generation: detail restores by key with place
  PASS changed generation: draft withheld
  PASS changed boot: nothing restored and no substitute
  PASS row gone: no substitute
  PASS duplicate key: no substitute and unshown note
  PASS offline: kept report restored, Terminal withheld
  PASS parked Home entry: detail restores by key, draft withheld
  PASS step 1: before and after draw the same detail at the current place
  PASS step 2: terminal is the existing interactive TUI
  PASS terminal Back control exists
  PASS Back control returns to Briefing
  PASS no host, boot, tab or pane id is drawn
  checks=15 failed=0
  ```

- Whole-file review of the changed Kotlin against the existing component APIs (`BriefingVisit`,
  `BriefingRosterScreen`, `BriefingRoute`, `SessionDraft`, `SessionController.draft`,
  `RetainedPhone`, `MobileView.inputTarget`, `AgentBoard.rows`, `MainActivity.openNow`/`render`) and
  every call site of the changed trailing-default signatures (`openTerminal`, `openTerminalFor`,
  `briefingRosterShortcut`, `briefingDetailShortcut`).
- Spec link check over `docs/spaceport` (including this evidence file's links):

  ```text
  $ cd docs/spaceport && python3 tools/spec.py check --skip-schema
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
    "local_file_links_checked": 663,
    "schema_validation": "not_run",
    "schema_examples": 0,
    "application_scenarios_executed": 10,
    "application_legs_executed": 10,
    "adapter_journey_cells": 5,
    "adapter_journey_cells_qualified": 0,
    "checked_at_utc": "2026-12-21T13:12:26.730515+00:00"
  }
  exit=0
  ```

The Kotlin sources were **not compiled**: this machine has no Android SDK and no JDK that Gradle
8.14.8 and the Android Gradle plugin accept, so Gradle, the Kotlin compiler and the JVM unit tests
could not run. See "Not run".

## Failure cases found

No product defect in the existing Briefing/routing components was found for this scope. The tests
pin the cases the return must refuse rather than substitute:

- A row that left the reading, a key listed twice, another host's reading, a changed daemon boot
  and a projection with no reading restore no row, no detail and no place; the stale selection is
  forgotten and the roster marks no same-named neighbour in its place.
- A changed connection generation (reconnect or a Home park/resume) restores the row, detail and
  place by stable key only while the reading still names the same host, boot and pane, and never
  answers a sendable draft: `Send` stays disabled until the person explicitly retargets with *Use
  selected*, and the draft's text/destination are not changed by the return.
- A draft for another pane, a popup target, a draft retargeted during the visit, an empty draft and
  a cleared or sent draft each restore no draft for the row.
- An ended connection restores the retained row, detail and place while Terminal and the draft stay
  withheld; a refused Terminal request holds no visit in hand.
- A return is spent once and a later Terminal request replaces it; a reordered reading restores the
  chosen key at its new index with the verbatim place, not the old index.
- The return record holds only a destination, never draft text, attachment bytes or terminal cells,
  and nothing in the return focuses, resizes, attaches, spawns, connects, sends or replays.

Environment failure, not a product defect:

- **No Android SDK and no JDK 17/21/24 runtime on this machine.** `ANDROID_HOME` and
  `ANDROID_SDK_ROOT` are unset, `mobile/android/local.properties` is absent and
  `~/Library/Android` does not exist. `/usr/bin/java` reports "Unable to locate a Java Runtime.";
  Homebrew has `openjdk@11`, `openjdk@25`, `openjdk@27` and the unversioned `openjdk` (27.0.1.1).
  Gradle 8.14.8 rejects 27.0.1.1 and 25.0.5.1, and the Android Gradle plugin requires Java 17 (11 is
  refused). The Kotlin was not compiled and the JVM unit tests were not executed.

## Not run

- Gradle/Kotlin build and JVM unit tests (blocked by the missing JDK 17 and Android SDK above). On a
  machine with JDK 17 and the Android SDK: `./mobile/android/gradlew -p mobile/android
  :app:testDebugUnitTest :app:assembleDebug`, or `./mobile/build-android`. There is no CI job for the
  Android JVM unit tests. Exact wrapper failures:

  ```text
  $ ./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest
  The operation couldn’t be completed. Unable to locate a Java Runtime.
  Please visit http://www.java.com for information on installing Java.

  gradle-exit=1

  $ JAVA_HOME=/opt/homebrew/opt/openjdk@27 ./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest --offline
  FAILURE: Build failed with an exception.

  * What went wrong:
  27.0.1.1

  BUILD FAILED in 1s
  gradle27-exit=1

  $ JAVA_HOME=/opt/homebrew/opt/openjdk@25 ./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest --offline
  FAILURE: Build failed with an exception.

  * What went wrong:
  25.0.5.1

  BUILD FAILED in 1s
  gradle25-exit=1

  $ JAVA_HOME=/opt/homebrew/opt/openjdk@11 ./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest --offline
  * What went wrong:
  An exception occurred applying plugin request [id: 'com.android.application']
  > Failed to apply plugin 'com.android.internal.application'.
     > Android Gradle plugin requires Java 17 to run. You are currently using Java 11.
        Your current JDK is located in /opt/homebrew/Cellar/openjdk@11/11.0.33.1/libexec/openjdk.jdk/Contents/Home
        You can try some of the following options:
         - changing the IDE settings.
         - changing the JAVA_HOME environment variable.
         - changing `org.gradle.java.home` in `gradle.properties`.
  gradle11-exit=1
  ```
- Android instrumented tests (`BriefingRosterRowsTest`, `PagesTest`) and any Activity-level check of
  the Back return, Home entry, scroll restoration or Compose draft after a round trip on a device or
  emulator.
- Native before/after device captures: no Android build could be installed, so the mockup's frames
  are component drawings, not screenshots. The optional `fixture-briefing-roster-rows.png` capture
  from `BriefingRosterRowsTest` was not re-run.
- TalkBack announcements, large text size, hardware keyboard navigation and tablet/fold layouts on
  device.
- A live SSH session through the Briefing round trip, including the retained terminal, the focus
  walk, the draft Compose `Send` refusal after a reconnect and the restored scroll position.
- `mobile/apple/` (C4I #765), `mobile/rust/`, desktop GPUI (C4D #764), Windows, and full `just ci`
  (deferred to their owners and CI).
- The shared fixture runner (`python3 scripts/test_briefing_fixtures.py`) was not re-run because
  `docs/briefing-fixtures/` and `mobile/rust/tests/fixtures/briefing-roster.json` did not change.

## Limits

- The Kotlin is uncompiled here, so a compile error or type mismatch in the new `InputTarget`
  parameter wiring, `BriefingResumed`, the test file or the Activity wiring would surface only on a
  machine with the JDK and Android SDK or in the release workflow's next Android build: there is no
  PR Android CI job, and `.github/workflows/android-release.yml:99` (`:app:assembleRelease
  :app:bundleRelease`) is the only CI build of the app. The static checks and whole-file review above
  are the evidence available on this machine.
- `MainActivity`'s Back callback, `openNow` stashing/reuse, `drawBriefing` resume order and the
  `ScrollView.post` place restoration are Android-only and are not exercised by a JVM unit test; the
  pure visit/screen return, selection rebinding, place and draft rules are tested in
  `BriefingReturnTest`, and the Activity wiring was reviewed statically. No device or emulator run
  proved Back delivery, process-death loss or scroll clamping.
- A changed connection generation restores the row, detail and place by stable key when the same
  host, boot and pane are still listed (needed for the existing Home park/resume entry), but never a
  sendable draft. The shared desktop return record's stricter stale-generation rule is not mirrored
  for the row; the draft acceptance holds for every changed generation, boot and input epoch.
- The one pending return is memory-only: a later Briefing leave replaces it, a return is answered
  at most once, a same-host Briefing entry adopts it, and any other open (including a plain
  terminal open after Home) drops it. The backgrounded RESUME shortcut does not call `openNow`, so
  it keeps the record for its Back return. Nothing is persisted across process death.
- The mockup's frames are synthetic component drawings at phone and tablet widths, not native device
  captures; the headless Chrome check is a synthetic DOM smoke check.

## Review follow-up

Both reviewers returned on `feat/766-briefing-c4k` at `52ecc07998`: tests/evidence
**REQUEST-CHANGES** with one P1; production **COMMENT** with P2 notes only. This round fixes the P1
and the production P2s and records the remaining notes.

- **P1 (tests, fixed) — `BriefingReturnTest.kt` cast a no-reading prepare to `BriefingList.Read`.**
  The unread fixture has `observedAt = null`, so `BriefingRoster.prepare` returns `BriefingList.Unread`
  and the cast would throw on the first JVM run. The assertion is now
  `assertSame(BriefingList.Unread, unreadScreen.prepare(unread, GENERATION, OBSERVED.toLong()))`;
  the preceding null assertions still pin the restore behavior. The other four
  `as BriefingList.Read` casts in the file (the changed-boot, gone, twice and ended cases) are
  on views with `observedAt = OBSERVED` and remain `Read`; checked and unchanged.
- **P2 (production, fixed) — a stale return record survived an explicit Home leave.** `openNow` now
  calls the pure `briefingOpenResult(leaving, briefing, pending, host)`: only the visit's own
  Terminal continuation (`leaving` has its visit in hand) and a Briefing entry for the same host
  keep/adopt a record; every other open (a plain terminal open after Home, another host's Briefing
  entry, or leaving a Briefing screen without a visit in hand) drops it. Back from a later plain
  terminal open of the same host therefore goes Home, not to the old Briefing roster/detail/scroll.
  The backgrounded RESUME shortcut keeps the record because `launchShortcut` returns without calling
  `openNow`. New tests `aPlainTerminalOpenAfterHomeDropsTheStaleBriefingReturn` and
  `aTerminalContinuationKeepsItsRecordAndABriefingWithoutAVisitDropsAStaleOne` pin the rule.
- **P2 (tests, fixed) — no isolated changed-input-epoch case.** Added
  `aChangedInputEpochAtTheSameGenerationWithholdsTheDraft`: same generation/boot/pane, live target
  epoch 8, row/detail/place restore, draft null, `canSend` false, destination/note unchanged.
- **P2 (evidence, fixed) — record-consumption wording.** The evidence now states the exact rule:
  a same-host Briefing entry adopts and consumes the record, a plain terminal open or another host's
  Briefing entry drops it, and the backgrounded RESUME shortcut keeps it by not opening.
- **P2 (production, addressed by note) — `BriefingResumed.draft` has no production consumer.**
  Instead of adding unused state, `BriefingResumed` and `briefingRestoredDraft` now cross-link the
  live send gate: `TerminalSurface.key`/`text`/`hardware`/`scroll` require the destination to equal
  the surface's coherent `target`, and `TerminalDraftDialog` enables Send only through
  `SessionDraft.canSend` for that same `InputTarget`; `SessionController.sessionFor` matches the
  same target. The return answer is a destination, never permission to send; the draft text stays
  in its own `SessionDraft` and no production state is added for it.
- **Note recorded without a change — `MainActivity.kt` size.** `MainActivity.kt` is 1,373 lines
  after this round (1,384 when reviewed, 1,319 at base `5f36246027`). Kotlin is not scanned by
  `scripts/check-file-size.sh` (`*.rs *.py *.sh *.swift` only), so the file-size check stays green;
  splitting `MainActivity` by responsibility remains a forward seam, not part of C4K.
- **Note recorded without a change — Kotlin remains uncompiled here.** No Android SDK and no JDK
  accepted by Gradle 8.14.8 / AGP; the new helper and tests were checked by delimiter balance,
  whole-file review and the existing checks below. Human device checks (Back return, Home park
  entry, scroll clamping, Compose `Send`/`Use selected`, TalkBack, large text, hardware keyboard,
  fold/tablet, process-death loss) remain for a machine with JDK 17 + Android SDK.

What ran this round (verbatim, from the worktree after the edits):

```text
$ git diff --check
exit=0

$ just check-file-size && just check-sorted && just check-conventions && just check-i18n && just format-check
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
Ran 12 tests in 0.058s

OK
python3 scripts/check-conventions.py
PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_check_i18n.py
...................
----------------------------------------------------------------------
Ran 19 tests in 0.005s

OK
python3 scripts/check-i18n.py
2558 messages in 116 files are valid and used.
cargo fmt --all -- --check
exit=0

$ # delimiter balance over the 6 changed/new .kt files (strings and comments stripped)
BriefingVisit.kt balanced
BriefingRosterScreen.kt balanced
BriefingShortcut.kt balanced
MainActivity.kt balanced
RetainedPhone.kt balanced
BriefingReturnTest.kt balanced

$ node --check /tmp/c4k-script.js
node-check-exit=0

$ cd docs/spaceport && python3 tools/spec.py check --skip-schema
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
  "local_file_links_checked": 663,
  "schema_validation": "not_run",
  "schema_examples": 0,
  "application_scenarios_executed": 10,
  "application_legs_executed": 10,
  "adapter_journey_cells": 5,
  "adapter_journey_cells_qualified": 0,
  "checked_at_utc": "2026-12-21T13:12:26.730515+00:00"
}
spec-exit=0
```

The mockup HTML was not changed this round, so its headless Chrome self-check was not re-run (the
published page is still `spaceport-briefing-c4k` version 1).

## Links

- Issue #766: <https://github.com/2389-research/spaceport/issues/766>
- Mockup: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c4k/>
- Prior Android shortcut evidence (`briefing-c2k.md`):
  [`briefing-c2k.md`](briefing-c2k.md)
- Prior Android detail evidence (`briefing-b6k.md`):
  [`briefing-b6k.md`](briefing-b6k.md)
- Prior Android roster evidence (`briefing-b5k.md`):
  [`briefing-b5k.md`](briefing-b5k.md)
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>
