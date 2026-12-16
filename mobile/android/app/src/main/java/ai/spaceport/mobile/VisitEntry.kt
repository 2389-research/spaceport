// ABOUTME: Names the choice of what visiting an agent opens, defaulting to existing navigation.
// ABOUTME: Keeps this build's visits on the terminal walk until the agent detail ships (#729).
package ai.spaceport.mobile

/**
 * No Android detail is available yet. The Home screen still opens the terminal.
 */
internal const val AGENT_DETAIL_AVAILABLE = false

/**
 * What visiting an agent opens: the existing terminal walk, or the agent's
 * Briefing detail.
 *
 * [EXISTING] is the default. This rule is not yet wired to Home. When the
 * detail is available, consult it only for the next visit, never to move an
 * open view or change a draft.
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
        explicitTerminal || !detailAvailable || this != BRIEFING

    companion object {
        /**
         * The saved choice. Missing is normal, and a damaged value reads as
         * [EXISTING] without rewriting the stored value.
         */
        fun parse(saved: String?): VisitEntry = entries.firstOrNull { it.saved == saved } ?: EXISTING
    }
}
