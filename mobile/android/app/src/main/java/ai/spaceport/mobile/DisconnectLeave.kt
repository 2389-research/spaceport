// ABOUTME: Decides the question an explicit Disconnect asks before it discards an unsent draft.
// ABOUTME: Rechecks the answered action, session and draft, so a stale answer never disconnects.
package ai.spaceport.mobile

/** What an explicit Disconnect does next. */
internal sealed interface DisconnectStep {
    /** Ask this question before the session goes; nothing has been discarded yet. */
    class Ask(
        /** The action, session and draft this question belongs to. */
        val approval: RetainedLeave.Approval,
        /** The pane destination the person reads, as the draft names it now. */
        val label: String,
        /** True when an earlier answer was refused, so this question carries different content. */
        val reasked: Boolean,
    ) : DisconnectStep

    /** The leave discards no unsent draft, or the person's answer still matches, so it may go. */
    data object Disconnect : DisconnectStep

    /** A stale answer no longer has a draft to ask about. Keep the session. */
    data object Stay : DisconnectStep
}

/**
 * The question Disconnect in the terminal's Session menu asks before it ends a retained session.
 *
 * Disconnect closes the retained controller and `SessionController.close` clears the only copy of
 * the session's draft, so an unsent draft, its attachment and the pane it was written for would go
 * with it. [RetainedLeave] binds an answer to the action, the session and the draft's exact
 * contents; this object only decides which step comes next and writes nothing, so the caller still
 * ends the session itself.
 */
internal object DisconnectLeave {
    /** The title of the one question Disconnect asks. */
    const val TITLE = "Discard unsent draft?"

    /** The destructive answer, named for what it does rather than a bare "OK". */
    const val CONFIRM = "Disconnect and Discard"

    /** The default answer. It writes nothing, so the session keeps its draft. */
    const val CANCEL = "Cancel"

    /** How many characters of the draft's own text a question quotes before it stops short. */
    const val PREVIEW_LIMIT = 160

    /**
     * Said above a question whose earlier answer no longer matched.
     *
     * It names neither the session nor the draft alone: an answer refuses over a changed draft and
     * over another session alike.
     */
    const val REASKED =
        "The session or its draft changed after the last question, so nothing was discarded. " +
            "This is a new question about what Disconnect discards now."

    /**
     * The step an unanswered Disconnect takes for [host].
     *
     * [draftOf] reads a retained session's only draft store and answers null for a session this
     * phone does not retain. A session with nothing unsent asks no question.
     */
    fun preflight(host: HostProfile, draftOf: (HostProfile) -> SessionDraft?): DisconnectStep {
        val draft = draftOf(host) ?: return DisconnectStep.Disconnect
        val approval = RetainedLeave.preflight(RetainedLeave.Action.Disconnect, host) { draft }
            ?: return DisconnectStep.Disconnect
        return DisconnectStep.Ask(approval, draft.label, reasked = false)
    }

    /**
     * The step after the person answers [asked].
     *
     * A draft edited, retargeted, attached to, replaced, sent or already closed since the question
     * opened is not the draft they approved, so nothing disconnects: they are asked again about
     * whatever the leave would discard now. If the draft is gone, the answer does nothing.
     */
    fun answer(
        asked: DisconnectStep.Ask,
        host: HostProfile,
        draftOf: (HostProfile) -> SessionDraft?,
    ): DisconnectStep {
        if (RetainedLeave.permits(asked.approval, RetainedLeave.Action.Disconnect, host, draftOf))
            return DisconnectStep.Disconnect
        val again = preflight(host, draftOf) as? DisconnectStep.Ask ?: return DisconnectStep.Stay
        return DisconnectStep.Ask(again.approval, again.label, reasked = true)
    }

    /**
     * The question's text: the session it ends, then every part of the draft it would discard.
     *
     * The pane line is [DisconnectStep.Ask.label] as the draft names it, so the question reads the
     * same words the Compose dialog shows. The draft's own text is quoted only up to
     * [PREVIEW_LIMIT], so a long draft stays readable; [answer] still compares all of it, and an
     * edit past the quote is a different draft. A refused answer's question says so first.
     */
    fun message(asked: DisconnectStep.Ask, host: HostProfile): String {
        val discard = asked.approval.draft
        val draft = buildList {
            if (asked.label.isNotBlank()) add(asked.label)
            if (discard.note.isNotEmpty()) add("“${preview(discard.note)}”")
            if (discard.png != null) add("Screenshot attached")
            discard.file?.let { add("${it.name} attached") }
        }
        return listOfNotNull(
            if (asked.reasked) REASKED else null,
            "Disconnecting from ${host.destination} · ${host.session} discards 1 unsent draft. " +
                "Its Herdr session keeps running on the host.",
            draft.joinToString("\n").takeIf { it.isNotEmpty() },
        ).joinToString("\n\n")
    }

    /**
     * [text] up to [PREVIEW_LIMIT] code points, marked with an ellipsis when it stops short.
     *
     * It counts code points rather than chars, so an emoji written as two chars is never cut in
     * half and the dialog never shows a broken glyph.
     */
    private fun preview(text: String): String {
        if (text.codePointCount(0, text.length) <= PREVIEW_LIMIT) return text
        return text.substring(0, text.offsetByCodePoints(0, PREVIEW_LIMIT)) + "…"
    }
}
