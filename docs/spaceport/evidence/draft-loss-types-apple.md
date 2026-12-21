# One draft-loss confirmation type — Apple side (card g1536, issue #1536)

Scope: the Swift/iOS half of [spaceport#1536](https://github.com/2389-research/spaceport/issues/1536)
(SIFT finding 25, DRAFT-LOSS). The Android/Kotlin half is another worker's branch and is **not**
touched here: `mobile/android` and `mobile/rust` are unchanged.

**No visible change.** Every title, message, confirm label, refusal notice, re-ask note, preview
bound, stale-check rule, accessibility identifier and fixture output is byte-identical to
`origin/main`, so no mockup artifact was needed (per the card: structural refactor, no owner
decision).

- Worktree: `/Users/clint/code/spaceport/.worktrees/1536-apple`
- Branch: `feat/1536-draft-loss-apple`
- Base: `51fad99ba44dc205fbe0e5d8ee6515986b8f5916` (`Merge pull request #1567 from
  2389-research/feat/1049-rex-supervise`; `git fetch origin` on 2026-12-21 showed no movement)

## What changed

### One type: `mobile/apple/Sources/DraftLossQuestion.swift`

`struct DraftLossQuestion: Equatable` replaces the six per-action confirmation structs:

```swift
struct DraftLossQuestion: Equatable {
    enum Subject: Equatable {
        case disconnect(HostProfile)
        case remove(HostProfile)
        case edit(saved: HostProfile, renamed: HostProfile)
        case open(opening: HostProfile, victim: HostProfile, request: SessionOpenRequest)
        case removeHost(host: SavedHost, profiles: [HostProfile])
    }

    let subject: Subject
    let losses: [DraftLoss]
    let destination: String?
    let attachment: String?
    let askedAgain: Bool
}
```

- One vocabulary of computed properties: `title`, `confirmLabel`, `message`, `preview`,
  `previewLimit`, `drafts`, `draftsLabel`, `hostTitle`, plus the subject accessors the call sites
  and tests name (`profile`, `saved`, `renamed`, `opening`, `victim`, `request`, `host`, `profiles`,
  `loss`).
- One set of predicates: `stillApplies(in:)`, `stillSaved(in: [HostProfile])`,
  `stillSaved(in: HostCatalog)`, `askedAgain(in:)`, `askedAgain(in:from:)`. Each preserves its
  action's exact rule (see below).
- Static factories are the one ask: `disconnect(_:askedAgain:)`,
  `removal(connection:removing:askedAgain:)`, `sessionEdit(renaming:to:in:askedAgain:)`,
  `open(opening:request:in:)`, `removeHost(removing:from:in:askedAgain:)`.
- Moved alongside it because they belong to the confirmation: `SessionOpenRequest`,
  `DisconnectAnswer` (now `.refused(DraftLossQuestion?)`), `HostRemovalDraft`, and
  `HostCatalog.groupedProfiles(of:)`.

### Kept

- `DraftLoss.swift` is unchanged. `DraftLoss`, `DraftEnding`, `DraftPane`, `DraftOwner`,
  `DraftLossOnOpen`, `DraftLossOnReconcile`, `DraftLoss.asking(before:session:owner:draft:)`,
  `stillApplies(to:)` and `preview(limit:)` remain the one immutable payload and loss store.
  `DraftLossOnOpen` stays the internal payload `SceneSessions` returns and the unified question
  reconstructs for `stillEvicts`/`stillReplaces`; `DraftLossOnReconcile` still backs
  `retirements(applying:)`. Folding either into `DraftLossQuestion` would have enlarged the
  question's shape without removing a wrapper, so both were left in place.
- `HostRemovalQuestionCard.swift` keeps its body and its `home.hostRemoval`,
  `home.hostRemoval.cancel`, `home.hostRemoval.confirm`, `home.hostRemoval.drafts` accessibility
  identifiers byte-identical; it now reads `DraftLossQuestion`.
- `SessionNoticeAlert` and `LeavingRequest` stay in `HomeAlerts.swift`.

### Deleted

- `EvictionQuestion.swift`, `RemovalQuestion.swift`, `SavedSessionEditQuestion.swift`,
  `DisconnectConfirmation.swift`, `HostRemovalQuestion.swift`, `HostRemovalPreflight.swift` (the
  six per-action structs and their files). `HostRemovalPreflight` folded into the `.removeHost`
  subject: its `host` and `profiles` are the subject's associated values, its `losses` the
  question's `losses`.

### Call sites

- `SceneSessions.swift`: `disconnectConfirmation`, `answer(_:) -> DisconnectAnswer`,
  `removalQuestion(_:askedAgain:)` and the former `removalPreflight(removing:from:)` (now
  `removalQuestion(removing:from:askedAgain:)`) build and answer `DraftLossQuestion`. The
  disconnect answer still finds the owning connection by `loss.session` (saved-session ID), refuses
  a stale `loss` and names `DraftLossQuestion.disconnect(connection, askedAgain: true)`; anything
  that is not a `.disconnect` subject answers `.refused(nil)` and ends nothing.
- `HostList.swift` (934 lines, was 927): all seven `@State` questions are `DraftLossQuestion?`; the
  private answers were renamed to unambiguous labels (`answerOpen`, `answerRemoval`,
  `answerSessionEdit`, `answerHostRemoval`, `answerDisconnect`) and the catalog checks to
  `stillSavedForOpen`, `stillSavedForRemoval`, `stillSavedForEdit`. Messages are unchanged; the
  subject accessors are unwrapped before use, so a mismatched subject fails closed.
- `HomeAlerts.swift` / `HostEditor.swift`: `RemovalQuestionAlert`, `EvictionQuestionAlert` and
  `SavedSessionEditQuestionAlert` collapsed into one `DraftLossQuestionAlert` (destructive confirm,
  then Cancel; rename/removal/edit/open share it). `DisconnectQuestionAlert` stays separate because
  it binds `LeavingRequest` and lists Cancel first, exactly as before; it now reads the question's
  `title`, `confirmLabel` and `message`. The open alert's Cancel no longer calls the answer
  closure: that closure only cleared `eviction`, which the alert binding already does.
- `HostRemovalQuestionCard.swift`, `AlertFixture.swift`: typed to `DraftLossQuestion`;
  `AlertFixtureData` builds the five staged questions through the memberwise initializer and
  `HostRemovalCardFixture` asks `sessions.removalQuestion(removing:from:)`. Fixture titles,
  messages, counts and draft order are unchanged.

### Tests

Class names are unchanged, so `.github/workflows/ios-pr-tests.yml` and
`scripts/ios-fixture-images.py` are unchanged; `UITests/AlertCaptureTests.swift` and
`UITests/HostRemovalCardCaptureTests.swift` are unchanged and assert the same titles, drafts
label, message detail, buttons and accessibility identifiers.

- `EvictionQuestionTests.swift`, `RemovalQuestionTests.swift`,
  `SavedSessionEditQuestionTests.swift`, `DisconnectConfirmationTests.swift`: constructions now
  call the unified factories (`DraftLossQuestion.open`, `.sessionEdit`, `.removeHost`) and the
  single-draft `loss`/`profile`/`saved`/`renamed`/`opening`/`victim`/`request` accessors are read
  as optionals. All message, title, preview bound and stale/refusal assertions are the same.
- `HostRemovalQuestionTests.swift`: `preflight` reads become `losses`/`host`/`profiles` on the
  question; the former "question equals its preflight" check now compares the two
  `DraftLossQuestion` values built by the two entry points. Test prose "preflight" became
  "question".
- `HostRemovalPreflightTests.swift`: the entry point is now
  `sessions.removalQuestion(removing:from:)`, its locals and prose say "question", and the test
  method names drop "Preflight" (`…AsksNothing`, `…TheQuestionNames…`, `…AfterTheQuestion…`,
  `…TheDraftTheQuestionNamed`). The class name is unchanged, so the CI allowlist is untouched, and
  every assertion in its ten tests exercises the same batch rules.
- `DraftLossTests.swift`, `SyntheticDraftFixtureTests.swift`: only a comment naming the old type.

## Invariants checked

- **Strings**: titles (`Disconnect and discard draft?`, `Remove <session> and discard its draft?`,
  `Save this edit and discard a draft?`, `Open <session> and discard a draft?`,
  `Remove <host> and discard N draft(s)?`), confirm labels, the three messages, the three re-ask
  notes (`about the session and its draft as they are now`,
  `about the draft as it is now`, `about the drafts as they are now`), singular/plural and
  `listWords` phrasing, and the `HostList` refusal notices are byte-identical. Verified by the
  throwaway harness below and by the unchanged assertions in the topic tests.
- **Preview bounds**: explicit open collapses whitespace to one line and cuts at 80 (`…`);
  Disconnect, session removal, session edit and each host-removal row cut raw text at 120 (`…`);
  the 120 bound is `DraftLossQuestion.previewLimit`. Whitespace-only text still quotes nothing.
- **Stale rules / fail-closed**: `stillApplies(in:)` keeps each rule (`draftLoss(removing:)` for
  removal, `stillReplaces` for edit/open-replacement, `stillEvicts` for open-eviction, and `false`
  for `.leave`/`.removal` openings and for an open with no single loss); `.removeHost` compares
  `removalLosses(for:)`; `stillSaved(in: [HostProfile])` matches the named session and fails
  closed for `.disconnect`/`.removeHost`; `stillSaved(in: HostCatalog)` checks the whole host row
  and its grouped profiles; `askedAgain` rebuilds from the current connection or catalog row and
  marks `.remove`, `.edit`, `.removeHost` fresh answers `askedAgain: true` while an open re-asks
  with `askedAgain: false` (it has no re-ask note), exactly as before.
- **`DisconnectAnswer`**: `.disconnected` ends the owning connection; `.refused(fresh)` ends
  nothing and carries the fresh `.leave` question or `nil`.
- **Fixture output**: same five alert titles/messages and the same host-removal card title,
  message, drafts label, headings and button labels.

## Checks run (verbatim)

All from `/Users/clint/code/spaceport/.worktrees/1536-apple` unless noted.

```
$ just check-file-size
bash scripts/check-file-size.sh
All source files are within 1000 lines.

$ just check-sorted
python3 scripts/test_check_sorted.py
..........
----------------------------------------------------------------------
Ran 10 tests in 0.000s

OK
python3 scripts/check-sorted.py
All keep-sorted regions are sorted.

$ just check-conventions
python3 scripts/test_check_conventions.py
............
----------------------------------------------------------------------
Ran 12 tests in 0.017s

OK
python3 scripts/check-conventions.py

$ just format-check
cargo fmt --all -- --check

$ git diff --check
(no output, exit 0)

$ for f in <8 Sources files + 8 Tests files>; do xcrun swiftc -parse "$f"; done
(no output, exit 0 for all 16 files: the 7 changed/new Sources files — AlertFixture,
DraftLossQuestion, HomeAlerts, HostEditor, HostList, HostRemovalQuestionCard, SceneSessions — plus
unchanged DraftLoss.swift, parsed because the new type builds on its API and the harness compiles
it, and the 8 updated Tests files: DraftLossTests, EvictionQuestionTests, RemovalQuestionTests,
SavedSessionEditQuestionTests, DisconnectConfirmationTests, HostRemovalQuestionTests,
HostRemovalPreflightTests, SyntheticDraftFixtureTests)
```

### Throwaway typecheck + wording harness (outside the repo, not committed)

Local Xcode is 26.0.1 and cannot build the `SpaceportMobile` app target: `TerminalHeader.swift:7`
names `toolbarVerticalEdge` (iOS 27.1 SDK) and `SessionScreen` exceeds the type-checker limit, and
the app needs the Rust-generated `spaceport_mobile` bindings that only `mobile/build-apple`
produces. To still typecheck and exercise the new core, a temporary harness at
`/tmp/draftloss-harness/` compiled the **real** `DraftLoss.swift` and `DraftLossQuestion.swift`
against minimal stubs of the few app types they read (`HostProfile`, `SSHAddress`, `SavedHost`,
`SavedSession`, `HostCatalog`, `InputTarget`, `DraftDestination`, `DraftFile`, `DraftImage`,
`TerminalDraft`, `SeenAgent`, `SessionLanding`, `MobileConnection`, and a stub `SceneSessions`
carrying the real `answer(_:)` logic):

```
$ swiftc -swift-version 5 -warnings-as-errors -o harness \
    mobile/apple/Sources/DraftLoss.swift mobile/apple/Sources/DraftLossQuestion.swift \
    /tmp/draftloss-harness/stubs.swift /tmp/draftloss-harness/Harness.swift
(no output, exit 0 — warning-free under -warnings-as-errors)

$ /tmp/draftloss-harness/harness
69 lines "ok   ..." (titles, confirm labels, all five messages, all three re-ask notes,
preview bounds 80 vs 120, whitespace-only drafts, attachment lines, removal/edit/host-removal
previews, stale checks and re-ask flags for removal/open/edit/host-removal, stillSaved for
sessions and host rows including an added session, and DisconnectAnswer disconnected/refused)
all harness checks passed
```

The harness does not compile `HostList`, `SceneSessions` (the rest of it), `AlertFixture` or the
test targets; those are compiled only by CI `xcode-27`.

## Deferred to CI `xcode-27` (not run locally)

- `./mobile/build-apple --release` (Rust xcframework + XcodeGen) and the workflow's `xcodebuild`
  hermetic test run for the allowlisted suites, including the five updated topic classes,
  `DraftLossTests`, `SyntheticDraftFixtureTests`, `AlertCaptureTests` and
  `HostRemovalCardCaptureTests`.
- Real type-check of the app target (`HostList`, `SceneSessions`, `AlertFixture`, `HomeAlerts`,
  `HostEditor`, `HostRemovalQuestionCard`) and of the test targets against the generated
  `spaceport_mobile` module.
- The runtime SwiftUI alert/card captures (the fixture path is unchanged, so the captured images
  are expected to match the previous run).

## Limits

- No simulator or UI capture was run locally; the "no visible change" claim rests on identical
  strings, button order, accessibility identifiers and fixture construction, verified by the
  harness and by unchanged assertions.
- `SceneSessions`'s full file type-check, `HostList`'s SwiftUI modifiers and the XCTest targets
  were reviewed by hand and parsed, not compiled, under Xcode 26.0.1.

## Review follow-up

Docs-only fix round; no Swift changed. Both reviewers **APPROVE** `feat/1536-draft-loss-apple`.
Branch base is `51fad99ba4`; `SessionDestination.swift` is base content from #1565 and is not in
this branch's diff.

P2 notes recorded:

- (a) `HomeAlerts.swift` `DisconnectQuestionAlert` now reads its title as
  `request?.question.title ?? ""` (base used the static `DisconnectConfirmation.title`). While
  the alert is presented the string is identical (`Disconnect and discard draft?`); only a
  transient empty-title dismissal frame can occur, the same pattern the removal/open alerts
  already used.
- (b) `DraftLossQuestion.stillApplies(in:)` returns `false` for `.disconnect` by design:
  `SceneSessions.answer(_:)` owns that check against the owning connection and names the fresh
  question, as the code comment on the case records.
- (c) `HostRemovalQuestionTests:65` now compares two `DraftLossQuestion` values built by the same
  factory path (`sessions.removalQuestion(removing:from:)` and the test's `question` helper); it is
  a determinism check, and the batch rules stay pinned by the `drafts`, `losses`, `stillSaved` and
  `retirements` assertions in the same test.
- (d) Swift was parse-checked and the core was exercised by the throwaway harness; the full
  app-target type-check, the hermetic unit tests and the capture UI tests remain for CI
  `xcode-27`.
