// ABOUTME: Preflights the drafts a saved host's edit discards before it writes the catalog.
// ABOUTME: Binds the old batch and the new destination, so a stale answer edits nothing.
package ai.spaceport.mobile

/**
 * The catalog edit a person must approve before a host edit discards unsent drafts.
 *
 * `HostDetailScreen.edit` saves an edited host by writing its sessions under a new address, port or
 * account, then forgetting the older profiles. Forgetting one closes the retained controller whose
 * `SessionController.close` clears the only copy of its draft, so every session of the account leaves
 * together: an edit can discard several drafts at once, and one question names the whole batch. The
 * draft, its attachment and the pane it was written for would go with it, so the question belongs
 * before that write, not after.
 *
 * The answer names the exact edit it approves: the saved sessions it replaces and the profiles about
 * to be saved. Another destination saved afterwards, a session added since, or a draft edited since
 * is a different edit, and [permits] refuses it. An edit that changes no address, port or account
 * saves the same profiles, forgets nothing and discards no draft, so [preflight] answers null.
 *
 * This policy is nonvisual and read-only: it writes no profile, closes no session and reads no draft
 * beyond [draftOf]. What one session's leave discards stays with [RetainedForget], which [preflight]
 * and [permits] delegate to.
 */
internal object HostEditDraft {
    /** The edit and every draft it would discard, as one person approved them. */
    class Approval(
        /** The profiles about to be saved; another destination is a different edit. */
        val moved: List<HostProfile>,
        /** The forget of every saved session the edit replaces, and every draft it would discard. */
        val forget: RetainedForget.Approval,
    )

    /**
     * The approval saving [moved] in place of [older] needs, or null when that edit discards no draft.
     *
     * [draftOf] reads each retained session's only draft store and answers null when this phone
     * retains no session for a profile, as it does before a first open or after a close. Asking
     * changes neither the saved sessions nor any draft.
     */
    fun preflight(
        older: Collection<HostProfile>,
        moved: List<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Approval? {
        if (older.toSet() == moved.toSet()) return null
        val forget = RetainedForget.preflight(RetainedLeave.Action.Forget, older, draftOf)
            ?: return null
        return Approval(moved, forget)
    }

    /**
     * True only while saving [moved] in place of [older] would still discard exactly the approved
     * drafts.
     *
     * Another destination is a different edit, and the batch must still be the same saved sessions:
     * every approved draft must still be the draft the person saw, and a session that had no unsent
     * draft then may not have one now. A gained, edited, retargeted, recreated, sent or closed draft
     * refuses the whole edit, so the caller saves nothing and asks again with whatever the edit would
     * discard now.
     */
    fun permits(
        approval: Approval,
        older: Collection<HostProfile>,
        moved: List<HostProfile>,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Boolean {
        if (approval.moved != moved) return false
        return RetainedForget.permits(
            approval.forget,
            RetainedLeave.Action.Forget,
            older,
            draftOf,
        )
    }
}
