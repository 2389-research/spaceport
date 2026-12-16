// ABOUTME: Pins when Android asks before an explicit leave would drop an unsent draft.
// ABOUTME: Covers Back, session switches, cancellation, rotation and stale confirmations.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class DraftLossPolicyTest {
    private val original = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val other = original.copy(connection = 4u, paneId = "pane-B")

    private fun composing(text: String = ""): SessionDraft =
        SessionDraft().apply {
            present(original, "work › 1 › shell")
            note = text
        }

    private fun discardOf(draft: SessionDraft): DraftLeave.Discard {
        val leave = DraftLossPolicy.decide(draft, retainsDraft = false)
        assertTrue("expected a confirmation for \"${draft.note}\"", leave is DraftLeave.Discard)
        return leave as DraftLeave.Discard
    }

    @Test fun backFromAParkedSessionKeepsTheDraftWithoutAsking() {
        val draft = composing("Rebuild the parser")
        assertSame(DraftLeave.Preserved, DraftLossPolicy.decide(draft, retainsDraft = true))
        assertEquals("Rebuild the parser", draft.note)
        assertTrue(draft.canSend(original))
    }

    @Test fun anEmptyDraftLeavesWithoutAConfirmation() {
        assertSame(DraftLeave.Empty, DraftLossPolicy.decide(composing(), retainsDraft = false))
    }

    @Test fun closingASessionAsksForItsUnsentText() {
        val leave = discardOf(composing("Rebuild the parser"))
        assertEquals("Rebuild the parser", leave.note)
        assertEquals(original, leave.destination)
        assertNull(leave.file)
        assertNull(leave.png)
    }

    @Test fun aScreenshotOrFileIsUnsentContentToo() {
        val screenshot = byteArrayOf(1)
        val withPng = composing().apply { png = screenshot }
        assertSame(screenshot, discardOf(withPng).png)
        val withFile = composing().apply { file = DraftFile("notes.txt", byteArrayOf(2)) }
        assertEquals("notes.txt", discardOf(withFile).file?.name)
    }

    @Test fun switchingBetweenRetainedSessionsKeepsEachDraft() {
        val leaving = composing("Left behind")
        val arriving = SessionDraft().apply { present(other, "work › 2 › shell"); note = "Second" }
        assertSame(DraftLeave.Preserved, DraftLossPolicy.decide(leaving, retainsDraft = true))
        assertEquals("Left behind", leaving.note)
        assertEquals("Second", arriving.note)
        assertTrue(leaving.canSend(original))
    }

    @Test fun rotationRePresentsTheSamePaneWithoutAPrompt() {
        val draft = composing("Rebuild the parser")
        // Recreation re-renders the retained session. It never asks; only an explicit leave does.
        draft.present(original, "work › 1 › shell")
        assertSame(DraftLeave.Preserved, DraftLossPolicy.decide(draft, retainsDraft = true))
        assertEquals("Rebuild the parser", draft.note)
    }

    @Test fun cancellingAConfirmationPreservesEveryPartOfTheDraft() {
        val screenshot = byteArrayOf(1)
        val draft = composing("Rebuild the parser").apply {
            png = screenshot
            file = DraftFile("notes.txt", byteArrayOf(2))
        }
        discardOf(draft)
        // The operator cancels: nothing is confirmed and the policy never writes the draft.
        assertEquals("Rebuild the parser", draft.note)
        assertSame(screenshot, draft.png)
        assertEquals("notes.txt", draft.file?.name)
        assertEquals(original, draft.destination)
        assertTrue(draft.canSend(original))
    }

    @Test fun confirmingTheSameDraftLetsTheLeaveProceed() {
        val draft = composing("Rebuild the parser")
        val leave = discardOf(draft)
        assertTrue(DraftLossPolicy.permits(leave, draft, retainsDraft = false))
        assertEquals("Rebuild the parser", draft.note)
    }

    @Test fun editingAfterTheConfirmationRefusesIt() {
        val draft = composing("Rebuild the parser")
        val leave = discardOf(draft)
        draft.note = "Rebuild the parser tomorrow"
        assertFalse(DraftLossPolicy.permits(leave, draft, retainsDraft = false))
        assertEquals("Rebuild the parser tomorrow", draft.note)
    }

    @Test fun replacingTheScreenshotAfterTheConfirmationRefusesIt() {
        val draft = composing().apply { png = byteArrayOf(1) }
        val leave = discardOf(draft)
        val replacement = byteArrayOf(1)
        draft.png = replacement
        assertFalse(DraftLossPolicy.permits(leave, draft, retainsDraft = false))
        assertSame(replacement, draft.png)
    }

    @Test fun switchingTheDestinationAfterTheConfirmationRefusesIt() {
        val draft = composing("Rebuild the parser")
        val leave = discardOf(draft)
        draft.retarget(other, "work › 2 › shell")
        assertFalse(DraftLossPolicy.permits(leave, draft, retainsDraft = false))
        assertTrue(draft.canSend(other))
        assertEquals("Rebuild the parser", draft.note)
    }

    @Test fun aConfirmationNeverDiscardsAnotherSessionsDraft() {
        val leave = discardOf(composing("Rebuild the parser"))
        val elsewhere = SessionDraft().apply { present(other, "work › 2 › shell"); note = "Different work" }
        assertFalse(DraftLossPolicy.permits(leave, elsewhere, retainsDraft = false))
        assertEquals("Different work", elsewhere.note)
    }

    @Test fun confirmingOneDraftNeverDiscardsItsIdenticalTwinOnTheSamePane() {
        val confirmed = composing("Rebuild the parser")
        val leave = discardOf(confirmed)
        // A second session composes the same text for the same pane: identical content, other owner.
        val twin = SessionDraft().apply {
            present(original.copy(), "work › 1 › shell")
            note = "Rebuild the parser"
        }
        assertNotSame(confirmed, twin)
        assertEquals(confirmed.destination, twin.destination)
        assertNotSame(confirmed.destination, twin.destination)
        assertFalse(DraftLossPolicy.permits(leave, twin, retainsDraft = false))
        assertTrue(DraftLossPolicy.permits(leave, confirmed, retainsDraft = false))
        assertEquals("Rebuild the parser", twin.note)
    }

    @Test fun confirmingOneDraftNeverDiscardsItsIdenticalTwinOnAnotherPane() {
        val confirmed = composing("Rebuild the parser")
        val leave = discardOf(confirmed)
        val twin = SessionDraft().apply {
            present(other, "work › 2 › shell")
            note = "Rebuild the parser"
        }
        assertEquals(confirmed.note, twin.note)
        assertFalse(DraftLossPolicy.permits(leave, twin, retainsDraft = false))
        assertTrue(twin.canSend(other))
        assertEquals("Rebuild the parser", twin.note)
    }

    @Test fun retargetingTheTargetRecordInPlaceAfterTheConfirmationRefusesIt() {
        // The draft keeps the caller's target record, so a retarget can be written into it in place.
        val target = original.copy()
        val live = SessionDraft().apply {
            present(target, "work › 1 › shell")
            note = "Rebuild the parser"
        }
        val leave = discardOf(live)
        target.paneId = "pane-B"
        assertFalse(DraftLossPolicy.permits(leave, live, retainsDraft = false))
        // The confirmation still names the pane it was asked for, not the record's new value.
        assertEquals("pane-A", leave.destination?.paneId)
        assertEquals("pane-B", live.destination?.paneId)
        assertEquals("Rebuild the parser", live.note)
    }

    @Test fun aConfirmationForADraftSentInTheMeantimeLetsTheLeaveProceed() {
        val draft = composing("Rebuild the parser")
        val leave = discardOf(draft)
        draft.clear()
        assertTrue(DraftLossPolicy.permits(leave, draft, retainsDraft = false))
    }
}
