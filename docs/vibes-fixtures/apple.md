# iPhone and iPad pilot: agent status

[#640](https://github.com/2389-research/spaceport/issues/640), the Apple part of
[#633](https://github.com/2389-research/spaceport/issues/633). This page prepares
the Apple pass over the ten cases in
[`agent-status.json`](agent-status.json): what a phone has to say about each
case, which check settles it, and what still needs a build, a simulator or a
person.

Nothing here was built, launched or heard. No simulator, device or daemon was
touched, and `xcodegen`, `xcodebuild`, `simctl` and SSH were not run. Every
verdict below is **not run**. The only commands run while preparing this page are
the offline fixture checker with its own tests, plus a syntax parse of the new
test file; they are named in [the record](#record).

Two things are true before anyone opens Xcode, and they decide the shape of the
pass:

1. **The words differ per surface.** The fixture's `desktop_accessible_name` is a
   desktop name. iOS says its own things, and says different things on three
   surfaces. `blocked` is the sharpest example: the fixture records the agent's
   own words, "Waiting on a review answer", and a phone never says them — the row
   says "Needs you" and sits under "Waiting for you".
2. **A name in the accessibility tree is not a VoiceOver pass.** XCTest reads the
   same tree VoiceOver reads, so a name and its part order can be asserted or
   copied out. Whether a person hears it in that order, whether the decorative
   badge is skipped, and what the rotor offers need ears.

## What #640 asks for

[`docs/vibes.md`](../vibes.md) asks for the same fixtures captured on desktop,
iPhone, iPad and Android "with long labels, increased text size, RTL and no color
cues", recording "app revision, OS, device, input method and
pass/fail/blocked/not run for each", and names two Apple inspection questions:
`AgentBadge` hides decorative artwork so "check the containing row with
VoiceOver", and `AgentRail` must be checked for VoiceOver order.

## Where a status row lives on each platform

Source reading at revision `d8a1ad2`, the revision these notes were written
against. Each one is named by symbol, because line numbers move.

| Surface | Built by | On iPhone | On iPad |
|---|---|---|---|
| Session browser row | `GoToPaneRow.sheetLabel` | yes, the Go To sheet | — |
| Session sidebar row | `GoToPaneRow.sidebarLabel` | — | yes, the expanded sidebar (`SessionLayout.sidebarWidth` needs regular width and 620 pt) |
| Agent rail | `AgentRail` | **unreachable** | yes, when typing or collapsed (`SessionLayout.sidebar` returns `.rail`) |
| Home agent row | `HomeAgentsSection` | yes | yes |

`AgentRail` is not a phone surface: the sidebar is only built for regular width
(620 pt or more, upright), so an iPhone — portrait or landscape — always gets the
sheet, never the rail. The rail is the iPad's typing-time collapse. A capture
plan that promises a rail screenshot on an iPhone cannot be fulfilled.

The badge is the same on all of them: `AgentBadge` and `AgentRowBadge` both end in
`.accessibilityHidden(true)`, so the artwork is always decorative and the row
around it carries the name. That is the thing #640 must confirm by ear rather
than by reading.

### What each surface hands the tree

Read from source at `6de7dc4c8f`; the tree itself was not inspected.

| Surface | Element shape | Label | Value |
|---|---|---|---|
| iPhone sheet row (`GoToPaneRow.sheetLabel`) | a `Button` (`GoToSheet.destinationRow`) whose label is the row; the row's own children are **not** ignored | the agent name, or "name, pane label" when the two differ | heading, location, activity word, `Here` when focused |
| iPad sidebar row (`GoToPaneRow.sidebarLabel`) | the same `Button`; the row inside it is `.accessibilityElement(children: .ignore)` | the agent name | heading, location, activity word, `Here` when focused |
| iPad rail row | a `Button` inside the rail's `children: .contain` container | name and activity word, joined by a comma | location |
| Home agent row | a `Button`; its label replaces the drawn text | name, host, session name, location, and any duplicate detail | heading, activity word with the idle span when there is one, then "last seen" relative time |

Three consequences change what a capture may claim:

- Every row is a button, so the thing a person reaches is the button's element.
  The sidebar row also ignores its children; the sheet row is the one that leaves
  them ungrouped. Whether that changes the number of stops is unchecked — count
  them rather than assuming one.
- The sidebar draws an age beside most rows — "now", "live", or a span like
  "6m" — and then ignores it: the value carries the activity word instead. That
  age is optional: a finished turn and an unnamed state draw none, and neither
  does an idle change the client never witnessed while it is still under an
  hour old, or one with no first-idle time at all. The drawn age is never spoken
  on that surface. `GoToPane.sidebarAge` is what the app passes, and it is built
  from the roster's own observation time.
- "Selected" is decided two different ways. A sheet or sidebar row needs the
  workspace, tab and pane ids to agree (`GoToPane.isFocused`); the rail compares
  the `focused` pane id alone. A capture that shows a selected rail row is not
  evidence about the other two surfaces.

## The words, per case

`desktop_accessible_name` from the fixture is repeated here only to show how far
it is from what a phone says. `Phone word` is the state part a phone adds; `Home
section` is where Home files the row, which is the fixture's `apple_group`.

| Case | Fixture's desktop state word | Phone word | Home section |
|---|---|---|---|
| `working` | working | Working | Working |
| `blocked` | Waiting on a review answer | Needs you | Waiting for you |
| `done` | done | Idle | Finished for review |
| `idle` | idle | Idle | Idle · under 1 hour |
| `unknown` | unknown | *(none — the row is the name alone)* | Other agents |
| `stale` | working | Working | Working |
| `unbranded` | working | Working | Working |
| `offline` | — | *(no row)* | — |
| `missing-state` | — | *(no row)* | — |
| `long-right-to-left-name` | working | Working | Working |

Two of those deserve a second look. `done` becomes **Idle** on a row, because
`PaneActivity` folds `done` into `.idle`; only Home's section says "Finished for
review". And `unknown` has no activity at all, so the row is bare: on the rail it
is a name with no value word, and on the sheet the value simply skips the state.

### One case in full: `working`

Names and path come from the fixture. `fixture-host` is a placeholder for the
host name a capture will use; the fixture carries no host, so a Home capture must
state which disposable host it ran against. The third part of a Home row's label
is the SSH session name, not the tab, so the note names that session too.

| Surface | Accessibility label | Accessibility value |
|---|---|---|
| iPhone Go To row | Fixture Builder | main · Fixture Builder, Fixture Workspace › main, Working |
| iPad sidebar row | Fixture Builder | main · Fixture Builder, Fixture Workspace › main, Working |
| iPad rail | Fixture Builder, Working | Fixture Workspace › main |
| Home row | Fixture Builder, fixture-host, *session name*, Fixture Workspace › main | main · Fixture Builder, Working, last seen *relative time* |

`GoToPane.isFocused` needs the workspace, tab and pane IDs to match. The examples
record only the focused pane, so these tables omit `Here`. For a separate focus
check, set all three IDs and look for `Here` on the matching row only.

The sheet and sidebar values repeat the place: the heading already says `main`,
and the location says `Fixture Workspace › main` again. That repetition is real
and is read from `GoToPaneRow`'s value builder, but whether it is *heard* as
repetition is the ear's call.

For the other cases, only the name and the word change:

| Case | Row value |
|---|---|
| `blocked` | main · Fixture Reviewer, Fixture Workspace › main, Needs you |
| `done` | main · Fixture Packager, Fixture Workspace › main, Idle |
| `idle` | main · Fixture Scribe, Fixture Workspace › main, Idle |
| `unknown` | main · Fixture Muse, Fixture Workspace › main |
| `stale` | identical to `working` |
| `unbranded` | main · Fixture Handbuilt, Fixture Workspace › main, Working |
| `long-right-to-left-name` | main · *the Arabic name*, Fixture Workspace › main, Working |

`idle` also draws an age beside the row (`HomeAgent.idleLabel` from
`idle_first_observed_ms`), and Home's value carries `last seen <relative time>`.
Both date the observation; neither renames the state. Record them verbatim in a
capture and never assert them, because they move with the clock.

`offline` and `missing-state` are places, not rows. Offline, `SessionScreen` says
"Disconnected from *endpoint*" or "Sign in to *endpoint*"; `missing-state` has no
agent, so the sheet's agent section reads "No agents in this session." and the
pane is reached through its workspace. A capture that shows an agent row for
either case is wrong.

## What can be checked offline today

`mobile/apple/Tests/VibesAgentStatusTests.swift` (new, part of this change) pins
the parts a phone is built from, without a simulator:

- the rail's activity word for each status, including `done` → "Idle", and that
  `unknown` has none;
- Home's section title for each status, including "Waiting for you" and
  "Other agents";
- that the `idle` case lands in "Idle · under 1 hour" at its own recorded
  timestamps, and that the bands either side of it read "Idle · 1–5 hours",
  "Idle · 5+ hours", and "Quiet" once the span reaches a day; that an onset the
  client never witnessed reads as bare "Idle" only while the span is under an
  hour or no first-idle time was recorded, and bands like a witnessed one from
  an hour up;
- that the idle age text is a short span — "<1m", "6m", "1h" — and that an
  unwitnessed change adds a trailing plus, so the age reads as a lower bound;
- that an older confirmation keeps the daemon's word;
- that a pane with no agent draws no row and the rail says "No agents";
- the rail's summary count per case;
- that the age the sidebar draws follows the case: "now" for the blocked one,
  "live" for working and for the stale reading, the idle case's recorded "6m",
  and none for a finished turn or an unnamed state;
- that a long right-to-left name stays one part of the row, and that the saved
  path splits a right-to-left workspace by UTF-8 bytes rather than characters;
- that the row heading leads with the place and that a title repeating its pane
  is not said twice;
- that the unbranded identity draws no artwork.

A second pass in the same file draws the real views with `ImageRenderer`, which
needs no window and no instrument, and states what those drawings show:

- that every case with an agent draws a sheet row at a phone's portrait and
turned width and a sidebar row at the iPad's column width, each at least 44
points tall and carrying the same age the app passes, and that a phone has no
sidebar column while a typing iPad collapses to the rail — the two facts that
decide which surface a case is captured on;
- that a working row and the unbranded row draw in both appearances without
changing height, and that the two appearances differ in pixels;
- that the long right-to-left name stays one whole part of the heading after the
place, that the row's location still leads with the workspace as the daemon sent
it, and that the largest text size grows the row instead of clipping it;
- that an unbranded identity draws the name's letter rather than the generic
mark;
- that a mixed roster of all eight cases keeps the rail's section order, files
every case under its recorded `apple_group`, and draws exactly one row per case;
- that only a row whose workspace, tab and pane all match the focused ones is the
selected one, so a same-named pane elsewhere never claims the person's focus.

That pass still does not assert the assembled announcements above, because those
strings are built inside `body` of `GoToPaneRow`, `AgentRail` and
`HomeAgentsSection` and reading them back would mean writing the join rules a
second time. It reads no accessibility tree, asserts no VoiceOver order and hears
nothing. Its drawn sidebar rows now carry the idle case's recorded span, but the
span is asserted as a value rather than as pixels: what the drawing looks like
stays a capture's business.

The test needs no project change: `SpaceportMobileTests` takes `sources: [Tests]`,
so the file joins the bundle on the next `xcodegen generate`. It cannot compile
until `./mobile/build-apple` has produced the UniFFI Swift and the XCFramework —
the same precondition every existing test in that folder has.

## Pilot matrix: iPhone (compact)

Every verdict is **not run**. "Pass looks like" is what the person records.

| Check | Where | What to do | A pass looks like | Verdict |
|---|---|---|---|---|
| AgentRail | — | Nothing to capture. `AgentRail` needs regular width; a phone always shows the sheet. Record this as *not applicable* rather than *pass*. | The capture plan does not claim a rail on iPhone | not run |
| AgentSelectorLabel | Go To sheet rows | Open the sheet on the Arabic case; then raise text to the largest Accessibility size and open it again | Both parts of the heading are readable; nothing is cut mid-word | not run |
| AgentBadge / missing brand | `unbranded` row | Compare the unbranded row's mark against a branded one | The row still names the agent and its state even without a brand mark | not run |
| Containing label | `unbranded` row | Read the row while the mark is visible | The name and the state are announced; the artwork is not announced at all | not run |
| RTL | `long-right-to-left-name` | Set the app to a right-to-left language (or use the Arabic name in an English UI) | The name is announced once, whole, in logical order, with the state as its own part | not run |
| Long label | `long-right-to-left-name` and `unbranded` | Same, at the default size | The name is not truncated in the accessibility tree even where the drawing truncates | not run |
| Dark and light | any case | Capture both appearances of one case | The row's parts stay distinguishable with no color at all | not run |
| Hardware keyboard | Go To sheet | Filter with a hardware keyboard, then cancel | Filtering works, focus returns to a named control, nothing is announced twice | not run |
| Dynamic Type | any case, Accessibility sizes | Largest Accessibility size, sheet open | No clipped or overlapping part; the row keeps its whole name for a screen reader | not run |
| Rotation | any case | Portrait and landscape | The sheet keeps the same rows and the same names in both | not run |
| Reduced motion | `working` and `blocked` | Turn on Reduce Motion, watch the status dot | The dot stops pulsing and the state is still readable | not run |
| Exact VoiceOver output | all ten cases | Swipe through the sheet with VoiceOver on, record what is said per row | What is said matches the value recorded in a capture note, or the difference is written down | not run |
| Row stops | any case | Swipe once onto a row and count the stops it takes | One stop carrying the name and then the value; a second stop means the drawn text was reached as well | not run |

## Pilot matrix: iPad (regular)

| Check | Where | What to do | A pass looks like | Verdict |
|---|---|---|---|---|
| AgentRail | rail, while a hardware keyboard is connected or the sidebar is collapsed | Capture every case with the rail open | Each row is a 44 pt target, announces name and word, and is marked selected only when it is the focused pane | not run |
| AgentRail order | rail | Swipe through the rail with VoiceOver | Order matches the section order on screen: waiting, working, finished, idle, other | not run |
| AgentSelectorLabel | sidebar rows | Arabic case, then largest Accessibility size | Heading readable at both sizes; the subtitle is not cut mid-part | not run |
| AgentBadge / missing brand | `unbranded` sidebar row | As on iPhone | The mark is decorative; the row names the agent and the state | not run |
| Containing label | `unbranded` rail row and sidebar row | Read both | Both announce name and state without the artwork | not run |
| Drawn age | `blocked`, `working` and `idle` sidebar rows | Read each row with VoiceOver | The word is spoken — "Needs you", "Working", "Idle" — and the drawn "now", "live" or "6m" is not, because the row ignores its children | not run |
| RTL | `long-right-to-left-name` | Both sidebar and rail | The name is announced once, whole, in logical order | not run |
| Dark and light | sidebar and rail | One case in each appearance | Every part stays legible with no color cue | not run |
| Hardware keyboard | sidebar | Connect a keyboard and type in the sheet | The sidebar collapses to the rail without losing the focused row | not run |
| Dynamic Type | sidebar and rail | Largest Accessibility size in both | No clipped heading; the rail keeps 44 pt targets | not run |
| Rotation | sidebar | Portrait and landscape | Sidebar width stays inside its bounds and the rail is unchanged | not run |
| Reduced motion | `working` and `blocked` rail rows | Reduce Motion on | No pulse; the state is still named | not run |
| Exact VoiceOver output | all ten cases, all three surfaces | Swipe with VoiceOver, record per row and per surface | Matches the recorded note, or the difference is written down | not run |

## VoiceOver: what only a person can settle

A person at a simulator or a device, with VoiceOver on, records for each row:

1. **Order.** Does the name come before the state? The values above put the
   heading first, then the location, then the state. Only ears confirm that.
2. **Grouping.** `AgentRail` wraps its rows in `.accessibilityElement(children:
   .contain)`. Only the sidebar uses `.ignore`. The sheet supplies a label
   without ignoring children. Count VoiceOver stops on each surface separately.
3. **The decorative badge.** Both badge views are hidden from the tree. Confirm
   nothing is announced for the artwork. Only the rail supplies a fallback
   name for a letter when an agent has no brand.
4. **Traits.** The focused row adds `.isSelected`. Whether it is spoken as
   "selected" is worth one line in the note.
5. **Announcements.** A state change while the list is open. Nothing in the
   source announces it; if something is heard, it is worth recording.
6. **Repetition.** The place is named twice on a sheet row. A person says whether
   that sounds like a mistake.

No supported `simctl` command turns VoiceOver on, and XCTest cannot enable or
assert it. The verdict for this section is a person's, and it is
pass/fail/blocked — never "derived from source".

## Evidence missing, and the next concrete checks

None of these were run here. They are in the order that unblocks the most.

| Missing | Why it is missing | Next concrete check |
|---|---|---|
| A build with the generated bindings | `mobile/.build/` and `mobile/apple/Generated/` are absent in this worktree; `xcodebuild` cannot start | `./mobile/build-apple`, then `xcrun simctl list devices available` |
| Xcode 26.1 against a 27.1 requirement | `mobile/README.md` asks for Xcode 27.1 or newer; the installed Xcode is 26.1 and the Ghostty package is pinned | Try the build and record the deviation verbatim if it refuses; do not bend the pin to fit the machine |
| The new test actually compiling and passing | Only `swiftc -frontend -parse` ran; the type checker needs the generated UniFFI Swift | `xcodebuild test -project mobile/apple/SpaceportMobile.xcodeproj -scheme SpaceportMobile -destination "platform=iOS Simulator,id=<iPhone UDID>" -parallel-testing-enabled NO -only-testing:SpaceportMobileTests` |
| Any screenshot of a fixture case | No launch argument seeds a catalog; there is no in-app fixture path | Either a debug-only seeder argument (its own change and review) or a disposable Herdr fixture host with a seeded session |
| iPhone render | Nothing was launched | The same suite on an iPhone simulator, then a host-driven run for images |
| iPad render | Nothing was launched | The same suite on an iPad simulator, one capture each in portrait, landscape, dark, light |
| Every VoiceOver claim | Needs a person | A named person, a device or simulator, and a per-case note |
| Accessibility Inspector findings (clipping, hit area, contrast) | Manual tool, running app only | Run its audit against a host-driven build; record findings, not verdicts |

Two costs to be honest about in the plan: `-only-testing:SpaceportMobileTests` is
required because the scheme's test action also runs `SpaceportMobileUITests`, and
every file in that folder wants a live SSH fixture host; and a Home capture needs
a saved host, so the capture note must name the disposable host it used.

## Limits of this page

- It records what the clients do, not what they should do. A case that reveals a
  client that should change is its own issue with its own mockup and capture.
- It is not read by [`scripts/test_vibes_fixtures.py`](../../scripts/test_vibes_fixtures.py).
  Running the checker proves the fixtures still match the sources it derives;
  it says nothing about this page.
- The strings above are read from `PaneActivity`, `HomeAgentSection`,
  `GoToPaneRow`, `AgentRail`, `AgentSelectorLabel` and `HomeAgentsSection` at
  `d8a1ad2`. If those change, re-derive before capturing.
- No control, state or layout was added, so this page needs no mockup and no
  before-and-after capture.

## Record

- Revision: `d8a1ad2fa250887ab941ed8343b58d799000c41d` on `vibes/640`. Record the
  revision a capture actually ran at; do not copy this one.
- Commands run: `python3 scripts/test_vibes_fixtures.py` — accepted all ten cases
  and refused all fifteen malformed examples;
  `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_vibes_fixtures -v` —
  sixteen tests passed; `swiftc -frontend -parse
  mobile/apple/Tests/VibesAgentStatusTests.swift` — parsed, no syntax faults.
- Not run, and not claimed: no Apple build, no `xcodegen`, no simulator, no
  device, no SSH host, no app launch, no screenshot, no VoiceOver or
  Accessibility Inspector pass, no type check against the app module and no run
  of the suite, which compiles only against the generated bindings. The words
  above are derived from source, which is not the same as hearing them.
- Addenda: newest first, above the next heading.

### Addendum: the container and age pass

A third pass, written against `6de7dc4c8f`, re-read every surface's accessibility
container and filled the gaps the earlier lists left open. It found one thing
wrong in this page and four gaps in the checks.

Wrong: the third part of a Home row's label is the SSH **session name**
(`row.profile.session`), not the tab. The `working` table now says so, and a Home
capture note must name the session it ran against as well as the host.

Found while checking the containers, and now stated under
[what each surface hands the tree](#what-each-surface-hands-the-tree): the
sidebar draws an age beside most rows and then ignores it, so "now", "live" and
the idle span are drawn but never spoken — and a finished turn or an unnamed
state draws no age at all; the sheet row is the one that leaves its children
ungrouped; and the rail decides "selected" from the pane id alone, while a sheet
or sidebar row needs all three ids.

Added to the test file, all read from source and none of them rendering:

- the idle bands either side of the recorded observation — "Idle · 1–5 hours",
  "Idle · 5+ hours", "Quiet" at a day, and bare "Idle" only while an unwitnessed
  onset is under an hour old or when no first-idle time was recorded at all; an
  unwitnessed onset from an hour up bands exactly as a witnessed one does;
- the idle age text's shape, "<1m" through "1h", and the trailing plus that marks
  a lower bound;
- the age the sidebar draws for each case, built the way `GoToSheet` builds it
  (`GoToPane.sidebarAge` from the roster's observation time);
- each case's own `roster_observed_at_ms`, so the `stale` case is read at the time
  the fixture records rather than at a shared one, and its sidebar row still says
  "live" — freshness dates the word, it never renames the state.

The drawn rows now also carry that age, so an idle sidebar row draws its recorded
span instead of nothing. Two things remain a person's: the stop count on each
surface, and whether the drawn age really stays out of the announcement.

Commands run for this pass: `swiftc -frontend -parse
mobile/apple/Tests/VibesAgentStatusTests.swift` — parsed, no syntax faults;
`python3 scripts/test_vibes_fixtures.py` — the ten cases accepted and fifteen
malformed examples refused; `PYTHONDONTWRITEBYTECODE=1 python3 -m unittest
scripts.test_vibes_fixtures` — 17 tests passed. No build, no `xcodegen`, no
type check against the app module, no simulator and no launch, so the new
assertions are compiled by nobody yet.

### Addendum: the drawn-row checks

The offline list above grew a second pass, written against `6de7dc4c8f`, that
draws the real `GoToPaneRow`, `AgentBadge` and `AgentSelectorLabel` rather than
only reading their vocabulary. Re-reading the sources for it found no drift from
`d8a1ad2` in `AgentRail`, `AgentSelectorLabel`, `AgentBadge`, `GoToPaneRow`,
`HomeAgent`, `GoToPane`, `HomeSessionRows` or `SessionLayout`; the ten cases and
both the sheet and column surfaces therefore read the same as the tables above.
What the pass adds is drawn evidence: the 44 point row, both appearances, the
right-to-left heading at the largest text size, the letter that replaces missing
artwork, the rail's section order over a mixed roster, and the three ids a row
needs before it says "Here". What it still cannot reach is the accessibility
tree: `GoToPaneRow` assembles its label and value inside `body`, and no supported
public API exposes them to a test, so the VoiceOver rows above stay a person's
verdict.

Commands run for this pass: `python3 scripts/test_vibes_fixtures.py` — the same
ten cases accepted and fifteen malformed examples refused;
`PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_vibes_fixtures` —
seventeen tests passed, one more than the record above because the checker grew a
test after that page was written; `swiftc -frontend -parse
mobile/apple/Tests/VibesAgentStatusTests.swift` — parsed, no syntax faults. The
test file was also type-checked with `swiftc -typecheck` against the iPhone
simulator SDK and hand-written signatures of the app's own types, which proves
the checks' Swift rather than the app module. No `xcodegen`, no `xcodebuild`, no
build, no simulator, no device and no launch: the drawn sizes, the largest text
size and the two appearances are asserted but unobserved until someone runs the
suite.
