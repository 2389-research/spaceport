// ABOUTME: Asks Android's dialog before Disconnect ends a retained session with an unsent draft.
// ABOUTME: Keeps Cancel default, rechecks the answer, and re-asks on a changed session or draft.
package ai.spaceport.mobile

import android.app.Activity
import android.app.AlertDialog

/**
 * The dialog [DisconnectLeave] describes, shown before the session menu disconnects.
 *
 * Cancel is the default answer and writes nothing: the session keeps its draft, its attachment and
 * the pane it was written for. The question belongs to the activity that asked it and is stored
 * nowhere once it dismisses, so a rotation destroys it unanswered and no answer can outlive the
 * session it named.
 */
internal class DisconnectLeaveDialog(
    private val activity: Activity,
    private val host: HostProfile,
    private val draftOf: (HostProfile) -> SessionDraft?,
    private val disconnect: () -> Unit,
) {
    /** The question on screen, or null. Cleared as the question dismisses, so it holds nothing after. */
    private var shown: AlertDialog? = null

    /** Asks when the leave would discard an unsent draft, and disconnects at once when it would not. */
    fun ask() = proceed(DisconnectLeave.preflight(host, draftOf))

    private fun proceed(next: DisconnectStep) {
        // A rotating or finished activity takes its windows with it, and the activity's own
        // lifecycle destroys the question. Dismiss it here too rather than leave one that cannot be
        // answered, or answer after the activity it was asked from is gone.
        if (activity.isFinishing || activity.isDestroyed || activity.isChangingConfigurations) {
            dismiss()
            return
        }
        when (next) {
            DisconnectStep.Disconnect -> disconnect()
            DisconnectStep.Stay -> Unit
            is DisconnectStep.Ask -> show(next)
        }
    }

    val showing get() = shown?.isShowing == true

    fun dismiss() {
        val question = shown
        shown = null
        question?.dismiss()
    }

    private fun show(asked: DisconnectStep.Ask) {
        val question = AlertDialog.Builder(activity)
            .setTitle(DisconnectLeave.TITLE)
            .setMessage(DisconnectLeave.message(asked, host))
            .setNegativeButton(DisconnectLeave.CANCEL, null)
            .setPositiveButton(DisconnectLeave.CONFIRM) { _, _ ->
                proceed(DisconnectLeave.answer(asked, host, draftOf))
            }
            .create()
        // A tap outside the question never answers it. Cancel and the back gesture still dismiss it
        // without discarding anything, as a system alert does.
        question.setCanceledOnTouchOutside(false)
        question.setOnDismissListener { if (shown === question) shown = null }
        shown = question
        question.show()
        question.getButton(AlertDialog.BUTTON_NEGATIVE).requestFocus()
    }
}
