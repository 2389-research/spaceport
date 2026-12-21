// ABOUTME: Pins the saved agent-visit choice and the navigation each value keeps.
// ABOUTME: Covers a restart, a missing or damaged value and an explicit terminal.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test

class VisitEntryTest {
    @Test fun aMissingChoiceReadsAsExistingNavigation() {
        assertSame(VisitEntry.EXISTING, VisitEntry.parse(null))
    }

    @Test fun aDamagedChoiceReadsAsExistingNavigation() {
        val damaged = listOf("", "existing ", " Existing", "Existing", "BRIEFING", "briefing!", "terminal")
        for (saved in damaged) assertEquals(saved, VisitEntry.EXISTING, VisitEntry.parse(saved))
    }

    @Test fun theSavedChoiceIsReadBackAfterARestart() {
        // The word the app saves before the activity is recreated is the one a
        // fresh instance reads afterwards, so a saved choice does not depend on
        // anything this process kept.
        for (entry in VisitEntry.entries) assertSame(entry, VisitEntry.parse(entry.saved))
    }

    @Test fun theSavedWordsNameTheTwoPublishedBehaviors() {
        // A renamed word would read as EXISTING in an installation that saved
        // the old one, so the words themselves are the restart contract.
        assertEquals("existing", VisitEntry.EXISTING.saved)
        assertEquals("briefing", VisitEntry.BRIEFING.saved)
        assertEquals(VisitEntry.entries.size, VisitEntry.entries.map { it.saved }.toSet().size)
    }

    @Test fun thisBuildOpensItsBriefingRosterForABriefingChoice() {
        // #754 ships the Android roster and #760 the detail. This build presents the roster, so a
        // saved Briefing choice leaves Home's agent row for the roster; the default choice keeps
        // the terminal the row has always opened.
        assertTrue(AGENT_BRIEFING_AVAILABLE)
        for (entry in VisitEntry.entries)
            assertEquals("$entry", entry == VisitEntry.EXISTING, entry.opensTerminalFromHomeRow())
    }

    @Test fun theHomeRowRuleIsThisBuildsGateAndTheSavedChoice() {
        // The Home row asks this build's gate and its own saved word: a build with a Briefing
        // leaves the terminal for a saved Briefing choice, and a build without one never does.
        for (entry in VisitEntry.entries) {
            assertEquals(
                entry == VisitEntry.EXISTING || !AGENT_BRIEFING_AVAILABLE,
                entry.opensTerminalFromHomeRow(),
            )
        }
        // A build that presents no Briefing keeps every saved choice on the terminal walk.
        for (entry in VisitEntry.entries) {
            assertTrue("$entry", entry.opensTerminal(briefingAvailable = false, explicitTerminal = false))
        }
    }

    @Test fun onlyABriefingChoiceLeavesTheTerminalForAnAvailableBriefing() {
        assertTrue(VisitEntry.EXISTING.opensTerminal(briefingAvailable = true, explicitTerminal = false))
        assertFalse(VisitEntry.BRIEFING.opensTerminal(briefingAvailable = true, explicitTerminal = false))
    }

    @Test fun anExplicitTerminalKeepsTheTerminalWhateverIsSaved() {
        for (entry in VisitEntry.entries)
            assertTrue("$entry", entry.opensTerminal(briefingAvailable = true, explicitTerminal = true))
    }

    @Test fun decidingAgainGivesTheSameAnswer() {
        // The decision is read from the saved choice every time and advances no
        // state, so a recreated activity asking again gets the same answer.
        val entry = VisitEntry.BRIEFING
        val first = entry.opensTerminal(briefingAvailable = true, explicitTerminal = false)
        val second = entry.opensTerminal(briefingAvailable = true, explicitTerminal = false)
        assertEquals(first, second)
        assertSame(entry, VisitEntry.parse(entry.saved))
    }
}
