# Briefing B6K: Android detail, evidence/gaps and mark reviewed (#760)

Issue [#760](https://github.com/2389-research/spaceport/issues/760), card `g760`
("Briefing B6K — Android Views · Show changes and mark reviewed in the detail"), part of
[#710](https://github.com/2389-research/spaceport/issues/710). Base `8d8f8b7484`
(`origin/main` when the branch was cut), rebased onto `ca0c94502d` (`origin/main`); branch
`feat/760-briefing-b6k`; worktree `/Users/clint/code/spaceport/.worktrees/760-briefing-b6k`.
Android/Kotlin only: `mobile/apple/` and `mobile/rust/` are not touched.

This change wires the existing `BriefingDetail`/`BriefingDetailView` components into the
Android Briefing screen the B5K roster (#754) opened: choosing a roster row opens that
session's detail, the detail states the latest report, its age, the no-change-history gap,
the separate Terminal target, and — for finished work — the app's own per-session review
marker with one explicit **Mark reviewed** control. **Back** returns to the roster with the
same row chosen by its stable key and every other row's marker unchanged. Terminal remains the
exact existing interactive TUI via `open(host, row)`.

## Mockup

Published interactive page (self-contained, synthetic data only):

<https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6k/>

Slug `spaceport-briefing-b6k`, version 1, `kind: page`, `visibility: everyone`,
`comments: on`. The page shows before (main / B5K: a row tap only marks it selected; no
detail, no review marker) and after (roster → detail → mark reviewed → Back → roster) at
phone and tablet widths, drawn with the Android palette, spacing and 48 dp touch targets. It is
interactive and switches through:

- **Fresh roster · duplicate names · finished work**: two `Mira` rows stay two sessions;
  `Ellis · done` offers **Mark reviewed**; `Jules · done` already carries the app's marker and
  draws `Reviewed` with **Return to review**. Marking Ellis and pressing Back shows both
  markers and only Ellis' chosen row, while the Mira rows keep no marker.
- **Stale reports · still current readings**: `Seen 2 hours ago` / `Seen 5 hours ago`, never
  `Last report`.
- **Connection ended · kept report**: `Last report 14 minutes ago`, muted dot; finished work
  still offers its review marker while Terminal is withheld with
  `Terminal needs an active, verified connection.`
- **Pane not placed in one tab and workspace**: facts are drawn; no review control is offered
  (`briefingReview` answers `Unplaced`) and Terminal is withheld with
  `This pane is not in exactly one tab and workspace.`
- **Reconnected while the detail is open**: the detail keeps the choice it was opened with and
  states `Your choice does not match the latest reading. Choose the session again from the
  list.`; no facts, review control or Terminal target are drawn, and Terminal is withheld
  `OTHER_GENERATION`.

The page also shows the Terminal target (the existing TUI focused by `open(host, row)`), the
one-stop-per-row wording (`Mira, blocked, Seen just now` plus `, Reviewed` only while that
row's marker stands and `, Selected` only for the chosen row), and what is not in this change
(C4K/#766 return from Terminal, C2K per-row Terminal shortcuts, no native device captures).

Read back after publishing:

```text
$ curl -fsS -o /tmp/b6k-readback.html -w "%{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6k/
200 55215

$ grep -c "Mark reviewed" /tmp/b6k-readback.html
5

$ artifact get spaceport-briefing-b6k
{
  "slug": "spaceport-briefing-b6k",
  "title": "#760 · Briefing B6K — Android detail, evidence/gaps and mark reviewed",
  "owner": "clint@2389.ai",
  "visibility": "everyone",
  "kind": "page",
  "url": "https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6k/",
  "version": 1,
  "published": false
}
```

The inline script passed `node --check` before upload (see checks below).

On this host `published` is the open-internet flag, not whether the upload succeeded: the
artifact host offers a page to a public listener only after `PATCH /api/v1/artifacts/<slug>`
with `{"published": true}`, and `published: false` means the page answers on the tailnet at
the URL above and nowhere else. The `curl` readback above returned 200 from the tailnet, so
the page is live at that URL; the flag is not a draft marker.

## What changed

New files:

- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingReview.kt`: pure review
  marker state for one Briefing row.
  - `BriefingReview` (`Ready(row, reviewed)`, `NotFinished`, `Unplaced`): whether a selected
    row offers the app's review marker, and why it offers none.
  - `briefingReview(host, view, generation, selection, marks, saved, now)`: resolves the
    selected row against the projection again and answers `Ready` only for finished work (`done`
    on both the row's reading and the app's board row) whose board row names its session. The
    reviewed state is read only for the row's own observed sequence, through the same
    `AgentMark.current(row.status, now)` rule the Home list's display paths use, so a marker
    set for an earlier sequence (new work) or a settled flag on a non-finished row is never
    shown, and a same-named neighbour never answers.
  - `briefingReviewed(marks, saved, row, now)`: whether the marker stands for this row's
    sequence, joined by `AgentRow.key` alone, with both the joined saved board row and the row
    itself required to be `done`.
  - `briefingReviewedKeys(host, view, marks, saved, now)`: the roster's reviewed keys by
    `RosterKey`, read by the same board rows and guard, at the caller's clock.
  - `briefingReviewedMark(marks, row, reviewed, now)`: the app's own `AgentMark` for that one
    row after **Mark reviewed** / **Return to review**, keeping the existing pin/snooze fields
    and applying the Home list's `AgentMark.current` rule; `null` when the tap changes
    nothing (unfinished row, already in that state, or no marker to clear).
  - `REVIEWED = "Reviewed"`: the word the roster row and the detail marker draw.
- `mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingReviewTest.kt`: 10 JVM unit
  tests (listed below).
- `mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingDetailScreenTest.kt`: 5 JVM
  unit tests for the screen's detail open/return path (listed below).

Wired files:

- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingDetail.kt`: adds
  `BriefingDetailItem.Review(name, selection, reviewed)` and `reviewItem(review, row,
  selection, name)` to `briefingDetailItems`. The Review item is drawn only when a
  `BriefingReview.Ready` still names the drawn row (its `AgentRow.boot` and `id` equal the
  row key's `bootId` and `paneId`), between the Session facts and the Terminal item; without a
  resolved review state (the default `BriefingReview.Unplaced`) the detail draws no review
  control, so the existing `BriefingDetailTest` cases keep their exact items.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingDetailView.kt`: the constructor
  gains `onReview: (BriefingDetailItem.Review) -> Unit`; `draw` handles the new item by
  drawing the `Reviewed` marker when set (not its own accessibility stop) and one button
  (`Mark reviewed` / `Return to review`) whose `contentDescription` names the session
  (`Mark Mira reviewed` / `Return Mira to review`). The facts stop and the Terminal target are
  unchanged.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingRosterScreen.kt`: adds the
  detail state. `tap` opens the chosen row's detail on `BriefingChoice.Named` (a refused tap
  and a tap while a visit is in hand leave the screen as it was); `detailSelection()` returns
  the selection the detail was opened with even after a reconnect (so the detail states the
  mismatch instead of closing or offering another row); `backToRoster()` closes only the
  detail and returns the selection it showed (the selection stays in `BriefingVisit`, so the
  roster marks the same row again by its stable key). No review marker is read or written
  here.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingRosterItems.kt`:
  `BriefingRosterItem.Session` gains `reviewed: Boolean`; `briefingRosterItems` gains
  `reviewedOf: (RosterKey) -> Boolean = { false }` and appends `Reviewed` to the row's detail
  line (`done · Seen just now · Reviewed`) and label (`Mira, done, Seen just now, Reviewed`,
  then `, Selected` for the chosen row). A row without a marker is word-for-word unchanged,
  so the B5K tests and the instrumented `BriefingRosterRowsTest` keep their exact labels.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingRosterView.kt`: `draw(list,
  reviewed: Set<RosterKey> = emptySet())` passes the caller's reviewed keys into
  `briefingRosterItems`. The row is still one accessibility stop (`isSelected` for the chosen
  row, `contentDescription` for the label, children
  `IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS`), so one stop per row is preserved.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/MainActivity.kt`:
  - `drawBriefing` draws the open detail instead of the roster when `detailSelection()` is
    non-null; the roster path reads the reviewed keys with `briefingReviewedKeys` from
    `phone.catalog.marks` and `phone.catalog.rows(host)` and passes them to
    `BriefingRosterView.draw`.
  - `drawBriefingDetail` builds the detail surface under page `"briefing-detail"`: a bar with
    **Back** (`leaveBriefingDetail`) and the `Briefing` title, a `ScrollView` holding
    `BriefingDetailView(this, ::onBriefingTerminal, ::onBriefingReview)`, and draws
    `briefingDetailItems(view, generation, selection, BriefingRoute.validate(...),
    ::briefingName, now, briefingReview(...))`.
  - `onBriefingRow` is unchanged: the screen's `tap` opens the detail, then `render()` redraws.
  - `leaveBriefingDetail` calls `screen.backToRoster()` and `render()`; the Android back
    callback on the `"briefing-detail"` page returns to the roster first.
  - `onBriefingReview(item)` checks the item's selection is still the screen's detail
    selection, resolves `briefingReview` again, returns unless `Ready`, observes the live
    projection into `AgentCatalog` (so the existing mark path names the sequence the detail
    just showed), computes `briefingReviewedMark(...)` for that one row and writes it through
    the existing `phone.catalog.mark(row, mark)`; nothing else is written.
  - `onBriefingTerminal(selection)` answers only while that selection is still the screen's
    detail and calls the existing `openBriefingTerminal()`, which asks
    `BriefingRosterScreen.openTerminal` and, on `Ready`, calls the existing
    `open(host, terminal.row)` walk (the ordinary interactive TUI; no preview, replacement
    session, generated input or replay).
  - `clear` drops `briefingDetail`, and the shortcut page allowlist includes
    `"briefing-detail"`.
- `mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingDetailTest.kt`: the
  `drawnWords` helper covers the new `Review` item (exhaustiveness); every existing assertion
  is kept.
- `mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingRosterScreenTest.kt`: the two
  `briefingRosterItems` call sites that used a trailing lambda now pass `nameOf =` because the
  new `reviewedOf` parameter follows `nameOf`. Every existing test and assertion is kept.
- `mobile/README.md`: the Android paragraph of the entry-choice section now states the detail,
  the review control and the Back return; the iOS paragraph is untouched.

Not touched: `mobile/apple/` (g759), `mobile/rust/`, any crate under `crates/`, the shared
fixture `mobile/rust/tests/fixtures/briefing-roster.json`, the androidTest
`BriefingRosterRowsTest.kt`, the board and claim records, and any other slice's files.

## How the review marker path and the roster markers work

- The review marker is the app's existing per-session mark, `AgentMark.settled` in
  `AgentCatalog.marks`, keyed by `AgentId(host, boot, pane, agentName)` — the same marker the
  Home list's mark menu writes and reads. No new storage, key or enum is introduced.
- Only finished work carries one: `done` on both the row's `MobileAgentObservation` and the
  `AgentBoard.rows` board row, and the board row must name its session (the catalog stores
  named rows only). This is the same rule the Home list's mark menu keeps (`if (row.status ==
  "done")`) and `AgentCatalog.mark` enforces (`current.status != "done" || current.seq !=
  row.seq`).
- **Mark reviewed** toggles `settled` for that one row through `AgentCatalog.mark`; **Return to
  review** clears it (a mark that becomes the empty `AgentMark()` is removed by the catalog,
  as on Home). Pins and snoozes on that session are preserved (`AgentMark.current` at the
  caller's now), and no other key is written.
- Before writing, `onBriefingReview` calls `phone.catalog.observe(host, view)` with the
  projection the detail just drew, so the catalog's saved sequence matches the row the person
  read and the existing mark path accepts it. `observe` is the Home list's own refresh: it also
  clears a settled marker whose sequence changed (new work needs a new review) and drops marks
  for sessions the projection no longer lists. A review tap therefore never moves another
  row's marker; a new observation of another row can clear that row's stale marker exactly as
  a Home refresh does.
- The roster draws `Reviewed` beside that row's status and age (`done · Seen just now ·
  Reviewed`) and in its one-stop label, and no other row's words change. The detail draws the
  `Reviewed` marker and the toggled button. Returning from the detail never reads or writes a
  marker.
- Display reads the marker through the same `AgentMark.current(row.status, now)` rule the Home
  list's display paths use, at the caller's clock: `briefingReviewed` requires both the joined
  saved board row and the row itself to be `done`, so a stale settled flag on a working row is
  never drawn as a review, and the roster's `Reviewed` and the detail's marker share that guard.
- A retained (offline) report of finished work still offers its review marker, because the
  report is readable and the marker is local; only the Terminal target stays withheld.
- One stop per row is preserved: the row is still one `PhoneUi.row` with `isSelected` for the
  chosen row and a `contentDescription` carrying the name, status, observation, optional
  `Reviewed` and optional `Selected`; its children stay hidden from accessibility.

Terminal is unchanged: `BriefingRosterScreen.openTerminal` still asks
`BriefingVisit.openTerminal` for the row's route again against the projection in hand, builds
`briefingTerminalRow` from the same `AgentBoard.rows`, and `MainActivity.openBriefingTerminal`
hands that row to the existing `open(host, terminal.row)` walk. The detail's Terminal target
just carries its selection; the roster bar keeps its own Terminal button for the selected row
after Back. This change adds no preview, replacement session, generated shell input or
automatic replay, and nothing focuses, resizes, attaches or sends while reading the detail or
marking a row reviewed.

## Deterministic regression tests added

`mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingReviewTest.kt` (10 tests; each
builds synthetic projections and `AgentRow`/`AgentMark` fixtures; no daemon, host, clock,
Android context or device is read):

- `theReviewMarkerIsTheAppOwnPerSessionMarkForFinishedWork` — a `done` row raises `Ready` with
  the app's own `AgentRow` (its `AgentId` and sequence); no mark reads unreviewed, and a
  settled mark for the same key and sequence reads reviewed.
- `onlyFinishedWorkOffersAReviewMarker` — `working`, `blocked`, `idle`, `unknown` and blank
  statuses answer `NotFinished`, and `briefingReviewedMark` returns `null` for each.
- `aSessionTheProjectionDoesNotPlaceCarriesNoReviewMarker` — an unplaced pane, an absent row,
  a duplicated key, another generation, an unnamed pane and another daemon boot each answer
  `Unplaced`.
- `markingOneAgentReviewedLeavesEveryOtherRowsMarkerUnchanged` — with three rows carrying
  markers/pins/snoozes, marking one row reviewed changes only its own key; its pin and snooze
  survive; a repeated mark and a stray return-to-review write `null`; returning to review
  clears only the marker; a settled-only mark becomes the empty `AgentMark()` the catalog
  drops.
- `aMarkerFromAnEarlierSequenceIsNotThisRowsMarker` — a marker for sequence 4 is not shown on
  a row at sequence 6; a matching sequence shows it; no saved row, a same-named neighbour's
  key or another sequence does not.
- `aMarkerIsDrawnOnlyWhileTheRowAndItsSavedBoardRowAreFinishedWork` — a settled mark reads
  reviewed only while both the row and its joined saved board row are `done`; a saved working
  row or a working row never draws the marker (`AgentMark.current`'s settled-clearing, and
  `briefingReview` answers `NotFinished`), and the roster names no reviewed key for a working
  row even while its saved board row still reads done and the settled flag stands.
- `theRosterDrawsTheReviewMarkerOnThatRowAlone` — only the reviewed row says
  `done · Seen just now · Reviewed` / `Mira, done, Seen just now, Reviewed`; the chosen row
  keeps `, Selected` after its marker; no word names a host, boot or pane.
- `theRosterNamesTheReviewedKeysTheAppMarksAndNoOthers` — `briefingReviewedKeys` names only the
  reviewed key at the observed sequence, and names none for another sequence.
- `theDetailDrawsTheReviewControlOnlyForTheRowItWasPreparedFor` — the detail draws Session,
  Review, Terminal and Note in order for the chosen finished row; a `Ready` for another row,
  `NotFinished`, `Unplaced` and a choice from another generation draw no review control; a
  stale choice is the single `Your choice does not match the latest reading…` note.
- `aKeptReportStillCarriesItsReviewMarkerAndWithholdsOnlyItsTerminal` — an offline `done` row
  keeps its facts and offers the review marker while Terminal is withheld with
  `Terminal needs an active, verified connection.`

`mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingDetailScreenTest.kt` (5 tests):

- `choosingARowOpensThatRowsDetailByItsStableKey` — choosing the second of two same-named rows
  binds that key, opens `detailSelection()` for it (never the neighbour), and the detail shows
  that row's own status/age, the no-change-history gap and its own Terminal target.
- `returningToTheRosterKeepsTheChosenRowAndEveryOtherRowsMarker` — marks the first row
  reviewed, opens the second row's detail, marks it reviewed, then `backToRoster()` returns the
  selection, a second return returns `null`, the roster marks the same row chosen by key and
  both reviewed keys stand with the expected labels.
- `aDetailOpenedFromARowWhoseGenerationChangedStatesThatAndOffersNoMarker` — after a reconnect
  the detail keeps the opened selection, states the mismatch note with no facts/review/Terminal
  target, the new generation marks no row, Terminal is withheld `OTHER_GENERATION`, and Back
  still closes only the detail.
- `aRefusedTapOpensNoDetailAndKeepsTheRoster` — a tap before `prepare`, an absent key, a
  duplicated key and a tap from another generation each leave `detailSelection()` null and the
  selection as it stood, with the expected refusal reasons.
- `theDetailTerminalTargetIsThatRowsExactPane` — the detail's target carries the prepared
  selection, `openTerminal` returns the existing walk's row for that exact pane/tab/workspace/
  boot, and a second request while the visit is in hand answers `AlreadyVisiting`.

The existing `BriefingDetailTest`, `BriefingRosterItemsTest`, `BriefingRosterTest`,
`BriefingRosterListTest`, `BriefingRouteTest`, `BriefingVisitTest`, `ViewRosterTest` and
`VisitEntryTest` cases keep every assertion; only `BriefingDetailTest.drawnWords` (new sealed
case) and two `briefingRosterItems` call sites in `BriefingRosterScreenTest` (new trailing
parameter) were updated. The instrumented `BriefingRosterRowsTest` is unchanged and still
compiles against the unchanged 3-argument `BriefingRosterView` constructor and the defaulted
`draw(list)`.

## Reproducible checks run

Run from `/Users/clint/code/spaceport/.worktrees/760-briefing-b6k` on macOS, base
`8d8f8b7484`, rebased onto `ca0c94502d` (`origin/main`).

```text
$ git fetch origin
From https://github.com/2389-research/spaceport
 - [deleted]               (none)     -> origin/refactor/1529-port-forward
   8d8f8b7484..ca0c94502d  main       -> origin/main

$ git diff --check
exit=0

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
Ran 12 tests in 0.018s

OK
python3 scripts/check-conventions.py
cargo fmt --all -- --check
exit=0
```

(The `origin/main` move `8d8f8b7484..ca0c94502d` changed only Rust GPUI listening-port and
port-forward files under `crates/` and `docs/state-machines.md`; none overlaps this Android
change, and the branch is rebased onto it. The four repository checks and
`git diff --check` were run again on the clean, rebased tree with the same `exit=0` and the
same output above.)

Static checks over the new Kotlin and the mockup script (what was possible without a Kotlin
compiler):

- Delimiter balance (`{}`, `()`, `[]`) over the changed and new Kotlin files, with strings and
  comments stripped:

  ```text
  BriefingDetail.kt balanced
  BriefingDetailView.kt balanced
  BriefingRosterItems.kt balanced
  BriefingRosterScreen.kt balanced
  BriefingRosterView.kt balanced
  MainActivity.kt balanced
  BriefingDetailTest.kt balanced
  BriefingRosterScreenTest.kt balanced
  BriefingReview.kt balanced
  BriefingDetailScreenTest.kt balanced
  BriefingReviewTest.kt balanced
  ```

- Spec link check over `docs/spaceport` (including this evidence file's links):

  ```text
  $ cd docs/spaceport && python3 tools/spec.py check --skip-schema
  ...
    "local_file_links_checked": 655,
    "schema_validation": "not_run",
  exit=0
  ```

- `node --check` on the mockup's inline `<script>`: `node-check-exit=0`.
- Whole-file review of the new Kotlin against the existing component APIs (`AgentBoard`,
  `AgentCatalog`, `AgentMark`, `AgentRow`, `ViewRoster`, `BriefingRoster`, `BriefingRoute`,
  `BriefingVisit`, `BriefingDetail`, `BriefingRosterItems`, `BriefingRosterView`) and every call
  site of the changed signatures (`briefingRosterItems`, `briefingDetailItems`,
  `BriefingDetailView`, `BriefingRosterView.draw`).

The Kotlin sources were **not compiled**: this machine has no Android SDK and no Java runtime,
so Gradle, the Kotlin compiler and the JVM unit tests could not run. See "Not run".

## Failure cases found

No product defect in the existing Briefing components was found for this scope. The tests pin
the cases the detail and review path must refuse rather than substitute:

- A row that is not finished work (`working`, `blocked`, `idle`, `unknown`, blank) offers no
  review marker, and `briefingReviewedMark` refuses it.
- A pane no tab and workspace places keeps its facts, offers no review marker (`Unplaced`) and
  withholds Terminal (`UNPLACED`).
- A row with no agent name has no board key the catalog stores, so no review marker is offered
  (`Unplaced`).
- A key the reading lists twice, a key it does not list, another daemon boot and a choice from
  another connection generation carry no review marker; a tap on any of them opens no detail
  and leaves the selection as it stood.
- A marker set for an earlier observed sequence is never shown for new work; a marker read for
  another row (different boot/pane) is never drawn as the drawn row's.
- A reconnect while the detail is open keeps the choice, states
  `Your choice does not match the latest reading. Choose the session again from the list.` and
  offers no review control or Terminal target; Terminal stays withheld `OTHER_GENERATION`.
- A retained/offline report keeps its review marker and withholds only Terminal (`OFFLINE`).
- Returning from the detail twice, or returning after a refused tap, changes nothing; Back
  never moves another row's marker.
- Marking a row reviewed twice writes nothing the second time, and returning an unreviewed row
  to review changes nothing; a pin or snooze on the session survives both directions.
- The instrumented `BriefingRosterRowsTest`'s one-stop-per-row assertions still hold because
  the row structure and its no-marker wording are unchanged.

Environment failure, not a product defect:

- **No Android SDK and no Java runtime on this machine.** `ANDROID_HOME` and `ANDROID_SDK_ROOT`
  are unset, `/usr/bin/java` reports "Unable to locate a Java Runtime.", `~/Library/Android`
  does not exist, and the Gradle wrapper exits 1 for the same reason. The Kotlin was not
  compiled and the JVM unit tests were not executed.

## Not run

- Gradle/Kotlin build and JVM unit tests:

  ```text
  $ ./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest
  The operation couldn’t be completed. Unable to locate a Java Runtime.
  Please visit http://www.java.com for information on installing Java.

  exit=1
  ```

  Blocked by the missing Java runtime and Android SDK above. On a machine with JDK 17 and the
  Android SDK: `./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest
  :app:assembleDebug`, or `./mobile/build-android`. There is no CI job for the Android JVM
  unit tests.
- Android instrumented tests (`BriefingRosterRowsTest`, `PagesTest`) and any Activity-level
  check of the detail flow on a device or emulator.
- Native before/after device captures: no Android build could be installed, so the mockup's
  frames are component drawings, not screenshots. The optional
  `fixture-briefing-roster-rows.png` capture from `BriefingRosterRowsTest` was not re-run.
- TalkBack announcements, large text size, hardware keyboard navigation and tablet/fold
  layouts on device.
- A live SSH session through the Briefing detail, including the Terminal walk from the
  detail's target and the review marker written to the app's preferences on device.
- `mobile/apple/` (g759), `mobile/rust/`, desktop GPUI, Windows, and full `just ci` (deferred
  to their owners and CI).
- The shared fixture runner (`python3 scripts/test_briefing_fixtures.py`) was not re-run
  because `docs/briefing-fixtures/` and `mobile/rust/tests/fixtures/briefing-roster.json` did
  not change.

## Limits

- The Kotlin is uncompiled here, so a compile error or a type mismatch in the new files or in
  the reordered `briefingRosterItems` call would surface only on a machine with the JDK and
  Android SDK or in the release workflow's next Android build: there is no PR Android CI job,
  and `.github/workflows/android-release.yml:99` (`:app:assembleRelease :app:bundleRelease`)
  is the only CI build of the app. The static checks and whole-file review above are the
  evidence available on this machine.
- The review marker is the app's existing per-session `AgentMark.settled`, restricted to
  `done` rows, as on Home; the desktop's bounded change history and `Since last checked`
  interval are not part of the Android client and are not introduced here.
- Returning from Terminal to the roster/detail (C4K / #766) is not in this slice: Terminal
  still opens the existing walk, which replaces the Briefing visit as before.
- The mockup's frames are synthetic component drawings at phone and tablet widths, not native
  device captures.

## Links

- Issue #760: <https://github.com/2389-research/spaceport/issues/760>
- Mockup: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b6k/>
- Prior Android roster evidence (`briefing-b5k.md`):
  [`briefing-b5k.md`](briefing-b5k.md)
- Sibling Apple roster mockup: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-b5i/>
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>

## Review follow-up

Both reviewers APPROVED `feat/760-briefing-b6k` (no P0/P1; P2 notes only; tests and evidence
APPROVE). This round fixes the production P2 and the evidence P2s and records the remaining
P2 notes without changing their behaviour.

- **P2 (production) — display-side review guard symmetry.** `briefingReviewed` and
  `briefingReviewedKeys` in `BriefingReview.kt` now take the caller's `now`, read the stored
  mark through the same `AgentMark.current(row.status, now)` rule the Home list's display
  paths use, and require both the joined saved board row and the row itself to be `done`
  (symmetrical with `briefingReview`). `briefingReview` takes `now` and passes it through;
  `MainActivity` passes the clock it draws with (`drawBriefing`, `drawBriefingDetail`,
  `onBriefingReview`). New test
  `BriefingReviewTest.aMarkerIsDrawnOnlyWhileTheRowAndItsSavedBoardRowAreFinishedWork` pins
  the saved-working-row and working-row cases; the existing `BriefingReviewTest` and
  `BriefingDetailScreenTest` calls were updated for the `now` parameter. No other production
  behaviour changed.
- **P2 (evidence) — `"published": false` in the mockup readback.** The Mockup section now
  states that on this host `published` is the open-internet flag (a `PATCH` of the artifact with
  `{"published": true}` offers a page to a public listener), not an upload or draft flag: the
  `curl` readback returned 200 from the tailnet, so the page is live at the URL above and
  `published: false` only means it is not offered outside the tailnet.
- **P2 (evidence) — CI claim in Limits.** The Limits bullet no longer says compile errors
  would surface "or in CI": there is no PR Android CI job, and the only CI build of the app is
  `.github/workflows/android-release.yml:99` (`:app:assembleRelease :app:bundleRelease`), so
  the text now names the release workflow's next Android build.
- **P2 notes recorded without a change** (none blocks merge):
  - **`onBriefingReview`'s `AgentCatalog.observe` caveat is display-invisible.** Both display
    paths join on `seq == row.seq` and read through `AgentMark.current`, so the reconciliation
    `observe` runs is the one the lifecycle `observe` runs anyway, and the tap's own write is
    `AgentCatalog.mark` for that one row. `observe` stays because without it
    `AgentCatalog.mark` would silently refuse a stale stored row (`current.seq != row.seq`).
    An optional future improvement is to call `observe` only when the stored row's status or
    sequence no longer matches `review.row`.
  - **`SharedPreferences` read/write on the UI thread** (`AgentCatalog.observe`/`mark`) matches
    the pre-existing Home mark path; no new thread or disk behaviour is introduced here.
  - **`MainActivity.kt` is about 1,250 lines** (1,253 when reviewed, 1,252 at this tip).
    Kotlin is not counted by `scripts/check-file-size.sh`; splitting `MainActivity` by
    responsibility remains a forward seam, not part of B6K.
  - **Tests and evidence** were approved by the reviewers.

What ran this round (verbatim, from the worktree after the edits):

```text
$ git diff --check
exit=0

$ # delimiter balance over the 11 changed .kt files on origin/main (strings and comments stripped)
BriefingDetail.kt balanced
BriefingDetailView.kt balanced
BriefingReview.kt balanced
BriefingRosterItems.kt balanced
BriefingRosterScreen.kt balanced
BriefingRosterView.kt balanced
MainActivity.kt balanced
BriefingDetailScreenTest.kt balanced
BriefingDetailTest.kt balanced
BriefingReviewTest.kt balanced
BriefingRosterScreenTest.kt balanced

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
Ran 12 tests in 0.020s

OK
python3 scripts/check-conventions.py
cargo fmt --all -- --check
exit=0
```

`node --check` on the mockup script was not re-run because the mockup HTML was not changed
this round; the published page is still `spaceport-briefing-b6k` version 1.
