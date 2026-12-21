# Briefing C2K: Android row and detail Terminal shortcuts (#763)

Issue [#763](https://github.com/2389-research/spaceport/issues/763), card `g763`
("Briefing C2K — Android Views · Wire row and detail shortcuts to existing native
terminal navigation"), part of [#711](https://github.com/2389-research/spaceport/issues/711).
Base `e2ca0dda82` (`origin/main` when the branch was cut and fetched); branch
`feat/763-briefing-c2k`; worktree
`/Users/clint/code/spaceport/.worktrees/763-briefing-c2k`. Android/Kotlin only:
`mobile/apple/` and `mobile/rust/` are not touched.

This change adds a hardware-keyboard Terminal shortcut to the Android Briefing roster and
detail screens and wires both to the existing native terminal navigation. **Control+Enter**
on the roster asks for the focused row's existing terminal (by the row's own stable key), or
the selected row's when no row holds focus; on the detail it asks for the row the detail
shows. Both paths go through the same route revalidation the Terminal controls already use
(`BriefingRosterScreen.openTerminal` / new `openTerminalFor` → `BriefingVisit.openTerminal` →
`BriefingRoute.validate`), and only a ready answer hands the existing walk its row for
`open(host, row)` — the ordinary interactive TUI in the retained session. A missing or stale
pane stays in Briefing and shows the existing `terminalWithheld(reason)` wording. No preview,
summary overlay, replacement session, generated shell input or automatic replay is added; each
roster row stays one accessibility stop.

## Mockup

Published interactive page (self-contained, synthetic data only):

<https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2k/>

Slug `spaceport-briefing-c2k`, version 1, `kind: page`, `visibility: everyone`,
`comments: on`. The page shows before (main / B6K: Terminal controls only, no keyboard
shortcut, focus lost on redraw) and after (roster and detail answer Control+Enter) at phone
and tablet widths, drawn with the Android palette, spacing and 48 dp touch targets. It is
interactive and switches through:

- **Fresh roster · duplicate names · placed**: two `Mira` rows stay two sessions; focusing the
  first and pressing Ctrl+Enter asks for `pane-1` in `tab-1`, focusing the second asks for
  `pane-2` in `tab-2`; Enter alone opens the focused row's detail; the detail shortcut asks
  for the row the detail shows.
- **Connection ended · kept report**: rows and detail state `Last report 14 minutes ago`;
  Ctrl+Enter withholds with `Terminal needs an active, verified connection.` and stays in
  Briefing.
- **Pane not placed in one tab and workspace**: the row keeps its facts and Ctrl+Enter
  withholds with `This pane is not in exactly one tab and workspace.`
- **Reconnected · stale row**: the detail keeps the choice it was opened with and states
  `Your choice does not match the latest reading. Choose the session again from the list.`;
  Ctrl+Enter withholds with `This row was read on another connection. Choose the session again
  from the list.` and the new generation marks no row.
- **Row no longer in the reading**: Ctrl+Enter withholds with `This session has no pane in the
  latest reading.` and leaves the selection as it stood.
- **Second shortcut while a visit is in hand**: the mock reports no change
  (`AlreadyVisiting`); the first visit keeps its own row, destination and place.

The page also shows the shortcut affordance (the `Ctrl+Enter` keycap beside the roster bar
Terminal control and the detail's Terminal target, with the control's name carrying
`Shortcut: Control plus Enter`), the exact terminal target focused by `open(host, row)` (the
existing interactive TUI, with no preview or replay), the refusal wording staying in Briefing,
one accessibility stop per row preserved, and what is not in this change (C4K/#766 return, no
native device captures).

Read back after publishing:

```text
$ curl -fsS -o /tmp/c2k-readback.html -w "%{http_code} %{size_download}\n" https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2k/
200 58685

$ grep -c "Ctrl+Enter" /tmp/c2k-readback.html
17

$ grep -c "One stop per row, preserved" /tmp/c2k-readback.html
1

$ artifact get spaceport-briefing-c2k | python3 -c "import json,sys; d=json.load(sys.stdin); print(json.dumps({k:d.get(k) for k in ['slug','title','owner','visibility','kind','url','version','published']}, indent=2))"
{
  "slug": "spaceport-briefing-c2k",
  "title": "#763 \u00b7 Briefing C2K \u2014 Android row and detail Terminal shortcuts",
  "owner": "clint@2389.ai",
  "visibility": "everyone",
  "kind": "page",
  "url": "https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2k/",
  "version": 1,
  "published": false
}
```

The inline script passed `node --check` before upload (see checks below). On this host
`published` is the open-internet flag, not whether the upload succeeded: the artifact host
offers a page to a public listener only after `PATCH /api/v1/artifacts/<slug>` with
`{"published": true}`, and `published: false` means the page answers on the tailnet at the URL
above and nowhere else. The `curl` readback above returned 200 from the tailnet, so the page is
live at that URL; the flag is not a draft marker.

## What changed

New files:

- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingShortcut.kt`: the pure
  hardware-keyboard shortcut rule and its routing, with no Android types.
  - `BRIEFING_TERMINAL_SHORTCUT = "Ctrl+Enter"` and
    `BRIEFING_TERMINAL_SHORTCUT_SPOKEN = "Control plus Enter"`: the keycap and its spoken
    form.
  - `BriefingKeypress(enter, ctrl, alt, shift, meta)`: one hardware key press as a pure value,
    so unit tests build it directly and no `KeyEvent` is needed.
  - `briefingTerminalShortcut(press)`: true only for Enter with Control and no other
    modifier; Enter alone stays the focused control's activation and no terminal key is read
    (no Briefing screen answers while the terminal is showing).
  - `briefingTerminalSpeech(name)`: the agent-specific Terminal name with the chord appended
    (`Open the existing terminal for Mira. Shortcut: Control plus Enter.`).
  - `BriefingShortcutAnswer` (`Passed`, `Requested(choice)`): whether the press was the
    shortcut, and the same `BriefingTerminalChoice` the Terminal controls get.
  - `briefingRosterShortcut(...)`: passes a held repeat and non-shortcut presses through;
    otherwise asks `openTerminalFor` for the focused row's `RosterKey`, or `openTerminal` for
    the selected row when no row holds focus.
  - `briefingDetailShortcut(...)`: passes when no detail is open; otherwise asks
    `openTerminal` for the detail's row.
- `mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingShortcutTest.kt`: 7 JVM unit
  tests (listed below) with synthetic projections and no daemon, host, clock, Android context
  or device.

Wired files:

- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingRosterScreen.kt`:
  `openTerminalFor(key, host, view, generation, position)` adds the roster row shortcut's
  request. It refuses before any drawing (`drawnIn == null` → `Withheld(ABSENT)`), binds the
  pressed row by its `RosterKey` through the same `BriefingVisit.select` a tap uses **without
  opening its detail**, then asks the same `openTerminal` the Terminal controls ask, so the
  route is validated again against the current projection and generation. A ready answer
  carries the existing `briefingTerminalRow` walk row for the exact pane; a refused, absent,
  duplicated or other-generation row answers the existing refusal.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/MainActivity.kt`:
  - `dispatchKeyEvent(event)` answers Control+Enter before the focused control sees it, only
    while `page` is `"briefing"` or `"briefing-detail"` and `phone.briefing != null`. On the
    roster it reads the focused row's `RosterKey` from `currentFocus` when a row holds focus
    (its `parent === briefingRoster`), otherwise null for the selected row; on the detail it
    uses the detail's selection. A held repeat is consumed and changes nothing; the key-up is
    consumed too so no stray click follows a refusal. Every other key, and every key on Home
    or the terminal, stays with the focused view.
  - `briefingKeypress(event)` maps Android's `KeyEvent` (ACTION_DOWN/ACTION_UP, main or
    numeric Enter, Ctrl/Alt/Shift/Meta) to the pure `BriefingKeypress`.
  - `answerBriefingTerminal(host, choice)` factors the existing answer: `Ready` calls
    `open(host, choice.row)` (the existing walk; the retained `SessionController` is reused,
    so no second connection), `Withheld` toasts `terminalWithheld(choice.reason)` and stays in
    Briefing, `NothingChosen` and `AlreadyVisiting` change nothing. `openBriefingTerminal()`
    now uses the same helper.
  - `drawBriefing` adds the `Ctrl+Enter` keycap beside the bar Terminal control and sets the
    Terminal `contentDescription` with `briefingTerminalSpeech(...)`.
- `mobile/android/app/src/main/java/ai/spaceport/mobile/BriefingDetailView.kt`: the Terminal
  item draws its button and the `Ctrl+Enter` keycap on one line and names its session through
  `briefingTerminalSpeech(item.name)` (the keycap is not an accessibility stop).
- `mobile/android/app/src/main/java/ai/spaceport/mobile/PhoneUi.kt`: `shortcutKeycap(label)`
  draws the small muted keycap TextView with
  `IMPORTANT_FOR_ACCESSIBILITY_NO`, so the chord is visible without being read twice.
- `mobile/README.md`: the Android Briefing paragraph states Control+Enter on the roster and
  detail and the `Ctrl+Enter` keycap; the iOS paragraph is untouched.

Not touched: `mobile/apple/` (C2I #762), `mobile/rust/`, any crate under `crates/`, the shared
fixture `mobile/rust/tests/fixtures/briefing-roster.json`, the androidTest
`BriefingRosterRowsTest.kt` (its 3-argument `BriefingRosterView` construction and row assertions
still hold), the board and claim records, and any other slice's files.

## How the shortcut opens the exact existing terminal

- The chord is Control+Enter with no other modifier. Enter alone still opens the focused
  roster row's detail or activates the focused button; the shortcut never shadows it.
- On the roster, the row the keyboard focused is found from the focused view's `RosterKey`
  tag (already set by B5K/B6K). `openTerminalFor` binds it through `BriefingVisit.select`,
  then `BriefingRosterScreen.openTerminal` asks `BriefingVisit.openTerminal` →
  `BriefingRoute.validate` again, and `briefingTerminalRow` builds the same `AgentRow` from
  `AgentBoard.rows` an agent visit uses. The row is thus selected by its stable key; two
  `Mira` rows stay two sessions and never resolve to a same-named neighbour.
- On the detail, `briefingDetailShortcut` asks the same `openTerminal` the detail's Terminal
  target asks, for the row the detail shows; a detail opened from another generation keeps its
  choice and withholds `OTHER_GENERATION`.
- A ready answer hands `open(host, terminal.row)` the existing walk. `openNow` reuses the
  retained `SessionController` for that host and only calls `goTo(pane)`; it does not open a
  second connection or a replacement session, and nothing is focused, resized, attached or
  sent while reading the roster or detail.
- A withheld answer leaves the page in Briefing and toasts the existing
  `terminalWithheld(reason)` words. A press with no chosen/focused row answers
  `NothingChosen` and changes nothing; a second press while a visit is in hand answers
  `AlreadyVisiting` and changes nothing.
- One accessibility stop per row is preserved: no view or accessibility action is added to a
  row; the keycap is hidden from accessibility and the Terminal controls' own names state the
  chord once.

## Deterministic regression tests added

`mobile/android/app/src/test/java/ai/spaceport/mobile/BriefingShortcutTest.kt` (7 JVM unit
tests; synthetic projections only):

- `theShortcutIsControlEnterWithNoOtherModifier` — only Control+Enter (with no Shift, Alt or
  Meta) matches; Enter alone, Ctrl alone and modified chords do not; a held repeat and a
  detail shortcut with no detail open both answer `Passed`.
- `theRosterShortcutOpensTheFocusedRowsExactPaneByItsStableKey` — two same-named `Mira` rows
  in their own tabs each answer `Ready` for their own exact pane, workspace, tab and boot; the
  returned row is the existing `AgentBoard.rows` row; the pressed row is selected and no
  detail opens.
- `theDetailShortcutOpensTheDetailRowsExactPane` — the detail shortcut answers `Ready` for the
  row the detail shows, matching the route anchor and the detail's own Terminal item; the
  detail selection stays as it was.
- `withNoFocusedRowTheRosterShortcutUsesTheSelectedRow` — a visit seeded from a Home row opens
  that selected row's exact pane with no focused row; an empty roster answers `NothingChosen`.
- `aMissingOrStalePaneStaysInBriefingWithTheExistingWords` — every refusal (`OFFLINE`,
  `OTHER_CONNECTION`, `OTHER_BOOT`, `AMBIGUOUS`, `ABSENT`, `UNPLACED`, and a roster or detail
  `OTHER_GENERATION`) returns `Withheld` with the exact existing `terminalWithheld` wording,
  opens no detail, keeps a stale detail's choice, and leaves the selection as it stood where
  the row was not bound.
- `aSecondShortcutWhileAVisitIsInHandChangesNothing` — a second roster or detail shortcut after
  a ready answer answers `AlreadyVisiting`; the visit keeps the first row.
- `theTerminalSpeechNamesItsAgentAndTheShortcut` — the keycap constant, spoken chord and
  agent-specific Terminal name are the expected strings.

The existing `BriefingDetailScreenTest`, `BriefingDetailTest`, `BriefingReviewTest`,
`BriefingRosterItemsTest`, `BriefingRosterListTest`, `BriefingRosterScreenTest`,
`BriefingRosterTest`, `BriefingRouteTest`, `BriefingVisitTest`, `ViewRosterTest` and
`VisitEntryTest` cases are untouched and keep every assertion.

## Reproducible checks run

Run from `/Users/clint/code/spaceport/.worktrees/763-briefing-c2k` on macOS, base
`e2ca0dda82` (`origin/main`; `git fetch origin` reported no move).

```text
$ git fetch origin
$ git rev-parse HEAD origin/main
e2ca0dda828258a1e5e27bf81b741faccce233a4
e2ca0dda828258a1e5e27bf81b741faccce233a4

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
Ran 12 tests in 0.057s

OK
python3 scripts/check-conventions.py
cargo fmt --all -- --check
exit=0
```

Static checks over the changed and new Kotlin and the mockup script (what was possible
without a Kotlin compiler):

- Delimiter balance (`{}`, `()`, `[]`) over the changed and new Kotlin files, with strings
  and comments stripped:

  ```text
  BriefingDetailView.kt balanced
  BriefingRosterScreen.kt balanced
  BriefingShortcut.kt balanced
  MainActivity.kt balanced
  PhoneUi.kt balanced
  BriefingShortcutTest.kt balanced
  ```

- `node --check` on the mockup's inline `<script>`: `node-check-exit=0`.
- Headless Chrome smoke check of the published mockup's HTML interactivity (the same
  `file://` page uploaded to the artifact host; a synthetic DOM check, not device evidence):

  ```text
  PASS initial rows drawn on both widths
  PASS before detail carries no keycap
  PASS duplicate names: focus pane-2 and Ctrl+Enter opens pane-2
  PASS second shortcut while a visit is in hand changes nothing
  PASS reset returns to roster and hides terminal
  PASS offline fixture withholds with existing words
  PASS unplaced Ellis withholds with existing words
  PASS reconnected detail keeps choice and withholds OTHER_GENERATION
  PASS absent row stays and withholds ABSENT
  PASS fresh detail Enter opens detail and Ctrl+Enter opens pane-2
  PASS plain Enter does nothing to the terminal shortcut
  checks=11 failed=0
  mockup-check-exit=0
  ```
- Whole-file review of the new Kotlin against the existing component APIs (`BriefingVisit`,
  `BriefingRosterScreen`, `BriefingRoute`, `AgentBoard.rows`, `AgentRow`, `BriefingDetail`,
  `PhoneUi`) and the instrumented `BriefingRosterRowsTest` construction still compiling
  against the unchanged `BriefingRosterView` constructor and row structure.
- Spec link check over `docs/spaceport` (including this evidence file's links):

  ```text
  $ cd docs/spaceport && python3 tools/spec.py check --skip-schema
  ...
    "local_file_links_checked": 658,
    "schema_validation": "not_run",
  exit=0
  ```

The Kotlin sources were **not compiled**: this machine has no Android SDK and no Java runtime,
so Gradle, the Kotlin compiler and the JVM unit tests could not run. See "Not run".

## Failure cases found

No product defect in the existing Briefing components was found for this scope. The tests pin
the cases the shortcut must refuse rather than substitute:

- A non-shortcut press (Enter alone, Ctrl alone, Ctrl+Shift+Enter, Ctrl+Alt+Enter,
  Ctrl+Meta+Enter) is passed to the focused control; a held repeat is consumed and changes
  nothing.
- A missing/absent row, a session listed twice, another connection generation, another host,
  another daemon boot, a kept report of an ended connection and a pane no tab/workspace places
  each withhold the terminal with the existing words and stay in Briefing; no substitute pane
  is focused and no detail opens.
- Two rows named alike open their own exact panes by their stable keys; neither opens the
  neighbour.
- A second shortcut while a visit is in hand changes nothing; a shortcut with no chosen or
  focused row answers `NothingChosen`.
- A reconnect between drawing and the shortcut keeps the screen where it was and withholds
  `OTHER_GENERATION`; an open detail keeps the choice it was opened with.
- Every key on Home or the terminal is not intercepted; only the Briefing roster and detail
  pages answer Control+Enter.

Environment failure, not a product defect:

- **No Android SDK and no JDK 17/21/24 runtime on this machine.** `ANDROID_HOME` and
  `ANDROID_SDK_ROOT` are unset and `mobile/android/local.properties` is absent, so there is no
  Android platform to compile against. `/usr/bin/java` reports "Unable to locate a Java
  Runtime."; Homebrew has openjdk 11, 25 and 27, but Gradle 8.14.8 rejects 25.0.5.1 and
  27.0.1.1 ("What went wrong: 27.0.1.1" / "25.0.5.1") and the Android Gradle plugin requires
  Java 17 (11 is refused). The Kotlin was not compiled and the JVM unit tests were not
  executed.

## Not run

- Gradle/Kotlin build and JVM unit tests:

  Blocked by the missing JDK 17+/24 and Android SDK above. On a machine with JDK 17 and the
  Android SDK: `./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest
  :app:assembleDebug`, or `./mobile/build-android`. There is no CI job for the Android JVM
  unit tests.

  Exact wrapper failure outputs:

  ```text
  $ ./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest
  The operation couldn’t be completed. Unable to locate a Java Runtime.
  Please visit http://www.java.com for information on installing Java.

  gradle-exit=1

  $ JAVA_HOME=/opt/homebrew/opt/openjdk@27 ./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest
  FAILURE: Build failed with an exception.

  * What went wrong:
  27.0.1.1

  BUILD FAILED in 23s
  exit=1

  $ JAVA_HOME=/opt/homebrew/opt/openjdk@25 ./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest
  FAILURE: Build failed with an exception.

  * What went wrong:
  25.0.5.1

  BUILD FAILED in 2s
  exit=1

  $ JAVA_HOME=/opt/homebrew/opt/openjdk@11 ./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest
  FAILURE: Build failed with an exception.

  * Where:
  Build file '/Users/clint/code/spaceport/.worktrees/763-briefing-c2k/mobile/android/app/build.gradle.kts' line: 8

  * What went wrong:
  An exception occurred applying plugin request [id: 'com.android.application']
  > Failed to apply plugin 'com.android.internal.application'.
     > Android Gradle plugin requires Java 17 to run. You are currently using Java 11.
  exit=1
  ```
- Android instrumented tests (`BriefingRosterRowsTest`, `PagesTest`) and any Activity-level
  check of the hardware keyboard shortcut on a device or emulator.
- Native before/after device captures: no Android build could be installed, so the mockup's
  frames are component drawings, not screenshots. The optional
  `fixture-briefing-roster-rows.png` capture from `BriefingRosterRowsTest` was not re-run.
- TalkBack announcements, large text size, on-device hardware keyboard navigation and
  tablet/fold layouts.
- A live SSH session through the Briefing roster/detail, including the shortcut's `open(host,
  row)` walk and the retained session at the terminal.
- `mobile/apple/` (C2I #762), `mobile/rust/`, desktop GPUI, Windows, and full `just ci`
  (deferred to their owners and CI).
- The shared fixture runner (`python3 scripts/test_briefing_fixtures.py`) was not re-run
  because `docs/briefing-fixtures/` and `mobile/rust/tests/fixtures/briefing-roster.json` did
  not change.

## Limits

- The Kotlin is uncompiled here, so a compile error or a type mismatch in the new files or in
  the `MainActivity.dispatchKeyEvent` wiring would surface only on a machine with the JDK and
  Android SDK or in the release workflow's next Android build: there is no PR Android CI job,
  and `.github/workflows/android-release.yml:99` (`:app:assembleRelease :app:bundleRelease`)
  is the only CI build of the app. The static checks and whole-file review above are the
  evidence available on this machine.
- `MainActivity.dispatchKeyEvent`'s Android `KeyEvent` mapping and focus lookup are Android-only
  and are not exercised by a JVM unit test; the pure chord rule and every route answer are
  tested in `BriefingShortcutTest`, and the Activity wiring was reviewed statically. No device
  or emulator run proved the hardware key delivery.
- The shortcut is a new Android-only chord (Control+Enter). It is presented in the UI by the
  `Ctrl+Enter` keycap and in the Terminal control's accessibility name; no settings screen or
  remapping is added, and the desktop/Apple clients keep their own keyboard paths.
- Returning from Terminal to the roster/detail (C4K / #766) is not in this slice: Terminal
  still opens the existing walk, which replaces the Briefing visit as before.
- The mockup's frames are synthetic component drawings at phone and tablet widths, not native
  device captures.

## Links

- Issue #763: <https://github.com/2389-research/spaceport/issues/763>
- Mockup: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-c2k/>
- Prior Android detail evidence (`briefing-b6k.md`):
  [`briefing-b6k.md`](briefing-b6k.md)
- Prior Android roster evidence (`briefing-b5k.md`):
  [`briefing-b5k.md`](briefing-b5k.md)
- Release plan: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/>
- Issue matrix: <https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-issues/>
