# Which interactions belong in shared Rust

[#642](https://github.com/2389-research/spaceport/issues/642), part of [#633](https://github.com/2389-research/spaceport/issues/633). Read beside [Vibes](vibes.md) and the [agent-status fixtures](vibes-fixtures/README.md).

This records one decision per mobile interaction: keep it in the native client, or extract it into [mobile Rust](../mobile/rust/Cargo.toml). The bar for extraction is the one in [Vibes](vibes.md#ownership): two real consumers with the same transition, a bounded interface an owner can test without a renderer, and a compatibility plan. No FFI record, method or enum changes here, and nothing visible changes, so this needs no mockup or capture.

## What both clients already share

Both are real clients: SwiftUI and UIKit on iPhone and iPad, Kotlin Views on Android. They share one Rust controller through UniFFI.

| Interaction | Shared today | iPhone and iPad | Android |
|---|---|---|---|
| Session projection | `MobileView`, `MobilePane`, `InputTarget` in [projection.rs](../mobile/rust/src/projection.rs) | [MobileConnection.swift](../mobile/apple/Sources/MobileConnection.swift) reads `view` | [SessionController.kt](../mobile/android/app/src/main/java/ai/spaceport/mobile/SessionController.kt) keeps a `Presentation` per view |
| Moving focus | `focusPane`, `goToPane`, `travelToPane` and the `Fence` in [projection.rs](../mobile/rust/src/projection.rs) | [GoToSheet.swift](../mobile/apple/Sources/GoToSheet.swift) waits on the view revision; [GoToPane.swift](../mobile/apple/Sources/GoToPane.swift) confirms on `goToArrival` | [AgentBoard.kt](../mobile/android/app/src/main/java/ai/spaceport/mobile/AgentBoard.kt) confirms on `goToArrival`; [AgentPicker.kt](../mobile/android/app/src/main/java/ai/spaceport/mobile/AgentPicker.kt) waits on the view revision |
| Terminal input | `sendText`, `sendPaste` and `checkDraftTarget` in [controller.rs](../mobile/rust/src/controller.rs) | [DirectPaneAttachment.swift](../mobile/apple/Sources/DirectPaneAttachment.swift) writes to one fenced channel | [TerminalSurface.kt](../mobile/android/app/src/main/java/ai/spaceport/mobile/TerminalSurface.kt) writes through the bridge |
| Host trust | `HostChallenge` in [projection.rs](../mobile/rust/src/projection.rs) | [VerifyHostView.swift](../mobile/apple/Sources/VerifyHostView.swift) | `ConnectionPhase.Trust` in [MainActivity.kt](../mobile/android/app/src/main/java/ai/spaceport/mobile/MainActivity.kt) |

## When a draft no longer points to the selected pane

Ownership follows that table. Rust owns the projection, the input fence and the stale checks on input; each client owns what the person typed, the attachment bytes, the destination label, keyboard focus and the trust decision. A shared reducer would take those values over from the clients, so it needs two matching transitions first.

Both phones run the same Rust code to stop input when a session is parked and to identify the pane that can receive input. Each phone decides when to ask the person to confirm a new destination. Both compare `HostChallenge` with the key saved on the phone and refuse a changed key.

Here are three examples with synthetic data.

1. **Park, then resume.** Parking advances `input_epoch` in [resume.rs](../mobile/rust/src/projection/resume.rs), so every target held before the park is stale. Apple renews the epoch when the person reopens Compose for the same terminal ([TerminalDraft.open](../mobile/apple/Sources/TerminalDraft.swift)); Android keeps the old destination and shows **Use selected pane** until the person retargets ([SessionDraft.present](../mobile/android/app/src/main/java/ai/spaceport/mobile/SessionDraft.kt)). Same refusal, different renewal point.
2. **Reconnect or a new connection.** A target carries its `connection`, and neither client's old target survives. Apple rechecks `view.inputTarget` before the attachment paste ([sendDraftAttachment](../mobile/apple/Sources/MobileConnection.swift)); Android resolves a session only for the current target ([sessionFor](../mobile/android/app/src/main/java/ai/spaceport/mobile/SessionController.kt)).
3. **A pane change while Go To is pending.** Rust reports `goToPending` and no `inputTarget`; foreign keys are dropped by `destination != target` in [TerminalSurface.kt](../mobile/android/app/src/main/java/ai/spaceport/mobile/TerminalSurface.kt), and Apple tears down the old attachment when its boot or pane no longer matches ([syncDirectPane](../mobile/apple/Sources/MobileConnection.swift)).

## Decisions

- **UniFFI projection: keep.** It is already the shared, data-only layer, and both clients read the same records. Extracting more would move view state or a renderer into Rust, which [Vibes](vibes.md#ownership) rules out. Interface to test it: the Rust cases under [tests/](../mobile/rust/src/tests) and the fixtures.
- **Destination-bound terminal drafts: keep native.** Two consumers exist, but their transitions differ: Apple renews an epoch on reopen while Android always asks for an explicit retarget, and Apple names a pane plus popup while Android names host, session, workspace, tab, pane and popup ([TerminalDraftDialog.name](../mobile/android/app/src/main/java/ai/spaceport/mobile/TerminalDraftDialog.kt)). A reducer would need a platform-shaped label and a per-platform confirmation rule, and both clients already test their own rule ([TerminalDraftTests.swift](../mobile/apple/Tests/TerminalDraftTests.swift), [SessionDraftTest.kt](../mobile/android/app/src/test/java/ai/spaceport/mobile/SessionDraftTest.kt)).
- **Native focus: keep native.** The transition is already in Rust, in the `Fence` and in `inputTarget`; what remains is keyboard focus, handoff and gesture, which differ by renderer (a Ghostty surface against a drawn canvas and the Android IME). Two renderer-specific handlers with nothing shared to test without a renderer fail the bar.
- **Host trust prompts: keep native.** `HostChallenge` is the shared data. The rules agree, and both refuse to replace a changed pin in place: Apple opens Host Details, Android offers **Review changed key** then **Forget key**; a write-once pin fails in [DeviceVault.trust](../mobile/apple/Sources/DeviceVault.swift) and [HostStore.trust](../mobile/android/app/src/main/java/ai/spaceport/mobile/HostStore.kt). Sharing the prompt would mean sharing a credential surface, and a new fingerprint state is a record change with its own compatibility plan — neither is proposed here.

None of the four needs a new shared surface, and none clears the bar for a shared reducer, so this record proposes no Rust change. A later proposal must add the compatibility plan for the UniFFI record it touches.

## A terminal draft is not ACP delivery

A draft is terminal input. `sendPaste` in [controller.rs](../mobile/rust/src/controller.rs) sends one addressed Paste, with Return in the same message when the person asked for it, and the daemon keeps the terminal. ACP delivery is a prompt to a chat session, queued behind the current turn in [session/commands.rs](../crates/spaceport-acp/src/session/commands.rs). Neither phone has that path: chat is deferred and prompts use the terminal ([mobile/README.md](../mobile/README.md)), including the Shortcuts **Compose Prompt** action ([SpaceportIntents.swift](../mobile/apple/Sources/SpaceportIntents.swift)). Failures, confirmations and stale rules here must not be reused for an ACP form, or the reverse.

## Status fixtures

The fixtures project `MobileView` and allow only `focus_pane` and `open_pane_menu`, with the daemon owning every terminal ([fixtures README](vibes-fixtures/README.md)). The [offline checker](../scripts/test_vibes_fixtures.py) checks the allowed actions. A draft paste is not one of the allowed status interactions and never changes a state word: a blocked agent stays a request for a person, not an approval.

## Evidence and limits

- Reviewed `d8a1ad2fa250887ab941ed8343b58d799000c41d` and compared it with `835db8f523` on main. `git merge-base` reported `ba307b20c`. `git diff 835db8f523 d8a1ad2fa -- mobile/rust/src/projection.rs` showed no changes. The wider mobile diff includes connection diagnostics, so the links above name files and functions rather than line numbers.
- Evidence: the sources, tests and commands above, read with `gh issue view 642`, `gh issue view 633`, `gh issue view 638`, `git show 835db8f523:<path>`, `git diff --stat 835db8f523 HEAD` and `grep`. A local path check verified the linked files and directories. The source comparisons were manual.
- Not run, and not claimed: no desktop, iPhone, iPad or Android build; no unit or device test; no VoiceOver or TalkBack pass; no real daemon traffic. The Apple and Android behavior above is read from source and their own tests, which is not the same as watching it.
