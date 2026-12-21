// ABOUTME: Turns a prepared Briefing roster into the words its Android view draws.
// ABOUTME: States unread, empty, unshown and retained reports, each row's status and age, never an id.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.MobileReading

/**
 * One thing a Briefing roster draws: a line about the list itself, or one session a person
 * chooses from it.
 *
 * The two stay apart because they answer different questions. A [Note] is the roster saying what
 * it knows about the list — no reading yet, no session listed, readings it could not show — and
 * claims nothing about any agent. A [Session] is one row, and says only what its reading states.
 */
internal sealed interface BriefingRosterItem {
    /**
     * A line about the roster rather than about a session.
     *
     * A note is never a count of running agents: it repeats the roster's own answer, which keeps
     * "no reading yet", "no session listed" and "readings I could not show" apart.
     */
    data class Note(val text: String) : BriefingRosterItem

    /**
     * One session, in the words the caller and the projection supplied.
     *
     * Nothing here names a connection, a daemon boot or a pane: the session is identified by
     * [key], which is the caller's own typed key and is drawn only as the row's tag, and every
     * word shown comes from [name] or from facts the projection published.
     */
    data class Session(
        /** The session this row is, by the caller's own typed key; carried by the row, never drawn. */
        val key: RosterKey,
        /** The caller's own name for the session, or [UNNAMED_AGENT] when it named none. */
        val name: String,
        /** The daemon's own status, verbatim, which colors the row's dot and is drawn in [detail]. */
        val status: String,
        /** The daemon's status in words and how long before the caller's now, or that time alone. */
        val detail: String,
        /** Whether this is the session the caller selected, and so the row drawn as the person's. */
        val chosen: Boolean,
        /** Whether the app's review marker stands for this session, so the row states it was reviewed. */
        val reviewed: Boolean,
        /** Everything the row states, in one phrase for a screen reader. */
        val label: String,
    ) : BriefingRosterItem
}

/** What an unread roster says: it has no reading, so it knows nothing about any session. */
internal const val WAITING_FOR_READING = "Waiting for the first reading"

/** What a reading lists when it published no session and left nothing unshown. */
private const val NO_SESSIONS_LISTED = "No agent sessions listed yet"

/** The word a screen reader hears for the row the person selected. */
private const val SELECTED = "Selected"

/** What a row says instead of a name the caller gave blank, so the row still names its agent. */
internal const val UNNAMED_AGENT = "Unnamed agent"

/**
 * The items [list] draws: one [BriefingRosterItem.Session] per row in the projection's order, then
 * the notes about the list itself.
 *
 * [nameOf] is the caller's own name for a session: a name it gives blank is drawn as
 * [UNNAMED_AGENT], so nothing here substitutes a pane id, a title or a guess for it. Each row
 * carries its prepared [BriefingRow.key] as its tag, so two sessions a caller named alike stay
 * two rows a screen tells apart, and no part of that key is ever drawn.
 *
 * A roster whose reading lists no session still does not say no agent is running: a reading that
 * names nothing is stated as an empty list, and one whose readings could not be shown is stated as
 * what it could not show. A selection this reading refused marks no row, and no nearby row is
 * offered in its place.
 *
 * [reviewedOf] is the caller's own per-session review marker, read by [RosterKey]: a row it names
 * says `Reviewed` beside its status and age, so returning to the roster shows the one row the
 * person reviewed and every other row's marker as it stood. A marker that is not set adds no word.
 */
internal fun briefingRosterItems(
    list: BriefingList,
    nameOf: (RosterKey) -> String,
    reviewedOf: (RosterKey) -> Boolean = { false },
): List<BriefingRosterItem> {
    val read = list as? BriefingList.Read ?: return listOf(BriefingRosterItem.Note(WAITING_FOR_READING))
    val sessions = read.rows.map { row ->
        val name = nameOf(row.key).takeIf(String::isNotBlank) ?: UNNAMED_AGENT
        val status = row.status.takeIf(String::isNotBlank)
        val observation = observationOf(row, read.link)
        val reviewed = reviewedOf(row.key)
        BriefingRosterItem.Session(
            key = row.key,
            name = name,
            status = row.status,
            // The dot's color alone would keep the status from a reader of the words, so the row
            // draws the daemon's own status beside the age as well, as the phone's rows do.
            detail = listOfNotNull(status, observation, REVIEWED.takeIf { reviewed }).joinToString(" · "),
            chosen = row.chosen,
            reviewed = reviewed,
            label = listOfNotNull(
                name,
                status,
                observation,
                REVIEWED.takeIf { reviewed },
                SELECTED.takeIf { row.chosen },
            ).joinToString(", "),
        )
    }
    val notes = when {
        read.unshown > 0 -> listOf(BriefingRosterItem.Note(unshownOf(read.unshown)))
        sessions.isEmpty() -> listOf(BriefingRosterItem.Note(NO_SESSIONS_LISTED))
        else -> emptyList()
    }
    return sessions + notes
}

/**
 * Whether [row]'s report is the last one retained rather than a fresh report.
 *
 * The roster's own [BriefingLink.RETAINED] says every row it prepared is retained, and a row's
 * [MobileReading.OFFLINE] says the same of one report. Either is enough to stop claiming the
 * report is fresh, so a report read before the connection ended is never drawn as current. The
 * roster's rows and one session's detail read it here once, so a kept report colors no dot there
 * either.
 */
internal fun retained(row: BriefingRow, link: BriefingLink): Boolean =
    row.reading == MobileReading.OFFLINE || link == BriefingLink.RETAINED

/**
 * The sentence one row states about how its report stands and how old it is.
 *
 * The roster's rows and one session's detail both state it, so a retained report is worded once.
 */
internal fun observationOf(row: BriefingRow, link: BriefingLink): String {
    val last = retained(row, link)
    return when (val age = row.age) {
        is BriefingAge.Elapsed -> (if (last) "Last report " else "Seen ") + elapsedOf(age.ms)
        // A clock that cannot support an age states none, rather than a fresh reading.
        is BriefingAge.Unstated -> if (last) "Last report time unavailable" else "Observation time unavailable"
    }
}

/**
 * [ms] before the caller's now, in the largest whole unit it fills.
 *
 * The caller's age is a duration, so this writes its own words rather than formatting a time: a
 * day or more stays a count of days, and a test pins every sentence.
 */
private fun elapsedOf(ms: Long): String =
    when {
        ms < 60_000 -> "just now"
        ms < 3_600_000 -> wholeOf(ms / 60_000, "minute")
        ms < 86_400_000 -> wholeOf(ms / 3_600_000, "hour")
        else -> wholeOf(ms / 86_400_000, "day")
    }

/** [count] whole [unit]s, so one minute is not drawn as "1 minutes". */
private fun wholeOf(count: Long, unit: String): String = if (count == 1L) "1 $unit ago" else "$count ${unit}s ago"

/** What a reading left unshown, counted rather than drawn as one of two reports. */
private fun unshownOf(count: Int): String =
    if (count == 1) "1 reading could not be shown" else "$count readings could not be shown"
