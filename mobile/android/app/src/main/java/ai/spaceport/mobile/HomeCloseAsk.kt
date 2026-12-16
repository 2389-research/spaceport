// ABOUTME: Asks Home's draft question on Android before a leave closes the retained session.
// ABOUTME: Leaves only on a matching answer, and asks again when the phase or draft changed since.
package ai.spaceport.mobile

import android.app.Activity
import android.app.AlertDialog

/**
 * The question [HomeCloseLeave] words, shown before Back or Home closes a session with a draft.
 *
 * [show] preflights the leave and asks only when it would discard an unsent draft, so parking a
 * connected session and leaving one already parked still ask nothing. Nothing leaves the terminal
 * until the person presses the positive button, and [leave] runs then only while that answer still
 * matches: a session that can park again keeps its draft, and an edited, retargeted, replaced, sent
 * or closed draft is a new question. Cancel, the back gesture and rotation leave the session and
 * every part of its draft as they stand, because the question belongs to the activity that asked it
 * and is stored nowhere once it dismisses.
 */
internal class HomeCloseAsk {
    /** The question on screen, or null. Cleared as the question dismisses, so it holds nothing after. */
    private var shown: AlertDialog? = null

    val showing get() = shown?.isShowing == true

    fun dismiss() {
        val question = shown
        shown = null
        question?.dismiss()
    }

    /**
     * Asks when Home would close [host] and discard the draft it holds now, and returns true when
     * the person must answer first.
     *
     * It returns false when that leave discards nothing, so the caller leaves at once instead.
     * [leave] is called only while [host] is still the selected session, so an answer can never leave
     * a session the person did not answer about.
     */
    fun show(
        activity: Activity,
        phone: RetainedPhone,
        host: HostProfile,
        leave: () -> Unit,
    ): Boolean {
        if (showing) return true
        val phaseOf = { session: HostProfile -> phone.sessions[session]?.phase }
        val draftOf = { session: HostProfile -> phone.sessions[session]?.draft }
        val asked =
            HomeCloseLeave.preflight(phaseOf(host), draftOf(host)) as? HomeCloseStep.Ask
                ?: return false
        ask(activity, phone, host, asked, phaseOf, draftOf, leave)
        return true
    }

    private fun ask(
        activity: Activity,
        phone: RetainedPhone,
        host: HostProfile,
        asked: HomeCloseStep.Ask,
        phaseOf: (HostProfile) -> ConnectionPhase?,
        draftOf: (HostProfile) -> SessionDraft?,
        leave: () -> Unit,
    ) {
        // A rotating or finished activity takes its windows with it, and the activity's own
        // lifecycle destroys the question. Leave it asked rather than show one that cannot be
        // answered, or answer after the activity it was asked from is gone.
        if (activity.isFinishing || activity.isDestroyed || activity.isChangingConfigurations) return
        val question =
            AlertDialog.Builder(activity)
                .setTitle(HomeCloseLeave.TITLE)
                .setMessage(HomeCloseLeave.message(asked, host))
                .setNegativeButton(HomeCloseLeave.CANCEL, null)
                .setPositiveButton(HomeCloseLeave.CONFIRM, null)
                .create()
        // A tap outside the question never answers it. Cancel and the back gesture still dismiss it
        // without discarding anything, as a system alert does.
        question.setCanceledOnTouchOutside(false)
        question.setOnDismissListener { if (shown === question) shown = null }
        shown = question
        question.show()
        // Cancel holds the focus, so neither a drag nor a stray key press leaves the session.
        question.getButton(AlertDialog.BUTTON_NEGATIVE).requestFocus()
        val owner = phone.sessions[host] ?: return dismiss()
        question.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener {
            if (shown !== question || !showing) return@setOnClickListener
            dismiss()
            if (phone.selected != host || phone.sessions[host] !== owner) return@setOnClickListener
            if (activity.isDestroyed || activity.isFinishing || activity.isChangingConfigurations) return@setOnClickListener
            when (val next = HomeCloseLeave.answer(asked, phaseOf(host), draftOf(host))) {
                is HomeCloseStep.Ask -> ask(activity, phone, host, next, phaseOf, draftOf, leave)
                HomeCloseStep.Leave -> if (phone.selected == host) leave()
            }
        }
    }
}
