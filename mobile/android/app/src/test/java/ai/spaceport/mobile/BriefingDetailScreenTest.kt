// ABOUTME: Pins the Android Briefing detail screen: opening a row, its evidence and gaps, return.
// ABOUTME: Covers marking one row reviewed without moving another row's marker and every refusal.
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
private const val WORKSPACE = "fixture-workspace-1"
private const val TAB = "fixture-tab-1"
private const val OTHER_TAB = "fixture-tab-2"
private const val PANE = "fixture-pane-1"
private const val OTHER_PANE = "fixture-pane-2"
private const val OBSERVED = 1_750_000_000_000u
private const val GENERATION = 3L
private const val NAME = "Mira"

/** What a detail says when the reading names no single row for its choice. */
private const val NOT_IN_READING =
    "Your choice does not match the latest reading. Choose the session again from the list."

/** The one saved host every fixture answers for: invented and never contacted. */
private val PROFILE = HostProfile("fixture.invalid", 22, "pilot", "flight")

/**
 * One reading as the projection publishes it. Every value is invented; nothing here reads a
 * daemon, a terminal, a provider or a saved host.
 */
private fun reading(
    status: String = "working",
    pane: String = PANE,
    seq: ULong = 4u,
    reading: MobileReading = MobileReading.REPORTED,
    coverage: MobileCoverage = MobileCoverage.NONE,
    observedAt: ULong = OBSERVED,
) = MobileAgentObservation(
    host = HOST,
    bootId = BOOT,
    paneId = pane,
    stateChangeSeq = seq,
    revision = 9u,
    status = status,
    reading = reading,
    coverage = coverage,
    observedAtMs = observedAt,
    lastSeenMs = observedAt,
)

/** One pane the projection places, with its own display text kept separate from its ids. */
private fun pane(
    id: String = PANE,
    tab: String = TAB,
    status: String = "working",
    seq: ULong = 4u,
) = MobilePane(
    stateChangeSeq = seq,
    agentName = NAME,
    id = id,
    tabId = tab,
    label = "Pane",
    status = status,
    idleFirstObservedMs = null,
    idleOnsetObserved = false,
    terminalTitle = null,
    agentIdentity = NAME,
)

private fun tab(id: String = TAB) = MobileTab(id = id, workspaceId = WORKSPACE, label = "main", status = "working")

private fun workspace() = MobileWorkspace(id = WORKSPACE, label = "Fixture Workspace", status = "working")

/** One projection of [panes] placed in their tabs, with [observations] to select from. */
private fun view(
    panes: List<MobilePane> = listOf(pane()),
    tabs: List<MobileTab> = listOf(tab()),
    observations: List<MobileAgentObservation> = listOf(reading()),
    disconnected: Boolean = false,
) = MobileView(
    version = 1u,
    bootId = BOOT,
    workspaces = listOf(workspace()),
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
    rosterObservedAtMs = OBSERVED,
    observations = observations,
)

/** Two sessions the caller named alike, placed in their own tabs of one workspace. */
private fun placedTwins() =
    view(
        panes =
            listOf(
                pane(status = "blocked", seq = 4u),
                pane(id = OTHER_PANE, tab = OTHER_TAB, status = "working", seq = 5u),
            ),
        tabs = listOf(tab(), tab(id = OTHER_TAB)),
        observations = listOf(
            reading(status = "blocked", seq = 4u),
            reading(pane = OTHER_PANE, status = "working", seq = 5u),
        ),
    )

/** The same two sessions, both finished work, so each one offers its own review marker. */
private fun finishedTwins() =
    view(
        panes =
            listOf(
                pane(status = "done", seq = 4u),
                pane(id = OTHER_PANE, tab = OTHER_TAB, status = "done", seq = 5u),
            ),
        tabs = listOf(tab(), tab(id = OTHER_TAB)),
        observations = listOf(
            reading(status = "done", seq = 4u),
            reading(pane = OTHER_PANE, status = "done", seq = 5u),
        ),
    )

/** The key [observation] is selected by; a fixture reading always names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

/** The app's own board row for [pane], as the Home list and the mark path key it. */
private fun agentRow(pane: String = PANE, status: String = "done", seq: ULong = 4u) =
    AgentRow(
        host = PROFILE,
        boot = BOOT,
        workspace = WORKSPACE,
        tab = TAB,
        id = pane,
        name = NAME,
        title = null,
        spaceLabel = "Fixture Workspace",
        tabLabel = "main",
        paneLabel = "Pane",
        status = status,
        seq = seq,
        firstIdle = null,
        witnessed = false,
        seenAt = OBSERVED.toLong(),
    )

/** The review state of a fixture row that offers a marker. */
private fun ready(review: BriefingReview): BriefingReview.Ready =
    requireNotNull(review as? BriefingReview.Ready) { "the fixture row offers no review marker: $review" }

/** The reason a Terminal request was withheld, for a fixture that expects none to open. */
private fun withheld(choice: BriefingTerminalChoice): BriefingRefusal =
    requireNotNull((choice as? BriefingTerminalChoice.Withheld)?.reason) { "the request withheld nothing: $choice" }

class BriefingDetailScreenTest {
    @Test
    fun choosingARowOpensThatRowsDetailByItsStableKey() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        val screen = BriefingRosterScreen()
        val list = screen.prepare(placed, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        assertEquals(listOf(false, false), list.rows.map { it.chosen })
        assertNull("no detail is open before a row is chosen", screen.detailSelection())
        // Choosing one of two rows named alike opens that row's detail by its own stable key and
        // never its same-named neighbour's.
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val opened = requireNotNull(screen.detailSelection()) { "the chosen row must open its detail" }
        assertEquals(RosterSelection(keyOf(second), GENERATION), opened)
        assertFalse(opened == RosterSelection(keyOf(first), GENERATION))
        // The detail states that row's own facts, evidence and gap, and its own Terminal target.
        val items =
            briefingDetailItems(
                placed,
                GENERATION,
                opened,
                BriefingRoute.validate(placed, GENERATION, opened),
                { NAME },
                OBSERVED.toLong() + 60_000,
            )
        val facts = items.filterIsInstance<BriefingDetailItem.Session>().single()
        assertEquals(NAME, facts.name)
        assertEquals("working", facts.status)
        assertEquals("working · Seen 1 minute ago", facts.detail)
        assertEquals("Only the latest observation is shown. No change history is available for this session.", items.filterIsInstance<BriefingDetailItem.Note>().single().text)
        assertEquals(opened, items.filterIsInstance<BriefingDetailItem.Terminal>().single().selection)
    }

    @Test
    fun returningToTheRosterKeepsTheChosenRowAndEveryOtherRowsMarker() {
        val finished = finishedTwins()
        val (first, second) = finished.observations
        val screen = BriefingRosterScreen()
        screen.prepare(finished, GENERATION, OBSERVED.toLong())
        // The first row was already reviewed through the app's own per-session mark path.
        var marks = mapOf(agentRow(status = "done").key to AgentMark(settled = true))
        val saved = listOf(agentRow(status = "done"), agentRow(pane = OTHER_PANE, status = "done", seq = 5u))
        assertEquals(setOf(keyOf(first)), briefingReviewedKeys(PROFILE, finished, marks, saved, OBSERVED.toLong()))
        // The person opens the second row's detail and marks that one reviewed.
        assertTrue(screen.tap(finished, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val opened = requireNotNull(screen.detailSelection())
        val review = ready(briefingReview(PROFILE, finished, GENERATION, opened, marks, saved, OBSERVED.toLong()))
        assertEquals(OTHER_PANE, review.row.id)
        assertFalse(review.reviewed)
        val mark =
            requireNotNull(briefingReviewedMark(marks, review.row, reviewed = true, now = OBSERVED.toLong())) {
                "the finished row must carry a review marker"
            }
        marks = marks + (review.row.key to mark)
        // Returning to the roster closes only the detail: the same row stays chosen by its key,
        // both markers stand, and no other row's marker moved.
        assertEquals(opened, screen.backToRoster())
        assertNull(screen.detailSelection())
        assertNull("a second return changes nothing", screen.backToRoster())
        assertEquals(opened, screen.selection(GENERATION))
        val roster = screen.prepare(finished, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        assertEquals(listOf(false, true), roster.rows.map { it.chosen })
        val reviewed = briefingReviewedKeys(PROFILE, finished, marks, saved, OBSERVED.toLong())
        assertEquals(setOf(keyOf(first), keyOf(second)), reviewed)
        val items =
            briefingRosterItems(roster, nameOf = { NAME }, reviewedOf = { key -> key in reviewed })
                .filterIsInstance<BriefingRosterItem.Session>()
        assertEquals(
            listOf("Mira, done, Seen just now, Reviewed", "Mira, done, Seen just now, Reviewed, Selected"),
            items.map { it.label },
        )
        assertEquals(listOf(true, true), items.map { it.reviewed })
    }

    @Test
    fun aDetailOpenedFromARowWhoseGenerationChangedStatesThatAndOffersNoMarker() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val opened = requireNotNull(screen.detailSelection())
        // The connection reconnects while the detail is open. The detail keeps the choice it was
        // opened with, so the person is told their choice no longer matches instead of being
        // shown another row or an empty list.
        assertEquals(opened, screen.detailSelection())
        val later = GENERATION + 1
        val review = briefingReview(PROFILE, placed, later, opened, emptyMap(), emptyList(), OBSERVED.toLong())
        assertEquals(BriefingReview.Unplaced, review)
        val items =
            briefingDetailItems(
                placed,
                later,
                opened,
                BriefingRoute.validate(placed, later, opened),
                { NAME },
                OBSERVED.toLong(),
                review,
            )
        assertEquals(listOf(NOT_IN_READING), items.filterIsInstance<BriefingDetailItem.Note>().map { it.text })
        assertTrue("no facts are drawn for a choice the reading no longer names", items.none { it is BriefingDetailItem.Session })
        assertTrue("no review marker is offered", items.none { it is BriefingDetailItem.Review })
        assertTrue("no Terminal target is offered", items.none { it is BriefingDetailItem.Terminal })
        // The screen marks no row in the new generation, Terminal stays shut with its reason, and
        // returning still closes only the detail without moving any other row's marker.
        assertNull(screen.selection(later))
        assertEquals(BriefingRefusal.OTHER_GENERATION, withheld(screen.openTerminal(PROFILE, placed, later)))
        assertEquals(opened, screen.backToRoster())
        assertNull(screen.detailSelection())
    }

    @Test
    fun aRefusedTapOpensNoDetailAndKeepsTheRoster() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        val screen = BriefingRosterScreen()
        // A tap before any roster was prepared names no session and opens no detail.
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.ABSENT),
            screen.tap(placed, GENERATION, keyOf(first)),
        )
        assertNull(screen.detailSelection())
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        // A session the reading does not list, a session it lists twice, and a tap drawn in
        // another generation each open no detail and leave the screen as it stood.
        val missing = RosterKey(HOST, BOOT, "fixture-pane-missing")
        val twice = placed.copy(observations = listOf(first, reading(status = "blocked", seq = 8u)))
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.ABSENT),
            screen.tap(placed, GENERATION, missing),
        )
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.AMBIGUOUS),
            screen.tap(twice, GENERATION, keyOf(first)),
        )
        assertEquals(
            BriefingChoice.Refused(BriefingRefusal.OTHER_GENERATION),
            screen.tap(placed, GENERATION + 1, keyOf(second)),
        )
        assertNull(screen.detailSelection())
        assertNull(screen.selection(GENERATION))
    }

    @Test
    fun theDetailTerminalTargetIsThatRowsExactPane() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val opened = requireNotNull(screen.detailSelection())
        val items =
            briefingDetailItems(
                placed,
                GENERATION,
                opened,
                BriefingRoute.validate(placed, GENERATION, opened),
                { NAME },
                OBSERVED.toLong(),
            )
        // The detail carries exactly the row it was prepared for and no destination of its own.
        val target = items.filterIsInstance<BriefingDetailItem.Terminal>().single()
        assertEquals(NAME, target.name)
        assertEquals(opened, target.selection)
        // Tapping it asks the same Terminal request, which builds the existing walk's own row for
        // that exact pane and nothing else.
        val terminal =
            requireNotNull(screen.openTerminal(PROFILE, placed, GENERATION, position = 7) as? BriefingTerminalChoice.Ready) {
                "the placed row must route to its pane"
            }
        terminal.beginVisit()
        assertEquals(keyOf(second), terminal.route.destination.key)
        assertEquals(OTHER_PANE, terminal.route.destination.pane)
        assertEquals(OTHER_TAB, terminal.route.destination.tab)
        assertEquals(OTHER_PANE, terminal.row.id)
        assertEquals(OTHER_TAB, terminal.row.tab)
        assertEquals(WORKSPACE, terminal.row.workspace)
        assertEquals(BOOT, terminal.row.boot)
        // A second request while the visit is in hand changes nothing.
        assertSame(BriefingTerminalChoice.AlreadyVisiting, screen.openTerminal(PROFILE, placed, GENERATION))
    }
}
