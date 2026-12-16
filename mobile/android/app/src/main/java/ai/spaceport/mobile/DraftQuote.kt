// ABOUTME: Quotes one unsent draft's pane, text and attachment for the question that names it.
// ABOUTME: Bounds the quote by code points so no question ever shows half an emoji.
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
