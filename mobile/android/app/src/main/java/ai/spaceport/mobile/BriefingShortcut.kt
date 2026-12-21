// ABOUTME: Names the hardware keyboard shortcut that opens a Briefing row's existing terminal.
// ABOUTME: Matches the chord as a pure value and routes it through the same Terminal request controls use.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.InputTarget
import uniffi.spaceport_mobile.MobileView

/** The keycap the Briefing Terminal controls show for the hardware keyboard shortcut. */
internal const val BRIEFING_TERMINAL_SHORTCUT = "Ctrl+Enter"

/** The same chord in words a screen reader speaks. */
internal const val BRIEFING_TERMINAL_SHORTCUT_SPOKEN = "Control plus Enter"

/** The Terminal control's name while no row is chosen, stating the same shortcut. */
internal const val BRIEFING_TERMINAL_IDLE_SPEECH = "Terminal. Shortcut: Control plus Enter."

/**
 * One hardware keyboard key press a Briefing screen reads, as a pure value.
 *
 * The activity maps Android's `KeyEvent` to this value, so the roster's and detail's rule and its
 * tests read no Android class. [enter] is the Enter key, the main one or the numeric keypad's;
 * the other fields are the modifiers Android reported pressed with it.
 */
internal data class BriefingKeypress(
    val enter: Boolean = false,
    val ctrl: Boolean = false,
    val alt: Boolean = false,
    val shift: Boolean = false,
    val meta: Boolean = false,
)

/**
 * Whether [press] is the Briefing Terminal shortcut: Enter with Control held and no other modifier.
 *
 * Every other key and combination stays with the focused control, so the shortcut never takes
 * Enter's ordinary activation of a row or a button and never receives a terminal key: no Briefing
 * screen answers while the terminal is showing.
 */
internal fun briefingTerminalShortcut(press: BriefingKeypress): Boolean =
    press.enter && press.ctrl && !press.alt && !press.shift && !press.meta

/**
 * The agent-specific name one Briefing Terminal control answers with, including the shortcut.
 *
 * The name identifies the session the control opens, as the Terminal controls already did, and
 * states the chord a hardware keyboard user can press instead.
 */
internal fun briefingTerminalSpeech(name: String): String =
    "Open the existing terminal for $name. Shortcut: $BRIEFING_TERMINAL_SHORTCUT_SPOKEN."

/**
 * What one hardware keyboard press on a Briefing screen asked for.
 */
internal sealed interface BriefingShortcutAnswer {
    /**
     * The press is not the Terminal shortcut, a held repeat, or a screen that does not answer it,
     * so the key is left to the focused control or the window.
     */
    data object Passed : BriefingShortcutAnswer

    /**
     * The shortcut asked the same Terminal request the controls ask, and [choice] is its answer:
     * a ready walk row for the exact pane, the reason the terminal is withheld, no chosen row, or
     * a visit already in hand.
     */
    data class Requested(val choice: BriefingTerminalChoice) : BriefingShortcutAnswer
}

/**
 * The roster's Terminal shortcut for the row [key] the keyboard focused while the roster was
 * showing, picked at [position], or [BriefingShortcutAnswer.Passed] for another press.
 *
 * [key] is the [RosterKey] the focused row carries, so two rows named alike stay two sessions and
 * the shortcut opens the focused row's own pane; a null [key] means no row held focus, so the
 * request is the one the roster's Terminal control makes for the selected row. Both paths ask
 * [BriefingRosterScreen] for the route against [view] in [generation] again, and only a ready
 * answer carries the existing walk's own row. [draft] is the unsent draft's destination at this
 * moment, recorded for the return only and never carrying its text or permission to send. A held
 * repeat changes nothing.
 */
internal fun briefingRosterShortcut(
    press: BriefingKeypress,
    repeat: Boolean,
    screen: BriefingRosterScreen,
    host: HostProfile,
    view: MobileView,
    generation: Long,
    key: RosterKey?,
    position: Int = 0,
    draft: InputTarget? = null,
): BriefingShortcutAnswer {
    if (repeat || !briefingTerminalShortcut(press)) return BriefingShortcutAnswer.Passed
    val choice =
        if (key == null) screen.openTerminal(host, view, generation, position, draft)
        else screen.openTerminalFor(key, host, view, generation, position, draft)
    return BriefingShortcutAnswer.Requested(choice)
}

/**
 * The detail screen's Terminal shortcut for the row the detail shows, picked at [position], or
 * [BriefingShortcutAnswer.Passed] when no detail is open or the press is another key.
 *
 * The request is the one the detail's Terminal control makes: [BriefingRosterScreen.openTerminal]
 * asks the route again for the detail's selection against [view] in [generation], so a row a
 * reconnect left behind is withheld with its reason. [draft] is the unsent draft's destination at
 * this moment, recorded for the return only. A held repeat changes nothing.
 */
internal fun briefingDetailShortcut(
    press: BriefingKeypress,
    repeat: Boolean,
    screen: BriefingRosterScreen,
    host: HostProfile,
    view: MobileView,
    generation: Long,
    position: Int = 0,
    draft: InputTarget? = null,
): BriefingShortcutAnswer {
    if (repeat || !briefingTerminalShortcut(press) || screen.detailSelection() == null) {
        return BriefingShortcutAnswer.Passed
    }
    return BriefingShortcutAnswer.Requested(screen.openTerminal(host, view, generation, position, draft))
}
