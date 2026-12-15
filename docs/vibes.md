# 2389 Vibes

[Roadmap](https://github.com/2389-research/spaceport/issues/633) · [Search the component catalog](https://artifacts.folk-fujita.ts.net/p/spaceport-widget-catalog/) · [Desktop inventory](../crates/spaceport-widgets/README.md)

Vibes is Spaceport’s design system. Share what a control means, not how each operating system draws it. A person who sees “Waiting for you” should understand which agent needs attention, with or without color, on a phone or a desktop. They need not see the same icon, font size or menu.

## Ownership

- Desktop: `spaceport-widgets` and the specialized GPUI kits. `gpui-2389-vibes` is the [planned internal package name](https://github.com/2389-research/spaceport/issues/631), not a dependency to install.
- iPhone and iPad: SwiftUI and UIKit. Keep Dynamic Type, VoiceOver, keyboard handling and size-class decisions native. Check compact and regular layouts separately.
- Android: Kotlin and Android Views. Preserve font scaling, TalkBack, insets and input connections. Do not introduce Compose just to share a name.
- [Mobile Rust](../mobile/rust/Cargo.toml) owns controller data shared through UniFFI, not view objects. Keep platform gestures, layout and focus out of Rust. Share an interaction reducer only after two callers demonstrate identical transitions and an owner can test them without a renderer.

These are existing implementations, not three new packages. Before extracting mobile code, show two production uses on that platform, an isolated native example, a measurable maintenance benefit and an accessible fallback. An example alone is not a second use. Keep desktop and mobile builds independent. No new public package, mobile GPUI dependency, remote control path or changes to terminal colors.

## Design roles

This source audit names candidate roles, not literal constants to ship. See [desktop themes](../crates/spaceport-settings/src/theme.rs), [status paint](../crates/spaceport-sidebar/src/agents.rs), [Apple session chrome](../mobile/apple/Sources/AgentRail.swift) and [Android PhoneUi](../mobile/android/app/src/main/java/ai/spaceport/mobile/PhoneUi.kt). The examples describe these surfaces, not every screen. See [what each role means on screen](vibes-roles.md) for examples, including how to check a blocked agent without relying on color.

| Role | Desktop | iPhone and iPad | Android | Decision or gap |
|---|---|---|---|---|
| text.primary | Theme.foreground | primary label | PhoneUi.ink | Share the role. Preserve system contrast and desktop theme choice. |
| text.secondary | Theme.subtext() | secondary label | PhoneUi.muted | Check contrast over both background and raised surfaces. |
| surface.raised | Theme.surface | secondarySystemBackground for session sidebar | PhoneUi.panel | Android uses fixed RGB here. Test light and dark system settings before proposing a change. |
| action.accent | Theme.primary() | accentColor | PhoneUi.accent | Accent alone cannot distinguish a primary action from attention. |
| agent.attention | AgentStatus via status_style | SessionChrome.waiting | blocked maps to accent | Pair with a readable state. Never infer approval or urgency from a color. |
| agent.working | status_indicator | PaneActivity.working.color | PhoneUi.row working color | Check nonanimated and screen-reader alternatives. |
| type.body | configured font | SwiftUI text styles and explicit keycap sizes | PhoneUi.text with scaled text size | Share intent, not a fixed point or pixel size. Inspect clipping at large text sizes. |
| spacing.control | GPUI padding and hit areas | native padding and hit regions | PhoneUi.dp | Measure hit area separately from icon size. Check RTL and keyboard focus. |
| icon.agent | AgentIcon | AgentBadge | agentBrand | Keep native assets and text fallbacks. Verify accessible names on the containing row. |
| motion.feedback | spaceport-motion | native transitions | native View behavior | No cross-platform duration contract. Verify reduced motion on each platform. |

## First pilot: agent status

Follow the [existing projection](../mobile/rust/src/projection.rs) and desktop snapshot. Exercise working, blocked, done, idle, unknown, missing brand, stale observation and disconnected states with synthetic data. Distinguish stale data from a live idle agent. A blocked status is not an approval prompt. Never derive state from an icon, local timer or a label.

Android’s `PhoneUi.row` derives the dot from `status` but only adds the branded state text when a brand name exists. Check the caller-supplied detail and accessibility tree before concluding an unbranded row is missing a label. Apple’s `AgentBadge` hides decorative artwork; check the containing row with VoiceOver. On desktop verify the equivalent accessible name independently of motion. These are inspection questions, not reproduced failures.

Capture the same fixtures on desktop, iPhone, iPad and Android with long labels, increased text size, RTL and no color cues. Record app revision, OS, device, input method and pass/fail/blocked/not run for each. No runtime parity is claimed by this inventory. Review a mockup before changing visible behavior. Preserve host verification, exact draft targets and explicit confirmation; neither a catalog example nor a shared token may submit an action.

## Native inventory

Source reading only. The catalog resolves each declaration in the corresponding native source directory and links to the pinned revision. Scope is relative to that client. A shared Android helper is not a cross-platform library.

| Control | Scope | Platform | Source | Symbol | Use and verification |
|---|---|---|---|---|---|
| Session colors | Shared | Apple | AgentRail.swift | SessionChrome | Resolve adaptive colors for the session. Verify contrast in both appearances. |
| Agent artwork | Shared | Apple | AgentBadge.swift | AgentBadge | Use the text fallback for unknown artwork. Verify the parent announces identity. |
| Agent row label | Specialized | Apple | AgentSelectorLabel.swift | AgentSelectorLabel | Check status and truncated names at large Dynamic Type sizes. |
| Agent rail | Specialized | Apple | AgentRail.swift | AgentRail | Keep pane switching separate from sending input. Check VoiceOver order. |
| Session browser | Specialized | Apple | GoToSheet.swift | GoToSheet | Test keyboard filtering and cancellation on both compact and regular layouts. |
| Host editor | Specialized | Apple | HostEditor.swift | HostEditor | Check field labels and selected login method. Never copy credentials into examples. |
| Host trust prompt | Local | Apple | VerifyHostView.swift | VerifyHostView | Distinguish unknown and changed fingerprints without relying on red. |
| Terminal keys | Specialized | Apple | SessionToolbar.swift | SessionToolbar | Check key paging, hardware keyboard and rotation separately on iPhone and iPad. |
| Draft composer | Specialized | Apple | DraftComposer.swift | DraftComposer | Exercise inline and sheet layouts. Preserve the target across layout changes. |
| Terminal input bridge | Local | Apple | TerminalInput.swift | TerminalInput | Keep UIKit input behavior native. Check composition and focus handoff. |
| View factory | Shared | Android | PhoneUi.kt | PhoneUi | Use existing label, row and button helpers. Check density and font scale independently. |
| Agent identity art | Shared | Android | AgentBrand.kt | agentBrand | Check unknown identity and the text fallback in the parent. |
| Agent browser | Specialized | Android | AgentPicker.kt | AgentPicker | Verify filtering and TalkBack focus after roster changes. |
| Host details | Specialized | Android | HostDetailScreen.kt | HostDetailScreen | Check long hostnames and trust information using fake values. |
| Terminal key catalog | Specialized | Android | TerminalKeys.kt | TerminalKey | Distinguish the saved key identity from its visible cap and action. |
| Toolbar editor | Specialized | Android | SettingsScreen.kt | ToolbarKeyEditor | Verify reordering and focus after a configuration change. |
| Draft dialog | Specialized | Android | TerminalDraftDialog.kt | TerminalDraftDialog | Check explicit destination changes and cancellation. Do not share terminal drafts with ACP forms. |
| Pane actions | Local | Android | PaneActionMenu.kt | PaneActionMenu | Preserve the selected target and all confirmations. |
| Keyboard input connection | Local | Android | TerminalInputConnection.kt | TerminalInputConnection | Verify composition, deletion and commit with the native IME. |
| Terminal trackpad | Local | Android | TerminalTrackpad.kt | TerminalTrackpad | Keep gesture thresholds local. Check edge movement at several densities. |
