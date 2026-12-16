// ABOUTME: Words the question an Android Remove asks before it discards a retained unsent draft.
// ABOUTME: Names one saved session or a whole host, every draft it discards and what keeps running.
package ai.spaceport.mobile

/**
 * The copy for the questions a removal asks before it discards unsent drafts.
 *
 * [RetainedForget] holds what an answer is bound to; these functions word what a question says,
 * and the dialog keeps the result, so an edit to a draft under the open question cannot change the
 * words already on screen. Refusing a stale answer stays with [RetainedForget.permits]; these strings
 * only describe the removal the person approved, and nothing here reads or writes a draft.
 *
 * It words two questions: [title] and [message] name one saved session, whose removal discards at
 * most one draft, and [hostTitle], [hostMessage] and [hostDrafts] name a whole host, whose removal
 * ends every saved session of one account and so can discard several drafts at once.
 */
internal object ForgetQuestion {
    /** The default answer. It writes nothing, so the session keeps its draft. */
    const val CANCEL = "Cancel"

    /** The destructive answer, named for what it does rather than a bare "OK". */
    const val CONFIRM = "Remove and Discard"

    /** Said when an answer no longer matches: the removal it approved did not happen. */
    const val REFUSED = "Nothing was removed. The session or draft changed. Remove it again."

    /** The title names the session and the loss; the positive button names the removal. */
    fun title(session: HostProfile): String = "Remove ${session.session} and discard its draft?"

    /**
     * The question's text: the removal it performs, then every part of the draft it would discard.
     *
     * [label] is the pane the draft was written for, as the composer names it, read when the question
     * was asked. A long draft is quoted only up to [DraftQuote.LIMIT] so the question stays readable;
     * [RetainedForget.permits] still compares all of it, and an edit past the quote is a new question.
     */
    fun message(approval: RetainedForget.Approval, session: HostProfile, label: String): String {
        val draft = DraftQuote.lines(approval.drafts.single().draft, label)
        return listOfNotNull(
            "Removing ${session.session} from this phone ends its retained session and discards " +
                "1 unsent draft. Its Herdr session keeps running on the host.",
            draft.joinToString("\n").takeIf { it.isNotEmpty() },
        ).joinToString("\n\n")
    }

    /**
     * The title the Remove host question uses: the host, then the drafts that leave with it.
     *
     * [drafts] counts the sessions of the batch with an unsent draft, so the title states the same
     * count [hostDrafts] lists below it.
     */
    fun hostTitle(host: String, drafts: Int): String =
        "Remove $host and discard $drafts ${draftWord(drafts)}?"

    /**
     * The text of the Remove host question: the sessions that leave, then the drafts and the Herdr
     * sessions that keep running.
     *
     * [saved] is how many saved sessions this host removes. The batch and its drafts both come from
     * [approval], so the count here and the list [hostDrafts] builds cannot disagree.
     */
    fun hostMessage(host: String, saved: Int, approval: RetainedForget.Approval): String {
        val drafts = approval.drafts
        return "Removing $host from this phone ends its ${savedSessions(saved)} and discards " +
            "${drafts.size} unsent ${draftWord(drafts.size)} on " +
            "${listWords(drafts.map { it.host.session })}. Herdr keeps running on the host."
    }

    /**
     * Every draft the Remove host question lists, in batch order, worded as the composer names it.
     *
     * [labelOf] is the pane a draft was written for, read when the question was asked. The lines are
     * [DraftQuote]'s, so a listed draft quotes no more than a single-session question does.
     */
    fun hostDrafts(
        approval: RetainedForget.Approval,
        labelOf: (HostProfile) -> String,
    ): List<NamedDraft> = approval.drafts.map { draft ->
        NamedDraft(draft.host.session, DraftQuote.lines(draft.draft, labelOf(draft.host)))
    }

    /** One unsent draft a multi-draft question lists: the session that loses it, then its content. */
    class NamedDraft(
        /** The saved session this draft belongs to; the question lists each session once. */
        val session: String,
        /** The pane, quoted text and attachment [DraftQuote] words for this draft. */
        val lines: List<String>,
    )

    private fun draftWord(count: Int) = if (count == 1) "draft" else "drafts"

    private fun sessionWord(count: Int) = if (count == 1) "session" else "sessions"

    private fun savedSessions(count: Int) = "$count saved ${sessionWord(count)}"

    /** "api", "api and web", "api, web and spare" — one spelling for every list a question names. */
    private fun listWords(names: List<String>): String = when (names.size) {
        0 -> ""
        1 -> names.single()
        else -> "${names.dropLast(1).joinToString(", ")} and ${names.last()}"
    }
}
