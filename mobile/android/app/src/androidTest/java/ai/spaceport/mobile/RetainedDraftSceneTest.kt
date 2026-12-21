// ABOUTME: Stages two retained sessions and one unsent draft from real Android views with no SSH.
// ABOUTME: Pins Home's retained label, Compose's destination, Back's question and Disconnect's own.
package ai.spaceport.mobile

import android.app.Activity
import android.graphics.Bitmap
import android.graphics.Canvas
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import androidx.lifecycle.ViewModelProvider
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget
import uniffi.spaceport_mobile.MobilePane
import uniffi.spaceport_mobile.MobileTab
import uniffi.spaceport_mobile.MobileView
import uniffi.spaceport_mobile.MobileWorkspace

private const val FIXTURE_HOST = "draft-fixture.invalid"
private const val FIXTURE_USER = "pilot"
private const val RETAINED_SESSION = "fixture-draft"
private const val OTHER_SESSION = "fixture-other"
private const val BOOT = "fixture-boot-1"
private const val SPACE = "fixture-workspace-1"
private const val TAB = "fixture-tab-1"
private const val PANE = "fixture-pane-1"
private const val SPACE_LABEL = "Fixture Workspace"
private const val TAB_LABEL = "main"
private const val PANE_LABEL = "Fixture Shell"
private const val OBSERVED = 1_750_000_000_000u
private const val DRAFT_TEXT = "Fixture draft for the retained pane"
private const val OTHER_TEXT = "Fixture draft for the other session"

/** The opt-in run argument that saves the retained Home row's own pixels, and the file it writes. */
private const val CAPTURE_RETAINED_HOME = "captureRetainedHome"
private const val CAPTURE_RETAINED_HOME_FILE = "fixture-retained-home-row.png"
private const val CAPTURE_DISCONNECT = "captureDisconnect"

/** A clickable Home row: its detail line, where the retained label is drawn, and the row itself. */
private class HomeRow(val detail: String, val view: View)

private val RETAINED = HostProfile(FIXTURE_HOST, 22, FIXTURE_USER, RETAINED_SESSION)
private val OTHER = HostProfile(FIXTURE_HOST, 22, FIXTURE_USER, OTHER_SESSION)
private val OPENING = HostProfile(FIXTURE_HOST, 22, FIXTURE_USER, "fixture-open")
private val RENAMED = HostProfile(FIXTURE_HOST, 22, FIXTURE_USER, "fixture-renamed")
private const val EVICTION_TITLE = "Discard the least recently used session’s draft?"
private const val RENAME_TITLE = "Save the rename and discard a draft?"

/** The pane the fixture view offers for input; nothing behind it accepts a write. */
private val TARGET = InputTarget(3u, BOOT, PANE, null, 7u)

/** The name Compose must print after "To" for [TARGET]: the place, read from the fixture parts. */
private val DESTINATION = listOf(SPACE_LABEL, TAB_LABEL, PANE_LABEL).joinToString(" › ")

/** The title Remove session asks under, worded the way the production question words it. */
private fun removeSessionTitle(session: HostProfile) = "Remove ${session.session} and discard its draft?"

// One workspace, one tab and one shell pane, with no terminal contents: the view a synthetic
// SessionController can hand Compose or the picker without any daemon or login behind it.
private fun fixtureView() = MobileView(
    version = 1u,
    bootId = BOOT,
    workspaces = listOf(MobileWorkspace(SPACE, SPACE_LABEL, "working")),
    tabs = listOf(MobileTab(TAB, SPACE, TAB_LABEL, "working")),
    panes = listOf(
        MobilePane(
            stateChangeSeq = 7u,
            agentName = null,
            id = PANE,
            tabId = TAB,
            label = PANE_LABEL,
            status = "working",
            idleFirstObservedMs = null,
            idleOnsetObserved = false,
            terminalTitle = null,
            agentIdentity = null,
        ),
    ),
    paneMap = null,
    focusedWorkspace = SPACE,
    focusedTab = TAB,
    focusedPane = PANE,
    terminal = null,
    inputTarget = TARGET,
    error = null,
    disconnected = false,
    hostChallenge = null,
    goToPending = false,
    goToArrival = null,
    rosterObservedAtMs = OBSERVED,
)

/**
 * The offline scene #739 is guarded against, built from the app's own views.
 *
 * Nothing here opens a session: no SSH login, no daemon, no command and no saved credential. The
 * two retained sessions are plain [SessionController]s, the only thing `MainActivity.open` puts in
 * the retained map, and the drafts live in those controllers exactly as they do after Compose. One
 * gap is left that only a production seam could close: `SessionController.phase` is private, so a
 * staged controller stays [ConnectionPhase.Disconnected] and cannot draw the terminal toolbar. Home
 * draws its retained label from the map itself, which is what this scene captures. A run that
 * passes `captureRetainedHome` also saves that row's own pixels to app-private test files
 * (`cacheDir/fixture-retained-home-row.png`), so the artifact holds the retained component and no
 * other part of the screen.
 */
class RetainedDraftSceneTest : LiveMobileUi() {
    private val staged = mutableListOf<HostProfile>()

    /** Only run on a fresh disposable installation explicitly reserved for this fixture. */
    @Before fun requireNoSavedHosts() {
        assumeTrue(InstrumentationRegistry.getArguments().getString("disposableDraftScene") == "true")
        assumeTrue("Requires an app with no saved hosts", HostStore(instrumentation.targetContext).profiles().isEmpty())
    }

    @After fun forgetFixtureHosts() {
        if (staged.isEmpty()) return
        val context = instrumentation.targetContext
        val store = HostStore(context)
        val catalog = AgentCatalog(context)
        for (host in staged) {
            store.remove(host)
            catalog.forget(host)
        }
        flushFixturePreferences()
    }

    @Test fun homeDrawsARetainedSessionFromItsMapEntry() {
        val store = HostStore(instrumentation.targetContext)
        for (host in listOf(RETAINED, OTHER)) {
            store.save(host)
            staged.add(host)
        }
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            lateinit var retained: SessionController
            settled {
                app.onActivity { activity ->
                    retained = SessionController(activity)
                    // open() records a retained session by putting its controller in this map.
                    ViewModelProvider(activity)[RetainedPhone::class.java].sessions[RETAINED] = retained
                    retained.draft.present(TARGET, DESTINATION)
                    retained.draft.note = DRAFT_TEXT
                }
            }
            // Home draws its retained label while it renders, so the scene needs one fresh render.
            app.recreate()
            instrumentation.waitForIdleSync()
            var captured: Bitmap? = null
            app.onActivity { activity ->
                val rows = homeRows(activity)
                assertEquals(
                    "Home names a retained session from its map entry",
                    "Connected",
                    rows[RETAINED_SESSION]?.detail,
                )
                assertEquals(
                    "A session that was never opened keeps its saved label",
                    "Saved session",
                    rows[OTHER_SESSION]?.detail,
                )
                // The capture draws this row alone, so nothing else on screen reaches its pixels.
                if (InstrumentationRegistry.getArguments().getString(CAPTURE_RETAINED_HOME) == "true") {
                    captured = rowPixels(
                        requireNotNull(rows[RETAINED_SESSION]) {
                            "Home must draw the retained session $RETAINED_SESSION"
                        }.view,
                    )
                }
            }
            // Encoding leaves the main thread, and only a run that asked for the capture gets a file.
            captured?.let(::saveRowPixels)
            // Retention is the ViewModel's, so recreation keeps the same controller and its draft.
            app.onActivity { activity ->
                val phone = ViewModelProvider(activity)[RetainedPhone::class.java]
                assertSame("The retained controller must survive recreation", retained, phone.sessions[RETAINED])
                assertEquals(DRAFT_TEXT, phone.sessions.getValue(RETAINED).draft.note)
                assertEquals("No SSH connection was opened", ConnectionPhase.Disconnected, retained.phase)
            }
        }
    }

    @Test fun composeShowsOnlyTheDraftOfTheSessionItWasOpenedFor() {
        val executor: ExecutorService = Executors.newSingleThreadExecutor()
        try {
            ActivityScenario.launch(MainActivity::class.java).use { app ->
                lateinit var retained: SessionController
                lateinit var other: SessionController
                var composer: TerminalDraftDialog? = null
                try {
                    settled {
                        app.onActivity { activity ->
                            val phone = ViewModelProvider(activity)[RetainedPhone::class.java]
                            retained = SessionController(activity)
                            other = SessionController(activity)
                            phone.sessions[RETAINED] = retained
                            phone.sessions[OTHER] = other
                            other.draft.present(TARGET, DESTINATION)
                            other.draft.note = OTHER_TEXT
                            composer = TerminalDraftDialog(activity, retained, executor) {}
                            composer?.show(fixtureView(), TARGET)
                        }
                    }
                    assertNotNull("Compose must open", label("Compose"))
                    // The sheet names the pane the draft belongs to, not the session it was retargeted to.
                    assertNotNull(
                        "Compose must name the draft's pane",
                        label(instrumentation.targetContext.getString(R.string.terminal_compose_to, DESTINATION)),
                    )
                    assertNull(
                        "A draft already aimed at the open pane needs no retarget",
                        label(instrumentation.targetContext.getString(R.string.terminal_use_selected)),
                    )
                    // Typing reaches this session's draft, and no other session's draft is drawn.
                    input(DRAFT_TEXT, "Message")
                    assertNotNull("Compose must show the text the operator typed", label(DRAFT_TEXT))
                    assertNull("Another retained session's draft must not appear", label(OTHER_TEXT))
                    assertNotNull("The draft is sendable to its own pane", actionable("Send"))
                    app.onActivity {
                        assertEquals(DRAFT_TEXT, retained.draft.note)
                        assertEquals(OTHER_TEXT, other.draft.note)
                        assertNull("No live session accepts a send", retained.sessionFor(TARGET))
                        assertEquals("Compose opened no SSH connection", ConnectionPhase.Disconnected, retained.phase)
                    }
                } finally {
                    composer?.let { open -> settled { app.onActivity { open.dispose() } } }
                }
            }
        } finally {
            executor.shutdownNow()
        }
    }

    /** Home's close question drawn from a retained draft, with Cancel leaving the session intact. */
    @Test fun homeCloseAsksBeforeLeavingADraftBehind() {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            lateinit var phone: RetainedPhone
            var left = false
            lateinit var ask: DraftLossAsk
            try {
                settled {
                    app.onActivity { activity ->
                        phone = ViewModelProvider(activity)[RetainedPhone::class.java]
                        ask = DraftLossAsk(activity) { phone.sessions[it]?.draft }
                        val retained = SessionController(activity)
                        phone.sessions[RETAINED] = retained
                        retained.draft.present(TARGET, DESTINATION)
                        retained.draft.note = DRAFT_TEXT
                    }
                }
                assertNull("No question exists before Home asks", label(DraftLossQuestion.DISCARD_TITLE))
                saveScreenIfAsked("fixture-home-close-before.png")
                var showing = false
                settled {
                    app.onActivity { activity ->
                        showing = ask.showHomeClose(activity, phone, RETAINED) { left = true }
                    }
                }
                assertTrue("Leaving a session with an unsent draft must ask", showing)
                assertNotNull("The Home close question is shown", label(DraftLossQuestion.DISCARD_TITLE))
                assertNotNull("The default answer must be offered", actionable(DraftLossQuestion.CANCEL))
                assertNotNull("The destructive answer must be named", actionable(DraftLossQuestion.HOME_CLOSE_CONFIRM))
                saveScreenIfAsked("fixture-home-close-shown.png")
                after("Home close's default answer", { click(DraftLossQuestion.CANCEL) }, { label(DraftLossQuestion.DISCARD_TITLE) == null })
                assertNull("Cancel must close the question", label(DraftLossQuestion.DISCARD_TITLE))
                saveScreenIfAsked("fixture-home-close-cancelled.png")
                app.onActivity {
                    assertFalse("Cancel must not leave Home", left)
                    assertFalse("Cancel must leave no question", ask.showing)
                    assertEquals(DRAFT_TEXT, phone.sessions.getValue(RETAINED).draft.note)
                    assertEquals(ConnectionPhase.Disconnected, phone.sessions.getValue(RETAINED).phase)
                }
            } finally {
                settled { ask.dismiss() }
            }
        }
    }

    /** Removing a host asks once over the whole batch of drafts it would discard. */
    @Test fun removeHostAsksBeforeDiscardingEveryRetainedDraft() {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            lateinit var phone: RetainedPhone
            lateinit var ask: DraftLossAsk
            lateinit var group: HostGroup
            lateinit var title: String
            var forgot = false
            try {
                settled {
                    app.onActivity { activity ->
                        phone = ViewModelProvider(activity)[RetainedPhone::class.java]
                        for (host in listOf(RETAINED, OTHER)) {
                            activity.hosts.save(host)
                            staged.add(host)
                            val retained = SessionController(activity)
                            phone.sessions[host] = retained
                            retained.draft.present(TARGET, DESTINATION)
                            retained.draft.note = if (host == RETAINED) DRAFT_TEXT else OTHER_TEXT
                        }
                        ask = DraftLossAsk(activity) { phone.sessions[it]?.draft }
                        group = HostGroup.of(activity.hosts.profiles()).single()
                        title = "Remove ${activity.hostName(group)} and discard 2 drafts?"
                    }
                }
                assertNull("No question exists before Remove host asks", label(title))
                saveScreenIfAsked("fixture-remove-host-before.png")
                var showing = false
                settled {
                    app.onActivity { activity ->
                        showing = ask.showRemoveHost(activity, PhoneUi(activity), group) { forgot = true }
                    }
                }
                assertTrue("Removing a host with two drafts must ask", showing)
                assertNotNull("The host question lists both drafts", label(title))
                assertNotNull("The default answer must be offered", actionable(DraftLossQuestion.CANCEL))
                assertNotNull("The destructive answer must be named", actionable(DraftLossQuestion.REMOVE_CONFIRM))
                saveScreenIfAsked("fixture-remove-host-shown.png")
                after("Remove host's default answer", { click(DraftLossQuestion.CANCEL) }, { label(title) == null })
                assertNull("Cancel must close the host question", label(title))
                saveScreenIfAsked("fixture-remove-host-cancelled.png")
                app.onActivity { activity ->
                    assertFalse("Cancel must not remove the host", forgot)
                    assertFalse("Cancel must leave no question", ask.showing)
                    assertEquals(DRAFT_TEXT, phone.sessions.getValue(RETAINED).draft.note)
                    assertEquals(OTHER_TEXT, phone.sessions.getValue(OTHER).draft.note)
                    assertTrue("Both saved sessions stay", RETAINED in activity.hosts.profiles() && OTHER in activity.hosts.profiles())
                }
            } finally {
                settled { ask.dismiss() }
            }
        }
    }

    /** Renaming one saved session asks before the older draft is discarded. */
    @Test fun renameAsksBeforeDiscardingTheRetainedDraft() {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            lateinit var phone: RetainedPhone
            lateinit var ask: DraftLossAsk
            var saved = false
            try {
                settled {
                    app.onActivity { activity ->
                        phone = ViewModelProvider(activity)[RetainedPhone::class.java]
                        activity.hosts.save(RETAINED)
                        staged.add(RETAINED)
                        val retained = SessionController(activity)
                        phone.sessions[RETAINED] = retained
                        retained.draft.present(TARGET, DESTINATION)
                        retained.draft.note = DRAFT_TEXT
                        ask = DraftLossAsk(activity) { phone.sessions[it]?.draft }
                    }
                }
                assertNull("No question exists before the rename", label(RENAME_TITLE))
                saveScreenIfAsked("fixture-rename-before.png")
                var showing = false
                settled {
                    app.onActivity { activity ->
                        showing = ask.showRename(activity, RETAINED, RENAMED) { saved = true }
                    }
                }
                assertTrue("Renaming a session with an unsent draft must ask", showing)
                assertNotNull("The rename question is shown", label(RENAME_TITLE))
                assertNotNull("The default answer must be offered", actionable("Cancel"))
                assertNotNull("The destructive answer must be named", actionable("Save and Discard"))
                saveScreenIfAsked("fixture-rename-shown.png")
                after("Rename's default answer", { click("Cancel") }, { label(RENAME_TITLE) == null })
                assertNull("Cancel must close the question", label(RENAME_TITLE))
                saveScreenIfAsked("fixture-rename-cancelled.png")
                app.onActivity { activity ->
                    assertFalse("Cancel must not save the rename", saved)
                    assertFalse("Cancel must leave no question", ask.showing)
                    assertEquals(DRAFT_TEXT, phone.sessions.getValue(RETAINED).draft.note)
                    assertTrue("The older session stays saved", RETAINED in activity.hosts.profiles())
                    assertFalse("The new name is not saved", RENAMED in activity.hosts.profiles())
                }
            } finally {
                settled { ask.dismiss() }
            }
        }
    }

    /** Removing one saved session asks before it discards the retained draft. */
    @Test fun removeSessionAsksBeforeDiscardingTheRetainedDraft() {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            lateinit var phone: RetainedPhone
            lateinit var ask: DraftLossAsk
            var forgot = false
            try {
                settled {
                    app.onActivity { activity ->
                        phone = ViewModelProvider(activity)[RetainedPhone::class.java]
                        activity.hosts.save(RETAINED)
                        staged.add(RETAINED)
                        val retained = SessionController(activity)
                        phone.sessions[RETAINED] = retained
                        retained.draft.present(TARGET, DESTINATION)
                        retained.draft.note = DRAFT_TEXT
                        ask = DraftLossAsk(activity) { phone.sessions[it]?.draft }
                    }
                }
                assertNull("No question exists before Remove asks", label(removeSessionTitle(RETAINED)))
                saveScreenIfAsked("fixture-remove-session-before.png")
                var showing = false
                settled {
                    app.onActivity { activity ->
                        showing = ask.showRemove(activity, RETAINED) { forgot = true }
                    }
                }
                assertTrue("Removing a session with an unsent draft must ask", showing)
                assertNotNull("The question names the session and draft", label(removeSessionTitle(RETAINED)))
                assertNotNull("The default answer must be offered", actionable(DraftLossQuestion.CANCEL))
                assertNotNull("The destructive answer must be named", actionable(DraftLossQuestion.REMOVE_CONFIRM))
                saveScreenIfAsked("fixture-remove-session-shown.png")
                after("Remove session's default answer", { click(DraftLossQuestion.CANCEL) }, {
                    label(removeSessionTitle(RETAINED)) == null
                })
                assertNull("Cancel must close the question", label(removeSessionTitle(RETAINED)))
                saveScreenIfAsked("fixture-remove-session-cancelled.png")
                app.onActivity { activity ->
                    assertFalse("Cancel must not remove the session", forgot)
                    assertFalse("Cancel must leave no question", ask.showing)
                    assertEquals(DRAFT_TEXT, phone.sessions.getValue(RETAINED).draft.note)
                    assertTrue("The saved session stays in the catalog", RETAINED in activity.hosts.profiles())
                }
            } finally {
                settled { ask.dismiss() }
            }
        }
    }

    /** The capacity question drawn from two retained drafts, with Cancel leaving both untouched. */
    @Test fun evictionAsksBeforeOpeningPastTheRetainedCapacity() {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            lateinit var phone: RetainedPhone
            var opened = false
            lateinit var ask: DraftLossAsk
            try {
                settled {
                    app.onActivity { activity ->
                        phone = ViewModelProvider(activity)[RetainedPhone::class.java]
                        ask = DraftLossAsk(activity) { phone.sessions[it]?.draft }
                        for ((host, text) in listOf(RETAINED to DRAFT_TEXT, OTHER to OTHER_TEXT)) {
                            val retained = SessionController(activity)
                            phone.sessions[host] = retained
                            retained.draft.present(TARGET, DESTINATION)
                            retained.draft.note = text
                        }
                    }
                }
                assertNull("No question exists before the open asks", label(EVICTION_TITLE))
                saveScreenIfAsked("fixture-eviction-before.png")
                var showing = false
                settled {
                    app.onActivity { activity ->
                        showing = ask.showOpen(activity, PhoneUi(activity), phone, OPENING) { opened = true }
                    }
                }
                assertTrue("Opening a third session with a retained draft must ask", showing)
                assertNotNull("The question names the least recently used draft", label(EVICTION_TITLE))
                assertNotNull("The default answer must be offered", actionable("Cancel"))
                assertNotNull("The destructive answer must be named", actionable("Open and Discard"))
                saveScreenIfAsked("fixture-eviction-shown.png")
                after("Eviction's default answer", { click("Cancel") }, { label(EVICTION_TITLE) == null })
                assertNull("Cancel must close the question", label(EVICTION_TITLE))
                saveScreenIfAsked("fixture-eviction-cancelled.png")
                app.onActivity {
                    assertFalse("Cancel must not open the session", opened)
                    assertFalse("Cancel must leave no question", ask.showing)
                    assertEquals(DRAFT_TEXT, phone.sessions.getValue(RETAINED).draft.note)
                    assertEquals(OTHER_TEXT, phone.sessions.getValue(OTHER).draft.note)
                    assertEquals(ConnectionPhase.Disconnected, phone.sessions.getValue(RETAINED).phase)
                    assertEquals(ConnectionPhase.Disconnected, phone.sessions.getValue(OTHER).phase)
                }
            } finally {
                settled { ask.dismiss() }
            }
        }
    }

    /**
     * Disconnect's production question, drawn before it would discard the retained draft.
     *
     * The dialog is the one `MainActivity` builds into its Disconnect item and reads the retained
     * map for drafts the same way; only the disconnect that follows a confirmed answer is replaced
     * by a flag, so a confirmed answer here would close nothing. Nothing is asked until the moment
     * Disconnect would act, and the default answer writes nothing.
     */
    @Test fun disconnectAsksBeforeItDiscardsTheRetainedDraft() {
        ActivityScenario.launch(MainActivity::class.java).use { app ->
            lateinit var phone: RetainedPhone
            var disconnected = false
            var ask: DraftLossAsk? = null
            try {
                settled {
                    app.onActivity { activity ->
                        phone = ViewModelProvider(activity)[RetainedPhone::class.java]
                        val retained = SessionController(activity)
                        phone.sessions[RETAINED] = retained
                        retained.draft.present(TARGET, DESTINATION)
                        retained.draft.note = DRAFT_TEXT
                        ask = DraftLossAsk(activity) { phone.sessions[it]?.draft }
                    }
                }
                // Before Disconnect asks, no question is on screen and the draft is untouched.
                assertNull("No question exists before Disconnect asks", label(DraftLossQuestion.DISCARD_TITLE))
                assertFalse("Nothing is discarded before the question", disconnected)
                saveScreenIfAsked("fixture-disconnect-before.png")
                app.onActivity {
                    val draft = phone.sessions.getValue(RETAINED).draft
                    assertEquals("The draft is unsent and still owned by its session", DRAFT_TEXT, draft.note)
                    assertEquals(DESTINATION, draft.label)
                }

                settled { app.onActivity { activity -> requireNotNull(ask).showDisconnect(activity, RETAINED) { disconnected = true } } }
                // Shown: the app's own dialog names the session, the pane and the draft it would end.
                assertNotNull("Disconnect must ask before it discards an unsent draft", label(DraftLossQuestion.DISCARD_TITLE))
                assertNotNull("The default answer must be offered", actionable(DraftLossQuestion.CANCEL))
                assertNotNull(
                    "The destructive answer must be named for what it does",
                    actionable(DraftLossQuestion.DISCONNECT_CONFIRM),
                )
                var question = ""
                app.onActivity {
                    val step = DraftLossDisconnect.preflight(RETAINED) { phone.sessions[it]?.draft }
                    val asked = requireNotNull(step as? DisconnectStep.Ask) {
                        "Disconnect must ask about this draft"
                    }
                    question = DraftLossQuestion.of(
                        asked.approval,
                        labelOf = { asked.label },
                        askedAgain = asked.reasked,
                    ).message
                }
                assertNotNull(
                    "The question must name the draft Disconnect would discard",
                    label(question),
                )
                saveScreenIfAsked("fixture-disconnect-shown.png")
                // Cancel is the default answer: it dismisses the question and writes nothing.
                after(
                    "Disconnect's default answer",
                    { click(DraftLossQuestion.CANCEL) },
                    { label(DraftLossQuestion.DISCARD_TITLE) == null },
                )
                assertNull("Cancel must close the question", label(DraftLossQuestion.DISCARD_TITLE))
                saveScreenIfAsked("fixture-disconnect-cancelled.png")
                app.onActivity {
                    val dialog = requireNotNull(ask)
                    assertFalse("Cancel must not leave a question", dialog.showing)
                    assertFalse("Cancel must not disconnect", disconnected)
                    val retained = phone.sessions.getValue(RETAINED)
                    assertEquals("Cancel keeps the unsent text", DRAFT_TEXT, retained.draft.note)
                    assertEquals("Cancel keeps the pane the draft was written for", DESTINATION, retained.draft.label)
                    assertEquals("Disconnect opened no SSH connection", ConnectionPhase.Disconnected, retained.phase)
                }
            } finally {
                // A failed assertion must not leave the question over the next test's activity.
                settled { ask?.dismiss() }
            }
        }
    }

    /**
     * Back after the activity is recreated asks before it discards the unsent draft, and the
     * default answer keeps it. The saved Briefing entry choice has no part in this: it changes
     * where the next Home row tap goes and never what Back asks or which draft a session keeps.
     */
    @Test fun backAfterRecreationAsksBeforeDiscardingTheUnsentDraft() {
        val preferences = TerminalPreferences(instrumentation.targetContext)
        preferences.visitEntry = VisitEntry.BRIEFING
        try {
            ActivityScenario.launch(MainActivity::class.java).use { app ->
                lateinit var phone: RetainedPhone
                settled {
                    app.onActivity { activity ->
                        phone = ViewModelProvider(activity)[RetainedPhone::class.java]
                        val retained = SessionController(activity)
                        phone.sessions[RETAINED] = retained
                        retained.draft.present(TARGET, DESTINATION)
                        retained.draft.note = DRAFT_TEXT
                        phone.selected = RETAINED
                    }
                }
                // A rotation recreates the activity; the session and its draft are the ViewModel's.
                app.recreate()
                instrumentation.waitForIdleSync()
                app.onActivity { assertEquals("The session survives recreation", RETAINED, phone.selected) }
                after(
                    "Back's question",
                    { app.onActivity { activity -> activity.onBackPressedDispatcher.onBackPressed() } },
                    { label(DraftLossQuestion.DISCARD_TITLE) != null },
                )
                assertNotNull("Back must ask before it discards the draft", label(DraftLossQuestion.DISCARD_TITLE))
                assertNotNull("The default answer must be offered", actionable(DraftLossQuestion.CANCEL))
                after("Back's default answer", { click(DraftLossQuestion.CANCEL) }, { label(DraftLossQuestion.DISCARD_TITLE) == null })
                app.onActivity {
                    assertEquals("Cancel keeps the unsent text", DRAFT_TEXT, phone.sessions.getValue(RETAINED).draft.note)
                    assertEquals("Cancel keeps the session it was typed for", DESTINATION, phone.sessions.getValue(RETAINED).draft.label)
                    assertEquals("Cancel stays on the session instead of leaving", RETAINED, phone.selected)
                }
            }
        } finally {
            preferences.visitEntry = VisitEntry.EXISTING
        }
    }

    /** Runs [action] on the app and waits for the main thread to go idle, so layout has happened too. */
    private fun settled(action: () -> Unit) {
        action()
        instrumentation.waitForIdleSync()
    }

    /**
     * The pixels of one Home row, drawn into a bitmap its own size. Home gives its rows an opaque
     * panel background, so the component is readable without drawing anything behind it.
     */
    private fun rowPixels(row: View): Bitmap {
        check(row.width > 0 && row.height > 0) { "The Home row must lay out before its capture" }
        return Bitmap.createBitmap(row.width, row.height, Bitmap.Config.ARGB_8888)
            .also { row.draw(Canvas(it)) }
    }

    /** Writes the opt-in screen capture to app-private test files. */
    private fun saveScreenIfAsked(name: String) {
        if (InstrumentationRegistry.getArguments().getString(CAPTURE_DISCONNECT) != "true") return
        val pixels = instrumentation.uiAutomation.takeScreenshot() ?: return
        try {
            val file = instrumentation.targetContext.cacheDir.resolve(name)
            file.outputStream().use { check(pixels.compress(Bitmap.CompressFormat.PNG, 100, it)) }
        } finally {
            pixels.recycle()
        }
    }

    /** Writes the opt-in capture to app-private test files, then releases its pixels. */
    private fun saveRowPixels(pixels: Bitmap) {
        try {
            val file = instrumentation.targetContext.cacheDir.resolve(CAPTURE_RETAINED_HOME_FILE)
            file.outputStream().use { check(pixels.compress(Bitmap.CompressFormat.PNG, 100, it)) }
        } finally {
            pixels.recycle()
        }
    }

    /**
     * Every clickable Home row as its title to its detail line, which is where Home writes the
     * retained label, keeping the row view so a capture can draw it alone. Rows are found by
     * traversal because Home gives them no view id.
     */
    private fun homeRows(activity: Activity): Map<String, HomeRow> {
        val rows = linkedMapOf<String, HomeRow>()
        fun visit(view: View) {
            if (view !is ViewGroup) return
            if (view.isClickable) {
                val labels = (0 until view.childCount).map(view::getChildAt).filterIsInstance<LinearLayout>()
                val title = labels.flatMap { column -> (0 until column.childCount).map(column::getChildAt) }
                    .filterIsInstance<TextView>()
                    .firstOrNull { it.id != android.R.id.text2 }
                    ?.text
                    ?.toString()
                val detail = view.findViewById<TextView>(android.R.id.text2)?.text?.toString()
                if (title != null && detail != null) rows[title] = HomeRow(detail, view)
                return
            }
            for (index in 0 until view.childCount) view.getChildAt(index)?.let(::visit)
        }
        activity.findViewById<ViewGroup>(android.R.id.content)?.let(::visit)
        return rows
    }
}
