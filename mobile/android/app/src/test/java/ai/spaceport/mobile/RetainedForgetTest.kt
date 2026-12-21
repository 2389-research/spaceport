// ABOUTME: Pins the single approval an Android multi-session forget needs before it discards drafts.
// ABOUTME: Covers endpoint siblings, a grown or shrunken batch and one changed draft refusing all.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class RetainedForgetTest {
    private val work = HostProfile("forget-loss.invalid", 22, "test", "work")
    private val lab = HostProfile("forget-loss.invalid", 22, "test", "lab")
    private val sibling = HostProfile("forget-loss.invalid", 22, "ops", "work")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val otherPane = pane.copy(paneId = "pane-B")
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = "", target: InputTarget = pane): SessionDraft =
        SessionDraft().apply {
            present(target, "work › 1 › shell")
            note = text
        }

    private fun preflight(targets: Collection<HostProfile>): DraftLossApproval? =
        DraftLossPolicy.preflight(DraftLossAction.RemoveHost(targets.toSet()), drafts::get)

    private fun approvalOf(targets: Collection<HostProfile>): DraftLossApproval {
        val approval = preflight(targets)
        assertNotNull("expected an approval to forget $targets", approval)
        return approval as DraftLossApproval
    }

    private fun permits(approval: DraftLossApproval, targets: Collection<HostProfile>): Boolean =
        DraftLossPolicy.permits(approval, DraftLossAction.RemoveHost(targets.toSet()), drafts::get)

    @Test fun aBatchWithoutAnUnsentDraftAsksNothing() {
        drafts[work] = composing()
        assertNull(preflight(listOf(work, lab, sibling)))
        assertEquals("", drafts.getValue(work).note)
    }

    @Test fun oneDraftAsksForTheWholeBatch() {
        val draft = composing("unfinished")
        drafts[work] = draft
        val approval = approvalOf(listOf(work, lab, sibling))
        val action = approval.action as DraftLossAction.RemoveHost
        assertEquals(setOf(work, lab, sibling), action.hosts)
        assertEquals(listOf(work), approval.drafts.map { it.host })
        assertSame(draft.owner, approval.drafts.single().draft.owner)
        assertEquals("unfinished", approval.drafts.single().draft.note)
        assertEquals("unfinished", draft.note)
        assertTrue(permits(approval, listOf(work, lab, sibling)))
    }

    @Test fun everyAffectedDraftIsNamed() {
        drafts[work] = composing("work text")
        drafts[lab] = composing("lab text")
        val approval = approvalOf(listOf(work, lab))
        assertEquals(listOf(work, lab), approval.drafts.map { it.host })
        assertEquals(listOf("work text", "lab text"), approval.drafts.map { it.draft.note })
    }

    @Test fun aTargetNamedTwiceAsksOnce() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(listOf(work, work))
        assertEquals(setOf(work), (approval.action as DraftLossAction.RemoveHost).hosts)
        assertEquals(1, approval.drafts.size)
        assertTrue(permits(approval, listOf(work, work)))
    }

    @Test fun aTrustedKeyForgetNamesSiblingAccountsDrafts() {
        drafts[work] = composing("work text")
        drafts[sibling] = composing("ops text")
        val approval = approvalOf(listOf(work, sibling))
        assertEquals(setOf(work, sibling), (approval.action as DraftLossAction.RemoveHost).hosts)
        assertEquals(setOf(work, sibling), approval.drafts.map { it.host }.toSet())
        assertEquals(listOf("work text", "ops text"), approval.drafts.map { it.draft.note })
        assertTrue(permits(approval, listOf(sibling, work)))
    }

    @Test fun aBatchThatGrewIsADifferentForget() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(listOf(work))
        assertFalse(permits(approval, listOf(work, lab)))
        drafts[lab] = composing("typed in lab")
        assertFalse(permits(approval, listOf(work, lab)))
        assertTrue(permits(approval, listOf(work)))
    }

    @Test fun aHostThatSavedAnotherSessionIsADifferentForget() {
        drafts[work] = composing("work text")
        val approval = approvalOf(listOf(work, lab))
        val spare = lab.copy(session = "spare")
        assertFalse("a session saved after the question is not covered", permits(approval, listOf(work, lab, spare)))
        assertTrue(permits(approval, listOf(lab, work)))
    }

    @Test fun aMissingTargetIsNotCovered() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(listOf(work, lab, sibling))
        assertFalse("Forgetting part of the approved batch is another forget", permits(approval, listOf(work, sibling)))
        assertFalse(permits(approval, listOf(work)))
        assertTrue("The batch is these sessions in any order", permits(approval, listOf(lab, sibling, work)))
    }

    @Test fun anEditedTargetIsADifferentForget() {
        drafts[work] = composing("unfinished")
        val approval = approvalOf(listOf(work, lab))
        val edited = work.copy(session = "work-renamed")
        assertFalse(permits(approval, listOf(edited, lab)))
        assertEquals("unfinished", drafts.getValue(work).note)
        assertTrue(permits(approval, listOf(work, lab)))
    }

    @Test fun aCleanTargetThatGainsADraftRefusesTheWholeBatch() {
        drafts[work] = composing("work text")
        val approval = approvalOf(listOf(work, lab))
        assertEquals(listOf(work), approval.drafts.map { it.host })
        drafts[lab] = composing("typed after the approval")
        assertFalse(permits(approval, listOf(work, lab)))
        drafts.remove(lab)
        assertTrue(permits(approval, listOf(work, lab)))
    }

    @Test fun editingOneDraftRefusesTheWholeBatch() {
        drafts[work] = composing("work text")
        val labDraft = composing("lab text")
        drafts[lab] = labDraft
        val approval = approvalOf(listOf(work, lab))
        labDraft.note = "lab text, then ship"
        assertFalse(permits(approval, listOf(work, lab)))
        labDraft.note = "lab text"
        assertTrue("Restoring the text revives the batch", permits(approval, listOf(work, lab)))
    }

    @Test fun retargetingOneDraftRefusesTheWholeBatch() {
        val workDraft = composing("work text")
        drafts[work] = workDraft
        drafts[lab] = composing("lab text")
        val approval = approvalOf(listOf(work, lab))
        workDraft.retarget(otherPane, "work › 2 › shell")
        assertFalse(permits(approval, listOf(work, lab)))
        workDraft.retarget(pane, "work › 1 › shell")
        assertTrue("Returning to the approved pane revives the batch", permits(approval, listOf(work, lab)))
    }

    @Test fun aRecreatedDraftRefusesTheWholeBatch() {
        drafts[work] = composing("work text")
        drafts[lab] = composing("lab text")
        val approval = approvalOf(listOf(work, lab))
        val recreated = composing("work text")
        assertNotSame(approval.drafts.first().draft.owner, recreated.owner)
        drafts[work] = recreated
        assertFalse(permits(approval, listOf(work, lab)))
        assertTrue(permits(approvalOf(listOf(work, lab)), listOf(work, lab)))
    }

    @Test fun aClearedOrClosedDraftRefusesTheWholeBatch() {
        val workDraft = composing("work text")
        drafts[work] = workDraft
        drafts[lab] = composing("lab text")
        val approval = approvalOf(listOf(work, lab))
        workDraft.clear()
        assertFalse(permits(approval, listOf(work, lab)))
        val restored = approvalOf(listOf(work, lab))
        drafts.remove(lab)
        assertFalse(permits(restored, listOf(work, lab)))
    }

    @Test fun anApprovalAnswersOnlyTheActionAsked() {
        drafts[work] = composing("work text")
        val forRemoveHost = approvalOf(listOf(work))
        val forDisconnect = requireNotNull(
            DraftLossPolicy.preflight(DraftLossAction.Disconnect(work), drafts::get)
        )
        assertTrue(permits(forRemoveHost, listOf(work)))
        assertFalse(DraftLossPolicy.permits(forRemoveHost, DraftLossAction.Disconnect(work), drafts::get))
        assertTrue(DraftLossPolicy.permits(forDisconnect, DraftLossAction.Disconnect(work), drafts::get))
        assertFalse(
            DraftLossPolicy.permits(forDisconnect, DraftLossAction.RemoveHost(setOf(work)), drafts::get)
        )
    }
}
