// ABOUTME: Pins the approval an Android trusted-key forget needs before it ends sibling sessions.
// ABOUTME: Covers a clean endpoint, sibling accounts, a stale pin, a grown batch and one edited draft.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class ForgetKeyDraftTest {
    private val pin = "SHA256:6f3a-demo"
    private val api = HostProfile("build-7.invalid", 22, "test", "api")
    private val web = HostProfile("build-7.invalid", 22, "test", "web")
    private val sibling = HostProfile("build-7.invalid", 22, "ops", "shell")
    private val anotherPort = HostProfile("build-7.invalid", 2222, "test", "api")
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val otherPane = pane.copy(paneId = "pane-B")
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(text: String = "", target: InputTarget = pane): SessionDraft =
        SessionDraft().apply {
            present(target, "build-7.invalid › api › workspace api › tab 1 › shell")
            note = text
        }

    private fun preflight(
        targets: Collection<HostProfile>,
        fingerprint: String = pin,
    ): DraftLossApproval? =
        DraftLossPolicy.preflight(
            DraftLossAction.ForgetKey(api.endpoint, fingerprint, targets.toSet()),
            drafts::get,
        )

    private fun approvalOf(
        targets: Collection<HostProfile>,
        fingerprint: String = pin,
    ): DraftLossApproval {
        val approval = preflight(targets, fingerprint)
        assertNotNull("expected an approval to forget $fingerprint for $targets", approval)
        return approval as DraftLossApproval
    }

    private fun permits(
        approval: DraftLossApproval,
        targets: Collection<HostProfile>,
        savedPin: String? = pin,
    ): Boolean =
        DraftLossPolicy.permits(
            approval,
            DraftLossAction.ForgetKey(api.endpoint, savedPin, targets.toSet()),
            drafts::get,
        )

    @Test fun anEndpointWithNothingUnsentAsksNothing() {
        drafts[api] = composing()
        assertNull("today's key confirmation is unchanged", preflight(listOf(api, sibling)))
        assertNull(preflight(listOf(web)))
    }

    @Test fun theEndpointBatchNamesEveryAccountOnTheHostAndPort() {
        val saved = listOf(api, web, sibling, anotherPort)
        assertEquals(
            "a trusted key covers one host and port, not another port's sessions",
            listOf(api, web, sibling),
            DraftLossPolicy.endpointBatch(api.endpoint, saved),
        )
        assertEquals(emptyList<HostProfile>(), DraftLossPolicy.endpointBatch("[unknown.invalid]:22", saved))
    }

    @Test fun aFailedAttemptNamesEverySiblingAndKeepsItsOwnSession() {
        val retained = listOf(api, web, sibling, anotherPort)
        assertEquals(
            "the failing session keeps its draft, so only the siblings end",
            listOf(web, sibling),
            DraftLossPolicy.siblingBatch(api, retained),
        )
        assertEquals(
            emptyList<HostProfile>(),
            DraftLossPolicy.siblingBatch(anotherPort, listOf(api, web, sibling)),
        )
    }

    @Test fun aSiblingAccountsDraftAsksForTheWholeBatch() {
        drafts[api] = composing("unfinished")
        drafts[sibling] = composing("ops only")
        val approval = approvalOf(listOf(api, web, sibling))
        val action = approval.action as DraftLossAction.ForgetKey
        assertEquals(pin, action.pin)
        assertEquals(api.endpoint, action.endpoint)
        assertEquals(setOf(api, web, sibling), action.hosts)
        assertEquals(listOf(api, sibling), approval.drafts.map { it.host })
        assertEquals(listOf("unfinished", "ops only"), approval.drafts.map { it.draft.note })
        assertTrue("the batch is these sessions in any order", permits(approval, listOf(sibling, web, api)))
    }

    @Test fun aStalePinRefusesTheWholeBatch() {
        drafts[sibling] = composing("ops only")
        val approval = approvalOf(listOf(api, sibling))
        assertFalse(
            "a key saved since the question is not the key the person reviewed",
            permits(approval, listOf(api, sibling), savedPin = "SHA256:0f0f-other"),
        )
        assertFalse("a cleared pin is not a key to forget", permits(approval, listOf(api, sibling), savedPin = null))
        assertTrue(permits(approval, listOf(api, sibling)))
        assertEquals("ops only", drafts.getValue(sibling).note)
    }

    @Test fun aBatchThatGrewIsADifferentForget() {
        drafts[api] = composing("unfinished")
        val approval = approvalOf(listOf(api, sibling))
        assertFalse("a sibling saved after the question is not covered", permits(approval, listOf(api, sibling, web)))
        assertFalse(
            "a second session of the same account is another session",
            permits(approval, listOf(api, sibling, api.copy(session = "api-2"))),
        )
        assertTrue(permits(approval, listOf(api, sibling)))
    }

    @Test fun aSessionThatLeftTheBatchIsNotCovered() {
        drafts[api] = composing("unfinished")
        val approval = approvalOf(listOf(api, sibling))
        assertFalse("Forgetting part of the approved batch is another forget", permits(approval, listOf(api)))
        assertTrue(permits(approval, listOf(sibling, api)))
    }

    @Test fun anotherPortIsADifferentForget() {
        drafts[api] = composing("unfinished")
        val approval = approvalOf(listOf(api))
        assertFalse(
            "the key covers one host and port, so another port is another endpoint",
            permits(approval, listOf(api, anotherPort)),
        )
        assertTrue("the same endpoint keeps the approval", permits(approval, listOf(api)))
    }

    @Test fun aCleanSiblingThatGainsADraftRefusesTheWholeBatch() {
        drafts[api] = composing("unfinished")
        val approval = approvalOf(listOf(api, sibling))
        assertEquals(listOf(api), approval.drafts.map { it.host })
        drafts[sibling] = composing("typed after the approval")
        assertFalse(permits(approval, listOf(api, sibling)))
        drafts.remove(sibling)
        assertTrue("removing what was typed revives the batch", permits(approval, listOf(api, sibling)))
    }

    @Test fun editingOneSiblingDraftRefusesTheWholeBatch() {
        val apiDraft = composing("unfinished")
        drafts[api] = apiDraft
        drafts[sibling] = composing("ops only")
        val approval = approvalOf(listOf(api, sibling))
        apiDraft.note = "unfinished, then ship"
        assertFalse(permits(approval, listOf(api, sibling)))
        apiDraft.note = "unfinished"
        assertTrue("restoring the text revives the batch", permits(approval, listOf(api, sibling)))
    }

    @Test fun retargetingOneSiblingDraftRefusesTheWholeBatch() {
        val apiDraft = composing("unfinished")
        drafts[api] = apiDraft
        drafts[sibling] = composing("ops only")
        val approval = approvalOf(listOf(api, sibling))
        apiDraft.retarget(otherPane, "build-7.invalid › api › tab 2 › shell")
        assertFalse(permits(approval, listOf(api, sibling)))
        apiDraft.retarget(pane, "build-7.invalid › api › workspace api › tab 1 › shell")
        assertTrue("returning to the approved pane revives the batch", permits(approval, listOf(api, sibling)))
    }

    @Test fun aSentOrClosedSiblingDraftRefusesTheWholeBatch() {
        val apiDraft = composing("unfinished")
        drafts[api] = apiDraft
        drafts[sibling] = composing("ops only")
        val approval = approvalOf(listOf(api, sibling))
        apiDraft.clear()
        assertFalse(permits(approval, listOf(api, sibling)))
        val asking = approvalOf(listOf(api, sibling))
        drafts.remove(sibling)
        assertFalse(
            "a session this phone no longer retains is not the batch that was asked",
            permits(asking, listOf(api, sibling)),
        )
    }

    @Test fun anApprovalAnswersOnlyThePinItWasAskedWith() {
        drafts[sibling] = composing("ops only")
        val first = approvalOf(listOf(api, sibling), "SHA256:6f3a-demo")
        val second = approvalOf(listOf(api, sibling), "SHA256:9c9c-demo")
        assertTrue(permits(first, listOf(api, sibling), savedPin = "SHA256:6f3a-demo"))
        assertFalse(permits(first, listOf(api, sibling), savedPin = "SHA256:9c9c-demo"))
        assertTrue(permits(second, listOf(api, sibling), savedPin = "SHA256:9c9c-demo"))
    }
}
