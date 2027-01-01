// ABOUTME: Shows a synthetic terminal image over SSH and checks where the app draws it.
// ABOUTME: Requires a disposable session with mobile/test-support/show-terminal-image on its PATH.
// Pass herdrImagePopup=true when that session has a shell open in a popup.
package ai.spaceport.mobile

import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.Rect
import android.os.SystemClock
import android.view.View
import android.view.ViewGroup
import android.view.inputmethod.EditorInfo
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import kotlin.math.abs
import org.junit.Assert.*
import org.junit.Assume.assumeTrue
import org.junit.Test

class LiveTerminalImageTest : LiveMobileUi() {
    /** The chart's bounds in the terminal, and the column where its two colors meet. */
    private data class Chart(val bounds: Rect, val divider: Int)

    private fun surface(root: View): TerminalSurface? {
        if (root is TerminalSurface) return root
        if (root is ViewGroup) for (i in 0 until root.childCount) surface(root.getChildAt(i))?.let { return it }
        return null
    }

    @Test fun anImageAppearsAndScrollsWithItsText() {
        val args = InstrumentationRegistry.getArguments()
        val session = args.getString("herdrImageSession")
        assumeTrue("Requires a disposable terminal image fixture", session != null)
        val profile = HostProfile(requireNotNull(args.getString("herdrHost")),
            args.getString("herdrPort", "22").toInt(), requireNotNull(args.getString("herdrUser")), requireNotNull(session))
        val store = HostStore(instrumentation.targetContext)
        val pin = requireNotNull(args.getString("herdrFingerprint"))
        val existingPin = store.pin(profile)
        require(profile !in store.profiles()) { "Use a fresh test profile" }
        assertTrue(store.trust(profile, pin))
        store.save(profile)
        try {
            launchAtHome().use { app ->
                after("SSH password", { click(session) }, { label("Sign in") != null })
                input(requireNotNull(args.getString("herdrPassword")))
                after("terminal", { click("Sign in") }, { label("Go To") != null && label("Terminal") != null })
                poll("The expected terminal never accepted input") { ready(app, args.getString("herdrImagePopup") == "true").takeIf { it } }
                // An earlier run may have left its chart in scrollback, where deleting images misses it.
                // Herdr moves that chart to the first row when clear erases the scrollback, so delete it after that.
                run(app, "clear", "the cleared terminal") { !it.contains("last row") && !it.contains("images cleared") }
                run(app, "show-terminal-image --clear", "no earlier images") { it.contains("images cleared") }
                chartLeaves(app)
                run(app, "show-terminal-image", "the chart's text") { it.contains("last row; pixels") }
                val first = chart(app, "shown")
                val cell = cell(app)
                // Seven rows under the first line of text, 32 columns wide.
                assertEquals(0, first.bounds.left)
                near(32 * cell.first, first.bounds.width())
                near(cell.second, first.bounds.top)
                near(7 * cell.second, first.bounds.height())
                // The colors meet in the middle only when the whole picture is there.
                near(first.bounds.exactCenterX(), first.divider)
                // Every row gets a number, however tall the screen is.
                val last = (rows(app) + 10).toString()
                run(app, "seq 1 $last", "text that scrolls the chart away") { screen -> screen.lines().any { it.trim() == last } }
                chartLeaves(app)
                run(app, "show-terminal-image", "the chart's text again") { it.contains("last row; pixels") }
                assertEquals(first, chart(app, "shown-again"))
                run(app, "show-terminal-image --clear", "the cleared images") { it.contains("images cleared") }
                chartLeaves(app)
            }
        } finally {
            AgentCatalog(instrumentation.targetContext).forget(profile)
            store.remove(profile)
            if (existingPin == null) store.forgetPin(profile, pin)
            flushFixturePreferences()
        }
    }

    private fun near(expected: Float, actual: Int) =
        assertTrue("expected about $expected, got $actual", abs(expected - actual) <= 2)

    private fun run(app: ActivityScenario<MainActivity>, command: String, reached: String, shown: (String) -> Boolean) {
        after(reached, {
            app.onActivity {
                val terminal = requireNotNull(surface(it.window.decorView))
                val ime = requireNotNull(terminal.onCreateInputConnection(EditorInfo()))
                try {
                    assertTrue(ime.commitText(command, 1))
                    assertTrue(ime.commitText("\n", 1))
                } finally { ime.closeConnection() }
            }
        }, { node { it.contentDescription == "Terminal" && it.text?.let { text -> shown("$text\n") } == true } != null })
    }

    /** One cell as the surface draws it, in pixels. */
    private fun cell(app: ActivityScenario<MainActivity>): Pair<Float, Float> {
        var size = 0f to 0f
        app.onActivity {
            val view = requireNotNull(surface(it.window.decorView))
            val grid = requireNotNull(view.terminal)
            size = minOf(view.gridSize.cellWidth.toFloat(), view.width / grid.width.toFloat()) to
                minOf(view.gridSize.cellHeight.toFloat(), view.height / grid.height.toFloat())
        }
        return size
    }

    private fun rows(app: ActivityScenario<MainActivity>): Int {
        var rows = 0
        app.onActivity { rows = requireNotNull(surface(it.window.decorView)?.terminal).height.toInt() }
        return rows
    }

    private fun ready(app: ActivityScenario<MainActivity>, popup: Boolean): Boolean {
        var ready = false
        app.onActivity { activity ->
            ready = surface(activity.window.decorView)?.target?.let { (it.popupId != null) == popup } == true
        }
        return ready
    }

    private fun chart(app: ActivityScenario<MainActivity>, name: String): Chart =
        poll("The terminal image never appeared") { find(app, name) }

    private fun chartLeaves(app: ActivityScenario<MainActivity>) {
        poll("The terminal image stayed after its text left") { (find(app, null) == null).takeIf { it } }
    }

    /** Images and input readiness raise no accessibility event, so this looks again until the deadline. */
    private fun <T : Any> poll(failure: String, look: () -> T?): T {
        val deadline = SystemClock.uptimeMillis() + 5_000
        while (SystemClock.uptimeMillis() < deadline) {
            look()?.let { return it }
            SystemClock.sleep(100)
        }
        throw AssertionError(failure)
    }

    private fun find(app: ActivityScenario<MainActivity>, name: String?): Chart? {
        val area = Rect()
        app.onActivity { requireNotNull(surface(it.window.decorView)).getGlobalVisibleRect(area) }
        val screen = requireNotNull(automation.takeScreenshot()).copy(Bitmap.Config.ARGB_8888, false)
        if (name != null) instrumentation.targetContext.openFileOutput("image-$name.png", 0).use {
            screen.compress(Bitmap.CompressFormat.PNG, 100, it)
        }
        val pixels = IntArray(area.width() * area.height())
        screen.getPixels(pixels, 0, area.width(), area.left, area.top, area.width(), area.height())
        val found = Rect(Int.MAX_VALUE, Int.MAX_VALUE, -1, -1)
        var divider = Int.MAX_VALUE
        var blue = 0
        var orange = 0
        for ((i, pixel) in pixels.withIndex()) {
            val isBlue = pixel.isNear(0x0066bb)
            if (!isBlue && !pixel.isNear(0xd75513)) continue
            val x = i % area.width()
            val y = i / area.width()
            if (isBlue) blue++ else { orange++; divider = minOf(divider, x) }
            found.set(minOf(found.left, x), minOf(found.top, y), maxOf(found.right, x + 1), maxOf(found.bottom, y + 1))
        }
        return if (blue > 1_000 && orange > 1_000) Chart(found, divider) else null
    }

    private fun Int.isNear(color: Int) = abs(Color.red(this) - Color.red(color)) < 24 &&
        abs(Color.green(this) - Color.green(color)) < 24 && abs(Color.blue(this) - Color.blue(color)) < 24
}
