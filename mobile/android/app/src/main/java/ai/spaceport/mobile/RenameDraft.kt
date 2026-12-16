// ABOUTME: Preflights the draft a saved session's rename would discard before it writes the catalog.
// ABOUTME: Binds the new name and the older saved session, so a stale answer renames nothing.
package ai.spaceport.mobile

/**
 * The catalog edit a person must approve before a rename discards an unsent draft.
 *
 * Saving a session name replaces the saved profile with one under the new name: `Pages.addSession`
 * writes the new profile and then forgets the older one, and forgetting it closes the retained
 * controller whose `SessionController.close` clears the only copy of the session's draft. The draft,
 * its attachment and the pane it was written for would go with it, so the question belongs before
 * that write, not after.
 *
 * The answer names the exact rename it approves: the older saved session and the new name. A name
 * typed afterwards, another older session, or a draft edited since is a different rename, and
 * [permits] refuses it. Saving under the same name is not a rename, so it asks nothing and
 * [preflight] answers null for it.
 *
 * This policy is nonvisual and read-only: it writes no profile, closes no session and reads no
 * draft beyond [draftOf]. The decision about what one session's leave discards stays with
 * [RetainedForget], which [preflight] and [permits] delegate to.
 */
internal object RenameDraft {
    /** The rename and the drafts it would discard, as one person approved them. */
    class Approval(
        /** The saved session the rename replaces; another older session is a different rename. */
        val older: HostProfile,
        /** The profile about to be saved under the new name; another name is a different rename. */
        val next: HostProfile,
        /** The forget of [older] and every draft it would discard. */
        val forget: RetainedForget.Approval,
    )

    /**
     * The approval renaming [older] to [next] needs, or null when that rename discards no draft.
     *
     * [draftOf] reads the retained session's only draft store and answers null when this phone
     * retains no session for [older], as it does before a first open or after a close. Asking
     * changes neither the saved sessions nor any draft.
     */
    fun preflight(
        older: HostProfile,
        next: HostProfile,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Approval? {
        if (older == next) return null
        val forget = RetainedForget.preflight(RetainedLeave.Action.Forget, listOf(older), draftOf)
            ?: return null
        return Approval(older, next, forget)
    }

    /**
     * True only while renaming [older] to [next] would still discard exactly the approved draft.
     *
     * Another new name or another older session is a different rename, and [older]'s draft must
     * still be the one the person saw. A draft sent, cleared, retargeted or replaced since refuses,
     * so the caller renames nothing and asks again with whatever that rename would discard now.
     */
    fun permits(
        approval: Approval,
        older: HostProfile,
        next: HostProfile,
        draftOf: (HostProfile) -> SessionDraft?,
    ): Boolean {
        if (approval.older != older) return false
        if (approval.next != next) return false
        return RetainedForget.permits(approval.forget, RetainedLeave.Action.Forget, listOf(older), draftOf)
    }
}
