// ABOUTME: Asks Android's dialog before a removal, an edit or a key forget ends retained drafts.
// ABOUTME: Keeps Cancel default, then writes only while the sessions, pin and drafts still agree.
package ai.spaceport.mobile

import android.app.Activity
import android.app.AlertDialog
import android.view.View
import android.widget.ScrollView
import androidx.core.view.ViewCompat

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
 * `SessionController.close` clears the only copy of a draft. Remove host ends every saved session of
 * an account at once, so it can discard several drafts in one forget, and Edit host saves the whole
 * account under another address, port or account and ends those sessions the same way. Forgetting a
 * trusted key clears the pin for the host and port, which ends every still-retained session on that
 * endpoint, including sibling accounts' sessions that share it: `Pages.closeEndpoint` ends them from
 * Host Details, and a failed attempt ends the ones it no longer trusts before it verifies again.
 * Either way an unsent draft, its attachment and the pane it was written for would go with the
 * session. [RetainedForget], [HostEditDraft], [ForgetKeyDraft] and [RenameDraft] bind an answer to
 * the action, the sessions, the new destination, the reviewed fingerprint and the drafts' exact
 * contents; [show], [showHost], [showEdit] and [showKey] ask only while that approval names a
 * draft. Nothing leaves the catalog until the person presses the positive button, and the write runs
 * then only while the saved sessions, the new name or destination, the retained drafts and the
 * answer still agree. A stale answer toasts and writes nothing, and asking again describes what the
 * change would discard then.
 *
 * Cancel is the default answer and writes nothing: each saved session keeps its draft, its
 * attachment and the pane it was written for. The question belongs to the activity that asked it and
 * is stored nowhere once it dismisses, so a rotation destroys it unanswered and no answer outlives
 * the sessions it named.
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

    /**
     * Asks once when removing every saved session of [group] would discard a draft.
     *
     * Remove host ends each saved session of the account, and every one of those closes a retained
     * controller that keeps the only copy of its draft, so the batch leaves together or not at all.
     * One question therefore names the whole batch and every draft it would discard. Returns true
     * when the person must answer first, or when the activity is going away and no question can be
     * answered; the caller must not remove [group] then. It returns false when the batch discards
     * nothing, so the caller shows its own removal dialog instead. [forget] runs only from the
     * positive button, and only while the saved sessions of that account are still exactly the batch
     * the question named and every listed draft is still the one the person saw.
     */
    fun showHost(activity: Activity, ui: PhoneUi, group: HostGroup, forget: () -> Unit): Boolean {
        if (!canAsk(activity)) return true
        if (pages.group(group.account)?.sessions?.toSet() != group.sessions.toSet()) {
            pages.toast(ForgetQuestion.REFUSED)
            return true
        }
        val approval =
            RetainedForget.preflight(RetainedLeave.Action.Forget, group.sessions, draftOf)
                ?: return false
        val host = pages.hostName(group)
        val words =
            Asked(
                ForgetQuestion.hostTitle(host, approval.drafts.size),
                ForgetQuestion.hostMessage(host, group.sessions.size, approval),
                ForgetQuestion.CONFIRM,
                ForgetQuestion.REFUSED,
            )
        val drafts = ForgetQuestion.hostDrafts(approval) { draftOf(it)?.label.orEmpty() }
        return ask(
            activity,
            words,
            body = bodyOf(activity, ui, words, drafts),
            answerHolds = {
                RetainedForget.permits(
                    approval,
                    RetainedLeave.Action.Forget,
                    pages.group(group.account)?.sessions.orEmpty(),
                    draftOf,
                )
            },
            write = forget,
        )
    }

    /**
     * Asks once when saving [moved] in place of [group]'s sessions would discard a draft.
     *
     * An Edit host save writes every session of the account under the new address, port or account
     * and forgets the older profiles, so the batch leaves together or not at all: one question names
     * the batch, every draft it would discard and the destination the person typed. Returns true when
     * the person must answer first, or when the activity is going away and no question can be
     * answered; the caller must not save the edit then. It returns false when the edit discards
     * nothing, so the caller saves at once. [save] runs only from the positive button, and only while
     * the saved sessions of that account are still exactly the batch the question named, every listed
     * draft is still the one the person saw, the destination is still the one the question named, and
     * no other saved host has taken the account it moves to.
     */
    fun showEdit(
        activity: Activity,
        ui: PhoneUi,
        group: HostGroup,
        moved: List<HostProfile>,
        save: () -> Unit,
    ): Boolean {
        if (!canAsk(activity)) return true
        if (pages.group(group.account)?.sessions?.toSet() != group.sessions.toSet()) {
            pages.toast(ForgetQuestion.EDIT_REFUSED)
            return true
        }
        val approval = HostEditDraft.preflight(group.sessions, moved, draftOf) ?: return false
        val target = moved.first()
        val words =
            Asked(
                ForgetQuestion.editTitle(target.destination, approval.forget.drafts.size),
                ForgetQuestion.editMessage(
                    pages.hostName(group),
                    group.sessions.size,
                    target.destination,
                    approval.forget,
                ),
                ForgetQuestion.EDIT_CONFIRM,
                ForgetQuestion.EDIT_REFUSED,
            )
        val drafts = ForgetQuestion.hostDrafts(approval.forget) { draftOf(it)?.label.orEmpty() }
        return ask(
            activity,
            words,
            body = bodyOf(activity, ui, words, drafts),
            answerHolds = {
                val saved = pages.group(group.account)?.sessions.orEmpty()
                val accountFree = target.account == group.account ||
                    pages.hosts.profiles().none { it.account == target.account }
                accountFree && HostEditDraft.permits(approval, saved, moved, draftOf)
            },
            write = save,
        )
    }

    /**
     * Asks once when forgetting the trusted key for [host]'s endpoint would discard a draft.
     *
     * A trusted key covers every account on that host and port, and clearing it ends every retained
     * session on the endpoint, so sibling accounts' drafts can go in the same forget. One question
     * therefore names the whole batch and every draft it would discard. Returns true when the person
     * must answer first, or when the activity is going away and no question can be answered; the
     * caller must not forget the key then. It returns false when the batch discards nothing, so the
     * caller shows its own confirmation instead. [forget] runs only from the positive button, and
     * only while [pin] is still the fingerprint this phone saves for the endpoint, [batch] is still
     * exactly the sessions the question named and every listed draft is still the one the person
     * saw.
     */
    fun showKey(
        activity: Activity,
        ui: PhoneUi,
        host: HostProfile,
        pin: String,
        batch: () -> Collection<HostProfile>,
        forget: () -> Unit,
    ): Boolean {
        if (!canAsk(activity)) return true
        if (pages.hosts.pin(host) != pin) {
            pages.toast(ForgetQuestion.KEY_REFUSED)
            return true
        }
        val approval = ForgetKeyDraft.preflight(pin, batch(), draftOf) ?: return false
        val words =
            Asked(
                ForgetQuestion.keyTitle(host.endpoint, approval.forget.drafts.size),
                ForgetQuestion.keyMessage(
                    host.endpoint,
                    approval.forget.hosts.size,
                    approval.forget,
                ),
                ForgetQuestion.KEY_CONFIRM,
                ForgetQuestion.KEY_REFUSED,
            )
        val drafts = ForgetQuestion.hostDrafts(approval.forget) { draftOf(it)?.label.orEmpty() }
        return ask(
            activity,
            words,
            body = bodyOf(activity, ui, words, drafts),
            answerHolds = {
                ForgetKeyDraft.permits(approval, pages.hosts.pin(host), batch(), draftOf)
            },
            write = forget,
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
        body: View? = null,
    ): Boolean {
        val builder = AlertDialog.Builder(activity).setTitle(words.title)
        if (body == null) builder.setMessage(words.message) else builder.setView(body)
        val question = builder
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

    /**
     * The question's text, then every draft it names, so a long batch scrolls instead of clipping.
     *
     * Each draft is its own heading followed by [DraftQuote]'s lines, so a screen reader reads the
     * drafts one at a time in the order the batch stands.
     */
    private fun bodyOf(
        activity: Activity,
        ui: PhoneUi,
        words: Asked,
        drafts: List<ForgetQuestion.NamedDraft>,
    ): View =
        ScrollView(activity).apply {
            addView(
                ui.column().apply {
                    setPadding(ui.dp(22), 0, ui.dp(22), ui.dp(4))
                    addView(ui.text(words.message, 15, ui.ink))
                    for (draft in drafts) {
                        addView(
                            ui.text(draft.session, 14, ui.ink, bold = true).apply {
                                setPadding(0, ui.dp(12), 0, 0)
                                ViewCompat.setAccessibilityHeading(this, true)
                            }
                        )
                        for (line in draft.lines) addView(ui.text(line, 13, ui.ink))
                    }
                }
            )
        }
}
