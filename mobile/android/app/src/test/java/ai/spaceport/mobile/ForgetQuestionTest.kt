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

    private fun preflight(session: HostProfile = api): RetainedForget.Approval? =
        RetainedForget.preflight(RetainedLeave.Action.Forget, listOf(session), drafts::get)

    private fun approvalOf(session: HostProfile = api): RetainedForget.Approval {
        val approval = preflight(session)
        assertNotNull("expected an approval to remove $session", approval)
        return approval as RetainedForget.Approval
    }

    private fun message(session: HostProfile = api): String =
        ForgetQuestion.message(approvalOf(session), session, drafts[session]?.label.orEmpty())

    private fun quote(text: String): String = text.substringAfter("“").substringBefore("”")

    private fun hostApproval(sessions: List<HostProfile>): RetainedForget.Approval {
        val approval = RetainedForget.preflight(RetainedLeave.Action.Forget, sessions, drafts::get)
        assertNotNull("expected an approval to remove ${sessions.map { it.session }}", approval)
        return approval as RetainedForget.Approval
    }

    private fun hostDrafts(approval: RetainedForget.Approval): List<ForgetQuestion.NamedDraft> =
        ForgetQuestion.hostDrafts(approval) { drafts[it]?.label.orEmpty() }

    private fun keyApproval(sessions: List<HostProfile>): ForgetKeyDraft.Approval {
        val approval = ForgetKeyDraft.preflight(pin, sessions, drafts::get)
        assertNotNull("expected a key approval for ${sessions.map { it.session }}", approval)
        return approval as ForgetKeyDraft.Approval
    }

    private fun editApproval(
        hostname: String = "10.0.0.5",
        port: Int = 22,
        username: String = "ops",
    ): HostEditDraft.Approval {
        val group = HostGroup.of(listOf(api, spare, web)).single()
        val moved = group.movedTo(hostname, port, username)
        val approval = HostEditDraft.preflight(group.sessions, moved, drafts::get)
        assertNotNull("expected an edit approval for ${group.account}", approval)
        return approval as HostEditDraft.Approval
    }

    @Test fun aSessionWithNothingUnsentAsksNoQuestion() {
        drafts[api] = composing()
        assertNull("today's removal dialog is unchanged", preflight())
        assertNull(preflight(web))
    }

    @Test fun theQuestionNamesTheSessionAndTheOneDraftItDiscards() {
        drafts[api] = composing("unfinished")
        assertEquals("Remove api and discard its draft?", ForgetQuestion.title(api))
        assertEquals("Remove and Discard", ForgetQuestion.CONFIRM)
        assertEquals("Cancel", ForgetQuestion.CANCEL)
        assertEquals(
            "Removing api from this phone ends its retained session and discards 1 unsent draft. " +
                "Its Herdr session keeps running on the host.\n\n" +
                "build-7.invalid › api › workspace api › tab 1 › shell\n“unfinished”",
            message(),
        )
    }

    @Test fun theDraftLineNamesItsFile() {
        val draft = composing("unfinished")
        draft.file = DraftFile("notes.txt", byteArrayOf(1))
        drafts[api] = draft
        assertTrue(message().endsWith("“unfinished”\nnotes.txt attached"))
    }

    @Test fun aScreenshotAloneIsTheWholeDraft() {
        val draft = composing()
        draft.png = byteArrayOf(1, 2)
        drafts[api] = draft
        val asked = message()
        assertFalse("there is no text to quote", asked.contains("“"))
        assertTrue(asked.endsWith("Screenshot attached"))
    }

    @Test fun aLongDraftIsQuotedUpToTheLimitAndMarkedAsShortened() {
        val note = "y".repeat(DraftQuote.LIMIT + 40)
        drafts[api] = composing(note)
        val asked = message()
        val quoted = quote(asked)
        assertEquals(DraftQuote.LIMIT, quoted.removeSuffix("…").length)
        assertTrue(quoted.endsWith("…"))
        assertFalse("the question shows no more than the quote", asked.contains(note))
    }

    @Test fun theQuestionKeepsTheDraftItWasAskedWith() {
        val draft = composing("unfinished")
        drafts[api] = draft
        val approval = approvalOf()
        val asked = ForgetQuestion.message(approval, api, draft.label)
        draft.note = "unfinished, then ship"
        assertTrue(asked.contains("“unfinished”"))
        val stillApplies = RetainedForget.permits(approval, RetainedLeave.Action.Forget, listOf(api), drafts::get)
        assertFalse("a changed draft refuses the answer it was asked with", stillApplies)
    }

    @Test fun theRemoveHostQuestionNamesEveryDraftInTheBatch() {
        drafts[api] = composing("unfinished")
        drafts[web] = composing("check the build", "build-7.invalid › web › workspace web › tab 1 › shell")
        val approval = hostApproval(listOf(api, spare, web))
        assertEquals(
            "Remove build-7.invalid and discard 2 drafts?",
            ForgetQuestion.hostTitle("build-7.invalid", approval.drafts.size),
        )
        assertEquals(
            "Removing build-7.invalid from this phone ends its 3 saved sessions and discards " +
                "2 unsent drafts on api and web. Herdr keeps running on the host.",
            ForgetQuestion.hostMessage("build-7.invalid", 3, approval),
        )
        val listed = hostDrafts(approval)
        assertEquals(listOf("api", "web"), listed.map { it.session })
        assertEquals("“unfinished”", listed.first().lines.last())
        assertEquals("“check the build”", listed.last().lines.last())
    }

    @Test fun aHostQuestionForOneDraftSaysOne() {
        drafts[web] = composing("check the build", "build-7.invalid › web › shell")
        val approval = hostApproval(listOf(api, web, spare))
        assertEquals(
            "Remove build-7.invalid and discard 1 draft?",
            ForgetQuestion.hostTitle("build-7.invalid", approval.drafts.size),
        )
        assertEquals(
            "Removing build-7.invalid from this phone ends its 3 saved sessions and discards " +
                "1 unsent draft on web. Herdr keeps running on the host.",
            ForgetQuestion.hostMessage("build-7.invalid", 3, approval),
        )
        assertEquals(listOf("web"), hostDrafts(approval).map { it.session })
    }

    @Test fun aListedDraftKeepsTheSameLinesAsASingleQuestion() {
        val draft = composing("unfinished")
        draft.file = DraftFile("notes.txt", byteArrayOf(1))
        drafts[api] = draft
        val approval = hostApproval(listOf(api, web))
        val listed = hostDrafts(approval).single()
        assertEquals(
            listOf("build-7.invalid › api › workspace api › tab 1 › shell", "“unfinished”", "notes.txt attached"),
            listed.lines,
        )
        assertTrue(
            "a list uses the lines one session's question already shows",
            message().endsWith(listed.lines.joinToString("\n")),
        )
    }

    @Test fun aListedDraftQuotesUpToTheSameLimit() {
        drafts[api] = composing("z".repeat(DraftQuote.LIMIT + 20))
        drafts[web] = composing("check the build", "build-7.invalid › web › shell")
        val quoted = hostDrafts(hostApproval(listOf(api, web))).first().lines.single { it.startsWith("“") }
        assertEquals(DraftQuote.LIMIT, quoted.removeSurrounding("“", "”").removeSuffix("…").length)
        assertTrue(quoted.endsWith("…”"))
    }

    @Test fun theEditQuestionNamesTheDestinationAndEveryDraft() {
        drafts[api] = composing("unfinished")
        drafts[web] = composing("check the build", "build-7.invalid › web › workspace web › tab 1 › shell")
        val approval = editApproval()
        val movedTo = approval.moved.first().destination
        assertEquals("ops@10.0.0.5", movedTo)
        assertEquals(
            "Save this edit to ops@10.0.0.5 and discard 2 drafts?",
            ForgetQuestion.editTitle(movedTo, approval.forget.drafts.size),
        )
        assertEquals(
            "Saving this edit ends the 3 saved sessions of build-7.invalid and discards " +
                "2 unsent drafts on api and web. The saved sessions now reach ops@10.0.0.5. " +
                "Herdr keeps running on the host.",
            ForgetQuestion.editMessage("build-7.invalid", 3, movedTo, approval.forget),
        )
        assertEquals("Save and Discard", ForgetQuestion.EDIT_CONFIRM)
        assertEquals(
            listOf("api", "web"),
            hostDrafts(approval.forget).map { it.session },
        )
    }

    @Test fun anEditQuestionForOneDraftSaysOne() {
        drafts[web] = composing("check the build", "build-7.invalid › web › shell")
        val approval = editApproval(hostname = "build-8.invalid", port = 2222, username = "test")
        val movedTo = approval.moved.first().destination
        assertEquals("test@build-8.invalid:2222", movedTo)
        assertEquals(
            "Save this edit to test@build-8.invalid:2222 and discard 1 draft?",
            ForgetQuestion.editTitle(movedTo, approval.forget.drafts.size),
        )
        assertEquals(
            "Saving this edit ends the 3 saved sessions of build-7.invalid and discards " +
                "1 unsent draft on web. The saved sessions now reach test@build-8.invalid:2222. " +
                "Herdr keeps running on the host.",
            ForgetQuestion.editMessage("build-7.invalid", 3, movedTo, approval.forget),
        )
        assertEquals(listOf("web"), hostDrafts(approval.forget).map { it.session })
    }

    @Test fun aRefusedEditSaysItSavedNothing() {
        assertEquals(
            "Nothing was saved. The host, its sessions or a draft changed. Edit the host again.",
            ForgetQuestion.EDIT_REFUSED,
        )
        assertNotEquals(
            "a refused edit is not a refused removal",
            ForgetQuestion.REFUSED,
            ForgetQuestion.EDIT_REFUSED,
        )
    }

    @Test fun theForgetKeyQuestionNamesEverySiblingDraft() {
        drafts[api] = composing("unfinished")
        drafts[ops] = composing("ops only", "build-7.invalid › ops › shell")
        val approval = keyApproval(listOf(api, web, ops))
        assertEquals("[build-7.invalid]:22", api.endpoint)
        assertEquals(
            "Forget the trusted key for [build-7.invalid]:22 and discard 2 drafts?",
            ForgetQuestion.keyTitle(api.endpoint, approval.forget.drafts.size),
        )
        assertEquals(
            "Forgetting the trusted key for [build-7.invalid]:22 affects 3 sessions and " +
                "discards 2 unsent drafts on api and shell. Confirm any key change with the host " +
                "administrator first. Verify the fingerprint before connecting. Herdr keeps running on the host.",
            ForgetQuestion.keyMessage(api.endpoint, approval.forget.hosts.size, approval.forget),
        )
        assertEquals(listOf("api", "shell"), hostDrafts(approval.forget).map { it.session })
        assertEquals("Forget Key and Discard", ForgetQuestion.KEY_CONFIRM)
    }

    @Test fun aForgetKeyQuestionForOneDraftSaysOne() {
        drafts[ops] = composing("ops only", "build-7.invalid › ops › shell")
        val approval = keyApproval(listOf(api, web, ops))
        assertEquals(
            "Forget the trusted key for [build-7.invalid]:22 and discard 1 draft?",
            ForgetQuestion.keyTitle(api.endpoint, approval.forget.drafts.size),
        )
        assertEquals(
            "Forgetting the trusted key for [build-7.invalid]:22 affects 3 sessions and " +
                "discards 1 unsent draft on shell. Confirm any key change with the host " +
                "administrator first. Verify the fingerprint before connecting. Herdr keeps running on the host.",
            ForgetQuestion.keyMessage(api.endpoint, approval.forget.hosts.size, approval.forget),
        )
        assertEquals(listOf("shell"), hostDrafts(approval.forget).map { it.session })
    }

    @Test fun aRefusedKeyForgetSaysItForgotNothing() {
        assertEquals(
            "Nothing was forgotten. The host key, its sessions or a draft changed. Review the key again.",
            ForgetQuestion.KEY_REFUSED,
        )
        assertNotEquals(
            "a refused key forget is not a refused removal",
            ForgetQuestion.REFUSED,
            ForgetQuestion.KEY_REFUSED,
        )
        assertNotEquals(
            "a refused key forget is not a refused edit",
            ForgetQuestion.EDIT_REFUSED,
            ForgetQuestion.KEY_REFUSED,
        )
    }
}
