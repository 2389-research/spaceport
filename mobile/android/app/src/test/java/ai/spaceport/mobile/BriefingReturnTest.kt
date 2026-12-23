// ABOUTME: Pins the Android Briefing return from the terminal: selection, detail, place and draft.
// ABOUTME: Covers duplicate names, changed generations and boots, missing rows and every refusal.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget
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
private const val GENERATION = 3L
private const val NAME = "Mira"
private const val NOTE = "Run the failing test"

/** The one saved host every fixture answers for: invented and never contacted. */
private val PROFILE = HostProfile("fixture.invalid", 22, "pilot", "flight")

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

/**
 * One input target as the projection authorizes it. [connection] and [epoch] fence a changed
 * connection generation; [pane] and [boot] name the session.
 */
private fun target(
    connection: ULong = 3uL,
    boot: String = BOOT,
    pane: String = OTHER_PANE,
    popup: String? = null,
    epoch: ULong = 7uL,
) = InputTarget(connection, boot, pane, popup, epoch)

/** One projection of [panes] placed in [tabs] and [workspaces], with [observations] to select from. */
private fun view(
    panes: List<MobilePane> = listOf(pane()),
    tabs: List<MobileTab> = listOf(tab()),
    workspaces: List<MobileWorkspace> = listOf(workspace()),
    observations: List<MobileAgentObservation> = listOf(reading()),
    boot: String = BOOT,
    observedAt: ULong? = OBSERVED,
    disconnected: Boolean = false,
    inputTarget: InputTarget? = null,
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
    inputTarget = inputTarget,
    error = null,
    disconnected = disconnected,
    hostChallenge = null,
    goToPending = false,
    goToArrival = null,
    rosterObservedAtMs = observedAt,
    observations = observations,
)

/** Two sessions the daemon named alike, each placed in its own tab of one workspace. */
private fun placedTwins(
    boot: String = BOOT,
    inputTarget: InputTarget? = target(pane = OTHER_PANE),
) = view(
    panes = listOf(pane(status = "blocked"), pane(id = OTHER_PANE, tab = OTHER_TAB, status = "working")),
    tabs = listOf(tab(), tab(id = OTHER_TAB)),
    workspaces = listOf(workspace()),
    observations = listOf(
        reading(status = "blocked", boot = boot),
        reading(pane = OTHER_PANE, status = "working", boot = boot),
    ),
    boot = boot,
    inputTarget = inputTarget,
)

/** The retained projection an ended connection leaves: the last report and nothing fresh. */
private fun keptReport(placed: MobileView) =
    view(
        panes = placed.panes,
        tabs = placed.tabs,
        workspaces = placed.workspaces,
        observations = listOf(
            reading(status = "blocked", reading = MobileReading.OFFLINE, coverage = MobileCoverage.RETAINED),
            reading(
                pane = OTHER_PANE,
                status = "working",
                reading = MobileReading.OFFLINE,
                coverage = MobileCoverage.RETAINED,
            ),
        ),
        disconnected = true,
        inputTarget = placed.inputTarget,
    )

/** The key [observation] is selected by; a fixture reading always names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

/** The rows of a prepared roster that has a reading. */
private fun rowsOf(list: BriefingList): List<BriefingRow> = (list as BriefingList.Read).rows

/** The answer of a Terminal request the fixture means to open. */
private fun opened(choice: BriefingTerminalChoice): BriefingTerminalChoice.Ready =
    requireNotNull(choice as? BriefingTerminalChoice.Ready) { "the request opened no terminal: $choice" }

/** The refusal a Terminal request leaves when the fixture expects none to open. */
private fun withheld(choice: BriefingTerminalChoice): BriefingRefusal =
    requireNotNull((choice as? BriefingTerminalChoice.Withheld)?.reason) { "the request withheld nothing: $choice" }

/** One retained draft for [target], with the fixture's note and no attachment. */
private fun draftFor(target: InputTarget, text: String = NOTE): SessionDraft =
    SessionDraft().apply {
        present(target, "fixture.invalid › flight › main › Mira")
        note = text
    }

/** A screen whose second fixture row was chosen, its detail opened and its Terminal asked at [position]. */
private fun screenLeftAt(
    placed: MobileView,
    observation: MobileAgentObservation,
    position: Int,
    draft: InputTarget? = null,
): BriefingRosterScreen {
    val screen = BriefingRosterScreen()
    screen.prepare(placed, GENERATION, OBSERVED.toLong())
    assertTrue(screen.tap(placed, GENERATION, keyOf(observation)) is BriefingChoice.Named)
    opened(screen.openTerminal(PROFILE, placed, GENERATION, position, draft))
    return screen
}

class BriefingReturnTest {
    @Test
    fun returningRestoresTheChosenDetailAndPlaceByItsStableKey() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, PANE))
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val openedDetail = requireNotNull(screen.detailSelection())
        val draftTarget = target(pane = OTHER_PANE)
        val draft = draftFor(draftTarget)
        // The detail's Terminal target opens the second Mira's exact pane, never its neighbour's.
        val terminal = opened(screen.openTerminal(PROFILE, placed, GENERATION, position = 240, draft = draftTarget))
        assertEquals(OTHER_PANE, terminal.row.id)
        assertEquals(OTHER_TAB, terminal.row.tab)
        assertEquals(WORKSPACE, terminal.row.workspace)
        assertEquals(BOOT, terminal.row.boot)
        // Returning puts back the same key, the same open detail, the caller's place and the draft.
        val resumed =
            requireNotNull(screen.resume(placed, GENERATION, draft)) { "the visit left for the terminal must return" }
        assertEquals(RosterSelection(keyOf(second), GENERATION), resumed.selection)
        assertEquals(resumed.selection, resumed.detail)
        assertEquals(openedDetail, resumed.detail)
        assertEquals(240, resumed.position)
        assertEquals(draftTarget, resumed.draft)
        assertTrue(draft.canSend(placed.inputTarget))
        assertEquals(resumed.detail, screen.detailSelection())
        val rows = rowsOf(screen.prepare(placed, GENERATION, OBSERVED.toLong()))
        assertEquals(listOf(keyOf(first), keyOf(second)), rows.map { it.key })
        assertEquals(listOf(false, true), rows.map { it.chosen })
        val restored = requireNotNull(screen.detailSelection())
        val items =
            briefingDetailItems(
                placed,
                GENERATION,
                restored,
                BriefingRoute.validate(placed, GENERATION, restored),
                { NAME },
                OBSERVED.toLong() + 60_000,
            )
        val facts = items.filterIsInstance<BriefingDetailItem.Session>().single()
        assertEquals(NAME, facts.name)
        assertEquals("working", facts.status)
        assertEquals("working · Seen 1 minute ago", facts.detail)
        assertEquals(restored, items.filterIsInstance<BriefingDetailItem.Terminal>().single().selection)
    }

    @Test
    fun aRosterSelectionReturnsWithoutADetailAndSpendsItsVisitOnce() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        // The Home row seeds the second Mira, so Terminal can open from the roster without a detail.
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, OTHER_PANE))
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertNull(screen.detailSelection())
        assertEquals(OTHER_PANE, opened(screen.openTerminal(PROFILE, placed, GENERATION, position = 96)).row.id)
        val resumed = requireNotNull(screen.resume(placed, GENERATION, null))
        assertEquals(RosterSelection(keyOf(second), GENERATION), resumed.selection)
        assertNull(resumed.detail)
        assertEquals(96, resumed.position)
        assertNull(resumed.draft)
        assertNull(screen.detailSelection())
        assertEquals(listOf(false, true), rowsOf(screen.prepare(placed, GENERATION, OBSERVED.toLong())).map { it.chosen })
        assertNull("a return is spent once", screen.resume(placed, GENERATION, null))
        // The focused-row shortcut binds its row without a detail too, and holds its own place.
        val shortcut = BriefingRosterScreen()
        shortcut.prepare(placed, GENERATION, OBSERVED.toLong())
        assertEquals(
            OTHER_PANE,
            opened(shortcut.openTerminalFor(keyOf(second), PROFILE, placed, GENERATION, position = 64)).row.id,
        )
        val returned = requireNotNull(shortcut.resume(placed, GENERATION, null))
        assertEquals(RosterSelection(keyOf(second), GENERATION), returned.selection)
        assertNull(returned.detail)
        assertEquals(64, returned.position)
        // A fresh Terminal request after the return records a new visit and its own place.
        assertEquals(OTHER_PANE, opened(shortcut.openTerminal(PROFILE, placed, GENERATION, position = 12)).row.id)
        assertEquals(12, requireNotNull(shortcut.resume(placed, GENERATION, null)).position)
        assertEquals(keyOf(first), rowsOf(shortcut.prepare(placed, GENERATION, OBSERVED.toLong()))[0].key)
    }

    @Test
    fun twoSameNamedSessionsRoundTripToTheirOwnRowsAndPanes() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        assertEquals("Mira", briefingAgentName(placed, keyOf(first)))
        assertEquals("Mira", briefingAgentName(placed, keyOf(second)))
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, PANE))
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        // The first Mira round trips to its own pane and its own reopened detail.
        assertTrue(screen.tap(placed, GENERATION, keyOf(first)) is BriefingChoice.Named)
        val firstTerminal = opened(screen.openTerminal(PROFILE, placed, GENERATION, position = 10))
        assertEquals(PANE, firstTerminal.row.id)
        assertEquals(TAB, firstTerminal.row.tab)
        val firstReturn = requireNotNull(screen.resume(placed, GENERATION, null))
        assertEquals(RosterSelection(keyOf(first), GENERATION), firstReturn.selection)
        assertEquals(firstReturn.selection, firstReturn.detail)
        assertEquals(10, firstReturn.position)
        // The second Mira round trips to the other pane and never opens its neighbour's.
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val secondTerminal = opened(screen.openTerminal(PROFILE, placed, GENERATION, position = 20))
        assertEquals(OTHER_PANE, secondTerminal.row.id)
        assertEquals(OTHER_TAB, secondTerminal.row.tab)
        val secondReturn = requireNotNull(screen.resume(placed, GENERATION, null))
        assertEquals(RosterSelection(keyOf(second), GENERATION), secondReturn.selection)
        assertEquals(secondReturn.selection, secondReturn.detail)
        assertEquals(20, secondReturn.position)
        val rows = rowsOf(screen.prepare(placed, GENERATION, OBSERVED.toLong()))
        assertEquals(listOf(keyOf(first), keyOf(second)), rows.map { it.key })
        assertEquals(listOf(false, true), rows.map { it.chosen })
    }

    @Test
    fun anUnchangedGenerationKeepsTheExistingDraftForItsOwnRow() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val own = target(pane = OTHER_PANE)
        val draft = draftFor(own)
        val screen = screenLeftAt(placed, second, 30, own)
        val resumed = requireNotNull(screen.resume(placed, GENERATION, draft))
        assertEquals(own, resumed.draft)
        assertTrue(draft.canSend(placed.inputTarget))
        assertEquals(NOTE, draft.note)
        assertEquals(own, draft.destination)
        // A draft written for another pane may not claim the restored row.
        val otherPane = target(pane = PANE)
        val otherDraft = draftFor(otherPane)
        val other = screenLeftAt(placed, second, 31, otherPane)
        val otherReturn = requireNotNull(other.resume(placed.copy(inputTarget = otherPane), GENERATION, otherDraft))
        assertNull(otherReturn.draft)
        assertEquals(otherPane, otherDraft.destination)
        assertFalse(otherDraft.isEmpty)
        // A popup target is not the pane's draft.
        val popup = target(pane = OTHER_PANE, popup = "fixture-popup-1")
        val popupDraft = draftFor(popup)
        val popupScreen = screenLeftAt(placed, second, 32, popup)
        assertNull(requireNotNull(popupScreen.resume(placed.copy(inputTarget = popup), GENERATION, popupDraft)).draft)
        // A draft retargeted during the visit is a different destination from the one recorded.
        val moved = draftFor(own)
        val retargetScreen = screenLeftAt(placed, second, 33, own)
        moved.retarget(otherPane, "fixture.invalid › flight › main › Mira")
        val movedReturn = requireNotNull(retargetScreen.resume(placed.copy(inputTarget = own), GENERATION, moved))
        assertNull(movedReturn.draft)
        assertEquals(otherPane, moved.destination)
        assertEquals(NOTE, moved.note)
        // An empty draft has nothing to restore for the row.
        val emptyScreen = screenLeftAt(placed, second, 34, own)
        assertNull(requireNotNull(emptyScreen.resume(placed, GENERATION, SessionDraft())).draft)
    }

    @Test
    fun aChangedGenerationRestoresTheRowButNeverASendableDraft() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val own = target(pane = OTHER_PANE)
        val draft = draftFor(own)
        val screen = screenLeftAt(placed, second, 40, own)
        // The connection reconnected while the terminal was open: same host, boot and pane, new
        // generation and live input target.
        val later = placedTwins(inputTarget = target(connection = 4uL, pane = OTHER_PANE, epoch = 8uL))
        val resumed = requireNotNull(screen.resume(later, GENERATION + 1, draft))
        assertEquals(RosterSelection(keyOf(second), GENERATION + 1), resumed.selection)
        assertEquals(resumed.selection, resumed.detail)
        assertEquals(40, resumed.position)
        assertNull("a changed generation inherits no sendable draft", resumed.draft)
        assertFalse(draft.canSend(later.inputTarget))
        assertEquals(own, draft.destination)
        assertEquals(NOTE, draft.note)
        assertFalse(draft.isEmpty)
        val rows = rowsOf(screen.prepare(later, GENERATION + 1, OBSERVED.toLong()))
        assertEquals(listOf(false, true), rows.map { it.chosen })
    }

    @Test
    fun aChangedInputEpochAtTheSameGenerationWithholdsTheDraft() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val own = target(pane = OTHER_PANE)
        val draft = draftFor(own)
        val screen = screenLeftAt(placed, second, 42, own)
        // Same generation, boot and pane, but the live input target is a new epoch: the row, detail
        // and place still return, while the draft cannot be sendable for the new target.
        val live = placed.copy(inputTarget = target(epoch = 8uL))
        val resumed = requireNotNull(screen.resume(live, GENERATION, draft))
        assertEquals(RosterSelection(keyOf(second), GENERATION), resumed.selection)
        assertEquals(resumed.selection, resumed.detail)
        assertEquals(42, resumed.position)
        assertNull("a changed input epoch withholds the draft", resumed.draft)
        assertFalse(draft.canSend(live.inputTarget))
        assertEquals(own, draft.destination)
        assertEquals(NOTE, draft.note)
    }

    @Test
    fun aChangedDaemonBootRestoresNothingAndNeverTheSameNamedNeighbour() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val own = target(pane = OTHER_PANE)
        val draft = draftFor(own)
        val screen = screenLeftAt(placed, second, 41, own)
        // The daemon restarted and reused the pane ids under another boot: the old key names no row.
        val restarted =
            placedTwins(boot = OTHER_BOOT, inputTarget = target(boot = OTHER_BOOT, pane = OTHER_PANE, epoch = 8uL))
        val resumed = requireNotNull(screen.resume(restarted, GENERATION, draft))
        assertNull(resumed.selection)
        assertNull(resumed.detail)
        assertEquals(0, resumed.position)
        assertNull(resumed.draft)
        assertNull(screen.detailSelection())
        assertNull(screen.selection(GENERATION))
        assertFalse(draft.canSend(restarted.inputTarget))
        assertEquals(own, draft.destination)
        val read = screen.prepare(restarted, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        assertEquals(BriefingChosen.NOTHING, read.chosen)
        assertTrue(read.rows.none { it.chosen })
    }

    @Test
    fun aReturnWhoseRowIsGoneOrDuplicatedRestoresNothingAndNoSubstitute() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        val own = target(pane = OTHER_PANE)
        val draft = draftFor(own)
        // Only the first Mira remains; the same-named remaining row is never chosen in its place.
        val gone = view(panes = listOf(pane(status = "blocked")), observations = listOf(first), inputTarget = placed.inputTarget)
        val goneReturn = requireNotNull(screenLeftAt(placed, second, 50, own).resume(gone, GENERATION, draft))
        assertNull(goneReturn.selection)
        assertNull(goneReturn.detail)
        assertEquals(0, goneReturn.position)
        assertNull(goneReturn.draft)
        val goneScreen = screenLeftAt(placed, second, 51, own)
        val goneResult = requireNotNull(goneScreen.resume(gone, GENERATION, draft))
        assertNull(goneResult.selection)
        assertNull(goneScreen.detailSelection())
        assertNull(goneScreen.selection(GENERATION))
        val goneRead = goneScreen.prepare(gone, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        assertEquals(BriefingChosen.NOTHING, goneRead.chosen)
        assertTrue(goneRead.rows.none { it.chosen })
        // The key listed twice names no row either.
        val twice =
            view(
                panes = placed.panes,
                tabs = placed.tabs,
                workspaces = placed.workspaces,
                observations = listOf(second, reading(pane = OTHER_PANE, status = "done", seq = 9u)),
                inputTarget = placed.inputTarget,
            )
        val twiceScreen = screenLeftAt(placed, second, 52, own)
        val twiceResult = requireNotNull(twiceScreen.resume(twice, GENERATION, draft))
        assertNull(twiceResult.selection)
        assertNull(twiceResult.detail)
        assertNull(twiceResult.draft)
        val twiceRead = twiceScreen.prepare(twice, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        assertTrue(twiceRead.rows.none { it.key == keyOf(second) })
        assertTrue(twiceRead.rows.none { it.chosen })
        // Another host's reading names no row for this key.
        val otherHost = view(observations = listOf(reading(host = OTHER_HOST)), inputTarget = placed.inputTarget)
        val hostScreen = screenLeftAt(placed, second, 53, own)
        val hostResult = requireNotNull(hostScreen.resume(otherHost, GENERATION, draft))
        assertNull(hostResult.selection)
        assertNull(hostResult.detail)
        // A projection with no reading restores nothing either.
        val unread =
            view(
                panes = placed.panes,
                tabs = placed.tabs,
                workspaces = placed.workspaces,
                observations = placed.observations,
                observedAt = null,
                inputTarget = placed.inputTarget,
            )
        val unreadScreen = screenLeftAt(placed, second, 54, own)
        val unreadResult = requireNotNull(unreadScreen.resume(unread, GENERATION, draft))
        assertNull(unreadResult.selection)
        assertNull(unreadResult.detail)
        assertEquals(0, unreadResult.position)
        assertNull(unreadResult.draft)
        assertSame(BriefingList.Unread, unreadScreen.prepare(unread, GENERATION, OBSERVED.toLong()))
    }

    @Test
    fun anEndedConnectionKeepsTheRowAndDetailAndWithholdsTheDraft() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val own = target(pane = OTHER_PANE)
        val draft = draftFor(own)
        val screen = screenLeftAt(placed, second, 80, own)
        val ended = keptReport(placed)
        val resumed = requireNotNull(screen.resume(ended, GENERATION, draft))
        assertEquals(RosterSelection(keyOf(second), GENERATION), resumed.selection)
        assertEquals(resumed.selection, resumed.detail)
        assertEquals(80, resumed.position)
        assertNull("an ended connection withholds the draft", resumed.draft)
        val now = OBSERVED.toLong() + 840_000
        val read = screen.prepare(ended, GENERATION, now) as BriefingList.Read
        assertEquals(BriefingLink.RETAINED, read.link)
        assertEquals(listOf(false, true), read.rows.map { it.chosen })
        val restored = requireNotNull(screen.detailSelection())
        val items =
            briefingDetailItems(
                ended,
                GENERATION,
                restored,
                BriefingRoute.validate(ended, GENERATION, restored),
                { NAME },
                now,
            )
        assertTrue(items.filterIsInstance<BriefingDetailItem.Note>().map { it.text }.contains(terminalWithheld(BriefingRefusal.OFFLINE)))
    }

    @Test
    fun aRefusedTerminalRequestRecordsNoReturnAndRestoresNothing() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val ended = keptReport(placed)
        assertEquals(BriefingRefusal.OFFLINE, withheld(screen.openTerminal(PROFILE, ended, GENERATION, position = 5)))
        assertFalse(screen.awaitingReturn())
        assertNull(screen.resume(ended, GENERATION, null))
    }

    @Test
    fun aReopenedScreenRestoresTheVisitAndLeavesTheNewEntrysSeedForAFailedReturn() {
        val placed = placedTwins()
        val first = placed.observations[0]
        val second = placed.observations[1]
        val own = target(pane = OTHER_PANE)
        val draft = draftFor(own)
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, PANE))
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        opened(screen.openTerminal(PROFILE, placed, GENERATION, position = 55, draft = own))
        // A second entry from the Home row (the first Mira) keeps the restored visit's own row.
        screen.reopen(BriefingOpened(BOOT, PANE))
        val resumed = requireNotNull(screen.resume(placed, GENERATION, draft))
        assertEquals(RosterSelection(keyOf(second), GENERATION), resumed.selection)
        assertEquals(resumed.selection, resumed.detail)
        assertEquals(55, resumed.position)
        assertEquals(own, resumed.draft)
        assertEquals(
            "the restored visit keeps its own row over the tapped seed",
            listOf(false, true),
            rowsOf(screen.prepare(placed, GENERATION, OBSERVED.toLong())).map { it.chosen },
        )
        // When the return restores nothing, the new entry's tapped row is selected instead.
        opened(screen.openTerminal(PROFILE, placed, GENERATION, position = 56, draft = own))
        screen.reopen(BriefingOpened(BOOT, PANE))
        val gone =
            view(panes = listOf(pane(status = "blocked")), observations = listOf(first), inputTarget = placed.inputTarget)
        val failed = requireNotNull(screen.resume(gone, GENERATION, draft))
        assertNull(failed.selection)
        assertNull(failed.detail)
        assertEquals(0, failed.position)
        assertNull(failed.draft)
        assertNull(screen.selection(GENERATION))
        val seeded = rowsOf(screen.prepare(gone, GENERATION, OBSERVED.toLong()))
        assertEquals(listOf(keyOf(first)), seeded.map { it.key })
        assertEquals(listOf(true), seeded.map { it.chosen })
    }

    @Test
    fun theReturnRestoresThePlaceWhereverTheNextReadingPutsTheRow() {
        val placed = placedTwins()
        val first = placed.observations[0]
        val second = placed.observations[1]
        val screen = screenLeftAt(placed, second, 37, null)
        // The next reading lists the sessions in the other order and reports the chosen one again.
        val reordered = placed.copy(observations = listOf(second, first))
        val resumed = requireNotNull(screen.resume(reordered, GENERATION, null))
        assertEquals(RosterSelection(keyOf(second), GENERATION), resumed.selection)
        assertEquals(resumed.selection, resumed.detail)
        assertEquals(37, resumed.position)
        val rows = rowsOf(screen.prepare(reordered, GENERATION, OBSERVED.toLong()))
        assertEquals(listOf(keyOf(second), keyOf(first)), rows.map { it.key })
        assertEquals(listOf(true, false), rows.map { it.chosen })
    }

    @Test
    fun aPlainTerminalOpenAfterHomeDropsTheStaleBriefingReturn() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val screen = screenLeftAt(placed, second, 60, null)
        val left = BriefingReturning(PROFILE, screen)
        // After an explicit Home leave the record outlives the Home screen. A plain terminal open
        // of the same host (briefing null, no Briefing screen in hand) must drop it, so Back in that
        // terminal goes Home instead of resurrecting the old Briefing visit.
        val plain = briefingOpenResult(leaving = null, briefing = null, pending = left, host = PROFILE)
        assertNull(plain.screen)
        assertNull(plain.pending)
        assertFalse(plain.reused)
        // The existing Briefing entry for the same host adopts the retained screen and consumes it.
        val adopted = briefingOpenResult(leaving = null, briefing = BriefingOpened(BOOT, PANE), pending = left, host = PROFILE)
        assertSame(screen, adopted.screen)
        assertTrue(adopted.reused)
        assertNull(adopted.pending)
        // Another host's Briefing entry drops the record rather than adopting this visit.
        val other = HostProfile("fixture-other.invalid", 22, "pilot", "flight")
        val elsewhere = briefingOpenResult(leaving = null, briefing = BriefingOpened(BOOT, PANE), pending = left, host = other)
        assertFalse(elsewhere.reused)
        assertTrue(elsewhere.screen !== screen)
        assertNull(elsewhere.pending)
    }

    @Test
    fun aTerminalContinuationKeepsItsRecordAndABriefingWithoutAVisitDropsAStaleOne() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val visited = screenLeftAt(placed, second, 61, null)
        // The visit's own Terminal continuation (the Briefing screen has its visit in hand) keeps
        // that screen as the record for the return, replacing any older record.
        val kept = briefingOpenResult(leaving = visited, briefing = null, pending = null, host = PROFILE)
        assertNull(kept.screen)
        assertFalse(kept.reused)
        val record = requireNotNull(kept.pending) { "the visit's own Terminal continuation must keep its record" }
        assertSame(visited, record.screen)
        assertEquals(PROFILE, record.host)
        // A Briefing screen with no visit in hand keeps nothing, so its terminal open drops the old
        // record instead of adopting it for a Back that never left this visit.
        val idle = BriefingRosterScreen()
        idle.prepare(placed, GENERATION, OBSERVED.toLong())
        val stale = BriefingReturning(PROFILE, visited)
        val dropped = briefingOpenResult(leaving = idle, briefing = null, pending = stale, host = PROFILE)
        assertNull(dropped.screen)
        assertNull(dropped.pending)
        assertFalse(dropped.reused)
    }

    @Test
    fun nothingTheReturnAnswersPrintsWhatItNames() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val own = target(pane = OTHER_PANE)
        val draft = draftFor(own)
        val visit = BriefingVisit()
        assertTrue(visit.select(placed, GENERATION, keyOf(second), GENERATION) is BriefingChoice.Named)
        assertTrue(visit.openTerminal(placed, GENERATION, 12, detail = true, draft = own) is BriefingTerminal.Opened)
        val back = requireNotNull(visit.back(placed, GENERATION))
        val screen = screenLeftAt(placed, second, 12, own)
        val resumed = requireNotNull(screen.resume(placed, GENERATION, draft))
        val texts =
            listOf(
                back.toString(),
                back.route.toString(),
                resumed.toString(),
                BriefingReturning(PROFILE, screen).toString(),
            )
        for (text in texts) {
            for (id in IDS) {
                assertTrue("$id in $text", id !in text)
            }
            assertTrue("the draft note in $text", NOTE !in text)
        }
        assertEquals(own, resumed.draft)
    }
}
