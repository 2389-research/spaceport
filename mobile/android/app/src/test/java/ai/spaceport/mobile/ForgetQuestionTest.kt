// ABOUTME: Pins the question an Android Remove asks before it discards a retained unsent draft.
// ABOUTME: Covers a clean session, the session line, the draft line, a bounded quote and a change.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class ForgetQuestionTest {
    private val api = HostProfile("build-7.invalid", 22, "test", "api")
    private val web = HostProfile("build-7.invalid", 22, "test", "web")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = ""): SessionDraft =
        SessionDraft().apply {
            present(pane, "build-7.invalid › api › workspace api › tab 1 › shell")
            note = text
        }

    private fun preflight(session: HostProfile = api): RetainedForget.Approval? =
        RetainedForget.preflight(RetainedLeave.Action.Forget, listOf(session), drafts::get)

    private fun approvalOf(session: HostProfile = api): RetainedForget.Approval {
        val approval = preflight(session)
        assertNotNull("expected an approval to remove $session", approval)
        return approval as RetainedForget.Approval
    }

    private fun message(session: HostProfile = api): String =
        ForgetQuestion.message(approvalOf(session), session, drafts[session]?.label.orEmpty())

    private fun quote(text: String): String = text.substringAfter("“").substringBefore("”")

    @Test fun aSessionWithNothingUnsentAsksNoQuestion() {
        drafts[api] = composing()
        assertNull("today's removal dialog is unchanged", preflight())
        assertNull(preflight(web))
    }

    @Test fun theQuestionNamesTheSessionAndTheOneDraftItDiscards() {
        drafts[api] = composing("unfinished")
        assertEquals("Remove api and discard its draft?", ForgetQuestion.title(api))
        assertEquals("Remove and Discard", ForgetQuestion.CONFIRM)
        assertEquals("Cancel", ForgetQuestion.CANCEL)
        assertEquals(
            "Removing api from this phone ends its retained session and discards 1 unsent draft. " +
                "Its Herdr session keeps running on the host.\n\n" +
                "build-7.invalid › api › workspace api › tab 1 › shell\n“unfinished”",
            message(),
        )
    }

    @Test fun theDraftLineNamesItsFile() {
        val draft = composing("unfinished")
        draft.file = DraftFile("notes.txt", byteArrayOf(1))
        drafts[api] = draft
        assertTrue(message().endsWith("“unfinished”\nnotes.txt attached"))
    }

    @Test fun aScreenshotAloneIsTheWholeDraft() {
        val draft = composing()
        draft.png = byteArrayOf(1, 2)
        drafts[api] = draft
        val asked = message()
        assertFalse("there is no text to quote", asked.contains("“"))
        assertTrue(asked.endsWith("Screenshot attached"))
    }

    @Test fun aLongDraftIsQuotedUpToTheLimitAndMarkedAsShortened() {
        val note = "y".repeat(DraftQuote.LIMIT + 40)
        drafts[api] = composing(note)
        val asked = message()
        val quoted = quote(asked)
        assertEquals(DraftQuote.LIMIT, quoted.removeSuffix("…").length)
        assertTrue(quoted.endsWith("…"))
        assertFalse("the question shows no more than the quote", asked.contains(note))
    }

    @Test fun theQuestionKeepsTheDraftItWasAskedWith() {
        val draft = composing("unfinished")
        drafts[api] = draft
        val approval = approvalOf()
        val asked = ForgetQuestion.message(approval, api, draft.label)
        draft.note = "unfinished, then ship"
        assertTrue(asked.contains("“unfinished”"))
        val stillApplies = RetainedForget.permits(approval, RetainedLeave.Action.Forget, listOf(api), drafts::get)
        assertFalse("a changed draft refuses the answer it was asked with", stillApplies)
    }
}
