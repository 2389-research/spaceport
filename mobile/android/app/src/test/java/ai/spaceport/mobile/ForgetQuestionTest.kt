// ABOUTME: Pins the questions an Android removal, host edit or trusted-key forget asks first.
// ABOUTME: Covers a session, the lines, a quote, a host batch, an edit and a sibling key batch.
package ai.spaceport.mobile

import org.junit.Assert.*
import org.junit.Test
import uniffi.spaceport_mobile.InputTarget

class ForgetQuestionTest {
    private val api = HostProfile("build-7.invalid", 22, "test", "api")
    private val web = HostProfile("build-7.invalid", 22, "test", "web")
    private val spare = HostProfile("build-7.invalid", 22, "test", "spare")
    private val ops = HostProfile("build-7.invalid", 22, "ops", "shell")
    private val pin = "SHA256:6f3a…demo"
    private val pane = InputTarget(3u, "boot", "pane-A", null, 7u)
    private val drafts = mutableMapOf<HostProfile, SessionDraft>()

    private fun composing(
        text: String = "",
        label: String = "build-7.invalid › api › workspace api › tab 1 › shell",
    ): SessionDraft =
        SessionDraft().apply {
            present(pane, label)
            note = text
        }

    private fun approvalOf(action: DraftLossAction): DraftLossApproval {
        val approval = DraftLossPolicy.preflight(action, drafts::get)
        assertNotNull("expected an approval for $action", approval)
        return approval as DraftLossApproval
    }

    private fun question(
        approval: DraftLossApproval,
        hostName: String = "build-7.invalid",
    ): DraftLossQuestion =
        DraftLossQuestion.of(
            approval,
            labelOf = { drafts[it]?.label.orEmpty() },
            hostName = hostName,
        )

    private fun removeQuestion(session: HostProfile = api): DraftLossQuestion =
        question(approvalOf(DraftLossAction.Remove(session)))

    private fun editApproval(
        hostname: String = "10.0.0.5",
        port: Int = 22,
        username: String = "ops",
    ): DraftLossApproval {
        val group = HostGroup.of(listOf(api, spare, web)).single()
        val moved = group.movedTo(hostname, port, username)
        return approvalOf(DraftLossAction.EditHost(group.sessions.toSet(), moved))
    }

    private fun quote(text: String): String = text.substringAfter("“").substringBefore("”")

    @Test fun aSessionWithNothingUnsentAsksNoQuestion() {
        drafts[api] = composing()
        assertNull(
            "today's removal dialog is unchanged",
            DraftLossPolicy.preflight(DraftLossAction.Remove(api), drafts::get),
        )
        assertNull(DraftLossPolicy.preflight(DraftLossAction.Remove(web), drafts::get))
    }

    @Test fun theQuestionNamesTheSessionAndTheOneDraftItDiscards() {
        drafts[api] = composing("unfinished")
        val asked = removeQuestion()
        assertEquals("Remove api and discard its draft?", asked.title)
        assertEquals("Remove and Discard", asked.confirm)
        assertEquals("Cancel", DraftLossQuestion.CANCEL)
        assertEquals(
            "Removing api from this phone ends its retained session and discards 1 unsent draft. " +
                "Its Herdr session keeps running on the host.\n\n" +
                "build-7.invalid › api › workspace api › tab 1 › shell\n“unfinished”",
            asked.message,
        )
    }

    @Test fun theDraftLineNamesItsFile() {
        val draft = composing("unfinished")
        draft.file = DraftFile("notes.txt", byteArrayOf(1))
        drafts[api] = draft
        assertTrue(removeQuestion().message.endsWith("“unfinished”\nnotes.txt attached"))
    }

    @Test fun aScreenshotAloneIsTheWholeDraft() {
        val draft = composing()
        draft.png = byteArrayOf(1, 2)
        drafts[api] = draft
        val asked = removeQuestion().message
        assertFalse("there is no text to quote", asked.contains("“"))
        assertTrue(asked.endsWith("Screenshot attached"))
    }

    @Test fun aLongDraftIsQuotedUpToTheLimitAndMarkedAsShortened() {
        val note = "y".repeat(DraftQuote.LIMIT + 40)
        drafts[api] = composing(note)
        val asked = removeQuestion().message
        val quoted = quote(asked)
        assertEquals(DraftQuote.LIMIT, quoted.removeSuffix("…").length)
        assertTrue(quoted.endsWith("…"))
        assertFalse("the question shows no more than the quote", asked.contains(note))
    }

    @Test fun theQuestionKeepsTheDraftItWasAskedWith() {
        val draft = composing("unfinished")
        drafts[api] = draft
        val approval = approvalOf(DraftLossAction.Remove(api))
        val asked = question(approval)
        draft.note = "unfinished, then ship"
        assertTrue(asked.message.contains("“unfinished”"))
        val stillApplies = DraftLossPolicy.permits(approval, DraftLossAction.Remove(api), drafts::get)
        assertFalse("a changed draft refuses the answer it was asked with", stillApplies)
    }

    @Test fun theRemoveHostQuestionNamesEveryDraftInTheBatch() {
        drafts[api] = composing("unfinished")
        drafts[web] = composing("check the build", "build-7.invalid › web › workspace web › tab 1 › shell")
        val approval = approvalOf(DraftLossAction.RemoveHost(listOf(api, spare, web).toSet()))
        val asked = question(approval)
        assertEquals("Remove build-7.invalid and discard 2 drafts?", asked.title)
        assertEquals(
            "Removing build-7.invalid from this phone ends its 3 saved sessions and discards " +
                "2 unsent drafts on api and web. Herdr keeps running on the host.",
            asked.message,
        )
        val listed = asked.drafts
        assertEquals(listOf("api", "web"), listed.map { it.who })
        assertEquals("“unfinished”", listed.first().lines.last())
        assertEquals("“check the build”", listed.last().lines.last())
    }

    @Test fun aHostQuestionForOneDraftSaysOne() {
        drafts[web] = composing("check the build", "build-7.invalid › web › shell")
        val approval = approvalOf(DraftLossAction.RemoveHost(listOf(api, web, spare).toSet()))
        val asked = question(approval)
        assertEquals("Remove build-7.invalid and discard 1 draft?", asked.title)
        assertEquals(
            "Removing build-7.invalid from this phone ends its 3 saved sessions and discards " +
                "1 unsent draft on web. Herdr keeps running on the host.",
            asked.message,
        )
        assertEquals(listOf("web"), asked.drafts.map { it.who })
    }

    @Test fun aListedDraftKeepsTheSameLinesAsASingleQuestion() {
        val draft = composing("unfinished")
        draft.file = DraftFile("notes.txt", byteArrayOf(1))
        drafts[api] = draft
        val approval = approvalOf(DraftLossAction.RemoveHost(listOf(api, web).toSet()))
        val listed = question(approval).drafts.single()
        assertEquals(
            listOf("build-7.invalid › api › workspace api › tab 1 › shell", "“unfinished”", "notes.txt attached"),
            listed.lines,
        )
        assertTrue(
            "a list uses the lines one session's question already shows",
            removeQuestion().message.endsWith(listed.lines.joinToString("\n")),
        )
    }

    @Test fun aListedDraftQuotesUpToTheSameLimit() {
        drafts[api] = composing("z".repeat(DraftQuote.LIMIT + 20))
        drafts[web] = composing("check the build", "build-7.invalid › web › shell")
        val listed = question(approvalOf(DraftLossAction.RemoveHost(listOf(api, web).toSet()))).drafts
        val quoted = listed.first().lines.single { it.startsWith("“") }
        assertEquals(DraftQuote.LIMIT, quoted.removeSurrounding("“", "”").removeSuffix("…").length)
        assertTrue(quoted.endsWith("…”"))
    }

    @Test fun theEditQuestionNamesTheDestinationAndEveryDraft() {
        drafts[api] = composing("unfinished")
        drafts[web] = composing("check the build", "build-7.invalid › web › workspace web › tab 1 › shell")
        val approval = editApproval()
        val action = approval.action as DraftLossAction.EditHost
        val movedTo = action.moved.first().destination
        val asked = question(approval)
        assertEquals("ops@10.0.0.5", movedTo)
        assertEquals("Save this edit to ops@10.0.0.5 and discard 2 drafts?", asked.title)
        assertEquals(
            "Saving this edit ends the 3 saved sessions of build-7.invalid and discards " +
                "2 unsent drafts on api and web. The saved sessions now reach ops@10.0.0.5. " +
                "Herdr keeps running on the host.",
            asked.message,
        )
        assertEquals("Save and Discard", asked.confirm)
        assertEquals(listOf("api", "web"), asked.drafts.map { it.who })
    }

    @Test fun anEditQuestionForOneDraftSaysOne() {
        drafts[web] = composing("check the build", "build-7.invalid › web › shell")
        val approval = editApproval(hostname = "build-8.invalid", port = 2222, username = "test")
        val action = approval.action as DraftLossAction.EditHost
        val movedTo = action.moved.first().destination
        val asked = question(approval)
        assertEquals("test@build-8.invalid:2222", movedTo)
        assertEquals("Save this edit to test@build-8.invalid:2222 and discard 1 draft?", asked.title)
        assertEquals(
            "Saving this edit ends the 3 saved sessions of build-7.invalid and discards " +
                "1 unsent draft on web. The saved sessions now reach test@build-8.invalid:2222. " +
                "Herdr keeps running on the host.",
            asked.message,
        )
        assertEquals(listOf("web"), asked.drafts.map { it.who })
    }

    @Test fun aRefusedEditSaysItSavedNothing() {
        assertEquals(
            "Nothing was saved. The host, its sessions or a draft changed. Edit the host again.",
            DraftLossQuestion.EDIT_REFUSED,
        )
        assertNotEquals(
            "a refused edit is not a refused removal",
            DraftLossQuestion.REMOVE_REFUSED,
            DraftLossQuestion.EDIT_REFUSED,
        )
    }

    @Test fun theForgetKeyQuestionNamesEverySiblingDraft() {
        drafts[api] = composing("unfinished")
        drafts[ops] = composing("ops only", "build-7.invalid › ops › shell")
        val approval =
            approvalOf(DraftLossAction.ForgetKey(api.endpoint, pin, listOf(api, web, ops).toSet()))
        val asked = question(approval)
        assertEquals("[build-7.invalid]:22", api.endpoint)
        assertEquals("Forget the trusted key for [build-7.invalid]:22 and discard 2 drafts?", asked.title)
        assertEquals(
            "Forgetting the trusted key for [build-7.invalid]:22 affects 3 sessions and " +
                "discards 2 unsent drafts on api and shell. Confirm any key change with the host " +
                "administrator first. Verify the fingerprint before connecting. Herdr keeps running on the host.",
            asked.message,
        )
        assertEquals(listOf("api", "shell"), asked.drafts.map { it.who })
        assertEquals("Forget Key and Discard", asked.confirm)
    }

    @Test fun aForgetKeyQuestionForOneDraftSaysOne() {
        drafts[ops] = composing("ops only", "build-7.invalid › ops › shell")
        val approval =
            approvalOf(DraftLossAction.ForgetKey(api.endpoint, pin, listOf(api, web, ops).toSet()))
        val asked = question(approval)
        assertEquals("Forget the trusted key for [build-7.invalid]:22 and discard 1 draft?", asked.title)
        assertEquals(
            "Forgetting the trusted key for [build-7.invalid]:22 affects 3 sessions and " +
                "discards 1 unsent draft on shell. Confirm any key change with the host " +
                "administrator first. Verify the fingerprint before connecting. Herdr keeps running on the host.",
            asked.message,
        )
        assertEquals(listOf("shell"), asked.drafts.map { it.who })
    }

    @Test fun aRefusedKeyForgetSaysItForgotNothing() {
        assertEquals(
            "Nothing was forgotten. The host key, its sessions or a draft changed. Review the key again.",
            DraftLossQuestion.KEY_REFUSED,
        )
        assertNotEquals(
            "a refused key forget is not a refused removal",
            DraftLossQuestion.REMOVE_REFUSED,
            DraftLossQuestion.KEY_REFUSED,
        )
        assertNotEquals(
            "a refused key forget is not a refused edit",
            DraftLossQuestion.EDIT_REFUSED,
            DraftLossQuestion.KEY_REFUSED,
        )
    }
}
