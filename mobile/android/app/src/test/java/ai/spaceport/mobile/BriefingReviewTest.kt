// ABOUTME: Pins the Briefing review marker: only finished work carries one and one row changes.
// ABOUTME: Covers the marker's words on the roster and detail, stale sequences, refusals and pins.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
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

/** What the detail states instead of a change list it has no source for. */
private const val NO_CHANGE_HISTORY =
    "Only the latest observation is shown. No change history is available for this session."

/** What a detail says when the reading names no single row for its choice. */
private const val NOT_IN_READING =
    "Your choice does not match the latest reading. Choose the session again from the list."

/** The one saved host every fixture answers for: invented and never contacted. */
private val PROFILE = HostProfile("fixture.invalid", 22, "pilot", "flight")

/** Every id the fixtures use, so a test can prove no drawn word states one. */
private val IDS = listOf(HOST, OTHER_HOST, BOOT, OTHER_BOOT, WORKSPACE, TAB, OTHER_TAB, PANE, OTHER_PANE)

/**
 * One reading as the projection publishes it. Every value is invented; nothing here reads a
 * daemon, a terminal, a provider or a saved host.
 */
private fun reading(
    status: String = "done",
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
private fun pane(
    id: String = PANE,
    tab: String = TAB,
    agent: String? = NAME,
    status: String = "done",
    seq: ULong = 4u,
) = MobilePane(
    stateChangeSeq = seq,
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

/** One projection of [panes] placed in [tabs] and [workspaces], with [observations] to read. */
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

/** Two sessions the daemon listed and the caller named alike, both finished work in their own tabs. */
private fun finishedTwins(boot: String = BOOT) =
    view(
        panes = listOf(pane(status = "done"), pane(id = OTHER_PANE, tab = OTHER_TAB, status = "done")),
        tabs = listOf(tab(), tab(id = OTHER_TAB)),
        workspaces = listOf(workspace()),
        observations = listOf(
            reading(status = "done", boot = boot),
            reading(pane = OTHER_PANE, status = "done", boot = boot),
        ),
        boot = boot,
    )

/** The key [observation] is selected by; a fixture reading always names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

/** The caller's choice of [observation] in [generation]. */
private fun selected(observation: MobileAgentObservation, generation: Long = GENERATION) =
    RosterSelection(keyOf(observation), generation)

/** The app's own board row for [pane], as the Home list and the mark path key it. */
private fun agentRow(
    pane: String = PANE,
    name: String? = NAME,
    status: String = "done",
    seq: ULong? = 4u,
) = AgentRow(
    host = PROFILE,
    boot = BOOT,
    workspace = WORKSPACE,
    tab = TAB,
    id = pane,
    name = name,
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

/** One prepared roster row, with every fact the words need made explicit. */
private fun row(pane: String = PANE, status: String = "done", chosen: Boolean = false) =
    BriefingRow(
        key = RosterKey(HOST, BOOT, pane),
        status = status,
        reading = MobileReading.REPORTED,
        coverage = MobileCoverage.NONE,
        age = BriefingAge.Elapsed(0),
        chosen = chosen,
    )

/** One prepared reading of the roster. */
private fun read(vararg rows: BriefingRow, chosen: BriefingChosen = BriefingChosen.NOTHING) =
    BriefingList.Read(chosen = chosen, link = BriefingLink.CURRENT, rows = rows.toList(), unshown = 0)

/** The review state of a fixture row that offers a marker. */
private fun ready(review: BriefingReview): BriefingReview.Ready =
    requireNotNull(review as? BriefingReview.Ready) { "the fixture row offers no review marker: $review" }

private fun List<BriefingDetailItem>.reviews() = filterIsInstance<BriefingDetailItem.Review>()

private fun List<BriefingDetailItem>.notes() =
    filterIsInstance<BriefingDetailItem.Note>().map { it.text }

/** Every word a detail draws, so a test can prove none of it names a place. */
private fun List<BriefingDetailItem>.drawnWords() =
    flatMap { item ->
        when (item) {
            is BriefingDetailItem.Session -> listOf(item.name, item.status, item.detail, item.label)
            is BriefingDetailItem.Review -> listOf(item.name)
            is BriefingDetailItem.Note -> listOf(item.text)
            is BriefingDetailItem.Terminal -> listOf(item.name)
        }
    }

class BriefingReviewTest {
    @Test
    fun theReviewMarkerIsTheAppOwnPerSessionMarkForFinishedWork() {
        val finished = finishedTwins()
        val second = finished.observations[1]
        val selection = selected(second)
        val board = agentRow(pane = OTHER_PANE, seq = 4u)
        // No marker yet: the row is finished work, so the detail offers the one explicit action.
        val fresh = ready(briefingReview(PROFILE, finished, GENERATION, selection, emptyMap(), listOf(agentRow()), OBSERVED.toLong()))
        assertEquals(OTHER_PANE, fresh.row.id)
        assertEquals("done", fresh.row.status)
        assertFalse(fresh.reviewed)
        // The marker is the app's own per-session mark, keyed by the session's own board row.
        val marked = mapOf(board.key to AgentMark(settled = true))
        val reviewed =
            ready(
                briefingReview(
                    PROFILE,
                    finished,
                    GENERATION,
                    selection,
                    marked,
                    listOf(agentRow(), board),
                    OBSERVED.toLong(),
                )
            )
        assertEquals(board.key, reviewed.row.key)
        assertTrue(reviewed.reviewed)
    }

    @Test
    fun onlyFinishedWorkOffersAReviewMarker() {
        val statuses = listOf("working", "blocked", "idle", "unknown", "")
        for (status in statuses) {
            val projection =
                view(
                    panes = listOf(pane(status = status)),
                    observations = listOf(reading(status = status)),
                )
            val selection = selected(projection.observations.single())
            // The daemon's own status decides, so no unfinished row is offered a review marker and
            // the existing mark path is never asked to set one it would refuse.
            val review =
                briefingReview(PROFILE, projection, GENERATION, selection, emptyMap(), listOf(agentRow(status = status)), OBSERVED.toLong())
            assertEquals("status \"$status\"", BriefingReview.NotFinished, review)
            assertNull(briefingReviewedMark(emptyMap(), agentRow(status = status), reviewed = true, now = OBSERVED.toLong()))
        }
    }

    @Test
    fun aSessionTheProjectionDoesNotPlaceCarriesNoReviewMarker() {
        val finished = finishedTwins()
        val first = finished.observations[0]
        val saved = listOf(agentRow(), agentRow(pane = OTHER_PANE))
        // A pane no tab and workspace places has no board row for the mark path to key.
        val unplaced = finished.copy(tabs = emptyList(), workspaces = emptyList())
        assertEquals(
            BriefingReview.Unplaced,
            briefingReview(PROFILE, unplaced, GENERATION, selected(first), emptyMap(), saved, OBSERVED.toLong()),
        )
        // A session the reading does not list, one it lists twice, and a choice from another
        // connection generation each name no single row.
        val absent = selected(reading(pane = "fixture-pane-missing"))
        assertEquals(
            BriefingReview.Unplaced,
            briefingReview(PROFILE, finished, GENERATION, absent, emptyMap(), saved, OBSERVED.toLong()),
        )
        val twice = finished.copy(observations = listOf(first, reading(status = "done", seq = 8u)))
        assertEquals(
            BriefingReview.Unplaced,
            briefingReview(PROFILE, twice, GENERATION, selected(first), emptyMap(), saved, OBSERVED.toLong()),
        )
        assertEquals(
            BriefingReview.Unplaced,
            briefingReview(PROFILE, finished, GENERATION + 1, selected(first), emptyMap(), saved, OBSERVED.toLong()),
        )
        // A row whose pane the daemon names nothing for carries no board key to write.
        val unnamed = view(panes = listOf(pane(agent = null)), observations = listOf(reading()))
        assertEquals(
            BriefingReview.Unplaced,
            briefingReview(PROFILE, unnamed, GENERATION, selected(unnamed.observations.single()), emptyMap(), saved, OBSERVED.toLong()),
        )
        // Another boot's pane id is another session, never this one.
        val restarted = finishedTwins(boot = OTHER_BOOT)
        assertEquals(
            BriefingReview.Unplaced,
            briefingReview(PROFILE, restarted, GENERATION, selected(first), emptyMap(), saved, OBSERVED.toLong()),
        )
    }

    @Test
    fun markingOneAgentReviewedLeavesEveryOtherRowsMarkerUnchanged() {
        val first = agentRow(pane = PANE)
        val second = agentRow(pane = OTHER_PANE)
        val third = agentRow(pane = "fixture-pane-3", status = "working", seq = 6u)
        val before =
            mapOf(
                first.key to AgentMark(settled = true),
                second.key to AgentMark(pinned = true, until = OBSERVED.toLong() + 3_600_000L),
                third.key to AgentMark(pinned = true),
            )
        val now = OBSERVED.toLong()
        val mark = requireNotNull(briefingReviewedMark(before, second, reviewed = true, now = now)) {
            "the finished row must carry a marker change"
        }
        val after = before + (second.key to mark)
        // Only the reviewed row's own key moved: the pin, snooze and marker of every other row
        // stand exactly as they were.
        assertEquals(AgentMark(pinned = true, until = now + 3_600_000L, settled = true), after[second.key])
        assertEquals(before[first.key], after[first.key])
        assertEquals(before[third.key], after[third.key])
        // Marking the same row again writes nothing, so a repeated tap cannot unread anything.
        assertNull(briefingReviewedMark(after, second, reviewed = true, now = now))
        // Returning the row to review clears only its marker and keeps its pin.
        val cleared = requireNotNull(briefingReviewedMark(after, second, reviewed = false, now = now)) {
            "the reviewed row must be able to return to review"
        }
        val returned = after + (second.key to cleared)
        assertEquals(AgentMark(pinned = true, until = now + 3_600_000L), returned[second.key])
        assertEquals(before[first.key], returned[first.key])
        assertEquals(before[third.key], returned[third.key])
        // A row with only a review marker becomes the empty mark the catalog drops.
        val lone = requireNotNull(briefingReviewedMark(before, first, reviewed = false, now = now))
        assertEquals(AgentMark(), lone)
        // Returning an unreviewed row to review changes nothing at all.
        assertNull(briefingReviewedMark(before, second, reviewed = false, now = now))
    }

    @Test
    fun aMarkerFromAnEarlierSequenceIsNotThisRowsMarker() {
        val live = agentRow(pane = OTHER_PANE, seq = 6u)
        val marks = mapOf(live.key to AgentMark(settled = true))
        // The app's marker belongs to the sequence its board last read, so a row whose sequence
        // has moved is new work and never shows the earlier marker.
        assertFalse(briefingReviewed(marks, listOf(agentRow(pane = OTHER_PANE, seq = 4u)), live, OBSERVED.toLong()))
        assertTrue(briefingReviewed(marks, listOf(agentRow(pane = OTHER_PANE, seq = 6u)), live, OBSERVED.toLong()))
        // A board with no reading of the row, or a same-named neighbour's row, carries no marker.
        assertFalse(briefingReviewed(marks, emptyList(), live, OBSERVED.toLong()))
        assertFalse(briefingReviewed(marks, listOf(agentRow(pane = PANE, seq = 6u)), live, OBSERVED.toLong()))
        assertFalse(briefingReviewed(marks, listOf(agentRow(pane = OTHER_PANE)), live, OBSERVED.toLong()))
    }

    @Test
    fun aMarkerIsDrawnOnlyWhileTheRowAndItsSavedBoardRowAreFinishedWork() {
        val now = OBSERVED.toLong()
        val doneRow = agentRow(pane = OTHER_PANE, status = "done", seq = 4u)
        val workingRow = agentRow(pane = OTHER_PANE, status = "working", seq = 4u)
        val marks = mapOf(doneRow.key to AgentMark(settled = true))
        // Finished work with a finished saved row reads the marker through the same rule the Home
        // list displays it with.
        assertTrue(briefingReviewed(marks, listOf(doneRow), doneRow, now))
        // A saved board row that is no longer finished work draws no marker, and a working row
        // never draws a stale settled flag, exactly as AgentMark.current clears it on Home.
        assertFalse(briefingReviewed(marks, listOf(workingRow), doneRow, now))
        assertFalse(briefingReviewed(marks, listOf(doneRow), workingRow, now))
        assertFalse(briefingReviewed(marks, listOf(workingRow), workingRow, now))
        // A working row in the projection offers no review marker at all, even while its saved
        // board row still reads done and the settled flag stands, and the roster names no reviewed
        // key for it.
        val workingView =
            view(
                panes = listOf(pane(id = OTHER_PANE, tab = OTHER_TAB, status = "working", seq = 4u)),
                tabs = listOf(tab(), tab(id = OTHER_TAB)),
                observations = listOf(reading(pane = OTHER_PANE, status = "working", seq = 4u)),
            )
        val selection = selected(workingView.observations.single())
        assertEquals(
            BriefingReview.NotFinished,
            briefingReview(PROFILE, workingView, GENERATION, selection, marks, listOf(doneRow), now),
        )
        assertTrue(briefingReviewedKeys(PROFILE, workingView, marks, listOf(doneRow), now).isEmpty())
    }

    @Test
    fun theRosterDrawsTheReviewMarkerOnThatRowAlone() {
        val prepared = read(row(chosen = true), row(pane = OTHER_PANE, status = "working"), chosen = BriefingChosen.ROW)
        val reviewedKey = RosterKey(HOST, BOOT, OTHER_PANE)
        val items =
            briefingRosterItems(prepared, nameOf = { "Mira" }, reviewedOf = { key -> key == reviewedKey })
                .filterIsInstance<BriefingRosterItem.Session>()
        // Only the row whose marker stands says so, and the chosen row keeps its own selection word.
        assertEquals(listOf(false, true), items.map { it.reviewed })
        assertEquals("done · Seen just now", items.first().detail)
        assertEquals("Mira, done, Seen just now, Selected", items.first().label)
        assertEquals("working · Seen just now · Reviewed", items[1].detail)
        assertEquals("Mira, working, Seen just now, Reviewed", items[1].label)
        for (word in items.flatMap { listOf(it.name, it.status, it.detail, it.label) }) {
            for (id in IDS) assertFalse("$word names $id", word.contains(id))
        }
    }

    @Test
    fun theRosterNamesTheReviewedKeysTheAppMarksAndNoOthers() {
        val twins = finishedTwins()
        val first = twins.observations[0]
        val board = agentRow()
        val marks = mapOf(board.key to AgentMark(settled = true))
        // One saved row carries the marker for its own sequence, so only that session's row is named.
        assertEquals(
            setOf(keyOf(first)),
            briefingReviewedKeys(PROFILE, twins, marks, listOf(board, agentRow(pane = OTHER_PANE)), OBSERVED.toLong()),
        )
        // A board row read at another sequence names no reviewed key.
        assertEquals(
            emptySet<RosterKey>(),
            briefingReviewedKeys(PROFILE, twins, marks, listOf(agentRow(seq = 9u), agentRow(pane = OTHER_PANE)), OBSERVED.toLong()),
        )
    }

    @Test
    fun theDetailDrawsTheReviewControlOnlyForTheRowItWasPreparedFor() {
        val twins = finishedTwins()
        val first = twins.observations[0]
        val second = twins.observations[1]
        val selection = selected(first)
        val now = OBSERVED.toLong()
        val review =
            briefingReview(
                PROFILE,
                twins,
                GENERATION,
                selection,
                mapOf(agentRow().key to AgentMark(settled = true)),
                listOf(agentRow(), agentRow(pane = OTHER_PANE)),
                now,
            )
        val items =
            briefingDetailItems(
                twins,
                GENERATION,
                selection,
                BriefingRoute.validate(twins, GENERATION, selection),
                { NAME },
                now,
                review,
            )
        // The review control stands between the facts and the Terminal target, for this row alone.
        val control = items.reviews().single()
        assertEquals(NAME, control.name)
        assertEquals(selection, control.selection)
        assertTrue(control.reviewed)
        assertEquals(listOf(NO_CHANGE_HISTORY), items.notes())
        assertTrue(items[0] is BriefingDetailItem.Session)
        assertTrue(items[1] is BriefingDetailItem.Review)
        assertTrue(items[2] is BriefingDetailItem.Terminal)
        assertTrue(items[3] is BriefingDetailItem.Note)
        for (word in items.drawnWords()) {
            for (id in IDS) assertFalse("$word names $id", word.contains(id))
        }
        // A marker read for another row is never drawn as this one's, and an unfinished row, an
        // unplaced session and a choice from another generation offer no review control at all.
        val otherRow = BriefingReview.Ready(agentRow(pane = OTHER_PANE, seq = 5u), reviewed = true)
        val others =
            listOf(
                briefingDetailItems(
                    twins, GENERATION, selection, BriefingRoute.validate(twins, GENERATION, selection), { NAME }, now, otherRow,
                ),
                briefingDetailItems(
                    twins, GENERATION, selection, BriefingRoute.validate(twins, GENERATION, selection), { NAME }, now,
                    BriefingReview.NotFinished,
                ),
                briefingDetailItems(
                    twins, GENERATION, selection, BriefingRoute.validate(twins, GENERATION, selection), { NAME }, now,
                    BriefingReview.Unplaced,
                ),
            )
        for (drawn in others) {
            assertTrue("no review control stands for another row or state", drawn.reviews().isEmpty())
            assertEquals(listOf(NO_CHANGE_HISTORY), drawn.notes())
        }
        // A choice the reading no longer names keeps the detail to its one note: no facts, no
        // review control and no Terminal target.
        val stale =
            briefingDetailItems(
                twins,
                GENERATION + 1,
                selected(second),
                BriefingRoute.validate(twins, GENERATION + 1, selected(second)),
                { NAME },
                now,
                briefingReview(
                    PROFILE,
                    twins,
                    GENERATION + 1,
                    selected(second),
                    mapOf(agentRow(pane = OTHER_PANE).key to AgentMark(settled = true)),
                    listOf(agentRow(), agentRow(pane = OTHER_PANE)),
                    now,
                ),
            )
        assertEquals(listOf(NOT_IN_READING), stale.notes())
        assertTrue(stale.none { it is BriefingDetailItem.Session })
        assertTrue(stale.reviews().isEmpty())
    }

    @Test
    fun aKeptReportStillCarriesItsReviewMarkerAndWithholdsOnlyItsTerminal() {
        val done =
            view(
                disconnected = true,
                observations =
                    listOf(
                        reading(
                            status = "done",
                            reading = MobileReading.OFFLINE,
                            coverage = MobileCoverage.RETAINED,
                        )
                    ),
            )
        val selection = selected(done.observations.single())
        val review = ready(briefingReview(PROFILE, done, GENERATION, selection, emptyMap(), listOf(agentRow()), OBSERVED.toLong()))
        assertFalse(review.reviewed)
        val items =
            briefingDetailItems(
                done,
                GENERATION,
                selection,
                BriefingRoute.validate(done, GENERATION, selection),
                { NAME },
                OBSERVED.toLong() + 840_000,
                review,
            )
        // The person can review the report they just read while its Terminal stays withheld.
        assertEquals(1, items.reviews().size)
        assertEquals(listOf("Terminal needs an active, verified connection.", NO_CHANGE_HISTORY), items.notes())
        assertTrue(items.none { it is BriefingDetailItem.Terminal })
    }
}
