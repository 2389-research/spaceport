// ABOUTME: Preflights the draft a person's explicit session leave would discard before it closes.
// ABOUTME: Binds the intended action, session and draft so a stale approval leaves nothing.
package ai.spaceport.mobile

/**
 * The explicit leave a person must approve before it discards an unsent draft.
 *
 * `MainActivity` ends a retained session when the person forgets it, from Remove host, Remove
 * session, a host edit or a trusted-key forget, and when they choose Disconnect. Every one of those
 * closes the retained controller, and the session's draft has no other copy, so each discards it.
 * Parking is not a leave: Home parks a connected session instead of ending it and keeps the draft,
 * so a session that stays parked is never asked about.
 *
 * This policy is nonvisual and read-only: it closes nothing and writes no draft. A later caller
 * still performs the leave after [permits] agrees. A forget that ends several sessions at once, like
 * Remove host or a trusted-key forget on an endpoint with sibling accounts, is one decision for the
 * whole batch, which [RetainedForget] asks.
 */
internal object RetainedLeave {
    /**
     * Explicit destructive actions only. Home can also close a session that cannot be parked, which
     * [HomeCloseLeave] asks about.
     */
    enum class Action {
        /** Remove host, Remove session, a host edit or a trusted-key forget. */
        Forget,

        /** Disconnect in the terminal's Session menu. */
        Disconnect,
    }

    /** The intended action, session and draft one person approved. */
    class Approval(
        /** The leave this answer belongs to; a Disconnect answer is not a Forget answer. */
        val action: Action,
        /** The session the person meant to end. Another session is a different leave. */
        val host: HostProfile,
        val draft: DraftLeave.Discard,
    )

    /**
     * The approval [action] on [host] needs, or null when that leave discards no unsent draft.
     *
     * [draftOf] reads the retained session's only draft store and answers null when this phone
     * retains no session for [host], as it does before a first open or after a close. Asking
     * changes neither the retained sessions nor any draft.
     */
    fun preflight(
        action: Action,
        host: HostProfile,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Approval? {
        val draft = draftOf(host) ?: return null
        val loss = DraftLossPolicy.decide(draft, retainsDraft = false)
        if (loss !is DraftLeave.Discard) return null
        return Approval(action, host, loss)
    }

    /**
     * True only while [action] on [host] would still discard exactly the approved draft.
     *
     * Another action or another session is a different leave, and an edited session profile is a
     * different session. An edited, retargeted or replaced draft is not the one the person
     * approved. A draft sent, cleared, recreated or already closed in the meantime would no longer
     * discard that draft, so this refuses and the session stays. The caller asks again after that,
     * which names whatever the leave would discard now.
     */
    fun permits(
        approval: Approval,
        action: Action,
        host: HostProfile,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Boolean {
        if (approval.action != action) return false
        if (approval.host != host) return false
        val draft = draftOf(host) ?: return false
        if (draft.isEmpty) return false
        return DraftLossPolicy.permits(approval.draft, draft, retainsDraft = false)
    }
}
