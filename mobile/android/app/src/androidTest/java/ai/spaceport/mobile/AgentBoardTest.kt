// ABOUTME: Verifies agent priority, scoped marks, and search on an Android device.
// ABOUTME: Runs idle classification through the same native library used by the app.
package ai.spaceport.mobile

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.spaceport_mobile.MobilePane
import uniffi.spaceport_mobile.MobileTab
import uniffi.spaceport_mobile.MobileView
import uniffi.spaceport_mobile.MobileWorkspace

@RunWith(AndroidJUnit4::class)
class AgentBoardTest {
    @Test
    fun reconnectKeepsOnlyTheSameAgentAndSequence() {
        val context = androidx.test.platform.app.InstrumentationRegistry.getInstrumentation().targetContext
        val catalog = AgentCatalog(context)
        val first = agent("Scout", "idle").copy(firstIdle = 1_000u, identity = "pi")
        val later = first.copy(firstIdle = 21_601_000u, seenAt = 21_601_000L)
        catalog.forget(host)
        try {
            catalog.observe(host, listOf(first), first.seenAt)
            catalog.observe(host, listOf(later), later.seenAt)
            val cached = AgentCatalog(context).rows(host).single()
            assertEquals(AgentSection.OLD, AgentBoard.section(cached, null, 0))
            val replacement = later.copy(identity = "codex", seenAt = 21_602_000L)
            catalog.observe(host, listOf(replacement), replacement.seenAt)
            val replaced = AgentCatalog(context).rows(host).single()
            assertEquals(AgentSection.RECENT, AgentBoard.section(replaced, null, 0))
            assertEquals(replacement.firstIdle, replaced.firstIdle)
            val done = replaced.copy(status = "done")
            catalog.observe(host, listOf(done), done.seenAt)
            catalog.mark(done, AgentMark(settled = true))
            assertTrue(catalog.marks[done.key]?.settled == true)
            val other = done.copy(identity = "pi")
            catalog.observe(host, listOf(other), other.seenAt)
            assertNull(catalog.marks[other.key])
            catalog.mark(done, AgentMark(settled = true))
            assertNull(catalog.marks[other.key])
        } finally {
            catalog.forget(host)
        }
    }

    @Test
    fun differentCustomIdentitiesCannotShareAnAge() {
        val context = androidx.test.platform.app.InstrumentationRegistry.getInstrumentation().targetContext
        val catalog = AgentCatalog(context)
        val first = agent("Scout", "idle").copy(firstIdle = 1_000u, identity = "custom_pi")
        val next = first.copy(firstIdle = 21_601_000u, seenAt = 21_601_000L, identity = "custom_codex")
        catalog.forget(host)
        try {
            catalog.observe(host, listOf(first), first.seenAt)
            AgentCatalog(context).observe(host, listOf(next), next.seenAt)
            assertEquals(next.firstIdle, AgentCatalog(context).rows(host).single().firstIdle)
        } finally {
            catalog.forget(host)
        }
    }

    @Test
    fun learningACustomTypePreservesAPinButDoesNotProveIdleContinuity() {
        val context = androidx.test.platform.app.InstrumentationRegistry.getInstrumentation().targetContext
        val catalog = AgentCatalog(context)
        val saved = agent("Scout", "idle").copy(firstIdle = 1_000u)
        val typed = saved.copy(identity = "custom_pi", firstIdle = 21_601_000u, seenAt = 21_601_000L)
        catalog.forget(host)
        try {
            catalog.observe(host, listOf(saved), saved.seenAt)
            catalog.mark(saved, AgentMark(pinned = true))
            val reopened = AgentCatalog(context)
            reopened.observe(host, listOf(typed), typed.seenAt)
            assertEquals(true, reopened.marks[typed.key]?.pinned)
            assertEquals(typed.firstIdle, reopened.rows(host).single().firstIdle)
            reopened.observe(host, listOf(typed.copy(identity = "custom_codex")), typed.seenAt)
            assertNull(reopened.marks[typed.key])
        } finally {
            catalog.forget(host)
        }
    }

    private val host = HostProfile("test.invalid", 22, "tester", "main")

    private fun agent(id: String, status: String, seq: ULong = 1u) =
        AgentRow(
            host,
            "boot",
            "w",
            "t",
            id,
            id,
            "Title $id",
            "Flight",
            "Checklist",
            id,
            status,
            seq,
            null,
            false,
            600000L,
        )

    @Test
    fun persistedIdleAgeUsesOnlyConfirmedRosterObservations() {
        val context =
            androidx.test.platform.app.InstrumentationRegistry.getInstrumentation().targetContext
        val catalog = AgentCatalog(context)
        val view =
            MobileView(
                version = 1u,
                bootId = "boot",
                workspaces = listOf(MobileWorkspace("w", "Work", "idle")),
                tabs = listOf(MobileTab("t", "w", "Tab", "idle")),
                panes = listOf(MobilePane(1u, "Scout", "p", "t", "Pane", "idle", 1_000u, true)),
                paneMap = null,
                focusedWorkspace = "w",
                focusedTab = "t",
                focusedPane = "p",
                terminal = null,
                inputTarget = null,
                error = null,
                disconnected = false,
                hostChallenge = null,
                goToPending = false,
                goToArrival = null,
                rosterObservedAtMs = 3_600_000u,
            )
        catalog.forget(host)
        try {
            catalog.observe(host, view)
            catalog.observe(host, view.copy(rosterObservedAtMs = null))
            val row = AgentCatalog(context).rows(host).single()
            assertEquals(AgentSection.RECENT, AgentBoard.section(row, null, 7_200_000))
            catalog.observe(host, view.copy(rosterObservedAtMs = 3_601_001u))
            val refreshed = AgentCatalog(context).rows(host).single()
            val reconnect = view.copy(
                rosterObservedAtMs = 21_601_000u,
                panes = listOf(view.panes.single().copy(idleFirstObservedMs = 21_601_000u, idleOnsetObserved = false)),
            )
            val live = AgentCatalog(context).liveRows(host, reconnect).single()
            assertEquals(AgentSection.OLD, AgentBoard.section(live, null, 0))
            assertTrue(live.witnessed)
            val unnamed = reconnect.copy(panes = listOf(reconnect.panes.single().copy(agentIdentity = "")))
            assertTrue(AgentCatalog(context).liveRows(host, unnamed).single().witnessed)
            val restarted = catalog.liveRows(host, reconnect.copy(bootId = "next")).single()
            assertEquals(AgentSection.RECENT, AgentBoard.section(restarted, null, 0))
            assertEquals(AgentSection.HOURS, AgentBoard.section(refreshed, null, 7_200_000))
            catalog.observe(host, view.copy(panes = emptyList(), rosterObservedAtMs = 3_601_002u))
            assertTrue(AgentCatalog(context).rows(host).isEmpty())
        } finally {
            catalog.forget(host)
        }
    }

    @Test
    fun firstSeenIdleUsesTheMinimumConfirmedTime() {
        val row = agent("Scout", "idle").copy(firstIdle = 1_000uL, seenAt = 2_208_978L, witnessed = false)
        assertEquals(AgentSection.RECENT, AgentBoard.section(row, null, 0))
        assertEquals(AgentSection.IDLE, AgentBoard.section(row.copy(firstIdle = null), null, 0))
    }

    @Test
    fun idleStartAfterTheLastObservationHasUnknownAge() {
        val agent = agent("Scout", "idle").copy(firstIdle = 600_001u, witnessed = true)
        assertEquals(AgentSection.IDLE, AgentBoard.section(agent, null, 800_000))
        assertEquals(AgentSection.IDLE, AgentBoard.section(agent.copy(firstIdle = 0u), null, 800_000))
    }

    @Test
    fun confirmedQuietAndFinishedReviewAreSeparate() {
        val quiet = agent("overnight", "idle").copy(firstIdle = 100uL, seenAt = 86_400_100L)
        assertEquals(AgentSection.QUIET, AgentBoard.section(quiet, null, Long.MAX_VALUE))
        assertEquals(AgentSection.OLD, AgentBoard.section(quiet.copy(seenAt = requireNotNull(quiet.seenAt) - 1), null, Long.MAX_VALUE))
        val done = agent("result", "done")
        assertEquals(AgentSection.FINISHED, AgentBoard.section(done, null, 100))
        val settled = AgentMark(settled = true)
        assertEquals(AgentSection.QUIET, AgentBoard.section(done, settled, 100))
        assertEquals(AgentMark(), settled.current("working", 101))
        assertEquals(AgentMark(), settled.current("blocked", 101))
    }

    @Test
    fun homeUsesStatusThenSequenceAndSearchSpansTitleAndLocation() {
        val rows =
            listOf(
                agent("Old", "idle", 1u),
                agent("Runner", "working"),
                agent("New", "idle", 3u),
                agent("Review", "blocked"),
            )
        assertEquals(
            listOf("Review", "Runner", "New", "Old"),
            AgentBoard.groups(rows, 700000, "").values.flatten().map { it.id },
        )
        assertEquals(listOf("Review"), AgentBoard.search(rows, "flight review").map { it.id })
    }

    @Test
    fun unknownIdleTimesUseDaemonSequenceEvenWhenFirstSeenInADifferentOrder() {
        val older = agent("Older", "idle", 1u).copy(firstIdle = 590000u)
        val newer = agent("Newer", "idle", 5u).copy(firstIdle = 580000u)
        assertEquals(
            listOf(newer, older),
            AgentBoard.groups(listOf(older, newer), 700000, "").values.flatten(),
        )
    }

    @Test
    fun savedMarksSurviveRestartAndDoNotFollowAReusedPane() {
        val context =
            androidx.test.platform.app.InstrumentationRegistry.getInstrumentation().targetContext
        val catalog = AgentCatalog(context)
        catalog.forget(host)
        try {
            val row = agent("Scout", "idle")
            catalog.observe(host, listOf(row), row.seenAt)
            catalog.mark(row, AgentMark(pinned = true))
            val restored = AgentCatalog(context)
            assertEquals(listOf(row), restored.rows(host))
            assertEquals(true, restored.marks[row.key]?.pinned)
            restored.observe(host, listOf(row.copy(boot = "new-boot")), 700000)
            assertFalse(restored.marks.containsKey(row.key))
        } finally {
            catalog.forget(host)
        }
    }

    @Test
    fun savingAnOlderOrUndatedFrameKeepsTheLastObservedRoster() {
        val context = androidx.test.platform.app.InstrumentationRegistry.getInstrumentation().targetContext
        val catalog = AgentCatalog(context)
        catalog.forget(host)
        try {
            val row = agent("Scout", "working")
            catalog.observe(host, listOf(row), row.seenAt)
            catalog.observe(host, emptyList(), null)
            catalog.observe(host, emptyList(), 599999)
            assertEquals(listOf(row), AgentCatalog(context).rows(host))
            catalog.observe(host, emptyList(), 700000)
            val restored = AgentCatalog(context)
            assertTrue(restored.rows(host).isEmpty())
            assertEquals(700000L, restored.observedAt(host))
        } finally {
            catalog.forget(host)
        }
    }

    @Test
    fun snoozeWakesForNewWorkOrDeadlineAndRetainsPin() {
        val old = agent("Scout", "idle")
        val mark = AgentMark(true, 900000L, "idle")
        assertEquals(AgentSection.SNOOZED, AgentBoard.section(old, mark, 800000))
        assertEquals(AgentSection.PINNED, AgentBoard.section(old, mark, 900000))
        assertEquals(
            AgentSection.PINNED,
            AgentBoard.section(old.copy(status = "blocked"), mark, 800000),
        )
        assertNotEquals(old.key, old.copy(boot = "replacement").key)
    }
}
