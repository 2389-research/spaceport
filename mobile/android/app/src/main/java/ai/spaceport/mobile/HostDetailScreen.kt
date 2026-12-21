// ABOUTME: Shows one SSH account's address, trusted host key, phone key and saved Herdr sessions.
// ABOUTME: Confirms before a host key, removal, rename or edit ends unsent drafts; Herdr keeps running.
package ai.spaceport.mobile

import android.app.Activity
import android.app.AlertDialog
import android.graphics.Typeface
import android.text.InputType
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView

internal class HostDetailScreen(
    private val activity: Activity,
    private val ui: PhoneUi,
    private val pages: Pages,
    private val group: HostGroup,
    private val draftLoss: DraftLossAsk,
) {
    private val first = group.first

    fun build(body: LinearLayout) {
        ui.heading(body, "Connection")
        detail(body, "Host", first.hostname)
        detail(body, "Account", first.username)
        detail(body, "Port", first.port.toString())
        ui.row(body, "Edit host", "Address, port, account and name", action = ::edit)
        val enrolled = pages.hosts.enrolled(first)
        ui.row(body, if (enrolled) "Phone key verified" else "Install phone key",
            if (enrolled) "Signs in without a password" else "Use the SSH password once",
            action = { pages.go(Page.InstallKey(group.account)) })

        ui.heading(body, "Trusted host key")
        val pin = pages.hosts.pin(first)
        if (pin == null) {
            body.addView(ui.text("No trusted key saved", 16, ui.muted).apply { setPadding(ui.dp(3), 0, 0, 0) })
        } else {
            body.addView(ui.text(pin, 13, ui.ink).apply {
                typeface = Typeface.MONOSPACE
                setTextIsSelectable(true)
                setPadding(ui.dp(3), 0, ui.dp(3), ui.dp(4))
            })
            body.addView(ui.text("Verified on this phone. This key applies to every account on this host and port.",
                13, ui.muted).apply { setPadding(ui.dp(3), 0, ui.dp(3), 0) })
            body.addView(ui.button("Forget host key…") { forget(pin) })
        }

        ui.heading(body, "Tags")
        val tags = pages.hosts.tags(group.account)
        ui.row(body, "Edit tags", tags.joinToString(", "), action = {
            val input = EditText(activity).apply { setSingleLine(); setText(tags.joinToString(", ")) }
            AlertDialog.Builder(activity).setTitle("Host tags")
                .setMessage("Enter up to eight tags, separated by commas.").setView(input)
                .setNegativeButton("Cancel", null).setPositiveButton("Save") { _, _ ->
                    pages.hosts.tag(group.account, input.text.toString())
                    pages.redraw()
                }.show()
        })

        ui.heading(body, "Herdr sessions")
        for (session in group.sessions) {
            ui.row(body, session.session, "Hold to rename or remove", action = { pages.open(session) }, held = { manage(session) })
        }
        body.addView(ui.button("Add session") { ui.askSessionName("Add session", "") { name -> save(emptyList(), first.copy(session = name)) } })
        body.addView(ui.button("Remove host…") { removeHost() })
    }

    fun title() = pages.hostName(group)

    private fun detail(body: LinearLayout, label: String, value: String) {
        val line = ui.line().apply { minimumHeight = ui.dp(40) }
        line.addView(ui.text(label, 16, ui.muted), LinearLayout.LayoutParams(0, -2, 1f))
        line.addView(ui.text(value, 16).apply { setTextIsSelectable(true) })
        body.addView(line)
    }

    /**
     * Removes every saved session of this host, asking once when that ends unsent drafts.
     *
     * One question names the whole batch and every draft it would discard, because the sessions
     * leave together or not at all. Nothing is written while the question waits for an answer, and a
     * declined or stale answer leaves the saved sessions, the host's name and every draft as they are.
     * A batch with no unsent draft keeps the removal dialog this screen has always shown.
     */
    private fun removeHost() {
        val done = {
            pages.hosts.replace(group.sessions, emptyList())
            pages.hosts.rename(group.account, "")
            pages.forget(group.sessions)
            pages.back()
        }
        if (draftLoss.showRemoveHost(activity, ui, group, done)) return
        confirm("Remove ${title()} from this phone?",
            "This removes its saved sessions from this phone. Herdr keeps running on the host.", "Remove host") {
            if (!draftLoss.showRemoveHost(activity, ui, group, done)) done()
        }
    }

    private fun manage(session: HostProfile) {
        AlertDialog.Builder(activity).setTitle(session.session)
            .setItems(arrayOf("Rename", "Remove")) { _, i ->
                if (i == 0) ui.askSessionName("Rename session", session.session) { name -> save(listOf(session), session.copy(session = name)) }
                else remove(session)
            }
            .show()
    }

    /** Removes one saved session, asking first when that ends a retained session with a draft. */
    private fun remove(session: HostProfile) {
        val done = {
            pages.hosts.replace(listOf(session), emptyList())
            pages.forget(listOf(session))
            if (group.sessions.size == 1) pages.back() else pages.redraw()
        }
        if (draftLoss.showRemove(activity, session, done)) return
        confirm("Remove ${session.session} from this phone?", "Its Herdr session keeps running on the host.", "Remove") {
            if (session !in pages.hosts.profiles()) pages.toast(DraftLossQuestion.REMOVE_REFUSED)
            else if (!draftLoss.showRemove(activity, session, done)) done()
        }
    }

    /**
     * Saves [new] in place of [old], asking first when that rename discards an unsent draft.
     *
     * A rename replaces one saved session, so [old] holds that session or is empty when a session
     * is being added. Nothing is written while the question waits for an answer, and a declined or
     * stale answer leaves the saved sessions as they are.
     */
    private fun save(old: List<HostProfile>, new: HostProfile) {
        val older = old.singleOrNull()
        if (older != null && draftLoss.showRename(activity, older, new) { commit(old, new) }) return
        commit(old, new)
    }

    private fun commit(old: List<HostProfile>, new: HostProfile) {
        if (pages.addSession(old, new)) pages.redraw()
    }

    /**
     * Saves the edited address, port, account and name, asking first when the edit discards drafts.
     *
     * An edit writes every session of the account under the new destination and forgets the older
     * profiles, so the batch leaves together or not at all: one question names every draft it would
     * discard. Nothing is written while the question waits for an answer, and a declined or stale
     * answer leaves the saved sessions, their tags, the host's name and every draft as they are. An
     * edit that changes no address, port or account forgets nothing and only saves the name.
     */
    private fun edit() {
        val form = ui.column().apply { setPadding(ui.dp(20), 0, ui.dp(20), 0) }
        fun field(hint: String, value: String, type: Int = InputType.TYPE_CLASS_TEXT) = EditText(activity).apply {
            this.hint = hint
            inputType = type
            isSingleLine = true
            setText(value)
            form.addView(ui.text(hint, 13, ui.muted))
            form.addView(this)
        }
        val name = field("Name (optional)", pages.hosts.name(group.account).orEmpty())
        val host = field("Hostname", first.hostname)
        val user = field("SSH username", first.username)
        val port = field("SSH port", first.port.toString(), InputType.TYPE_CLASS_NUMBER)
        val dialog = AlertDialog.Builder(activity).setTitle("Edit host")
            .setView(ScrollView(activity).apply { addView(form) })
            .setNegativeButton("Cancel", null).setPositiveButton("Save", null).create()
        dialog.show()
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener {
            val moved = group.movedTo(host.text.toString().trim().removeSurrounding("[", "]"),
                port.text.toString().toIntOrNull() ?: 0, user.text.toString().trim())
            moved.firstNotNullOfOrNull { it.validationError() }?.let { return@setOnClickListener pages.toast(it) }
            val account = moved.first().account
            // Moving onto another saved host's account would silently merge both groups and relabel it.
            if (account != group.account && pages.hosts.profiles().any { it.account == account })
                return@setOnClickListener pages.toast("Another saved host already uses ${moved.first().destination}")
            // A new destination replaces every saved session of the account and ends its drafts; a
            // name-only save keeps them, so only a replacing edit can need an answer.
            val replaces = moved != group.sessions
            val write = {
                if (replaces) {
                    val tags = pages.hosts.tags(group.account)
                    pages.hosts.replace(group.sessions, moved)
                    if (account != group.account) pages.hosts.tag(account, tags.joinToString(","))
                    pages.forget(group.sessions)
                }
                if (account != group.account) pages.hosts.rename(group.account, "")
                pages.hosts.rename(account, name.text.toString())
                dialog.dismiss()
                if (account == group.account) pages.redraw()
                else {
                    pages.back()
                    pages.go(Page.HostDetail(account))
                }
            }
            if (replaces && draftLoss.showEditHost(activity, ui, group, moved, write)) {
                return@setOnClickListener
            }
            write()
        }
    }

    /**
     * Forgets the trusted key for this host's endpoint, asking first when that ends sibling drafts.
     *
     * A trusted key covers every account on the host and port, so forgetting it closes every retained
     * session that trusted it, sibling accounts' sessions included, and each close discards the only
     * copy of its draft. One question therefore names that whole batch and every draft it would
     * discard; nothing is cleared while the question waits, and a pin saved for another key since, a
     * changed batch or an edited draft refuses the answer and leaves the key, the saved sessions and
     * every draft as they are. A batch with no unsent draft keeps the confirmation this screen has
     * always shown.
     */
    private fun forget(pin: String) {
        val done = {
            if (pages.hosts.forgetPin(first, pin)) pages.closeEndpoint(first.endpoint)
            else pages.toast("The saved host key changed. Review it again.")
            pages.redraw()
        }
        val batch = {
            pages.endpointSessions(first.endpoint)
        }
        if (draftLoss.showForgetKey(activity, ui, first, pin, batch, done)) return
        confirm("Forget the trusted key for ${first.endpoint}?", "This clears cached agents and marks for this host. Verify its key again before connecting.",
            "Forget host key") {
            if (!draftLoss.showForgetKey(activity, ui, first, pin, batch, done)) done()
        }
    }

    private fun confirm(title: String, message: String, action: String, done: () -> Unit) {
        AlertDialog.Builder(activity).setTitle(title).setMessage(message)
            .setNegativeButton("Cancel", null).setPositiveButton(action) { _, _ -> done() }.show()
    }
}
