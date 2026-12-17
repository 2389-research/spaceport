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

    @Test fun thisBuildKeepsEveryChoiceOnTheTerminalWalk() {
        // #754 ships the Android roster and #760 the detail, and the change that reaches Home
        // flips this gate with it, so saving a Briefing choice before then still opens the
        // agent's own pane from Home's agent row.
        assertFalse(AGENT_DETAIL_AVAILABLE)
        for (entry in VisitEntry.entries)
            assertTrue("$entry", entry.opensTerminalFromHomeRow())
    }

    @Test fun theHomeRowRuleIsThisBuildsGateAndTheSavedChoice() {
        // The Home row asks this build's gate and its own saved word: a build with the detail
        // leaves the terminal for a saved Briefing choice, and a build without it never does.
        for (entry in VisitEntry.entries) {
            assertEquals(
                entry == VisitEntry.EXISTING || !AGENT_DETAIL_AVAILABLE,
                entry.opensTerminalFromHomeRow(),
            )
        }
    }

    @Test fun onlyABriefingChoiceLeavesTheTerminalForAnAvailableDetail() {
        assertTrue(VisitEntry.EXISTING.opensTerminal(detailAvailable = true, explicitTerminal = false))
        assertFalse(VisitEntry.BRIEFING.opensTerminal(detailAvailable = true, explicitTerminal = false))
    }

    @Test fun anExplicitTerminalKeepsTheTerminalWhateverIsSaved() {
        for (entry in VisitEntry.entries)
            assertTrue("$entry", entry.opensTerminal(detailAvailable = true, explicitTerminal = true))
    }

    @Test fun decidingAgainGivesTheSameAnswer() {
        // The decision is read from the saved choice every time and advances no
        // state, so a recreated activity asking again gets the same answer.
        val entry = VisitEntry.BRIEFING
        val first = entry.opensTerminal(detailAvailable = true, explicitTerminal = false)
        val second = entry.opensTerminal(detailAvailable = true, explicitTerminal = false)
        assertEquals(first, second)
        assertSame(entry, VisitEntry.parse(entry.saved))
    }
}
