// ABOUTME: Asks Android's dialog before Disconnect ends a retained session with an unsent draft.
// ABOUTME: Keeps Cancel default, rechecks the answer, and asks again when the draft changed.
package ai.spaceport.mobile

import android.app.Activity
import android.app.AlertDialog

/**
 * The dialog [DisconnectLeave] describes, shown before the session menu disconnects.
 *
 * Cancel is the default answer and writes nothing: the session keeps its draft, its attachment and
 * the pane it was written for. The question belongs to the activity that asked it and is stored
 * nowhere, so a rotation dismisses it unanswered and no answer can outlive the session it named.
 */
internal class DisconnectLeaveDialog(
    private val activity: Activity,
    private val host: HostProfile,
    private val draftOf: (HostProfile) -> SessionDraft?,
    private val disconnect: () -> Unit,
) {
    /** Asks when the leave would discard an unsent draft, and disconnects at once when it would not. */
    fun ask() = proceed(DisconnectLeave.preflight(host, draftOf))

    private fun proceed(next: DisconnectStep) {
        if (activity.isFinishing || activity.isDestroyed || activity.isChangingConfigurations) return
        when (next) {
            DisconnectStep.Disconnect -> disconnect()
            DisconnectStep.Stay -> Unit
            is DisconnectStep.Ask -> show(next)
        }
    }

    private fun show(asked: DisconnectStep.Ask) {
        val dialog = AlertDialog.Builder(activity)
            .setTitle(DisconnectLeave.TITLE)
            .setMessage(DisconnectLeave.message(asked, host))
            .setNegativeButton(DisconnectLeave.CANCEL, null)
            .setPositiveButton(DisconnectLeave.CONFIRM) { _, _ ->
                proceed(DisconnectLeave.answer(asked, host, draftOf))
            }
            .create()
        // A tap outside the question never answers it. Cancel and the back gesture still dismiss it
        // without discarding anything, as a system alert does.
        dialog.setCanceledOnTouchOutside(false)
        dialog.show()
        dialog.getButton(AlertDialog.BUTTON_NEGATIVE).requestFocus()
    }
}
