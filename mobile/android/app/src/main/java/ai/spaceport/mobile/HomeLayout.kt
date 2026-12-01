// ABOUTME: Keeps Home's search field mounted while the agent roster refreshes.
// ABOUTME: Holds the fixed controls above the scrolling results and saved sessions.
package ai.spaceport.mobile

import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import androidx.core.widget.doAfterTextChanged

internal class HomeLayout(
    root: LinearLayout,
    ui: PhoneUi,
    query: String,
    settings: () -> Unit,
    addHost: () -> Unit,
    search: (String) -> Unit,
) {
    val spinner = ProgressBar(root.context)
    val body = ui.column().apply { setPadding(ui.dp(14), 0, ui.dp(14), ui.dp(24)) }

    init {
        val header = ui.line().apply { setPadding(ui.dp(18), ui.dp(8), ui.dp(8), ui.dp(4)) }
        header.addView(ui.column().apply {
            addView(ui.text("Agents", 30, ui.ink, true))
            addView(ui.text("All sessions", 14, ui.muted))
        }, LinearLayout.LayoutParams(0, -2, 1f))
        header.addView(spinner, LinearLayout.LayoutParams(ui.dp(24), ui.dp(24)))
        header.addView(ui.button("Settings", settings))
        header.addView(ui.button("Add host", addHost))
        root.addView(header)

        val scroll = ScrollView(root.context).apply { addView(body) }
        root.addView(ui.agentSearch("Search agents, hosts, sessions").apply {
            setText(query)
            setSelection(length())
            doAfterTextChanged {
                scroll.scrollTo(0, 0)
                search(it.toString())
            }
        }, LinearLayout.LayoutParams(-1, -2).apply { setMargins(ui.dp(14), 0, ui.dp(14), 0) })
        root.addView(scroll)
    }
}
