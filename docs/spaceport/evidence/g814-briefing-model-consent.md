# Briefing K3 — per-device consent and model availability gate

Issue [#814](https://github.com/2389-research/spaceport/issues/814), card `g814`,
part of [#805](https://github.com/2389-research/spaceport/issues/805) (Briefing R3
K.1). Base `e689a82961` (`origin/main`), branch `feat/814-briefing-model-gate`.
Scope is the Apple-only gate in front of local generation
(`docs/plans/2026-12-15-briefing.md`, K.3): a per-device consent word and a model
availability check that decide whether the deterministic Briefing stays the
answer. K1 ([#808](https://github.com/2389-research/spaceport/issues/808))
selected the bounded evidence in `crates/spaceport-client/src/briefing_evidence.rs`;
K2 ([#813](https://github.com/2389-research/spaceport/issues/813)) fixed the
offline fixtures in `docs/briefing-fixtures/`; the Apple model call is K.2
([#818](https://github.com/2389-research/spaceport/issues/818)) and is not in
this change. No Android, Rust, GPUI or desktop file changed.

## What changed

- `mobile/apple/Sources/BriefingModelGate.swift` — `BriefingModelConsent`
  (`off`, `granted`, `declined`, `revoked`, stored under `briefingModelConsent`;
  absent, invalid or another type reads as `off` and is left as it was),
  `BriefingModelAvailability` (`ready`, `unsupportedOS`, `deviceNotEligible`,
  `appleIntelligenceNotEnabled`, `modelNotReady`), `BriefingModelRefusal`,
  `BriefingModelDecision` (`allowed` or `refused(reason)`), and the one entry
  point `BriefingModelGate.decision(availability:)`. Foundation only, no
  SwiftUI, no device or model call.
- `mobile/apple/Sources/BriefingModelProbe.swift` —
  `BriefingModelAvailability.current()`, the one production call to
  `SystemLanguageModel.default.availability`, behind `#available(iOS 26.0, *)`
  and `#if canImport(FoundationModels)`. Before iOS 26 (or without
  FoundationModels) it answers `.unsupportedOS`; on iOS 26+ it maps the system's
  availability and its three reasons, and treats a reason this build does not
  name as `.modelNotReady` so the gate refuses rather than allows.
- `mobile/apple/Tests/BriefingModelGateTests.swift` — 10 deterministic tests
  using isolated `UserDefaults(suiteName:)` domains, the `BriefingEntryTests`
  pattern.
- `.github/workflows/ios-pr-tests.yml` — adds
  `-only-testing:SpaceportMobileTests/BriefingModelGateTests` to the hermetic
  simulator list, in alphabetical position.
- No `mobile/apple/project.yml` change: `SpaceportMobile` already lists `Sources`
  as a folder source, so XcodeGen includes the two new files (the generated
  project build commands name both `BriefingModelGate.swift` and
  `BriefingModelProbe.swift`). The generated `.xcodeproj` is gitignored.
  `LiveActivity/`, `Shared/AgentStatus*`, `docs/spaceport/evidence/briefing-h2.md`
  and every Rust crate are untouched.

## Acceptance: off by default, refusal means no inference

`BriefingModelGate` holds one stored property, `consent`, and
`decision(availability:)` only compares it with the availability value the
caller passes. Neither source file has a model session, a text field, a network
client, a retry or a store read inside the decision, so "no cloud fallback" and
"no retained generated text" are structural rather than a runtime check:

- `BriefingModelGate` holds only `consent`, and the decision and refusal types
  carry enum names only with no associated strings. Pinned with `Mirror` in
  `testTheGateHoldsOnlyTheConsentWordAndNoGeneratedText`.
- Gating writes no key and stores no availability reading
  (`testGatingWritesNothingBesideTheStoredConsent`): the saved domain keeps the
  stored consent word and the unrelated preferences it already had, and gains
  nothing.
- Revoking is the stored word `revoked` (or removing the grant, which is `off`),
  read by the next gate; the next decision refuses regardless of availability
  (`testRevokingAfterAGrantRefusesAndClearingItIsOffAgain`).
- An installation that never chose reads `.off`, writes nothing, and refuses
  every availability (`testAnInstallationThatNeverChoseHasNoConsentAndGenerationIsOff`).
- A refusal keeps the deterministic Briefing: no caller spends the decision yet,
  and `BriefingDetailView.swift` still draws no summary, suggestion or draft.

The card body asks for private paths, missing intervals, malicious text and
contradictory updates to be tested. Those are K1 and K2: they are covered by
`crates/spaceport-client/src/tests/briefing_evidence.rs` and
`docs/briefing-fixtures/` (#808, #813) and unchanged here. This gate accepts no
text at all, only a consent word and an availability case.

## Refusal matrix

Consent is checked before availability: without a grant there is no inference
whatever the system reports. Every consent × availability pair:

| Consent | `.ready` | `.unsupportedOS` | `.deviceNotEligible` | `.appleIntelligenceNotEnabled` | `.modelNotReady` |
| --- | --- | --- | --- | --- | --- |
| `.off` | `.refused(.off)` | `.refused(.off)` | `.refused(.off)` | `.refused(.off)` | `.refused(.off)` |
| `.granted` | **`.allowed`** | `.refused(.unsupportedOS)` | `.refused(.deviceNotEligible)` | `.refused(.appleIntelligenceNotEnabled)` | `.refused(.modelNotReady)` |
| `.declined` | `.refused(.declined)` | `.refused(.declined)` | `.refused(.declined)` | `.refused(.declined)` | `.refused(.declined)` |
| `.revoked` | `.refused(.revoked)` | `.refused(.revoked)` | `.refused(.revoked)` | `.refused(.revoked)` | `.refused(.revoked)` |

`testOnlyAGrantWithAReadyModelAllowsGeneration` walks all 20 pairs against that
table, and `testEachRefusalReasonIsItsOwnTypedDecision` names each case
directly. Stored words read back exactly as `off`, `granted`, `declined`,
`revoked`; the other strings tested (`Granted`, `granted `, `""`, `allow`,
`true`, `false`, `grant`) and an `NSNumber` all read as `.off` without being
rewritten.

## Scope decision: no Settings control in this change

The visible consent control is **not** in this PR. A new Settings row, its
states and its wording depend on the model call #818 will make, and a visible
change needs an interactive mockup plus before/after native captures
(AGENTS.md, "Mockups and artifacts"). This change keeps the
`BriefingEntry.presented = false` convention: the app stores no consent word,
no screen writes one, and no code reads a decision, so a build without the model
keeps the deterministic Briefing it already draws and promises no generation it
does not perform. #818 owns the Settings control, its mockup and captures, and
the first caller of `BriefingModelGate.decision(availability:)`; the key stays
off by default until then. This change is not visible, so it adds no mockup and
no capture.

## Checks run

Local machine: macOS, `Xcode 26.0.1` (Build `17A400`), iOS 26.0 SDK, iOS
Simulator 26.0 runtime (`Spaceport-801`, `EC1B1A34-81F5-4A58-B485-BCB249C61DCC`).
`mobile/README.md` asks for Xcode 27.1 or newer, and `ios-pr-tests.yml` runs on
`xcode-27`.

Swift parse and type check:

```
$ xcrun swiftc -frontend -parse mobile/apple/Sources/BriefingModelGate.swift
parse OK
$ xcrun swiftc -frontend -parse mobile/apple/Sources/BriefingModelProbe.swift
parse OK
$ xcrun swiftc -frontend -parse mobile/apple/Tests/BriefingModelGateTests.swift
parse OK
$ xcrun --sdk iphonesimulator swiftc -target arm64-apple-ios17.0-simulator \
    -typecheck mobile/apple/Sources/BriefingModelGate.swift \
    mobile/apple/Sources/BriefingModelProbe.swift
typecheck exit=0
```

Linker check for the iOS 17 deployment target: a scratch binary compiled with
`-target arm64-apple-ios17.0-simulator` that imports `FoundationModels` inside
`#if canImport` and reads `SystemLanguageModel.default.availability` under
`if #available(iOS 26.0, *)` lists
`LC_LOAD_WEAK_DYLIB /System/Library/Frameworks/FoundationModels.framework/FoundationModels`
and marks the `SystemLanguageModel` symbols `undefined weak external`. The Swift
compiler weak-links it automatically, so no `project.yml` or linker flag change
is needed and the app still launches on iOS 17–25 where it answers
`.unsupportedOS`.

`./mobile/build-apple` — **passed** (exit 0):

```
    Finished `release` profile [optimized] target(s) in 2m 44s
    Finished `dev` profile [unoptimized] target(s) in 36.74s
    Finished `dev` profile [unoptimized] target(s) in 47.10s
⚙️  Generating plists...
⚙️  Generating project...
⚙️  Writing project...
Created project at /Users/clint/code/spaceport/.worktrees/814-briefing-model-gate/mobile/apple/SpaceportMobile.xcodeproj
EXIT=0
```

The repository's documented simulator test path (CI's shape, the new class only)
— **build failed on this machine before running any test**, for the same
pre-existing reason H2 recorded:

```
$ xcodebuild -project mobile/apple/SpaceportMobile.xcodeproj \
    -scheme SpaceportMobile -configuration Debug \
    -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" \
    -only-testing:SpaceportMobileTests/BriefingModelGateTests test
/Users/clint/code/spaceport/.worktrees/814-briefing-model-gate/mobile/apple/Sources/TerminalHeader.swift:7:45: error: cannot find 'toolbarVerticalEdge' in scope
** TEST FAILED **
```

`TerminalHeader.swift:7` uses an iOS 27.1 SDK symbol. The generated project does
include the two new files (the `SwiftCompile` job for `BriefingModelGate.swift`
and `BriefingModelProbe.swift` is listed); the build stops on the unrelated
`TerminalHeader.swift` unit. `TerminalHeader.swift` is not touched by this
change.

Minimal harness, the g801 pattern: `/tmp/g814-harness`, XcodeGen iOS project
`Harness` with a `SpaceportMobile` app target compiling
`Sources/BriefingModelGate.swift`, `Sources/BriefingModelProbe.swift`,
`Sources/BriefingEntry.swift`, `Sources/TerminalPreferences.swift` and an app
stub, plus a `SpaceportMobileTests` bundle compiling
`Tests/BriefingModelGateTests.swift` (deployment target iOS 17.0, Swift 5.0):

```
$ xcodebuild -project Harness.xcodeproj -scheme SpaceportMobile \
    -configuration Debug -destination "id=EC1B1A34-81F5-4A58-B485-BCB249C61DCC" test
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testAGrantWithAReadyModelAllowsLocalGeneration]' passed
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testAnInstallationThatNeverChoseHasNoConsentAndGenerationIsOff]' passed
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testAnUnreadableStoredConsentReadsAsOffAndIsLeftAlone]' passed
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testEachConsentWordReadsBackFromTheSameDomain]' passed
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testEachRefusalReasonIsItsOwnTypedDecision]' passed
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testGatingWritesNothingBesideTheStoredConsent]' passed
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testOnlyAGrantWithAReadyModelAllowsGeneration]' passed
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testRevokingAfterAGrantRefusesAndClearingItIsOffAgain]' passed
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testTheGateHoldsOnlyTheConsentWordAndNoGeneratedText]' passed
Test Case '-[SpaceportMobileTests.BriefingModelGateTests testEveryAvailabilityTheSystemProbeCanReturnRefusesWithoutAGrant]' passed
Test Suite 'BriefingModelGateTests' passed
	 Executed 10 tests, with 0 failures (0 unexpected) in 0.055 (0.058) seconds
** TEST SUCCEEDED **
```

This harness is not the repository project; it isolates the gate, its probe,
the two Foundation-only files the tests also read, and the test file from the
Xcode 27-only app files.

On the iOS 26.0 simulator the real probe ran inside
`testEveryAvailabilityTheSystemProbeCanReturnRefusesWithoutAGrant`; a scratch probe test printed
`G814-CURRENT-AVAILABILITY=modelNotReady`, so `SystemLanguageModel.default.availability`
reported unavailable there and the gate refused a granted device. That value
depends on the simulator's Apple Intelligence state and is not asserted by the
suite.

Repository checks, verbatim:

```
$ python3 scripts/check-i18n.py
2595 messages in 120 files are valid and used.
$ just check-file-size
bash scripts/check-file-size.sh
All source files are within 1000 lines.
$ just check-conventions
python3 scripts/test_check_conventions.py
............
----------------------------------------------------------------------
Ran 12 tests in 0.064s

OK
python3 scripts/check-conventions.py
$ just check-sorted
python3 scripts/test_check_sorted.py
..........
----------------------------------------------------------------------
Ran 10 tests in 0.000s

OK
python3 scripts/check-sorted.py
All keep-sorted regions are sorted.
$ just format-check
cargo fmt --all -- --check
$ just check-spec
scripts/check-spec.sh
......................................................
----------------------------------------------------------------------
Ran 54 tests in 4.786s

OK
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
  "local_file_links_checked": 688,
  "schema_validation": "not_run",
  "schema_examples": 0,
  "application_scenarios_executed": 10,
  "application_legs_executed": 10,
  "adapter_journey_cells": 5,
  "adapter_journey_cells_qualified": 0,
  "checked_at_utc": "2026-12-20T04:22:25.551256+00:00"
}
```

All exited 0.

## Not run, and not claimed

- **Device / eligible-hardware qualification.** No iPhone or iPad with Apple
  Intelligence was available. The real probe was exercised only on the iOS 26.0
  simulator from a scratch harness, which reported `.modelNotReady`; no real
  `.available`, `.deviceNotEligible` or `.appleIntelligenceNotEnabled` reading
  was observed.
- **The production probe inside the hermetic suite.** `BriefingModelAvailability.current()`
  is not called by `BriefingModelGateTests`: on the CI `xcode-27` runner's iOS 27
  simulator that call stalled the whole hermetic run for more than 40 minutes
  (runs 50580875941), twice. The gate's rule for every availability the probe
  can return is pinned with injected values; the probe call itself is qualified
  on a device with #818.
- **FoundationModels runtime on an eligible device.** No inference was run, no
  model session was created and no generated text was produced or checked; that
  is K.2 (#818).
- **The repository app target's tests on this machine.** Blocked by the Xcode
  27.1-only `TerminalHeader.swift:7` symbol on Xcode 26.0.1, the same blocker
  H2 recorded; CI runs the hermetic list on `xcode-27`, which now includes
  `BriefingModelGateTests`.
- **`SpaceportMobileTests/BriefingModelGateTests` inside the repository project**
  itself: covered by the minimal harness above, not by the repository scheme,
  for the reason in the previous item.
- **iOS 17–25 runtime.** Only the `unsupportedOS` mapping was exercised as an
  injected value; no pre-26 simulator runtime is installed. Weak linking was
  checked on the built binary (`LC_LOAD_WEAK_DYLIB`), not on a pre-26 device.
- **Settings or any other visible UI.** None changed, so no mockup, capture,
  VoiceOver, large-type or keyboard pass applies.
- **Evaluation against the K2 fixtures.** No scored run, no threshold met or
  missed (#813, #827).
