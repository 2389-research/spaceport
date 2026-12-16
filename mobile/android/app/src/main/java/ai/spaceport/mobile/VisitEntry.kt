// ABOUTME: Names the choice of what visiting an agent opens, defaulting to existing navigation.
// ABOUTME: Keeps this build's visits on the terminal walk until the agent detail ships (#729).
package ai.spaceport.mobile

/**
 * Whether this build opens the agent detail a Briefing visit asks for. The
 * Android detail arrives with #729, so until then a visit keeps the existing
 * terminal walk whatever choice is saved.
 */
internal const val AGENT_DETAIL_AVAILABLE = false

/**
 * What visiting an agent opens: the existing terminal walk, or the agent's
 * Briefing detail.
 *
 * [EXISTING] is the default and the only behavior this build can take, because
 * the Android detail arrives with #729. The saved value is read when a visit
 * starts rather than when the choice is saved, so changing it never moves the
 * current view, focuses or resizes a terminal, closes a session, reconnects,
 * sends or replays input, or touches a draft: only the next visit's decision
 * reads it.
 */
internal enum class VisitEntry(val saved: String) {
    EXISTING("existing"),
    BRIEFING("briefing");

    /**
     * Whether the visit starting now opens the existing terminal walk.
     *
     * An explicit terminal request keeps the terminal whatever the saved
     * choice is, and a build without the agent detail keeps it too. Deciding
     * reads no session and writes nothing.
     */
    fun opensTerminal(detailAvailable: Boolean, explicitTerminal: Boolean): Boolean =
        explicitTerminal || !detailAvailable || this == EXISTING

    companion object {
        /**
         * The saved choice. Missing is normal, and a damaged value reads as
         * [EXISTING] — the client's settings diagnostics never rewrite it — so
         * a bad setting can never open something other than the terminal.
         */
        fun parse(saved: String?): VisitEntry = entries.firstOrNull { it.saved == saved } ?: EXISTING
    }
}
