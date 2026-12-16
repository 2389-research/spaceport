// ABOUTME: Classifies what leaving the terminal for Home does to the retained session it leaves.
// ABOUTME: Names the unsent draft a closing exit would discard, without asking anything.
package ai.spaceport.mobile

/**
 * What Home does to the one retained session it leaves.
 *
 * Home is a leave, not a disconnect. A connected session parks, so the daemon keeps its terminal
 * and the retained session keeps its draft; a session already parked stays as it stands. The other
 * phases have no live terminal to keep, so Home closes the session and forgets it. [Close] carries
 * the draft that close would discard, so a caller can ask before it happens. Deciding never asks,
 * writes a draft or changes a session list.
 */
internal sealed interface HomeExit {
    /** No retained session is selected, so Home leaves nothing. */
    data object None : HomeExit

    /** The connected session parks, so the daemon keeps its terminal and the draft stays retained. */
    data object Park : HomeExit

    /** The session is already parked, so Home leaves it and its draft as they stand. */
    data object Keep : HomeExit

    /** The session has no live terminal to keep, so Home closes it and discards this draft. */
    class Close(
        /** The draft this close would discard, read once so a later edit is a different draft. */
        val loss: DraftLeave,
    ) : HomeExit
}

/** The exit Home takes from the session it leaves, as `MainActivity.leaveHome` performs it. */
internal object HomeLeavePolicy {
    /**
     * The exit leaving a session in [phase] takes.
     *
     * [phase] is the leaving session's [ConnectionPhase] and [draft] the draft store it holds; both
     * are null when Home has no selected session. Deciding only reads them, so the caller still
     * parks, closes and removes the session itself.
     */
    fun decide(phase: ConnectionPhase?, draft: SessionDraft?): HomeExit {
        if (phase == null) return HomeExit.None
        return when (phase) {
            ConnectionPhase.Connected -> HomeExit.Park
            ConnectionPhase.Parked -> HomeExit.Keep
            ConnectionPhase.Disconnected,
            ConnectionPhase.Connecting,
            ConnectionPhase.Trust,
            ConnectionPhase.Password,
            ConnectionPhase.Failed -> HomeExit.Close(lossOf(draft))
        }
    }

    /** A retained session always holds one draft store; without one, nothing is unsent. */
    private fun lossOf(draft: SessionDraft?): DraftLeave =
        if (draft == null) DraftLeave.Empty else DraftLossPolicy.decide(draft, retainsDraft = false)
}
