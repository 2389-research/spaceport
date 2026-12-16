// ABOUTME: Asks Android's dialog before Remove ends a retained session with an unsent draft.
// ABOUTME: Keeps Cancel default, then removes only while the saved session and draft still agree.
package ai.spaceport.mobile

import android.app.Activity
import android.app.AlertDialog

/**
 * The dialog [ForgetQuestion] describes, shown before one saved session is removed.
 *
 * Removing a saved session closes its retained controller, and `SessionController.close` clears the
 * only copy of the session's draft, so an unsent draft, its attachment and the pane it was written
 * for would go with it. [RetainedForget] binds an answer to the action, the session and the draft's
 * exact contents; [show] asks only while that approval names a draft. Nothing leaves the catalog
 * until the person presses the positive button, and the removal runs then only while the saved
 * session, the retained drafts and the answer still agree. A stale answer toasts and removes
 * nothing, and choosing Remove again asks about the draft as it is then.
 *
 * Cancel is the default answer and writes nothing: the saved session keeps its draft, its
 * attachment and the pane it was written for. The question belongs to the activity that asked it and
 * is stored nowhere once it dismisses, so a rotation destroys it unanswered and no answer outlives
 * the session it named.
 */
internal class ForgetAsk(
    private val pages: Pages,
    private val draftOf: (HostProfile) -> SessionDraft?,
) {
    /** The question on screen, or null. Cleared as the question dismisses, so it holds nothing after. */
    private var shown: AlertDialog? = null

    val showing get() = shown?.isShowing == true

    fun dismiss() {
        val question = shown
        shown = null
        question?.dismiss()
    }

    /**
     * Asks when removing [session] would discard the draft its retained session holds now.
     *
     * Returns true when the person must answer first, or when the activity is going away and no
     * question can be answered; the caller must not remove [session] then. It returns false when
     * that removal discards nothing, so the caller shows its own removal dialog instead. [forget]
     * runs only from the positive button of a question whose answer still matches.
     */
    fun show(activity: Activity, session: HostProfile, forget: () -> Unit): Boolean {
        if (showing) return true
        if (activity.isFinishing || activity.isDestroyed || activity.isChangingConfigurations) return true
        val approval = RetainedForget.preflight(
            RetainedLeave.Action.Forget,
            listOf(session),
            draftOf,
        ) ?: return false
        val question =
            AlertDialog.Builder(activity)
                .setTitle(ForgetQuestion.title(session))
                .setMessage(
                    ForgetQuestion.message(approval, session, draftOf(session)?.label.orEmpty())
                )
                .setNegativeButton(ForgetQuestion.CANCEL, null)
                .setPositiveButton(ForgetQuestion.CONFIRM, null)
                .create()
        // A tap outside the question never answers it. Cancel and the back gesture still dismiss it
        // without discarding anything, as a system alert does.
        question.setCanceledOnTouchOutside(false)
        question.setOnDismissListener { if (shown === question) shown = null }
        shown = question
        question.show()
        // Cancel holds the focus, so neither a drag nor a stray key press discards the draft.
        question.getButton(AlertDialog.BUTTON_NEGATIVE)?.requestFocus()
        question.getButton(AlertDialog.BUTTON_POSITIVE)?.setOnClickListener {
            if (shown !== question || !showing) return@setOnClickListener
            dismiss()
            if (activity.isDestroyed || activity.isFinishing || activity.isChangingConfigurations) {
                return@setOnClickListener
            }
            val stillSaved = session in pages.hosts.profiles()
            val answerHolds =
                RetainedForget.permits(approval, RetainedLeave.Action.Forget, listOf(session), draftOf)
            if (stillSaved && answerHolds) forget() else pages.toast(ForgetQuestion.REFUSED)
        }
        return true
    }
}
