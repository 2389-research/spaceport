// ABOUTME: Taps two identically named rows of the real Briefing roster view and checks each key.
// ABOUTME: Draws from a synthetic projection only: no activity, saved host, daemon or terminal.
package ai.spaceport.mobile

import android.graphics.Bitmap
import android.graphics.Canvas
import android.view.View
import android.view.ViewGroup
import android.widget.TextView
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.util.concurrent.FutureTask
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.spaceport_mobile.MobileAgentObservation
import uniffi.spaceport_mobile.MobileCoverage
import uniffi.spaceport_mobile.MobileReading
import uniffi.spaceport_mobile.MobileView

/**
 * The opt-in run argument that reserves an install this fixture may run on.
 *
 * Nothing here reads a saved host, a credential or a daemon, so the reservation is what keeps the
 * fixture off a device that is not disposable rather than what keeps it in touch with one.
 */
private const val DISPOSABLE_BRIEFING_ROWS = "disposableBriefingRows"

/** The opt-in run argument that draws the roster into its own PNG, and the file it writes. */
private const val CAPTURE_BRIEFING_ROWS = "captureBriefingRosterRows"
private const val CAPTURE_BRIEFING_ROWS_FILE = "fixture-briefing-roster-rows.png"

/** The saved connection, daemon boot and two panes as the synthetic projection publishes them. */
private const val HOST = "fixture-host-1"
private const val BOOT = "fixture-boot-1"
private const val PANE = "fixture-pane-1"
private const val OTHER_PANE = "fixture-pane-2"

/** The one clock this fixture is asked at: fourteen minutes after both reports were read. */
private const val OBSERVED = 1_750_000_000_000u
private const val NOW = 1_750_000_840_000L
private const val GENERATION = 3L

/** The name the caller gives both sessions, so the roster's two rows read alike. */
private const val SHARED_NAME = "Mira"

/** The words the rows must draw: the caller's shared name, the daemon's own status and the age. */
private const val AGE = "Seen 14 minutes ago"
private const val BLOCKED_DETAIL = "blocked · $AGE"
private const val WORKING_DETAIL = "working · $AGE"
private const val BLOCKED_LABEL = "$SHARED_NAME, blocked, $AGE, Selected"
private const val WORKING_LABEL = "$SHARED_NAME, working, $AGE"

private val BLOCKED_KEY = RosterKey(HOST, BOOT, PANE)
private val WORKING_KEY = RosterKey(HOST, BOOT, OTHER_PANE)

/** One reading of the synthetic projection, read at the fixture's own clock. Invented throughout. */
private fun reading(
    pane: String,
    status: String,
) = MobileAgentObservation(
    host = HOST,
    bootId = BOOT,
    paneId = pane,
    stateChangeSeq = 4u,
    revision = 9u,
    status = status,
    reading = MobileReading.REPORTED,
    coverage = MobileCoverage.NONE,
    observedAtMs = OBSERVED,
    lastSeenMs = OBSERVED,
)

/** Two sessions one caller named alike, and nothing else a roster reads. */
private fun projection() = MobileView(
    version = 1u,
    bootId = BOOT,
    workspaces = emptyList(),
    tabs = emptyList(),
    panes = emptyList(),
    paneMap = null,
    focusedWorkspace = null,
    focusedTab = null,
    focusedPane = null,
    terminal = null,
    inputTarget = null,
    error = null,
    disconnected = false,
    hostChallenge = null,
    goToPending = false,
    goToArrival = null,
    rosterObservedAtMs = OBSERVED,
    observations = listOf(reading(PANE, "blocked"), reading(OTHER_PANE, "working")),
)

/**
 * The real [BriefingRosterView], drawn from a synthetic projection and then tapped and read.
 *
 * The two sessions are invented and the caller names both of them alike, so a row's name cannot be
 * what tells the rows apart: a tap has to hand back that row's exact [RosterKey] and the row has to
 * speak its own status. The view is built and laid out without a window, so no activity starts and
 * none of the app's normal startup runs: no roster refresh, saved host, credential, daemon, provider
 * or terminal is read, and only the caller's own keys come back from a tap.
 *
 * The class is opt-in. It runs only on an install reserved with
 * `-e disposableBriefingRows true`, and a run that also passes `-e captureBriefingRosterRows true`
 * saves the roster's own pixels to app-private test files
 * (`cacheDir/fixture-briefing-roster-rows.png`).
 */
@RunWith(AndroidJUnit4::class)
class BriefingRosterRowsTest {
    private val instrumentation = InstrumentationRegistry.getInstrumentation()

    /** Only run on a fresh disposable installation explicitly reserved for this fixture. */
    @Before fun requireDisposableInstall() {
        assumeTrue(
            "Requires an install reserved with $DISPOSABLE_BRIEFING_ROWS=true",
            InstrumentationRegistry.getArguments().getString(DISPOSABLE_BRIEFING_ROWS) == "true",
        )
    }

    // Return assertion failures to JUnit rather than crashing the app's UI thread.
    private fun <T> onMain(block: () -> T): T {
        val task = FutureTask<T> { block() }
        instrumentation.runOnMainSync(task)
        return task.get()
    }

    @Test fun twoRowsTheCallerNamedAlikeTapToTheirOwnKeysAndSpeakTheirOwnStatus() =
        onMain { checkRows() }

    private fun checkRows() {
        val tapped = mutableListOf<RosterKey>()
        val roster = rosterOf { tapped += it }

        // Two sessions the caller named alike draw two rows and no note about the list itself.
        val drawn = childrenOf(roster)
        assertEquals("The roster draws one row per session: $drawn", 2, drawn.size)
        val blocked = drawn[0]
        val working = drawn[1]
        // A name is the caller's word and never an identity, so both titles read alike.
        assertEquals(listOf(SHARED_NAME, SHARED_NAME), listOf(titleOf(blocked), titleOf(working)))
        // Each row carries the session it is, so two rows named alike stay two sessions.
        assertEquals(BLOCKED_KEY, blocked.tag)
        assertEquals(WORKING_KEY, working.tag)
        assertNotEquals("Two rows are two sessions", blocked.tag, working.tag)

        // A tap on either row hands its caller that row's own exact key, never the other row's.
        assertTrue("The blocked row must accept a tap", blocked.performClick())
        assertTrue("The working row must accept a tap", working.performClick())
        assertEquals(listOf(BLOCKED_KEY, WORKING_KEY), tapped)

        // The status is the daemon's own word, drawn beside the age on the row's detail line.
        assertEquals(BLOCKED_DETAIL, detailOf(blocked))
        assertEquals(WORKING_DETAIL, detailOf(working))
        // The row says the same words in one screen-reader stop, and speaks no other row's.
        assertEquals(BLOCKED_LABEL, blocked.contentDescription?.toString())
        assertEquals(WORKING_LABEL, working.contentDescription?.toString())
        assertTrue("The reading marks the caller's selected row", blocked.isSelected)
        assertFalse("The reading marks only that row", working.isSelected)
        assertOneStop(blocked)
        assertOneStop(working)

        // No part of either key is drawn, so no row names the connection, the boot or the pane.
        for (row in drawn) {
            for (word in wordsOf(row)) {
                for (part in listOf(HOST, BOOT, PANE, OTHER_PANE)) {
                    assertFalse("A row draws no part of a key: $word", word.contains(part))
                }
            }
        }
    }

    /**
     * Draws the roster into a bitmap of its own size when the run asks for the capture.
     *
     * The pixels come from [View.draw] on the same synthetic rows, so the file holds the component
     * and no screen, window or other app content. The roster paints no background of its own, so the
     * few dp between its rows stay transparent in the PNG.
     */
    @Test fun theRosterDrawsItselfIntoOneComponentOnlyImage() {
        assumeTrue(
            "Requires a capture run reserved with $CAPTURE_BRIEFING_ROWS=true",
            InstrumentationRegistry.getArguments().getString(CAPTURE_BRIEFING_ROWS) == "true",
        )
        val pixels = onMain {
            val roster = rosterOf()
            assertTrue("The roster must lay out before its capture", roster.width > 0 && roster.height > 0)
            Bitmap.createBitmap(roster.width, roster.height, Bitmap.Config.ARGB_8888).also {
                roster.draw(Canvas(it))
            }
        }
        try {
            val file = instrumentation.targetContext.cacheDir.resolve(CAPTURE_BRIEFING_ROWS_FILE)
            file.outputStream().use { check(pixels.compress(Bitmap.CompressFormat.PNG, 100, it)) }
        } finally {
            pixels.recycle()
        }
    }

    /**
     * The real roster view, drawn from the synthetic projection and laid out as a phone column.
     *
     * The view is never attached to a window, so no activity starts and none of the app's normal
     * startup runs: nothing here reads a saved host, a credential, a daemon, a provider or a
     * terminal. [onSession] is what a tap on a row reports to.
     */
    private fun rosterOf(onSession: (RosterKey) -> Unit = {}): BriefingRosterView {
        val context = instrumentation.targetContext
        val roster = BriefingRosterView(context, { SHARED_NAME }, onSession)
        roster.draw(BriefingRoster.prepare(projection(), GENERATION, RosterSelection(BLOCKED_KEY, GENERATION), NOW))
        val phone = context.resources.displayMetrics.widthPixels
        roster.measure(
            View.MeasureSpec.makeMeasureSpec(phone, View.MeasureSpec.EXACTLY),
            View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED),
        )
        roster.layout(0, 0, roster.measuredWidth, roster.measuredHeight)
        return roster
    }

    private fun childrenOf(group: ViewGroup): List<View> = (0 until group.childCount).map(group::getChildAt)

    /** Every part of [row] is drawn under the row's one stop rather than read as a stop of its own. */
    private fun assertOneStop(row: View) {
        val parts = childrenOf(row as ViewGroup)
        assertTrue("A row draws its own parts", parts.isNotEmpty())
        for (part in parts) {
            assertEquals(
                "A part of a row must not be a screen-reader stop of its own",
                View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS,
                part.importantForAccessibility,
            )
        }
    }

    /** The row's own title, which is the caller's name for the session it draws. */
    private fun titleOf(row: View): String? =
        textsOf(row).firstOrNull { it.id != android.R.id.text2 }?.text?.toString()

    /** The `android.R.id.text2` line PhoneUi.row draws the status and the age into. */
    private fun detailOf(row: View): String? =
        row.findViewById<TextView>(android.R.id.text2)?.text?.toString()

    /** Every string the row exposes, which is what a screen reader of that one stop has to work with. */
    private fun wordsOf(row: View): List<String> =
        textsOf(row).mapNotNull { it.text?.toString() } + listOfNotNull(row.contentDescription?.toString())

    private fun textsOf(root: View): List<TextView> {
        val found = mutableListOf<TextView>()
        fun visit(view: View) {
            if (view is TextView) found += view else if (view is ViewGroup) childrenOf(view).forEach(::visit)
        }
        visit(root)
        return found
    }
}
