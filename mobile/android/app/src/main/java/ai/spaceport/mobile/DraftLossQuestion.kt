// ABOUTME: Words every Android question that asks before a leave would discard an unsent draft.
// ABOUTME: Quotes one draft's pane, text and attachment, bounded so no question shows half an emoji.
package ai.spaceport.mobile

/**
 * How a question names the one unsent draft it would discard.
 *
 * The pane line comes first, as the composer already names it, then the draft's own text in quotes
 * and the attachment beside or instead of it. Every question that discards exactly one draft reads
 * these lines, so a long draft looks the same wherever it is asked about. This is formatting only:
 * nothing here reads or writes a draft.
 */
internal object DraftQuote {
    /** How many code points of a draft's own text a question quotes before it stops short. */
    const val LIMIT = 160

    /**
     * The lines a question shows for the [discard] it would make, with its pane named by [label].
     *
     * A draft with only an attachment quotes no text, and a draft written before a pane was chosen
     * has no pane line. The remaining unsent content always fills at least one line.
     */
    fun lines(discard: DraftLeave.Discard, label: String): List<String> = buildList {
        if (label.isNotBlank()) add(label)
        if (discard.note.isNotEmpty()) add("“${preview(discard.note)}”")
        if (discard.png != null) add("Screenshot attached")
        discard.file?.let { add("${it.name} attached") }
    }

    /**
     * [note] up to [LIMIT] code points, marked with an ellipsis when it stops short.
     *
     * It counts code points rather than chars, so an emoji written as two chars is never cut in
     * half and the dialog never shows a broken glyph.
     */
    private fun preview(note: String): String {
        if (note.codePointCount(0, note.length) <= LIMIT) return note
        return note.substring(0, note.offsetByCodePoints(0, LIMIT)) + "…"
    }
}

/** A draft typed before a pane was chosen, as the composer shows it. */
private const val NO_PANE = "No pane chosen"

/**
 * The copy for one draft-loss confirmation, frozen when the question opens.
 *
 * [DraftLossApproval] holds what an answer is bound to; this holds what the question says, so an
 * edit to a draft or a reorder of the retained list cannot change words already on screen. Refusing
 * a stale answer stays with [DraftLossPolicy.permits]; these strings only describe the leave the
 * person approved, and nothing here reads or writes a draft.
 *
 * It words every explicit leave that can discard an unsent draft: Disconnect in the terminal's
 * Session menu, Home closing a session it cannot park, an open that retires the least recently used
 * session, a removal of one session or a whole host, a host edit, a rename and a trusted-key forget.
 * The multi-draft leaves list every draft they would discard, in the order the batch stands.
 */
internal class DraftLossQuestion private constructor(
    /** The leave this question asks about. */
    val action: DraftLossAction,
    /** Every draft the leave would discard, as the approval bound them. */
    val losses: List<DraftLossEntry>,
    /** True when an earlier answer no longer matched, so this question carries different content. */
    val askedAgain: Boolean,
    /** Names the loss; the positive button names the action that causes it. */
    val title: String,
    /** What the action does, then every part of the draft it would discard. */
    val message: String,
    /** The destructive answer, named for what it does rather than a bare "OK". */
    val confirm: String,
    /** Said when an answer no longer matches: the action it approved did not happen. */
    val refused: String,
    /** Every draft the question lists, worded as the composer names it. */
    val drafts: List<DraftLine>,
) {
    /** One unsent draft a question names; a view words each one for the person. */
    class DraftLine private constructor(
        /** The session that would lose the draft: its SSH destination and Herdr session. */
        val who: String,
        /** The pane the draft was written for, or "No pane chosen" for a draft before a pane. */
        val destination: String,
        /** The unsent text without quotes; empty when only an attachment is waiting. */
        val text: String,
        /** What is attached beside or instead of the text. */
        val attachment: Attachment,
        /** The pane, quoted text and attachment [DraftQuote] words for this draft. */
        val lines: List<String>,
    ) {
        companion object {
            /** This draft as a question names it, with its pane named by [pane] when it has one. */
            fun of(discard: DraftLeave.Discard, who: String, pane: String): DraftLine =
                DraftLine(
                    who = who,
                    destination = pane.ifEmpty { NO_PANE },
                    text = discard.note,
                    attachment = DraftLossQuestion.Attachment.of(discard),
                    lines = DraftQuote.lines(discard, pane),
                )
        }
    }

    /** The attachment one unsent draft carries; a view words each one for the person. */
    sealed interface Attachment {
        data object None : Attachment

        data object Screenshot : Attachment

        /** A chosen file, kept by name because the name is all the question can show of it. */
        data class File(val name: String) : Attachment

        companion object {
            /** The one attachment a view shows for [draft]; a file takes precedence over a screenshot. */
            fun of(draft: DraftLeave.Discard): Attachment = when {
                draft.file != null -> File(draft.file.name)
                draft.png != null -> Screenshot
                else -> None
            }
        }
    }

    companion object {
        /** The default answer. It writes nothing, so the session keeps its draft. */
        const val CANCEL = "Cancel"

        /** The title Disconnect and Home share: the draft that would go with the session. */
        const val DISCARD_TITLE = "Discard unsent draft?"

        /** The title an open past the retention cap asks under. */
        const val EVICTION_TITLE = "Discard the least recently used session’s draft?"

        /** The title a rename asks under. */
        const val RENAME_TITLE = "Save the rename and discard a draft?"

        /** The destructive answer Disconnect names for what it does. */
        const val DISCONNECT_CONFIRM = "Disconnect and Discard"

        /** The destructive answer Home names for the leave it performs. */
        const val HOME_CLOSE_CONFIRM = "Leave and Discard"

        /** The destructive answer a removal names for what it does. */
        const val REMOVE_CONFIRM = "Remove and Discard"

        /** The destructive answer a save names for what it discards. */
        const val SAVE_CONFIRM = "Save and Discard"

        /** The destructive answer an open names for what it performs. */
        const val OPEN_CONFIRM = "Open and Discard"

        /** The destructive answer a trusted-key forget names for what it discards. */
        const val KEY_CONFIRM = "Forget Key and Discard"

        /** Said when a removal answer no longer matches: the removal it approved did not happen. */
        const val REMOVE_REFUSED =
            "Nothing was removed. The session or draft changed. Remove it again."

        /** Said when an edit answer no longer matches: the edit it approved was not saved. */
        const val EDIT_REFUSED =
            "Nothing was saved. The host, its sessions or a draft changed. Edit the host again."

        /** Said when a key answer no longer matches: the key it approved was not forgotten. */
        const val KEY_REFUSED =
            "Nothing was forgotten. The host key, its sessions or a draft changed. Review the key again."

        /** Said when an open answer no longer matches: the open it approved did not happen. */
        const val OPEN_REFUSED =
            "Nothing opened. The session or draft changed. Choose the session again."

        /** Said when a rename answer no longer matches: the rename it approved did not happen. */
        const val RENAME_REFUSED =
            "Nothing was renamed. The name, session or draft changed. Rename it again."

        /**
         * Said above a Disconnect question whose earlier answer no longer matched.
         *
         * It names neither the session nor the draft alone: an answer refuses over a changed draft
         * and over another session alike.
         */
        const val DISCONNECT_REASKED =
            "The session or its draft changed after the last question, so nothing was discarded. " +
                "This is a new question about what Disconnect discards now."

        /**
         * Said above a Home close question whose earlier answer no longer matched.
         *
         * It names neither the session nor the draft alone: an answer refuses over a changed draft
         * and over a session that stopped closing alike.
         */
        const val HOME_CLOSE_REASKED =
            "The session or its draft changed after the last question, so nothing was discarded. " +
                "This is a new question about what leaving discards now."

        /**
         * The question for one [approval], with each draft's pane named by [labelOf].
         *
         * [askedAgain] is true when an earlier answer was refused, so Disconnect and Home say so
         * above the new question. [hostName] is the host as Home names it for a host removal or
         * edit, and [order] is the retained order before an open, oldest first.
         */
        fun of(
            approval: DraftLossApproval,
            labelOf: (HostProfile) -> String,
            askedAgain: Boolean = false,
            hostName: String = "",
            order: Collection<HostProfile> = emptyList(),
        ): DraftLossQuestion {
            val entries = approval.drafts
            val action = approval.action
            val listed = entries.map { entry ->
                val who =
                    if (action is DraftLossAction.Open) entry.host.sessionLabel
                    else entry.host.session
                DraftLossQuestion.DraftLine.of(entry.draft, who, labelOf(entry.host))
            }
            return when (action) {
                is DraftLossAction.Disconnect -> {
                    val draft = DraftQuote.lines(entries.single().draft, labelOf(action.host))
                    DraftLossQuestion(
                        action = action,
                        losses = entries,
                        askedAgain = askedAgain,
                        title = DISCARD_TITLE,
                        message = listOfNotNull(
                            if (askedAgain) DISCONNECT_REASKED else null,
                            "Disconnecting from ${action.host.destination} · ${action.host.session} " +
                                "discards 1 unsent draft. Its Herdr session keeps running on the host.",
                            draft.joinToString("\n").takeIf { it.isNotEmpty() },
                        ).joinToString("\n\n"),
                        confirm = DISCONNECT_CONFIRM,
                        refused = "",
                        drafts = listed,
                    )
                }
                is DraftLossAction.HomeClose -> {
                    val draft = DraftQuote.lines(entries.single().draft, labelOf(action.host))
                    DraftLossQuestion(
                        action = action,
                        losses = entries,
                        askedAgain = askedAgain,
                        title = DISCARD_TITLE,
                        message = listOfNotNull(
                            if (askedAgain) HOME_CLOSE_REASKED else null,
                            "Leaving ${action.host.destination} · ${action.host.session} for Home " +
                                "closes this session and discards 1 unsent draft.",
                            draft.joinToString("\n").takeIf { it.isNotEmpty() },
                        ).joinToString("\n\n"),
                        confirm = HOME_CLOSE_CONFIRM,
                        refused = "",
                        drafts = listed,
                    )
                }
                is DraftLossAction.Open -> DraftLossQuestion(
                    action = action,
                    losses = entries,
                    askedAgain = askedAgain,
                    title = EVICTION_TITLE,
                    message = "Spaceport keeps ${RetainedSessions.CAPACITY} sessions connected. " +
                        "Opening ${action.opening.sessionLabel} ends the least recently used session, " +
                        "${action.victim.sessionLabel}, and discards its unsent draft. " +
                        stays(order.filter { it != action.victim }),
                    confirm = OPEN_CONFIRM,
                    refused = OPEN_REFUSED,
                    drafts = listed,
                )
                is DraftLossAction.Remove -> {
                    val draft = DraftQuote.lines(entries.single().draft, labelOf(action.host))
                    DraftLossQuestion(
                        action = action,
                        losses = entries,
                        askedAgain = askedAgain,
                        title = "Remove ${action.host.session} and discard its draft?",
                        message = listOfNotNull(
                            "Removing ${action.host.session} from this phone ends its retained " +
                                "session and discards 1 unsent draft. Its Herdr session keeps " +
                                "running on the host.",
                            draft.joinToString("\n").takeIf { it.isNotEmpty() },
                        ).joinToString("\n\n"),
                        confirm = REMOVE_CONFIRM,
                        refused = REMOVE_REFUSED,
                        drafts = listed,
                    )
                }
                is DraftLossAction.RemoveHost -> DraftLossQuestion(
                    action = action,
                    losses = entries,
                    askedAgain = askedAgain,
                    title = "Remove $hostName and discard ${entries.size} ${draftWord(entries.size)}?",
                    message = "Removing $hostName from this phone ends its " +
                        "${savedSessions(action.hosts.size)} and discards ${entries.size} unsent " +
                        "${draftWord(entries.size)} on " +
                        "${listWords(entries.map { it.host.session })}. " +
                        "Herdr keeps running on the host.",
                    confirm = REMOVE_CONFIRM,
                    refused = REMOVE_REFUSED,
                    drafts = listed,
                )
                is DraftLossAction.EditHost -> {
                    val movedTo = action.moved.first().destination
                    DraftLossQuestion(
                        action = action,
                        losses = entries,
                        askedAgain = askedAgain,
                        title = "Save this edit to $movedTo and discard " +
                            "${entries.size} ${draftWord(entries.size)}?",
                        message = "Saving this edit ends the ${savedSessions(action.older.size)} of " +
                            "$hostName and discards ${entries.size} unsent " +
                            "${draftWord(entries.size)} on " +
                            "${listWords(entries.map { it.host.session })}. " +
                            "The saved sessions now reach $movedTo. " +
                            "Herdr keeps running on the host.",
                        confirm = SAVE_CONFIRM,
                        refused = EDIT_REFUSED,
                        drafts = listed,
                    )
                }
                is DraftLossAction.ForgetKey -> DraftLossQuestion(
                    action = action,
                    losses = entries,
                    askedAgain = askedAgain,
                    title = "Forget the trusted key for ${action.endpoint} and discard " +
                        "${entries.size} ${draftWord(entries.size)}?",
                    message = "Forgetting the trusted key for ${action.endpoint} affects " +
                        "${action.hosts.size} ${sessionWord(action.hosts.size)} and discards " +
                        "${entries.size} unsent ${draftWord(entries.size)} on " +
                        "${listWords(entries.map { it.host.session })}. Confirm any key change " +
                        "with the host administrator first. Verify the fingerprint before " +
                        "connecting. Herdr keeps running on the host.",
                    confirm = KEY_CONFIRM,
                    refused = KEY_REFUSED,
                    drafts = listed,
                )
                is DraftLossAction.Rename -> {
                    val draft = DraftQuote.lines(entries.single().draft, labelOf(action.older))
                    DraftLossQuestion(
                        action = action,
                        losses = entries,
                        askedAgain = askedAgain,
                        title = RENAME_TITLE,
                        message = listOfNotNull(
                            "Saving the new name ends the older connection to " +
                                "${action.older.sessionLabel} and discards its unsent draft. " +
                                "The saved session keeps its place in Home.",
                            draft.joinToString("\n").takeIf { it.isNotEmpty() },
                        ).joinToString("\n\n"),
                        confirm = SAVE_CONFIRM,
                        refused = RENAME_REFUSED,
                        drafts = listed,
                    )
                }
            }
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
}
