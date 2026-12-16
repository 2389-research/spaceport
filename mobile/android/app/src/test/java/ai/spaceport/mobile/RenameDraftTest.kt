// ABOUTME: Pins the approval an Android rename needs before it writes over a session with a draft.
// ABOUTME: Covers a clean session, the bound new name, one changed draft and the same-name save.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class RenameDraftTest {
    private val api = HostProfile("build-7.invalid", 22, "test", "api")
    private val renamed = api.copy(session = "api-2")
    private val web = HostProfile("build-7.invalid", 22, "test", "web")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = "unfinished"): SessionDraft =
        SessionDraft().apply {
            present(pane, "test@build-7.invalid · api · workspace api › tab 1 › shell")
            note = text
        }

    private fun preflight(
        older: HostProfile = api,
        next: HostProfile = renamed,
    ): RenameDraft.Approval? = RenameDraft.preflight(older, next, drafts::get)

    private fun approvalOf(
        older: HostProfile = api,
        next: HostProfile = renamed,
    ): RenameDraft.Approval {
        val approval = preflight(older, next)
        assertNotNull("expected an approval to rename $older to $next", approval)
        return approval as RenameDraft.Approval
    }

    @Test fun aRenameOfACleanSessionAsksNothing() {
        drafts[api] = composing(text = "")
        assertNull("today's rename is unchanged", preflight())
    }

    @Test fun aSessionThisPhoneDoesNotRetainAsksNothing() {
        drafts[api] = composing()
        assertNull(preflight(older = web, next = web.copy(session = "web-2")))
    }

    @Test fun theApprovalBindsTheNewNameTheOlderSessionAndItsDraft() {
        val draft = composing()
        drafts[api] = draft
        val approval = approvalOf()
        assertEquals(api, approval.older)
        assertEquals(renamed, approval.next)
        assertEquals(RetainedLeave.Action.Forget, approval.forget.action)
        assertEquals(setOf(api), approval.forget.hosts)
        assertSame(draft.owner, approval.forget.drafts.single().draft.owner)
        assertEquals("unfinished", approval.forget.drafts.single().draft.note)
    }

    @Test fun savingUnderTheSameNameIsNotARename() {
        drafts[api] = composing()
        assertNull(
            "that save is refused as a duplicate name, so it discards nothing",
            preflight(next = api),
        )
    }

    @Test fun anotherNewNameRefusesTheAnswer() {
        drafts[api] = composing()
        val approval = approvalOf()
        assertTrue(RenameDraft.permits(approval, api, renamed, drafts::get))
        assertFalse(
            "a name typed afterwards is a different rename",
            RenameDraft.permits(approval, api, api.copy(session = "api-3"), drafts::get),
        )
    }

    @Test fun anotherOlderSessionRefusesTheAnswer() {
        drafts[api] = composing()
        drafts[web] = composing()
        val approval = approvalOf()
        assertFalse(
            "another saved session is a different rename",
            RenameDraft.permits(approval, web, web.copy(session = "api-2"), drafts::get),
        )
    }

    @Test fun anEditedDraftRefusesTheAnswer() {
        val draft = composing()
        drafts[api] = draft
        val approval = approvalOf()
        draft.note = "unfinished, then ship"
        assertFalse(
            "the draft on screen is not the one the person approved",
            RenameDraft.permits(approval, api, renamed, drafts::get),
        )
        assertEquals("the draft itself stays with the session", "unfinished, then ship", draft.note)
    }

    @Test fun aDraftSentMeanwhileLeavesNothingToAskAbout() {
        val draft = composing()
        drafts[api] = draft
        val approval = approvalOf()
        draft.clear()
        assertNull("a saved rename discards nothing now", preflight())
        assertFalse(
            "the approved draft is gone, so the rename waits for a new question",
            RenameDraft.permits(approval, api, renamed, drafts::get),
        )
    }
}
