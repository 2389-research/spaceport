// ABOUTME: Prepares one Briefing session's factual detail and the words its Android view draws.
// ABOUTME: States the report, its age, the review marker, what it cannot show and a withheld Terminal.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.MobileView

/**
 * One thing a Briefing session's detail draws: the session it is, the review marker and action for
 * it, a line about what it cannot show, or the separate Terminal target.
 *
 * The cases stay apart because a person does something different with each. A [Session] states
 * what the daemon reported about one session; a [Review] is the person's own marker and the one
 * action that sets or clears it; a [Note] states what this detail has no source for and never
 * claims anything about an agent; a [Terminal] is the one control that leaves the detail, and it
 * carries no destination.
 */
internal sealed interface BriefingDetailItem {
    /**
     * The one session this detail is, as the facts the projection published for it.
     *
     * The words are the roster's own for the same reading ([BriefingRoster.prepare]), so a row and
     * the detail it opened never describe one session differently. Nothing here names a connection,
     * a daemon boot or a pane: every word shown comes from [name] or from facts the projection
     * published, and the row itself is carried by this detail's [Review] and [Terminal] targets
     * alone.
     */
    data class Session(
        /** The caller's own name for the session, or [UNNAMED_AGENT] when it named none. */
        val name: String,
        /** The daemon's own status, verbatim, which [detail] draws in words. */
        val status: String,
        /**
         * Whether that status is the daemon's current word or the last report a connection that
         * ended kept. A kept report colors no dot, so no activity is claimed still to hold; the
         * words in [detail] say which status was kept.
         */
        val current: Boolean,
        /** The daemon's status in words and how long before the caller's now its report was read. */
        val detail: String,
        /** Everything this session states, in one phrase for a screen reader. */
        val label: String,
    ) : BriefingDetailItem

    /**
     * The detail's review marker and the one explicit action that sets or clears it.
     *
     * [reviewed] is the person's own marker for this session in the app's per-session marks
     * ([AgentMark.settled]), never a claim about the agent's work. The control stands for the one
     * row this detail was prepared for ([selection]), so a tap marks that row and never a neighbour
     * or a later listing; it opens no terminal, sends nothing and changes no other row's marker.
     */
    data class Review(
        /** The caller's own name for the session, so a screen reader tells two agents apart. */
        val name: String,
        /** The row this control is for: the detail's own selection, never a nearby or later one. */
        val selection: RosterSelection,
        /** Whether the app's review marker stands for this session now. */
        val reviewed: Boolean,
    ) : BriefingDetailItem

    /** A line about what this detail cannot show, which claims nothing about any agent. */
    data class Note(val text: String) : BriefingDetailItem

    /**
     * The detail's one Terminal target, named after the session it stands for.
     *
     * A roster of agents leaves two controls called Terminal otherwise, so [name] is the caller's
     * own for this session. The target carries no pane, workspace, boot or permission: tapping it
     * asks [BriefingVisit.openTerminal] for the row again against the projection the caller holds,
     * and only that answer enters a terminal.
     */
    data class Terminal(
        /** The caller's own name for the session, so a screen reader tells two agents apart. */
        val name: String,
        /** The row this target is for: the detail's own selection, never a nearby or later one. */
        val selection: RosterSelection,
    ) : BriefingDetailItem
}

/** What a detail says when the reading in hand names no single row for the choice in hand. */
private const val NOT_IN_READING =
    "Your choice does not match the latest reading. Choose the session again from the list."

/** What a detail states in place of a change list, because this phone has no source for one. */
private const val NO_CHANGE_HISTORY =
    "Only the latest observation is shown. No change history is available for this session."

/**
 * The items one Briefing session's detail draws, prepared from [view] for [selection].
 *
 * The roster answers every fact: [BriefingRoster.prepare] resolves the selection against this
 * projection and takes every age at [now] on the caller's clock, so the detail and the row it was
 * opened from state one reading and never two. A choice this reading names no single row for, and
 * a connection whose first reading has not arrived, keep the detail to a note: no substitute row
 * and no nearby session fills it.
 *
 * [generation] is the caller's own count of how many times the connection behind [view] has
 * started, so a choice recorded before a reconnect names no row here instead of resolving to
 * whatever now holds its pane. [nameOf] is the caller's own name for a session; a name it gives
 * blank is drawn as [UNNAMED_AGENT], and nothing here substitutes a pane id or a title for it.
 *
 * Nothing here reads a clock, a transport, a terminal, a store or a file, and no action is derived
 * from a status: the [BriefingDetailItem.Terminal] and [BriefingDetailItem.Review] targets each
 * carry the row they stand for, and [BriefingVisit.openTerminal] and [AgentCatalog.mark] are what
 * a tap asks. Terminal content, history and previews are never read or drawn, and nothing focuses,
 * resizes, attaches to, spawns, connects, sends or marks anything reviewed.
 *
 * [route] is the answer the caller already holds for [selection], from [BriefingVisit.select] or
 * from the projection it read that selection against. The [BriefingDetailItem.Terminal] target is
 * drawn only while that answer still names this row's own pane; a refusal states in this phone's
 * words why no Terminal is offered and the row keeps its facts, because a report is still
 * readable after the connection that would open it has ended.
 *
 * [review] is the app's review marker state the caller resolved for [selection] with
 * [briefingReview]. The [BriefingDetailItem.Review] control is drawn only for a finished row that
 * state still names, and without it the detail draws no review control at all.
 */
internal fun briefingDetailItems(
    view: MobileView,
    generation: Long,
    selection: RosterSelection,
    route: BriefingRoute,
    nameOf: (RosterKey) -> String,
    now: Long,
    review: BriefingReview = BriefingReview.Unplaced,
): List<BriefingDetailItem> {
    // The roster's answer is the detail's answer, so a row and its detail cannot disagree.
    val read =
        BriefingRoster.prepare(view, generation, selection, now) as? BriefingList.Read
            ?: return listOf(BriefingDetailItem.Note(WAITING_FOR_READING))
    // A row is the person's only while this reading still names its key exactly once, so a
    // selection that was retargeted, listed twice or recorded in another generation names none.
    val row = read.rows.firstOrNull { it.chosen } ?: return listOf(BriefingDetailItem.Note(NOT_IN_READING))
    val name = nameOf(row.key).takeIf(String::isNotBlank) ?: UNNAMED_AGENT
    val status = row.status.takeIf(String::isNotBlank)
    // A retained report is stated as the last one kept, so a detail never calls it fresh.
    val observation = observationOf(row, read.link)
    return listOfNotNull(
        BriefingDetailItem.Session(
            name = name,
            status = row.status,
            current = !retained(row, read.link),
            // The dot's color alone would keep the status from a reader of the words, so the
            // daemon's own status is drawn beside the age as the roster's rows do.
            detail = listOfNotNull(status, observation).joinToString(" · "),
            label = listOfNotNull(name, status, observation).joinToString(", "),
        ),
        // The person's own review marker, and only while the board row still names this row.
        reviewItem(review, row, selection, name),
        // The one control that leaves the detail, and only while the route names this row.
        terminalItem(route, row, selection, name),
        BriefingDetailItem.Note(NO_CHANGE_HISTORY),
    )
}

/**
 * The detail's review marker and action when [review] names [row], or null when it offers none.
 *
 * [review] was resolved for the detail's selection, and the board row it carries is compared with
 * the row beside it again, so a marker read for another row is never drawn as this one's. An
 * unfinished row and a session the projection places no row for both offer none, and the row keeps
 * its facts either way.
 */
private fun reviewItem(
    review: BriefingReview,
    row: BriefingRow,
    selection: RosterSelection,
    name: String,
): BriefingDetailItem? =
    when (review) {
        is BriefingReview.Ready ->
            if (review.row.boot == row.key.bootId && review.row.id == row.key.paneId) {
                BriefingDetailItem.Review(name = name, selection = selection, reviewed = review.reviewed)
            } else {
                null
            }

        BriefingReview.NotFinished, BriefingReview.Unplaced -> null
    }

/**
 * The detail's one Terminal target when [route] names [row]'s own pane, or the note that says why
 * this row is offered none.
 *
 * [route] is the answer the caller holds for [selection], asked against the projection these facts
 * were read from. The target is drawn only while that answer names the row beside it, and
 * [selection] is what a tap hands back, so the control never stands for a nearby, later or other
 * row; an answer about another row offers nothing rather than entering whatever it names. A
 * refusal withholds the terminal and nothing else, so the row keeps its facts and no substitute
 * pane, connection or destination is offered in its place.
 */
private fun terminalItem(
    route: BriefingRoute,
    row: BriefingRow,
    selection: RosterSelection,
    name: String,
): BriefingDetailItem? =
    when (route) {
        is BriefingRoute.Ready ->
            if (route.destination.key == row.key) {
                BriefingDetailItem.Terminal(name = name, selection = selection)
            } else {
                null
            }

        is BriefingRoute.Refused -> BriefingDetailItem.Note(terminalWithheld(route.reason))
    }

/**
 * Why this row's Terminal is not offered, in this phone's own words.
 *
 * Each reason says what changed, so the person chooses the session again from the list or opens it
 * themselves; none of them offers another pane. The words follow the roster's own and name no
 * connection, daemon boot or pane.
 */
internal fun terminalWithheld(reason: BriefingRefusal): String =
    when (reason) {
        BriefingRefusal.OFFLINE -> "Terminal needs an active, verified connection."
        BriefingRefusal.OTHER_GENERATION ->
            "This row was read on another connection. Choose the session again from the list."
        BriefingRefusal.OTHER_CONNECTION ->
            "This row was read on another host. Choose the session again from the list."
        BriefingRefusal.OTHER_BOOT ->
            "The host restarted its session service. Choose the session again from the list."
        BriefingRefusal.AMBIGUOUS ->
            "More than one listing matches this session, so no single terminal is chosen."
        BriefingRefusal.ABSENT -> "This session has no pane in the latest reading."
        BriefingRefusal.UNPLACED -> "This pane is not in exactly one tab and workspace."
    }

/**
 * The status the dot above a session's words is colored by, or nothing when the report is kept.
 *
 * A kept report is the daemon's last word and not a current one, so it colors no working or
 * blocked dot: [BriefingDetailItem.Session.detail] still says which status was kept, and the app
 * draws its muted dot for a status it has no activity word for.
 */
internal fun dotStatus(session: BriefingDetailItem.Session): String =
    session.status.takeIf { session.current }.orEmpty()
