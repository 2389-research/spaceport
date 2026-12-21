// ABOUTME: Pins the approval an Android host edit needs before it rewrites sessions with drafts.
// ABOUTME: Covers a clean host, a name-only save, the bound destination and one changed draft.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class HostEditDraftTest {
    private val api = HostProfile("build-7.invalid", 22, "test", "api")
    private val web = HostProfile("build-7.invalid", 22, "test", "web")
    private val spare = HostProfile("build-7.invalid", 22, "test", "spare")
    private val group = HostGroup.of(listOf(api, spare, web)).single()
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = "unfinished"): SessionDraft =
        SessionDraft().apply {
            present(pane, "build-7.invalid › api › workspace api › tab 1 › shell")
            note = text
        }

    private fun moved(
        hostname: String = "10.0.0.5",
        port: Int = 2200,
        username: String = "ops",
    ): List<HostProfile> = group.movedTo(hostname, port, username)

    private fun preflight(
        older: Collection<HostProfile> = group.sessions,
        destination: List<HostProfile> = moved(),
    ): DraftLossApproval? =
        DraftLossPolicy.preflight(DraftLossAction.EditHost(older.toSet(), destination), drafts::get)

    private fun approvalOf(destination: List<HostProfile> = moved()): DraftLossApproval {
        val approval = preflight(destination = destination)
        assertNotNull("expected an approval to move ${group.account}", approval)
        return approval as DraftLossApproval
    }

    private fun permits(
        approval: DraftLossApproval,
        older: Collection<HostProfile> = group.sessions,
        destination: List<HostProfile> = moved(),
    ): Boolean =
        DraftLossPolicy.permits(
            approval,
            DraftLossAction.EditHost(older.toSet(), destination),
            drafts::get,
        )

    @Test fun anEditThatChangesNoDestinationAsksNothing() {
        drafts[api] = composing()
        assertNull(
            "that save replaces the same profiles, so it forgets nothing",
            preflight(destination = group.sessions),
        )
    }

    @Test fun anEditOfACleanHostAsksNothing() {
        drafts[api] = composing(text = "")
        assertNull("today's edit is unchanged", preflight())
    }

    @Test fun aBatchThisPhoneDoesNotRetainAsksNothing() {
        drafts[api] = composing()
        assertNull(preflight(older = listOf(api.copy(username = "nobody"))))
    }

    @Test fun theApprovalBindsTheDestinationAndEveryDraft() {
        val apiDraft = composing("unfinished")
        val webDraft = composing("check the build")
        drafts[api] = apiDraft
        drafts[web] = webDraft
        val approval = approvalOf()
        val action = approval.action as DraftLossAction.EditHost
        assertEquals(moved(), action.moved)
        assertEquals(setOf(api, spare, web), action.older)
        assertEquals(listOf(api, web), approval.drafts.map { it.host })
        assertSame(apiDraft.owner, approval.drafts.first().draft.owner)
        assertEquals("unfinished", approval.drafts.first().draft.note)
        assertTrue(permits(approval))
    }

    @Test fun changingOnlyTheAccountAsksToo() {
        drafts[api] = composing()
        val anotherAccount = moved(hostname = api.hostname, port = api.port, username = "ops")
        val approval = approvalOf(anotherAccount)
        assertEquals(
            "the address stays, the account moves",
            "ops",
            (approval.action as DraftLossAction.EditHost).moved.first().username,
        )
        assertTrue(permits(approval, destination = anotherAccount))
    }

    @Test fun anotherDestinationRefusesTheAnswer() {
        drafts[api] = composing()
        val approval = approvalOf()
        assertFalse(
            "a port edited afterwards is a different edit",
            permits(approval, destination = moved(port = 22)),
        )
    }

    @Test fun savingTheOldProfilesBackRefusesTheAnswer() {
        drafts[api] = composing()
        val approval = approvalOf()
        assertFalse(
            "an edit that returns to the old destination forgets nothing this answer covers",
            permits(approval, destination = group.sessions),
        )
    }

    @Test fun aSessionAddedSinceRefusesTheEdit() {
        drafts[api] = composing()
        val approval = approvalOf()
        val spare2 = spare.copy(session = "spare-2")
        assertFalse(
            "a session saved after the question is not covered",
            permits(approval, older = group.sessions + spare2),
        )
        assertTrue(permits(approval))
    }

    @Test fun anEditedDraftRefusesTheEdit() {
        val draft = composing()
        drafts[api] = draft
        val approval = approvalOf()
        draft.note = "unfinished, then ship"
        assertFalse(
            "the draft on screen is not the one the person approved",
            permits(approval),
        )
        assertEquals("the draft itself stays with the session", "unfinished, then ship", draft.note)
    }

    @Test fun aDraftSentMeanwhileLeavesNothingToAskAbout() {
        val draft = composing()
        drafts[api] = draft
        val approval = approvalOf()
        draft.clear()
        assertNull("a saved edit discards nothing now", preflight())
        assertFalse(
            "the approved draft is gone, so the edit waits for a new question",
            permits(approval),
        )
    }

    @Test fun aCleanSessionThatGainsADraftRefusesTheEdit() {
        drafts[api] = composing()
        val approval = approvalOf()
        assertEquals(listOf(api), approval.drafts.map { it.host })
        drafts[spare] = composing("typed after the approval")
        assertFalse(
            "a draft that appeared since is not covered by this answer",
            permits(approval),
        )
        drafts.remove(spare)
        assertTrue(permits(approval))
    }
}
