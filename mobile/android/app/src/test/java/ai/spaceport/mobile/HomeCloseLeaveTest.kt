// ABOUTME: Pins the question Back and Home ask before they discard an unsent draft.
// ABOUTME: Covers parking, every closing phase, a changed draft and a session that parks again.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class HomeCloseLeaveTest {
    private val work = HostProfile("draft-loss.invalid", 22, "test", "work")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val otherPane = pane.copy(paneId = "pane-B")

    private fun composing(text: String = ""): SessionDraft =
        SessionDraft().apply {
            present(pane, "work › 1 › shell")
            note = text
        }

    /** The phases Home closes, which are the ones it cannot park. */
    private fun closing(): List<ConnectionPhase> =
        ConnectionPhase.entries.filter { HomeLeavePolicy.decide(it, composing("x")) is HomeExit.Close }

    private fun preflight(phase: ConnectionPhase?, draft: SessionDraft?): HomeCloseStep =
        DraftLossHomeClose.preflight(work, phase, draft)

    private fun question(
        draft: SessionDraft,
        phase: ConnectionPhase = ConnectionPhase.Failed,
    ): HomeCloseStep.Ask {
        val step = preflight(phase, draft)
        assertTrue("expected a question for $phase, got $step", step is HomeCloseStep.Ask)
        return step as HomeCloseStep.Ask
    }

    private fun answer(asked: HomeCloseStep.Ask, phase: ConnectionPhase?, draft: SessionDraft?): HomeCloseStep =
        DraftLossHomeClose.answer(asked, work, phase, draft)

    private fun reask(asked: HomeCloseStep.Ask, draft: SessionDraft): HomeCloseStep.Ask {
        val step = answer(asked, ConnectionPhase.Failed, draft)
        assertTrue("expected a fresh question, got $step", step is HomeCloseStep.Ask)
        return step as HomeCloseStep.Ask
    }

    private fun messageOf(asked: HomeCloseStep.Ask): String =
        DraftLossQuestion.of(
            asked.approval,
            labelOf = { asked.label },
            askedAgain = asked.reasked,
        ).message

    private fun quote(message: String): String = message.substringAfter("“").substringBefore("”")

    @Test fun aConnectedSessionAsksNothingBecauseHomeParksIt() {
        val draft = composing("unfinished")
        assertSame(HomeCloseStep.Leave, preflight(ConnectionPhase.Connected, draft))
        assertEquals("unfinished", draft.note)
        assertTrue(draft.canSend(pane))
    }

    @Test fun aParkedSessionAsksNothing() {
        val draft = composing("unfinished")
        assertSame(HomeCloseStep.Leave, preflight(ConnectionPhase.Parked, draft))
        assertEquals("unfinished", draft.note)
    }

    @Test fun aLeaveWithNoRetainedSessionAsksNothing() {
        assertSame(HomeCloseStep.Leave, preflight(null, null))
        // A retained session always holds one draft store; without a phase there is nothing to close.
        assertSame(HomeCloseStep.Leave, preflight(null, composing("unfinished")))
    }

    @Test fun everyClosingPhaseWithNothingUnsentAsksNothing() {
        val phases = closing()
        assertTrue("Home must close some phase", phases.isNotEmpty())
        for (phase in phases) {
            assertSame("$phase without a draft store", HomeCloseStep.Leave, preflight(phase, null))
            assertSame("$phase with an empty draft", HomeCloseStep.Leave, preflight(phase, composing()))
        }
    }

    @Test fun everyClosingPhaseWithADraftAsksAndDiscardsNothingYet() {
        val draft = composing("unfinished")
        val phases = closing()
        assertTrue("Home must close some phase", phases.isNotEmpty())
        for (phase in phases) {
            val asked = question(draft, phase)
            val discard = asked.approval.drafts.single().draft
            assertEquals("$phase", "unfinished", discard.note)
            assertEquals("$phase", pane, discard.destination)
            assertEquals("$phase", "work › 1 › shell", asked.label)
            assertFalse("$phase", asked.reasked)
            assertEquals("$phase keeps the text", "unfinished", draft.note)
            assertTrue("$phase keeps the draft usable", draft.canSend(pane))
        }
    }

    @Test fun answeringTheQuestionWithTheSameDraftLetsHomeGo() {
        val draft = composing("unfinished")
        val asked = question(draft = draft)
        assertSame(HomeCloseStep.Leave, answer(asked, ConnectionPhase.Failed, draft))
        assertEquals("unfinished", draft.note)
    }

    @Test fun anEditedDraftIsAskedAgainAndStaysWithThePerson() {
        val draft = composing("unfinished")
        val asked = question(draft = draft)
        draft.note = "unfinished, then ship"
        val again = reask(asked, draft)
        assertTrue(again.reasked)
        assertEquals("unfinished, then ship", again.approval.drafts.single().draft.note)
        assertEquals("unfinished, then ship", draft.note)
        assertTrue(draft.canSend(pane))
        assertSame(HomeCloseStep.Leave, answer(again, ConnectionPhase.Failed, draft))
    }

    @Test fun aRetargetedDraftIsAskedAgain() {
        val draft = composing("unfinished")
        val asked = question(draft = draft)
        draft.retarget(otherPane, "work › 2 › shell")
        val again = reask(asked, draft)
        assertTrue(again.reasked)
        assertEquals(otherPane, again.approval.drafts.single().draft.destination)
        assertEquals("work › 2 › shell", again.label)
    }

    @Test fun aReplacedDraftIsAskedAgain() {
        val asked = question(draft = composing("unfinished"))
        val recreated = composing("unfinished")
        assertNotSame(asked.approval.drafts.single().draft.owner, recreated.owner)
        val again = reask(asked, recreated)
        assertTrue(again.reasked)
        assertSame(recreated.owner, again.approval.drafts.single().draft.owner)
    }

    @Test fun aDraftSentWhileTheQuestionWasOpenLetsHomeGo() {
        val draft = composing("unfinished")
        val asked = question(draft = draft)
        draft.clear()
        // Nothing unsent is left to lose, so the close Home would perform discards nothing.
        assertSame(HomeCloseStep.Leave, answer(asked, ConnectionPhase.Failed, draft))
    }

    @Test fun aSessionThatParksAgainKeepsItsDraftInsteadOfAskingAgain() {
        val draft = composing("unfinished")
        val asked = question(draft, ConnectionPhase.Failed)
        // Home parks a connected session, so the answer's discard no longer applies to anything.
        assertSame(HomeCloseStep.Leave, answer(asked, ConnectionPhase.Connected, draft))
        assertEquals("unfinished", draft.note)
        assertSame(HomeCloseStep.Leave, answer(asked, ConnectionPhase.Parked, draft))
        assertEquals("unfinished", draft.note)
    }

    @Test fun aSessionClosedWhileTheQuestionWasOpenLetsHomeGo() {
        val draft = composing("unfinished")
        val asked = question(draft = draft)
        assertSame(HomeCloseStep.Leave, answer(asked, null, null))
        assertEquals("unfinished", draft.note)
    }

    @Test fun theQuestionNamesTheSessionItsPaneAndTheDraftText() {
        assertEquals(
            "Leaving test@draft-loss.invalid · work for Home closes this session and discards " +
                "1 unsent draft.\n\n" +
                "work › 1 › shell\n“unfinished”",
            messageOf(question(draft = composing("unfinished"))),
        )
    }

    @Test fun anAttachmentIsNamedInTheQuestion() {
        val draft = composing("unfinished")
        draft.png = byteArrayOf(1)
        val screenshot = messageOf(question(draft = draft))
        assertTrue(screenshot.endsWith("work › 1 › shell\n“unfinished”\nScreenshot attached"))
        draft.png = null
        draft.file = DraftFile("notes.txt", byteArrayOf(2))
        val file = messageOf(question(draft = draft))
        assertTrue(file.endsWith("“unfinished”\nnotes.txt attached"))
    }

    @Test fun aDraftWithOnlyAnAttachmentQuotesNoText() {
        val draft = composing()
        draft.file = DraftFile("notes.txt", byteArrayOf(2))
        val message = messageOf(question(draft = draft))
        assertTrue(message.endsWith("work › 1 › shell\nnotes.txt attached"))
        assertFalse(message.contains("“"))
    }

    @Test fun aLongDraftIsQuotedUpToTheLimitAndMarkedAsShortened() {
        val note = "y".repeat(DraftQuote.LIMIT + 40)
        val message = messageOf(question(draft = composing(note)))
        val quoted = quote(message)
        assertEquals(DraftQuote.LIMIT, quoted.removeSuffix("…").length)
        assertTrue(quoted.endsWith("…"))
        assertTrue(note.startsWith(quoted.removeSuffix("…")))
        assertFalse("the question shows no more than the quote", message.contains(note))
    }

    @Test fun anEditPastTheQuoteIsStillAskedAgain() {
        val head = "y".repeat(DraftQuote.LIMIT)
        val draft = composing("$head then ship")
        val asked = question(draft = draft)
        assertFalse(messageOf(asked).contains("then ship"))
        draft.note = "$head then ship it"
        val again = reask(asked, draft)
        assertTrue(again.reasked)
        assertEquals("$head then ship it", again.approval.drafts.single().draft.note)
        assertSame(HomeCloseStep.Leave, answer(again, ConnectionPhase.Failed, draft))
    }

    @Test fun aRefusedAnswerIsAskedAgainAboutTheCurrentText() {
        val draft = composing("unfinished")
        val asked = question(draft = draft)
        val answered = messageOf(asked)
        assertFalse(answered.startsWith(DraftLossQuestion.HOME_CLOSE_REASKED))
        draft.note = "unfinished, then ship"
        val message = messageOf(reask(asked, draft))
        assertTrue(message.startsWith(DraftLossQuestion.HOME_CLOSE_REASKED))
        assertTrue(message.contains("“unfinished, then ship”"))
        assertFalse(message.contains("“unfinished”"))
        assertTrue("the answered question keeps the text it was asked with", answered.contains("“unfinished”"))
    }
}
