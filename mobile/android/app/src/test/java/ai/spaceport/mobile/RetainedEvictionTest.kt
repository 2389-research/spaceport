// ABOUTME: Pins the approval a third Android session needs before it discards an unsent draft.
// ABOUTME: Covers the victim, cancelled questions, reorders, retargets, edits and recreation.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class RetainedEvictionTest {
    private val work = HostProfile("draft-loss.invalid", 22, "test", "work")
    private val lab = HostProfile("draft-loss.invalid", 22, "test", "lab")
    private val spare = HostProfile("draft-loss.invalid", 22, "test", "spare")
    private val other = HostProfile("draft-loss.invalid", 22, "test", "other")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val otherPane = pane.copy(paneId = "pane-B")
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = "", target: InputTarget = pane): SessionDraft =
        SessionDraft().apply {
            present(target, "work › 1 › shell")
            note = text
        }

    private fun order(vararg hosts: HostProfile): MutableList<HostProfile> = mutableListOf(*hosts)

    private fun preflight(host: HostProfile, order: Collection<HostProfile>): DraftLossApproval? {
        val victim = RetainedSessions.evicted(order, host) ?: return null
        return DraftLossPolicy.preflight(DraftLossAction.Open(host, victim), drafts::get)
    }

    private fun approvalOf(host: HostProfile, order: Collection<HostProfile>): DraftLossApproval {
        val approval = preflight(host, order)
        assertNotNull("expected an eviction approval for $host", approval)
        return approval as DraftLossApproval
    }

    private fun permits(
        approval: DraftLossApproval,
        host: HostProfile,
        order: Collection<HostProfile>,
    ): Boolean {
        val victim = RetainedSessions.evicted(order, host) ?: return false
        return DraftLossPolicy.permits(approval, DraftLossAction.Open(host, victim), drafts::get)
    }

    @Test fun reopeningARetainedHostAsksNothing() {
        drafts[work] = composing("unfinished")
        assertNull(preflight(work, order(work, lab)))
        assertNull(preflight(lab, order(work, lab)))
        assertEquals("unfinished", drafts.getValue(work).note)
    }

    @Test fun anOpenWithinCapacityAsksNothing() {
        drafts[work] = composing("unfinished")
        assertNull(preflight(work, emptyList()))
        assertNull(preflight(spare, order(work)))
    }

    @Test fun aCleanOldestSessionAsksNothingBeforeItGoes() {
        drafts[work] = composing()
        drafts[lab] = composing("later")
        assertNull(preflight(spare, order(work, lab)))
    }

    @Test fun aThirdOpenNamesTheOldestDirtyDraftItWouldDiscard() {
        val oldest = composing("unfinished")
        drafts[work] = oldest
        drafts[lab] = composing("later")
        val retained = order(work, lab)
        val approval = approvalOf(spare, retained)
        val action = approval.action as DraftLossAction.Open
        val entry = approval.drafts.single()
        assertEquals(spare, action.opening)
        assertEquals(work, action.victim)
        assertSame(oldest.owner, entry.draft.owner)
        assertEquals(pane, entry.draft.destination)
        assertEquals("unfinished", entry.draft.note)
        assertNull(entry.draft.file)
        assertNull(entry.draft.png)
        assertEquals(listOf(work, lab), retained)
        assertEquals("unfinished", oldest.note)
    }

    @Test fun askingTwiceReadsTheSameApprovalWithoutChangingAnything() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing()
        val retained = order(work, lab)
        val first = approvalOf(spare, retained)
        val second = approvalOf(spare, retained)
        assertEquals(first.action, second.action)
        assertSame(first.drafts.single().draft.owner, second.drafts.single().draft.owner)
        assertEquals(first.drafts.single().draft.destination, second.drafts.single().draft.destination)
        assertEquals(first.drafts.single().draft.note, second.drafts.single().draft.note)
        assertEquals(listOf(work, lab), retained)
    }

    @Test fun anotherIntendedHostCannotReuseTheApproval() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing()
        val retained = order(work, lab)
        val forSpare = approvalOf(spare, retained)
        val forOther = approvalOf(other, retained)
        assertEquals(
            (forSpare.action as DraftLossAction.Open).victim,
            (forOther.action as DraftLossAction.Open).victim,
        )
        assertSame(forSpare.drafts.single().draft.owner, forOther.drafts.single().draft.owner)
        assertEquals(forSpare.drafts.single().draft.note, forOther.drafts.single().draft.note)
        assertEquals(spare, (forSpare.action as DraftLossAction.Open).opening)
        assertEquals(other, (forOther.action as DraftLossAction.Open).opening)
        assertFalse(permits(forSpare, other, retained))
        assertTrue(permits(forSpare, spare, retained))
    }

    @Test fun editingTheIntendedHostRefusesTheApproval() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing()
        val retained = order(work, lab)
        val approval = approvalOf(spare, retained)
        val edited = spare.copy(session = "spare-renamed")
        assertFalse(permits(approval, edited, retained))
        assertTrue(permits(approval, spare, retained))
    }

    @Test fun editingTheVictimDraftRefusesTheApproval() {
        val victim = composing("unfinished")
        drafts[work] = victim
        drafts[lab] = composing()
        val retained = order(work, lab)
        val approval = approvalOf(spare, retained)
        victim.note = "unfinished, then ship"
        assertFalse(permits(approval, spare, retained))
        victim.note = "unfinished"
        assertTrue("Restoring the text revives the same answer", permits(approval, spare, retained))
        victim.note = ""
        assertNull(preflight(spare, retained))
        assertFalse(permits(approval, spare, retained))
    }

    @Test fun retargetingTheVictimDraftRefusesTheApproval() {
        val victim = composing("unfinished")
        drafts[work] = victim
        drafts[lab] = composing()
        val retained = order(work, lab)
        val approval = approvalOf(spare, retained)
        victim.retarget(otherPane, "work › 2 › shell")
        assertFalse(permits(approval, spare, retained))
        assertEquals(otherPane, victim.destination)
        victim.retarget(pane, "work › 1 › shell")
        assertTrue("Returning to the approved pane revives the answer", permits(approval, spare, retained))
    }

    @Test fun aReorderedVictimRefusesTheApproval() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing("later")
        val retained = order(work, lab)
        val approval = approvalOf(spare, retained)
        assertEquals(work, (approval.action as DraftLossAction.Open).victim)
        // Reopening the oldest retained session moves it to the newest end without evicting.
        retained.remove(work)
        retained.add(work)
        val moved = approvalOf(spare, retained)
        assertEquals(lab, (moved.action as DraftLossAction.Open).victim)
        assertEquals("later", moved.drafts.single().draft.note)
        assertFalse("The approved session is no longer the victim", permits(approval, spare, retained))
        assertTrue(permits(moved, spare, retained))
    }

    @Test fun aRecreatedVictimDraftRefusesTheApproval() {
        drafts[work] = composing("unfinished")
        drafts[lab] = composing()
        val retained = order(work, lab)
        val approval = approvalOf(spare, retained)
        val recreated = composing("unfinished")
        assertNotSame(approval.drafts.single().draft.owner, recreated.owner)
        drafts[work] = recreated
        assertFalse(permits(approval, spare, retained))
        val recreatedApproval = approvalOf(spare, retained)
        assertNotSame(approval.drafts.single().draft.owner, recreatedApproval.drafts.single().draft.owner)
        assertTrue(permits(recreatedApproval, spare, retained))
    }

    @Test fun anAttachmentOnlyVictimDraftAsks() {
        val victim = composing()
        victim.png = byteArrayOf(1)
        drafts[work] = victim
        drafts[lab] = composing()
        val approval = approvalOf(spare, order(work, lab))
        assertSame(victim.png, approval.drafts.single().draft.png)
        assertEquals("", approval.drafts.single().draft.note)
    }

    @Test fun replacingTheVictimAttachmentRefusesTheApproval() {
        val victim = composing("attached")
        victim.file = DraftFile("notes.txt", byteArrayOf(2))
        drafts[work] = victim
        drafts[lab] = composing()
        val retained = order(work, lab)
        val approval = approvalOf(spare, retained)
        victim.file = DraftFile("notes.txt", byteArrayOf(2))
        assertFalse(permits(approval, spare, retained))
    }

    @Test fun aSentVictimDraftRefusesTheApproval() {
        val victim = composing("unfinished")
        drafts[work] = victim
        drafts[lab] = composing()
        val retained = order(work, lab)
        val approval = approvalOf(spare, retained)
        victim.clear()
        assertFalse(permits(approval, spare, retained))
    }
}
