// ABOUTME: Preflights the draft a third retained session would discard before the open.
// ABOUTME: Rechecks the order, intended host and victim draft so a stale approval opens nothing.
package ai.spaceport.mobile

/**
 * The third-session eviction a person must approve before it discards an unsent draft.
 *
 * This policy is nonvisual and read-only: it opens nothing and ends nothing. A later caller still
 * performs the eviction after [permits] agrees.
 *
 * [preflight] names the host the person meant to open, the retained host the current order retires,
 * and that host's draft. [permits] compares a later open with the same order, host and draft, so a
 * reorder, retarget or recreated draft refuses it.
 */
internal object RetainedEviction {
    /** The intended host, victim and draft one operator approved. */
    class Approval(
        val opening: HostProfile,
        val victim: HostProfile,
        val draft: DraftLeave.Discard,
    )

    /**
     * The approval opening [host] needs, or null when the open retires no unsent draft.
     *
     * [order] is the retained order, oldest first, before the open. [draftOf] reads a retained
     * host's only draft store. Asking changes neither the order nor any draft.
     */
    fun preflight(
        host: HostProfile,
        order: Collection<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Approval? {
        val victim = RetainedSessions.evicted(order, host) ?: return null
        val draft = draftOf(victim) ?: return null
        val loss = DraftLossPolicy.decide(draft, retainsDraft = false)
        if (loss !is DraftLeave.Discard) return null
        return Approval(host, victim, loss)
    }

    /**
     * True only while opening [host] would discard exactly the approved draft.
     *
     * A reordered retained list can make another host the victim, and an edited intended host is a
     * different open. A retargeted, edited, replaced or recreated victim draft is not the one the
     * operator approved. A draft sent or cleared in the meantime refuses the approval because the
     * open would no longer discard anything.
     */
    fun permits(
        approval: Approval,
        host: HostProfile,
        order: Collection<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Boolean {
        if (approval.opening != host) return false
        if (RetainedSessions.evicted(order, host) != approval.victim) return false
        val draft = draftOf(approval.victim) ?: return false
        if (draft.isEmpty) return false
        return DraftLossPolicy.permits(approval.draft, draft, retainsDraft = false)
    }
}
