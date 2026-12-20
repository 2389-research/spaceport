# Briefing H2 — localize the compact, expanded and paused agent activity

Issue [#801](https://github.com/2389-research/spaceport/issues/801), card `g801`,
part of [#787](https://github.com/2389-research/spaceport/issues/787). Scope is
the existing Apple Live Activity only (`docs/plans/2026-12-15-briefing.md`,
H.1/H.2): counts, time and pause only. No Android, GPUI or desktop Fluent change.

Mockup: [spaceport-briefing-h2](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-h2/)
(slug `spaceport-briefing-h2`). It is interactive: Before/After, zero /
singular / plural counts, Fresh / Stale / Paused, large type and the spoken
accessibility labels.

## What changed

- `mobile/apple/Localizable.xcstrings` is the first string catalog in
  `mobile/apple`. It carries the fixed words and `%lld` plural variations for
  the three count labels and the six Island accessibility labels, plus `%@`
  templates for the observation time.
- `mobile/apple/Shared/AgentStatusWording.swift` selects titles, count words,
  the Island's priority summary, stale/paused qualification, observation time
  and accessibility labels. It imports Foundation only, so the app, the widget
  and the hosted tests read one source.
- `mobile/apple/LiveActivity/AgentStatusWidget.swift` keeps the three views
  thin and asks `AgentStatusWording` for every visible and spoken string.
- `mobile/apple/project.yml` adds `Localizable.xcstrings` to the
  `SpaceportMobile` and `AgentStatusWidget` resource phases.
- `mobile/apple/Tests/AgentStatusPresentationTests.swift` pins zero, singular,
  plural, stale, paused, fresh, large-type-independent wording, the compiled
  plural entries and the absence of session identity.
- `.github/workflows/ios-pr-tests.yml` adds
  `SpaceportMobileTests/AgentStatusPresentationTests` to the hermetic
  `-only-testing` list.

## Before and after

The English copy is intentionally unchanged. The before was hard-coded English
with no plural rules; the after is the same words from the catalog, with
plural variations that other locales can translate.

| Surface | Before | After |
|---|---|---|
| Lock Screen heading | `Label("Spaceport agents", …)` | `agentStatus.title` = `Spaceport agents` |
| Expanded Island heading | `Label("Agents", …)` | `agentStatus.expandedTitle` = `Agents` |
| Counts | `Text("\(count) waiting")`, `working`, `idle` | `agentStatus.count.waiting/working/idle`: `%lld waiting` / `%lld working` / `%lld idle`, one and other |
| Observation time (visible) | `Text("Seen \(date, style: .time)")` / `Text("Last seen \(date, style: .time)")` | `agentStatus.seenTime` = `Seen %@`, `agentStatus.lastSeenTime` = `Last seen %@` |
| Observation time (spoken) | `Seen <time>` / `Last seen <time>, updates paused` | `agentStatus.seenTime`, `agentStatus.lastSeenTimePaused` = `Last seen %@, updates paused` |
| Compact leading icon (spoken) | `Spaceport agents` / `Last seen` | `agentStatus.title` / `agentStatus.lastSeen` |
| Minimal Island when stale (spoken) | `Last seen agent status` | `agentStatus.lastSeenAgentStatus` |
| Compact trailing count (spoken) | `<n> waiting\|working\|idle` or `Last seen, <n> …` | `agentStatus.island.<kind>` and `agentStatus.lastSeenIsland.<kind>`, `%lld` + one/other |

`AgentStatusWording.isStale(isStale:paused:)` keeps the rule that a paused
observation is stale immediately, even before the system stale date passes.

## Checks run

Local machine: macOS, `Xcode 26.0.1` (Build `17A400`), iOS 26.0 SDK, iOS
Simulator runtime 26.0.1 (`23A8464`), Rustup targets installed by the build
script. The repository's `mobile/README.md` asks for Xcode 27.1 or newer, and
`ios-pr-tests.yml` runs on `xcode-27`.

- `./mobile/build-apple` — passed. Built the debug device and simulator Rust
  libraries and the XCFramework, compiled `AgentMarks.xcassets`, and regenerated
  the Xcode project with XcodeGen 2.49.0.
- `xcodebuild -project mobile/apple/SpaceportMobile.xcodeproj -target AgentStatusWidget -sdk iphonesimulator -configuration Debug -arch arm64 CODE_SIGNING_ALLOWED=NO build`
  — **BUILD SUCCEEDED**. The built `AgentStatusWidget.appex` contains
  `en.lproj/Localizable.strings` and `en.lproj/Localizable.stringsdict`; the
  dictionary shows `NSStringPluralRuleType` / `lld` one and other entries for
  every count and Island accessibility key.
- The repository's simulator test command (CI's flags,
  `-only-testing:SpaceportMobileTests/AgentStatusFreshnessTests`,
  `-only-testing:SpaceportMobileTests/AgentStatusPresentationTests`,
  `-only-testing:SpaceportMobileTests/AgentLiveActivityTests`,
  `-only-testing:SpaceportMobileTests/VibesAgentStatusTests`) — **build failed
  on this machine before running any test**:
  `mobile/apple/Sources/TerminalHeader.swift:7:45: error: cannot find
  'toolbarVerticalEdge' in scope` (an iOS 27.1 SDK symbol). A temporary local
  workaround for that unrelated line reached a second pre-existing compile
  failure in `mobile/apple/Sources/SessionScreen.swift`: `The compiler is unable
  to type-check this expression in reasonable time`. The workaround was reverted
  and is not in this branch. Both files are untouched by this change.
- Because the app target above cannot compile with Xcode 26.0.1, the new test
  file and wording source were also checked in a minimal `/tmp` XcodeGen iOS
  project named `SpaceportMobile` that compiles exactly
  `Shared/AgentStatusAttributes.swift`, `Shared/AgentStatusWording.swift`,
  `Localizable.xcstrings` and `Tests/AgentStatusPresentationTests.swift`:
  `xcodebuild -project Harness.xcodeproj -scheme SpaceportMobile -configuration Debug -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" test`
  on an iPhone 17 simulator (iOS 26.0) — **TEST SUCCEEDED**, 8/8 tests in
  `AgentStatusPresentationTests` passed. This harness is not the repository
  project; it isolates the new wording and test file from the Xcode 27-only
  files.
- `python3 scripts/check-i18n.py` — passed:
  `2591 messages in 120 files are valid and used.` (desktop Fluent catalog is
  untouched).
- `just check-file-size` — passed: `All source files are within 1000 lines.`
- `just check-conventions` — passed: 12 tests OK, `check-conventions.py` clean.
- `just check-sorted` — passed: 10 tests OK, `All keep-sorted regions are sorted.`
- `just format-check` — passed: `cargo fmt --all -- --check` clean.

## Not run

- VoiceOver announcements on a device or simulator.
- Large type / system Live Activity text size at accessibility sizes. The mockup
  draws the wrap behaviour, and `ViewThatFits(in: .horizontal)` is unchanged.
- Native Lock Screen and Dynamic Island before/after captures on a real iPhone
  or a seeded simulator with an active Live Activity.
- `SpaceportMobileTests/AgentStatusFreshnessTests`,
  `SpaceportMobileTests/AgentLiveActivityTests` and
  `SpaceportMobileTests/VibesAgentStatusTests` inside the repository project
  (blocked by the Xcode 27 requirement above; they are unchanged).
- `SpaceportMobileUITests/AgentStatusWorkflowTests` — live SSH only
  (`SPACEPORT_TEST_ACTIVITY_SESSION`) and needs a supported iPhone with Live
  Activities.
- A translated locale with several plural forms. Only the English source
  catalog ships; the English values keep the existing copy.

## Follow-up

`mobile/apple/LiveActivity/AgentHomeWidget.swift` still hard-codes its
"Waiting", "Working", "Idle", "Agent Status" and "Checked … ago" words. It is
part of the Home Screen widget, not the Live Activity, and is left for a
separate change.
