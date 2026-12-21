// ABOUTME: Asks Android's one draft-loss dialog before a leave ends retained unsent drafts.
// ABOUTME: Keeps Cancel default, then writes only while the sessions, pin and drafts still agree.
package ai.spaceport.mobile

import android.app.Activity
import android.app.AlertDialog
import android.view.View
import android.widget.ScrollView
import androidx.core.view.ViewCompat

/**
 * The dialog every draft-loss confirmation uses on Android.
 *
 * Removing a saved session closes its retained controller, and so does the older session a rename
 * replaces: `Pages.addSession` writes the new profile and forgets the older one, and
 * `SessionController.close` clears the only copy of a draft. Remove host ends every saved session of
 * an account at once, so it can discard several drafts in one forget, and Edit host saves the whole
 * account under another address, port or account and ends those sessions the same way. Forgetting a
 * trusted key clears the pin for the host and port, which ends every still-retained session on that
 * endpoint, including sibling accounts' sessions that share it: `Pages.closeEndpoint` ends them from
 * Host Details, and a failed attempt ends the ones it no longer trusts before it verifies again.
 * Opening past the retention cap retires the least recently used session's draft, and Disconnect or
 * Home closing a session it cannot park clears its draft too.
 *
 * [DraftLossPolicy] binds an answer to the action, the sessions, the new destination, the reviewed
 * fingerprint and the drafts' exact contents; every `show` asks only while that approval names a
 * draft. Nothing leaves the catalog or a retained session until the person presses the positive
 * button, and the change runs then only while the saved sessions, the new name or destination, the
 * retained drafts and the answer still agree. A stale answer toasts and writes nothing, and asking
 * again describes what the change would discard then.
 *
 * Cancel is the default answer and writes nothing: each saved session keeps its draft, its
 * attachment and the pane it was written for. The question belongs to the activity that asked it and
 * is stored nowhere once it dismisses, so a rotation destroys it unanswered and no answer outlives
 * the sessions it named.
 */
internal class DraftLossAsk(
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
    fun showRemove(activity: Activity, session: HostProfile, forget: () -> Unit): Boolean {
        if (!canAsk(activity)) return true
        val approval = DraftLossPolicy.preflight(DraftLossAction.Remove(session), draftOf)
            ?: return false
        val question = DraftLossQuestion.of(approval, labelOf = { draftOf(it)?.label.orEmpty() })
        present(activity, question, null) {
            val holds = session in pages.hosts.profiles() &&
                DraftLossPolicy.permits(approval, DraftLossAction.Remove(session), draftOf)
            if (holds) forget() else pages.toast(question.refused)
        }
        return true
    }

    /**
     * Asks when renaming [older] to [next] would discard the draft the saved session holds now.
     *
     * Returns true when that save must wait for an answer, or when the activity is going away; the
     * caller must not save [next] then. It returns false when the rename discards nothing, so the
     * caller saves at once. [save] runs only from the positive button of a question whose answer
     * still names this new name and this older session, and only while the new name is still free.
     */
    fun showRename(
        activity: Activity,
        older: HostProfile,
        next: HostProfile,
        save: () -> Unit,
    ): Boolean {
        if (!canAsk(activity)) return true
        val approval = DraftLossPolicy.preflight(DraftLossAction.Rename(older, next), draftOf)
            ?: return false
        val question = DraftLossQuestion.of(approval, labelOf = { draftOf(it)?.label.orEmpty() })
        present(activity, question, null) {
            val holds = older in pages.hosts.profiles() &&
                next !in pages.hosts.profiles() &&
                DraftLossPolicy.permits(approval, DraftLossAction.Rename(older, next), draftOf)
            if (holds) save() else pages.toast(question.refused)
        }
        return true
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
    fun showRemoveHost(
        activity: Activity,
        ui: PhoneUi,
        group: HostGroup,
        forget: () -> Unit,
    ): Boolean {
        if (!canAsk(activity)) return true
        if (pages.group(group.account)?.sessions?.toSet() != group.sessions.toSet()) {
            pages.toast(DraftLossQuestion.REMOVE_REFUSED)
            return true
        }
        val approval =
            DraftLossPolicy.preflight(DraftLossAction.RemoveHost(group.sessions.toSet()), draftOf)
                ?: return false
        val host = pages.hostName(group)
        val question = DraftLossQuestion.of(
            approval,
            labelOf = { draftOf(it)?.label.orEmpty() },
            hostName = host,
        )
        present(activity, question, scrolled(activity, batchBody(ui, question))) {
            val saved = pages.group(group.account)?.sessions.orEmpty()
            val holds =
                DraftLossPolicy.permits(approval, DraftLossAction.RemoveHost(saved.toSet()), draftOf)
            if (holds) forget() else pages.toast(question.refused)
        }
        return true
    }

    /**
     * Asks once when saving [moved] in place of [group]'s sessions would discard a draft.
     *
     * An Edit host save writes every session of the account under the new address, port or account
     * and forgets the older profiles, so the batch leaves together or not at all: one question names
     * the batch, every draft it would discard and the destination the person typed. Returns true
     * when the person must answer first, or when the activity is going away and no question can be
     * answered; the caller must not save the edit then. It returns false when the edit discards
     * nothing, so the caller saves at once. [save] runs only from the positive button, and only while
     * the saved sessions of that account are still exactly the batch the question named, every listed
     * draft is still the one the person saw, the destination is still the one the question named, and
     * no other saved host has taken the account it moves to.
     */
    fun showEditHost(
        activity: Activity,
        ui: PhoneUi,
        group: HostGroup,
        moved: List<HostProfile>,
        save: () -> Unit,
    ): Boolean {
        if (!canAsk(activity)) return true
        if (pages.group(group.account)?.sessions?.toSet() != group.sessions.toSet()) {
            pages.toast(DraftLossQuestion.EDIT_REFUSED)
            return true
        }
        val approval =
            DraftLossPolicy.preflight(DraftLossAction.EditHost(group.sessions.toSet(), moved), draftOf)
                ?: return false
        val question = DraftLossQuestion.of(
            approval,
            labelOf = { draftOf(it)?.label.orEmpty() },
            hostName = pages.hostName(group),
        )
        present(activity, question, scrolled(activity, batchBody(ui, question))) {
            val target = moved.first()
            val saved = pages.group(group.account)?.sessions.orEmpty()
            val accountFree = target.account == group.account ||
                pages.hosts.profiles().none { it.account == target.account }
            val holds = accountFree &&
                DraftLossPolicy.permits(
                    approval,
                    DraftLossAction.EditHost(saved.toSet(), moved),
                    draftOf,
                )
            if (holds) save() else pages.toast(question.refused)
        }
        return true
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
    fun showForgetKey(
        activity: Activity,
        ui: PhoneUi,
        host: HostProfile,
        pin: String,
        batch: () -> Collection<HostProfile>,
        forget: () -> Unit,
    ): Boolean {
        if (!canAsk(activity)) return true
        if (pages.hosts.pin(host) != pin) {
            pages.toast(DraftLossQuestion.KEY_REFUSED)
            return true
        }
        val approval = DraftLossPolicy.preflight(
            DraftLossAction.ForgetKey(host.endpoint, pin, batch().toSet()),
            draftOf,
        ) ?: return false
        val question = DraftLossQuestion.of(approval, labelOf = { draftOf(it)?.label.orEmpty() })
        present(activity, question, scrolled(activity, batchBody(ui, question))) {
            val saved = pages.hosts.pin(host)
            val holds = DraftLossPolicy.permits(
                approval,
                DraftLossAction.ForgetKey(host.endpoint, saved, batch().toSet()),
                draftOf,
            )
            if (holds) forget() else pages.toast(question.refused)
        }
        return true
    }

    /**
     * The question an open past [RetainedSessions.CAPACITY] asks before it retires a draft.
     *
     * [showOpen] preflights the open and asks only when that open would discard an unsent draft.
     * Nothing opens until the person presses the positive button, and the open runs then only while
     * the retained order, the host and the victim draft still agree. A stale answer closes the
     * question, opens nothing and leaves every draft and retained session as it stands; choosing the
     * session again asks about the drafts as they are then.
     */
    fun showOpen(
        activity: MainActivity,
        ui: PhoneUi,
        phone: RetainedPhone,
        host: HostProfile,
        open: () -> Unit,
    ): Boolean {
        if (showing) return true
        val order = { phone.sessions.keys }
        val draftsOf = { session: HostProfile -> phone.sessions[session]?.draft }
        val victim = RetainedSessions.evicted(order(), host) ?: return false
        val approval = DraftLossPolicy.preflight(DraftLossAction.Open(host, victim), draftsOf)
            ?: return false
        val question = DraftLossQuestion.of(
            approval,
            labelOf = { draftsOf(it)?.label.orEmpty() },
            order = order(),
        )
        present(activity, question, scrolled(activity, openBody(activity, ui, question))) {
            val victimNow = RetainedSessions.evicted(order(), host)
            val holds = host in phone.hosts.profiles() && victimNow != null &&
                DraftLossPolicy.permits(approval, DraftLossAction.Open(host, victimNow), draftsOf)
            if (holds) open() else activity.toast(question.refused)
        }
        return true
    }

    /**
     * Asks when Home would close [host] and discard the draft it holds now, and returns true when
     * the person must answer first.
     *
     * It returns false when that leave discards nothing, so the caller leaves at once instead.
     * [leave] is called only while [host] is still the selected session, so an answer can never leave
     * a session the person did not answer about.
     */
    fun showHomeClose(
        activity: Activity,
        phone: RetainedPhone,
        host: HostProfile,
        leave: () -> Unit,
    ): Boolean {
        if (showing) return true
        val phaseOf = { session: HostProfile -> phone.sessions[session]?.phase }
        val draftsOf = { session: HostProfile -> phone.sessions[session]?.draft }
        val asked = DraftLossHomeClose.preflight(host, phaseOf(host), draftsOf(host)) as? HomeCloseStep.Ask
            ?: return false
        showHomeClose(activity, phone, host, asked, leave, draftsOf)
        return true
    }

    /** Shows the Home close question [asked] names, re-asking when the phase or draft changed. */
    private fun showHomeClose(
        activity: Activity,
        phone: RetainedPhone,
        host: HostProfile,
        asked: HomeCloseStep.Ask,
        leave: () -> Unit,
        draftsOf: (HostProfile) -> SessionDraft?,
    ) {
        // A rotating or finished activity takes its windows with it, and the activity's own
        // lifecycle destroys the question. Leave it asked rather than show one that cannot be
        // answered, or answer after the activity it was asked from is gone.
        if (activity.isFinishing || activity.isDestroyed || activity.isChangingConfigurations) return
        val question = DraftLossQuestion.of(
            asked.approval,
            labelOf = { asked.label },
            askedAgain = asked.reasked,
        )
        val owner = phone.sessions[host] ?: return dismiss()
        present(activity, question, null) {
            if (phone.selected != host || phone.sessions[host] !== owner) return@present
            val phaseOf = { session: HostProfile -> phone.sessions[session]?.phase }
            val next = DraftLossHomeClose.answer(asked, host, phaseOf(host), draftsOf(host))
            when (next) {
                is HomeCloseStep.Ask -> showHomeClose(activity, phone, host, next, leave, draftsOf)
                HomeCloseStep.Leave -> if (phone.selected == host) leave()
            }
        }
    }

    /**
     * Asks before Disconnect in the terminal's Session menu ends a retained session with a draft.
     *
     * Cancel is the default answer and writes nothing: the session keeps its draft, its attachment
     * and the pane it was written for. A draft changed under the open question is asked about again,
     * and an answer that no longer has a draft to ask about keeps the session.
     */
    fun showDisconnect(activity: Activity, host: HostProfile, disconnect: () -> Unit) {
        proceedDisconnect(activity, host, disconnect, DraftLossDisconnect.preflight(host, draftOf))
    }

    /** Leaves, keeps the session or asks again for the [step] Disconnect reached. */
    private fun proceedDisconnect(
        activity: Activity,
        host: HostProfile,
        disconnect: () -> Unit,
        step: DisconnectStep,
    ) {
        // A rotating or finished activity takes its windows with it, and the activity's own
        // lifecycle destroys the question. Dismiss it here too rather than leave one that cannot be
        // answered, or answer after the activity it was asked from is gone.
        if (activity.isFinishing || activity.isDestroyed || activity.isChangingConfigurations) {
            dismiss()
            return
        }
        when (step) {
            DisconnectStep.Disconnect -> disconnect()
            DisconnectStep.Stay -> Unit
            is DisconnectStep.Ask -> showDisconnect(activity, host, disconnect, step)
        }
    }

    /** Shows the Disconnect question [asked] names, rechecking the answer on its positive button. */
    private fun showDisconnect(
        activity: Activity,
        host: HostProfile,
        disconnect: () -> Unit,
        asked: DisconnectStep.Ask,
    ) {
        val question = DraftLossQuestion.of(
            asked.approval,
            labelOf = { asked.label },
            askedAgain = asked.reasked,
        )
        present(activity, question, null) {
            proceedDisconnect(activity, host, disconnect, DraftLossDisconnect.answer(asked, host, draftOf))
        }
    }

    /** False while a question is up or the activity is going away, when nothing may be written. */
    private fun canAsk(activity: Activity): Boolean =
        !showing && !activity.isFinishing && !activity.isDestroyed &&
            !activity.isChangingConfigurations

    /** Shows one question and runs [onConfirm] only while the activity and the answer still stand. */
    private fun present(
        activity: Activity,
        question: DraftLossQuestion,
        body: View?,
        onConfirm: () -> Unit,
    ) {
        val builder = AlertDialog.Builder(activity).setTitle(question.title)
        if (body == null) builder.setMessage(question.message) else builder.setView(body)
        val dialog = builder
            .setNegativeButton(DraftLossQuestion.CANCEL, null)
            .setPositiveButton(question.confirm, null)
            .create()
        // A tap outside the question never answers it. Cancel and the back gesture still dismiss it
        // without discarding anything, as a system alert does.
        dialog.setCanceledOnTouchOutside(false)
        dialog.setOnDismissListener { if (shown === dialog) shown = null }
        shown = dialog
        dialog.show()
        // Cancel holds the focus, so neither a drag nor a stray key press discards the draft.
        dialog.getButton(AlertDialog.BUTTON_NEGATIVE)?.requestFocus()
        dialog.getButton(AlertDialog.BUTTON_POSITIVE)?.setOnClickListener {
            if (shown !== dialog || !showing) return@setOnClickListener
            dismiss()
            if (activity.isDestroyed || activity.isFinishing || activity.isChangingConfigurations) {
                return@setOnClickListener
            }
            onConfirm()
        }
    }

    /** Wraps [child] so a long batch scrolls instead of clipping a button. */
    private fun scrolled(activity: Activity, child: View): View =
        ScrollView(activity).apply { addView(child) }

    /**
     * The question's text, then every draft it names, so a long batch scrolls instead of clipping.
     *
     * Each draft is its own heading followed by [DraftQuote]'s lines, so a screen reader reads the
     * drafts one at a time in the order the batch stands.
     */
    private fun batchBody(ui: PhoneUi, question: DraftLossQuestion): View =
        ui.column().apply {
            setPadding(ui.dp(22), 0, ui.dp(22), ui.dp(4))
            addView(ui.text(question.message, 15, ui.ink))
            for (draft in question.drafts) {
                addView(
                    ui.text(draft.who, 14, ui.ink, bold = true).apply {
                        setPadding(0, ui.dp(12), 0, 0)
                        ViewCompat.setAccessibilityHeading(this, true)
                    }
                )
                for (line in draft.lines) addView(ui.text(line, 13, ui.ink))
            }
        }

    /** The eviction question's text, then the victim's pane, text and attachment it would discard. */
    private fun openBody(activity: Activity, ui: PhoneUi, question: DraftLossQuestion): View =
        ui.column().apply {
            setPadding(ui.dp(22), 0, ui.dp(22), ui.dp(4))
            addView(ui.text(question.message, 15, ui.ink))
            for (line in question.drafts) {
                addView(
                    ui.text(line.who, 14, ui.ink, bold = true).apply {
                        setPadding(0, ui.dp(12), 0, 0)
                        ViewCompat.setAccessibilityHeading(this, true)
                    }
                )
                addView(ui.text(line.destination, 12, ui.muted))
                if (line.text.isNotEmpty()) addView(ui.text("“${line.text}”", 13, ui.ink))
                when (val attachment = line.attachment) {
                    is DraftLossQuestion.Attachment.None -> {}
                    is DraftLossQuestion.Attachment.Screenshot ->
                        addView(ui.text(activity.getString(R.string.terminal_image_attached), 12, ui.accent))
                    is DraftLossQuestion.Attachment.File ->
                        addView(ui.text("${attachment.name} attached", 12, ui.accent))
                }
            }
        }
}
