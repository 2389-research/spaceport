// ABOUTME: Decides when an explicit leave would discard an unsent terminal draft.
// ABOUTME: Binds one approval to its action and every draft, refusing a changed one.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.InputTarget

/** What an explicit leave does to a session's unsent draft. */
internal sealed interface DraftLeave {
    /** The session keeps this draft, as when Home parks it or a pane switch waits for a retarget. */
    data object Preserved : DraftLeave

    /** No unsent text, screenshot or file would be discarded. */
    data object Empty : DraftLeave

    /** This leave discards unsent content unless the operator confirms exactly this draft. */
    class Discard(
        /** The draft this confirmation belongs to. Another session's draft is a different draft. */
        val owner: DraftOwner,
        /**
         * The pane this draft belonged to when the operator confirmed it, copied so a later retarget
         * of the target record in place still reads as a different destination.
         */
        val destination: InputTarget?,
        val note: String,
        val file: DraftFile?,
        val png: ByteArray?,
    ) : DraftLeave
}

/**
 * The explicit leave a person must approve before it discards an unsent draft.
 *
 * Every catalog change that ends a retained session (a removal, a host edit, a trusted-key forget
 * or a rename), an open that retires a retained draft and Disconnect or Home closing a session
 * asks through this one type. [DraftLossAction] names the exact leave a person approved;
 * [DraftLossApproval] binds that action to every draft it would discard, so a stale answer refuses
 * and leaves nothing changed. Home parking a connected session or a pane switch retaining a draft
 * is not a loss and asks nothing; [HomeLeavePolicy] classifies those exits first.
 *
 * These functions are nonvisual and read-only: they close nothing, clear no pin and write no
 * draft. A later caller still performs the leave after [permits] agrees. A batch that ends several
 * sessions at once, like Remove host or a trusted-key forget on an endpoint with sibling accounts,
 * is one approval naming the whole batch and every draft it would discard.
 */
internal object DraftLossPolicy {
    fun decide(draft: SessionDraft, retainsDraft: Boolean): DraftLeave = when {
        retainsDraft -> DraftLeave.Preserved
        draft.isEmpty -> DraftLeave.Empty
        else -> DraftLeave.Discard(
            owner = draft.owner,
            destination = draft.destination?.copy(),
            note = draft.note,
            file = draft.file,
            png = draft.png,
        )
    }

    /**
     * True when a confirmed leave may go ahead. An edit, a replaced attachment or a retarget after
     * the confirmation makes it stale, so this refuses and the draft stays with the operator. A
     * draft that was sent or cleared in the meantime no longer blocks the leave.
     */
    fun permits(leave: DraftLeave.Discard, draft: SessionDraft, retainsDraft: Boolean): Boolean {
        if (retainsDraft || draft.isEmpty) return true
        return leave.owner === draft.owner &&
            leave.destination == draft.destination &&
            leave.note == draft.note &&
            leave.file === draft.file &&
            leave.png === draft.png
    }

    /**
     * The approval [action] needs, or null when that leave discards no unsent draft.
     *
     * [draftOf] reads a retained session's only draft store and answers null when this phone
     * retains no session for a host, as it does before a first open or after a close. Asking
     * changes neither the retained sessions, the saved catalog, a pin nor any draft.
     */
    fun preflight(
        action: DraftLossAction,
        draftOf: (HostProfile) -> SessionDraft?,
    ): DraftLossApproval? {
        when (action) {
            is DraftLossAction.Disconnect -> return single(action, action.host, draftOf)
            is DraftLossAction.Remove -> return batch(action, setOf(action.host), draftOf)
            is DraftLossAction.RemoveHost -> return batch(action, action.hosts, draftOf)
            is DraftLossAction.EditHost ->
                return if (action.older == action.moved.toSet()) null
                else batch(action, action.older, draftOf)
            is DraftLossAction.ForgetKey -> return batch(action, action.hosts, draftOf)
            is DraftLossAction.Rename ->
                return if (action.older == action.next) null
                else batch(action, setOf(action.older), draftOf)
            is DraftLossAction.Open -> return single(action, action.victim, draftOf)
            is DraftLossAction.HomeClose -> {
                val discard = homeCloseDiscard(action.phase, draftOf(action.host)) ?: return null
                return DraftLossApproval(action, listOf(DraftLossEntry(action.host, discard)))
            }
        }
    }

    /**
     * True only while [now] would still discard exactly the drafts [approval] names.
     *
     * [now] is the same action rebuilt from the caller's state at answer time. Another action,
     * another session, another destination or name, another trusted key and a reordered or grown
     * batch is a different leave. An edited, retargeted or replaced draft is not the one the person
     * approved, and a draft sent, cleared, recreated, closed or gained since is not covered. The
     * caller asks again after that, which names whatever the leave would discard now.
     */
    fun permits(
        approval: DraftLossApproval,
        now: DraftLossAction,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Boolean {
        return when (val action = approval.action) {
            is DraftLossAction.Disconnect ->
                now is DraftLossAction.Disconnect && now.host == action.host &&
                    stillDiscards(approval.drafts.single(), draftOf)
            is DraftLossAction.Remove ->
                now is DraftLossAction.Remove && now.host == action.host &&
                    stillDiscards(approval.drafts.single(), draftOf)
            is DraftLossAction.RemoveHost ->
                now is DraftLossAction.RemoveHost && now.hosts == action.hosts &&
                    allStillDiscard(approval, action.hosts, draftOf)
            is DraftLossAction.EditHost ->
                now is DraftLossAction.EditHost && now.moved == action.moved && now.older == action.older &&
                    allStillDiscard(approval, action.older, draftOf)
            is DraftLossAction.ForgetKey ->
                now is DraftLossAction.ForgetKey && now.endpoint == action.endpoint &&
                    now.pin == action.pin && now.hosts == action.hosts &&
                    allStillDiscard(approval, action.hosts, draftOf)
            is DraftLossAction.Rename ->
                now is DraftLossAction.Rename && now.older == action.older && now.next == action.next &&
                    allStillDiscard(approval, setOf(action.older), draftOf)
            is DraftLossAction.Open ->
                now is DraftLossAction.Open && now.opening == action.opening && now.victim == action.victim &&
                    stillDiscards(approval.drafts.single(), draftOf)
            is DraftLossAction.HomeClose ->
                now is DraftLossAction.HomeClose && now.host == action.host &&
                    stillDiscards(approval.drafts.single(), draftOf)
        }
    }

    /**
     * Every saved session on one host and port, in the order the catalog lists them.
     *
     * A trusted key covers one host and port, so forgetting it ends each account's retained session
     * there, sibling accounts included; a session saved for another port is not in the batch.
     */
    fun endpointBatch(endpoint: String, profiles: List<HostProfile>): List<HostProfile> =
        profiles.filter { it.endpoint == endpoint }

    /**
     * Every retained session on [host]'s endpoint except [host], for an attempt that verifies again.
     *
     * A failed attempt clears the pin for the whole endpoint and ends every other retained session on
     * it, sibling accounts included, then reconnects [host]: that session keeps its draft, so it is
     * the one session the question does not name.
     */
    fun siblingBatch(host: HostProfile, retained: Collection<HostProfile>): List<HostProfile> =
        retained.filter { it != host && it.endpoint == host.endpoint }

    private fun single(
        action: DraftLossAction,
        host: HostProfile,
        draftOf: (HostProfile) -> SessionDraft?,
    ): DraftLossApproval? {
        val draft = draftOf(host) ?: return null
        val loss = decide(draft, retainsDraft = false) as? DraftLeave.Discard ?: return null
        return DraftLossApproval(action, listOf(DraftLossEntry(host, loss)))
    }

    private fun batch(
        action: DraftLossAction,
        hosts: Set<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): DraftLossApproval? {
        val drafts = hosts.mapNotNull { host ->
            val draft = draftOf(host) ?: return@mapNotNull null
            val loss = decide(draft, retainsDraft = false) as? DraftLeave.Discard ?: return@mapNotNull null
            DraftLossEntry(host, loss)
        }
        if (drafts.isEmpty()) return null
        return DraftLossApproval(action, drafts)
    }

    private fun stillDiscards(entry: DraftLossEntry, draftOf: (HostProfile) -> SessionDraft?): Boolean {
        val draft = draftOf(entry.host) ?: return false
        if (draft.isEmpty) return false
        return permits(entry.draft, draft, retainsDraft = false)
    }

    private fun allStillDiscard(
        approval: DraftLossApproval,
        hosts: Set<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Boolean {
        val asking = hosts.mapNotNull { host ->
            val draft = draftOf(host) ?: return@mapNotNull null
            val loss = decide(draft, retainsDraft = false) as? DraftLeave.Discard ?: return@mapNotNull null
            host to loss
        }.toMap()
        if (asking.keys != approval.drafts.map { it.host }.toSet()) return false
        return approval.drafts.all { stillDiscards(it, draftOf) }
    }
}

/** The explicit leave a draft-loss confirmation is about, with everything it binds. */
internal sealed interface DraftLossAction {
    /** Disconnect in the terminal's Session menu. */
    data class Disconnect(val host: HostProfile) : DraftLossAction

    /** Remove one saved session. */
    data class Remove(val host: HostProfile) : DraftLossAction

    /** Remove every saved session of one host. */
    data class RemoveHost(val hosts: Set<HostProfile>) : DraftLossAction

    /** Save [moved] in place of the saved sessions [older]. */
    data class EditHost(val older: Set<HostProfile>, val moved: List<HostProfile>) : DraftLossAction

    /**
     * Forget the trusted key [pin] for the endpoint, ending every session in [hosts].
     *
     * [pin] is null when the phone no longer stores a key for the endpoint, which is a different
     * forget. [endpoint] is the host and port the key covers.
     */
    data class ForgetKey(
        val endpoint: String,
        val pin: String?,
        val hosts: Set<HostProfile>,
    ) : DraftLossAction

    /** Rename the saved session [older] to [next]. */
    data class Rename(val older: HostProfile, val next: HostProfile) : DraftLossAction

    /** Open [opening] past the retention cap, retiring [victim]. */
    data class Open(val opening: HostProfile, val victim: HostProfile) : DraftLossAction

    /** Leave [host] for Home while it is in [phase]. */
    data class HomeClose(val host: HostProfile, val phase: ConnectionPhase?) : DraftLossAction
}

/** The action and every draft one person approved, as one draft-loss confirmation binds them. */
internal class DraftLossApproval(
    /** The leave this answer belongs to; another action is a different leave. */
    val action: DraftLossAction,
    /** Each session whose draft the leave would discard, in batch order. */
    val drafts: List<DraftLossEntry>,
)

/** One session whose unsent draft an approved leave would discard. */
internal class DraftLossEntry(
    /** The session that would lose the draft. */
    val host: HostProfile,
    /** The draft this approval belongs to. */
    val draft: DraftLeave.Discard,
)

/** What an explicit Disconnect does next. */
internal sealed interface DisconnectStep {
    /** Ask this question before the session goes; nothing has been discarded yet. */
    class Ask(
        /** The action, session and draft this question belongs to. */
        val approval: DraftLossApproval,
        /** The pane destination the person reads, as the draft names it now. */
        val label: String,
        /** True when an earlier answer was refused, so this question carries different content. */
        val reasked: Boolean,
    ) : DisconnectStep

    /** The leave discards no unsent draft, or the person's answer still matches, so it may go. */
    data object Disconnect : DisconnectStep

    /** A stale answer no longer has a draft to ask about. Keep the session. */
    data object Stay : DisconnectStep
}

/**
 * The question Disconnect in the terminal's Session menu asks before it ends a retained session.
 *
 * Disconnect closes the retained controller and `SessionController.close` clears the only copy of
 * the session's draft, so an unsent draft, its attachment and the pane it was written for would go
 * with it. [DraftLossPolicy] binds an answer to the action, the session and the draft's exact
 * contents; this object only decides which step comes next and writes nothing, so the caller still
 * ends the session itself.
 */
internal object DraftLossDisconnect {
    /**
     * The step an unanswered Disconnect takes for [host].
     *
     * [draftOf] reads a retained session's only draft store and answers null for a session this
     * phone does not retain. A session with nothing unsent asks no question.
     */
    fun preflight(host: HostProfile, draftOf: (HostProfile) -> SessionDraft?): DisconnectStep {
        val draft = draftOf(host) ?: return DisconnectStep.Disconnect
        val approval = DraftLossPolicy.preflight(DraftLossAction.Disconnect(host)) { draft }
            ?: return DisconnectStep.Disconnect
        return DisconnectStep.Ask(approval, draft.label, reasked = false)
    }

    /**
     * The step after the person answers [asked].
     *
     * A draft edited, retargeted, attached to, replaced, sent or already closed since the question
     * opened is not the draft they approved, so nothing disconnects: they are asked again about
     * whatever the leave would discard now. If the draft is gone, the answer does nothing.
     */
    fun answer(
        asked: DisconnectStep.Ask,
        host: HostProfile,
        draftOf: (HostProfile) -> SessionDraft?,
    ): DisconnectStep {
        if (DraftLossPolicy.permits(asked.approval, DraftLossAction.Disconnect(host), draftOf))
            return DisconnectStep.Disconnect
        val again = preflight(host, draftOf) as? DisconnectStep.Ask ?: return DisconnectStep.Stay
        return DisconnectStep.Ask(again.approval, again.label, reasked = true)
    }
}

/** What Home does with the session it leaves, once [DraftLossHomeClose] has looked at it. */
internal sealed interface HomeCloseStep {
    /** Home may take its exit now: it discards no unsent draft, or the answer still matches. */
    data object Leave : HomeCloseStep

    /** Ask this question before Home closes the session; nothing has been discarded yet. */
    class Ask(
        /** The draft this close would discard, read once so a later edit is a different draft. */
        val approval: DraftLossApproval,
        /** The pane destination the person reads, as the draft names it now. */
        val label: String,
        /** True when an earlier answer was refused, so this question carries different content. */
        val reasked: Boolean,
    ) : HomeCloseStep
}

/**
 * The question Back and Home ask before they close a retained session and discard its draft.
 *
 * Home is a leave, not a disconnect. [HomeLeavePolicy] parks a connected session, so the daemon
 * keeps its terminal and the retained session keeps its draft, and it leaves an already parked
 * session as it stands; neither discards anything, so neither asks. A session with no live terminal
 * to keep is closed instead, and `SessionController.close` clears the only copy of its draft, its
 * attachment and the pane it was written for. [HomeLeavePolicy.decide] already names that loss; this
 * object decides only whether the person must approve it first.
 *
 * It is nonvisual and writes nothing, so the caller still leaves for Home itself. An answer holds
 * only while the session still closes and the draft is the one the person read: a phase that can
 * park again keeps the draft instead, and an edited, retargeted, replaced, sent or closed draft asks
 * again about what leaving would discard now.
 */
internal object DraftLossHomeClose {
    /**
     * The step leaving a session in [phase] that holds [draft] takes.
     *
     * [host] is the session the question names, [phase] is the leaving session's [ConnectionPhase]
     * and [draft] the draft store it holds; both are null when no session is retained. Deciding
     * reads them and nothing else, so the caller still closes the session itself.
     */
    fun preflight(host: HostProfile, phase: ConnectionPhase?, draft: SessionDraft?): HomeCloseStep =
        asking(host, phase, draft, reasked = false) ?: HomeCloseStep.Leave

    /**
     * The step after the person answers [asked].
     *
     * A phase that no longer closes the session keeps the draft, so nothing is discarded and Home
     * goes without another question. A draft edited, retargeted, attached to, replaced, sent or
     * already closed since the question opened is not the draft they approved, so they are asked
     * again about whatever the close would discard now.
     */
    fun answer(
        asked: HomeCloseStep.Ask,
        host: HostProfile,
        phase: ConnectionPhase?,
        draft: SessionDraft?,
    ): HomeCloseStep {
        val now = asking(host, phase, draft, reasked = true) ?: return HomeCloseStep.Leave
        if (draft != null &&
            DraftLossPolicy.permits(asked.approval.drafts.single().draft, draft, retainsDraft = false)
        ) return HomeCloseStep.Leave
        return now
    }

    /** The question this close needs now, or null when [phase] and [draft] discard nothing. */
    private fun asking(
        host: HostProfile,
        phase: ConnectionPhase?,
        draft: SessionDraft?,
        reasked: Boolean,
    ): HomeCloseStep.Ask? {
        val discard = homeCloseDiscard(phase, draft) ?: return null
        return HomeCloseStep.Ask(
            DraftLossApproval(
                DraftLossAction.HomeClose(host, phase),
                listOf(DraftLossEntry(host, discard)),
            ),
            draft?.label.orEmpty(),
            reasked,
        )
    }
}

/** The draft a Home close would discard, or null when [phase] and [draft] discard nothing. */
private fun homeCloseDiscard(phase: ConnectionPhase?, draft: SessionDraft?): DraftLeave.Discard? =
    (HomeLeavePolicy.decide(phase, draft) as? HomeExit.Close)?.loss as? DraftLeave.Discard
