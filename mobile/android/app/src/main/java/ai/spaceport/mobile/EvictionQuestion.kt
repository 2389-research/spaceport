// ABOUTME: Words the question an Android open asks before it discards a retained unsent draft.
// ABOUTME: Names the opener, the least recently used victim and every session that stays.
package ai.spaceport.mobile

/**
 * The copy for one eviction question, frozen when the question opens.
 *
 * [RetainedEviction.Approval] holds what an answer is bound to; this holds what the question says,
 * so an edit to a draft or a reorder of the retained list cannot change words already on screen.
 * Refusing a stale answer stays with [RetainedEviction.permits]; these strings only describe the
 * open the person approved.
 */
internal class EvictionQuestion private constructor(
    val title: String,
    val message: String,
    val confirm: String,
    val drafts: List<DraftLine>,
) {
    /** One unsent draft the open would discard, as the composer already names it. */
    class DraftLine(
        /** The session that would lose the draft: its SSH destination and Herdr session. */
        val who: String,
        /** The pane the draft was written for, from the composer's path, or "No pane chosen". */
        val destination: String,
        /** The unsent text, without quotes; empty when only an attachment is waiting. */
        val text: String,
        /** What is attached beside or instead of the text. */
        val attachment: Attachment,
    )

    /** The attachment one unsent draft carries; a view words each one for the person. */
    sealed interface Attachment {
        data object None : Attachment

        data object Screenshot : Attachment

        /** A chosen file, kept by name because the name is all the question can show of it. */
        data class File(val name: String) : Attachment
    }

    companion object {
        /** The title states the loss; the positive button is the action that causes it. */
        private const val TITLE = "Discard the least recently used session’s draft?"
        private const val CONFIRM = "Open and Discard"

        /** A draft typed before a pane was chosen, as the composer shows it. */
        private const val NO_PANE = "No pane chosen"

        /**
         * The question for one [approval], asked while [order] is the retained order before the open.
         *
         * The sessions that stay are read from [order] as it stands, so the question names every
         * session this open keeps. [destination] is the victim draft's composer path, empty before a
         * pane was chosen.
         */
        fun of(
            approval: RetainedEviction.Approval,
            order: Collection<HostProfile>,
            destination: String,
        ): EvictionQuestion {
            val victim = approval.victim.sessionLabel
            return EvictionQuestion(
                title = TITLE,
                message = "Spaceport keeps ${RetainedSessions.CAPACITY} sessions connected. Opening " +
                    "${approval.opening.sessionLabel} ends the least recently used session, $victim, and " +
                    "discards its unsent draft. ${stays(order.filter { it != approval.victim })}",
                confirm = CONFIRM,
                drafts = listOf(
                    DraftLine(
                        who = victim,
                        destination = destination.ifEmpty { NO_PANE },
                        text = approval.draft.note,
                        attachment = attachmentOf(approval.draft),
                    ),
                ),
            )
        }

        /** Name the retained sessions without assuming connectivity or draft contents. */
        private fun stays(survivors: Collection<HostProfile>): String {
            val names = survivors.map { it.sessionLabel }
            return when (names.size) {
                0 -> "No other session stays retained."
                1 -> "${names.single()} stays open."
                else -> "${names.dropLast(1).joinToString(", ")} and ${names.last()} stay open."
            }
        }

        private fun attachmentOf(draft: DraftLeave.Discard): Attachment = when {
            draft.file != null -> Attachment.File(draft.file.name)
            draft.png != null -> Attachment.Screenshot
            else -> Attachment.None
        }
    }
}
