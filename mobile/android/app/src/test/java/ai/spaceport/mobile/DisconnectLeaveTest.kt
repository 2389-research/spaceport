// ABOUTME: Pins the question an explicit Android Disconnect asks before it discards a draft.
// ABOUTME: Covers the clean leave, changed drafts, a bounded quote and a recreated session.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class DisconnectLeaveTest {
    private val work = HostProfile("draft-loss.invalid", 22, "test", "work")
    private val lab = HostProfile("draft-loss.invalid", 22, "test", "lab")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val otherPane = pane.copy(paneId = "pane-B")
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = ""): SessionDraft =
        SessionDraft().apply {
            present(pane, "work › 1 › shell")
            note = text
        }

    private fun preflight(host: HostProfile = work): DisconnectStep =
        DraftLossDisconnect.preflight(host, drafts::get)

    private fun question(host: HostProfile = work): DisconnectStep.Ask {
        val step = preflight(host)
        assertTrue("expected a question for $host, got $step", step is DisconnectStep.Ask)
        return step as DisconnectStep.Ask
    }

    private fun answer(asked: DisconnectStep.Ask, host: HostProfile = work): DisconnectStep =
        DraftLossDisconnect.answer(asked, host, drafts::get)

    private fun messageOf(asked: DisconnectStep.Ask): String =
        DraftLossQuestion.of(
            asked.approval,
            labelOf = { asked.label },
            askedAgain = asked.reasked,
        ).message

    private fun quote(message: String): String = message.substringAfter("“").substringBefore("”")

    private fun reask(asked: DisconnectStep.Ask, host: HostProfile = work): DisconnectStep.Ask {
        val step = answer(asked, host)
        assertTrue("expected a fresh question for $host, got $step", step is DisconnectStep.Ask)
        return step as DisconnectStep.Ask
    }

    @Test fun aSessionThisPhoneDoesNotRetainDisconnectsWithoutAQuestion() {
        assertSame(DisconnectStep.Disconnect, preflight())
        assertSame(DisconnectStep.Disconnect, preflight(lab))
    }

    @Test fun aSessionWithNothingUnsentDisconnectsWithoutAQuestion() {
        drafts[work] = composing()
        assertSame(DisconnectStep.Disconnect, preflight())
    }

    @Test fun anUnsentDraftIsNamedInTheQuestionAndNothingLeavesYet() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val asked = question()
        val action = asked.approval.action as DraftLossAction.Disconnect
        val entry = asked.approval.drafts.single()
        assertEquals(work, action.host)
        assertEquals(work, entry.host)
        assertSame(draft.owner, entry.draft.owner)
        assertEquals("unfinished", entry.draft.note)
        assertEquals("work › 1 › shell", asked.label)
        assertFalse(asked.reasked)
        assertEquals("unfinished", draft.note)
        assertTrue(draft.canSend(pane))
    }

    @Test fun answeringTheQuestionWithTheSameDraftDisconnects() {
        drafts[work] = composing("unfinished")
        assertSame(DisconnectStep.Disconnect, answer(question()))
        assertEquals("unfinished", drafts.getValue(work).note)
    }

    @Test fun anEditedDraftIsAskedAgainAndStaysWithThePerson() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val asked = question()
        draft.note = "unfinished, then ship"
        val again = reask(asked)
        assertTrue(again.reasked)
        assertEquals("unfinished, then ship", again.approval.drafts.single().draft.note)
        assertEquals("unfinished, then ship", draft.note)
        assertTrue(draft.canSend(pane))
        assertSame(DisconnectStep.Disconnect, answer(again))
    }

    @Test fun aRetargetedDraftIsAskedAgain() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val asked = question()
        draft.retarget(otherPane, "work › 2 › shell")
        val again = reask(asked)
        assertTrue(again.reasked)
        assertEquals(otherPane, again.approval.drafts.single().draft.destination)
        assertEquals("work › 2 › shell", again.label)
    }

    @Test fun aRecreatedDraftIsAskedAgain() {
        drafts[work] = composing("unfinished")
        val asked = question()
        val recreated = composing("unfinished")
        assertNotSame(asked.approval.drafts.single().draft.owner, recreated.owner)
        drafts[work] = recreated
        val again = reask(asked)
        assertTrue(again.reasked)
        assertSame(recreated.owner, again.approval.drafts.single().draft.owner)
    }

    @Test fun aDraftSentWhileTheQuestionWasOpenInvalidatesTheAnswer() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val asked = question()
        draft.clear()
        assertSame(DisconnectStep.Stay, answer(asked))
    }

    @Test fun aClosedSessionLosesNothingAndIsNotAskedAgain() {
        drafts[work] = composing("unfinished")
        val asked = question()
        drafts.remove(work)
        assertSame(DisconnectStep.Stay, answer(asked))
        drafts[work] = composing()
        assertSame(DisconnectStep.Stay, answer(asked))
    }

    @Test fun anAnswerForOneSessionAsksAgainBeforeEndingAnother() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing("lab work")
        val asked = question()
        val forLab = reask(asked, lab)
        assertEquals(lab, (forLab.approval.action as DraftLossAction.Disconnect).host)
        assertEquals("lab work", forLab.approval.drafts.single().draft.note)
        assertEquals(work, (asked.approval.action as DraftLossAction.Disconnect).host)
        assertEquals("unfinished", drafts.getValue(work).note)
        val reasked = messageOf(forLab)
        assertTrue(reasked.startsWith(DraftLossQuestion.DISCONNECT_REASKED))
        assertTrue(reasked.contains("“lab work”"))
    }

    @Test fun aReaskReadsTheSameWhetherTheSessionOrTheDraftChanged() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing("lab work")
        val asked = question()
        val afterSession = messageOf(reask(asked, lab))
        drafts.getValue(work).note = "unfinished, then ship"
        val afterDraft = messageOf(reask(asked))
        assertEquals(
            "one wording covers both reasons, so it names neither alone",
            afterSession.substringBefore("\n\n"),
            afterDraft.substringBefore("\n\n"),
        )
        assertTrue(
            "the wording covers a changed session",
            DraftLossQuestion.DISCONNECT_REASKED.contains("session"),
        )
    }

    @Test fun theQuestionNamesTheSessionItsPaneAndTheDraftText() {
        drafts[work] = composing("unfinished")
        assertEquals(
            "Disconnecting from test@draft-loss.invalid · work discards 1 unsent draft. " +
                "Its Herdr session keeps running on the host.\n\n" +
                "work › 1 › shell\n“unfinished”",
            messageOf(question()),
        )
    }

    @Test fun theQuestionQuotesAShortDraftWhole() {
        val note = "z".repeat(DraftQuote.LIMIT)
        drafts[work] = composing(note)
        assertEquals(note, quote(messageOf(question())))
    }

    @Test fun aLongDraftIsQuotedUpToTheLimitAndMarkedAsShortened() {
        val note = "y".repeat(DraftQuote.LIMIT + 40)
        drafts[work] = composing(note)
        val message = messageOf(question())
        val quoted = quote(message)
        assertEquals(
            "a shortened quote stops at the limit",
            DraftQuote.LIMIT,
            quoted.removeSuffix("…").length,
        )
        assertTrue("a shortened quote says so", quoted.endsWith("…"))
        assertTrue(note.startsWith(quoted.removeSuffix("…")))
        assertFalse("the question shows no more than the quote", message.contains(note))
    }

    @Test fun aQuoteOfEmojiStopsWithoutSplittingAPair() {
        val note = "a" + "👍".repeat(DraftQuote.LIMIT)
        drafts[work] = composing(note)
        val quoted = quote(messageOf(question())).removeSuffix("…")
        assertEquals(DraftQuote.LIMIT, quoted.codePointCount(0, quoted.length))
        assertFalse("the quote halves no emoji", quoted.last().isHighSurrogate())
        assertTrue(note.startsWith(quoted))
    }

    @Test fun anEditPastTheQuoteIsStillAskedAgain() {
        val head = "y".repeat(DraftQuote.LIMIT)
        val draft = composing("$head then ship")
        drafts[work] = draft
        val asked = question()
        assertFalse(messageOf(asked).contains("then ship"))
        draft.note = "$head then ship it"
        val again = reask(asked)
        assertTrue(again.reasked)
        assertEquals("$head then ship it", again.approval.drafts.single().draft.note)
        assertSame(DisconnectStep.Disconnect, answer(again))
    }

    @Test fun anAttachmentIsNamedInTheQuestion() {
        val draft = composing("unfinished")
        drafts[work] = draft
        draft.png = byteArrayOf(1)
        val screenshot = messageOf(question())
        assertTrue(screenshot.endsWith("work › 1 › shell\n“unfinished”\nScreenshot attached"))
        draft.png = null
        draft.file = DraftFile("notes.txt", byteArrayOf(2))
        val file = messageOf(question())
        assertTrue(file.endsWith("“unfinished”\nnotes.txt attached"))
    }

    @Test fun aRefusedAnswerIsAskedAgainAboutTheCurrentText() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val asked = question()
        val answered = messageOf(asked)
        assertFalse(answered.startsWith(DraftLossQuestion.DISCONNECT_REASKED))
        draft.note = "unfinished, then ship"
        val message = messageOf(reask(asked))
        assertTrue(message.startsWith(DraftLossQuestion.DISCONNECT_REASKED))
        assertTrue(message.contains("“unfinished, then ship”"))
        assertFalse(message.contains("“unfinished”"))
        assertTrue("the answered question keeps the text it was asked with", answered.contains("“unfinished”"))
    }
}
