// ABOUTME: Verifies that identical pane IDs on different hosts stay separate in Home search.
// ABOUTME: Checks search scope and stable status headings when a query matches more than one agent.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class AgentSearchTest {
    private val primary = HostProfile("alpha.invalid", 22, "pilot", "flight")
    private val waiting = AgentRow(
        primary, "boot", "w", "t", "same", "Scout", "Launch", "Station", "Ops", "Panel",
        "blocked", 1u, null, false, 1000L,
    )
    private val working = waiting.copy(
        host = primary.copy(hostname = "beta.invalid", session = "operations"), name = "Launch",
        status = "working",
    )

    @Test fun homeCanMatchTheSamePaneAcrossDifferentSavedHosts() {
        val names = mapOf(primary.account to "Lúnar")
        val both = listOf(working, waiting)
        assertEquals(listOf(waiting), AgentBoard.groups(both, 1000, "lunar flight scout", hostNames = names).values.flatten())
        assertEquals(listOf(working), AgentBoard.groups(both, 1000, "beta operations launch", hostNames = names).values.flatten())
        assertTrue(AgentBoard.groups(listOf(waiting), 1000, "lunar").isEmpty())
    }

    @Test fun relevanceKeepsTheStatusHeadingsInAttentionOrder() {
        val shell = waiting.copy(name = null)
        val groups = AgentBoard.groups(listOf(working, shell, waiting), 1000, "launch")
        assertEquals(listOf(AgentSection.WAITING, AgentSection.WORKING), groups.keys.toList())
        assertEquals(listOf(waiting, working), groups.values.flatten())
    }
}
