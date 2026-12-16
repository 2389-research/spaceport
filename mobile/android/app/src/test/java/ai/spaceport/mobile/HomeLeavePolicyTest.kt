// ABOUTME: Pins what leaving the terminal for Home does to the retained session it leaves.
// ABOUTME: Covers every phase, parking, closing an edited or clean draft and the preview's copy.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class HomeLeavePolicyTest {
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)

    /** The four exits Home can take, so a test names one without building it. */
    private enum class Exit { None, Park, Keep, Close }

    private fun composing(text: String = ""): SessionDraft =
        SessionDraft().apply {
            present(pane, "work › 1 › shell")
            note = text
        }

    /** What `goHome` did for a phase before the classification moved here. */
    private fun expected(phase: ConnectionPhase): Exit = when (phase) {
        ConnectionPhase.Connected -> Exit.Park
        ConnectionPhase.Parked -> Exit.Keep
        ConnectionPhase.Disconnected -> Exit.Close
        ConnectionPhase.Connecting -> Exit.Close
        ConnectionPhase.Trust -> Exit.Close
        ConnectionPhase.Password -> Exit.Close
        ConnectionPhase.Failed -> Exit.Close
    }

    private fun HomeExit.kind(): Exit = when (this) {
        HomeExit.None -> Exit.None
        HomeExit.Park -> Exit.Park
        HomeExit.Keep -> Exit.Keep
        is HomeExit.Close -> Exit.Close
    }

    private fun closeOf(phase: ConnectionPhase, draft: SessionDraft?): HomeExit.Close {
        val exit = HomeLeavePolicy.decide(phase, draft)
        assertTrue("expected a closing exit for $phase, got $exit", exit is HomeExit.Close)
        return exit as HomeExit.Close
    }

    private fun discardOf(phase: ConnectionPhase, draft: SessionDraft): DraftLeave.Discard {
        val loss = closeOf(phase, draft).loss
        assertTrue("expected a discard preview for $phase, got $loss", loss is DraftLeave.Discard)
        return loss as DraftLeave.Discard
    }

    @Test fun everyPhaseKeepsTheExitHomeAlreadyTook() {
        val draft = composing("Rebuild the parser")
        for (phase in ConnectionPhase.entries)
            assertEquals("$phase", expected(phase), HomeLeavePolicy.decide(phase, draft).kind())
    }

    @Test fun noSelectedSessionLeavesNothing() {
        assertSame(HomeExit.None, HomeLeavePolicy.decide(null, null))
    }

    @Test fun aConnectedSessionParksAndKeepsItsDraft() {
        val draft = composing("Rebuild the parser")
        assertSame(HomeExit.Park, HomeLeavePolicy.decide(ConnectionPhase.Connected, draft))
        assertEquals("Rebuild the parser", draft.note)
        assertTrue(draft.canSend(pane))
    }

    @Test fun aParkedSessionStaysParkedWithItsDraft() {
        val draft = composing("Rebuild the parser")
        assertSame(HomeExit.Keep, HomeLeavePolicy.decide(ConnectionPhase.Parked, draft))
        assertEquals("Rebuild the parser", draft.note)
        assertTrue(draft.canSend(pane))
    }

    @Test fun everyClosingPhasePreviewsTheSameDraft() {
        val draft = composing("Rebuild the parser")
        val closing = ConnectionPhase.entries.filter { expected(it) == Exit.Close }
        for (phase in closing)
            assertEquals("$phase", "Rebuild the parser", discardOf(phase, draft).note)
        assertEquals("Rebuild the parser", draft.note)
    }

    @Test fun closingReportsTheUnsentDraftItWouldDiscard() {
        val draft = composing("Rebuild the parser")
        val loss = discardOf(ConnectionPhase.Failed, draft)
        assertEquals("Rebuild the parser", loss.note)
        assertEquals(pane, loss.destination)
        assertNull(loss.file)
        assertNull(loss.png)
        assertSame(draft.owner, loss.owner)
        // The preview is the draft the existing policy rechecks before a leave discards it.
        assertTrue(DraftLossPolicy.permits(loss, draft, retainsDraft = false))
    }

    @Test fun aCloseWithNoContentDiscardsNothing() {
        assertSame(DraftLeave.Empty, closeOf(ConnectionPhase.Disconnected, composing()).loss)
        // A retained session always holds one draft store; without one, nothing is unsent.
        assertSame(DraftLeave.Empty, closeOf(ConnectionPhase.Password, null).loss)
    }

    @Test fun aScreenshotIsUnsentContentACloseWouldDiscard() {
        val screenshot = byteArrayOf(1)
        val draft = composing().apply { png = screenshot }
        assertSame(screenshot, discardOf(ConnectionPhase.Failed, draft).png)
    }

    @Test fun anEditAfterTheDecisionIsADifferentDraft() {
        val draft = composing("Rebuild the parser")
        val loss = discardOf(ConnectionPhase.Connecting, draft)
        draft.note = "Rebuild the parser tomorrow"
        // The preview copied the text the close was decided on, and deciding wrote nothing back.
        assertEquals("Rebuild the parser", loss.note)
        assertEquals("Rebuild the parser tomorrow", draft.note)
        assertFalse(DraftLossPolicy.permits(loss, draft, retainsDraft = false))
    }

    @Test fun aRetargetAfterTheDecisionIsADifferentDraft() {
        val draft = composing("Rebuild the parser")
        val loss = discardOf(ConnectionPhase.Trust, draft)
        val elsewhere = pane.copy(paneId = "pane-B")
        draft.retarget(elsewhere, "work › 2 › shell")
        assertEquals(pane, loss.destination)
        assertEquals(elsewhere, draft.destination)
        assertFalse(DraftLossPolicy.permits(loss, draft, retainsDraft = false))
    }
}
