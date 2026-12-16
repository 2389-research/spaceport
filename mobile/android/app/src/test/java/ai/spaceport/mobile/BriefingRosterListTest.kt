// ABOUTME: Pins the Briefing roster rows prepared from one mobile projection.
// ABOUTME: Covers unread versus empty, stable keys, duplicates, missing, retained reports and injected age.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.spaceport_mobile.MobileAgentObservation
import uniffi.spaceport_mobile.MobileCoverage
import uniffi.spaceport_mobile.MobileReading
import uniffi.spaceport_mobile.MobileView

/** The saved connection as the projection publishes it. Invented, like every value in this file. */
private const val HOST = "fixture-host-1"
private const val OTHER_HOST = "fixture-host-2"
private const val BOOT = "fixture-boot-1"
private const val OTHER_BOOT = "fixture-boot-2"
private const val PANE = "fixture-pane-1"
private const val OTHER_PANE = "fixture-pane-2"
private const val OBSERVED = 1_750_000_000_000u
private const val LATER = 1_750_000_060_000u
private const val GENERATION = 3L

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

/** One projection carrying these readings and nothing else a roster reads. */
private fun projection(
    vararg readings: MobileAgentObservation,
    observedAt: ULong? = OBSERVED,
    disconnected: Boolean = false,
) = MobileView(
    version = 1u,
    bootId = BOOT,
    workspaces = emptyList(),
    tabs = emptyList(),
    panes = emptyList(),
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

/** The roster [view] publishes for [selection], asked at [now] in [generation]. */
private fun prepared(
    view: MobileView,
    selection: RosterSelection? = null,
    now: Long = OBSERVED.toLong(),
    generation: Long = GENERATION,
): BriefingList = BriefingRoster.prepare(view, generation, selection, now)

/** The rows of a prepared roster that has a reading. */
private fun rowsOf(list: BriefingList): List<BriefingRow> = (list as BriefingList.Read).rows

/** The reading half of a prepared roster; a fixture that means to read always has one. */
private fun readOf(list: BriefingList): BriefingList.Read = list as BriefingList.Read

/** The key [observation] is selected by; a reading the fixtures publish names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

/** The caller's choice of [observation] in [generation]. */
private fun selected(observation: MobileAgentObservation, generation: Long = GENERATION) =
    RosterSelection(keyOf(observation), generation)

/** The age one prepared row states for [observation] at [now]. */
private fun ageOf(observation: MobileAgentObservation, now: Long): BriefingAge =
    rowsOf(prepared(projection(observation), now = now)).single().age

class BriefingRosterListTest {
    @Test
    fun aConnectionWithoutAReadingIsUnreadAndAReadingWithoutSessionsIsEmpty() {
        // Nothing has been read for this connection, so the roster claims nothing about any
        // session. A reading that names no time is the same fact, not an empty list.
        assertSame(BriefingList.Unread, prepared(projection(observedAt = null), now = 0))
        assertSame(BriefingList.Unread, prepared(projection(observedAt = 0u), now = 0))
        // A reading arrived and published no agent session. That is a list with no rows, not an
        // unread connection and not a partial reading.
        val empty = readOf(prepared(projection()))
        assertTrue(empty.rows.isEmpty())
        assertEquals(0, empty.unshown)
        assertEquals(BriefingChosen.NOTHING, empty.chosen)
        assertEquals(BriefingLink.CURRENT, empty.link)
    }

    @Test
    fun aRowKeepsTheSessionsKeyAndTheReportsOwnFactsInTheProjectionsOrder() {
        val first = reading(status = "blocked", seq = 9u)
        val second = reading(pane = OTHER_PANE, status = "working", seq = 3u)
        val read = readOf(prepared(projection(first, second)))
        assertEquals(listOf(keyOf(first), keyOf(second)), read.rows.map { it.key })
        val row = read.rows.first()
        assertEquals("blocked", row.status)
        assertEquals(MobileReading.REPORTED, row.reading)
        assertEquals(MobileCoverage.NONE, row.coverage)
        assertEquals(BriefingAge.Elapsed(0), row.age)
        assertTrue(read.rows.none { it.chosen })
    }

    @Test
    fun aStatusChangeKeepsTheKeyAndOnlyTheReportedFactsMove() {
        val published = reading(status = "working", seq = 4u)
        val before = rowsOf(prepared(projection(published))).single()
        // The same session reports another status a minute later on the same connection.
        val later = reading(status = "done", seq = 5u, observedAt = LATER, lastSeen = LATER)
        val after = rowsOf(prepared(projection(later), now = LATER.toLong())).single()
        assertEquals(before.key, after.key)
        assertEquals("working", before.status)
        assertEquals("done", after.status)
        assertEquals(BriefingAge.Elapsed(0), after.age)
        // A time shift alone names the same session too.
        val shifted = rowsOf(prepared(projection(reading(lastSeen = LATER)), now = LATER.toLong())).single()
        assertEquals(before.key, shifted.key)
    }

    @Test
    fun aKeyTheProjectionNamesTwicePreparesNoRowAndIsCounted() {
        val first = reading(status = "working")
        val twin = reading(status = "done", seq = 8u)
        val third = reading(pane = OTHER_PANE)
        val read = readOf(prepared(projection(first, twin, third), selected(first)))
        // Neither listing of the shared pane becomes a row, the sessions listed once keep their
        // order around them, and the partial reading is stated rather than shown as two rows.
        assertEquals(listOf(keyOf(third)), read.rows.map { it.key })
        assertEquals(2, read.unshown)
        assertEquals(BriefingChosen.REFUSED, read.chosen)
        assertTrue(read.rows.none { it.chosen })
        // A reading that named only the duplicated pane is not an empty reading: it listed
        // sessions this roster could not show.
        val onlyTheTwin = readOf(prepared(projection(first, twin)))
        assertTrue(onlyTheTwin.rows.isEmpty())
        assertEquals(2, onlyTheTwin.unshown)
    }

    @Test
    fun anEntryThatNamesNoPlaceGetsNoRowAndIsCounted() {
        val named = reading(pane = OTHER_PANE)
        // An empty connection, daemon boot or pane names no session, so no id is guessed for it
        // and the named session is still prepared.
        for (unnamed in listOf(reading(host = ""), reading(boot = ""), reading(pane = ""))) {
            val read = readOf(prepared(projection(unnamed, named)))
            assertEquals(1, read.unshown)
            assertEquals(listOf(keyOf(named)), read.rows.map { it.key })
            // A reading that named only the unnamed entry is not an empty reading either.
            val onlyTheUnnamed = readOf(prepared(projection(unnamed)))
            assertTrue(onlyTheUnnamed.rows.isEmpty())
            assertEquals(1, onlyTheUnnamed.unshown)
        }
    }

    @Test
    fun theSelectionsSessionIsTheOneRowMarkedChosen() {
        val first = reading(pane = PANE)
        val second = reading(pane = OTHER_PANE, status = "blocked")
        val read = readOf(prepared(projection(first, second), selected(second)))
        assertEquals(BriefingChosen.ROW, read.chosen)
        assertEquals(listOf(false, true), read.rows.map { it.chosen })
        // The next poll reports another status under the same key and lists the sessions in the
        // other order, so the person's session is marked by its key and not by its old place.
        val later = reading(pane = OTHER_PANE, status = "done", seq = 6u, observedAt = LATER, lastSeen = LATER)
        val next = readOf(prepared(projection(later, first), selected(second), now = LATER.toLong()))
        assertEquals(BriefingChosen.ROW, next.chosen)
        assertEquals(listOf(true, false), next.rows.map { it.chosen })
        assertEquals("done", next.rows[0].status)
    }

    @Test
    fun aPreparedRowKeepsTheReportItWasReadFrom() {
        val published = reading(status = "working")
        val row = rowsOf(prepared(projection(published))).single()
        // A UniFFI record can be written after it is published. The row is prepared state, so it
        // keeps the report it was prepared from and does not follow later edits.
        published.status = "blocked"
        published.lastSeenMs = LATER
        assertEquals("working", row.status)
        assertEquals(BriefingAge.Elapsed(0), row.age)
        // The next preparation reads the record as it stands.
        val next = rowsOf(prepared(projection(published), now = LATER.toLong())).single()
        assertEquals("blocked", next.status)
        assertEquals(BriefingAge.Elapsed(0), next.age)
    }

    @Test
    fun aSelectionThisReadingCannotNameIsRefusedRatherThanReplaced() {
        val read = readOf(
            prepared(
                projection(reading()),
                RosterSelection(RosterKey(HOST, BOOT, OTHER_PANE), GENERATION),
            )
        )
        // The row the reading does name still stands, and nothing is marked as the person's
        // because it is not the session they picked.
        assertEquals(BriefingChosen.REFUSED, read.chosen)
        assertEquals(listOf(keyOf(reading())), read.rows.map { it.key })
        assertTrue(read.rows.none { it.chosen })
    }

    @Test
    fun aReadingRetargetedInPlaceLeavesTheSelectedKeyWithNoRow() {
        val published = reading()
        val selection = selected(published)
        val before = readOf(prepared(projection(published), selection))
        assertEquals(BriefingChosen.ROW, before.chosen)
        assertTrue(before.rows.single().chosen)
        // A UniFFI record can be written after it is published. The session the person selected
        // no longer names its pane, so their key gets no row and no neighbouring row becomes it.
        published.paneId = OTHER_PANE
        val read = readOf(prepared(projection(published), selection))
        assertEquals(BriefingChosen.REFUSED, read.chosen)
        assertEquals(listOf(RosterKey(HOST, BOOT, OTHER_PANE)), read.rows.map { it.key })
        assertTrue(read.rows.none { it.chosen })
        // A selection whose key came from another connection, boot or pane names no row either.
        for (elsewhere in listOf(
            RosterSelection(RosterKey(OTHER_HOST, BOOT, PANE), GENERATION),
            RosterSelection(RosterKey(HOST, OTHER_BOOT, PANE), GENERATION),
        )) {
            assertEquals(BriefingChosen.REFUSED, readOf(prepared(projection(reading()), elsewhere)).chosen)
        }
    }

    @Test
    fun aSelectionFromAnotherConnectionGenerationIsRefused() {
        val published = reading()
        val selection = selected(published)
        // A reconnect publishes the same pane id, and the recorded choice does not survive it.
        val reconnected = readOf(prepared(projection(published), selection, generation = GENERATION + 1))
        assertEquals(BriefingChosen.REFUSED, reconnected.chosen)
        assertTrue(reconnected.rows.none { it.chosen })
        // Selected again in the new generation, the same session is a row the person may choose.
        val reselected = readOf(
            prepared(projection(published), selected(published, GENERATION + 1), generation = GENERATION + 1)
        )
        assertEquals(BriefingChosen.ROW, reselected.chosen)
        assertEquals(listOf(true), reselected.rows.map { it.chosen })
    }

    @Test
    fun aDisconnectedProjectionPreparesRetainedRowsAgedFromTheirLastReport() {
        val offline = reading(
            reading = MobileReading.OFFLINE,
            coverage = MobileCoverage.RETAINED,
            observedAt = OBSERVED,
            lastSeen = OBSERVED,
        )
        val read = readOf(
            prepared(
                projection(offline, disconnected = true),
                now = (OBSERVED + 90_000uL).toLong(),
            )
        )
        // The link is down, so the row is the last report retained and its age is the time since
        // that report, not the time the connection ended.
        assertEquals(BriefingLink.RETAINED, read.link)
        val row = read.rows.single()
        assertEquals(MobileReading.OFFLINE, row.reading)
        assertEquals(MobileCoverage.RETAINED, row.coverage)
        assertEquals(BriefingAge.Elapsed(90_000), row.age)
    }

    @Test
    fun ageIsMeasuredByTheCallersClockAndNeverMovesBackwards() {
        val report = reading(lastSeen = OBSERVED)
        assertEquals(BriefingAge.Elapsed(0), ageOf(report, OBSERVED.toLong()))
        assertEquals(BriefingAge.Elapsed(5_000), ageOf(report, OBSERVED.toLong() + 5_000))
        // A clock that reads earlier than the report cannot say the report was read just now.
        assertEquals(BriefingAge.Unstated, ageOf(report, OBSERVED.toLong() - 1))
        // A time no signed distance holds states no age rather than a wrapped one.
        val beyond = reading(lastSeen = Long.MAX_VALUE.toULong() + 1uL)
        assertEquals(BriefingAge.Unstated, ageOf(beyond, Long.MAX_VALUE))
    }
}
