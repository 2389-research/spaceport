// ABOUTME: Asserts the state word Android's agent rows expose to accessibility from synthetic fixtures.
// ABOUTME: Drives the real AgentPicker and PhoneUi.row with no SSH, daemon, saved host or terminal content.
package ai.spaceport.mobile

import android.view.accessibility.AccessibilityNodeInfo
import android.widget.ScrollView
import androidx.test.core.app.ActivityScenario
import org.junit.Assert.*
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import uniffi.spaceport_mobile.MobilePane
import uniffi.spaceport_mobile.MobileTab
import uniffi.spaceport_mobile.MobileView
import uniffi.spaceport_mobile.MobileWorkspace

private const val BOOT = "fixture-boot-1"
private const val SPACE = "fixture-workspace-1"
private const val TAB = "fixture-tab-1"
private const val PANE = "fixture-pane-1"
private const val OBSERVED = 1_750_000_000_000u
private const val STALE_OBSERVED = 1_749_990_000_000u
private const val RTL_NAME = "مراجعة واجهة المستخدم للتحقق من حالات الوكلاء الطويلة جدًا في القائمة"

/** One case of docs/vibes-fixtures/agent-status.json: its view, its row's name and the word the row must say. */
private data class StatusFixture(val id: String, val view: MobileView, val agentName: String?, val stateText: String?)

private fun agentPane(
    status: String,
    name: String?,
    identity: String?,
    seq: ULong?,
    id: String = PANE,
    label: String = name ?: id,
    idleFirst: ULong? = null,
    witnessed: Boolean = false,
) = MobilePane(
    stateChangeSeq = seq,
    agentName = name,
    id = id,
    tabId = TAB,
    label = label,
    status = status,
    idleFirstObservedMs = idleFirst,
    idleOnsetObserved = witnessed,
    terminalTitle = null,
    agentIdentity = identity,
)

/** One workspace and one tab around [panes]. A null [observedAt] means no roster was ever observed. */
// The fixture's views omit version, focused_workspace and focused_tab; a projection needs a
// version, and the picker reads neither focus field to draw a row.
private fun fixtureView(
    status: String,
    panes: List<MobilePane> = emptyList(),
    observedAt: ULong? = OBSERVED,
    focusedPane: String? = panes.firstOrNull()?.id,
    disconnected: Boolean = false,
): MobileView {
    val roster = observedAt != null
    return MobileView(
        version = 1u,
        bootId = BOOT,
        workspaces = if (roster) listOf(MobileWorkspace(SPACE, "Fixture Workspace", status)) else emptyList(),
        tabs = if (roster) listOf(MobileTab(TAB, SPACE, "main", status)) else emptyList(),
        panes = if (roster) panes else emptyList(),
        paneMap = null,
        focusedWorkspace = null,
        focusedTab = null,
        focusedPane = if (roster) focusedPane else null,
        terminal = null,
        inputTarget = null,
        error = null,
        disconnected = disconnected,
        hostChallenge = null,
        goToPending = false,
        goToArrival = null,
        rosterObservedAtMs = observedAt,
    )
}

// Copied from docs/vibes-fixtures/agent-status.json. scripts/test_vibes_fixtures.py reads that file
// and PhoneUi.kt, not this copy, so a change there needs the same change here.
private val fixtures = listOf(
    StatusFixture(
        "working",
        fixtureView("working", listOf(agentPane("working", "Fixture Builder", "claude", 7u))),
        "Fixture Builder",
        "Working",
    ),
    StatusFixture(
        "blocked",
        fixtureView("blocked", listOf(agentPane("blocked", "Fixture Reviewer", "claude", 11u))),
        "Fixture Reviewer",
        "Waiting for you",
    ),
    StatusFixture(
        "done",
        fixtureView("done", listOf(agentPane("done", "Fixture Packager", "codex", 19u))),
        "Fixture Packager",
        "Done",
    ),
    StatusFixture(
        "idle",
        fixtureView(
            "idle",
            listOf(agentPane("idle", "Fixture Scribe", "claude", 23u, idleFirst = 1_749_999_600_000u, witnessed = true)),
        ),
        "Fixture Scribe",
        "Idle",
    ),
    StatusFixture(
        "unknown",
        fixtureView("unknown", listOf(agentPane("unknown", "Fixture Muse", "claude", 2u))),
        "Fixture Muse",
        "Unknown",
    ),
    StatusFixture(
        "stale",
        fixtureView("working", listOf(agentPane("working", "Fixture Builder", "claude", 7u)), observedAt = STALE_OBSERVED),
        "Fixture Builder",
        "Working",
    ),
    StatusFixture(
        "unbranded",
        fixtureView("working", listOf(agentPane("working", "Fixture Handbuilt", "fixture-custom", 31u))),
        "Fixture Handbuilt",
        "Working",
    ),
    StatusFixture(
        "offline",
        fixtureView("", observedAt = null, disconnected = true),
        null,
        null,
    ),
    StatusFixture(
        "missing-state",
        fixtureView(
            "unknown",
            listOf(agentPane("", null, null, null, id = "fixture-pane-2", label = "fixture-pane-2")),
            focusedPane = "fixture-pane-2",
        ),
        null,
        null,
    ),
    StatusFixture(
        "long-right-to-left-name",
        fixtureView("working", listOf(agentPane("working", RTL_NAME, "claude", 41u))),
        RTL_NAME,
        "Working",
    ),
)

/** Every word a row can say about an agent, taken from the fixtures rather than restated here. */
private val stateWords = fixtures.mapNotNull { it.stateText }.distinct()

class AgentRowStateTextTest : LiveMobileUi() {
    private val host = HostProfile("row-fixture.invalid", 22, "pilot", "fixture-rows")
    // U+061C, U+200E, U+200F and the embedding, override and isolate blocks: none may reach a name.
    private val bidiControl = Regex("[\u061C\u200E\u200F\u202A-\u202E\u2066-\u2069]")

    /** Launching MainActivity on a phone with saved hosts would start a real roster refresh. */
    @Before fun requireNoSavedHosts() {
        assumeTrue("Requires an app with no saved hosts", HostStore(instrumentation.targetContext).profiles().isEmpty())
    }

    @Test fun agentsListSpeaksEveryFixturesStateWord() {
        val cases = fixtures.filter { it.stateText != null }
        inPicker { update ->
            for (case in cases) {
                update(case.view)
                val row = shownRow(case.agentName.orEmpty())
                val spoken = strings(row)
                assertTrue("${case.id}: $spoken never says ${case.stateText}", spoken.any { it.contains(case.stateText.orEmpty()) })
                assertNull("${case.id}: the focusable row itself must stay unlabeled", row.text)
                assertNull("${case.id}: the focusable row itself must stay unlabeled", row.contentDescription)
                if (case.id == "blocked") {
                    assertTrue("${case.id}: $spoken borrows the pane map's wording", spoken.none { it.contains("Needs you") })
                }
                if (case.id == "long-right-to-left-name") {
                    assertTrue("The title must read as the fixture's own name: $spoken", spoken.contains(RTL_NAME))
                    assertTrue("Nothing may reorder the spoken name: $spoken", spoken.none { bidiControl.containsMatchIn(it) })
                }
            }
            // The dot is a plain view with no name of its own, so no state may arrive as a description.
            for (word in stateWords) {
                val named = accessibility { it.contentDescription?.toString() == word }
                assertNull("$word must not be a content description", named.firstOrNull())
            }
        }
    }

    @Test fun rowsWithMissingOrMismatchedStatusStateNoWord() {
        // Neither combination can arrive from the daemon: a status arrives with a name, and a pane
        // with no agent carries an empty status. Both are what a stored projection could contain.
        val named = agentPane("", "Fixture Ghost", "claude", 3u)
        val noAgent = agentPane("blocked", null, null, null, id = "fixture-pane-2", label = "fixture-pane-2")
        inPicker { update ->
            update(fixtureView("", listOf(named, noAgent)))
            // The Agents list hides panes without an agent; a search reaches one under Other panes.
            after("the matching shell", { input("fixture") }, { label("fixture-pane-2") != null })
            val ghost = shownRow("Fixture Ghost")
            assertTrue("An empty status invents no word: ${strings(ghost)}", strings(ghost).none { it.statesAWord() })
            assertTrue("The row still names its place: ${strings(ghost)}", strings(ghost).any { it.namesItsPlace() })
            val shell = shownRow("fixture-pane-2")
            assertTrue("A blocked status without a name says no word: ${strings(shell)}", strings(shell).none { it.statesAWord() })
            assertTrue("The row still names its place: ${strings(shell)}", strings(shell).any { it.namesItsPlace() })
        }
    }

    @Test fun browseTabListDrawsAPaneWithoutAnAgent() {
        // The fixture's workspace and tab carry "unknown"; only the pane has no status at all.
        val view = fixtureView(
            "unknown",
            listOf(agentPane("", null, null, null, id = "fixture-pane-2", label = "fixture-pane-2")),
            focusedPane = "fixture-pane-2",
        )
        inPicker(workspaces = true) { update ->
            update(view)
            val space = shownRow("Fixture Workspace")
            assertTrue("A workspace row says no agent state: ${strings(space)}", strings(space).none { it.statesAWord() })
            after("the workspace panes", { click("Fixture Workspace") }, { label("fixture-pane-2") != null })
            val row = shownRow("fixture-pane-2")
            assertTrue("A pane with no agent says no state: ${strings(row)}", strings(row).none { it.statesAWord() })
            assertTrue("The row still names its place: ${strings(row)}", strings(row).any { it.namesItsPlace() })
            assertNotNull("The tab heading must stay drawn", label("main"))
        }
    }

    @Test fun anOfflineRosterDrawsNoAgentRow() {
        val offline = fixtures.first { it.id == "offline" }
        inPicker { update ->
            update(offline.view)
            // The dialog's own Done button says "Done", which is the `done` fixture's state word,
            // so every scan below stays inside the list the picker draws rather than the window.
            val list = pickerList()
            assertNotNull(
                "The Agents list must say it has nothing to show",
                within(list) { it.text?.toString() == "No agents in this session" }.firstOrNull(),
            )
            assertNull("An absent roster draws no row description", within(list) { it.isDetail() }.firstOrNull())
            for (word in stateWords) {
                val stated = within(list) { it.text?.toString()?.contains(word) == true }
                assertNull("An absent roster must not state $word", stated.firstOrNull())
            }
        }
    }

    @Test fun rowsWithNoDetailKeepTheStateWordOrSayNothing() {
        // No caller passes an empty detail today; this is the branch PhoneUi.row takes when it does.
        val branded = AgentRow(
            host = host,
            boot = BOOT,
            workspace = SPACE,
            tab = TAB,
            id = PANE,
            name = "Fixture Ghost",
            title = null,
            spaceLabel = "Fixture Workspace",
            tabLabel = "main",
            paneLabel = "Fixture Ghost",
            status = "blocked",
            seq = 11u,
            firstIdle = null,
            witnessed = false,
            seenAt = OBSERVED.toLong(),
            identity = "claude",
        )
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            settled {
                app.onActivity { activity ->
                    val ui = PhoneUi(activity)
                    val column = ui.column()
                    ui.row(column, "Fixture Ghost", "", "blocked", action = {}, brand = branded)
                    ui.row(column, "fixture-pane-2", "", "working", action = {})
                    activity.setContentView(column)
                }
            }
            // A named row with no detail still says the state, and says only that.
            val named = shownRow("Fixture Ghost")
            assertEquals(listOf("Waiting for you"), details(named).map { it.text?.toString() })
            // A row with neither a name nor a detail has nothing to say about its state.
            val unnamed = shownRow("fixture-pane-2")
            assertTrue("An empty detail draws no description", details(unnamed).isEmpty())
            assertTrue("Nothing states the status: ${strings(unnamed)}", strings(unnamed).none { it.statesAWord() })
        }
    }

    // Shows the real picker over a launched activity and hands the test a way to redraw it.
    // Nothing connects: the synthetic view is the only source, so no host, daemon or saved state is read.
    private fun inPicker(workspaces: Boolean = false, body: (update: (MobileView) -> Unit) -> Unit) {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            var picker: AgentPicker? = null
            var connection: SessionController? = null
            try {
                after("the session picker", {
                    app.onActivity { activity ->
                        val session = SessionController(activity)
                        val open = AgentPicker(activity, session, host, PanePreviews(), AgentCatalog(activity)) {}
                        connection = session
                        picker = open
                        open.show(workspaces)
                    }
                }, { label("This session") != null })
                body { view ->
                    // Main-thread idle can precede the accessibility tree update.
                    val title = if (workspaces) view.workspaces.first().label
                        else view.panes.firstOrNull()?.agentName ?: "No agents in this session"
                    after("the picker row", { app.onActivity { picker?.update(view) } }, { label(title) != null })
                }
            } finally {
                picker?.let { open -> app.onActivity { open.dismiss() } }
                connection?.close()
            }
        }
    }

    /** Runs [action] on the app and waits for the main thread to go idle, so layout has happened too. */
    private fun settled(action: () -> Unit) {
        action()
        instrumentation.waitForIdleSync()
    }

    private fun within(root: AccessibilityNodeInfo?, matches: (AccessibilityNodeInfo) -> Boolean): List<AccessibilityNodeInfo> {
        val found = mutableListOf<AccessibilityNodeInfo>()
        if (root == null) return found
        fun visit(item: AccessibilityNodeInfo) {
            if (matches(item)) found += item
            for (index in 0 until item.childCount) item.getChild(index)?.let { visit(it) }
        }
        visit(root)
        return found
    }

    private fun accessibility(matches: (AccessibilityNodeInfo) -> Boolean) = within(automation.rootInActiveWindow, matches)

    /**
     * The list the picker draws its rows and its empty notice into: the ScrollView it adds below
     * the search box, found by traversal because the picker assigns no view id. The dialog's
     * title, its Agents/Workspaces buttons and its Done button are outside it.
     */
    private fun pickerList(): AccessibilityNodeInfo {
        val lists = accessibility {
            // Android can wrap the dialog's Done button in its own scroll view.
            it.className?.toString() == ScrollView::class.java.name && it.isVisibleToUser &&
                it.viewIdResourceName != "android:id/buttonPanel"
        }
        assertEquals("The picker must draw exactly one list: $lists", 1, lists.size)
        return lists.first()
    }

    /** The `android.R.id.text2` detail line PhoneUi.row gives a row that has one. */
    private fun AccessibilityNodeInfo.isDetail() = viewIdResourceName?.endsWith(":id/text2") == true

    private fun details(row: AccessibilityNodeInfo) = within(row) { it.isDetail() }

    /** The clickable row whose title text reads [title], which is what TalkBack focuses on a drawn row. */
    private fun shownRow(title: String): AccessibilityNodeInfo {
        val titleNode = checkNotNull(within(automation.rootInActiveWindow) { it.text?.toString() == title }.firstOrNull()) {
            "No row titled $title"
        }
        assertTrue("The $title row must be visible", titleNode.isVisibleToUser)
        var ancestor: AccessibilityNodeInfo? = titleNode
        while (ancestor != null && !ancestor.isClickable) ancestor = ancestor.parent
        return checkNotNull(ancestor) { "The $title row must be clickable" }
    }

    /** Every string the row exposes, in tree order: what a screen reader has to work with. */
    private fun strings(root: AccessibilityNodeInfo?): List<String> {
        val found = mutableListOf<String>()
        for (node in within(root) { true }) {
            node.text?.toString()?.let { found.add(it) }
            node.contentDescription?.toString()?.let { found.add(it) }
        }
        return found
    }

    private fun String.statesAWord() = stateWords.any { contains(it) }

    private fun String.namesItsPlace() = contains("Fixture Workspace") && contains("main")
}
