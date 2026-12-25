// ABOUTME: Exercises the Home search field and the live picker on an Android device.
// ABOUTME: Checks section headings while filtering saved agents and live terminal panes.
package ai.spaceport.mobile

import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.TextView
import androidx.test.core.app.ActivityScenario
import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.MobilePane
import uniffi.spaceport_mobile.MobileTab
import uniffi.spaceport_mobile.MobileView
import uniffi.spaceport_mobile.MobileWorkspace

class AgentListSearchTest : LiveMobileUi() {
    private val host = HostProfile("search-fixture.invalid", 22, "pilot", "launch")

    private val view = MobileView(
        version = 1u, bootId = "boot",
        workspaces = listOf(MobileWorkspace("w", "Flight", "working")),
        tabs = listOf(MobileTab("t", "w", "Checklist", "working")),
        panes = listOf(
            MobilePane(2u, "Agent A", "p1", "t", "Review ready", "blocked"),
            MobilePane(1u, "Agent B", "p2", "t", "Retired task", "idle", 1_000u, true),
            MobilePane(0u, null, "p3", "t", "Shell", "idle"),
        ),
        paneMap = null, focusedWorkspace = "w", focusedTab = "t", focusedPane = "p1",
        terminal = null, inputTarget = null, error = null, disconnected = false,
        hostChallenge = null, goToPending = false, goToArrival = null, rosterObservedAtMs = 7_201_000u,
    )

    private fun widgets(root: View): List<TextView> = when (root) {
        is TextView -> listOf(root)
        is ViewGroup -> (0 until root.childCount).flatMap { widgets(root.getChildAt(it)) }
        else -> emptyList()
    }

    @Test fun homeFiltersAcrossHostsAndSessionsWithoutLosingSearchFocusOrIdleHeadings() {
        val store = HostStore(instrumentation.targetContext)
        val catalog = AgentCatalog(instrumentation.targetContext)
        require(host !in store.profiles())
        val oldName = store.name(host.account)
        store.save(host)
        store.rename(host.account, "Lunar Base")
        catalog.observe(host, view)
        try {
            ActivityScenario.launch(MainActivity::class.java).use { app ->
                app.onActivity { activity ->
                    fun controls() = widgets(activity.window.decorView)
                    fun labels() = controls().map { it.text.toString() }
                    assertTrue("Home needs a visible search field", controls().any { it is EditText })
                    val field = controls().filterIsInstance<EditText>().single()
                    assertTrue(field.requestFocus())
                    field.setText("lunar launch retired")
                    assertTrue(field.hasFocus())
                    assertTrue(labels().containsAll(listOf("All sessions", "Idle · 1–5 hours", "Agent B")))
                    assertFalse(labels().contains("Waiting for you"))
                    field.setText("search-fixture flight")
                    assertTrue(labels().contains("Waiting for you"))
                    field.setText("no-such-agent")
                    assertTrue(labels().contains("No matching agents"))
                    field.setText("")
                    assertTrue(labels().contains("Agent A"))
                }
            }
        } finally {
            catalog.forget(host)
            store.rename(host.account, oldName.orEmpty())
            store.remove(host)
            flushFixturePreferences()
        }
    }

    @Test fun pickerRestoresOnlyTheUnchangedIdlePaneAfterReconnect() {
        val context = instrumentation.targetContext
        val catalog = AgentCatalog(context)
        val old = view.panes[1]
        val current = old.copy(idleFirstObservedMs = 21_601_000u, idleOnsetObserved = false)
        val reconnected = view.copy(panes = listOf(current), rosterObservedAtMs = 21_601_000u)
        catalog.observe(host, view)
        try {
            ActivityScenario.launch(MainActivity::class.java).use { app ->
                lateinit var picker: AgentPicker
                lateinit var session: SessionController
                try {
                    after("the saved idle group", {
                        app.onActivity { activity ->
                            session = SessionController(activity)
                            picker = AgentPicker(activity, session, host, PanePreviews(), AgentCatalog(activity)) {}
                            picker.show()
                            picker.update(reconnected)
                        }
                    }, { label("Idle · 5+ hours") != null && label("Agent B") != null })
                    after("the replacement agent", {
                        app.onActivity {
                            picker.update(reconnected.copy(panes = listOf(current.copy(agentIdentity = "codex"))))
                        }
                    }, { label("Idle · under 1 hour") != null && label("Idle · 5+ hours") == null })
                    assertNotNull(label("Agent B"))
                } finally {
                    app.onActivity { picker.dismiss(); session.close() }
                }
            }
        } finally {
            catalog.forget(host)
            flushFixturePreferences()
        }
    }

    @Test fun pickerKeepsHeadingsAndShellDestinationsWhenSearching() {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            lateinit var picker: AgentPicker
            lateinit var connection: SessionController
            try {
                after("scoped picker", {
                    app.onActivity { activity ->
                        connection = SessionController(activity)
                        picker = AgentPicker(activity, connection, host, PanePreviews(), AgentCatalog(activity)) {}
                        picker.show()
                        picker.update(view)
                    }
                }, { label("This session") != null && label("Waiting for you") != null })
                assertNotNull(label("Waiting for you"))
                after("matching agents and shells", { input("flight") }, { label("Other panes") != null })
                assertNotNull(label("Idle · 1–5 hours"))
                assertNotNull(label("Other panes"))
                assertNotNull(label("Shell"))
                after("matching idle group", { input("retired") }, {
                    label("Idle · 1–5 hours") != null && label("Waiting for you") == null
                })
                assertNotNull(label("Idle · 1–5 hours"))
                assertNull(label("Waiting for you"))
            } finally {
                app.onActivity { picker.dismiss(); connection.close() }
            }
        }
    }
}
