// ABOUTME: Asks Android's dialog before a catalog change ends a retained session with an unsent draft.
// ABOUTME: Keeps Cancel default, then writes only while the saved session and draft still agree.
package ai.spaceport.mobile

import android.app.Activity
import android.app.AlertDialog

/** What one question shows: its title, its text, the answer that discards, and the words for a refusal. */
private class Asked(
    val title: String,
    val message: String,
    val confirm: String,
    val refused: String,
)

/**
 * The dialog the draft questions describe, shown before a catalog change ends a retained session.
 *
 * Removing a saved session closes its retained controller, and so does the older session a rename
 * replaces: `Pages.addSession` writes the new profile and forgets the older one, and
 * `SessionController.close` clears the only copy of a draft. Either way an unsent draft, its
 * attachment and the pane it was written for would go with the session. [RetainedForget] and
 * [RenameDraft] bind an answer to the action, the sessions and the draft's exact contents; [show]
 * asks only while that approval names a draft. Nothing leaves the catalog until the person presses
 * the positive button, and the write runs then only while the saved sessions, the new name, the
 * retained drafts and the answer still agree. A stale answer toasts and writes nothing, and asking
 * again describes what the change would discard then.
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
        if (!canAsk(activity)) return true
        val approval = RetainedForget.preflight(
            RetainedLeave.Action.Forget,
            listOf(session),
            draftOf,
        ) ?: return false
        return ask(
            activity,
            Asked(
                ForgetQuestion.title(session),
                ForgetQuestion.message(approval, session, draftOf(session)?.label.orEmpty()),
                ForgetQuestion.CONFIRM,
                ForgetQuestion.REFUSED,
            ),
            answerHolds = {
                session in pages.hosts.profiles() &&
                    RetainedForget.permits(
                        approval,
                        RetainedLeave.Action.Forget,
                        listOf(session),
                        draftOf,
                    )
            },
            write = forget,
        )
    }

    /**
     * Asks when renaming [older] to [next] would discard the draft the saved session holds now.
     *
     * Returns true when that save must wait for an answer, or when the activity is going away; the
     * caller must not save [next] then. It returns false when the rename discards nothing, so the
     * caller saves at once. [save] runs only from the positive button of a question whose answer
     * still names this new name and this older session, and only while the new name is still free.
     */
    fun show(
        activity: Activity,
        older: HostProfile,
        next: HostProfile,
        save: () -> Unit,
    ): Boolean {
        if (!canAsk(activity)) return true
        val approval = RenameDraft.preflight(older, next, draftOf) ?: return false
        val question = RenameQuestion.of(approval, draftOf(older)?.label.orEmpty())
        return ask(
            activity,
            Asked(question.title, question.message, question.confirm, question.refused),
            answerHolds = {
                older in pages.hosts.profiles() &&
                    next !in pages.hosts.profiles() &&
                    RenameDraft.permits(approval, older, next, draftOf)
            },
            write = save,
        )
    }

    /** False while a question is up or the activity is going away, when nothing may be written. */
    private fun canAsk(activity: Activity): Boolean =
        !showing && !activity.isFinishing && !activity.isDestroyed &&
            !activity.isChangingConfigurations

    private fun ask(
        activity: Activity,
        words: Asked,
        answerHolds: () -> Boolean,
        write: () -> Unit,
    ): Boolean {
        val question =
            AlertDialog.Builder(activity)
                .setTitle(words.title)
                .setMessage(words.message)
                .setNegativeButton(ForgetQuestion.CANCEL, null)
                .setPositiveButton(words.confirm, null)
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
            if (answerHolds()) write() else pages.toast(words.refused)
        }
        return true
    }
}
