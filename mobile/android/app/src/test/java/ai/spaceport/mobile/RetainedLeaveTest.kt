// ABOUTME: Pins the approval an explicit Android session leave needs before it discards a draft.
// ABOUTME: Covers forget and disconnect, other sessions, edits, retargets and recreated drafts.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class RetainedLeaveTest {
    private val work = HostProfile("draft-loss.invalid", 22, "test", "work")
    private val lab = HostProfile("draft-loss.invalid", 22, "test", "lab")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val otherPane = pane.copy(paneId = "pane-B")
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = "", target: InputTarget = pane): SessionDraft =
        SessionDraft().apply {
            present(target, "work › 1 › shell")
            note = text
        }

    private fun preflight(action: DraftLossAction): DraftLossApproval? =
        DraftLossPolicy.preflight(action, drafts::get)

    private fun approvalOf(action: DraftLossAction): DraftLossApproval {
        val approval = preflight(action)
        assertNotNull("expected an approval for $action", approval)
        return approval as DraftLossApproval
    }

    private fun permits(approval: DraftLossApproval, now: DraftLossAction): Boolean =
        DraftLossPolicy.permits(approval, now, drafts::get)

    @Test fun aSessionThisPhoneDoesNotRetainAsksNothing() {
        assertNull(preflight(DraftLossAction.Remove(work)))
        assertNull(preflight(DraftLossAction.Disconnect(work)))
    }

    @Test fun aCleanRetainedSessionAsksNothingBeforeItGoes() {
        drafts[work] = composing()
        assertNull(preflight(DraftLossAction.Remove(work)))
        assertNull(preflight(DraftLossAction.Disconnect(work)))
    }

    @Test fun forgettingASessionNamesItsOwnUnsentDraft() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val approval = approvalOf(DraftLossAction.Remove(work))
        val action = approval.action as DraftLossAction.Remove
        val entry = approval.drafts.single()
        assertEquals(work, action.host)
        assertEquals(work, entry.host)
        assertSame(draft.owner, entry.draft.owner)
        assertEquals(pane, entry.draft.destination)
        assertEquals("unfinished", entry.draft.note)
        assertNull(entry.draft.file)
        assertNull(entry.draft.png)
        assertEquals("unfinished", draft.note)
        assertTrue(draft.canSend(pane))
    }

    @Test fun askingTwiceReadsTheSameApprovalWithoutChangingAnything() {
        drafts[work] = composing("unfinished")
        val first = approvalOf(DraftLossAction.Remove(work))
        val second = approvalOf(DraftLossAction.Remove(work))
        assertEquals(first.action, second.action)
        assertSame(first.drafts.single().draft.owner, second.drafts.single().draft.owner)
        assertEquals(first.drafts.single().draft.destination, second.drafts.single().draft.destination)
        assertEquals(first.drafts.single().draft.note, second.drafts.single().draft.note)
        assertEquals("unfinished", drafts.getValue(work).note)
    }

    @Test fun anApprovalAnswersOnlyTheLeaveItWasAskedFor() {
        drafts[work] = composing("unfinished")
        val forForget = approvalOf(DraftLossAction.Remove(work))
        val forDisconnect = approvalOf(DraftLossAction.Disconnect(work))
        assertSame(forForget.drafts.single().draft.owner, forDisconnect.drafts.single().draft.owner)
        assertEquals(forForget.drafts.single().draft.note, forDisconnect.drafts.single().draft.note)
        assertTrue(permits(forForget, DraftLossAction.Remove(work)))
        assertFalse(permits(forForget, DraftLossAction.Disconnect(work)))
        assertTrue(permits(forDisconnect, DraftLossAction.Disconnect(work)))
        assertFalse(permits(forDisconnect, DraftLossAction.Remove(work)))
    }

    @Test fun anotherSessionsApprovalCannotEndThisOne() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing("unfinished")
        val forLab = approvalOf(DraftLossAction.Remove(lab))
        assertEquals(lab, (forLab.action as DraftLossAction.Remove).host)
        assertFalse(permits(forLab, DraftLossAction.Remove(work)))
        assertTrue(permits(forLab, DraftLossAction.Remove(lab)))
        assertEquals("unfinished", drafts.getValue(work).note)
    }

    @Test fun anEditedSessionProfileIsADifferentLeave() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(DraftLossAction.Remove(work))
        val edited = work.copy(session = "work-renamed")
        assertFalse(permits(approval, DraftLossAction.Remove(edited)))
        assertTrue(permits(approval, DraftLossAction.Remove(work)))
    }

    @Test fun aParkedSessionLeftBehindAsksNothingAndKeepsItsDraft() {
        val parked = composing("parked work")
        drafts[work] = parked
        // Ending another session never asks about, or touches, the draft a parked session keeps.
        assertNull(preflight(DraftLossAction.Disconnect(lab)))
        assertNull(preflight(DraftLossAction.Remove(lab)))
        assertEquals("parked work", parked.note)
        assertTrue(parked.canSend(pane))
        assertEquals(setOf(work), drafts.keys)
    }

    @Test fun editingTheDraftRefusesTheApproval() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val approval = approvalOf(DraftLossAction.Remove(work))
        draft.note = "unfinished, then ship"
        assertFalse(permits(approval, DraftLossAction.Remove(work)))
        assertEquals("unfinished, then ship", draft.note)
        draft.note = "unfinished"
        assertTrue("Restoring the text revives the same answer", permits(approval, DraftLossAction.Remove(work)))
    }

    @Test fun retargetingTheDraftRefusesTheApproval() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val approval = approvalOf(DraftLossAction.Disconnect(work))
        draft.retarget(otherPane, "work › 2 › shell")
        assertFalse(permits(approval, DraftLossAction.Disconnect(work)))
        assertEquals(otherPane, draft.destination)
        draft.retarget(pane, "work › 1 › shell")
        assertTrue("Returning to the approved pane revives the answer", permits(approval, DraftLossAction.Disconnect(work)))
    }

    @Test fun aScreenshotOnlyDraftAsks() {
        val draft = composing()
        draft.png = byteArrayOf(1)
        drafts[work] = draft
        val entry = approvalOf(DraftLossAction.Remove(work)).drafts.single()
        assertSame(draft.png, entry.draft.png)
        assertEquals("", entry.draft.note)
    }

    @Test fun replacingTheAttachmentRefusesTheApproval() {
        val draft = composing("attached")
        draft.file = DraftFile("notes.txt", byteArrayOf(2))
        drafts[work] = draft
        val approval = approvalOf(DraftLossAction.Remove(work))
        draft.file = DraftFile("notes.txt", byteArrayOf(2))
        assertFalse(permits(approval, DraftLossAction.Remove(work)))
    }

    @Test fun aSentOrClearedDraftRefusesTheApproval() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val approval = approvalOf(DraftLossAction.Remove(work))
        draft.clear()
        assertNull(preflight(DraftLossAction.Remove(work)))
        assertFalse(permits(approval, DraftLossAction.Remove(work)))
    }

    @Test fun aClosedSessionRefusesTheApproval() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(DraftLossAction.Disconnect(work))
        drafts.remove(work)
        assertFalse(permits(approval, DraftLossAction.Disconnect(work)))
    }

    @Test fun aRecreatedSessionDraftRefusesTheApproval() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(DraftLossAction.Remove(work))
        val recreated = composing("unfinished")
        assertNotSame(approval.drafts.single().draft.owner, recreated.owner)
        drafts[work] = recreated
        assertFalse(permits(approval, DraftLossAction.Remove(work)))
        val recreatedApproval = approvalOf(DraftLossAction.Remove(work))
        assertNotSame(approval.drafts.single().draft.owner, recreatedApproval.drafts.single().draft.owner)
        assertTrue(permits(recreatedApproval, DraftLossAction.Remove(work)))
    }
}
