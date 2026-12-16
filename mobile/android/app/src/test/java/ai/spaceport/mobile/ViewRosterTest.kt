// ABOUTME: Pins how an Android roster selects one agent reading of a projection by its typed key.
// ABOUTME: Covers key shape, empty parts, duplicates, retargets, absent keys and other connections.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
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
private const val THIRD_PANE = "fixture-pane-3"
private const val OBSERVED = 1_750_000_000_000u
private const val LATER = 1_750_000_060_000u

/** A character no invented id holds, used only to build the ids that would share one joined text. */
private const val SEPARATOR = "\u0000"

/**
 * One reading as the projection publishes it. Every value is invented; nothing here reads a
 * daemon, a terminal, a provider or a saved host.
 */
private fun reading(
    status: String = "working",
    pane: String = PANE,
    seq: ULong = 4u,
    revision: ULong = 9u,
    host: String = HOST,
    boot: String = BOOT,
    reading: MobileReading = MobileReading.REPORTED,
    coverage: MobileCoverage = MobileCoverage.NONE,
    observedAt: ULong = OBSERVED,
    lastSeen: ULong = OBSERVED,
) = MobileAgentObservation(
    host = host,
    bootId = boot,
    paneId = pane,
    stateChangeSeq = seq,
    revision = revision,
    status = status,
    reading = reading,
    coverage = coverage,
    observedAtMs = observedAt,
    lastSeenMs = lastSeen,
)

/** One projection carrying [readings] and nothing else a roster reads. */
private fun projection(vararg readings: MobileAgentObservation) =
    MobileView(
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
        disconnected = false,
        hostChallenge = null,
        goToPending = false,
        goToArrival = null,
        rosterObservedAtMs = OBSERVED,
        observations = readings.toList(),
    )

/** One roster of [readings], read in [generation]. */
private fun rosterOf(vararg readings: MobileAgentObservation, generation: Long) =
    ViewRoster(projection(*readings), generation)

/** The key [observation] is selected by; a reading the fixtures publish always names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

class ViewRosterTest {
    @Test
    fun theKeyKeepsTheConnectionTheBootAndThePaneAndNothingElse() {
        val published = reading()
        // Everything a daemon may change between polls leaves the key alone, so a status update
        // never makes the person's selection stale.
        val sameSession =
            listOf(
                reading(status = "blocked", seq = 11u, revision = 12u),
                reading(reading = MobileReading.OFFLINE, coverage = MobileCoverage.RETAINED),
                reading(observedAt = LATER, lastSeen = LATER),
            )
        for ((index, other) in sameSession.withIndex()) {
            assertEquals("same session $index", keyOf(published), keyOf(other))
        }
        // A connection, a daemon boot and a pane each name a different session.
        val elsewhere =
            listOf(
                reading(host = OTHER_HOST),
                reading(boot = OTHER_BOOT),
                reading(pane = OTHER_PANE),
            )
        for ((index, other) in elsewhere.withIndex()) {
            assertNotEquals("other session $index", keyOf(published), keyOf(other))
        }
    }

    @Test
    fun partsThatWouldJoinToOneTextNameTwoSessions() {
        // Glued into one text, these two readings read the same: each holds the separator inside a
        // part, so no joined text can say where one part ends and the next begins. Kept as three
        // parts they are two sessions, on two saved connections.
        val first = reading(host = "$HOST$SEPARATOR$BOOT", boot = PANE, pane = PANE)
        val second = reading(host = HOST, boot = "$BOOT$SEPARATOR$PANE", pane = PANE)
        assertNotEquals(keyOf(first), keyOf(second))
        // Each is still selected in one projection, and each resolves to its own reading.
        val roster = rosterOf(first, second, generation = 3)
        assertSame(first, roster.resolve(requireNotNull(roster.select(keyOf(first)))))
        assertSame(second, roster.resolve(requireNotNull(roster.select(keyOf(second)))))
    }

    @Test
    fun aKeyFromOneViewDoesNotAnswerForAnotherViewsParts() {
        val first = reading(host = "$HOST$SEPARATOR$BOOT", boot = PANE, pane = PANE)
        val second = reading(host = HOST, boot = "$BOOT$SEPARATOR$PANE", pane = PANE)
        val selected = requireNotNull(rosterOf(first, generation = 3).select(keyOf(first)))
        // The next view publishes the same characters split differently. A schema that joined the
        // parts would answer with its reading; a key of three parts names another session.
        assertNull(rosterOf(second, generation = 3).resolve(selected))
        assertNull(rosterOf(second, generation = 3).select(keyOf(first)))
    }

    @Test
    fun aReadingWithAnEmptyPartNamesNoSession() {
        assertNull("the empty host", rosterKey(reading(host = "")))
        assertNull("the empty boot", rosterKey(reading(boot = "")))
        assertNull("the empty pane", rosterKey(reading(pane = "")))
        // Such a reading is in the projection, names nothing, and does not shadow the session the
        // projection does name.
        val named = reading()
        val roster = rosterOf(reading(pane = ""), named, generation = 3)
        assertNull(roster.select(RosterKey(HOST, BOOT, "")))
        assertSame(named, roster.resolve(requireNotNull(roster.select(keyOf(named)))))
    }

    @Test
    fun aSelectionResolvesToTheProjectionsOwnReading() {
        val published = reading()
        val roster = rosterOf(published, generation = 3)
        val selected = requireNotNull(roster.select(keyOf(published)))
        assertEquals(keyOf(published), selected.key)
        assertEquals(3L, selected.generation)
        assertSame(published, roster.resolve(selected))
    }

    @Test
    fun aSelectionCarriesTheStatusAndCoverageTheCurrentProjectionReports() {
        val selected = requireNotNull(rosterOf(reading(), generation = 3).select(keyOf(reading())))
        // The next poll of the same connection reports another status on the same session.
        val later =
            reading(
                status = "blocked",
                seq = 5u,
                revision = 10u,
                reading = MobileReading.OFFLINE,
                coverage = MobileCoverage.RETAINED,
                observedAt = LATER,
                lastSeen = LATER,
            )
        val resolved = requireNotNull(rosterOf(later, generation = 3).resolve(selected))
        assertSame(later, resolved)
        assertEquals("blocked", resolved.status)
        assertEquals(MobileReading.OFFLINE, resolved.reading)
        assertEquals(MobileCoverage.RETAINED, resolved.coverage)
        assertEquals(LATER, resolved.lastSeenMs)
    }

    @Test
    fun aReadingRetargetedInPlaceIsNoLongerTheSelection() {
        val published = reading()
        val roster = rosterOf(published, generation = 3)
        val selected = requireNotNull(roster.select(keyOf(published)))
        assertSame(published, roster.resolve(selected))
        // A UniFFI record can be written after it is published. The roster kept this reading, so a
        // record that now names another pane must not answer for the key it was recorded under.
        published.paneId = OTHER_PANE
        assertNull(roster.resolve(selected))
        assertNull(roster.select(RosterKey(HOST, BOOT, OTHER_PANE)))
    }

    @Test
    fun aReadingRetargetedOntoAnothersKeyLeavesThatKeyUnresolvable() {
        val first = reading(pane = PANE)
        val second = reading(pane = OTHER_PANE)
        val third = reading(pane = THIRD_PANE)
        val roster = rosterOf(first, second, third, generation = 3)
        val selected = requireNotNull(roster.select(keyOf(second)))
        assertSame(second, roster.resolve(selected))
        // A UniFFI record can be written after it is published. The first reading now names the
        // second session's pane, so one key names two readings. Which one was listed first and
        // which one moved onto the key is not a difference this roster may rank, so neither
        // answers, and a screen keeps no selection the projection cannot answer.
        first.paneId = OTHER_PANE
        assertNull(roster.resolve(selected))
        assertNull(roster.select(keyOf(second)))
        // The pane the first reading left names no session either, and the sessions nobody touched
        // still answer, so the refusal is the ambiguous key and not the whole roster.
        assertNull(roster.select(RosterKey(HOST, BOOT, PANE)))
        val untouched = requireNotNull(roster.select(keyOf(third)))
        assertSame(third, roster.resolve(untouched))
    }

    @Test
    fun aSelectionFromAnotherConnectionGenerationResolvesNothing() {
        val published = reading()
        val selected = requireNotNull(rosterOf(published, generation = 3).select(keyOf(published)))
        // A reconnect publishes the same pane id, and the recorded selection does not survive it.
        val reconnected = reading(status = "blocked")
        assertNull(rosterOf(reconnected, generation = 4).resolve(selected))
        // The same session selected again in the new generation still answers, so the refusal is
        // the generation and not the reading.
        val reselected = requireNotNull(rosterOf(reconnected, generation = 4).select(keyOf(reconnected)))
        assertEquals(4L, reselected.generation)
        assertSame(reconnected, rosterOf(reconnected, generation = 4).resolve(reselected))
        // The generation the selection was recorded in still answers.
        assertSame(published, rosterOf(published, generation = 3).resolve(selected))
    }

    @Test
    fun aKeyTwoReadingsShareSelectsAndResolvesNothing() {
        val listed = reading(status = "working")
        val twice = reading(status = "blocked", seq = 5u)
        val roster = rosterOf(listed, twice, reading(pane = OTHER_PANE), generation = 3)
        assertNull(roster.select(keyOf(listed)))
        assertNull(roster.resolve(RosterSelection(keyOf(listed), generation = 3)))
        // The sessions this projection named once keep their readings.
        val single = requireNotNull(roster.select(keyOf(reading(pane = OTHER_PANE))))
        assertEquals(OTHER_PANE, requireNotNull(roster.resolve(single)).paneId)
    }

    @Test
    fun anAbsentKeySelectsAndResolvesNothing() {
        val roster = rosterOf(reading(), generation = 3)
        // A session this projection named on another connection, in another boot, or under another
        // pane is not this projection's to resolve.
        val absent =
            listOf(
                RosterKey(OTHER_HOST, BOOT, PANE),
                RosterKey(HOST, OTHER_BOOT, PANE),
                RosterKey(HOST, BOOT, OTHER_PANE),
            )
        for ((index, key) in absent.withIndex()) {
            assertNull("absent key $index", roster.select(key))
            assertNull("absent key $index", roster.resolve(RosterSelection(key, generation = 3)))
        }
    }

    @Test
    fun aProjectionWithoutReadingsSelectsAndResolvesNothing() {
        val roster = rosterOf(generation = 3)
        assertNull(roster.select(keyOf(reading())))
        assertNull(roster.resolve(RosterSelection(keyOf(reading()), generation = 3)))
    }

    @Test
    fun neitherTheKeyNorTheSelectionPrintsWhatItNames() {
        val key = keyOf(reading())
        val selected = requireNotNull(rosterOf(reading(), generation = 7).select(key))
        for (text in listOf(key.toString(), selected.toString())) {
            for (part in listOf(HOST, OTHER_HOST, BOOT, PANE, SEPARATOR)) {
                assertTrue(text, part !in text)
            }
        }
        // The generation is not part of the key, so a failure message may still say it.
        assertTrue(selected.toString(), "7" in selected.toString())
    }
}
