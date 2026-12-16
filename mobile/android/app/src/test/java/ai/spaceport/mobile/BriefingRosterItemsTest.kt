// ABOUTME: Pins the words a Briefing roster row and note draw from its prepared list.
// ABOUTME: Covers caller names, status and age, retained reports, unshown counts and row identity.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.spaceport_mobile.MobileCoverage
import uniffi.spaceport_mobile.MobileReading

/** The saved connection, daemon boot and panes as the roster prepared them. All invented. */
private const val HOST = "fixture-host-1"
private const val BOOT = "fixture-boot-1"
private const val PANE = "fixture-pane-1"
private const val OTHER_PANE = "fixture-pane-2"

/** One prepared row of the roster, with every fact the view draws made explicit. */
private fun row(
    pane: String = PANE,
    status: String = "blocked",
    reading: MobileReading = MobileReading.REPORTED,
    age: BriefingAge = BriefingAge.Elapsed(0),
    chosen: Boolean = false,
) = BriefingRow(
    key = RosterKey(HOST, BOOT, pane),
    status = status,
    reading = reading,
    coverage = MobileCoverage.NONE,
    age = age,
    chosen = chosen,
)

/** One prepared reading of the roster. */
private fun read(
    vararg rows: BriefingRow,
    chosen: BriefingChosen = BriefingChosen.NOTHING,
    link: BriefingLink = BriefingLink.CURRENT,
    unshown: Int = 0,
) = BriefingList.Read(chosen = chosen, link = link, rows = rows.toList(), unshown = unshown)

/** The items one list draws under a caller's own names. */
private fun drawn(
    list: BriefingList,
    nameOf: (RosterKey) -> String = { "Mira" },
) = briefingRosterItems(list, nameOf)

private fun List<BriefingRosterItem>.sessions() = filterIsInstance<BriefingRosterItem.Session>()

private fun List<BriefingRosterItem>.notes() =
    filterIsInstance<BriefingRosterItem.Note>().map { it.text }

/** Every word the roster draws, so a test can prove none of it names a place. */
private fun List<BriefingRosterItem>.drawnWords() =
    flatMap { item ->
        when (item) {
            is BriefingRosterItem.Note -> listOf(item.text)
            is BriefingRosterItem.Session -> listOf(item.name, item.status, item.detail, item.label)
        }
    }

class BriefingRosterItemsTest {
    @Test
    fun anUnreadRosterClaimsNothingAboutAnySession() {
        val items = drawn(BriefingList.Unread)
        assertEquals(listOf("Waiting for the first reading"), items.notes())
        assertTrue("an unread roster draws no row", items.sessions().isEmpty())
    }

    @Test
    fun aReadingDrawsOneRowPerSessionInTheProjectionsOrderUnderTheCallersNames() {
        val names = mapOf(PANE to "Mira", OTHER_PANE to "Sol")
        val items = drawn(
            read(row(status = "blocked"), row(pane = OTHER_PANE, status = "working")),
            nameOf = { names.getValue(it.paneId) },
        )
        val sessions = items.sessions()
        assertEquals(listOf("Mira", "Sol"), sessions.map { it.name })
        assertEquals(listOf("blocked", "working"), sessions.map { it.status })
        // Each row carries the projection's own typed key, so the row is that exact session.
        assertEquals(
            listOf(RosterKey(HOST, BOOT, PANE), RosterKey(HOST, BOOT, OTHER_PANE)),
            sessions.map { it.key },
        )
        assertTrue("a drawing of two rows states no list note", items.notes().isEmpty())
    }

    @Test
    fun twoSessionsTheCallerNamedAlikeStayTwoRowsWithTheirOwnKeys() {
        val items = drawn(
            read(row(), row(pane = OTHER_PANE, status = "working")),
            nameOf = { "Mira" },
        )
        val sessions = items.sessions()
        // A name is the caller's word and not an identity: both titles read alike.
        assertEquals(listOf("Mira", "Mira"), sessions.map { it.name })
        assertEquals(
            listOf(RosterKey(HOST, BOOT, PANE), RosterKey(HOST, BOOT, OTHER_PANE)),
            sessions.map { it.key },
        )
        // So a tap that names one of these rows names exactly one session.
        assertEquals(2, sessions.map { it.key }.toSet().size)
    }

    @Test
    fun aFreshReportDrawsTheDaemonsStatusBesideWhenItWasSeen() {
        val session = drawn(read(row(age = BriefingAge.Elapsed(840_000)))).sessions().single()
        assertEquals("blocked · Seen 14 minutes ago", session.detail)
        assertEquals("Mira, blocked, Seen 14 minutes ago", session.label)
    }

    @Test
    fun aRetainedLinkStatesEveryRowAsTheLastReportEvenWhenTheRowWasReported() {
        // The person's connection ended after this report was read, so the roster states it as
        // retained rather than as a current reading.
        val session = drawn(read(row(), link = BriefingLink.RETAINED)).sessions().single()
        assertEquals("blocked · Last report just now", session.detail)
    }

    @Test
    fun anOfflineRowStatesTheLastReportOnACurrentLink() {
        val session = drawn(read(row(reading = MobileReading.OFFLINE, age = BriefingAge.Elapsed(90_000))))
            .sessions()
            .single()
        assertEquals("blocked · Last report 1 minute ago", session.detail)
    }

    @Test
    fun anAgeIsTheLargestWholeUnitTheCallersClockSupports() {
        fun detail(ms: Long) = drawn(read(row(status = "", age = BriefingAge.Elapsed(ms)))).sessions().single().detail
        assertEquals("Seen just now", detail(0))
        assertEquals("Seen just now", detail(59_999))
        assertEquals("Seen 1 minute ago", detail(60_000))
        assertEquals("Seen 10 minutes ago", detail(600_000))
        assertEquals("Seen 1 hour ago", detail(3_600_000))
        assertEquals("Seen 2 hours ago", detail(7_200_000))
        assertEquals("Seen 1 day ago", detail(86_400_000))
        assertEquals("Seen 3 days ago", detail(259_200_000))
    }

    @Test
    fun anAgeTheCallersClockCannotSupportStatesNoTime() {
        val fresh = drawn(read(row(status = "", age = BriefingAge.Unstated))).sessions().single()
        assertEquals("Observation time unavailable", fresh.detail)
        val retained = drawn(
            read(
                row(status = "", reading = MobileReading.OFFLINE, age = BriefingAge.Unstated),
                link = BriefingLink.RETAINED,
            )
        ).sessions().single()
        assertEquals("Last report time unavailable", retained.detail)
    }

    @Test
    fun aReadingThatListedNoSessionStatesTheListRatherThanNoAgents() {
        val items = drawn(read())
        assertEquals(listOf("No agent sessions listed yet"), items.notes())
        assertTrue(items.sessions().isEmpty())
    }

    @Test
    fun aReadingItCouldNotShowIsCountedInsteadOfDrawnAsAnEmptyList() {
        val items = drawn(read(unshown = 2))
        assertEquals(listOf("2 readings could not be shown"), items.notes())
        // An incomplete reading never claims an empty list.
        assertFalse(items.drawnWords().any { it == "No agent sessions listed yet" })
    }

    @Test
    fun unshownReadingsAreCountedAfterTheRowsAndOneIsSingular() {
        val items = drawn(read(row(), unshown = 1))
        assertEquals(1, items.sessions().size)
        assertEquals(listOf("1 reading could not be shown"), items.notes())
        assertTrue("the count follows the rows", items.last() is BriefingRosterItem.Note)
    }

    @Test
    fun theCallersSelectedRowIsMarkedAndSaysSoInOneStop() {
        val items = drawn(
            read(row(chosen = true), row(pane = OTHER_PANE), chosen = BriefingChosen.ROW),
            nameOf = { key -> if (key.paneId == PANE) "Mira" else "Sol" },
        )
        val sessions = items.sessions()
        assertEquals(listOf(true, false), sessions.map { it.chosen })
        assertEquals("Mira, blocked, Seen just now, Selected", sessions.first().label)
        assertEquals("Sol, blocked, Seen just now", sessions.last().label)
    }

    @Test
    fun aRefusedSelectionMarksNoRowAndOffersNoSubstitute() {
        val items = drawn(read(row(), row(pane = OTHER_PANE), chosen = BriefingChosen.REFUSED))
        val sessions = items.sessions()
        assertEquals(2, sessions.size)
        assertTrue("a refused selection marks no row", sessions.none { it.chosen })
        assertTrue("a refused selection adds no note", items.notes().isEmpty())
        assertTrue(sessions.none { it.label.contains("Selected") })
    }

    @Test
    fun noRowStatesAnIdentityTheCallerDidNotName() {
        val items = drawn(
            read(row(), row(pane = OTHER_PANE, reading = MobileReading.OFFLINE), unshown = 1),
            nameOf = { "Mira" },
        )
        for (word in items.drawnWords()) {
            assertFalse("a row names no host: $word", word.contains(HOST))
            assertFalse("a row names no daemon boot: $word", word.contains(BOOT))
            assertFalse("a row names no pane: $word", word.contains(PANE))
        }
    }

    @Test
    fun aRowsIdentityIsThePreparedKeyAndPrintsNoPlaceEvenWhenSomethingLogsIt() {
        val session = drawn(read(row())).sessions().single()
        // The row's identity is the projection's own typed key, not a value whose text a caller
        // chose and a log or a failure message could then print.
        assertEquals(RosterKey(HOST, BOOT, PANE), session.key)
        val printed = session.key.toString()
        for (part in listOf(HOST, BOOT, PANE))
            assertFalse("a printed key names no place: $printed", printed.contains(part))
    }

    @Test
    fun aBlankCallerNameIsDrawnAsAnUnnamedAgentRatherThanNamingThePane() {
        val session = drawn(read(row()), nameOf = { "" }).sessions().single()
        assertEquals("Unnamed agent", session.name)
        assertEquals("Unnamed agent, blocked, Seen just now", session.label)
        assertFalse(session.label.contains(PANE))
    }

    @Test
    fun theDaemonsStatusIsDrawnAndSpokenVerbatimAndNeverDerived() {
        val session = drawn(read(row(status = "done"))).sessions().single()
        assertEquals("done", session.status)
        // The row states the status in words beside the age, not only as a color on its dot.
        assertEquals("done · Seen just now", session.detail)
        assertTrue("the row speaks the daemon's own status", session.label.contains("done"))
    }
}
