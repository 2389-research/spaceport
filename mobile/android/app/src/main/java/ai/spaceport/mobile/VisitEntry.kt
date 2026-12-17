// ABOUTME: Names the choice of what visiting an agent opens, defaulting to existing navigation.
// ABOUTME: Keeps this build's visits on the terminal walk until an agent detail ships (#754, #760).
package ai.spaceport.mobile

/**
 * No Android screen presents an agent's Briefing yet: #754 builds the native roster and #760 the
 * agent detail. Until one of them lands, Home opens the terminal for every choice.
 */
internal const val AGENT_DETAIL_AVAILABLE = false

/**
 * What visiting an agent opens: the existing terminal walk, or the agent's Briefing detail.
 *
 * [EXISTING] is the default. Home's agent row reads this choice for the one visit it begins, and
 * Settings writes it. Deciding reads no session and writes nothing, so it never moves an open
 * view, ends a session or changes a draft.
 */
internal enum class VisitEntry(val saved: String) {
    EXISTING("existing"),
    BRIEFING("briefing");

    /**
     * Whether the visit starting now opens the existing terminal walk.
     *
     * An explicit terminal request keeps the terminal whatever the saved choice is, and a build
     * without the agent detail keeps it too. Deciding reads no session and writes nothing.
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

/**
 * Whether tapping an agent row on Home opens that agent's terminal for this saved choice.
 *
 * Home's agent row is the one visit the choice answers for, so this is the rule it asks. Every
 * explicit Terminal destination — Resume terminal, a shortcut, the widget, a saved session row or
 * Workspaces — names its own destination and never asks this.
 */
internal fun VisitEntry.opensTerminalFromHomeRow(): Boolean =
    opensTerminal(AGENT_DETAIL_AVAILABLE, explicitTerminal = false)
