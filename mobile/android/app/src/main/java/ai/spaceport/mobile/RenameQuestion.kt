// ABOUTME: Words the question an Android rename asks before it discards a retained unsent draft.
// ABOUTME: Names the older saved session and quotes the one draft the new name would end.
package ai.spaceport.mobile

/**
 * The copy for the question one rename asks before it discards a saved session's draft.
 *
 * [RenameDraft.Approval] holds what an answer is bound to; this holds what the question says, so an
 * edit to the draft under the open question cannot change words already on screen. Refusing a stale
 * answer stays with [RenameDraft.permits]; these strings only describe the rename the person
 * approved, and nothing here reads or writes a draft.
 *
 * A rename replaces one saved session, so one question names at most one draft: [RenameDraft] asks
 * [RetainedForget] about a batch of one.
 */
internal class RenameQuestion private constructor(
    /** Names the loss; the saved session keeps its place in Home. */
    val title: String,
    /** What the save does, then every part of the draft it would discard. */
    val message: String,
    /** The destructive answer, named for the save rather than a bare "OK". */
    val confirm: String,
    /** Said when an answer no longer matches: the rename it approved did not happen. */
    val refused: String,
) {
    companion object {
        private const val TITLE = "Save the rename and discard a draft?"
        private const val CONFIRM = "Save and Discard"

        private const val REFUSED =
            "Nothing was renamed. The name, session or draft changed. Rename it again."

        /**
         * The question for one [approval], with the older draft's pane named by [destination].
         *
         * [destination] is the pane the draft was written for, as the composer names it, read when
         * the question was asked. A long draft is quoted only up to [DraftQuote.LIMIT] so the
         * question stays readable; [RenameDraft.permits] still compares all of it, and an edit past
         * the quote is a new question.
         */
        fun of(approval: RenameDraft.Approval, destination: String): RenameQuestion {
            val draft = DraftQuote.lines(approval.forget.drafts.single().draft, destination)
            return RenameQuestion(
                title = TITLE,
                message = listOfNotNull(
                    "Saving the new name ends the older connection to " +
                        "${approval.older.sessionLabel} and discards its unsent draft. " +
                        "The saved session keeps its place in Home.",
                    draft.joinToString("\n").takeIf { it.isNotEmpty() },
                ).joinToString("\n\n"),
                confirm = CONFIRM,
                refused = REFUSED,
            )
        }
    }
}
