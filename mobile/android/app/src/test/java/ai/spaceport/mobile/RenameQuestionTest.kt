// ABOUTME: Pins the question an Android rename asks before it discards a retained unsent draft.
// ABOUTME: Covers the reviewed copy, the quoted draft, the bounded quote and a changed draft.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class RenameQuestionTest {
    private val api = HostProfile("build-7.invalid", 22, "test", "api")
    private val renamed = api.copy(session = "api-2")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = ""): SessionDraft =
        SessionDraft().apply {
            present(pane, "test@build-7.invalid · api · workspace api › tab 1 › shell")
            note = text
        }

    private fun approvalOf(): DraftLossApproval {
        val approval = DraftLossPolicy.preflight(DraftLossAction.Rename(api, renamed), drafts::get)
        assertNotNull("expected an approval to rename api to api-2", approval)
        return approval as DraftLossApproval
    }

    private fun question(destination: String = drafts[api]?.label.orEmpty()): DraftLossQuestion =
        DraftLossQuestion.of(approvalOf(), labelOf = { destination })

    private fun quote(text: String): String = text.substringAfter("“").substringBefore("”")

    @Test fun theQuestionNamesTheOlderConnectionAndTheOneDraftItDiscards() {
        drafts[api] = composing("unfinished")
        val asked = question()
        assertEquals("Save the rename and discard a draft?", asked.title)
        assertEquals("Save and Discard", asked.confirm)
        assertEquals(
            "Saving the new name ends the older connection to test@build-7.invalid · api and " +
                "discards its unsent draft. The saved session keeps its place in Home.\n\n" +
                "test@build-7.invalid · api · workspace api › tab 1 › shell\n“unfinished”",
            asked.message,
        )
    }

    @Test fun aRefusedAnswerSaysTheRenameDidNotHappen() {
        drafts[api] = composing("unfinished")
        assertEquals(
            "Nothing was renamed. The name, session or draft changed. Rename it again.",
            question().refused,
        )
    }

    @Test fun aDraftWrittenBeforeAPaneWasChosenShowsNoPaneLine() {
        drafts[api] = composing("unfinished")
        val asked = question(destination = "")
        assertFalse("there is no pane to name", asked.message.contains("\n\n\n"))
        assertTrue(asked.message.endsWith("“unfinished”"))
    }

    @Test fun theDraftLineNamesItsFile() {
        val draft = composing("unfinished")
        draft.file = DraftFile("notes.txt", byteArrayOf(1))
        drafts[api] = draft
        assertTrue(question().message.endsWith("“unfinished”\nnotes.txt attached"))
    }

    @Test fun aScreenshotAloneIsTheWholeDraft() {
        val draft = composing()
        draft.png = byteArrayOf(1, 2)
        drafts[api] = draft
        val asked = question().message
        assertFalse("there is no text to quote", asked.contains("“"))
        assertTrue(asked.endsWith("Screenshot attached"))
    }

    @Test fun aLongDraftIsQuotedUpToTheLimitAndMarkedAsShortened() {
        val note = "z".repeat(DraftQuote.LIMIT + 40)
        drafts[api] = composing(note)
        val asked = question().message
        val quoted = quote(asked)
        assertEquals(DraftQuote.LIMIT, quoted.removeSuffix("…").length)
        assertTrue(quoted.endsWith("…"))
        assertFalse("the question shows no more than the quote", asked.contains(note))
    }

    @Test fun theQuestionKeepsTheDraftItWasAskedWith() {
        val draft = composing("unfinished")
        drafts[api] = draft
        val approval = approvalOf()
        val asked = DraftLossQuestion.of(approval, labelOf = { draft.label })
        draft.note = "unfinished, then ship"
        assertTrue(asked.message.contains("“unfinished”"))
        assertFalse(
            "a changed draft refuses the answer it was asked with",
            DraftLossPolicy.permits(approval, DraftLossAction.Rename(api, renamed), drafts::get),
        )
    }
}
