// ABOUTME: Holds one Android Briefing screen's state: its roster, opened row, detail and Terminal request.
// ABOUTME: Prepares the roster from the projection in hand, selects by stable key and opens nothing itself.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.MobileView

/**
 * The Home agent row a Briefing visit opened from, as the place its projection published: the
 * daemon boot and the pane, never a display name, title or row number.
 *
 * Home keeps only its own cached rows, whose host is a saved profile and whose key is not a
 * projection reading's key. The visit resolves these two parts against the projection's own
 * readings once the session is in hand, so the row it marks is chosen by the [RosterKey] the
 * projection published, and a daemon boot the projection no longer reports marks nothing instead
 * of a reused pane id.
 */
internal data class BriefingOpened(val boot: String, val pane: String)

/**
 * What the separate Terminal control leaves in hand for the row the roster selected.
 *
 * The cases stay apart because each is a different next step: one exact pane the existing walk
 * may open, a row that gives no terminal and why, a request that arrived before the person chose
 * a row, and a second request while a visit was already in hand.
 */
internal sealed interface BriefingTerminalChoice {
    /**
     * The route verified the selected row's pane in this projection and [row] is the existing
     * walk's own record of that exact pane, so the caller hands it to the same `open` an agent
     * visit already takes. Nothing is focused or sent here.
     */
    data class Ready(val row: AgentRow, val route: BriefingRoute.Ready) : BriefingTerminalChoice

    /** The selected row gives no terminal now, for [reason]; the row stays the person's to read. */
    data class Withheld(val reason: BriefingRefusal) : BriefingTerminalChoice

    /** No row was selected, so there is no row whose terminal could open. */
    data object NothingChosen : BriefingTerminalChoice

    /** A visit was already in hand, so this request changed nothing. */
    data object AlreadyVisiting : BriefingTerminalChoice
}

/**
 * The state of one Briefing roster screen on this phone.
 *
 * One instance belongs to one visit opened from Home's agent row, and the activity keeps it
 * across recreation. It draws nothing and reads no clock, transport, terminal, store or Android
 * type: every projection, time and generation is handed in, each row is selected by the
 * [RosterKey] the projection published, and the separate Terminal request answers through
 * [BriefingVisit], leaving the existing terminal navigation to the caller.
 *
 * A visit opened from a Home row marks that row once by its stable key, and only in the
 * projection that opened it: a changed daemon boot, a session the projection now lists twice or
 * one it no longer lists marks no row and offers no substitute, so the person chooses again from
 * the list.
 *
 * Choosing a row on the roster binds it and opens that row's detail; returning to the roster keeps
 * the same selection and every review marker as it stood.
 */
internal class BriefingRosterScreen(
    /** The Home row this visit opened from, or null when no Home row opened it. */
    private val opened: BriefingOpened? = null,
) {
    private val visit = BriefingVisit()

    /** The row whose detail this screen shows instead of the roster, or null while on the roster. */
    private var detail: RosterSelection? = null

    /** The connection generation this screen last prepared its roster in, or null before the first. */
    private var drawnIn: Long? = null

    /** Whether the opened Home row has been resolved against a projection, once and once only. */
    private var openedApplied = false

    /**
     * Prepares the roster [view] publishes in [generation], asked at [now] on the caller's clock.
     *
     * A visit this Home row opened marks that row's session by the key the projection names for
     * it, once, and only while the projection reports the boot the row came from. A projection
     * that has read no snapshot names no time and is prepared as [BriefingList.Unread], and the
     * row stays unresolved for the first reading that arrives. Every age is taken at [now], so a
     * row never states a time the caller did not ask about. The generation this preparation read
     * is kept with it, so a later tap is bound to the drawing that carried its row rather than to
     * whatever arrived since.
     */
    fun prepare(view: MobileView, generation: Long, now: Long): BriefingList {
        drawnIn = generation
        if (!openedApplied && view.observedAt != null) {
            openedApplied = true
            val key = opened?.let { briefingRowKey(view, it) }
            if (key != null) visit.select(view, generation, key, generation)
        }
        return BriefingRoster.prepare(view, generation, visit.selection(generation), now)
    }

    /** The row this screen marks in [generation], or null while no row is selected. */
    fun selection(generation: Long): RosterSelection? = visit.selection(generation)

    /**
     * The row this screen's open detail is for, or null while the roster is shown.
     *
     * The selection is the one the detail was opened with, even after a reconnect, so the detail
     * states that the choice no longer matches the reading instead of closing itself or marking
     * another row in the person's place. Returning leaves the selection in hand.
     */
    fun detailSelection(): RosterSelection? = detail

    /**
     * What a tap on the row [key] leaves in hand for [view] in [generation].
     *
     * [key] is the tag of a row the screen prepared: it is compared as the saved connection,
     * daemon boot and pane it is, never as a name, status or place, so two rows named alike stay
     * two sessions. A screen that has prepared no roster has shown no row, so a tap before the
     * first preparation names no session. A row the projection names exactly once is bound and its
     * detail opens; a refused tap and a tap while a visit is in hand leave the screen as it was.
     */
    fun tap(view: MobileView, generation: Long, key: RosterKey): BriefingChoice {
        val drawn = drawnIn ?: return BriefingChoice.Refused(BriefingRefusal.ABSENT)
        val choice = visit.select(view, generation, key, drawn)
        if (choice is BriefingChoice.Named) detail = choice.selection
        return choice
    }

    /**
     * Returns from the open detail to the roster, answering the row it showed, or null when the
     * roster was already showing.
     *
     * Returning reads and writes nothing: the selection the detail was opened for stays the
     * roster's chosen row by its stable key, and every review marker stays what it was, so the row
     * a person reviewed is the only marker the detail moved. A second return changes nothing.
     */
    fun backToRoster(): RosterSelection? {
        val closed = detail ?: return null
        detail = null
        return closed
    }

    /**
     * The explicit Terminal request for the row this screen selected, asked at [position].
     *
     * The answer is [BriefingVisit.openTerminal]'s own: a row from another connection
     * generation, an ended connection, another boot, a duplicated session or a pane no tab and
     * workspace places is withheld with its reason, and a request while a visit is in hand
     * changes nothing. A ready route names the exact pane the projection places, and the returned
     * [BriefingTerminalChoice.Ready] carries the existing walk's own row for it. Nothing is
     * focused, resized, attached to or sent here.
     */
    fun openTerminal(
        host: HostProfile,
        view: MobileView,
        generation: Long,
        position: Int = 0,
    ): BriefingTerminalChoice =
        answerTerminal(visit.openTerminal(view, generation, position), host, view, generation)

    /**
     * The explicit Terminal request for the roster row [key], pressed while this screen's roster
     * was drawn, asked at [position].
     *
     * A row shortcut carries the row's own [RosterKey], so two rows named alike stay two sessions
     * and the shortcut names the row the keyboard focused rather than a place or a name. The row
     * is validated by [BriefingVisit.openTerminalFor] against [view] in [generation] and bound
     * only when its route is ready and the caller is about to enter that terminal: a refused route
     * binds nothing, so the selection as it stood and the roster already drawn still match it and
     * no redraw is needed to keep them in step. A ready answer carries the existing walk's own row
     * for that exact pane, and a request while a visit is in hand changes nothing. Nothing is
     * focused, attached or sent here.
     */
    fun openTerminalFor(
        key: RosterKey,
        host: HostProfile,
        view: MobileView,
        generation: Long,
        position: Int = 0,
    ): BriefingTerminalChoice {
        val drawn = drawnIn ?: return BriefingTerminalChoice.Withheld(BriefingRefusal.ABSENT)
        return answerTerminal(visit.openTerminalFor(view, generation, key, drawn, position), host, view, generation)
    }

    /**
     * Turns one [BriefingVisit] Terminal answer into the existing walk's own row and route, or the
     * reason to explain, so the selected-row and focused-row requests answer one way.
     */
    private fun answerTerminal(
        terminal: BriefingTerminal,
        host: HostProfile,
        view: MobileView,
        generation: Long,
    ): BriefingTerminalChoice =
        when (terminal) {
            is BriefingTerminal.Opened -> {
                val row = briefingTerminalRow(host, view, terminal.route.destination)
                if (row == null) {
                    // A ready route places its pane, so a walk is built for every route it gives.
                    // Should the projection change between the route and this lookup, the visit
                    // ends here rather than staying in hand for the next request.
                    visit.back(view, generation)
                    BriefingTerminalChoice.Withheld(BriefingRefusal.ABSENT)
                } else {
                    BriefingTerminalChoice.Ready(row, terminal.route)
                }
            }

            is BriefingTerminal.Refused -> BriefingTerminalChoice.Withheld(terminal.reason)
            BriefingTerminal.NothingChosen -> BriefingTerminalChoice.NothingChosen
            BriefingTerminal.AlreadyVisiting -> BriefingTerminalChoice.AlreadyVisiting
        }
}

/**
 * The stable key of the projection's own reading for [opened], or null when [view] publishes no
 * reading of that daemon boot and pane.
 *
 * The key is built by [rosterKey] from the projection's reading, so the boot and pane the row
 * came from select that exact reading or nothing: a daemon boot the projection reports differently
 * names no session here, and no id is guessed from a name or a place in the list.
 */
internal fun briefingRowKey(view: MobileView, opened: BriefingOpened): RosterKey? =
    view.observations
        .firstOrNull { it.bootId == opened.boot && it.paneId == opened.pane }
        ?.let(::rosterKey)

/**
 * The caller's own name for one roster row: the agent name the projection publishes for the pane
 * [key] names in this boot, or blank when it publishes none, so the roster draws [UNNAMED_AGENT].
 *
 * Nothing here reads a terminal title, a pane label or a saved catalog: a status, title or
 * focused pane never names the session, and two panes the daemon names alike still draw under
 * their own keys.
 */
internal fun briefingAgentName(view: MobileView, key: RosterKey): String =
    view.panes
        .firstOrNull { pane -> pane.id == key.paneId && key.bootId == view.bootId }
        ?.agentName
        .orEmpty()

/**
 * The existing walk's own row for the exact pane [destination] names in [view], or null when the
 * projection places no such pane.
 *
 * [AgentBoard.rows] builds the row an existing agent visit already takes from the projection's
 * panes, tabs and workspaces, so Terminal opens its pane through the same `open(host, row)` walk
 * with the boot, workspace, tab and pane checked again before any focus request. Display text is
 * carried for the walk's own status line and decides nothing here.
 */
internal fun briefingTerminalRow(
    host: HostProfile,
    view: MobileView,
    destination: BriefingDestination,
): AgentRow? =
    AgentBoard.rows(host, view).firstOrNull { row ->
        row.boot == destination.key.bootId &&
            row.id == destination.pane &&
            row.workspace == destination.workspace &&
            row.tab == destination.tab
    }
