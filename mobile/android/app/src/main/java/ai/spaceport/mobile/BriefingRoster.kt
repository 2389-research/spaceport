// ABOUTME: Prepares the Briefing roster rows one mobile projection publishes.
// ABOUTME: Keys each row by its session, states unread, empty and retained, and ages it by the caller's clock.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.MobileCoverage
import uniffi.spaceport_mobile.MobileReading
import uniffi.spaceport_mobile.MobileView

/**
 * How long before the caller's own clock this roster read the report one row shows.
 *
 * The two cases stay apart because a clock that stepped back cannot support an age. [Elapsed] with
 * no milliseconds would claim the report was read just now, so a reading later than the question
 * asked about it states [Unstated] instead.
 */
internal sealed interface BriefingAge {
    /** The report was read [ms] milliseconds before the caller's now, on that same caller's clock. */
    data class Elapsed(val ms: Long) : BriefingAge

    /** The caller's clock reads earlier than the report, so no age is stated. */
    data object Unstated : BriefingAge
}

/** Whether the connection behind a roster still refreshes the readings its rows show. */
internal enum class BriefingLink {
    /** The connection is up, so every row is what the projection last published. */
    CURRENT,

    /**
     * The connection ended, so every row is the last report retained, and each age is the time
     * since it. Nothing in a retained roster claims those rows still hold.
     */
    RETAINED,
}

/** How the caller's own selection stands against the reading a roster was prepared from. */
internal enum class BriefingChosen {
    /** The caller supplied no selection, so no row is drawn as the person's. */
    NOTHING,

    /** One row is the selected session; it is the row whose [BriefingRow.chosen] is true. */
    ROW,

    /**
     * The caller supplied a selection this reading does not name exactly once: the session is gone
     * from the reading, the projection names its key twice, or the selection was recorded in
     * another connection generation. No row is marked chosen, so no substitute is offered.
     */
    REFUSED,
}

/**
 * One row of a prepared Briefing roster.
 *
 * The row names a session by [key], not by where it was listed, so a replaced roster draws the
 * same session at its new place and whichever session lands in an old place is its own row. A
 * status, sequence, revision or time changes without making the row a different session.
 */
internal data class BriefingRow(
    /** The saved connection, daemon boot and pane this row is. Nothing displays or decodes it. */
    val key: RosterKey,
    /** The daemon's own status for the session, verbatim. No action is derived from it here. */
    val status: String,
    /** Whether this row is a fresh report or the last one retained when the connection ended. */
    val reading: MobileReading,
    /** What the projection kept for the interval since its last check; never a claimed quiet. */
    val coverage: MobileCoverage,
    /** How long before the caller's clock this row's report was read. */
    val age: BriefingAge,
    /** Whether this row is the session the caller selected. */
    val chosen: Boolean,
)

/**
 * What one mobile projection's Briefing roster holds.
 *
 * The cases a shorter reading would merge stay apart: [Unread] is a connection that has published
 * no reading yet, which is a different fact from a reading that published no session. A [Read]
 * whose rows are empty and whose [Read.unshown] is zero published no agent session: the daemon may
 * have listed none, or the projection may have named no connection to list them under, so an empty
 * roster never claims no agent is running. A [Read] whose rows are empty and whose [Read.unshown]
 * is not zero published readings this roster could not show, so the person is not told the list is
 * empty either.
 */
internal sealed interface BriefingList {
    /** No reading has arrived for this connection, so the roster claims nothing about any session. */
    data object Unread : BriefingList

    /** One published reading, the rows this roster prepared from it, and what it could not show. */
    data class Read(
        /** How the caller's selection stands against this reading. */
        val chosen: BriefingChosen,
        /** Whether the connection still refreshes the reading these rows were prepared from. */
        val link: BriefingLink,
        /** One row per session the reading names exactly once, in the projection's order. */
        val rows: List<BriefingRow>,
        /**
         * How many published readings this roster could not show: an entry that named no
         * connection, boot or pane, or an entry whose key the projection now names twice. They are
         * counted rather than shown as one of two readings, so a partial list is not presented as
         * the whole reading.
         */
        val unshown: Int,
    ) : BriefingList
}

/**
 * Prepares the Briefing roster rows a person chooses a session from.
 *
 * The rows are the projection's own readings (`MobileView.observations`) and nothing else: this
 * copies no reading, reads no saved catalog, pane list or title, and neither activates a pane nor
 * authorizes input. A row carries the daemon's status, whether that report is fresh or retained,
 * the interval's coverage and the age the caller asked for. The displayed terminal and its input
 * target remain the separate gates they already are.
 *
 * A reading that names no connection, daemon boot or pane names no session, so it gets no row. A
 * key the projection names twice gets no row either: no rule may prefer the first listing or the
 * later status, so both listed readings are counted in [BriefingList.Read.unshown] instead. The
 * [ViewRoster] built from the same projection answers both refusals, so this roster never re-derives
 * what the projection said.
 *
 * Nothing here reads a clock, a transport, a terminal, a store or a file. The caller supplies the
 * time it asks at, so a screen and a test decide every age, and a selection recorded in another
 * connection generation names no row. Selecting, preparing and reading stay read-only: nothing
 * focuses, resizes, attaches to, sends input to or marks anything reviewed.
 */
internal object BriefingRoster {
    /**
     * The roster [view] publishes for the caller's [selection], with every age taken at [now] on the
     * caller's own clock.
     *
     * [generation] is the caller's own count of how many times the connection behind [view] has
     * started. It is compared and never derived here, so a selection the caller recorded in an
     * earlier generation is refused instead of resolving to whatever now holds its pane.
     */
    fun prepare(view: MobileView, generation: Long, selection: RosterSelection?, now: Long): BriefingList {
        // A projection that has read no snapshot names no time either, so no row is claimed for it.
        view.observedAt ?: return BriefingList.Unread
        val roster = ViewRoster(view, generation)
        // The selection is resolved once, against the same reading the rows come from, so the row
        // marked chosen is the one this roster states and not a second, narrower answer.
        val resolved = selection?.let(roster::resolve)
        val chosen = when {
            selection == null -> BriefingChosen.NOTHING
            resolved == null -> BriefingChosen.REFUSED
            else -> BriefingChosen.ROW
        }
        val chosenKey = resolved?.let(::rosterKey)
        val keys = linkedSetOf<RosterKey>()
        val rows = mutableListOf<BriefingRow>()
        var unshown = 0
        for (observation in view.observations) {
            val key = rosterKey(observation)
            if (key == null) {
                // An entry that names no place names no session, and no id is guessed for it.
                unshown++
                continue
            }
            if (!keys.add(key)) continue
            // The roster answers only while it still names this key exactly once, so a key the
            // projection retargeted onto another reading gets no row.
            val named = roster.resolve(RosterSelection(key, generation))
            if (named == null) {
                unshown += view.observations.count { rosterKey(it) == key }
                continue
            }
            rows += BriefingRow(
                key = key,
                status = named.status,
                reading = named.reading,
                coverage = named.coverage,
                age = ageOf(named.lastSeenMs, now),
                chosen = key == chosenKey,
            )
        }
        return BriefingList.Read(
            chosen = chosen,
            link = if (view.disconnected) BriefingLink.RETAINED else BriefingLink.CURRENT,
            rows = rows,
            unshown = unshown,
        )
    }

    /**
     * The age of a report read at [lastSeen], asked about at [now].
     *
     * Both times come from the caller's one clock. A time no clock can hold as a signed distance,
     * or one later than the question asked about it, states no age rather than being reordered
     * into a fresh one.
     */
    private fun ageOf(lastSeen: ULong, now: Long): BriefingAge =
        when {
            lastSeen > Long.MAX_VALUE.toULong() -> BriefingAge.Unstated
            now >= lastSeen.toLong() -> BriefingAge.Elapsed(now - lastSeen.toLong())
            else -> BriefingAge.Unstated
        }
}
