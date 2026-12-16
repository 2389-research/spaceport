// ABOUTME: Words the question an Android Remove asks before it discards a retained unsent draft.
// ABOUTME: Names the saved session, its one draft and the Herdr session that keeps running.
package ai.spaceport.mobile

/**
 * The copy for the question one saved session's removal asks before it discards that session's draft.
 *
 * [RetainedForget] holds what an answer is bound to; these functions word what the question says,
 * and the dialog keeps the result, so an edit to the draft under the open question cannot change the
 * words already on screen. Refusing a stale answer stays with [RetainedForget.permits]; these strings
 * only describe the removal the person approved, and nothing here reads or writes a draft.
 *
 * It words exactly one saved session, whose removal names at most one draft:
 * [RetainedForget.preflight] answers at most one draft for a batch of one. A path that ends several
 * sessions at once needs its own question over the whole batch.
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
}
