// ABOUTME: Pins the Android Briefing roster screen's state: its stable-key selection and Terminal target.
// ABOUTME: Covers opened rows, duplicate names, no agents, unread, offline, stale and every withheld terminal.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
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

/** The saved connection as the projection publishes it. Invented, like every value in this file. */
private const val HOST = "fixture-host-1"
private const val BOOT = "fixture-boot-1"
private const val OTHER_BOOT = "fixture-boot-2"
private const val WORKSPACE = "fixture-workspace-1"
private const val TAB = "fixture-tab-1"
private const val OTHER_TAB = "fixture-tab-2"
private const val PANE = "fixture-pane-1"
private const val OTHER_PANE = "fixture-pane-2"
private const val OBSERVED = 1_750_000_000_000u
private const val GENERATION = 3L

/** The one saved host every fixture visit answers for: invented and never contacted. */
private val PROFILE = HostProfile("fixture.invalid", 22, "pilot", "flight")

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
    agent: String? = "Mira",
    status: String = "working",
) = MobilePane(
    stateChangeSeq = 4u,
    agentName = agent,
    id = id,
    tabId = tab,
    label = "Pane",
    status = status,
    idleFirstObservedMs = null,
    idleOnsetObserved = false,
    terminalTitle = null,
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
 * Two sessions the daemon listed and the caller named alike, placed in their own tabs of one
 * workspace so both routes verify.
 */
private fun placedTwins(boot: String = BOOT) =
    view(
        panes = listOf(pane(status = "blocked"), pane(id = OTHER_PANE, tab = OTHER_TAB, status = "working")),
        tabs = listOf(tab(), tab(id = OTHER_TAB)),
        workspaces = listOf(workspace()),
        observations = listOf(
            reading(status = "blocked", boot = boot),
            reading(pane = OTHER_PANE, status = "working", boot = boot),
        ),
        boot = boot,
    )

/** The key [observation] is selected by; a fixture reading always names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

/** The rows of a prepared roster that has a reading. */
private fun rowsOf(list: BriefingList): List<BriefingRow> = (list as BriefingList.Read).rows

/** The items a prepared roster draws under the names the projection itself publishes. */
private fun itemsOf(list: BriefingList, projection: MobileView): List<BriefingRosterItem> =
    briefingRosterItems(list, nameOf = { key -> briefingAgentName(projection, key) })

/** The sessions among [items], with the roster's notes dropped. */
private fun List<BriefingRosterItem>.sessions(): List<BriefingRosterItem.Session> =
    filterIsInstance<BriefingRosterItem.Session>()

/** The notes among [items]. */
private fun List<BriefingRosterItem>.notes(): List<String> =
    filterIsInstance<BriefingRosterItem.Note>().map { it.text }

/** Complete an approved Terminal request for the roster, shortcut and return fixtures. */
internal fun opened(choice: BriefingTerminalChoice): BriefingTerminalChoice.Ready =
    requireNotNull(choice as? BriefingTerminalChoice.Ready) { "the request opened no terminal: $choice" }
        .also { it.beginVisit() }

/** The refusal a Terminal request leaves when the fixture expects none to open. */
private fun withheld(choice: BriefingTerminalChoice): BriefingRefusal =
    requireNotNull((choice as? BriefingTerminalChoice.Withheld)?.reason) { "the request withheld nothing: $choice" }

class BriefingRosterScreenTest {
    @Test
    fun aVisitOpenedFromAHomeRowMarksThatSessionsOwnRowByItsStableKey() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, OTHER_PANE))
        val read = screen.prepare(placed, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        // The opened Home row names no row by its place in the list: the projection's own reading
        // of that boot and pane supplies the key, and that row alone is marked.
        assertEquals(BriefingChosen.ROW, read.chosen)
        assertEquals(listOf(false, true), read.rows.map { it.chosen })
        assertEquals(RosterSelection(keyOf(second), GENERATION), screen.selection(GENERATION))
        // The terminal target is that row's exact pane, and the walk's own row carries its place.
        val terminal = opened(screen.openTerminal(PROFILE, placed, GENERATION, position = 4))
        assertEquals(keyOf(second), terminal.route.destination.key)
        assertEquals(OTHER_PANE, terminal.route.destination.pane)
        assertEquals(OTHER_TAB, terminal.route.destination.tab)
        assertEquals(OTHER_PANE, terminal.row.id)
        assertEquals(OTHER_TAB, terminal.row.tab)
        assertEquals(WORKSPACE, terminal.row.workspace)
        assertEquals(BOOT, terminal.row.boot)
    }

    @Test
    fun twoRowsTheCallerNamedAlikeStayTwoSessionsEachSelectedByItsOwnKey() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        // Both sessions publish the one display name, so no name can tell the two rows apart.
        assertEquals("Mira", briefingAgentName(placed, keyOf(first)))
        assertEquals("Mira", briefingAgentName(placed, keyOf(second)))
        val screen = BriefingRosterScreen()
        val drawn = itemsOf(screen.prepare(placed, GENERATION, OBSERVED.toLong()), placed)
        assertEquals(listOf("Mira", "Mira"), drawn.sessions().map { it.name })
        assertEquals(listOf(keyOf(first), keyOf(second)), drawn.sessions().map { it.key })
        assertEquals(listOf(false, false), drawn.sessions().map { it.chosen })
        // A tap on either row selects that row's own key and never its same-named neighbour.
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val secondChosen = itemsOf(screen.prepare(placed, GENERATION, OBSERVED.toLong()), placed).sessions()
        assertEquals(listOf(false, true), secondChosen.map { it.chosen })
        assertTrue(secondChosen[1].label.endsWith(", Selected"))
        assertFalse(secondChosen[0].label.contains("Selected"))
        // The Terminal target for the selected row is that exact pane, never its same-named neighbour.
        assertEquals(OTHER_PANE, opened(screen.openTerminal(PROFILE, placed, GENERATION)).row.id)
        // A tap on the other row moves the selection to it.
        val other = BriefingRosterScreen()
        other.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(other.tap(placed, GENERATION, keyOf(first)) is BriefingChoice.Named)
        val firstChosen = itemsOf(other.prepare(placed, GENERATION, OBSERVED.toLong()), placed).sessions()
        assertEquals(listOf(true, false), firstChosen.map { it.chosen })
        assertEquals(PANE, opened(other.openTerminal(PROFILE, placed, GENERATION)).row.id)
    }

    @Test
    fun aSelectedRowStaysMarkedByItsKeyWhenTheReadingReordersItsSessions() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        // The next reading lists the same sessions in the other order: the key holds the choice,
        // so the session the person chose is still the row marked and never the old place.
        val reordered = placed.copy(observations = listOf(second, first))
        val rows = rowsOf(screen.prepare(reordered, GENERATION, OBSERVED.toLong()))
        assertEquals(listOf(keyOf(second), keyOf(first)), rows.map { it.key })
        assertEquals(listOf(true, false), rows.map { it.chosen })
        assertEquals(OTHER_PANE, opened(screen.openTerminal(PROFILE, reordered, GENERATION)).row.id)
    }

    @Test
    fun aReadingWithNoAgentSessionsDrawsItsNoteAndOpensNoTerminal() {
        val none = view(observations = emptyList())
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, PANE))
        val read = screen.prepare(none, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        // The reading published no session: the roster says so rather than claiming no agent runs.
        assertTrue(read.rows.isEmpty())
        assertEquals(0, read.unshown)
        assertEquals(BriefingChosen.NOTHING, read.chosen)
        assertNull(screen.selection(GENERATION))
        val drawn = itemsOf(read, none)
        assertTrue(drawn.sessions().isEmpty())
        assertEquals(listOf("No agent sessions listed yet"), drawn.notes())
        assertSame(BriefingTerminalChoice.NothingChosen, screen.openTerminal(PROFILE, none, GENERATION))
    }

    @Test
    fun aConnectionWithoutAReadingDrawsTheWaitingNoteAndOpensNoTerminal() {
        val unread = view(observedAt = null)
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, PANE))
        assertSame(BriefingList.Unread, screen.prepare(unread, GENERATION, OBSERVED.toLong()))
        assertNull(screen.selection(GENERATION))
        val items = briefingRosterItems(BriefingList.Unread, nameOf = { "Mira" })
        assertTrue(items.sessions().isEmpty())
        assertEquals(listOf("Waiting for the first reading"), items.notes())
        assertSame(BriefingTerminalChoice.NothingChosen, screen.openTerminal(PROFILE, unread, GENERATION))
    }

    @Test
    fun aSessionTheProjectionNamesTwiceGetsNoRowAndNoSelection() {
        val first = reading(status = "working")
        val twin = reading(status = "blocked", seq = 8u)
        val twice = view(observations = listOf(first, twin))
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, PANE))
        val read = screen.prepare(twice, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        // No rule prefers the first listing or the later status, so neither listing becomes a row
        // and the opened Home row selects nothing in its place.
        assertTrue(read.rows.isEmpty())
        assertEquals(2, read.unshown)
        assertEquals(BriefingChosen.NOTHING, read.chosen)
        assertNull(screen.selection(GENERATION))
        assertEquals(listOf("2 readings could not be shown"), itemsOf(read, twice).notes())
        assertSame(BriefingTerminalChoice.NothingChosen, screen.openTerminal(PROFILE, twice, GENERATION))
    }

    @Test
    fun anOfflineReportIsStatedAsTheLastOneKeptAndWithholdsTheTerminal() {
        val offline = reading(
            status = "blocked",
            reading = MobileReading.OFFLINE,
            coverage = MobileCoverage.RETAINED,
        )
        val ended = view(disconnected = true, observations = listOf(offline))
        // Fourteen minutes after the report was read, the kept report says it is last, not fresh.
        val later = OBSERVED.toLong() + 840_000
        val screen = BriefingRosterScreen()
        val read = screen.prepare(ended, GENERATION, later) as BriefingList.Read
        assertEquals(BriefingLink.RETAINED, read.link)
        assertEquals(MobileReading.OFFLINE, read.rows.single().reading)
        assertEquals(MobileCoverage.RETAINED, read.rows.single().coverage)
        // The row is still readable and selectable, and its Terminal is withheld with its reason.
        assertTrue(screen.tap(ended, GENERATION, keyOf(offline)) is BriefingChoice.Named)
        val chosen = itemsOf(screen.prepare(ended, GENERATION, later), ended).sessions().single()
        assertTrue(chosen.chosen)
        assertEquals("blocked · Last report 14 minutes ago", chosen.detail)
        assertEquals("Mira, blocked, Last report 14 minutes ago, Selected", chosen.label)
        assertEquals(BriefingRefusal.OFFLINE, withheld(screen.openTerminal(PROFILE, ended, GENERATION)))
        assertEquals("Terminal needs an active, verified connection.", terminalWithheld(BriefingRefusal.OFFLINE))
    }

    @Test
    fun aStaleReportAndAKeptOneStayApartInTheirWordsAndTheirTerminal() {
        // A fresh report read two hours before the caller's now is still a current report, and its
        // age says so; a kept report states that it is the last one retained.
        val stale = reading(status = "blocked")
        val current = view(observations = listOf(stale))
        val minutesLater = OBSERVED.toLong() + 7_200_000
        val fresh = itemsOf(BriefingRosterScreen().prepare(current, GENERATION, minutesLater), current)
            .sessions()
            .single()
        assertEquals("blocked · Seen 2 hours ago", fresh.detail)
        assertEquals("Mira, blocked, Seen 2 hours ago", fresh.label)
        // Selecting that stale row still routes to its own pane while the projection is current.
        val freshScreen = BriefingRosterScreen()
        freshScreen.prepare(current, GENERATION, minutesLater)
        assertTrue(freshScreen.tap(current, GENERATION, keyOf(stale)) is BriefingChoice.Named)
        assertEquals(PANE, opened(freshScreen.openTerminal(PROFILE, current, GENERATION)).row.id)
        // The kept report of an ended connection names the same session and withholds Terminal.
        val ended = view(
            disconnected = true,
            observations = listOf(reading(status = "blocked", reading = MobileReading.OFFLINE, coverage = MobileCoverage.RETAINED)),
        )
        val keptScreen = BriefingRosterScreen()
        keptScreen.prepare(ended, GENERATION, minutesLater)
        assertTrue(keptScreen.tap(ended, GENERATION, keyOf(stale)) is BriefingChoice.Named)
        assertEquals("blocked · Last report 2 hours ago", itemsOf(keptScreen.prepare(ended, GENERATION, minutesLater), ended).sessions().single().detail)
        assertEquals(BriefingRefusal.OFFLINE, withheld(keptScreen.openTerminal(PROFILE, ended, GENERATION)))
    }

    @Test
    fun anUnreadableClockStatesNoAgeRatherThanAFreshOne() {
        val report = reading(lastSeen = OBSERVED)
        val current = view(observations = listOf(report))
        val screen = BriefingRosterScreen()
        // The caller's clock reads one millisecond before the report: no age is claimed.
        val row = itemsOf(screen.prepare(current, GENERATION, OBSERVED.toLong() - 1), current).sessions().single()
        assertEquals("working · Observation time unavailable", row.detail)
        assertFalse(row.label.contains("ago"))
    }

    @Test
    fun aDaemonBootChangeMarksNoRowAndThePersonChoosesAgain() {
        val restarted = placedTwins(boot = OTHER_BOOT)
        val second = restarted.observations[1]
        // The Home row came from a boot this projection no longer reports: no row is marked and
        // no reused pane id becomes the session the person opened.
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, OTHER_PANE))
        val read = screen.prepare(restarted, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        assertEquals(BriefingChosen.NOTHING, read.chosen)
        assertTrue(read.rows.none { it.chosen })
        assertNull(screen.selection(GENERATION))
        // Choosing from the fresh roster works by the key this projection published.
        assertTrue(screen.tap(restarted, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val chosen = opened(screen.openTerminal(PROFILE, restarted, GENERATION))
        assertEquals(keyOf(second), chosen.route.destination.key)
        assertEquals(OTHER_BOOT, chosen.row.boot)
        assertEquals(OTHER_PANE, chosen.row.id)
    }

    @Test
    fun aTapFromAnotherGenerationBindsNothingAndTheNewGenerationSelectsAgain() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        // A reconnect changed the generation after this roster was prepared, so the tap is bound
        // to a drawing this projection has already left and selects nothing.
        val refused = screen.tap(placed, GENERATION + 1, keyOf(second))
        assertEquals(BriefingChoice.Refused(BriefingRefusal.OTHER_GENERATION), refused)
        assertNull(screen.selection(GENERATION))
        assertNull(screen.selection(GENERATION + 1))
        // The roster drawn in the generation now current selects the same key again.
        val redrawn = screen.prepare(placed, GENERATION + 1, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION + 1, keyOf(second)) is BriefingChoice.Named)
        val chosen = itemsOf(
            screen.prepare(placed, GENERATION + 1, OBSERVED.toLong()),
            placed,
        ).sessions()
        assertEquals(listOf(false, true), chosen.map { it.chosen })
        assertEquals(BriefingChosen.NOTHING, (redrawn as BriefingList.Read).chosen)
        assertEquals(RosterSelection(keyOf(second), GENERATION + 1), screen.selection(GENERATION + 1))
    }

    @Test
    fun aSelectedRowFromAnotherGenerationWithholdsTheTerminalWithItsReason() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        // The connection reconnected between the selection and the Terminal request.
        val reason = withheld(screen.openTerminal(PROFILE, placed, GENERATION + 1))
        assertEquals(BriefingRefusal.OTHER_GENERATION, reason)
        assertEquals(
            "This row was read on another connection. Choose the session again from the list.",
            terminalWithheld(BriefingRefusal.OTHER_GENERATION),
        )
    }

    @Test
    fun anUnplacedPaneKeepsItsRowAndWithholdsTheTerminalWithItsReason() {
        // The projection names the session and its pane but places it in no tab and workspace,
        // so the row is read and only its Terminal is withheld.
        val unplaced = view(tabs = emptyList(), workspaces = emptyList())
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, PANE))
        val read = screen.prepare(unplaced, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        assertEquals(BriefingChosen.ROW, read.chosen)
        assertTrue(read.rows.single().chosen)
        assertEquals(BriefingRefusal.UNPLACED, withheld(screen.openTerminal(PROFILE, unplaced, GENERATION)))
        assertEquals(
            "This pane is not in exactly one tab and workspace.",
            terminalWithheld(BriefingRefusal.UNPLACED),
        )
    }

    @Test
    fun aSecondTerminalRequestWhileAVisitIsInHandChangesNothing() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        opened(screen.openTerminal(PROFILE, placed, GENERATION, position = 2))
        assertSame(
            BriefingTerminalChoice.AlreadyVisiting,
            screen.openTerminal(PROFILE, placed, GENERATION, position = 5),
        )
    }

    @Test
    fun aTapBeforeTheRosterWasPreparedNamesNoSession() {
        val placed = placedTwins()
        val screen = BriefingRosterScreen()
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.ABSENT),
            screen.tap(placed, GENERATION, keyOf(placed.observations[0])),
        )
        assertNull(screen.selection(GENERATION))
    }

    @Test
    fun theProjectionsOwnNameNamesEachRowAndAFlatNameBecomesUnnamedAgent() {
        val anonymous = pane(id = OTHER_PANE, tab = OTHER_TAB, agent = null)
        val named = pane(agent = "Mira")
        val placed = view(
            panes = listOf(named, anonymous),
            tabs = listOf(tab(), tab(id = OTHER_TAB)),
            observations = listOf(
                reading(status = "blocked"),
                reading(pane = OTHER_PANE, status = "working"),
            ),
        )
        val first = placed.observations[0]
        val second = placed.observations[1]
        assertEquals("Mira", briefingAgentName(placed, keyOf(first)))
        assertEquals("", briefingAgentName(placed, keyOf(second)))
        // A pane, boot or connection the projection does not publish names nothing.
        assertEquals("", briefingAgentName(placed, RosterKey(HOST, BOOT, "fixture-pane-missing")))
        assertEquals("", briefingAgentName(placed, RosterKey(HOST, OTHER_BOOT, PANE)))
        val sessions = itemsOf(BriefingRosterScreen().prepare(placed, GENERATION, OBSERVED.toLong()), placed)
            .sessions()
        assertEquals(listOf("Mira", UNNAMED_AGENT), sessions.map { it.name })
        // No part of a key is ever drawn as a row's words.
        for (session in sessions) {
            for (word in listOf(session.name, session.status, session.detail, session.label)) {
                for (part in listOf(HOST, BOOT, PANE, OTHER_PANE)) {
                    assertFalse("A row draws no part of a key: $word", word.contains(part))
                }
            }
        }
    }

    @Test
    fun aDestinationTheProjectionDoesNotPlaceBuildsNoWalkRow() {
        val placed = placedTwins()
        val route = requireNotNull(
            BriefingRoute.validate(placed, GENERATION, RosterSelection(keyOf(placed.observations[0]), GENERATION))
                as? BriefingRoute.Ready
        ) { "the fixture row must route" }
        assertEquals(PANE, briefingTerminalRow(PROFILE, placed, route.destination)?.id)
        // The pane is no longer placed in any workspace, so the walk has no row to open.
        assertNull(briefingTerminalRow(PROFILE, placed.copy(workspaces = emptyList()), route.destination))
    }
}
