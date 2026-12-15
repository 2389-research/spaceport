# Does Apple need an internal Vibes package?

[#644](https://github.com/2389-research/spaceport/issues/644), part of
[#633](https://github.com/2389-research/spaceport/issues/633). Depends on
[#640](https://github.com/2389-research/spaceport/issues/640) and
[#642](https://github.com/2389-research/spaceport/issues/642). Read beside
[Vibes](vibes.md), the [agent-status fixtures](vibes-fixtures/README.md) and
[Mobile](../mobile/README.md).

**Decision: no package. Keep the native helpers.** Inside the app, repetition is
already collapsed by one type per concept in one module: `PaneActivity` is
named in 16 app files, and `AgentSelectorLabel` has ten call sites. The bar in
[Vibes](vibes.md#ownership) is met there, where the sharing already exists. What
is not met is a second use across a target boundary: no SwiftUI or UIKit view is
shared between the app and either extension today, and the only code that
crosses is data. The rest of this page is the evidence, the constraint that
decides it, and the evidence that would reopen it.

No package, folder, target, dependency or project setting was created. Nothing
visible changed, so this page needs no mockup and no capture.

## What a package would have to be

A Swift package target, added to [project.yml](../mobile/apple/project.yml)
beside the Ghostty dependency, compiled into the app and into both extensions,
marked extension-safe, with its own test target, resource bundle and (if it held
words) a string catalog. That is four new wiring points before a single line of
UI moves.

To be worth it, it must own at least one *view* that two Apple targets render.
A type only the app renders gains nothing from a module boundary it already has:
the app is one module, so an internal type is already visible everywhere in it.

## The Apple targets, as configured

From [project.yml](../mobile/apple/project.yml), which
[build-apple](../mobile/build-apple) regenerates with `xcodegen`.

| Target | Type | Swift sources | UI framework | Extension-safe | Test coverage |
|---|---|---|---|---|---|
| `SpaceportMobile` | application | `FileSharing`, `Sources`, `Shared`, generated bindings | SwiftUI and UIKit | no | yes, `@testable` |
| `ShareFile` | app-extension | `FileSharing`, `ShareExtension` | one `UIViewController` | yes | none |
| `AgentStatusWidget` | app-extension | `Shared`, `LiveActivity` | SwiftUI for WidgetKit and ActivityKit | yes | none |
| `SpaceportMobileTests` | unit-test bundle | `Tests`, hosted by the app | imports SwiftUI | — | 43 files |
| `SpaceportMobileUITests` | UI-test bundle | `UITests` | — | — | live SSH only |

The app’s `Sources/` folder contains 66 Swift files. The target also builds shared and generated code. The two extensions hold 219
lines of SwiftUI ([AgentHomeWidget.swift](../mobile/apple/LiveActivity/AgentHomeWidget.swift),
[AgentStatusWidget.swift](../mobile/apple/LiveActivity/AgentStatusWidget.swift))
and 48 lines of UIKit ([ShareController.swift](../mobile/apple/ShareExtension/ShareController.swift)).

## What actually repeats

Every symbol below is one declaration with real callers, and every one of them
lives in the app target alone.

| Symbol | Declared | Real callers | Crosses into an extension? |
|---|---|---|---|
| `PaneActivity` — state word, color, dot, pulse | [GoToPane.swift](../mobile/apple/Sources/GoToPane.swift) | 16 app files: rail, sheet, rows, map, header, preview, picker, Shortcuts, composer | no |
| `SessionChrome` — session surface colors | [AgentRail.swift](../mobile/apple/Sources/AgentRail.swift) | 9 app files: rail, sheet, row, screen, display, header, Home rows | no |
| `AgentSelectorLabel` — pane heading and subtitle | [AgentSelectorLabel.swift](../mobile/apple/Sources/AgentSelectorLabel.swift) | 4 view sites ([SessionScreen](../mobile/apple/Sources/SessionScreen.swift), [GoToPaneRow](../mobile/apple/Sources/GoToPaneRow.swift), [HomeSessionRows](../mobile/apple/Sources/HomeSessionRows.swift), [PanePreview](../mobile/apple/Sources/PanePreview.swift)) and 6 static-title sites | no |
| `AgentRowBadge` — mark plus status dot | [AgentSelectorLabel.swift](../mobile/apple/Sources/AgentSelectorLabel.swift) | 3 sites in 2 files: sheet row, sidebar row, Home row | no |
| `AgentBadge` — agent artwork with text fallback | [AgentBadge.swift](../mobile/apple/Sources/AgentBadge.swift) | rail and `AgentRowBadge` | no |
| `HomeAgentSection` — Home headings and order | [HomeAgent.swift](../mobile/apple/Sources/HomeAgent.swift) | Home sections, rail sections, Go To ordering | no |
| `AgentCounts`, `AgentStatusAttributes`, `AgentWidgetSnapshot` | [Shared](../mobile/apple/Shared/) | app publishes, widget extension reads | **yes**, as data only |

That is what a package would replace — and it is already working. `PaneActivity`
is named in 16 app files and declared once; `AgentSelectorLabel` has ten call
sites and one implementation. The app got that sharing from being a module, not
from a package. Its own tests reach all of it: [AgentPickerTests.swift](../mobile/apple/Tests/AgentPickerTests.swift),
[AgentRailLayoutTests.swift](../mobile/apple/Tests/AgentRailLayoutTests.swift),
[AgentBadgeTests.swift](../mobile/apple/Tests/AgentBadgeTests.swift),
[AgentWidgetCatalogTests.swift](../mobile/apple/Tests/AgentWidgetCatalogTests.swift).

### The words repeat, the sentences do not

The agent state is spelled seven ways in two targets, and each spelling answers
a different question:

| Where | What it says |
|---|---|
| `PaneActivity.title` | "Needs you", "Working", "Idle" |
| `HomeAgentSection.title` | "Waiting for you", "Finished for review", "Idle · under 1 hour" |
| `AgentRail.summary` | "2 waiting · 1 working" |
| Shortcuts status report | `PaneActivity.title`, or "Unknown" |
| Widget `metric` | "Waiting", "Working", "Idle" as labels and as an accessibility label |
| Live Activity `AgentTotals` | "1 waiting", "3 working", "2 idle" |
| Live Activity `IslandCount` | "waiting", "working", "idle" inside an accessibility label |

The extension never imports an app type: the only shared files are
[AgentStatusAttributes.swift](../mobile/apple/Shared/AgentStatusAttributes.swift)
and [AgentWidgetSnapshot.swift](../mobile/apple/Shared/AgentWidgetSnapshot.swift),
which import Foundation, ActivityKit and WidgetKit, but not SwiftUI.
`IslandCount` ([AgentStatusWidget.swift](../mobile/apple/LiveActivity/AgentStatusWidget.swift))
re-derives "waiting" from counts because a count is what a widget has; it has no
pane and no status string. Sharing the sentence would mean teaching a widget
about panes it cannot see.

[#640](https://github.com/2389-research/spaceport/issues/640) already found the
same split inside the app: the rail says "Working", the Home heading says
"Waiting for you", and the row says "Needs you" for the same daemon word. The
app already varies the wording by surface; the extension adds three more
renderings that a pane-shaped view could not supply.

## The constraint that decides it: app against extension

1. **Extension-safe APIs.** Both extensions set `APPLICATION_EXTENSION_API_ONLY`.
   Two app files read `UIApplication.shared.applicationState`
   ([AgentLiveActivity.swift](../mobile/apple/Sources/AgentLiveActivity.swift),
   [MobileConnection.swift](../mobile/apple/Sources/MobileConnection.swift)) and
   can never move into extension code; neither can
   [SessionPrivacyWindow.swift](../mobile/apple/Sources/SessionPrivacyWindow.swift),
   which creates a `UIWindow` in the app's scene.
2. **Resources resolve from the bundle that hosts the view.** `AgentBadge`
   loads artwork with `UIImage(named:in: .main)`, and
   [build-apple](../mobile/build-apple) writes `AgentMarks.xcassets` into the
   app target only. A package would need `Bundle.module` plus a declared
   resource, and [AgentBadgeTests.swift](../mobile/apple/Tests/AgentBadgeTests.swift)
   asserts against the host app's bundle. Moving the badge moves the assets, the
   bundle lookup and the test.
3. **App Group identity comes from the bundle.**
   [AgentWidgetSnapshot.swift](../mobile/apple/Shared/AgentWidgetSnapshot.swift)
   reads `SpaceportWidgetGroup` from `Bundle.main`'s Info.plist before it opens
   shared defaults. That is why the shared piece is data: both bundles carry the
   key, and the data carries no view.
4. **Extension points are typed by the extension.** The widget views take
   `@Environment(\.widgetFamily)`, `ActivityConfiguration`, `context.isStale` and
   `.containerBackground(.background, for: .widget)`. An app view cannot be
   reused unchanged, and a shared view would need parameterized branches for each
   family — the shape [Vibes](vibes.md#ownership) warns against.
5. **A SwiftUI boundary between module and app has already cost debug time here.**
   [Mobile](../mobile/README.md) records that the app hosts Ghostty's UIKit view
   directly because its SwiftUI state wrapper crashed during synchronous
   teardown. That is a package dependency, not our code — but it is the same
   boundary a Vibes package would introduce.

## Dynamic colors

24 `Color(uiColor:)` sites in 11 app files; zero in `Shared`, `LiveActivity` and
`ShareExtension`. Four of them respond to the trait collection:

- `SessionChrome.terminal` ([AgentRail.swift](../mobile/apple/Sources/AgentRail.swift)),
- `PaneActivity.color` and `PaneActivity.textColor` ([GoToPane.swift](../mobile/apple/Sources/GoToPane.swift)),
- `AgentSelectorLabel.ink(light:dark:)` with five palettes ([AgentSelectorLabel.swift](../mobile/apple/Sources/AgentSelectorLabel.swift)).

The other 20 sites name a UIKit semantic color and let the system resolve it —
`secondarySystemBackground`, `systemGroupedBackground`, `systemFill`, `label`.
Both extensions instead use SwiftUI's semantic styles — `.secondary` in both,
and `.containerBackground(.background, for: .widget)` in the Home Screen widget —
which resolve against the widget's environment, not the app's. Extracting these
would wrap UIKit's semantic colors in a module and then lose the per-surface
resolution that makes them correct. Two spellings of the trait closure inside
the app is the only real duplication, and it is a helper, not a package.

## Text scaling

The app uses SwiftUI text styles almost everywhere. It reads Dynamic Type
explicitly in two files: [WelcomeCover.swift](../mobile/apple/Sources/WelcomeCover.swift)
(`@ScaledMetric` plus `dynamicTypeSize.isAccessibilitySize`) and
[VerifyHostView.swift](../mobile/apple/Sources/VerifyHostView.swift)
(`dynamicTypeSize`). No extension reads it at all; widget families bound how far
text can grow, and the widget's `minimumScaleFactor` is what keeps a count on one
line. Nothing here is shareable without either overriding a surface's own rules
or branching on the family, and [Vibes](vibes.md#ownership) keeps Dynamic Type
native.

## Localization

`mobile/apple` contains no `.strings`, `.stringsdict`, `.xcstrings` or `.lproj`
file; every word is an English literal. Four declarations take a
`LocalizedStringKey` ([TerminalHeader.swift](../mobile/apple/Sources/TerminalHeader.swift),
[WorkspacePickerView.swift](../mobile/apple/Sources/WorkspacePickerView.swift),
[SessionToolbar.swift](../mobile/apple/Sources/SessionToolbar.swift),
[AgentHomeWidget.swift](../mobile/apple/LiveActivity/AgentHomeWidget.swift)),
and App Intents use `LocalizedStringResource` constants
([SpaceportIntents.swift](../mobile/apple/Sources/SpaceportIntents.swift)). So the
literals are typed to be localizable and no catalog exists yet.

If a catalog lands, a package would hold a second bundle: SwiftUI's
`Text("literal")` resolves against the main bundle, so every moved site would
need `bundle: .module` or a `LocalizedStringResource`. And the strings that
repeat are the seven surface-specific sentences above, so the catalog would need
seven keys, not one per state. The unowned piece today is one catalog for the
app, not a module to put it in.

## Test isolation

- The unit-test bundle is hosted by the app and every file starts
  `@testable import SpaceportMobile`. The extension sources are in no test bundle,
  and the widget's leaf views are `private struct`s (`AgentHomeView`, `AgentTotals`,
  `ObservationTime`, `IslandCount`), so no test can reach them even if the folder
  were added.
- CI runs two classes, not the folder:
  [ios-pr-tests.yml](../.github/workflows/ios-pr-tests.yml) selects
  `SpaceportMobileTests/SessionLayoutTests` and
  `SpaceportMobileTests/TerminalPreferencesTests`. A package test target would not
  be selected by that `-only-testing` list, so the gate would need editing to keep
  covering whatever moved out.
- The one genuine benefit of a package is that its own test target can reach
  `@testable` internals without the app host. That benefit is smaller than it
  looks: the app-hosted bundle already reaches the app's internals, and the
  extension's repeated words could be reached by moving data-only vocabulary into
  [`Shared`](../mobile/apple/Shared/AgentWidgetSnapshot.swift), which both
  targets compile and the app-hosted tests already see.

## Rollback

Today, sharing between targets is a folder listed twice. Undoing it is deleting a
line from two `sources:` lists and re-running [build-apple](../mobile/build-apple):
no lockfile, no resource bundle, no test target, no signing change.

A package would add: a package entry and three target dependencies in
[project.yml](../mobile/apple/project.yml), a `Package.resolved` entry, a resource
bundle and (if it held words) a catalog, a test target plus the CI edit above,
`xcodegen` regeneration, and a resource-carrying target inside three bundle IDs
whose profiles are already split (`SPACEPORT_MOBILE_PROFILE`,
`SPACEPORT_SHARE_PROFILE`, `SPACEPORT_ACTIVITY_PROFILE`). Removing it later is a
second migration with its own review, so its rollback is "revert the commit and
regenerate" — which also reverts every caller that moved.

## The four tests in Vibes, one at a time

[Vibes](vibes.md#ownership) asks for two production uses on the platform, an
isolated native example, a measurable maintenance benefit, and an accessible
fallback.

| Test | Result | Evidence |
|---|---|---|
| Two production uses on that platform | **Not met across targets.** Met inside the app, where a module already supplies the sharing. | Zero SwiftUI or UIKit views in `Shared`; both extensions import no app type. |
| Isolated native example | **Already exists**, so it decides nothing. | The app and the two extensions are separate targets that build and run on their own; no wrapper app is needed to view any of the repeated views. |
| Measurable maintenance benefit | **Not shown.** The only vocabulary both targets spell is the three agent states, and the app's three-case enum is not used by either extension. | The symbol table above; every in-app duplicate already has one declaration. |
| Accessible fallback | **Unchanged, and at risk if views move.** | 13 `.accessibilityElement(children:)` sites, 11 in the app and 2 in the widget, plus UIKit rules for gestures and terminal views. `GhosttyPaneView` is an accessibility element only when uncovered. Moving views changes bundle resources and VoiceOver composition that #640 has not measured yet. |

## Decision, and what would reopen it

Keep the native helpers where they are:

- `PaneActivity` owns the state word, color, dot and pulse. Declared once, named
  in 16 app files.
- `SessionChrome` owns the session surfaces.
- `AgentSelectorLabel` and `AgentRowBadge` own the row; `AgentBadge` owns the mark.
- `Shared` owns data-only vocabulary, and stays SwiftUI-free.

Revisit this decision after the [Apple checks](https://github.com/2389-research/spaceport/pull/665) and [Rust ownership review](https://github.com/2389-research/spaceport/pull/664). Compare what VoiceOver announces for the same agent on iPhone and iPad before changing how rows are grouped.

A package would need evidence of at least one of these changes:

1. **A second Apple target needs the same row.** For example, a watch app, an
   iPad-only target, or the Home Screen widget drawing per-agent rows instead of
   counts. Evidence needed: two target-level callers of one view, plus mockup
   and native captures of both, per [AGENTS.md](../AGENTS.md).
2. **An extension must draw `AgentSelectorLabel`-shaped content.** That is the
   only shape that would pay for items 1–4 of the constraint list. Evidence
   needed: the bundle-resource move for the agent marks, a widget-family layout
   check, and a Dynamic Type check in the widget.
3. **A string catalog lands and the same keys must ship in the app and both
   extensions.** Then evaluate a *resource-only* package — strings and assets, no
   views — which is the smallest viable package and the only one whose cost is
   clearly below its benefit.

What would not reopen it: another in-app caller (the app module already handles
that), and the widget's own three count spellings (each is a different sentence
on a different surface).

## Limits of this page

- Source reading at one revision. Every claim about SwiftUI, UIKit, targets or
  resources is read from the files named above, not observed running.
- Not run, and not claimed: no `xcodegen`, no Apple build, no simulator, no
  device, no VoiceOver or Accessibility Inspector pass, no string extraction, no
  package prototype, no measurement of build or compile time with or without a
  module boundary.
- The #640 source review is not a device capture. The proposed #642 decision keeps keyboard focus and confirmation screens in each app.
- Nothing visible changed, so there is no mockup and no before-and-after capture.

## Record

- Revision: `d8a1ad2fa250887ab941ed8343b58d799000c41d`, clean apart from
  this page.
- Commands run: `gh issue view 644`, and `gh issue view 631` for the desktop
  naming analog; `cat` on
  [project.yml](../mobile/apple/project.yml), [build-apple](../mobile/build-apple),
  [ios-pr-tests.yml](../.github/workflows/ios-pr-tests.yml) and the Swift sources
  named above; `grep` and `wc` for the symbol, color, accessibility, localization
  and test counts; a link check over every relative path in this page.
- Evidence: the files linked above, at that revision. The counts are reproduced
  with `grep -rn "PaneActivity" mobile/apple/Sources`,
  `grep -rn "Color(uiColor:" mobile/apple/Sources`,
  `grep -rn "UIColor {" mobile/apple/Sources`,
  `find mobile/apple -name "*.strings*" -o -name "*.xcstrings" -o -name "*.lproj"`
  (no output), and `wc -l mobile/apple/Sources/*.swift`.
