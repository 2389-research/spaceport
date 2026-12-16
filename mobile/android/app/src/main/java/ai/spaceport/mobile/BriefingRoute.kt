// ABOUTME: Validates a selected Briefing row as a route to one exact pane of a live projection.
// ABOUTME: Keeps the caller's anchor for the return and refuses stale, repeated, unplaced, offline and foreign rows.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.MobileReading
import uniffi.spaceport_mobile.MobileView

/**
 * The exact pane a selected Briefing row routes to.
 *
 * [key] is the session identity the projection itself published, and [workspace] and [tab] are the
 * place that same projection puts the pane in. The ids are copied once, so a record the projection
 * rewrites in place afterwards cannot move a destination a caller already holds. No label, status,
 * terminal title or agent name is part of a destination: display text never names a pane to focus,
 * and a route carries no expected agent text for the walk it feeds.
 */
internal data class BriefingDestination(
    /** The saved connection, daemon boot and pane this destination is. Nothing displays or decodes it. */
    val key: RosterKey,
    /** The daemon's workspace that holds the pane's tab. */
    val workspace: String,
    /** The daemon's tab that holds the pane. */
    val tab: String,
) {
    /** The daemon's pane id; kept once, in [key]. */
    val pane: String get() = key.paneId

    /** Nothing displays or logs the ids, so neither does this text. */
    override fun toString(): String = "BriefingDestination(redacted)"
}

/**
 * Why a selected Briefing row routes to no pane.
 *
 * The cases stay apart because each is a different thing to tell the person: a connection that
 * ended, a row from before a reconnect, a row of another saved connection, a row from another
 * daemon boot, a session the projection names twice, a session it names not at all, and a pane
 * listed outside any tab and workspace it also lists. Nothing here merges them into one
 * "unavailable".
 */
internal enum class BriefingRefusal {
    /** The connection ended or its host key was challenged, so only a retained report remains. */
    OFFLINE,

    /** The row was chosen in another connection generation, so its pane id names no session now. */
    OTHER_GENERATION,

    /** The row names another saved connection than the projection in hand was read from. */
    OTHER_CONNECTION,

    /** The row names another daemon boot than the projection in hand reports. */
    OTHER_BOOT,

    /** The projection names this session, its pane or the pane's tab more than once. */
    AMBIGUOUS,

    /** The projection names no such session or pane, or has published no reading at all. */
    ABSENT,

    /** The projection lists the pane but no tab and workspace of its own to reach it through. */
    UNPLACED,
}

/** What one projection answers for a selected Briefing row. */
internal sealed interface BriefingRoute {
    /**
     * The row names exactly one pane this projection places, so a caller may route to it.
     *
     * [Ready] says the destination exists in this projection and nothing further: it claims no
     * focus, authorizes no input, and the displayed terminal with its own input target stay the
     * separate gates they already are.
     */
    data class Ready(
        /** The pane the row routes to, by the ids the projection published. */
        val destination: BriefingDestination,
        /** The row the caller keeps while it is away, to come back to the same selection. */
        val anchor: BriefingAnchor,
    ) : BriefingRoute

    /** The row names no pane this projection can route to, for [reason]. */
    data class Refused(val reason: BriefingRefusal) : BriefingRoute

    companion object {
        /**
         * The pane [selection] routes to in [view], with the anchor for the return, or why this
         * projection gives none.
         *
         * [generation] is the caller's own count of how many times the connection behind [view] has
         * started. It is compared and never derived here, so a row chosen before a reconnect is
         * refused instead of resolving to whatever now holds its pane. The facts are checked in one
         * order, so the first that refuses the row is the reason the caller gets: a projection that
         * cannot be used at all, then a row from another generation, then one from another
         * connection, another boot, another session, another pane, and at last a pane nothing
         * places.
         *
         * Nothing here reads a label, status or title, guesses which pane is focused, and nothing
         * focuses, resizes, attaches to, spawns, connects, sends or marks anything reviewed.
         */
        fun validate(view: MobileView, generation: Long, selection: RosterSelection): BriefingRoute {
            if (view.disconnected || view.hostChallenge != null) {
                return BriefingRoute.Refused(BriefingRefusal.OFFLINE)
            }
            if (selection.generation != generation) {
                return BriefingRoute.Refused(BriefingRefusal.OTHER_GENERATION)
            }
            // A projection that has published no reading names no connection, boot or pane either.
            if (view.observedAt == null) return BriefingRoute.Refused(BriefingRefusal.ABSENT)
            // One projection is read from one saved connection, so a reading of another connection
            // means this view is not the one the row was chosen in.
            val connections = view.observations.mapNotNull { it.host.takeIf(String::isNotEmpty) }.toSet()
            if (connections.isNotEmpty() && connections != setOf(selection.key.host)) {
                return BriefingRoute.Refused(BriefingRefusal.OTHER_CONNECTION)
            }
            if (selection.key.bootId != view.bootId) {
                return BriefingRoute.Refused(BriefingRefusal.OTHER_BOOT)
            }
            return when (val result = ViewRoster(view, generation).resolution(selection)) {
                RosterResolution.OtherGeneration -> BriefingRoute.Refused(BriefingRefusal.OTHER_GENERATION)
                RosterResolution.Ambiguous -> BriefingRoute.Refused(BriefingRefusal.AMBIGUOUS)
                RosterResolution.Absent -> BriefingRoute.Refused(BriefingRefusal.ABSENT)
                is RosterResolution.Named -> if (result.reading.reading == MobileReading.REPORTED) {
                    place(view, selection)
                } else {
                    BriefingRoute.Refused(BriefingRefusal.OFFLINE)
                }
            }
        }

        /**
         * The destination for [selection]'s pane, or why this projection lists no single one.
         *
         * The pane, its tab and that tab's workspace are the daemon's own records and are matched by
         * id alone. Until all three are listed exactly once, no request aims anywhere: a pane listed
         * twice has no tab to pick, and a pane whose tab or workspace the projection does not list
         * cannot be reached by a walk that focuses them.
         */
        private fun place(view: MobileView, selection: RosterSelection): BriefingRoute {
            val key = selection.key
            val panes = view.panes.filter { pane -> pane.id == key.paneId }
            if (panes.isEmpty()) return BriefingRoute.Refused(BriefingRefusal.ABSENT)
            if (panes.size > 1) return BriefingRoute.Refused(BriefingRefusal.AMBIGUOUS)
            val tabs = view.tabs.filter { tab -> tab.id == panes.single().tabId }
            if (tabs.isEmpty()) return BriefingRoute.Refused(BriefingRefusal.UNPLACED)
            if (tabs.size > 1) return BriefingRoute.Refused(BriefingRefusal.AMBIGUOUS)
            val tab = tabs.single()
            val matches = view.workspaces.count { it.id == tab.workspaceId }
            if (matches == 0 || tab.id.isBlank() || tab.workspaceId.isBlank()) {
                return BriefingRoute.Refused(BriefingRefusal.UNPLACED)
            }
            if (matches > 1) return BriefingRoute.Refused(BriefingRefusal.AMBIGUOUS)
            return BriefingRoute.Ready(
                destination = BriefingDestination(key, tab.workspaceId, tab.id),
                anchor = BriefingAnchor(selection),
            )
        }
    }
}

/**
 * The row a caller comes back to after it has visited that row's pane.
 *
 * The caller owns the anchor: it takes one when a route is ready, keeps it in memory for the length
 * of the visit and hands it back on return. Nothing here stores, persists, transfers or replays it,
 * so an anchor left over from an earlier visit is the caller's mistake to discard and never a
 * destination this module resumes on its own. It carries no reading, no draft and no terminal
 * content.
 */
internal data class BriefingAnchor(val selection: RosterSelection) {
    /**
     * The same destination this projection still gives the anchored row, or why it gives none.
     *
     * [generation] is the connection's own count now, not the one the anchor was taken in, so a
     * reconnect refuses the anchor rather than resolving whatever now holds that pane. Every other
     * answer is the one [BriefingRoute.validate] gives: a row whose session is gone, listed twice,
     * from another boot or connection, or unplaced comes back refused instead of selected in a
     * replacement's place. A [BriefingRoute.Ready] answer carries the same [selection], so the
     * caller hands it to the roster and the row it left is the row marked chosen.
     */
    fun restore(view: MobileView, generation: Long): BriefingRoute =
        BriefingRoute.validate(view, generation, selection)
}
