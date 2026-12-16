// ABOUTME: Saves and reads the agent-visit choice through a real Android preferences file.
// ABOUTME: Keeps the app's own file closed, a wrong type in place, and reads a fresh instance.
package ai.spaceport.mobile

import android.content.Context
import android.content.ContextWrapper
import android.content.SharedPreferences
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.*
import org.junit.Before
import org.junit.Test

// No app reads this file, and the wrapper redirects every name to it.
private const val ISOLATED_FILE = "terminalPreferencesTest"

/**
 * Points every preferences file at one test-only name, including through
 * [getApplicationContext], so a test cannot write a preference the app reads.
 */
private class IsolatedPreferences(base: Context, private val file: String) : ContextWrapper(base) {
    override fun getApplicationContext(): Context = this

    override fun getSharedPreferences(name: String, mode: Int): SharedPreferences =
        super.getSharedPreferences(file, mode)
}

class TerminalPreferencesTest {
    private val base = InstrumentationRegistry.getInstrumentation().targetContext

    private fun preferences() = TerminalPreferences(IsolatedPreferences(base, ISOLATED_FILE))

    private fun stored() = base.getSharedPreferences(ISOLATED_FILE, Context.MODE_PRIVATE)

    @Before @After fun resetIsolatedFile() {
        // The visit setter applies asynchronously; commit() waits for that write
        // to land, and clear() leaves nothing for the next test or run.
        check(stored().edit().clear().commit())
        base.deleteSharedPreferences(ISOLATED_FILE)
    }

    @Test fun aFreshFileReadsExistingAndTheReadStoresNothing() {
        assertSame(VisitEntry.EXISTING, preferences().visitEntry)
        assertTrue(stored().all.isEmpty())
    }

    @Test fun theSavedChoiceIsStoredAndReadsBackInAFreshInstance() {
        val saving = preferences()
        for (entry in VisitEntry.entries) {
            saving.visitEntry = entry
            check(stored().edit().commit())
            // The stored word is the restart contract; VisitEntryTest pins its parse.
            assertEquals(entry.saved, stored().getString("visitEntry", null))
            // A new wrapper and TerminalPreferences read the file a recreated
            // activity would read.
            assertSame(entry, preferences().visitEntry)
        }
    }

    @Test fun aChoiceOfAnotherTypeReadsExistingAndIsLeftInPlace() {
        check(stored().edit().putInt("visitEntry", 7).commit())
        assertSame(VisitEntry.EXISTING, preferences().visitEntry)
        // Reading the number back proves the choice was not rewritten as a word.
        assertEquals(7, stored().getInt("visitEntry", -1))

        check(stored().edit().putBoolean("visitEntry", true).commit())
        assertSame(VisitEntry.EXISTING, preferences().visitEntry)
        assertTrue(stored().getBoolean("visitEntry", false))

        check(stored().edit().putStringSet("visitEntry", setOf("briefing")).commit())
        assertSame(VisitEntry.EXISTING, preferences().visitEntry)
        assertEquals(setOf("briefing"), stored().getStringSet("visitEntry", null))
    }

    @Test fun aMissingOrDamagedChoiceReadsExistingAndTheOtherSettingsSurvive() {
        check(stored().edit().putInt("textSize", 17).commit())
        assertSame(VisitEntry.EXISTING, preferences().visitEntry)
        assertFalse(stored().contains("visitEntry"))

        check(stored().edit().putString("visitEntry", "terminal").commit())
        assertSame(VisitEntry.EXISTING, preferences().visitEntry)
        // Settings diagnostics show the damaged word, so it must survive a read.
        assertEquals("terminal", stored().getString("visitEntry", null))
        assertEquals(17, stored().getInt("textSize", -1))
    }
}
