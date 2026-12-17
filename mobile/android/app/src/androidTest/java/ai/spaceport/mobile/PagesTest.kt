// ABOUTME: Drives Settings, the toolbar key editor and Host Detail, including refused host edits.
// ABOUTME: Uses a saved host that is never contacted and removes every value it saves.
package ai.spaceport.mobile

import org.junit.After
import org.junit.Assert.*
import org.junit.Before
import org.junit.Test

class PagesTest : LiveMobileUi() {
    private val context get() = instrumentation.targetContext
    private val first = HostProfile("fixture.invalid", 22, "tester", "default")
    private val second = first.copy(session = "next")
    private val elsewhere = HostProfile("elsewhere.invalid", 22, "tester", "default")

    @Before @After fun reset() {
        val store = HostStore(context)
        store.replace(store.profiles().filter { it.hostname == first.hostname || it.hostname == elsewhere.hostname }, emptyList())
        store.pin(first)?.let { store.forgetPin(first, it) }
        store.rename(first.account, "")
        store.rename(elsewhere.account, "")
        check(context.getSharedPreferences("terminal", 0).edit().clear().commit())
        flushFixturePreferences()
    }

    @Test fun tagsSurviveReloadWithoutChangingSessions() {
        val store = HostStore(context)
        store.replace(emptyList(), listOf(first, second, elsewhere))
        store.tag(first.account, "Work, work, home")
        val loaded = HostStore(context)
        assertEquals(listOf("Work", "home"), loaded.tags(first.account))
        assertEquals(setOf(first, second), loaded.filtered("WORK").toSet())
        loaded.tag(first.account, "")
        assertEquals(loaded.profiles(), loaded.filtered("Work"))
    }

    @Test fun settingsSaveTextSizeAndToolbarKeys() {
        val preferences = TerminalPreferences(context)
        launchAtHome().use {
            after("Settings", { click("Settings") }, { label("Toolbar keys") != null })
            after("larger text", { click("Larger text") }, { label("14 sp") != null })
            assertEquals(14, preferences.textSize)
            after("key editor", { click("Toolbar keys") }, { label("Restore default keys") != null })
            after("Control removed", { click("Remove Control") }, { label("Control") == null })
            assertEquals(TerminalKey.ESC, preferences.keys.keys.first())
            after("Escape moved", { click("Move Escape later") }, { preferences.keys.keys.first() == TerminalKey.TAB })
            after("defaults", { click("Restore default keys") }, { label("Control") != null })
            assertEquals(TerminalKeys.standard, preferences.keys)
            after("Settings again", { click("Back") }, { label("Toolbar keys") != null && label("8 keys") != null })
        }
    }

    @Test fun settingsSavesTheBriefingEntryChoiceAndReadsItAfterRecreation() {
        val preferences = TerminalPreferences(context)
        preferences.textSize = 17
        preferences.keys = TerminalKeys.standard
        preferences.pressReturn = false
        // Another build's word is what an unreadable choice looks like on the first launch.
        check(stored().edit().putString("visitEntry", "terminal").commit())
        launchAtHome().use { app ->
            after("Settings", { click("Settings") }, { label("Open agents in Briefing") != null })
            assertFalse("A word this build cannot read shows existing navigation", briefingSwitchOn())
            // Reading the fallback leaves the other build's word where it is.
            assertEquals("terminal", stored().getString("visitEntry", null))
            after("Briefing on", { click("Open agents in Briefing") }, { preferences.visitEntry == VisitEntry.BRIEFING })
            assertTrue("The switch shows the word it saved", briefingSwitchOn())
            assertEquals("briefing", stored().getString("visitEntry", null))
            // The switch writes its one word: every other saved setting keeps its value.
            assertEquals(17, preferences.textSize)
            assertEquals(TerminalKeys.standard, preferences.keys)
            assertFalse(preferences.pressReturn)
            assertEquals(
                setOf("textSize", "toolbarKeys", "composeReturn", "visitEntry"),
                stored().all.keys,
            )
            // A recreated activity reads the saved word, as a restart would.
            app.recreate()
            instrumentation.waitForIdleSync()
            assertTrue("Settings is still the page and reads the saved word", briefingSwitchOn())
            after("Briefing off", { click("Open agents in Briefing") }, { preferences.visitEntry == VisitEntry.EXISTING })
            assertEquals("existing", stored().getString("visitEntry", null))
            assertFalse("Turning it off shows existing navigation", briefingSwitchOn())
        }
    }

    /**
     * The Settings switch's checked state; the switch must be on the page to ask.
     *
     * `isChecked` reads the two states this app writes. API 36 supersedes it with a three-state
     * value that the older devices this suite runs on do not publish.
     */
    @Suppress("DEPRECATION") // 2026-12-17, API 36: the three-state replacement needs a newer device.
    private fun briefingSwitchOn(): Boolean =
        requireNotNull(node { it.text?.toString() == "Open agents in Briefing" }) {
            "Settings must draw the Open agents in Briefing switch"
        }.isChecked

    private fun stored() = context.getSharedPreferences("terminal", 0)

    @Test fun hostDetailRenamesSessionsAndForgetsTheTrustedKey() {
        val store = HostStore(context)
        store.replace(emptyList(), listOf(first, second))
        assertTrue(store.trust(first, "SHA256:fixture"))
        flushFixturePreferences()
        launchAtHome().use {
            after("details", { click("Host details for tester@fixture.invalid") }, {
                label("SHA256:fixture") != null && label("next") != null
            })
            after("forget confirmation", { click("Forget host key…") }, { label("Forget host key") != null })
            after("forgotten", { click("Forget host key") }, { label("No trusted key saved") != null })
            assertNull(store.pin(first))
            after("session menu", { click("next", long = true) }, { label("Rename") != null })
            after("rename", { click("Rename") }, { label("Rename session") != null })
            input("renamed", "default")
            after("renamed", { click("Save") }, { label("renamed") != null })
            assertEquals(setOf(first, first.copy(session = "renamed")), store.profiles().filter { it.hostname == first.hostname }.toSet())
            after("Home", { click("Back") }, { label("Add host") != null && label("renamed") != null })
        }
    }

    @Test fun editingAHostOntoAnotherSavedHostIsRefused() {
        val store = HostStore(context)
        store.replace(emptyList(), listOf(first, elsewhere))
        store.rename(elsewhere.account, "Elsewhere")
        flushFixturePreferences()
        launchAtHome().use {
            after("details", { click("Host details for tester@fixture.invalid") }, { label("Edit host") != null })
            after("edit dialog", { click("Edit host") }, { label("Save") != null })
            input("elsewhere.invalid", "Hostname")
            after("save refused", { click("Save") }, { label("Save") != null })
            // Both hosts keep their own sessions and labels; nothing merged.
            assertEquals(setOf(first, elsewhere),
                store.profiles().filter { it.hostname == first.hostname || it.hostname == elsewhere.hostname }.toSet())
            assertEquals("Elsewhere", store.name(elsewhere.account))
        }
    }
}
