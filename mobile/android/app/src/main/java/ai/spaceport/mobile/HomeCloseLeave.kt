// ABOUTME: Asks before Home closes a session that cannot park and discards its unsent draft.
// ABOUTME: Rechecks the leaving phase and the draft's exact contents, so a stale answer closes nothing.
package ai.spaceport.mobile

/** What Home does with the session it leaves, once [HomeCloseLeave] has looked at it. */
internal sealed interface HomeCloseStep {
    /** Home may take its exit now: it discards no unsent draft, or the answer still matches. */
    data object Leave : HomeCloseStep

    /** Ask this question before Home closes the session; nothing has been discarded yet. */
    class Ask(
        /** The draft this close would discard, read once so a later edit is a different draft. */
        val discard: DraftLeave.Discard,
        /** The pane destination the person reads, as the draft names it now. */
        val label: String,
        /** True when an earlier answer was refused, so this question carries different content. */
        val reasked: Boolean,
    ) : HomeCloseStep
}

/**
 * The question Back and Home ask before they close a retained session and discard its draft.
 *
 * Home is a leave, not a disconnect. [HomeLeavePolicy] parks a connected session, so the daemon
 * keeps its terminal and the retained session keeps its draft, and it leaves an already parked
 * session as it stands; neither discards anything, so neither asks. A session with no live terminal
 * to keep is closed instead, and `SessionController.close` clears the only copy of its draft, its
 * attachment and the pane it was written for. [HomeLeavePolicy.decide] already names that loss; this
 * object decides only whether the person must approve it first, and words the question.
 *
 * It is nonvisual and writes nothing, so the caller still leaves for Home itself. An answer holds
 * only while the session still closes and the draft is the one the person read: a phase that can
 * park again keeps the draft instead, and an edited, retargeted, replaced, sent or closed draft asks
 * again about what leaving would discard now.
 */
internal object HomeCloseLeave {
    /** The title of the one question Home asks. */
    const val TITLE = "Discard unsent draft?"

    /** The destructive answer, named for the leave it performs rather than a bare "OK". */
    const val CONFIRM = "Leave and Discard"

    /** The default answer. It writes nothing, so the session keeps its draft. */
    const val CANCEL = "Cancel"

    /**
     * Said above a question whose earlier answer no longer matched.
     *
     * It names neither the session nor the draft alone: an answer refuses over a changed draft and
     * over a session that stopped closing alike.
     */
    const val REASKED =
        "The session or its draft changed after the last question, so nothing was discarded. " +
            "This is a new question about what leaving discards now."

    /**
     * The step leaving a session in [phase] that holds [draft] takes.
     *
     * [phase] is the leaving session's [ConnectionPhase] and [draft] the draft store it holds; both
     * are null when no session is retained. Deciding reads them and nothing else, so the caller
     * still closes the session itself.
     */
    fun preflight(phase: ConnectionPhase?, draft: SessionDraft?): HomeCloseStep =
        asking(phase, draft, reasked = false) ?: HomeCloseStep.Leave

    /**
     * The step after the person answers [asked].
     *
     * A phase that no longer closes the session keeps the draft, so nothing is discarded and Home
     * goes without another question. A draft edited, retargeted, attached to, replaced, sent or
     * already closed since the question opened is not the draft they approved, so they are asked
     * again about whatever the close would discard now.
     */
    fun answer(
        asked: HomeCloseStep.Ask,
        phase: ConnectionPhase?,
        draft: SessionDraft?,
    ): HomeCloseStep {
        val now = asking(phase, draft, reasked = true) ?: return HomeCloseStep.Leave
        if (draft != null && DraftLossPolicy.permits(asked.discard, draft, retainsDraft = false))
            return HomeCloseStep.Leave
        return now
    }

    /**
     * The question's text: the session it closes, then every part of the draft it would discard.
     *
     * The pane line is [HomeCloseStep.Ask.label] as the draft names it, so the question reads the
     * same words the composer shows. A long draft is quoted only up to [DraftQuote.LIMIT], so the
     * question stays readable; [answer] still compares all of it. A refused answer's question says
     * so first.
     */
    fun message(asked: HomeCloseStep.Ask, host: HostProfile): String {
        val draft = DraftQuote.lines(asked.discard, asked.label)
        return listOfNotNull(
            if (asked.reasked) REASKED else null,
            "Leaving ${host.destination} · ${host.session} for Home closes this session and " +
                "discards 1 unsent draft.",
            draft.joinToString("\n").takeIf { it.isNotEmpty() },
        ).joinToString("\n\n")
    }

    /** The question this close needs now, or null when [phase] and [draft] discard nothing. */
    private fun asking(
        phase: ConnectionPhase?,
        draft: SessionDraft?,
        reasked: Boolean,
    ): HomeCloseStep.Ask? {
        val loss = (HomeLeavePolicy.decide(phase, draft) as? HomeExit.Close)?.loss
        val discard = loss as? DraftLeave.Discard ?: return null
        return HomeCloseStep.Ask(discard, draft?.label.orEmpty(), reasked)
    }
}
