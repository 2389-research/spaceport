// ABOUTME: Draws a prepared Briefing roster with the phone's own agent row style.
// ABOUTME: Each row is one screen-reader stop; nothing here selects, reviews, opens or sends.
package ai.spaceport.mobile

import android.annotation.SuppressLint
import android.content.Context
import android.view.View
import android.widget.LinearLayout

/**
 * The Briefing roster's rows, drawn from the list its caller prepared.
 *
 * The rows are the phone's own agent rows ([PhoneUi.row]): the daemon's status colors the dot and
 * is drawn beside the age, the caller's name is the title, and the detail states whether the report
 * is fresh or the last one retained, how old it is, and whether the app's review marker stands for
 * that session. A row draws no connection, daemon boot or pane id, and this view neither selects a
 * session, marks one reviewed, opens a terminal, asks a daemon nor sends anything: [onSession] is
 * what the caller that wires the screen decides a tap means.
 *
 * [nameOf] and the keys [draw] is given are the caller's own: the roster's rows carry no display
 * name and no review marker of their own.
 */
// Built in code with the caller's names and keys; never inflated from XML.
@SuppressLint("ViewConstructor")
internal class BriefingRosterView(
    context: Context,
    private val nameOf: (RosterKey) -> String,
    private val onSession: (RosterKey) -> Unit,
) : LinearLayout(context) {
    private val ui = PhoneUi(context)

    init {
        orientation = LinearLayout.VERTICAL
    }

    /**
     * Draws [list] in place of whatever this roster showed.
     *
     * Each session's row carries its prepared [RosterKey] as its tag, so a screen or a test finds
     * the row for a session it knows by that key while none of the key is ever drawn. A tap hands
     * [onSession] that same key. The row is one accessibility stop that speaks its name, the
     * daemon's status, the observation, the review marker and the selection; a note is plain muted
     * text and never a claim about an agent. [reviewed] is the caller's per-session review marker:
     * a row whose key it holds says `Reviewed`, and no other row's words change.
     */
    fun draw(list: BriefingList, reviewed: Set<RosterKey> = emptySet()) {
        removeAllViews()
        for (item in briefingRosterItems(list, nameOf, reviewedOf = { key -> key in reviewed })) {
            when (item) {
                is BriefingRosterItem.Note ->
                    addView(ui.text(item.text, 16, ui.muted).apply {
                        setPadding(ui.dp(4), ui.dp(16), ui.dp(4), ui.dp(8))
                    })

                is BriefingRosterItem.Session -> {
                    val row = ui.row(this, item.name, item.detail, item.status, action = { onSession(item.key) })
                    row.tag = item.key
                    row.isSelected = item.chosen
                    row.contentDescription = item.label
                    // The row states the same words in one stop, so its children are not stops
                    // of their own and are not read twice.
                    for (index in 0 until row.childCount) {
                        row.getChildAt(index).importantForAccessibility =
                            View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
                    }
                }
            }
        }
    }
}
