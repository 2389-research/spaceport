// ABOUTME: Pins what a Briefing roster row's tap leaves in hand, what Terminal opens, and what a return gives back.
// ABOUTME: Covers key and generation binding, repeated taps and entries, the terminal gate and the caller's place.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.spaceport_mobile.MobileAgentObservation
import uniffi.spaceport_mobile.MobileCoverage
import uniffi.spaceport_mobile.MobilePane
import uniffi.spaceport_mobile.MobileReading
import uniffi.spaceport_mobile.MobileTab
import uniffi.spaceport_mobile.MobileView
import uniffi.spaceport_mobile.MobileWorkspace

/** The saved connection, daemon boot and place as the projection publishes them. All invented. */
private const val HOST = "fixture-host-1"
private const val OTHER_HOST = "fixture-host-2"
private const val BOOT = "fixture-boot-1"
private const val OTHER_BOOT = "fixture-boot-2"
private const val WORKSPACE = "fixture-workspace-1"
private const val TAB = "fixture-tab-1"
private const val OTHER_TAB = "fixture-tab-2"
private const val PANE = "fixture-pane-1"
private const val OTHER_PANE = "fixture-pane-2"
private const val OBSERVED = 1_750_000_000_000u
private const val LATER = 1_750_000_060_000u
private const val GENERATION = 3L

/** Every id the fixtures use, so a test can prove no answer prints one. */
private val IDS = listOf(HOST, OTHER_HOST, BOOT, OTHER_BOOT, WORKSPACE, TAB, OTHER_TAB, PANE, OTHER_PANE)

/**
 * One reading as the projection publishes it. Every value is invented; nothing here reads a
 * daemon, a terminal, a provider or a saved host.
 */
private fun reading(
    status: String = "working",
    pane: String = PANE,
    seq: ULong = 4u,
    host: String = HOST,
    boot: String = BOOT,
    reading: MobileReading = MobileReading.REPORTED,
    coverage: MobileCoverage = MobileCoverage.NONE,
    observedAt: ULong = OBSERVED,
    lastSeen: ULong = observedAt,
) = MobileAgentObservation(
    host = host,
    bootId = boot,
    paneId = pane,
    stateChangeSeq = seq,
    revision = 9u,
    status = status,
    reading = reading,
    coverage = coverage,
    observedAtMs = observedAt,
    lastSeenMs = lastSeen,
)

/** One pane the projection draws, with its own display text kept separate from its ids. */
private fun pane(
    id: String = PANE,
    tab: String = TAB,
    label: String = "Pane",
    agent: String? = "Claude",
    title: String? = null,
) = MobilePane(
    stateChangeSeq = 4u,
    agentName = agent,
    id = id,
    tabId = tab,
    label = label,
    status = "working",
    idleFirstObservedMs = null,
    idleOnsetObserved = false,
    terminalTitle = title,
    agentIdentity = agent,
)

private fun tab(id: String = TAB, workspace: String = WORKSPACE) =
    MobileTab(id = id, workspaceId = workspace, label = "main", status = "working")

private fun workspace(id: String = WORKSPACE) =
    MobileWorkspace(id = id, label = "Fixture Workspace", status = "working")

/** One projection of [panes] placed in [tabs] and [workspaces], with [observations] to select from. */
private fun view(
    panes: List<MobilePane> = listOf(pane()),
    tabs: List<MobileTab> = listOf(tab()),
    workspaces: List<MobileWorkspace> = listOf(workspace()),
    observations: List<MobileAgentObservation> = listOf(reading()),
    boot: String = BOOT,
    observedAt: ULong? = OBSERVED,
    disconnected: Boolean = false,
) = MobileView(
    version = 1u,
    bootId = boot,
    workspaces = workspaces,
    tabs = tabs,
    panes = panes,
    paneMap = null,
    focusedWorkspace = null,
    focusedTab = null,
    focusedPane = null,
    terminal = null,
    inputTarget = null,
    error = null,
    disconnected = disconnected,
    hostChallenge = null,
    goToPending = false,
    goToArrival = null,
    rosterObservedAtMs = observedAt,
    observations = observations,
)

/**
 * Two rows the fixtures place beside each other, each with its own pane and tab.
 *
 * [secondStatus] is the status the second row reports, so a caller can change the facts of the row
 * it selected without moving it, and [rearranged] lists the same two rows in the other order.
 */
private fun twoRows(
    secondStatus: String = "working",
    rearranged: Boolean = false,
    observedAt: ULong = OBSERVED,
) = view(
    panes = listOf(pane(), pane(id = OTHER_PANE, tab = OTHER_TAB)),
    tabs = listOf(tab(), tab(id = OTHER_TAB)),
    observations =
        listOf(
            reading(observedAt = observedAt, lastSeen = observedAt),
            reading(pane = OTHER_PANE, status = secondStatus, observedAt = observedAt, lastSeen = observedAt),
        ).let { if (rearranged) it.reversed() else it },
)

/** The key [observation] is selected by; a fixture reading always names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

/** The tap on [observation]'s row, on a roster drawn in [drawnIn]. */
private fun BriefingVisit.tap(
    observation: MobileAgentObservation,
    projection: MobileView,
    generation: Long = GENERATION,
    drawnIn: Long = generation,
): BriefingChoice = select(projection, generation, keyOf(observation), drawnIn)

/** The explicit Terminal request for the row in hand, asked at [position]. */
private fun BriefingVisit.enter(
    projection: MobileView,
    generation: Long = GENERATION,
    position: Int = 0,
): BriefingTerminal = openTerminal(projection, generation, position)

/** The answer of a tap the fixture means to be readable. */
private fun named(choice: BriefingChoice): BriefingChoice.Named =
    requireNotNull(choice as? BriefingChoice.Named) { "the tap named no row: $choice" }

/** The route of a row the fixture means to be routable. */
private fun ready(route: BriefingRoute?): BriefingRoute.Ready =
    requireNotNull(route as? BriefingRoute.Ready) { "the row routed to no pane: $route" }

/** The answer of a Terminal request the fixture means to open. */
private fun opened(terminal: BriefingTerminal): BriefingTerminal.Ready =
    requireNotNull(terminal as? BriefingTerminal.Ready) { "the request opened no terminal: $terminal" }
        .also { it.beginVisit() }

/** The answer of a return the fixture means to have a visit for. */
private fun left(back: BriefingReturn?): BriefingReturn =
    requireNotNull(back) { "no visit was in hand" }

/** The retained projection an ended connection leaves: the last report and nothing fresh. */
private fun retained() =
    view(
        disconnected = true,
        observations = listOf(reading(reading = MobileReading.OFFLINE, coverage = MobileCoverage.RETAINED)),
    )

/** The reading half of a prepared roster; a fixture that means to read always has one. */
private fun readOf(list: BriefingList): BriefingList.Read = list as BriefingList.Read

class BriefingVisitTest {
    @Test
    fun aTappedRowIsReadAndOpensNoTerminal() {
        val visit = BriefingVisit()
        val choice = named(visit.tap(reading(), view()))
        // The row is bound by the key its own record carries and the drawing it was tapped on.
        assertEquals(RosterSelection(keyOf(reading()), GENERATION), choice.selection)
        assertEquals(PANE, ready(choice.route).destination.pane)
        assertEquals(choice.selection, visit.selection(GENERATION))
        // A ready route is what Terminal asks about again, not a visit: the tap entered nothing.
        assertNull(visit.back(view(), GENERATION))
    }

    @Test
    fun aTapIsNamedByTheRowKeyAndNeverByItsDisplayText() {
        // Two panes carry the same label, terminal title and agent name, so no text can decide
        // which one a tap names: only the key the row carried says where it goes.
        val lookalike = pane(id = OTHER_PANE, tab = OTHER_TAB, label = "Review", agent = "Claude", title = "review.md")
        val tapped = pane(label = "Review", agent = "Claude", title = "review.md")
        val placed =
            view(
                panes = listOf(lookalike, tapped),
                tabs = listOf(tab(), tab(id = OTHER_TAB)),
                observations = listOf(reading(), reading(pane = OTHER_PANE)),
            )
        val visit = BriefingVisit()
        val choice = named(visit.tap(reading(pane = OTHER_PANE), placed))
        assertEquals(OTHER_PANE, ready(choice.route).destination.pane)
        assertEquals(RosterKey(HOST, BOOT, OTHER_PANE), choice.selection.key)
        assertEquals(GENERATION, choice.selection.generation)
        assertEquals(OTHER_PANE, opened(visit.enter(placed)).route.destination.pane)
    }

    @Test
    fun anExplicitTerminalOpensTheVisitTheRowRoutesTo() {
        val visit = BriefingVisit()
        val choice = named(visit.tap(reading(), view()))
        val terminal = opened(visit.enter(view(), position = 4))
        assertEquals(PANE, terminal.route.destination.pane)
        assertEquals(choice.selection, terminal.route.anchor.selection)
        // The return leaves the same row in hand, and the place the caller handed in.
        val back = left(visit.back(view(), GENERATION))
        assertEquals(PANE, ready(back.route).destination.pane)
        assertEquals(4, back.position)
        assertEquals(choice.selection, visit.selection(GENERATION))
    }

    @Test
    fun aTerminalAskedForBeforeAnyRowIsChosenOpensNothing() {
        val visit = BriefingVisit()
        assertSame(BriefingTerminal.NothingChosen, visit.enter(view()))
        assertNull(visit.back(view(), GENERATION))
    }

    @Test
    fun aSecondTerminalEntryKeepsTheVisitInHand() {
        val visit = BriefingVisit()
        named(visit.tap(reading(), twoRows()))
        assertEquals(PANE, opened(visit.enter(twoRows(), position = 5)).route.destination.pane)
        // A second tap on Terminal, even at another place, neither opens another visit nor moves
        // the way back the first request kept.
        assertSame(BriefingTerminal.AlreadyVisiting, visit.enter(twoRows(), position = 0))
        val back = left(visit.back(twoRows(), GENERATION))
        assertEquals(PANE, ready(back.route).destination.pane)
        assertEquals(5, back.position)
    }

    @Test
    fun aTapThatArrivesWhileTheTerminalIsOpenChangesNothing() {
        val visit = BriefingVisit()
        named(visit.tap(reading(), twoRows()))
        opened(visit.enter(twoRows(), position = 2))
        // No roster is drawn while a visit is in hand, so a tap now was delivered twice or was
        // queued before the visit began: the open visit keeps its own row, anchor and place.
        assertSame(BriefingChoice.AlreadyVisiting, visit.tap(reading(), twoRows()))
        assertSame(BriefingChoice.AlreadyVisiting, visit.tap(reading(pane = OTHER_PANE), twoRows()))
        assertEquals(keyOf(reading()), requireNotNull(visit.selection(GENERATION)).key)
        val back = left(visit.back(twoRows(), GENERATION))
        assertEquals(PANE, ready(back.route).destination.pane)
        assertEquals(2, back.position)
    }

    @Test
    fun aTapDrawnBeforeAReconnectNamesNoRow() {
        // The roster the person tapped was drawn in the generation that ran before the reconnect, so
        // the key it carried names no session the projection in hand can vouch for. The tap is asked
        // about the generation that drew it, refused there, and binds nothing.
        val visit = BriefingVisit()
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.OTHER_GENERATION),
            visit.tap(reading(), view(), generation = GENERATION + 1, drawnIn = GENERATION),
        )
        assertNull(visit.selection(GENERATION))
        assertNull(visit.selection(GENERATION + 1))
        // Nothing was chosen, so Terminal has no row to open.
        assertSame(BriefingTerminal.NothingChosen, visit.enter(view(), generation = GENERATION + 1))
        // The same key tapped on the drawing now running is the person's row, and a tap from the old
        // drawing leaves that row as it stands rather than binding the generation it came from.
        val current = named(visit.tap(reading(), view(), generation = GENERATION + 1))
        assertEquals(RosterSelection(keyOf(reading()), GENERATION + 1), current.selection)
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.OTHER_GENERATION),
            visit.tap(reading(), view(), generation = GENERATION + 1, drawnIn = GENERATION),
        )
        assertEquals(current.selection, visit.selection(GENERATION + 1))
        assertEquals(PANE, opened(visit.enter(view(), generation = GENERATION + 1)).route.destination.pane)
    }

    @Test
    fun aTerminalForADrawingTheConnectionHasLeftOpensNothing() {
        val visit = BriefingVisit()
        named(visit.tap(reading(), view()))
        // The connection started again since the row was drawn. The pane id names no session the
        // caller can vouch for, so no visit opens and the row is not carried into the new generation.
        assertEquals(BriefingTerminal.Refused(BriefingRefusal.OTHER_GENERATION), visit.enter(view(), GENERATION + 1))
        assertNull(visit.back(view(), GENERATION + 1))
        assertNull(visit.selection(GENERATION + 1))
        // Tapped and entered on the drawing now current, the same row opens.
        named(visit.tap(reading(), view(), generation = GENERATION + 1))
        assertEquals(
            PANE,
            opened(visit.enter(view(), generation = GENERATION + 1, position = 1)).route.destination.pane,
        )
        assertEquals(1, left(visit.back(view(), GENERATION + 1)).position)
    }

    @Test
    fun anEndedConnectionLeavesTheRowReadableAndTheTerminalShut() {
        val visit = BriefingVisit()
        val choice = named(visit.tap(reading(), retained()))
        // The row is named, so it is read: only the route to its pane is refused.
        assertEquals(BriefingRoute.Refused(BriefingRefusal.OFFLINE), choice.route)
        val selection = requireNotNull(visit.selection(GENERATION))
        assertEquals(choice.selection, selection)
        // The terminal the row would open ended with the connection, so no visit begins.
        assertEquals(BriefingTerminal.Refused(BriefingRefusal.OFFLINE), visit.enter(retained()))
        assertNull(visit.back(retained(), GENERATION))
        val roster = readOf(BriefingRoster.prepare(retained(), GENERATION, selection, (OBSERVED + 90_000uL).toLong()))
        assertEquals(BriefingLink.RETAINED, roster.link)
        assertEquals(BriefingChosen.ROW, roster.chosen)
        val row = roster.rows.single()
        assertTrue(row.chosen)
        assertEquals(MobileReading.OFFLINE, row.reading)
        assertEquals(BriefingAge.Elapsed(90_000), row.age)
    }

    @Test
    fun aRowWithNoPlaceToReachItIsReadButHasNoTerminal() {
        // The pane is listed and its tab is not, so the person reads the row and the shortcut says
        // it is unavailable; Terminal opens nothing either.
        val unplaced = view(tabs = emptyList())
        val visit = BriefingVisit()
        val choice = named(visit.tap(reading(), unplaced))
        assertEquals(BriefingRoute.Refused(BriefingRefusal.UNPLACED), choice.route)
        assertEquals(keyOf(reading()), requireNotNull(visit.selection(GENERATION)).key)
        assertEquals(BriefingTerminal.Refused(BriefingRefusal.UNPLACED), visit.enter(unplaced))
        assertNull(visit.back(unplaced, GENERATION))
    }

    @Test
    fun aTerminalWhoseRosterTimestampIsGoneIsRefusedWhileTheReadingsRemain() {
        val visit = BriefingVisit()
        named(visit.tap(reading(), view()))
        // The projection still lists the session and its pane, but it no longer states when its
        // roster was read, so nothing places the row now and the terminal stays shut.
        val untimed = view(observedAt = null)
        assertEquals(BriefingTerminal.Refused(BriefingRefusal.ABSENT), visit.enter(untimed))
        val fresh = BriefingVisit()
        assertEquals(BriefingChoice.Refused(BriefingRefusal.ABSENT), fresh.tap(reading(), untimed))
        assertNull(fresh.selection(GENERATION))
        assertNull(visit.back(untimed, GENERATION))
        // The row is still the person's to read, and a projection that states its time opens again.
        assertEquals(keyOf(reading()), requireNotNull(visit.selection(GENERATION)).key)
        assertEquals(PANE, opened(visit.enter(view())).route.destination.pane)
    }

    @Test
    fun aRowTheCurrentReadingNoLongerNamesOpensNoTerminal() {
        val visit = BriefingVisit()
        named(visit.tap(reading(), view()))
        // The session left the projection while the person read its detail, so Terminal refuses
        // rather than opening whatever now stands in its place.
        val moved = view(panes = listOf(pane(id = OTHER_PANE)), observations = listOf(reading(pane = OTHER_PANE)))
        assertEquals(BriefingTerminal.Refused(BriefingRefusal.ABSENT), visit.enter(moved))
        assertNull(visit.back(moved, GENERATION))
        assertEquals(keyOf(reading()), requireNotNull(visit.selection(GENERATION)).key)
    }

    @Test
    fun aReturnAfterTheConnectionEndsKeepsTheRowAndRefusesTheTerminal() {
        val visit = BriefingVisit()
        named(visit.tap(reading(), view()))
        opened(visit.enter(view(), position = 3))
        // The connection ended while the person was in the row's terminal. The terminal stays shut,
        // the place comes back unchanged, and the row they left is the row marked on return.
        val back = left(visit.back(retained(), GENERATION))
        assertEquals(BriefingRoute.Refused(BriefingRefusal.OFFLINE), back.route)
        assertEquals(3, back.position)
        val roster = readOf(
            BriefingRoster.prepare(retained(), GENERATION, visit.selection(GENERATION), OBSERVED.toLong()),
        )
        assertEquals(keyOf(reading()), roster.rows.single { row -> row.chosen }.key)
    }

    @Test
    fun theReturnKeepsTheCallersPlaceWhereverTheNextReadingPutsIt() {
        val visit = BriefingVisit()
        named(visit.tap(reading(pane = OTHER_PANE), twoRows()))
        opened(visit.enter(twoRows(), position = 1))
        // The next poll lists the sessions in the other order and reports the chosen one again
        // with another status. The place the caller was reading comes back unchanged, and the row
        // the person left is marked where the next reading now stands.
        val fresher = twoRows(secondStatus = "done", rearranged = true, observedAt = LATER)
        val back = left(visit.back(fresher, GENERATION))
        assertEquals(OTHER_PANE, ready(back.route).destination.pane)
        assertEquals(1, back.position)
        val roster = readOf(BriefingRoster.prepare(fresher, GENERATION, visit.selection(GENERATION), LATER.toLong()))
        val index = roster.rows.indexOfFirst { row -> row.chosen }
        assertEquals(0, index)
        assertEquals(keyOf(reading(pane = OTHER_PANE)), roster.rows[index].key)
        assertEquals("done", roster.rows[index].status)
        assertEquals(BriefingAge.Elapsed(0), roster.rows[index].age)
        assertEquals(BriefingChosen.ROW, roster.chosen)
    }

    @Test
    fun aReturnedRowTheNextReadingDoesNotNameMarksNoRow() {
        val visit = BriefingVisit()
        named(visit.tap(reading(), view()))
        opened(visit.enter(view(), position = 7))
        // The session left the projection while the person was away, so the return routes nowhere
        // while the place it was reading comes back as it was.
        val moved = view(panes = listOf(pane(id = OTHER_PANE)), observations = listOf(reading(pane = OTHER_PANE)))
        val back = left(visit.back(moved, GENERATION))
        assertEquals(BriefingRoute.Refused(BriefingRefusal.ABSENT), back.route)
        assertEquals(7, back.position)
        // The row is kept, so the caller states that this reading refused it rather than marking
        // the session that now stands in its place.
        val roster = readOf(BriefingRoster.prepare(moved, GENERATION, visit.selection(GENERATION), OBSERVED.toLong()))
        assertEquals(BriefingChosen.REFUSED, roster.chosen)
        assertTrue(roster.rows.none { row -> row.chosen })
    }

    @Test
    fun aReconnectDuringAVisitRefusesTheReturn() {
        val visit = BriefingVisit()
        named(visit.tap(reading(), view()))
        val openedRoute = opened(visit.enter(view(), position = 2)).route
        // The same pane id is published again by the restarted connection, and the row the person
        // left names the generation it was chosen in.
        val back = left(visit.back(view(), GENERATION + 1))
        assertEquals(BriefingRoute.Refused(BriefingRefusal.OTHER_GENERATION), back.route)
        assertEquals(2, back.position)
        assertNull(visit.selection(GENERATION + 1))
        // The row chosen before the reconnect is not offered to the generation now running.
        assertEquals(openedRoute.anchor.selection, visit.selection(GENERATION))
    }

    @Test
    fun aTapTheProjectionNamesNoRowForLeavesTheSelectionInHand() {
        val visit = BriefingVisit()
        named(visit.tap(reading(), view()))
        val kept = visit.selection(GENERATION)
        // A row whose session is not in the projection, one from another saved connection and one
        // from another daemon boot each leave the person's row as it was.
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.ABSENT),
            visit.select(view(), GENERATION, RosterKey(HOST, BOOT, OTHER_PANE), GENERATION),
        )
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.OTHER_CONNECTION),
            visit.select(view(), GENERATION, RosterKey(OTHER_HOST, BOOT, PANE), GENERATION),
        )
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.OTHER_BOOT),
            visit.select(
                view(boot = OTHER_BOOT, observations = listOf(reading(boot = OTHER_BOOT))),
                GENERATION,
                RosterKey(HOST, BOOT, PANE),
                GENERATION,
            ),
        )
        val repeated = view(observations = listOf(reading(), reading(status = "blocked")))
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.AMBIGUOUS),
            visit.select(repeated, GENERATION, keyOf(reading()), GENERATION),
        )
        assertEquals(kept, visit.selection(GENERATION))
        assertNull(visit.back(view(), GENERATION))
        // A refused tap leaves nothing in the way of the next one, and the kept row opens.
        assertEquals(PANE, ready(named(visit.tap(reading(), view())).route).destination.pane)
        assertEquals(PANE, opened(visit.enter(view())).route.destination.pane)
    }

    @Test
    fun nothingAVisitAnswersPrintsWhatItNames() {
        val visit = BriefingVisit()
        val choice = named(visit.tap(reading(), view()))
        val terminal = opened(visit.enter(view(), position = 4))
        val back = left(visit.back(view(), GENERATION))
        val texts = listOf(
            choice.toString(),
            choice.selection.toString(),
            choice.route.toString(),
            BriefingChoice.Refused(BriefingRefusal.OFFLINE).toString(),
            BriefingChoice.AlreadyVisiting.toString(),
            terminal.toString(),
            BriefingTerminal.NothingChosen.toString(),
            BriefingTerminal.AlreadyVisiting.toString(),
            visit.selection(GENERATION).toString(),
            back.toString(),
            back.route.toString(),
        )
        for (text in texts) {
            for (id in IDS) {
                assertTrue("$id in $text", id !in text)
            }
        }
    }
}
