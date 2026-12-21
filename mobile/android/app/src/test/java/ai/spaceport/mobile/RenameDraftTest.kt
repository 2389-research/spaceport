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
    ): DraftLossApproval? =
        DraftLossPolicy.preflight(DraftLossAction.Rename(older, next), drafts::get)

    private fun approvalOf(
        older: HostProfile = api,
        next: HostProfile = renamed,
    ): DraftLossApproval {
        val approval = preflight(older, next)
        assertNotNull("expected an approval to rename $older to $next", approval)
        return approval as DraftLossApproval
    }

    private fun permits(
        approval: DraftLossApproval,
        older: HostProfile = api,
        next: HostProfile = renamed,
    ): Boolean = DraftLossPolicy.permits(approval, DraftLossAction.Rename(older, next), drafts::get)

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
        val action = approval.action as DraftLossAction.Rename
        assertEquals(api, action.older)
        assertEquals(renamed, action.next)
        assertEquals(listOf(api), approval.drafts.map { it.host })
        assertSame(draft.owner, approval.drafts.single().draft.owner)
        assertEquals("unfinished", approval.drafts.single().draft.note)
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
        assertTrue(permits(approval, api, renamed))
        assertFalse(
            "a name typed afterwards is a different rename",
            permits(approval, api, api.copy(session = "api-3")),
        )
    }

    @Test fun anotherOlderSessionRefusesTheAnswer() {
        drafts[api] = composing()
        drafts[web] = composing()
        val approval = approvalOf()
        assertFalse(
            "another saved session is a different rename",
            permits(approval, web, web.copy(session = "api-2")),
        )
    }

    @Test fun anEditedDraftRefusesTheAnswer() {
        val draft = composing()
        drafts[api] = draft
        val approval = approvalOf()
        draft.note = "unfinished, then ship"
        assertFalse(
            "the draft on screen is not the one the person approved",
            permits(approval, api, renamed),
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
            permits(approval, api, renamed),
        )
    }
}
