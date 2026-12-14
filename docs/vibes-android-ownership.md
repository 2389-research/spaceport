# Keep Android controls in the app

**Decision for [#645](https://github.com/2389-research/spaceport/issues/645): keep `PhoneUi` in `:app`.**
The host list, Settings and agent picker already reuse its rows. Moving them to a
second Gradle module would not remove another implementation. The launcher widget
cannot use those rows. It runs in the launcher, not in the app window.

## What belongs together

| Where | What a person does | Who owns it |
|---|---|---|
| [Host details](../mobile/android/app/src/main/java/ai/spaceport/mobile/HostDetailScreen.kt), [Settings](../mobile/android/app/src/main/java/ai/spaceport/mobile/SettingsScreen.kt) and [agent picker](../mobile/android/app/src/main/java/ai/spaceport/mobile/AgentPicker.kt) | Read a heading, pick a row or press an action. | [PhoneUi](../mobile/android/app/src/main/java/ai/spaceport/mobile/PhoneUi.kt) draws the row, hides decorative artwork from accessibility and exposes named alternatives for swipes. Each screen supplies text and actions. |
| [Terminal](../mobile/android/app/src/main/java/ai/spaceport/mobile/TerminalScreen.kt) | Scroll across a strip of compact keys while typing. | Keep the strip with the terminal. A key in this strip is not the 48 dp action with accent text that `PhoneUi.button` provides. |
| [Draft](../mobile/android/app/src/main/java/ai/spaceport/mobile/TerminalDraftDialog.kt) and [history](../mobile/android/app/src/main/java/ai/spaceport/mobile/TerminalHistoryDialog.kt) | Confirm where to send text or browse earlier output. | Keep the dialogs separate. They share some spacing calculations, not the decision about where text goes. See [draft ownership](vibes-rust-boundary.md). |
| [Home screen widget](../mobile/android/app/src/main/java/ai/spaceport/mobile/AgentStatusWidget.kt) | Read how many agents need attention and when the count was observed. | Keep the [XML layout](../mobile/android/app/src/main/res/layout/agent_status_widget.xml) and `PendingIntent` actions with the widget. The launcher builds `RemoteViews` from resource IDs. Its layout has no field for a private terminal title. |

## What a missing badge means

The [#641 audit](https://github.com/2389-research/spaceport/issues/641) distinguishes two cases that look similar. These are source findings, not TalkBack results.

- **Name present, artwork missing.** In the `unbranded` fixture the agent still has a name. `PhoneUi.row` appends the state even without an image. For a named blocked agent, the state text is “Waiting for you”.
- **No agent name.** Browsing or searching can return a pane with no agent. The row uses the supplied detail alone. If the detail is blank, the row does not invent a state. The dot has no spoken description and uses three colors for six states. Check the containing row, not just its icon.

There are 11 `ui.row` calls across four files. That counts source lines, not paths a person can take: the picker routes several lists through the same `pane` function. It rebuilds the list when the query changes. Check whether TalkBack keeps its place after typing another letter.

## What to test before changing the controls

- **Text and spacing.** The app has no alternate resource directories for screen sizes or languages at this revision. Kotlin supplies the row colors. Text sizes use `sp`, but marks and padding use `dp`. Increase the font size on narrow and wide screens and check that the state remains visible. Check both themes. `PhoneUi` and `TerminalScreen` round positive dimensions alike; the two dialogs truncate them.
- **Right-to-left layout.** The swipe handler reads the layout direction. Try the same action in English and Arabic, then invoke its named accessibility action without swiping. Confirm both reach the same pane. Reading the handler does not prove the app mirrors correctly.
- **Isolation.** The [JVM tests](../mobile/android/app/src/test/java/ai/spaceport/mobile) cover agent search and draft destinations without drawing rows. The [device tests](../mobile/android/app/src/androidTest/java/ai/spaceport/mobile) include launcher checks. Neither proves how a picker row sounds. For that, use disposable rows with and without artwork and record the actual TalkBack output. Do not connect to a personal session.

Revisit packaging if a second Android target needs the same interactive rows and can test them without the app’s activity, credentials or terminal. Until then, keep one implementation and test the callers.

## Evidence

Reviewed `187b31b95`. Counted `ui.row` calls with `rg -n 'ui\.row\(' mobile/android/app/src/main/java` and compared `PhoneUi.row`, `AgentPicker`, the launcher layout and the test sources. Checked the linked paths locally. No Android build, JVM suite, emulator, TalkBack session or native capture ran for this decision.
