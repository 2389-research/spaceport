// ABOUTME: Pins the Android Briefing hardware keyboard Terminal shortcut on the roster and detail.
// ABOUTME: Covers the chord, the focused row, the selected row, every refusal and one request in hand.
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

/** The chord the roster and detail screens answer. */
private const val SHORTCUT_KEYCAP = "Ctrl+Enter"

/** The one saved host every fixture answers for: invented and never contacted. */
private val PROFILE = HostProfile("fixture.invalid", 22, "pilot", "flight")

/** The Terminal shortcut press: Enter with Control held. */
private val SHORTCUT = BriefingKeypress(enter = true, ctrl = true)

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
    workspaces: List<MobileWorkspace> = listOf(workspace()),
    observations: List<MobileAgentObservation> = listOf(reading()),
    boot: String = BOOT,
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
    rosterObservedAtMs = OBSERVED,
    observations = observations,
)

/** Two sessions the caller named alike, placed in their own tabs of one workspace. */
private fun placedTwins(boot: String = BOOT) =
    view(
        panes =
            listOf(
                pane(status = "blocked", seq = 4u),
                pane(id = OTHER_PANE, tab = OTHER_TAB, status = "working", seq = 5u),
            ),
        tabs = listOf(tab(), tab(id = OTHER_TAB)),
        observations = listOf(
            reading(status = "blocked", seq = 4u, boot = boot),
            reading(pane = OTHER_PANE, status = "working", seq = 5u, boot = boot),
        ),
        boot = boot,
    )

/** The key [observation] is selected by; a fixture reading always names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

/** The answer of a shortcut the fixture means to be answered. */
private fun requested(answer: BriefingShortcutAnswer): BriefingTerminalChoice =
    requireNotNull((answer as? BriefingShortcutAnswer.Requested)?.choice) {
        "the shortcut was passed instead of answered: $answer"
    }

/** The reason a Terminal request was withheld, for a fixture that expects none to open. */
private fun withheld(choice: BriefingTerminalChoice): BriefingRefusal =
    requireNotNull((choice as? BriefingTerminalChoice.Withheld)?.reason) { "the request withheld nothing: $choice" }

/** One withheld fixture case: the reason, and the words the existing screen already states for it. */
private data class WithheldCase(val name: String, val reason: BriefingRefusal, val words: String)

class BriefingShortcutTest {
    @Test
    fun cancellingADraftWarningKeepsTheSelectionAndLetsBothTerminalActionsRetry() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        val screen = BriefingRosterScreen(BriefingOpened(BOOT, PANE))
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        fun shortcut() =
            requested(briefingRosterShortcut(SHORTCUT, false, screen, PROFILE, placed, GENERATION, keyOf(second)))

        // Cancel never runs the open callback. Neither request may take the visit before that.
        assertTrue(shortcut() is BriefingTerminalChoice.Ready)
        assertFalse(screen.awaitingReturn())
        assertEquals(RosterSelection(keyOf(first), GENERATION), screen.selection(GENERATION))
        val button = screen.openTerminal(PROFILE, placed, GENERATION)
        assertEquals(PANE, (button as BriefingTerminalChoice.Ready).row.id)
        assertFalse(screen.awaitingReturn())
        val roster = screen.prepare(placed, GENERATION, OBSERVED.toLong()) as BriefingList.Read
        assertEquals(listOf(true, false), roster.rows.map { it.chosen })

        assertEquals(OTHER_PANE, opened(shortcut()).row.id)
        assertTrue(screen.awaitingReturn())
        assertEquals(keyOf(second), screen.selection(GENERATION)?.key)
    }

    @Test
    fun theShortcutIsControlEnterWithNoOtherModifier() {
        assertTrue("Control and Enter is the shortcut", briefingTerminalShortcut(SHORTCUT))
        // Enter alone stays the focused control's own activation, and no other chord is ours.
        assertFalse(briefingTerminalShortcut(BriefingKeypress(enter = true)))
        assertFalse(briefingTerminalShortcut(BriefingKeypress(enter = true, ctrl = true, shift = true)))
        assertFalse(briefingTerminalShortcut(BriefingKeypress(enter = true, ctrl = true, alt = true)))
        assertFalse(briefingTerminalShortcut(BriefingKeypress(enter = true, ctrl = true, meta = true)))
        assertFalse("Control without Enter is not the shortcut", briefingTerminalShortcut(BriefingKeypress(ctrl = true)))
        // A held repeat and a screen with no detail open pass the press to the focused view.
        val placed = placedTwins()
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertSame(
            BriefingShortcutAnswer.Passed,
            briefingRosterShortcut(SHORTCUT, true, screen, PROFILE, placed, GENERATION, keyOf(placed.observations[1])),
        )
        assertSame(
            BriefingShortcutAnswer.Passed,
            briefingDetailShortcut(SHORTCUT, false, screen, PROFILE, placed, GENERATION),
        )
    }

    @Test
    fun theRosterShortcutOpensTheFocusedRowsExactPaneByItsStableKey() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        // Both sessions publish the same display name, so the key the focused row carries is what
        // tells the two rows apart.
        assertEquals(NAME, briefingAgentName(placed, keyOf(first)))
        assertEquals(NAME, briefingAgentName(placed, keyOf(second)))
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        // The focused row's shortcut binds that row and hands the existing walk's own row for its
        // exact pane: no second connection, no replacement pane and no same-named neighbour.
        val secondChoice =
            requested(
                briefingRosterShortcut(SHORTCUT, false, screen, PROFILE, placed, GENERATION, keyOf(second))
            )
        val secondReady = opened(secondChoice)
        assertEquals(keyOf(second), secondReady.route.destination.key)
        assertEquals(OTHER_PANE, secondReady.route.destination.pane)
        assertEquals(OTHER_TAB, secondReady.route.destination.tab)
        assertEquals(WORKSPACE, secondReady.route.destination.workspace)
        assertEquals(AgentBoard.rows(PROFILE, placed).first { it.id == OTHER_PANE }, secondReady.row)
        assertEquals(RosterSelection(keyOf(second), GENERATION), screen.selection(GENERATION))
        assertNull("the row shortcut opens no detail", screen.detailSelection())
        // The other same-named row opens its own exact pane when it is the focused row.
        val firstScreen = BriefingRosterScreen()
        firstScreen.prepare(placed, GENERATION, OBSERVED.toLong())
        val firstReady =
            opened(
                requested(
                    briefingRosterShortcut(SHORTCUT, false, firstScreen, PROFILE, placed, GENERATION, keyOf(first))
                )
            )
        assertEquals(keyOf(first), firstReady.route.destination.key)
        assertEquals(PANE, firstReady.row.id)
        assertEquals(TAB, firstReady.row.tab)
        assertEquals(firstReady.row, AgentBoard.rows(PROFILE, placed).first { it.id == PANE })
    }

    @Test
    fun theDetailShortcutOpensTheDetailRowsExactPane() {
        val placed = placedTwins()
        val second = placed.observations[1]
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val detail = requireNotNull(screen.detailSelection()) { "the chosen row must open its detail" }
        // The detail shortcut asks the same request the detail's Terminal target asks, for the
        // row that detail is showing.
        val choice =
            requested(
                briefingDetailShortcut(SHORTCUT, false, screen, PROFILE, placed, GENERATION, 5)
            )
        val ready = opened(choice)
        assertEquals(detail, ready.route.anchor.selection)
        assertEquals(OTHER_PANE, ready.row.id)
        assertEquals(OTHER_TAB, ready.row.tab)
        assertEquals(WORKSPACE, ready.row.workspace)
        assertEquals(BOOT, ready.row.boot)
        assertEquals(detail, screen.detailSelection())
        // The detail's own Terminal item still carries exactly that row's selection.
        val items =
            briefingDetailItems(
                placed,
                GENERATION,
                detail,
                ready.route,
                { NAME },
                OBSERVED.toLong(),
            )
        assertEquals(detail, items.filterIsInstance<BriefingDetailItem.Terminal>().single().selection)
    }

    @Test
    fun withNoFocusedRowTheRosterShortcutUsesTheSelectedRow() {
        // A visit opened from a Home row selects that row by its stable key, so the shortcut with
        // no row focused opens the selected row's exact pane in one action.
        val placed = placedTwins()
        val seeded = BriefingRosterScreen(BriefingOpened(BOOT, OTHER_PANE))
        seeded.prepare(placed, GENERATION, OBSERVED.toLong())
        val ready =
            opened(
                requested(
                    briefingRosterShortcut(SHORTCUT, false, seeded, PROFILE, placed, GENERATION, null)
                )
            )
        assertEquals(OTHER_PANE, ready.row.id)
        assertEquals(OTHER_TAB, ready.row.tab)
        // With no row chosen, the shortcut asks the same request the disabled Terminal control
        // would and opens nothing.
        val empty = view(observations = emptyList())
        val screen = BriefingRosterScreen()
        screen.prepare(empty, GENERATION, OBSERVED.toLong())
        assertSame(
            BriefingTerminalChoice.NothingChosen,
            requested(
                briefingRosterShortcut(SHORTCUT, false, screen, PROFILE, empty, GENERATION, null)
            ),
        )
    }

    @Test
    fun aMissingOrStalePaneStaysInBriefingWithTheExistingWords() {
        val cases =
            listOf(
                WithheldCase(
                    "a kept report of an ended connection",
                    BriefingRefusal.OFFLINE,
                    "Terminal needs an active, verified connection.",
                ),
                WithheldCase(
                    "a row read on another connection generation",
                    BriefingRefusal.OTHER_GENERATION,
                    "This row was read on another connection. Choose the session again from the list.",
                ),
                WithheldCase(
                    "a row read on another host",
                    BriefingRefusal.OTHER_CONNECTION,
                    "This row was read on another host. Choose the session again from the list.",
                ),
                WithheldCase(
                    "a row from a replaced daemon boot",
                    BriefingRefusal.OTHER_BOOT,
                    "The host restarted its session service. Choose the session again from the list.",
                ),
                WithheldCase(
                    "a session listed twice",
                    BriefingRefusal.AMBIGUOUS,
                    "More than one listing matches this session, so no single terminal is chosen.",
                ),
                WithheldCase(
                    "a session the reading no longer lists",
                    BriefingRefusal.ABSENT,
                    "This session has no pane in the latest reading.",
                ),
                WithheldCase(
                    "a pane no tab and workspace places",
                    BriefingRefusal.UNPLACED,
                    "This pane is not in exactly one tab and workspace.",
                ),
            )
        val placed = placedTwins()
        val second = placed.observations[1]
        val offline = reading(status = "blocked", reading = MobileReading.OFFLINE, coverage = MobileCoverage.RETAINED)
        val fixtures =
            mapOf(
                BriefingRefusal.OFFLINE to view(disconnected = true, observations = listOf(offline)),
                BriefingRefusal.OTHER_CONNECTION to view(observations = listOf(reading(host = OTHER_HOST))),
                BriefingRefusal.OTHER_BOOT to placedTwins(boot = OTHER_BOOT),
                BriefingRefusal.AMBIGUOUS to
                    view(observations = listOf(placed.observations[0], reading(status = "blocked", seq = 8u))),
                BriefingRefusal.ABSENT to placed,
                BriefingRefusal.UNPLACED to view(tabs = emptyList(), workspaces = emptyList()),
            )
        val keys =
            mapOf(
                BriefingRefusal.OFFLINE to keyOf(offline),
                BriefingRefusal.OTHER_CONNECTION to keyOf(second),
                BriefingRefusal.OTHER_BOOT to keyOf(second),
                BriefingRefusal.AMBIGUOUS to keyOf(placed.observations[0]),
                BriefingRefusal.ABSENT to RosterKey(HOST, BOOT, "fixture-pane-missing"),
                BriefingRefusal.UNPLACED to keyOf(placed.observations[0]),
            )
        for (case in cases) {
            if (case.reason == BriefingRefusal.OTHER_GENERATION) continue
            val screen = BriefingRosterScreen()
            screen.prepare(placed, GENERATION, OBSERVED.toLong())
            val fixture = requireNotNull(fixtures[case.reason]) { "no fixture for ${case.name}" }
            val key = requireNotNull(keys[case.reason]) { "no key for ${case.name}" }
            val choice =
                requested(
                    briefingRosterShortcut(SHORTCUT, false, screen, PROFILE, fixture, GENERATION, key)
                )
            assertEquals(case.name, case.reason, withheld(choice))
            assertEquals(case.name, case.words, terminalWithheld(case.reason))
            assertNull("${case.name}: a refused shortcut binds no row", screen.selection(GENERATION))
            assertNull("${case.name}: a refused shortcut opens no detail", screen.detailSelection())
        }
        // A reconnect between the selected row and the shortcut withholds with its reason and
        // leaves the screen exactly where it was.
        val stale = BriefingRosterScreen()
        stale.prepare(placed, GENERATION, OBSERVED.toLong())
        val staleChoice =
            requested(
                briefingRosterShortcut(SHORTCUT, false, stale, PROFILE, placed, GENERATION + 1, keyOf(second))
            )
        assertEquals(BriefingRefusal.OTHER_GENERATION, withheld(staleChoice))
        assertEquals(
            "This row was read on another connection. Choose the session again from the list.",
            terminalWithheld(BriefingRefusal.OTHER_GENERATION),
        )
        assertNull("the stale shortcut selects no row", stale.selection(GENERATION))
        assertNull("the stale shortcut opens no detail", stale.detailSelection())
        // On the open detail, a reconnect withholds its shortcut with the same words and keeps the
        // choice the detail was opened with.
        val detailScreen = BriefingRosterScreen()
        detailScreen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(detailScreen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        val openedDetail = requireNotNull(detailScreen.detailSelection())
        val detailChoice =
            requested(
                briefingDetailShortcut(SHORTCUT, false, detailScreen, PROFILE, placed, GENERATION + 1)
            )
        assertEquals(BriefingRefusal.OTHER_GENERATION, withheld(detailChoice))
        assertEquals(openedDetail, detailScreen.detailSelection())
        assertNull(detailScreen.selection(GENERATION + 1))
    }

    @Test
    fun aRefusedShortcutLeavesTheSelectionAndTheDrawnRosterAsTheyStood() {
        // The second row is named once but sits in no listed tab, so its route is refused while
        // the row itself is still readable. Selecting the first row and taking the refused
        // shortcut on the second must not silently rebind the selection: the roster the caller
        // already drew and the screen's selection stay the same row.
        val secondUnplaced =
            view(
                panes =
                    listOf(
                        pane(status = "blocked", seq = 4u),
                        pane(id = OTHER_PANE, tab = OTHER_TAB, status = "working", seq = 5u),
                    ),
                tabs = listOf(tab()),
                observations =
                    listOf(
                        reading(status = "blocked", seq = 4u),
                        reading(pane = OTHER_PANE, status = "working", seq = 5u),
                    ),
            )
        val (first, second) = secondUnplaced.observations
        val screen = BriefingRosterScreen()
        screen.prepare(secondUnplaced, GENERATION, OBSERVED.toLong())
        assertTrue(screen.tap(secondUnplaced, GENERATION, keyOf(first)) is BriefingChoice.Named)
        assertEquals(RosterSelection(keyOf(first), GENERATION), screen.backToRoster())
        assertEquals(RosterSelection(keyOf(first), GENERATION), screen.selection(GENERATION))
        assertNull(screen.detailSelection())
        assertEquals(listOf(true, false), (screen.prepare(secondUnplaced, GENERATION, OBSERVED.toLong()) as BriefingList.Read).rows.map { it.chosen })
        val unplacedChoice =
            requested(
                briefingRosterShortcut(SHORTCUT, false, screen, PROFILE, secondUnplaced, GENERATION, keyOf(second))
            )
        assertEquals(BriefingRefusal.UNPLACED, withheld(unplacedChoice))
        assertEquals(RosterSelection(keyOf(first), GENERATION), screen.selection(GENERATION))
        assertNull("the refused shortcut opens no detail", screen.detailSelection())
        assertEquals(
            "the drawn roster still marks the selected row",
            listOf(true, false),
            (screen.prepare(secondUnplaced, GENERATION, OBSERVED.toLong()) as BriefingList.Read).rows.map { it.chosen },
        )
        // The same holds for a kept report of an ended connection: selecting the first row and
        // asking for the second row's terminal withholds and leaves the first row selected.
        val offlineTwins =
            view(
                panes =
                    listOf(
                        pane(status = "blocked", seq = 4u),
                        pane(id = OTHER_PANE, tab = OTHER_TAB, status = "working", seq = 5u),
                    ),
                tabs = listOf(tab(), tab(id = OTHER_TAB)),
                observations =
                    listOf(
                        reading(status = "blocked", seq = 4u, reading = MobileReading.OFFLINE, coverage = MobileCoverage.RETAINED),
                        reading(
                            pane = OTHER_PANE,
                            status = "working",
                            seq = 5u,
                            reading = MobileReading.OFFLINE,
                            coverage = MobileCoverage.RETAINED,
                        ),
                    ),
                disconnected = true,
            )
        val offlineScreen = BriefingRosterScreen(BriefingOpened(BOOT, PANE))
        offlineScreen.prepare(offlineTwins, GENERATION, OBSERVED.toLong())
        assertEquals(RosterSelection(keyOf(offlineTwins.observations[0]), GENERATION), offlineScreen.selection(GENERATION))
        val offlineChoice =
            requested(
                briefingRosterShortcut(
                    SHORTCUT, false, offlineScreen, PROFILE, offlineTwins, GENERATION, keyOf(offlineTwins.observations[1])
                )
            )
        assertEquals(BriefingRefusal.OFFLINE, withheld(offlineChoice))
        assertEquals(RosterSelection(keyOf(offlineTwins.observations[0]), GENERATION), offlineScreen.selection(GENERATION))
        assertEquals(
            "the offline roster still marks the seeded row",
            listOf(true, false),
            (offlineScreen.prepare(offlineTwins, GENERATION, OBSERVED.toLong()) as BriefingList.Read).rows.map { it.chosen },
        )
    }

    @Test
    fun aSecondShortcutWhileAVisitIsInHandChangesNothing() {
        val placed = placedTwins()
        val (first, second) = placed.observations
        val screen = BriefingRosterScreen()
        screen.prepare(placed, GENERATION, OBSERVED.toLong())
        opened(requested(briefingRosterShortcut(SHORTCUT, false, screen, PROFILE, placed, GENERATION, keyOf(second))))
        // A second press while the first visit is in hand changes nothing: the visit keeps its own
        // row.
        assertSame(
            BriefingTerminalChoice.AlreadyVisiting,
            requested(briefingRosterShortcut(SHORTCUT, false, screen, PROFILE, placed, GENERATION, keyOf(first))),
        )
        assertSame(
            BriefingTerminalChoice.AlreadyVisiting,
            requested(briefingRosterShortcut(SHORTCUT, false, screen, PROFILE, placed, GENERATION, null)),
        )
        assertEquals(RosterSelection(keyOf(second), GENERATION), screen.selection(GENERATION))
        // The detail's shortcut answers the same while its own visit is in hand.
        val detailScreen = BriefingRosterScreen()
        detailScreen.prepare(placed, GENERATION, OBSERVED.toLong())
        assertTrue(detailScreen.tap(placed, GENERATION, keyOf(second)) is BriefingChoice.Named)
        opened(
            requested(
                briefingDetailShortcut(SHORTCUT, false, detailScreen, PROFILE, placed, GENERATION)
            )
        )
        assertSame(
            BriefingTerminalChoice.AlreadyVisiting,
            requested(
                briefingDetailShortcut(SHORTCUT, false, detailScreen, PROFILE, placed, GENERATION)
            ),
        )
    }

    @Test
    fun theTerminalSpeechNamesItsAgentAndTheShortcut() {
        assertEquals(SHORTCUT_KEYCAP, BRIEFING_TERMINAL_SHORTCUT)
        assertEquals("Control plus Enter", BRIEFING_TERMINAL_SHORTCUT_SPOKEN)
        assertEquals("Terminal. Shortcut: Control plus Enter.", BRIEFING_TERMINAL_IDLE_SPEECH)
        assertEquals(
            "Open the existing terminal for Mira. Shortcut: Control plus Enter.",
            briefingTerminalSpeech(NAME),
        )
        assertTrue(briefingTerminalSpeech(UNNAMED_AGENT).startsWith("Open the existing terminal for $UNNAMED_AGENT."))
    }
}
