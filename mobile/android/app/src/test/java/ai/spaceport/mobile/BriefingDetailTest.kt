// ABOUTME: Pins the facts and words one Briefing session's detail draws from a mobile projection.
// ABOUTME: Covers the selected report, its age, retained and unnamed states, Terminal and no ids.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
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
private const val OTHER_HOST = "fixture-host-2"
private const val BOOT = "fixture-boot-1"
private const val OTHER_BOOT = "fixture-boot-2"
private const val WORKSPACE = "fixture-workspace-1"
private const val TAB = "fixture-tab-1"
private const val PANE = "fixture-pane-1"
private const val OTHER_PANE = "fixture-pane-2"
private const val OBSERVED = 1_750_000_000_000u
private const val LATER = 1_750_000_060_000u
private const val GENERATION = 3L

/** The caller's own name for every fixture session, so a test states the name once. */
private const val NAME = "Mira"

/** What a choice the reading does not name leaves the detail with, word for word. */
private const val NOT_IN_READING =
    "Your choice does not match the latest reading. Choose the session again from the list."

/** What this phone states instead of a change list it has no source for. */
private const val NO_CHANGE_HISTORY =
    "Only the latest observation is shown. No change history is available for this session."

/** What this phone states when a row has no terminal it can verify. */
private const val TERMINAL_OFFLINE = "Terminal needs an active, verified connection."

/** Every id the fixtures use, so a test can prove no drawn word states one. */
private val IDS = listOf(HOST, OTHER_HOST, BOOT, OTHER_BOOT, WORKSPACE, TAB, PANE, OTHER_PANE)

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

/** One pane the projection places, with its own display text kept separate from its ids. */
private fun pane(id: String = PANE, tab: String = TAB, status: String = "working") =
    MobilePane(
        stateChangeSeq = 4u,
        agentName = "Claude",
        id = id,
        tabId = tab,
        label = "Pane",
        status = status,
        idleFirstObservedMs = null,
        idleOnsetObserved = false,
        terminalTitle = null,
        agentIdentity = "Claude",
    )

private fun tab(id: String = TAB, workspace: String = WORKSPACE) =
    MobileTab(id = id, workspaceId = workspace, label = "main", status = "working")

private fun workspace(id: String = WORKSPACE) =
    MobileWorkspace(id = id, label = "Fixture Workspace", status = "working")

/** One projection carrying these readings and nothing else a detail reads. */
private fun projection(
    vararg readings: MobileAgentObservation,
    observedAt: ULong? = OBSERVED,
    disconnected: Boolean = false,
    panes: List<MobilePane> = listOf(pane(), pane(id = OTHER_PANE)),
    tabs: List<MobileTab> = listOf(tab()),
    workspaces: List<MobileWorkspace> = listOf(workspace()),
) = MobileView(
    version = 1u,
    bootId = BOOT,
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
    observations = readings.toList(),
)

/** The key [observation] is selected by; a reading the fixtures publish names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

/** The caller's choice of [observation] in [generation]. */
private fun selected(observation: MobileAgentObservation, generation: Long = GENERATION) =
    RosterSelection(keyOf(observation), generation)

/**
 * The items a detail draws for [selection] against [view], asked at [now].
 *
 * [route] is the answer the caller holds for [selection]: by default the one this projection gives
 * it now, and otherwise whatever the test means the caller to have kept.
 */
private fun drawn(
    view: MobileView,
    selection: RosterSelection,
    now: Long = OBSERVED.toLong(),
    generation: Long = GENERATION,
    name: String = NAME,
    route: BriefingRoute = BriefingRoute.validate(view, generation, selection),
): List<BriefingDetailItem> = briefingDetailItems(view, generation, selection, route, { name }, now)

private fun List<BriefingDetailItem>.session(): BriefingDetailItem.Session =
    filterIsInstance<BriefingDetailItem.Session>().single()

private fun List<BriefingDetailItem>.notes() =
    filterIsInstance<BriefingDetailItem.Note>().map { it.text }

private fun List<BriefingDetailItem>.terminals() = filterIsInstance<BriefingDetailItem.Terminal>()

/** Every word the detail draws, so a test can prove none of it names a place. */
private fun List<BriefingDetailItem>.drawnWords() =
    flatMap { item ->
        when (item) {
            is BriefingDetailItem.Session -> listOf(item.name, item.status, item.detail, item.label)
            is BriefingDetailItem.Review -> listOf(item.name)
            is BriefingDetailItem.Note -> listOf(item.text)
            is BriefingDetailItem.Terminal -> listOf(item.name)
        }
    }

class BriefingDetailTest {
    @Test
    fun theSelectedSessionsOwnReportIsWhatTheDetailStates() {
        // Two sessions are listed and only one was chosen, so the detail states that one's facts
        // and never a neighbouring row's.
        val chosen = reading(status = "blocked")
        val neighbour = reading(pane = OTHER_PANE, status = "working", seq = 6u)
        val items = drawn(projection(chosen, neighbour), selected(chosen), now = OBSERVED.toLong() + 120_000)
        val session = items.session()
        assertEquals(NAME, session.name)
        assertEquals("blocked", session.status)
        assertEquals("blocked · Seen 2 minutes ago", session.detail)
        assertEquals("Mira, blocked, Seen 2 minutes ago", session.label)
        // The row these facts are is carried by the detail's one target, and by nothing else.
        assertEquals(selected(chosen), items.terminals().single().selection)
    }

    @Test
    fun theTerminalTargetIsTheSelectedRowAndCarriesNoDestination() {
        val chosen = reading(status = "working")
        val items = drawn(projection(chosen), selected(chosen))
        // The detail decides no pane, workspace, boot or permission: the one target it offers
        // carries the row it was prepared for and lets the terminal request ask again.
        val terminal = items.terminals().single()
        assertEquals(NAME, terminal.name)
        assertEquals(selected(chosen), terminal.selection)
        // No word drawn here can name a connection, a daemon boot or a pane.
        for (word in items.drawnWords()) {
            for (id in IDS) assertFalse("$word names $id", word.contains(id))
        }
    }

    @Test
    fun aRetainedReportKeepsTheDetailsFactsWhileTheVisitWithholdsTheTerminal() {
        // The person selects a row while the connection is up, then the connection ends.
        val published = reading(status = "working")
        val visit = BriefingVisit()
        val tapped = visit.select(projection(published), GENERATION, keyOf(published), GENERATION)
        val choice = requireNotNull(tapped as? BriefingChoice.Named) { "the fixture tap named no row" }
        val offline =
            projection(
                reading(reading = MobileReading.OFFLINE, coverage = MobileCoverage.RETAINED),
                disconnected = true,
            )
        val items = drawn(offline, choice.selection, now = OBSERVED.toLong() + 90_000)
        // The report is read as the last one kept, and the status it kept colors no dot.
        assertEquals("working · Last report 1 minute ago", items.session().detail)
        assertFalse(items.session().current)
        // No target is drawn for a route that refuses, so the detail states why instead of
        // offering a button whose tap would be refused.
        assertTrue(items.terminals().isEmpty())
        assertEquals(listOf(TERMINAL_OFFLINE, NO_CHANGE_HISTORY), items.notes())
        // Tapping it asks the visit again, which refuses: the row stays readable and the terminal
        // stays shut, and no way back is held for a pane this connection no longer places.
        assertEquals(
            BriefingTerminal.Refused(BriefingRefusal.OFFLINE),
            visit.openTerminal(offline, GENERATION, position = 0),
        )
    }

    @Test
    fun aKeptReportIsNotColoredAsCurrentActivity() {
        val published = reading(status = "blocked")
        // A fresh report colors the dot by the daemon's own status.
        val fresh = drawn(projection(published), selected(published)).session()
        assertTrue(fresh.current)
        assertEquals("blocked", dotStatus(fresh))
        // The connection ends and the last report is kept: its status is still drawn in words, but
        // no blocked or working dot claims that activity is current.
        val offline =
            projection(
                reading(
                    status = "blocked",
                    reading = MobileReading.OFFLINE,
                    coverage = MobileCoverage.RETAINED,
                ),
                disconnected = true,
            )
        val kept = drawn(offline, selected(published)).session()
        assertFalse(kept.current)
        assertEquals("blocked · Last report just now", kept.detail)
        assertEquals("", dotStatus(kept))
    }

    @Test
    fun onlyARouteThatNamesTheDrawnRowDrawsItsTerminalTarget() {
        val published = reading()
        val neighbour = reading(pane = OTHER_PANE)
        val view = projection(published, neighbour)
        val choice = selected(published)
        // The answer the caller holds for its own row names that row, so the one target is drawn.
        assertEquals(choice, drawn(view, choice).terminals().single().selection)
        // An answer that names another row is no answer for this one, so no target stands in its
        // place and none is invented for a row this detail is not showing.
        val elsewhere =
            drawn(view, choice, route = BriefingRoute.validate(view, GENERATION, selected(neighbour)))
        assertTrue(elsewhere.terminals().isEmpty())
        assertEquals(listOf(NO_CHANGE_HISTORY), elsewhere.notes())
    }

    @Test
    fun everyWithheldTerminalSaysWhatChangedAndNamesNoPlace() {
        val reasons = BriefingRefusal.entries
        val words = reasons.map(::terminalWithheld)
        // One sentence per reason, so a person is told which change happened and what to do next.
        assertEquals(reasons.size, words.toSet().size)
        for ((reason, text) in reasons.zip(words)) {
            assertTrue("$reason is silent", text.isNotBlank())
            for (id in IDS) assertFalse("$reason names $id", text.contains(id))
        }
    }

    @Test
    fun aDetailOpensNothingOnceTheConnectionHasRestarted() {
        val published = reading()
        val visit = BriefingVisit()
        val tapped = visit.select(projection(published), GENERATION, keyOf(published), GENERATION)
        val choice = requireNotNull(tapped as? BriefingChoice.Named) { "the fixture tap named no row" }
        // The detail offers its one target, carrying the row chosen in this generation.
        val items = drawn(projection(published), choice.selection)
        assertEquals(choice.selection, items.terminals().single().selection)
        // The same pane id after a reconnect names a session the choice cannot vouch for, so a
        // request answered by the newer projection refuses rather than entering whatever now
        // holds that pane, and the detail's facts stay the last ones read.
        assertEquals(
            BriefingTerminal.Refused(BriefingRefusal.OTHER_GENERATION),
            visit.openTerminal(projection(published), GENERATION + 1, position = 0),
        )
    }

    @Test
    fun aChoiceTheLatestReadingDoesNotNameKeepsTheDetailToANote() {
        val published = reading()
        // A key this reading does not list, a choice recorded before a reconnect, and a pane the
        // projection names twice each name no single row, so no facts and no target are offered.
        val elsewhere = selected(reading(pane = OTHER_PANE))
        val changes =
            listOf(
                drawn(projection(published), elsewhere),
                drawn(projection(published), selected(published, GENERATION - 1)),
                drawn(projection(published, reading(status = "done", seq = 8u)), selected(published)),
            )
        for (items in changes) {
            assertEquals(listOf(NOT_IN_READING), items.notes())
            assertTrue(items.none { it is BriefingDetailItem.Session })
            assertTrue(items.terminals().isEmpty())
        }
    }

    @Test
    fun aConnectionWithoutAReadingStatesThatAndNothingAboutTheSession() {
        val items = drawn(projection(observedAt = null), selected(reading()))
        assertEquals(listOf("Waiting for the first reading"), items.notes())
        assertTrue(items.none { it is BriefingDetailItem.Session })
        assertTrue(items.terminals().isEmpty())
    }

    @Test
    fun theDetailFollowsTheChosenKeyThroughAStatusChangeAndAReorder() {
        val first = reading(status = "working", seq = 4u)
        val second = reading(pane = OTHER_PANE, status = "blocked", seq = 5u)
        assertEquals("blocked", drawn(projection(first, second), selected(second)).session().status)
        // The same session reports another status a poll later and is listed first, so the detail
        // follows the key the person chose rather than whatever stands in its old place.
        val later = reading(pane = OTHER_PANE, status = "done", seq = 6u, observedAt = LATER, lastSeen = LATER)
        val after = drawn(projection(later, first), selected(second), now = LATER.toLong())
        assertEquals("done", after.session().status)
        assertEquals("done · Seen just now", after.session().detail)
        assertEquals(NAME, after.terminals().single().name)
        assertEquals(selected(second), after.terminals().single().selection)
    }

    @Test
    fun aClockEarlierThanTheReportStatesNoAge() {
        val published = reading()
        // A phone whose clock stepped back cannot say the report was read just now.
        val items = drawn(projection(published), selected(published), now = OBSERVED.toLong() - 1)
        assertEquals("working · Observation time unavailable", items.session().detail)
        assertEquals("Mira, working, Observation time unavailable", items.session().label)
    }

    @Test
    fun aBlankNameIsDrawnAsTheUnnamedAgentAndNothingElse() {
        val published = reading()
        val items = drawn(projection(published), selected(published), name = "  ")
        // The caller's own name is the only source, so a blank one is stated as unnamed rather
        // than replaced by a pane id, a title or a guess.
        assertEquals(UNNAMED_AGENT, items.session().name)
        assertEquals(UNNAMED_AGENT, items.terminals().single().name)
        assertEquals("Unnamed agent, working, Seen just now", items.session().label)
    }

    @Test
    fun aReportWithNoStatusIsStatedByItsAgeAlone() {
        val published = reading(status = "")
        val items = drawn(projection(published), selected(published))
        // The daemon published no status, so the detail states none rather than taking one from a
        // pane title, a neighbour or whichever pane happens to be focused.
        assertEquals("", items.session().status)
        assertEquals("Seen just now", items.session().detail)
        assertEquals("Mira, Seen just now", items.session().label)
    }

    @Test
    fun theDetailStatesThatThisPhoneHoldsNoChangeHistory() {
        val published = reading()
        val items = drawn(projection(published), selected(published))
        // The detail shows one observation and says so, rather than letting the absence of
        // history read as an interval in which nothing happened.
        assertEquals(listOf(NO_CHANGE_HISTORY), items.notes())
    }

    @Test
    fun aReportRetargetedInPlaceLeavesTheChoiceWithNoRow() {
        val published = reading(status = "blocked")
        val selection = selected(published)
        assertEquals("blocked", drawn(projection(published), selection).session().status)
        // A UniFFI record can be written after it is published. The pane the person chose no
        // longer names it, so the detail states that instead of following the record elsewhere.
        published.paneId = OTHER_PANE
        val after = drawn(projection(published), selection)
        assertEquals(listOf(NOT_IN_READING), after.notes())
        assertTrue(after.terminals().isEmpty())
    }
}
