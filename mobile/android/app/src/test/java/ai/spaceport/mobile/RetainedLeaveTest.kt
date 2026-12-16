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

    private fun preflight(
        action: RetainedLeave.Action,
        host: HostProfile,
    ): RetainedLeave.Approval? = RetainedLeave.preflight(action, host, drafts::get)

    private fun approvalOf(
        action: RetainedLeave.Action,
        host: HostProfile,
    ): RetainedLeave.Approval {
        val approval = preflight(action, host)
        assertNotNull("expected a $action approval for $host", approval)
        return approval as RetainedLeave.Approval
    }

    private fun permits(
        approval: RetainedLeave.Approval,
        action: RetainedLeave.Action,
        host: HostProfile,
    ): Boolean = RetainedLeave.permits(approval, action, host, drafts::get)

    @Test fun aSessionThisPhoneDoesNotRetainAsksNothing() {
        assertNull(preflight(RetainedLeave.Action.Forget, work))
        assertNull(preflight(RetainedLeave.Action.Disconnect, work))
    }

    @Test fun aCleanRetainedSessionAsksNothingBeforeItGoes() {
        drafts[work] = composing()
        assertNull(preflight(RetainedLeave.Action.Forget, work))
        assertNull(preflight(RetainedLeave.Action.Disconnect, work))
    }

    @Test fun forgettingASessionNamesItsOwnUnsentDraft() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val approval = approvalOf(RetainedLeave.Action.Forget, work)
        assertEquals(RetainedLeave.Action.Forget, approval.action)
        assertEquals(work, approval.host)
        assertSame(draft.owner, approval.draft.owner)
        assertEquals(pane, approval.draft.destination)
        assertEquals("unfinished", approval.draft.note)
        assertNull(approval.draft.file)
        assertNull(approval.draft.png)
        assertEquals("unfinished", draft.note)
        assertTrue(draft.canSend(pane))
    }

    @Test fun askingTwiceReadsTheSameApprovalWithoutChangingAnything() {
        drafts[work] = composing("unfinished")
        val first = approvalOf(RetainedLeave.Action.Forget, work)
        val second = approvalOf(RetainedLeave.Action.Forget, work)
        assertEquals(first.action, second.action)
        assertEquals(first.host, second.host)
        assertSame(first.draft.owner, second.draft.owner)
        assertEquals(first.draft.destination, second.draft.destination)
        assertEquals(first.draft.note, second.draft.note)
        assertEquals("unfinished", drafts.getValue(work).note)
    }

    @Test fun anApprovalAnswersOnlyTheLeaveItWasAskedFor() {
        drafts[work] = composing("unfinished")
        val forForget = approvalOf(RetainedLeave.Action.Forget, work)
        val forDisconnect = approvalOf(RetainedLeave.Action.Disconnect, work)
        assertSame(forForget.draft.owner, forDisconnect.draft.owner)
        assertEquals(forForget.draft.note, forDisconnect.draft.note)
        assertTrue(permits(forForget, RetainedLeave.Action.Forget, work))
        assertFalse(permits(forForget, RetainedLeave.Action.Disconnect, work))
        assertTrue(permits(forDisconnect, RetainedLeave.Action.Disconnect, work))
        assertFalse(permits(forDisconnect, RetainedLeave.Action.Forget, work))
    }

    @Test fun anotherSessionsApprovalCannotEndThisOne() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing("unfinished")
        val forLab = approvalOf(RetainedLeave.Action.Forget, lab)
        assertEquals(lab, forLab.host)
        assertFalse(permits(forLab, RetainedLeave.Action.Forget, work))
        assertTrue(permits(forLab, RetainedLeave.Action.Forget, lab))
        assertEquals("unfinished", drafts.getValue(work).note)
    }

    @Test fun anEditedSessionProfileIsADifferentLeave() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(RetainedLeave.Action.Forget, work)
        val edited = work.copy(session = "work-renamed")
        assertFalse(permits(approval, RetainedLeave.Action.Forget, edited))
        assertTrue(permits(approval, RetainedLeave.Action.Forget, work))
    }

    @Test fun aParkedSessionLeftBehindAsksNothingAndKeepsItsDraft() {
        val parked = composing("parked work")
        drafts[work] = parked
        // Ending another session never asks about, or touches, the draft a parked session keeps.
        assertNull(preflight(RetainedLeave.Action.Disconnect, lab))
        assertNull(preflight(RetainedLeave.Action.Forget, lab))
        assertEquals("parked work", parked.note)
        assertTrue(parked.canSend(pane))
        assertEquals(setOf(work), drafts.keys)
    }

    @Test fun editingTheDraftRefusesTheApproval() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val approval = approvalOf(RetainedLeave.Action.Forget, work)
        draft.note = "unfinished, then ship"
        assertFalse(permits(approval, RetainedLeave.Action.Forget, work))
        assertEquals("unfinished, then ship", draft.note)
        draft.note = "unfinished"
        assertTrue("Restoring the text revives the same answer", permits(approval, RetainedLeave.Action.Forget, work))
    }

    @Test fun retargetingTheDraftRefusesTheApproval() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val approval = approvalOf(RetainedLeave.Action.Disconnect, work)
        draft.retarget(otherPane, "work › 2 › shell")
        assertFalse(permits(approval, RetainedLeave.Action.Disconnect, work))
        assertEquals(otherPane, draft.destination)
        draft.retarget(pane, "work › 1 › shell")
        assertTrue("Returning to the approved pane revives the answer", permits(approval, RetainedLeave.Action.Disconnect, work))
    }

    @Test fun aScreenshotOnlyDraftAsks() {
        val draft = composing()
        draft.png = byteArrayOf(1)
        drafts[work] = draft
        val approval = approvalOf(RetainedLeave.Action.Forget, work)
        assertSame(draft.png, approval.draft.png)
        assertEquals("", approval.draft.note)
    }

    @Test fun replacingTheAttachmentRefusesTheApproval() {
        val draft = composing("attached")
        draft.file = DraftFile("notes.txt", byteArrayOf(2))
        drafts[work] = draft
        val approval = approvalOf(RetainedLeave.Action.Forget, work)
        draft.file = DraftFile("notes.txt", byteArrayOf(2))
        assertFalse(permits(approval, RetainedLeave.Action.Forget, work))
    }

    @Test fun aSentOrClearedDraftRefusesTheApproval() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val approval = approvalOf(RetainedLeave.Action.Forget, work)
        draft.clear()
        assertNull(preflight(RetainedLeave.Action.Forget, work))
        assertFalse(permits(approval, RetainedLeave.Action.Forget, work))
    }

    @Test fun aClosedSessionRefusesTheApproval() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(RetainedLeave.Action.Disconnect, work)
        drafts.remove(work)
        assertFalse(permits(approval, RetainedLeave.Action.Disconnect, work))
    }

    @Test fun aRecreatedSessionDraftRefusesTheApproval() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(RetainedLeave.Action.Forget, work)
        val recreated = composing("unfinished")
        assertNotSame(approval.draft.owner, recreated.owner)
        drafts[work] = recreated
        assertFalse(permits(approval, RetainedLeave.Action.Forget, work))
        val recreatedApproval = approvalOf(RetainedLeave.Action.Forget, work)
        assertNotSame(approval.draft.owner, recreatedApproval.draft.owner)
        assertTrue(permits(recreatedApproval, RetainedLeave.Action.Forget, work))
    }
}
