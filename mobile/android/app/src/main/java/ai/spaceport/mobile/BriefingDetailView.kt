// ABOUTME: Draws one Briefing session's factual detail above its review marker and Terminal target.
// ABOUTME: Draws prepared words only; the review and Terminal targets ask their caller and enter nothing themselves.
package ai.spaceport.mobile

import android.annotation.SuppressLint
import android.content.Context
import android.view.View
import android.widget.LinearLayout

/**
 * One Briefing session's detail, drawn from the items its caller prepared.
 *
 * The session's name, the daemon's status and the age of the report they were read from are one
 * accessibility stop, so the facts are announced once and no status is read twice. A report kept
 * after the connection ended colors no dot there, so no activity is claimed still to hold. The
 * review marker beneath the facts is the person's own and names the session its one explicit
 * action sets or clears; the Terminal target below it is a separate stop named after its session,
 * not a swipe and not the row's tap, and the keycap beside it states the hardware keyboard
 * shortcut without becoming a stop of its own. Nothing here reads a projection, asks a daemon,
 * marks a row reviewed or holds a destination: [onReview] and [onTerminal] hand the caller the row
 * this detail states, and only [AgentCatalog.mark] and [BriefingVisit.openTerminal] decide what a
 * tap writes or opens. No terminal content, history or preview is drawn.
 *
 * [onTerminal] receives the [RosterSelection] the detail was prepared for, so a caller asks
 * [BriefingVisit.openTerminal] with that selection's generation and the place it was reading.
 * [onReview] receives the same selection with the marker state the detail drew.
 */
// Built in code from the caller's prepared items; never inflated from XML.
@SuppressLint("ViewConstructor")
internal class BriefingDetailView(
    context: Context,
    private val onTerminal: (RosterSelection) -> Unit,
    private val onReview: (BriefingDetailItem.Review) -> Unit,
) : LinearLayout(context) {
    private val ui = PhoneUi(context)

    init {
        orientation = LinearLayout.VERTICAL
    }

    /** Draws [items] in place of whatever this detail showed. */
    fun draw(items: List<BriefingDetailItem>) {
        removeAllViews()
        for (item in items) {
            when (item) {
                is BriefingDetailItem.Session -> addView(facts(item))

                is BriefingDetailItem.Review -> addView(review(item))

                is BriefingDetailItem.Note ->
                    addView(
                        ui.text(item.text, 16, ui.muted).apply {
                            setPadding(ui.dp(4), ui.dp(16), ui.dp(4), ui.dp(8))
                        }
                    )

                is BriefingDetailItem.Terminal ->
                    addView(
                        ui.line().apply {
                            addView(
                                ui.button("Terminal") { onTerminal(item.selection) }.apply {
                                    // A roster of agents leaves two controls called Terminal, so this
                                    // one says which session it opens and which chord opens it.
                                    contentDescription = briefingTerminalSpeech(item.name)
                                }
                            )
                            addView(ui.shortcutKeycap(BRIEFING_TERMINAL_SHORTCUT))
                        }
                    )
            }
        }
    }

    /**
     * The person's review marker and the one explicit action for the row this detail shows.
     *
     * The marker is drawn only once the person marked the session reviewed, and the button states
     * what a tap would do and names its session for a screen reader. The marker word is not a stop
     * of its own, because the button already announces the state it stands for.
     */
    private fun review(item: BriefingDetailItem.Review): View =
        ui.column().apply {
            setPadding(ui.dp(4), ui.dp(8), ui.dp(4), ui.dp(4))
            if (item.reviewed) {
                addView(
                    ui.text(REVIEWED, 14, ui.muted, true).apply {
                        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                    }
                )
            }
            addView(
                ui.button(if (item.reviewed) "Return to review" else "Mark reviewed") { onReview(item) }.apply {
                    // A roster of agents leaves many controls called "Mark reviewed", so this one
                    // says which session it marks.
                    contentDescription =
                        if (item.reviewed) "Return ${item.name} to review" else "Mark ${item.name} reviewed"
                }
            )
        }

    /** The session's facts as one stop, so its words are announced once and not as three labels. */
    private fun facts(session: BriefingDetailItem.Session): View =
        ui.column().apply {
            setPadding(ui.dp(4), ui.dp(8), ui.dp(4), ui.dp(4))
            addView(ui.text(session.name, 26, ui.ink, true))
            addView(
                ui.line().apply {
                    addView(
                        // A kept report is no current activity, so its dot stays muted while the
                        // words beside it say which status was kept.
                        ui.statusDot(dotStatus(session)),
                        LinearLayout.LayoutParams(ui.dp(9), ui.dp(9)).apply { marginEnd = ui.dp(8) }
                    )
                    addView(ui.text(session.detail, 15, ui.muted))
                }
            )
            // One stop for the whole group: a screen reader reaches these facts as the single
            // label they are, and the group is focusable so it is a stop at all.
            isFocusable = true
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_YES
            contentDescription = session.label
            // The stop states the same words, so its children are not stops of their own.
            for (index in 0 until childCount) {
                getChildAt(index).importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
            }
        }
}
