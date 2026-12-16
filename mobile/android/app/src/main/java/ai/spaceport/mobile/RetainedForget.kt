// ABOUTME: Preflights the drafts a multi-session forget would discard as one all-or-nothing answer.
// ABOUTME: Binds the exact batch, action and draft owners so a stale approval forgets nothing.
package ai.spaceport.mobile

/**
 * The multi-session forget a person must approve before it discards an unsent draft.
 *
 * `MainActivity` can end several retained sessions in one forget: Remove host removes every session
 * of an account, a host edit replaces the account's saved sessions, and forgetting a trusted key
 * closes every profile on that endpoint, including sibling accounts that share the host and port.
 * Those sessions leave together or not at all, so one approval names the whole batch and every draft
 * it would discard. The person never approves a batch that silently drops one draft and keeps
 * another.
 *
 * This policy is nonvisual and read-only: it closes nothing and writes no draft. A later caller
 * still performs the forget after [permits] agrees. [RetainedLeave] decides what one session's leave
 * discards, so this object adds only the batch. A catalog write that also binds a new name or a new
 * destination layers that on top: [RenameDraft] for one renamed session and [HostEditDraft] for a
 * host edit's whole batch.
 */
internal object RetainedForget {
    /** The action, exact batch and per-session drafts one person approved. */
    class Approval(
        /** The leave this answer belongs to; a Disconnect answer is not a Forget answer. */
        val action: RetainedLeave.Action,
        /** Every session meant to be forgotten, including the ones with no unsent draft. */
        val hosts: Set<HostProfile>,
        /** Each session in [hosts] whose draft the forget would discard, in batch order. */
        val drafts: List<RetainedLeave.Approval>,
    )

    /**
     * The approval forgetting [targets] needs, or null when the batch discards no unsent draft.
     *
     * A target named twice is one session and asks once. [draftOf] reads a retained session's only
     * draft store and answers null for a session this phone does not retain. Asking changes neither
     * the retained sessions nor any draft.
     */
    fun preflight(
        action: RetainedLeave.Action,
        targets: Collection<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Approval? {
        val hosts = targets.toSet()
        val drafts = hosts.mapNotNull { RetainedLeave.preflight(action, it, draftOf) }
        if (drafts.isEmpty()) return null
        return Approval(action, hosts, drafts)
    }

    /**
     * True only while forgetting [targets] would still discard exactly the approved drafts.
     *
     * The batch must still be the same sessions: a target added since is a different forget, and one
     * missing is not covered by this answer. Every approved draft must still be the draft the person
     * saw, and a target that had no unsent draft then may not have one now. A gained, edited,
     * retargeted, recreated, sent or closed draft refuses the whole batch, so the caller asks again
     * and that answer names whatever the batch would discard now.
     */
    fun permits(
        approval: Approval,
        action: RetainedLeave.Action,
        targets: Collection<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Boolean {
        if (approval.action != action) return false
        if (targets.toSet() != approval.hosts) return false
        val asking = preflight(action, approval.hosts, draftOf)?.drafts ?: return false
        if (asking.map { it.host }.toSet() != approval.drafts.map { it.host }.toSet()) return false
        return approval.drafts.all { RetainedLeave.permits(it, action, it.host, draftOf) }
    }
}
