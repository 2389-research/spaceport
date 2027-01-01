// ABOUTME: Holds the phone’s sessions and navigation across activity recreation.
// ABOUTME: Closes the retained controllers only when the phone model is cleared.
package ai.spaceport.mobile

import android.app.Application
import android.net.Network
import androidx.lifecycle.AndroidViewModel
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

/**
 * Tracks the last default network handle across activity recreation so initial
 * registration callbacks on rotation do not mark retained links suspect.
 */
internal class NetworkPathState<T> {
    var last: T? = null
        private set

    fun onAvailable(path: T): Boolean {
        val previous = last
        last = path
        return previous != null && previous != path
    }

    fun onLost(path: T): Boolean = true
}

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
    /** The Briefing visit a person left for its terminal, kept in memory for the return. */
    var briefingReturn: BriefingReturning? = null
    /** Whether the Briefing screen in hand still has its return to apply on its next drawing. */
    var briefingReturnPending = false
    /** Where to put the returning Briefing roster or detail, or null when there is no return to place. */
    var briefingReturnScroll: Int? = null
    /** Screens opened above Home, newest last. */
    val pages = mutableListOf<Page>()
    /** Last default network handle observed, surviving screen rotation. */
    val networkPath = NetworkPathState<Network>()
    val work: ExecutorService = Executors.newSingleThreadExecutor()

    override fun onCleared() {
        sessions.values.forEach { it.close() }
        work.shutdownNow()
    }
}
