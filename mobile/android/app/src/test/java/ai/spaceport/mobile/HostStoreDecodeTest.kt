// ABOUTME: Verifies HostStore skips corrupt saved profile entries without crashing.
// ABOUTME: Keeps valid profiles sorted even when one preference entry is unreadable.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Test

class HostStoreDecodeTest {
    @Test fun skipsCorruptEntriesAndSortsValidProfiles() {
        val zeta = HostProfile("zeta.example", 22, "ops", "main")
        val alpha = HostProfile("alpha.example", 2222, "dev", "work")
        val raw = listOf("corrupt", "zeta", "truncated", "alpha")
        val parsed = HostStore.decodeProfiles(raw) { entry ->
            when (entry) {
                "zeta" -> zeta
                "alpha" -> alpha
                else -> throw IllegalArgumentException("malformed profile JSON: $entry")
            }
        }
        assertEquals(listOf(alpha, zeta), parsed)
    }

    @Test fun returnsEmptyListWhenAllEntriesAreCorrupt() {
        val parsed = HostStore.decodeProfiles(listOf("{bad", "[]")) {
            throw IllegalStateException("corrupt")
        }
        assertEquals(emptyList<HostProfile>(), parsed)
    }
}
