# Android draft-loss confirmation consolidation (#1536)

Base `51fad99ba44dc205fbe0e5d8ee6515986b8f5916` (`origin/main`), branch
`feat/1536-draft-loss-android`, worktree
`/Users/clint/code/spaceport/.worktrees/1536-android`.

This change is a structural refactor of the Android draft-loss confirmation code only
(`mobile/android`). It replaces the separate approval, copy and dialog types with one
confirmation shape per layer, and keeps every copy string and stale predicate identical
except for the one intentional dialog-control improvement recorded below. There is no
visible change, so no mockup artifact is needed for the Android side. Swift/iOS and
`mobile/rust` were not touched.

## Unified type shape

- `DraftLoss.kt` holds the nonvisual policy:
  - `DraftLeave` (`Preserved`, `Empty`, `Discard`) and `DraftLossPolicy.decide` /
    `DraftLossPolicy.permits(leave, draft, retainsDraft)` are unchanged.
  - One `DraftLossAction` sealed interface names the leave:
    `Disconnect(host)`, `Remove(host)`, `RemoveHost(hosts)`,
    `EditHost(older, moved)`, `ForgetKey(endpoint, pin, hosts)`,
    `Rename(older, next)`, `Open(opening, victim)` and `HomeClose(host, phase)`.
    `ForgetKey.pin` is nullable so a cleared pin reads as a different forget.
  - One `DraftLossApproval(action, drafts)` with `DraftLossEntry(host, draft)`.
  - `DraftLossPolicy.preflight(action, draftOf)` is the single switch that derives the
    bound drafts for every action, and `DraftLossPolicy.permits(approval, now, draftOf)`
    is the single stale predicate switch. `now` is the same action rebuilt from the
    caller's state at answer time; per-action checks are:
    - Disconnect / Remove: same host and the one draft still discards.
    - RemoveHost: same host set, the same hosts still discard, every approved draft
      still matches (gained, sent, closed or edited draft refuses all).
    - EditHost: same `older` set and `moved` destination, plus the batch rule.
    - ForgetKey: same endpoint, same `pin` and host set, plus the batch rule.
    - Rename: same `older` and `next`, plus the batch rule on `older`.
    - Open: same `opening` and `victim` (the caller re-derives the victim from the
      current retained order) and the victim draft still discards.
    - HomeClose: same host and the approved discard still matches; the phase is
      deliberately not compared, matching the old answer rule where a phase that parks
      again or stops closing lets Home go instead of asking again.
  - `DraftLossPolicy.endpointBatch` and `DraftLossPolicy.siblingBatch` carry the two
    trusted-key batch helpers.
  - `DisconnectStep`/`DraftLossDisconnect` and `HomeCloseStep`/`DraftLossHomeClose` keep
    the exact step machine (including re-ask on refusal and `Stay`/`Leave`).
- `DraftLossQuestion.kt` is the one question/copy type: `action`, `losses`,
  `askedAgain`, `title`, `message`, `confirm`, `refused` and `drafts` (each a
  `DraftLine` with `who`, `destination`, `text`, `attachment` and the quoted `lines`).
  `DraftQuote` (`LIMIT = 160` and code-point-safe `preview`) lives in this file, and all
  titles, confirm labels, refusals, re-ask notes and singular/plural helpers
  (`draftWord`, `sessionWord`, `savedSessions`, `listWords`, `stays`) are preserved
  byte-for-byte.
- `DraftLossAsk.kt` is the one `AlertDialog` driver replacing `ForgetAsk`, `EvictionAsk`,
  `HomeCloseAsk` and `DisconnectLeaveDialog`. It keeps the Cancel default focus,
  `setCanceledOnTouchOutside(false)`, the activity-lifecycle guards, stale-answer toasts
  and the scrollable eviction and multi-draft bodies with the same accessibility headings.
  - One intentional control improvement: the old `DisconnectLeaveDialog` ran its answer
    inside the positive-button listener without dismissing the dialog first, so a stale
    re-ask could stack a second dialog over the first. `DraftLossAsk.present()` now
    dismisses before `onConfirm`, so a re-ask replaces the dialog. The answer semantics
    are identical; the stacked-dialog bug is gone.
- Kept as supporting types: `HomeLeavePolicy.kt` (`HomeExit` classifier), `SessionDraft.kt`
  (`DraftOwner`), `RetainedSessions.kt`.

## Merged and deleted

Removed 17 files (all content folded into the three files above):

`DraftLossPolicy.kt`, `DraftQuote.kt`, `RetainedLeave.kt`, `RetainedForget.kt`,
`RetainedEviction.kt`, `ForgetKeyDraft.kt`, `HostEditDraft.kt`, `RenameDraft.kt`,
`ForgetQuestion.kt`, `EvictionQuestion.kt`, `RenameQuestion.kt`, `DisconnectLeave.kt`,
`HomeCloseLeave.kt`, `ForgetAsk.kt`, `EvictionAsk.kt`, `HomeCloseAsk.kt`,
`DisconnectLeaveDialog.kt`.

## Call sites updated

- `MainActivity.kt`: one `draftLoss = DraftLossAsk(this) { phone.sessions[it]?.draft }`
  replaces `eviction`, `disconnectQuestion`, `homeClose` and `forgetAsk`; `shortcutBlocked`
  and `onDestroy` use it; `open`, `goHome`, `launchShortcut`, `reviewChangedKey`,
  `endpointSessions` and the Session-menu Disconnect item call the unified driver; the
  key batch helpers move to `DraftLossPolicy`.
- `HostDetailScreen.kt`: takes the shared `DraftLossAsk` and calls `showRemoveHost`,
  `showRemove`, `showRename`, `showEditHost` and `showForgetKey`; the stale session toast
  uses `DraftLossQuestion.REMOVE_REFUSED`.

## Tests updated (coverage kept)

- Unit topic tests kept and updated to the unified types: `RetainedLeaveTest`,
  `RetainedForgetTest`, `RetainedEvictionTest`, `ForgetKeyDraftTest`, `HostEditDraftTest`,
  `RenameDraftTest`, `ForgetQuestionTest`, `EvictionQuestionTest`, `RenameQuestionTest`,
  `DisconnectLeaveTest`, `HomeCloseLeaveTest`. `DraftLossPolicyTest`,
  `HomeLeavePolicyTest` and `SessionDraftTest` are unchanged.
- Instrumented `RetainedDraftSceneTest` now builds one `DraftLossAsk` and drives it
  through `showHomeClose`, `showRemoveHost`, `showRename`, `showRemove`, `showOpen` and
  `showDisconnect`; it uses the `DraftLossQuestion` constants for titles and labels.

## Checks run (verbatim)

```text
$ git diff --check
(no output, exit 0)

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
[exit 0]
```

A Kotlin bracket/paren balance check over the changed and kept Kotlin files also passed
(`all 17 files balanced`), and a repository grep finds no reference to the
deleted type names in production or test Kotlin.

## Not run

- Gradle/Kotlin compile and JVM unit tests (`:app:testDebugUnitTest`), the debug build
  (`:app:assembleDebug`) and the instrumented `RetainedDraftSceneTest`
  (`:app:connectedDebugAndroidTest`): this machine has no Java runtime (`/usr/bin/java
  -version` reports “Unable to locate a Java Runtime”), no Android SDK (`ANDROID_HOME`
  unset, no `~/Library/Android/sdk`), no Android Studio and no `gradle`. There is no PR
  Android CI job to run them remotely.
- Android Kotlin IS compiled by `.github/workflows/android-release.yml:99`
  (`./mobile/android/gradlew -p mobile/android :app:assembleRelease :app:bundleRelease`),
  but that workflow runs after the `macOS signed preview` tag workflow and only on tagged
  release builds — nothing compiles the Android sources on a PR, so the first automated
  compile of these sources is a release build.
- `just check-file-size`, `just check-sorted` and `just check-conventions` do not scan
  Kotlin (`check-file-size.sh` covers `.rs/.py/.sh/.swift`; `check-sorted` covers
  `.rs/.toml/.py/.sh`), so passing them does not validate the Kotlin edits.

Every call site, constructor and string was checked by static reading against the
original sources; the first real gate is still a local Android Studio/Gradle build (or
the tagged release build above).

## Review follow-up

Both reviewers APPROVE `feat/1536-draft-loss-android` (base `51fad99ba4`) with no P0/P1
findings. P2 notes, all accepted without code changes:

- The `ForgetKey` `endpoint` check in `DraftLossPolicy.permits` is inert at its only call
  site: the driver passes the same captured `host.endpoint` on both sides. It is kept as
  stated intent and can be dropped later.
- One shared `DraftLossAsk.showing` guard (previously one per dialog class) is equivalent,
  because the dialogs are modal and `shortcutBlocked()` already gated on the union.
- `RemoveHost`/`EditHost` derive the saved-session count from the host-set size; that is
  identical to `group.sessions.size` because `HostStore.profiles()` keys unique encoded
  profiles.
- The parity gap on cross-action refusal tests for `HomeClose`/`Open` predates this
  refactor.
- Kotlin remains uncompiled and unrun here (no Java runtime, no Android SDK, and no PR
  Android CI job).
