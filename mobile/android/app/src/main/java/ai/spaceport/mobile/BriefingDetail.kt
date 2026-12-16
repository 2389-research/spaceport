// ABOUTME: Prepares one Briefing session's factual detail and the words its Android view draws.
// ABOUTME: States the selected report, its age and what the detail cannot show; Terminal stays a request.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.MobileView

/**
 * One thing a Briefing session's detail draws: the session it is, a line about what it cannot
 * show, or the separate Terminal target.
 *
 * The cases stay apart because a person does something different with each. A [Session] states
 * what the daemon reported about one session; a [Note] states what this detail has no source for
 * and never claims anything about an agent; a [Terminal] is the one control that leaves the detail,
 * and it carries no destination.
 */
internal sealed interface BriefingDetailItem {
    /**
     * The one session this detail is, as the facts the projection published for it.
     *
     * The words are the roster's own for the same reading ([BriefingRoster.prepare]), so a row and
     * the detail it opened never describe one session differently. Nothing here names a connection,
     * a daemon boot or a pane: every word shown comes from [name] or from facts the projection
     * published, and the row itself is carried by this detail's [Terminal] target alone.
     */
    data class Session(
        /** The caller's own name for the session, or [UNNAMED_AGENT] when it named none. */
        val name: String,
        /** The daemon's own status, verbatim, which colors the dot drawn above [detail]. */
        val status: String,
        /** The daemon's status in words and how long before the caller's now its report was read. */
        val detail: String,
        /** Everything this session states, in one phrase for a screen reader. */
        val label: String,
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
 * from a status: the [BriefingDetailItem.Terminal] target only carries the row it stands for, and
 * [BriefingVisit.openTerminal] is what a tap asks. Terminal content, history and previews are
 * never read or drawn, and nothing focuses, resizes, attaches to, spawns, connects or sends.
 */
internal fun briefingDetailItems(
    view: MobileView,
    generation: Long,
    selection: RosterSelection,
    nameOf: (RosterKey) -> String,
    now: Long,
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
    return listOf(
        BriefingDetailItem.Session(
            name = name,
            status = row.status,
            // The dot's color alone would keep the status from a reader of the words, so the
            // daemon's own status is drawn beside the age as the roster's rows do.
            detail = listOfNotNull(status, observation).joinToString(" · "),
            label = listOfNotNull(name, status, observation).joinToString(", "),
        ),
        // The one control that leaves the detail, kept apart from the facts a tap cannot change.
        BriefingDetailItem.Terminal(name = name, selection = selection),
        BriefingDetailItem.Note(NO_CHANGE_HISTORY),
    )
}
