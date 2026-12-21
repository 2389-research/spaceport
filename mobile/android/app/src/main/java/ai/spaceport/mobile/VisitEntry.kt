// ABOUTME: Names the choice of what visiting an agent opens, defaulting to existing navigation.
// ABOUTME: Keeps this build's visits on its Briefing screen once one ships, and on the terminal otherwise.
package ai.spaceport.mobile

/**
 * Whether an Android screen presents an agent's Briefing in this build.
 *
 * The Briefing roster (#754) is openable from Home's agent row, and the agent detail lands in
 * #760, which wires its own surface. A Briefing choice therefore opens the roster, whose
 * Terminal control is the separate request for the existing interactive terminal; the roster
 * itself opens and focuses nothing.
 */
internal const val AGENT_BRIEFING_AVAILABLE = true

/**
 * What visiting an agent opens: the existing terminal walk, or the agent's Briefing.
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
     * without an agent Briefing keeps it too. Deciding reads no session and writes nothing.
     */
    fun opensTerminal(briefingAvailable: Boolean, explicitTerminal: Boolean): Boolean =
        explicitTerminal || !briefingAvailable || this != BRIEFING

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
    opensTerminal(AGENT_BRIEFING_AVAILABLE, explicitTerminal = false)
