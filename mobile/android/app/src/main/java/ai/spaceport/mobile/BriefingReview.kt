// ABOUTME: Resolves one Briefing row's review marker and the explicit change a detail tap makes.
// ABOUTME: Keeps the app's per-session agent mark: only finished work carries one, and one row changes.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.MobileView

/** The word a screen reader hears for a session the person already marked reviewed. */
internal const val REVIEWED = "Reviewed"

/** The daemon's own status for work that finished and can be reviewed. */
private const val FINISHED = "done"

/**
 * What the Briefing detail knows about the review marker of the row it shows.
 *
 * The marker is the app's own per-session mark ([AgentMark.settled]), the one the Home list sets
 * from its mark menu, and nothing here is a claim about an agent's work. [Ready] is finished work
 * the projection places, so the detail draws that marker and the one explicit action that sets or
 * clears it. [NotFinished] and [Unplaced] keep the two reasons no marker is offered apart: the
 * daemon's own status is not finished work, and the projection places no row of the app's board
 * for the session, so the existing mark path has no key to write.
 */
internal sealed interface BriefingReview {
    /** This row is finished work, and [row] is the app's own row for the session it names. */
    data class Ready(
        /** The app's own row, carrying the [AgentId] the mark path writes and its [AgentRow.seq]. */
        val row: AgentRow,
        /** Whether the person's review marker stands for this row's sequence now. */
        val reviewed: Boolean,
    ) : BriefingReview

    /** The daemon's status for this row is not finished work, so no review marker is offered. */
    data object NotFinished : BriefingReview

    /** The projection places no row for this session, so the app's mark path names none. */
    data object Unplaced : BriefingReview
}

/**
 * The review marker state of the Briefing row [selection] names in [view], read in [generation]
 * against the app's per-session [marks] and the board rows [saved] it last read, at [now] on the
 * caller's clock.
 *
 * The selected row is resolved against the projection again, so a choice recorded in another
 * generation, a session the projection lists twice or not at all, and a pane no tab and workspace
 * places carry no review marker. Only finished work carries one: the daemon's own status must be
 * `done` on the row's reading and on the app's board row, and that board row must name its
 * session, which is the rule the Home list's mark menu and [AgentCatalog.mark] keep together.
 *
 * [BriefingReview.Ready.reviewed] is the marker the app holds for this row's own sequence, never
 * one set for an earlier sequence and never a marker of a same-named neighbour. Nothing is written
 * or moved here: the detail only reads what [AgentCatalog.mark] wrote, through the same
 * [AgentMark.current] rule the Home list's display paths read it with.
 */
internal fun briefingReview(
    host: HostProfile,
    view: MobileView,
    generation: Long,
    selection: RosterSelection,
    marks: Map<AgentId, AgentMark>,
    saved: List<AgentRow>,
    now: Long,
): BriefingReview {
    if (selection.generation != generation) return BriefingReview.Unplaced
    val reading = ViewRoster(view, generation).resolve(selection) ?: return BriefingReview.Unplaced
    val key = selection.key
    val row =
        AgentBoard.rows(host, view)
            .firstOrNull { it.boot == key.bootId && it.id == key.paneId && !it.name.isNullOrBlank() }
            ?: return BriefingReview.Unplaced
    if (reading.status != FINISHED || row.status != FINISHED) return BriefingReview.NotFinished
    return BriefingReview.Ready(row, briefingReviewed(marks, saved, row, now))
}

/**
 * Whether the app's review marker stands for [row] as the board rows [saved] last read it, read at
 * [now] on the caller's clock.
 *
 * A marker belongs to the sequence the app observed: a row whose sequence the board has not read
 * is new work, so a marker set for an earlier sequence is not this row's marker, and a row the
 * board has no reading of carries none. Only finished work carries one: both the joined board row
 * and [row] itself must carry the daemon's `done`, the rule [briefingReview] and the Home list's
 * mark menu keep. The stored mark is read through [AgentMark.current] at [now], so a settled flag
 * a non-finished status clears is never drawn as a review here either. The two rows are joined by
 * [AgentRow.key] alone, so a same-named neighbour never answers for this row.
 */
internal fun briefingReviewed(
    marks: Map<AgentId, AgentMark>,
    saved: List<AgentRow>,
    row: AgentRow,
    now: Long,
): Boolean {
    val observed = saved.firstOrNull { it.key == row.key } ?: return false
    if (observed.seq != row.seq || row.status != FINISHED || observed.status != FINISHED) return false
    return marks[row.key]?.current(row.status, now)?.settled == true
}

/**
 * The Briefing rows of [view] whose review marker stands, by the [RosterKey] each row carries,
 * read at [now] on the caller's clock.
 *
 * The rows are the same board rows [briefingReview] resolves, so the roster and the detail name
 * one marker per session, and a row whose report the projection no longer lists or names twice
 * carries none.
 */
internal fun briefingReviewedKeys(
    host: HostProfile,
    view: MobileView,
    marks: Map<AgentId, AgentMark>,
    saved: List<AgentRow>,
    now: Long,
): Set<RosterKey> {
    val published = view.observations.mapNotNull(::rosterKey).associateBy { it.bootId to it.paneId }
    return AgentBoard.rows(host, view)
        .filter { row -> briefingReviewed(marks, saved, row, now) }
        .mapNotNull { row -> published[row.boot to row.id] }
        .toSet()
}

/**
 * The app's own mark for [row] after the person chooses [reviewed], or null when that tap changes
 * no marker this row may carry.
 *
 * The existing [AgentMark] fields are carried and read at [now] by the same rule the Home list
 * uses, so a pin or a snooze on the session survives the review and a lapsed snooze is cleared
 * rather than kept. Only finished work carries a review marker, and returning a row to review that
 * carries no marker changes nothing, so a stray tap moves no marker. The answer is for [row]'s own
 * [AgentRow.key] alone, so [AgentCatalog.mark] writes that one session and every other row's
 * marker keeps what it was.
 */
internal fun briefingReviewedMark(
    marks: Map<AgentId, AgentMark>,
    row: AgentRow,
    reviewed: Boolean,
    now: Long,
): AgentMark? {
    if (row.status != FINISHED) return null
    val current = (marks[row.key] ?: AgentMark()).current(row.status, now)
    if (current.settled == reviewed) return null
    return current.copy(settled = reviewed)
}
