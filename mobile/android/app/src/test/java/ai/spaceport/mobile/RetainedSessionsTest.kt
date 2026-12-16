// ABOUTME: Pins which retained Android session an open retires, before the linked map changes.
// ABOUTME: Covers reuse, 0/1/2 retained hosts, a changing victim and a read-only prediction.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test

class RetainedSessionsTest {
    private val work = "work"
    private val lab = "lab"
    private val spare = "spare"

    @Test fun noRetainedHostLeavesTheFirstOpenUnretired() {
        assertNull(RetainedSessions.evicted(emptyList(), work))
    }

    @Test fun oneRetainedHostLeavesTheSecondOpenUnretired() {
        assertNull(RetainedSessions.evicted(listOf(work), lab))
    }

    @Test fun twoRetainedHostsRetireTheOldestOnAThirdOpen() {
        assertEquals(work, RetainedSessions.evicted(listOf(work, lab), spare))
        assertEquals(lab, RetainedSessions.evicted(listOf(lab, work), spare))
    }

    @Test fun reopeningARetainedHostRetiresNothing() {
        assertNull(RetainedSessions.evicted(listOf(work), work))
        assertNull(RetainedSessions.evicted(listOf(work, lab), work))
        assertNull(RetainedSessions.evicted(listOf(work, lab), lab))
    }

    @Test fun reopeningTheOldestHostMakesTheOtherOneTheNextVictim() {
        // Reopening work moves it to the newest end, so the next third open retires lab.
        assertNull(RetainedSessions.evicted(listOf(work, lab), work))
        assertEquals(lab, RetainedSessions.evicted(listOf(lab, work), spare))
        // Reopening lab back instead leaves work as the oldest.
        assertNull(RetainedSessions.evicted(listOf(lab, work), lab))
        assertEquals(work, RetainedSessions.evicted(listOf(work, lab), spare))
    }

    @Test fun successiveOpensRetireTheLeastRecentlyUsedHost() {
        // Same order MainActivity.open keeps: predict, move the host to the newest end, retire.
        val order = mutableListOf<String>()
        fun open(host: String): String? {
            val victim = RetainedSessions.evicted(order, host)
            order.remove(host)
            order.add(host)
            if (victim != null) order.remove(victim)
            return victim
        }
        assertNull(open(work))
        assertNull(open(lab))
        assertNull(open(work))
        assertEquals(lab, open(spare))
        assertEquals(work, open(lab))
        assertEquals(spare, open(work))
        assertEquals(listOf(lab, work), order)
    }

    @Test fun predictingNeverChangesTheRetainedOrder() {
        val order = mutableListOf(work, lab)
        assertEquals(work, RetainedSessions.evicted(order, spare))
        assertEquals(listOf(work, lab), order)
        assertNull(RetainedSessions.evicted(order, work))
        assertEquals(listOf(work, lab), order)
    }
}
