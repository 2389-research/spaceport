// ABOUTME: Asks an Android open to approve the unsent draft a third retained session would discard.
// ABOUTME: Opens only on that answer, and only while the retained order, host and draft still agree.
package ai.spaceport.mobile

import android.app.AlertDialog
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.core.view.ViewCompat

/**
 * The question an open past [RetainedSessions.CAPACITY] asks before it retires a draft.
 *
 * [show] preflights the open with [RetainedEviction] and asks only when that open would discard an
 * unsent draft. Nothing opens until the person presses the positive button, and the open runs then
 * only while [RetainedEviction.permits] still agrees with the retained order, the host and the
 * victim draft. A stale answer closes the question, opens nothing and leaves every draft and
 * retained session as it stands; choosing the session again asks about the drafts as they are then.
 */
internal class EvictionAsk {
    private var current: AlertDialog? = null
    val showing get() = current?.isShowing == true

    fun dismiss() {
        current?.dismiss()
        current = null
    }

    /**
     * True when a question is showing, so [open] waits for the answer.
     *
     * [open] runs at once when the open retires no unsent draft, and otherwise only from the
     * positive button. Asking writes no draft and changes no retained session.
     */
    fun show(
        activity: MainActivity,
        ui: PhoneUi,
        phone: RetainedPhone,
        host: HostProfile,
        open: () -> Unit,
    ): Boolean {
        if (showing) return true
        val order = { phone.sessions.keys }
        val draftOf = { retained: HostProfile -> phone.sessions[retained]?.draft }
        val approval = RetainedEviction.preflight(host, order(), draftOf) ?: return false
        val question = EvictionQuestion.of(approval, order(), draftOf(approval.victim)?.label.orEmpty())
        val dialog =
            AlertDialog.Builder(activity)
                .setTitle(question.title)
                .setView(ScrollView(activity).apply { addView(bodyOf(activity, ui, question)) })
                .setNegativeButton("Cancel", null)
                .setPositiveButton(question.confirm, null)
                .create()
        current = dialog
        dialog.setOnDismissListener { if (current === dialog) current = null }
        dialog.show()
        // Cancel holds the focus, so neither a drag nor a stray key press discards the draft.
        dialog.getButton(AlertDialog.BUTTON_NEGATIVE)?.requestFocus()
        dialog.getButton(AlertDialog.BUTTON_POSITIVE)?.setOnClickListener {
            if (current !== dialog || !showing) return@setOnClickListener
            dismiss()
            if (activity.isDestroyed || activity.isFinishing || activity.isChangingConfigurations) return@setOnClickListener
            if (host in phone.hosts.profiles() && RetainedEviction.permits(approval, host, order(), draftOf)) open()
            else
                activity.toast(
                    "Nothing opened. The session or draft changed. Choose the session again."
                )
        }
        return true
    }

    /** The message and the draft it names, so a long draft scrolls instead of clipping a button. */
    private fun bodyOf(activity: MainActivity, ui: PhoneUi, question: EvictionQuestion): LinearLayout =
        ui.column().apply {
            setPadding(ui.dp(22), 0, ui.dp(22), ui.dp(4))
            addView(ui.text(question.message, 15, ui.ink))
            for (line in question.drafts) {
                addView(
                    ui.text(line.who, 14, ui.ink, bold = true).apply {
                        setPadding(0, ui.dp(12), 0, 0)
                        ViewCompat.setAccessibilityHeading(this, true)
                    }
                )
                addView(ui.text(line.destination, 12, ui.muted))
                if (line.text.isNotEmpty()) addView(ui.text("“${line.text}”", 13, ui.ink))
                when (val attachment = line.attachment) {
                    is EvictionQuestion.Attachment.None -> {}
                    is EvictionQuestion.Attachment.Screenshot ->
                        addView(ui.text(activity.getString(R.string.terminal_image_attached), 12, ui.accent))
                    is EvictionQuestion.Attachment.File ->
                        addView(ui.text("${attachment.name} attached", 12, ui.accent))
                }
            }
        }
}
