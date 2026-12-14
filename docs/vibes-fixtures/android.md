# Android: the agent row and its state text

Part of [#641](https://github.com/2389-research/spaceport/issues/641), the Android leg of the
fixture set in [`agent-status.json`](agent-status.json). The [set's contract](README.md) records
what each client should say about ten synthetic agents. This file records what Android's own
source does with those same ten cases, which callers reach an unbranded row, and the next check
that would turn the reading into an observation.

Read it as an audit of one function, `PhoneUi.row`, and of the five call sites that pass agent
state to it. Nothing here was seen on a device. No build, emulator, `adb`, TalkBack pass, font
scale, rotation, theme or right-to-left layout was exercised, and the sections below say so
where they apply.

## Revision

- Audited commit: `d8a1ad2fa2` on branch `vibes/641`
  (`chore(vibes): include reviewed controls from the parent branch`).
- The request named `835db8f523`. It is **not** an ancestor of `main` (`dafe6084d75d`) or of
  this commit, so the two trees were compared directly:
  `git diff --stat 835db8f523 HEAD -- mobile/android/` differs in one file,
  `SessionController.kt` (2 added, 4 removed). The row sources are byte-identical at both
  revisions — `PhoneUi.kt` `319db77ebb88`, `AgentPicker.kt` `ea98a7029ad8`,
  `AgentBoard.kt` `3d66ef848b7c`, `PaneMapView.kt` `f8eff8ac814d` — so the audit below holds for
  either base.

## What was run

| Command | Result |
|---|---|
| `python3 scripts/test_vibes_fixtures.py` | exit 0. Ten cases accepted, fifteen malformed examples refused, one row per case printed |
| `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_vibes_fixtures -v` | 16 tests |

Both are offline: no build, no daemon, no device, no network. They prove that the fixture's
`android_state_text` still matches the two strings in `PhoneUi.kt` and that the set still covers
every state. They do **not** prove that a view exposes that text, and they say nothing about
TalkBack.

A third check was run ad hoc to derive each case's node text from the fixture's own `view`
fields, exactly as `AgentPicker.kt` and `PhoneUi.kt` compose it. It read the fixture and those
sources, and wrote nothing; its output is the "actual" column below.

## The row `PhoneUi.row` builds

`PhoneUi.kt:73-139`. One focusable, clickable `LinearLayout` holding up to four direct children,
two of them text views inside a column:

| Node | Text | `contentDescription` | Accessibility flags | Source |
|---|---|---|---|---|
| Row (`LinearLayout`, horizontal) | none | none | `isFocusable = true`, click listener, optional long-click | `PhoneUi.kt:75-95` |
| Status dot (plain `View`, 7 dp) | — | — | none set | `PhoneUi.kt:97-108` |
| Brand badge (22 dp) | none (`ImageView`, or one uppercase letter) | — | `IMPORTANT_FOR_ACCESSIBILITY_NO` | `PhoneUi.kt:109-117` |
| Title `TextView` (17 sp bold) | the row's `title` | none | none; `maxLines = 2`, `ellipsize = END` | `PhoneUi.kt:119-124` |
| Description `TextView` (13 sp muted) | `detail`, or `detail · state` | none | `id = android.R.id.text2`; `maxLines = 2` | `PhoneUi.kt:125-129` |
| Chevron `TextView` | `›` | — | `IMPORTANT_FOR_ACCESSIBILITY_NO` | `PhoneUi.kt:131-135` |

Three facts follow from that block, all read from the source rather than observed:

1. The row itself carries no text and no `contentDescription`. Its meaning lives entirely in two
   child `TextView`s, so what a screen reader announces depends on TalkBack merging a focusable
   unlabeled container with its children.
2. The dot is `status != null` — and callers pass `row.status`, a non-null `String`, so the dot
   is drawn even for the empty status. Its only cue is colour: `working` → `121,175,255`,
   `blocked` → accent `255,153,194`, **everything else** → muted `182,177,188`
   (`PhoneUi.kt:97-105`). Three statuses and the empty status share that third colour.
3. The state word is gated on `brand?.name == null` (`PhoneUi.kt:125-128`). A row with a brand
   name appends one word; a row without one shows the caller's `detail` alone.

Measured from those constants (not from a rendered pixel, and not composited through alpha):
title ink on the row panel is 13.5:1, the muted description text 7.3:1, the working dot 6.9:1
and the blocked dot 7.7:1. This is arithmetic over four literals, not a contrast measurement of
the shipped screen.

## Where Android's state word comes from

`PhoneUi.kt:125-128` is the whole rule:

```kotlin
val description = if (brand?.name == null) detail else {
    val state = if (brand.status == "blocked") "Waiting for you" else brand.status.replaceFirstChar { it.uppercase() }
    listOf(detail, state).filter(String::isNotBlank).joinToString(" · ")
}
```

`scripts/test_vibes_fixtures.py` reads the blocked phrase out of that line
(`android_blocked_phrase`) and derives every other case as the capitalized status, so
`android_state_text` cannot drift from this function without failing the check.

The same blocked agent is named four ways across this client and the desktop fixture:

| Surface | Word for `blocked` | Source |
|---|---|---|
| Row description | `Waiting for you` | `PhoneUi.kt:126` |
| Group heading above the row | `Waiting for you` | `AgentBoard.kt:88` |
| Pane map tile in the same dialog | `Needs you` | `PaneMapView.kt:41-43` |
| Home widget count | `N waiting for you` | `AgentStatusWidget.kt:42` |
| Desktop fixture word for the same case | the agent's own phrase, `Waiting on a review answer` | `agent-status.json`, case `blocked` |

Android cannot show the agent's own phrase at all: `MobilePane`
(`mobile/rust/src/projection.rs:96-113`) carries `status` as a lowercase `String` and no
`state_labels`. That is why the fixture's `blocked` case has `state_word` =
`Waiting on a review answer` (desktop) and `android_state_text` = `Waiting for you`, and why
the checker accepts both. Which phrase ships is a product decision for #641, not something this
audit settles.

## Callers audited

Every agent row is drawn by one helper, `pane(row)` (`AgentPicker.kt:148-156`), which four
places in `AgentPicker` call; `MainActivity` draws its own version of the same row with a
longer detail line. The
workspace list uses a second `ui.row` call that passes no status, and the pane map names a
state in a tile instead. "Unbranded" below means `brand.name == null`, i.e. a pane with **no
agent projection**; it does not mean "no artwork" (see the `unbranded` case note further down).

| Caller or path | Source | Brand passed | Status passed | Can the name be null here? | State text |
|---|---|---|---|---|---|
| Agents list | `AgentPicker.kt:198-200` | `brand = row` | `row.status` | No — `AgentBoard.groups` keeps only `name != null` (`AgentBoard.kt:161`) | word always appended |
| Agents list, "Other panes" search hits | `AgentPicker.kt:202-207` | `brand = row` | `row.status` | **Yes** — `rows.filter { it.name == null }` | `detail` only; grey dot |
| Browse search hits | `AgentPicker.kt:211-214` | `brand = row` | `row.status` | **Yes** — `AgentBoard.search(rows, term)` is unfiltered | `detail` only; grey dot |
| Browse tab list | `AgentPicker.kt:229-235` | `brand = row` | `row.status` | **Yes** — `rows.filter { it.tab == tab.id }` is unfiltered | `detail` only; grey dot |
| Browse workspace row | `AgentPicker.kt:218-227` | none | **not passed** (`null`) | title is a workspace label; status never read | no dot, no word |
| Home board row | `MainActivity.kt:392-403` | `brand = row` | `row.status` | No — `AgentCatalog.observe` keeps only `name != null` (`AgentCatalog.kt:79`) | word always appended |
| Pane map tile | `PaneMapView.kt:41-59` | n/a | `view.panes[].status` | tile text uses `agentName ?: label` | `Needs you` / `Working` / `Idle` in text **and** `contentDescription` |

Two consequences worth naming before anyone opens a device:

- `MobileWorkspace.status` and `MobileTab.status` are carried by the projection
  (`projection.rs:710-727`) and reach no row. No workspace or tab row carries a status word;
  named agent rows still include their own state in browse mode. The `This tab` map also
  uses the pane’s status (`PaneMapView.kt:41`), not the tab’s. The map appears only when
  the search box is blank (`AgentPicker.kt:139`).
- The unbranded row is reachable only through the three search and browse paths above. The
  Agents list and Home hide it, so a fixture-driven test that only opens the default list would
  never exercise the `brand?.name == null` branch.

## Expected and actual, case by case

"Expected" is the fixture's `android_state_text` and `agent_rows`. "Actual" is the description
node composed from the case's own `view` fields (`path · observationLabel · state`), using the
same expressions as the callers. Workspace and tab labels are the fixtures' own
`Fixture Workspace` and `main`; every fixture pane's label equals its agent name, so `path`
leaves the repeated name out (`AgentBoard.kt:63-67`).

| Case | Expected state text | Actual: title node | Actual: description node | Drawn in Agents list / Home | Evidence |
|---|---|---|---|---|---|
| `working` | `Working` | `Fixture Builder` | `Fixture Workspace › main · Seen just now · Working` | yes | source + checker |
| `blocked` | `Waiting for you` | `Fixture Reviewer` | `Fixture Workspace › main · Seen just now · Waiting for you` | yes | source + checker |
| `done` | `Done` | `Fixture Packager` | `Fixture Workspace › main · Seen just now · Done` | yes | source + checker |
| `idle` | `Idle` | `Fixture Scribe` | `Fixture Workspace › main · Seen just now · Idle` | yes | source + checker |
| `unknown` | `Unknown` | `Fixture Muse` | `Fixture Workspace › main · Seen just now · Unknown` | yes | source + checker |
| `stale` | `Working` | `Fixture Builder` | `Fixture Workspace › main · Seen ⟨relative span⟩ · Working` | yes | source + checker |
| `unbranded` | `Working` | `Fixture Handbuilt` | `Fixture Workspace › main · Seen just now · Working` | yes | source + checker |
| `offline` | `null` | — | — | no rows: `rosterObservedAtMs` is null, so `AgentBoard.rows` returns empty (`AgentBoard.kt:102`) | source + checker |
| `missing-state` | `null` | `fixture-pane-2` | `Fixture Workspace › main · Seen just now` — no state word, muted dot | no in the list; **one row** in browse tab mode and in a shell search | source + checker |
| `long-right-to-left-name` | `Working` | the Arabic name, unchanged | `Fixture Workspace › main · Seen just now · Working` | yes | source + checker |

`Seen just now` is `observationLabel` for a roster observed under a minute ago
(`AgentBoard.kt:224-228`). The `stale` case reads 10 000 000 ms late, so
`DateUtils.getRelativeTimeSpanString` produces a phrase that changes with the device clock;
assert `contains`, never whole-string equality.

Expected and actual agree for all ten cases: every row that is drawn carries the fixture's word,
and the two cases whose word is `null` draw none. That is a statement about source text only:
no `AccessibilityNodeInfo` was read, so whether those strings arrive as one node, two nodes, or
are merged into a row name is unverified.

Two combinations the row's signature allows cannot be reached from the daemon at all, so no
device check should chase them; both would need synthetic input:

- **Name present, status empty.** `MobilePane.status` is `""` only when the pane has no agent
  (`projection.rs:785-795`), and in that same case `agent_name` is `None`. So `""` status with a
  name is unreachable from the daemon.
- **Name empty, status present.** `agent_name` is `text::agent_name(agent)` (`projection.rs:757`)
  and that function never returns blank — it trims and falls back to the word `agent`
  (`crates/spaceport-client/src/text.rs:8-15`). So `brand?.name` is non-null exactly when the
  pane has an agent, and the "state word without a name" gap cannot be produced by real data.
  It is a property of the signature, not a live failure.

One name needs care. The `unbranded` case has **no brand artwork** — identity `fixture-custom`
misses `agentBrandResources`, so `PhoneUi` falls back to one uppercase letter from the name
(`PhoneUi.kt:109-117`). Its `agent_name` is still `Fixture Handbuilt`, so the row is branded in
`PhoneUi`'s sense and does append `Working`. The fixture says so: `android_state_text` is
`Working`, not null. Two opposite meanings of "unbranded" would produce two opposite expectations
here, and only the artwork sense appears in the set.

## What the reading shows, and what it does not

Each item below is reproducible by reading the cited lines. None is a defect claim; none was
observed on a device.

1. **The dot has three colours for five statuses and the empty status.** `working`, `blocked`,
   `done`, `idle`, `unknown` and `""` map onto those three, and the dot has no
   `contentDescription`. The state word is the only non-colour cue, and only when a brand name
   exists.
2. **An unlabeled focusable container.** The row is focusable and clickable with `text == null`
   and `contentDescription == null`. What TalkBack says is runtime behaviour.
3. **Two words for one state in one dialog.** `Waiting for you` in the row, `Needs you` on the
   tile (`PaneMapView.kt:42`). A node test that asserts either string locks that choice in, so
   decide the wording before writing the assertion.
4. **A grey dot on a row with no agent.** `status` is passed as `row.status`, so the empty
   status still draws a dot; the row shows no word and no badge. Reachable only through browse
   mode and the two search-results paths, never in the Agents list or Home.
5. **The tile is the one place with a spoken state.** `PaneMapView` sets both `text` and
   `contentDescription`, and the description names the pane label, the state and the selection
   (`PaneMapView.kt:49-59`).
6. **Clipping is invisible to a node test.** Title and description use `maxLines = 2` with end
   ellipsis. `AccessibilityNodeInfo.text` reports the full string, so a long name that is drawn
   truncated still reads complete to a screen reader. Only a render shows the difference.
7. **Rows are rebuilt per draw.** `AgentPicker.draw()` calls `body.removeAllViews()`
   (`AgentPicker.kt:137`) on every keystroke and roster change, and rebuilds every row. Whether
   TalkBack focus survives that redraw is unverified, and it is the first thing the manual pass
   below should test.
8. **The clock is read inline.** Both callers use `System.currentTimeMillis()` for
   `observationLabel` (`AgentPicker.kt:152,197`, `MainActivity.kt:329,379`), so exact description
   text is nondeterministic for any test that builds these rows.

Out of scope here: the home-screen widget (`AgentStatusWidget.kt`) and launcher shortcuts. Both
count or name agents, neither draws a row, and the fixture set covers rows.

## The next check

Five steps, cheapest first. Only the first two ran.

**A. Fixture and checker — runs today, no build** (`passed`)

```sh
python3 scripts/test_vibes_fixtures.py                     # 10 cases, 15 refusals, exit 0
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_vibes_fixtures -v
```

Expected: exit 0 and `OK`. Fails with `android-text-mismatch` if `PhoneUi.kt:126`'s blocked
phrase or the capitalization changes.

**B. Compare the two Android files at the revision under review** (`passed`)

```sh
git diff --stat 835db8f523 HEAD -- mobile/android/
git rev-parse HEAD:mobile/android/app/src/main/java/ai/spaceport/mobile/PhoneUi.kt
```

Expected: no change to `PhoneUi.kt`, `AgentPicker.kt`, `AgentBoard.kt`, `PaneMapView.kt`. A
change there invalidates the "actual" column above and needs a fresh reading of the same cases.

**C. JVM tests — needs the Android toolchain, no device** (`not run`)

```sh
./mobile/android/gradlew -p mobile/android :app:testDebugUnitTest --tests '*AgentSearchTest' --tests '*PaneMapTest'
```

Expected: the existing unit tests still pass. This proves build health only; neither test reads
a row's description. `preBuild` depends on `buildMobileNative` (`build.gradle.kts:106-119`), so
this needs the NDK and a cargo build as well.

**D. One bounded instrumented test — needs a device or emulator** (`not run`)

The only device-free way to assert a real `AccessibilityNodeInfo` is Robolectric, which this app
does not depend on — `build.gradle.kts:125-127` lists `junit` alone for unit tests — so using it
would add a dependency, which this audit does not do. On a device, one test file
modelled on `AgentListSearchTest.kt` can drive `AgentPicker` with a synthetic `MobileView` per
case. Once that test exists, run it on an isolated emulator with the Android
instrumentation runner’s class filter:

```sh
./mobile/android/gradlew -p mobile/android :app:connectedDebugAndroidTest \
  -Pandroid.testInstrumentationRunnerArguments.class=ai.spaceport.mobile.AgentRowStateTextTest
```

Assertions, one per named case, all on framework nodes:

| Case | Assertion | What it would prove |
|---|---|---|
| `working` | some node's `text` contains `Working`; its nearest clickable ancestor has `text == null` and `contentDescription == null` | the word reaches the tree, and the row is the unlabeled container described above |
| `blocked` | node text contains `Waiting for you`; the same subtree contains no `Needs you` | the row says what the fixture says; the tile's wording stays separate |
| `done`, `idle`, `unknown` | node text contains `Done` / `Idle` / `Unknown` | capitalization as shipped |
| `unbranded` | node text contains `Working`, and a letter-fallback badge exists | artwork is never the only cue |
| `missing-state` | in browse mode one row exists whose `text` starts with `fixture-pane-2`; no node text equals any of `Working`/`Waiting for you`/`Done`/`Idle`/`Unknown` | the gap is `detail`-only, and it is a row, not an absent row |
| `offline` | the Agents list shows its empty message and no clickable agent row | an absent roster is not drawn as idle |
| `long-right-to-left-name` | the title node's `text` equals the full Arabic string, in logical order, with no bidi control characters | drawing never reorders or truncates the accessible name |
| any heading | on `SDK_INT >= 28`, a heading node reports `isHeading` | the API gate at `PhoneUi.kt:184` |
| the dot | no node has `contentDescription` equal to a status word | the dot is decorative; assert absence of a description, not absence of a node |

Assert with `contains` for anything that includes `observationLabel`. If exact strings are
wanted, the clock has to be injected into `AgentPicker` first, which is its own change.

**E. A TalkBack pass — needs a person, one device** (`not run`)

Record the app revision, device model, Android version, TalkBack version, font size, display
size and theme, then walk the ten cases in both the Agents list and browse mode. Record what is
actually spoken, not what the source suggests. The questions that no automated check can answer:

1. Is the focusable unlabeled row announced as one item with its children's text, or as an
   unlabeled clickable container?
2. Is `double-tap to activate` spoken, and is the long-press hint spoken on the rows that have
   one (`AgentPicker.kt:156`, `MainActivity.kt:398`; the swipe gesture rows at
   `MainActivity.kt:400` are a separate question)?
3. Do the custom actions from `markChoices` announce an actions menu on Home rows
   (`PhoneUi.kt:137`)?
4. Does the row carry its state word when focus lands on it, or only after exploring children?
5. Does focus survive a keystroke in the search box, given the full `removeAllViews()` rebuild
   (`AgentPicker.kt:137`)?
6. In browse mode, is the missing status for a workspace row noticeable next to tiles that do
   speak a state?

## Not run

| Area | Why not | What would settle it |
|---|---|---|
| Narrow and wide layouts, rotation | no device or emulator in this lane, and the app ships no size-class qualifiers such as `layout-sw600dp` | the same ten cases on a small phone portrait, a large phone landscape and a tablet |
| Font and display scaling | no device; sizes are 17 sp / 13 sp with a two-line cap, and no clamp appears in the row | the same cases at 100 %, 130 % and 200 % font scale; check the description node text against what is drawn |
| Right-to-left layout | no device; the manifest declares no `android:supportsRtl`, so layout direction stays left-to-right and only the text's own bidi applies. The swipe direction does read `layoutDirection` (`PhoneUi.kt:151`) | a right-to-left system locale with the `long-right-to-left-name` case, plus a mixed-direction path |
| Themes | no device; `PhoneUi` hardcodes five dark colours and the manifest uses `@android:style/Theme.Material.NoActionBar`, with no `values-night` | the same cases under light and dark system themes; the contrast arithmetic above is not a substitute |
| TalkBack | this lane has no device, and nothing headless speaks | step E above, with the recorded facts |
| Device or `AccessibilityNodeInfo` evidence | source-only by instruction: no `adb`, emulator or device was used | step D above |

No claim of visual, scaling, RTL, theme or screen-reader behaviour is made from this reading.

## Record

- Revision: `d8a1ad2fa2`, branch `vibes/641`. The requested base `835db8f523` is not an ancestor
  of `main`; the four row sources are identical at both revisions, so the audit covers either.
- Commands and results: the two offline commands under "What was run", plus the ad hoc derivation
  of node text from each case's `view`. All are reproduced above; nothing was written outside
  this file.
- Expected versus actual: the ten cases agree on description text. TalkBack, nodes, layout,
  scaling, RTL and themes remain unverified and are listed as not run rather than assumed.
- Rather than duplicate the fixture contract, this file links to [the set's README](README.md)
  for limits, malformed examples and the meaning of `android_state_text`.
- Visible change: none. This file adds no control, state or layout, so it needs no mockup and no
  before-and-after capture.
