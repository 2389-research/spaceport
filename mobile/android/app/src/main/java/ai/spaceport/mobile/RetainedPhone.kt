// ABOUTME: Holds the phone’s sessions and navigation across activity recreation.
// ABOUTME: Closes the retained controllers only when the phone model is cleared.
package ai.spaceport.mobile

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

internal class RetainedPhone(app: Application) : AndroidViewModel(app) {
    val hosts = HostStore(app)
    val catalog = AgentCatalog(app)
    val sessions = linkedMapOf<HostProfile, SessionController>()
    val previews = mutableMapOf<HostProfile, PanePreviews>()
    var homeQuery = ""
    var selected: HostProfile? = null
    var pending: AgentRow? = null
    var routed = false
    var revision: ULong? = null
    var pickingFileFor: Pair<SessionDraft, uniffi.spaceport_mobile.InputTarget>? = null
    var toWorkspaces = false
    var nextWaiting = false
    var parkedShortcutHost: HostProfile? = null
    var routeError: String? = null
    /** The open Briefing roster visit, or null while none is showing. */
    var briefing: BriefingRosterScreen? = null
    /** Screens opened above Home, newest last. */
    val pages = mutableListOf<Page>()
    val work: ExecutorService = Executors.newSingleThreadExecutor()

    override fun onCleared() {
        sessions.values.forEach { it.close() }
        work.shutdownNow()
    }
}
