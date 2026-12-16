// ABOUTME: Decides when an explicit leave would discard an unsent terminal draft.
// ABOUTME: Refuses a confirmation whose draft was edited or retargeted.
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
 * Asks before an explicit leave actually discards unsent content.
 *
 * This policy is for explicit leaves only: Back, Home, a session switch or a disconnect.
 * Recreation, rotation and a re-render never ask. The caller states whether its leave retains the
 * session owning the draft, because a parked connected session and a session being closed are
 * different leaves. A pane switch retains the draft for an explicit retarget, so it asks nothing.
 *
 * Neither function writes the draft. The operator cancelling a confirmation leaves every part of
 * it in place for the next Compose.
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
}
