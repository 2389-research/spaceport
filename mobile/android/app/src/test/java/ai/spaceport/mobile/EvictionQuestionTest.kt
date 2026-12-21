// ABOUTME: Pins the words an Android open asks before it discards a retained unsent draft.
// ABOUTME: Covers the victim, the sessions that stay, the draft line and a changed draft.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class EvictionQuestionTest {
    private val work = HostProfile("build-7.invalid", 22, "test", "api")
    private val lab = HostProfile("build-7.invalid", 22, "test", "web")
    private val spare = HostProfile("build-7.invalid", 22, "test", "spare")
    private val extra = HostProfile("build-7.invalid", 22, "test", "extra")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = ""): SessionDraft =
        SessionDraft().apply {
            present(pane, "build-7.invalid › api › workspace api › tab 1 › shell")
            note = text
        }

    private fun approvalOf(opening: HostProfile, order: List<HostProfile>): DraftLossApproval {
        val victim = RetainedSessions.evicted(order, opening)
        val approval =
            victim?.let { DraftLossPolicy.preflight(DraftLossAction.Open(opening, it), drafts::get) }
        assertNotNull("expected an eviction approval for $opening", approval)
        return approval as DraftLossApproval
    }

    private fun question(opening: HostProfile, order: List<HostProfile>): DraftLossQuestion =
        DraftLossQuestion.of(
            approvalOf(opening, order),
            labelOf = { drafts[it]?.label.orEmpty() },
            order = order,
        )

    @Test fun aThirdOpenNamesTheVictimAndTheSessionThatStays() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing("later")
        val asked = question(spare, listOf(work, lab))
        assertEquals("Discard the least recently used session’s draft?", asked.title)
        assertEquals("Open and Discard", asked.confirm)
        assertEquals(
            "Spaceport keeps 2 sessions connected. Opening test@build-7.invalid · spare ends the least recently " +
                "used session, test@build-7.invalid · api, and discards its unsent draft. " +
                "test@build-7.invalid · web stays open.",
            asked.message,
        )
    }

    @Test fun everyRetainedSessionThatStaysIsNamed() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing()
        drafts[extra] = composing()
        val asked = question(spare, listOf(work, lab, extra))
        assertTrue(
            asked.message,
            asked.message.endsWith(
                "test@build-7.invalid · web and test@build-7.invalid · extra stay open."
            ),
        )
    }

    @Test fun theDraftLineNamesTheVictimItsPaneItsTextAndItsFile() {
        val draft = composing("unfinished")
        draft.file = DraftFile("notes.txt", byteArrayOf(1))
        drafts[work] = draft
        drafts[lab] = composing()
        val line = question(spare, listOf(work, lab)).drafts.single()
        assertEquals("test@build-7.invalid · api", line.who)
        assertEquals("build-7.invalid › api › workspace api › tab 1 › shell", line.destination)
        assertEquals("unfinished", line.text)
        assertEquals(DraftLossQuestion.Attachment.File("notes.txt"), line.attachment)
    }

    @Test fun aScreenshotAloneIsTheWholeDraftLine() {
        val draft = composing()
        draft.png = byteArrayOf(1, 2)
        drafts[work] = draft
        drafts[lab] = composing()
        val line = question(spare, listOf(work, lab)).drafts.single()
        assertEquals("", line.text)
        assertEquals(DraftLossQuestion.Attachment.Screenshot, line.attachment)
    }

    @Test fun aDraftTypedBeforeAPaneWasChosenSaysSo() {
        val draft = SessionDraft().apply { note = "unfinished" }
        drafts[work] = draft
        drafts[lab] = composing()
        val line = question(spare, listOf(work, lab)).drafts.single()
        assertEquals("No pane chosen", line.destination)
        assertEquals(DraftLossQuestion.Attachment.None, line.attachment)
    }

    @Test fun aTextOnlyDraftCarriesNoAttachment() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing()
        val line = question(spare, listOf(work, lab)).drafts.single()
        assertEquals(DraftLossQuestion.Attachment.None, line.attachment)
    }

    @Test fun theQuestionKeepsTheDraftItWasAskedWith() {
        val victim = composing("unfinished")
        drafts[work] = victim
        drafts[lab] = composing()
        val order = listOf(work, lab)
        val approval = approvalOf(spare, order)
        val asked = DraftLossQuestion.of(approval, labelOf = { drafts[it]?.label.orEmpty() }, order = order)
        victim.note = "unfinished, then ship"
        assertEquals("unfinished", asked.drafts.single().text)
        val victimNow = requireNotNull(RetainedSessions.evicted(order, spare)) { "expected a victim" }
        assertFalse(
            "A changed draft refuses the answer the question was asked with",
            DraftLossPolicy.permits(approval, DraftLossAction.Open(spare, victimNow), drafts::get),
        )
    }
}
