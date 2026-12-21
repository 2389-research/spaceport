// ABOUTME: Holds one Android Briefing screen's state: its roster, opened row, detail and Terminal request.
// ABOUTME: Prepares the roster from the projection in hand, selects by stable key and opens nothing itself.
package ai.spaceport.mobile

import uniffi.spaceport_mobile.InputTarget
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
    private var opened: BriefingOpened? = null,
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
     * Re-opens this screen from the Home row a new Briefing entry tapped, keeping its visit for the
     * return.
     *
     * [opened] is selected once the projection names it, as the first open does, only when the
     * return restores no row: a visit that comes back keeps its own row and detail, and the tapped
     * Home row never replaces it. A [resume] that restores the visit marks the seed applied, so the
     * tapped row does not move the restored selection.
     */
    fun reopen(opened: BriefingOpened?) {
        this.opened = opened
        openedApplied = false
    }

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
     * [BriefingTerminalChoice.Ready] carries the existing walk's own row for it. [draft] is the
     * unsent draft's destination at this moment, recorded for the return only: no text, attachment
     * or permission to send travels with the visit. Nothing is focused, resized, attached to or
     * sent here.
     */
    fun openTerminal(
        host: HostProfile,
        view: MobileView,
        generation: Long,
        position: Int = 0,
        draft: InputTarget? = null,
    ): BriefingTerminalChoice =
        answerTerminal(
            visit.openTerminal(view, generation, position, detail = detail != null, draft = draft),
            host,
            view,
            generation,
        )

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
     * for that exact pane, and a request while a visit is in hand changes nothing. [draft] is the
     * unsent draft's destination at this moment, recorded for the return only. Nothing is focused,
     * attached or sent here.
     */
    fun openTerminalFor(
        key: RosterKey,
        host: HostProfile,
        view: MobileView,
        generation: Long,
        position: Int = 0,
        draft: InputTarget? = null,
    ): BriefingTerminalChoice {
        val drawn = drawnIn ?: return BriefingTerminalChoice.Withheld(BriefingRefusal.ABSENT)
        return answerTerminal(
            visit.openTerminalFor(
                view,
                generation,
                key,
                drawn,
                position,
                detail = detail?.key == key,
                draft = draft,
            ),
            host,
            view,
            generation,
        )
    }

    /** Whether a terminal visit is in hand: this screen asked for a terminal and has not returned. */
    fun awaitingReturn(): Boolean = visit.awaitingReturn()

    /**
     * Ends the terminal visit this screen left for and answers what the return restores, or null
     * when no visit was in hand.
     *
     * [view] and [generation] are the projection and connection generation the caller holds now,
     * and [draft] is the retained session's draft store. The row the person left is rebound to the
     * generation now running through the same selection rule a tap uses, so a key the reading no
     * longer names — another host, another daemon boot, a session listed twice or one it lists not
     * at all — restores nothing rather than a same-named neighbour. A restored row keeps the open
     * detail it was left from and the caller's own place; when nothing restores, the detail closes
     * and the place is unset. [briefingRestoredDraft] answers the unsent draft's destination only
     * for the same row, the same draft and the same generation, so a changed generation inherits no
     * sendable draft.
     *
     * The visit is spent when it is read: a second return with no visit in hand answers null.
     * Nothing is focused, resized, attached to, sent or replayed here.
     */
    fun resume(view: MobileView, generation: Long, draft: SessionDraft?): BriefingResumed? {
        val back = visit.back(view, generation) ?: return null
        val restored =
            when (val choice = visit.select(view, generation, back.selection.key, generation)) {
                is BriefingChoice.Named -> choice.selection
                is BriefingChoice.Refused, BriefingChoice.AlreadyVisiting -> null
            }
        if (restored == null) {
            detail = null
            visit.forget()
            return BriefingResumed(selection = null, detail = null, position = 0, draft = null)
        }
        detail = if (back.detail) restored else null
        openedApplied = true
        return BriefingResumed(
            selection = restored,
            detail = detail,
            position = back.position,
            draft = briefingRestoredDraft(back, draft, view.inputTarget),
        )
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

/**
 * The Briefing visit a person left for its terminal, kept in memory for their return.
 *
 * [host] names the saved session whose visit was left, so an entry for another session never adopts
 * it; [screen] is the screen the person left, holding the visit in hand and the detail it showed.
 * Nothing is persisted: a process death loses the return, and a later leave replaces it.
 */
internal class BriefingReturning(val host: HostProfile, val screen: BriefingRosterScreen) {
    /** Nothing here prints a host, session, boot or pane id. */
    override fun toString(): String = "BriefingReturning(redacted)"
}

/**
 * What one open does with the Briefing screen in hand and the return record left by a terminal trip.
 *
 * [screen] is the Briefing screen the open shows (null for a terminal open), [reused] says whether
 * it is the retained returning screen the caller resumes, and [pending] is the record that outlives
 * this open.
 */
internal data class BriefingOpenResult(
    val screen: BriefingRosterScreen?,
    val reused: Boolean,
    val pending: BriefingReturning?,
)

/**
 * The Briefing screen and return record after an open of [host].
 *
 * [leaving] is the Briefing screen showing before this open, [briefing] is the Home row a Briefing
 * entry tapped (null for every terminal and other open), and [pending] is the record left by an
 * earlier Briefing trip. Only two opens keep a record: a Terminal request from a Briefing screen
 * whose visit is in hand (the visit's own continuation) keeps that screen, and a Briefing entry for
 * the same host adopts the retained screen and consumes the record. Every other open drops a stale
 * record, so an explicit Home leave followed by a plain terminal open never makes Back resurrect
 * the old Briefing visit. A backgrounded RESUME shortcut keeps the record by not opening at all.
 */
internal fun briefingOpenResult(
    leaving: BriefingRosterScreen?,
    briefing: BriefingOpened?,
    pending: BriefingReturning?,
    host: HostProfile,
): BriefingOpenResult {
    if (briefing == null) {
        // A Terminal request from the Briefing screen in hand keeps its visit for the return; any
        // other open drops a stale record so Back in a later terminal never lands in an old visit.
        val kept =
            if (leaving != null && leaving.awaitingReturn()) BriefingReturning(host, leaving)
            else null
        return BriefingOpenResult(screen = null, reused = false, pending = kept)
    }
    val returning = pending?.takeIf { it.host == host }
    if (returning == null) {
        return BriefingOpenResult(screen = BriefingRosterScreen(briefing), reused = false, pending = null)
    }
    returning.screen.reopen(briefing)
    return BriefingOpenResult(screen = returning.screen, reused = true, pending = null)
}

/**
 * What a return to a Briefing screen puts back for the row the person left.
 *
 * Every part is answered for the projection and generation the return was asked in. [selection]
 * and [detail] are null when the recorded row no longer stands in this reading and generation;
 * [position] is then 0 and [draft] null, so nothing of a stale visit is carried to a substitute
 * row. [draft] is the unsent draft's exact destination only while that same draft still names the
 * restored row and the live input target; it is a place the text may stay, never permission to send
 * it by itself. The live send paths keep their own gate: [TerminalSurface.key], [TerminalSurface.text],
 * [TerminalSurface.hardware] and [TerminalSurface.scroll] refuse unless the destination equals the
 * surface's coherent target, and [TerminalDraftDialog] enables Send only through [SessionDraft.canSend]
 * for that same `InputTarget`. Restoring this destination never bypasses those checks, and the draft
 * text stays in its own [SessionDraft].
 */
internal data class BriefingResumed(
    val selection: RosterSelection?,
    val detail: RosterSelection?,
    val position: Int,
    val draft: InputTarget?,
) {
    /** No identifier or draft target is printed by a log line or failure message. */
    override fun toString(): String =
        "BriefingResumed(selection=$selection, detail=$detail, position=$position, " +
            "draft=${if (draft == null) "none" else "redacted"})"
}

/**
 * The unsent draft's exact destination when it may stay beside the row [back] restored, or null.
 *
 * A draft requires the same visit generation ([back]'s route is ready only when the row was chosen
 * in the generation now running), the destination recorded when the person left, the same draft
 * still holding unsent content for it, and the live input target naming that exact connection,
 * boot, pane, popup and input epoch. Another generation, another boot, a replaced target, a draft
 * retargeted during the visit, an empty draft and a popup target each answer null. The draft's text
 * stays in its own [SessionDraft]; this returns a destination only and never authorizes a send.
 * [BriefingResumed.draft] is that destination answer, cross-linked to the live gate every terminal
 * key, text, scroll and Compose send still passes: [TerminalSurface] compares the destination to
 * its coherent `target` by equality, and [TerminalDraftDialog] asks [SessionDraft.canSend] with the
 * same `InputTarget` before enabling Send.
 */
internal fun briefingRestoredDraft(
    back: BriefingReturn,
    draft: SessionDraft?,
    live: InputTarget?,
): InputTarget? {
    val ready = back.route as? BriefingRoute.Ready ?: return null
    val recorded = back.draft ?: return null
    val key = ready.destination.key
    if (recorded.popupId != null) return null
    if (recorded.bootId != key.bootId || recorded.paneId != key.paneId) return null
    if (draft == null || draft.isEmpty) return null
    if (live == null || live != recorded) return null
    if (!draft.canSend(live)) return null
    return recorded
}
