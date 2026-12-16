// ABOUTME: Pins how a selected Briefing row becomes a typed route to one pane of a live projection.
// ABOUTME: Covers the destination, every refusal, the return through a caller-owned anchor and what no text decides.
package ai.spaceport.mobile

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.spaceport_mobile.HostChallenge
import uniffi.spaceport_mobile.MobileAgentObservation
import uniffi.spaceport_mobile.MobileCoverage
import uniffi.spaceport_mobile.MobilePane
import uniffi.spaceport_mobile.MobileReading
import uniffi.spaceport_mobile.MobileTab
import uniffi.spaceport_mobile.MobileView
import uniffi.spaceport_mobile.MobileWorkspace

/** The saved connection as the projection publishes it. Invented, like every value in this file. */
private const val HOST = "fixture-host-1"
private const val OTHER_HOST = "fixture-host-2"
private const val BOOT = "fixture-boot-1"
private const val OTHER_BOOT = "fixture-boot-2"
private const val WORKSPACE = "fixture-workspace-1"
private const val OTHER_WORKSPACE = "fixture-workspace-2"
private const val TAB = "fixture-tab-1"
private const val OTHER_TAB = "fixture-tab-2"
private const val PANE = "fixture-pane-1"
private const val OTHER_PANE = "fixture-pane-2"
private const val OBSERVED = 1_750_000_000_000u
private const val LATER = 1_750_000_060_000u
private const val GENERATION = 3L

/**
 * One reading as the projection publishes it. Every value is invented; nothing here reads a
 * daemon, a terminal, a provider or a saved host.
 */
private fun reading(
    status: String = "working",
    pane: String = PANE,
    seq: ULong = 4u,
    revision: ULong = 9u,
    host: String = HOST,
    boot: String = BOOT,
    reading: MobileReading = MobileReading.REPORTED,
    coverage: MobileCoverage = MobileCoverage.NONE,
    observedAt: ULong = OBSERVED,
    lastSeen: ULong = observedAt,
) = MobileAgentObservation(
    host = host,
    bootId = boot,
    paneId = pane,
    stateChangeSeq = seq,
    revision = revision,
    status = status,
    reading = reading,
    coverage = coverage,
    observedAtMs = observedAt,
    lastSeenMs = lastSeen,
)

/** One pane the projection draws, with its own display text kept separate from its ids. */
private fun pane(
    id: String = PANE,
    tab: String = TAB,
    label: String = "Pane",
    agent: String? = "Claude",
    status: String = "working",
    seq: ULong? = 4u,
    title: String? = null,
) = MobilePane(
    stateChangeSeq = seq,
    agentName = agent,
    id = id,
    tabId = tab,
    label = label,
    status = status,
    idleFirstObservedMs = null,
    idleOnsetObserved = false,
    terminalTitle = title,
    agentIdentity = agent,
)

private fun tab(id: String = TAB, workspace: String = WORKSPACE) =
    MobileTab(id = id, workspaceId = workspace, label = "main", status = "working")

private fun workspace(id: String = WORKSPACE) =
    MobileWorkspace(id = id, label = "Fixture Workspace", status = "working")

/** One projection of [panes] placed in [tabs] and [workspaces], with [observations] to select from. */
private fun view(
    panes: List<MobilePane> = listOf(pane()),
    tabs: List<MobileTab> = listOf(tab()),
    workspaces: List<MobileWorkspace> = listOf(workspace()),
    observations: List<MobileAgentObservation> = listOf(reading()),
    boot: String = BOOT,
    observedAt: ULong? = OBSERVED,
    disconnected: Boolean = false,
    challenged: Boolean = false,
    focusedWorkspace: String? = null,
    focusedTab: String? = null,
    focusedPane: String? = null,
) = MobileView(
    version = 1u,
    bootId = boot,
    workspaces = workspaces,
    tabs = tabs,
    panes = panes,
    paneMap = null,
    focusedWorkspace = focusedWorkspace,
    focusedTab = focusedTab,
    focusedPane = focusedPane,
    terminal = null,
    inputTarget = null,
    error = null,
    disconnected = disconnected,
    hostChallenge = if (challenged) HostChallenge("fixture-fingerprint", true) else null,
    goToPending = false,
    goToArrival = null,
    rosterObservedAtMs = observedAt,
    observations = observations,
)

/** The key [observation] is selected by; a fixture reading always names its session. */
private fun keyOf(observation: MobileAgentObservation): RosterKey =
    requireNotNull(rosterKey(observation)) { "the fixture reading names no session" }

/** The caller's choice of [observation] in [generation]. */
private fun selected(observation: MobileAgentObservation, generation: Long = GENERATION) =
    RosterSelection(keyOf(observation), generation)

private fun refused(reason: BriefingRefusal) = BriefingRoute.Refused(reason)

/** The route of a row the fixture means to be routable. */
private fun ready(route: BriefingRoute): BriefingRoute.Ready =
    requireNotNull(route as? BriefingRoute.Ready) { "the row routed to no pane: $route" }

class BriefingRouteTest {
    @Test fun aRetainedReportCannotRouteEvenWhenTheLinkHasReturned() {
        val retained = view(observations = listOf(reading(reading = MobileReading.OFFLINE)))
        assertEquals(refused(BriefingRefusal.OFFLINE), BriefingRoute.validate(retained, GENERATION, selected(reading())))
    }

    @Test fun duplicateWorkspacesNameNoDestination() {
        val repeated = view(workspaces = listOf(workspace(), workspace()))
        assertEquals(refused(BriefingRefusal.AMBIGUOUS), BriefingRoute.validate(repeated, GENERATION, selected(reading())))
    }

    @Test
    fun aSelectedRowRoutesToTheExactPaneTheProjectionPlaces() {
        val route = ready(BriefingRoute.validate(view(), GENERATION, selected(reading())))
        // The destination is the projection's own three ids and the place it puts them in.
        assertEquals(RosterKey(HOST, BOOT, PANE), route.destination.key)
        assertEquals(PANE, route.destination.pane)
        assertEquals(WORKSPACE, route.destination.workspace)
        assertEquals(TAB, route.destination.tab)
        // The anchor is the caller's own record of the row it chose, so it can come back to that
        // row and no other.
        assertEquals(BriefingAnchor(selected(reading())), route.anchor)
    }

    @Test
    fun aRouteIsNamedByTheIdsTheProjectionPublishedAndNeverByItsText() {
        // Two panes carry the same label, terminal title and agent name. Only the row's key says
        // which one it names, so display text can never decide where a request goes.
        val lookalike = pane(id = OTHER_PANE, tab = OTHER_TAB, label = "Review", agent = "Claude", title = "review.md")
        val chosen = pane(label = "Review", agent = "Claude", title = "review.md")
        val placed =
            view(
                panes = listOf(lookalike, chosen),
                tabs = listOf(tab(), tab(id = OTHER_TAB)),
                observations = listOf(reading(), reading(pane = OTHER_PANE)),
            )
        assertEquals(PANE, ready(BriefingRoute.validate(placed, GENERATION, selected(reading()))).destination.pane)
        assertEquals(
            OTHER_PANE,
            ready(BriefingRoute.validate(placed, GENERATION, selected(reading(pane = OTHER_PANE)))).destination.pane,
        )
        // A session with no name, label or title at all still routes, so none of them is needed.
        val silent = view(panes = listOf(pane(agent = null, label = "", title = null)))
        assertEquals(PANE, ready(BriefingRoute.validate(silent, GENERATION, selected(reading()))).destination.pane)
    }

    @Test
    fun aRouteIgnoresWhichPaneTheDaemonHasFocused() {
        // The person selected another row than the focused pane. The destination is the row's own
        // pane: nothing here reads the daemon's focus or claims any.
        val focusedElsewhere =
            view(
                panes = listOf(pane(), pane(id = OTHER_PANE, tab = OTHER_TAB)),
                tabs = listOf(tab(), tab(id = OTHER_TAB)),
                observations = listOf(reading(), reading(pane = OTHER_PANE)),
                focusedWorkspace = WORKSPACE,
                focusedTab = OTHER_TAB,
                focusedPane = OTHER_PANE,
            )
        assertEquals(
            PANE,
            ready(BriefingRoute.validate(focusedElsewhere, GENERATION, selected(reading()))).destination.pane,
        )
    }

    @Test
    fun aRowFromAnotherConnectionGenerationIsRefused() {
        val choice = selected(reading())
        // The same connection reconnected and published the same place again. The row chosen before
        // it is not vouched for, so no request is aimed at whatever now holds that pane.
        assertEquals(refused(BriefingRefusal.OTHER_GENERATION), BriefingRoute.validate(view(), GENERATION + 1, choice))
        // The same place chosen in the generation now current routes.
        assertEquals(
            PANE,
            ready(BriefingRoute.validate(view(), GENERATION + 1, selected(reading(), GENERATION + 1))).destination.pane,
        )
    }

    @Test
    fun aSessionAPaneOrATabTheProjectionNamesTwiceIsRefused() {
        // A daemon that lists one session twice names neither reading, so no rule here picks one.
        val twiceListed = view(observations = listOf(reading(), reading(status = "blocked", seq = 5u)))
        assertEquals(
            refused(BriefingRefusal.AMBIGUOUS),
            BriefingRoute.validate(twiceListed, GENERATION, selected(reading())),
        )
        // A pane listed twice has no single tab to walk through either.
        val paneTwice = view(
            panes = listOf(pane(), pane(tab = OTHER_TAB)),
            tabs = listOf(tab(), tab(id = OTHER_TAB)),
        )
        assertEquals(refused(BriefingRefusal.AMBIGUOUS), BriefingRoute.validate(paneTwice, GENERATION, selected(reading())))
        // One tab listed twice names no single workspace to reach it from.
        val tabTwice = view(
            tabs = listOf(tab(), tab(workspace = OTHER_WORKSPACE)),
            workspaces = listOf(workspace(), workspace(id = OTHER_WORKSPACE)),
        )
        assertEquals(refused(BriefingRefusal.AMBIGUOUS), BriefingRoute.validate(tabTwice, GENERATION, selected(reading())))
    }

    @Test
    fun aRowFromAnotherDaemonBootIsRefused() {
        // Herdr restarted and reused the pane id, and this projection reports the boot it runs now.
        // The row names the boot it was chosen in, so the reused id is not the session it names.
        val restarted = view(boot = OTHER_BOOT, observations = listOf(reading(boot = OTHER_BOOT)))
        assertEquals(refused(BriefingRefusal.OTHER_BOOT), BriefingRoute.validate(restarted, GENERATION, selected(reading())))
        // The same place chosen in the boot now reported routes.
        assertEquals(
            PANE,
            ready(BriefingRoute.validate(restarted, GENERATION, selected(reading(boot = OTHER_BOOT)))).destination.pane,
        )
    }

    @Test
    fun aRowTheProjectionDoesNotNameIsRefused() {
        // The pane the reading names is no longer in the place it named.
        val moved = view(panes = listOf(pane(id = OTHER_PANE)))
        assertEquals(refused(BriefingRefusal.ABSENT), BriefingRoute.validate(moved, GENERATION, selected(reading())))
        // The pane id is still listed, but this projection published no reading of it, so it names
        // no session there.
        val unnamed = view(observations = listOf(reading(pane = OTHER_PANE)))
        assertEquals(refused(BriefingRefusal.ABSENT), BriefingRoute.validate(unnamed, GENERATION, selected(reading())))
        // A projection that has published no reading names no connection, boot or pane at all.
        val unread = view(observedAt = null, observations = emptyList())
        assertEquals(refused(BriefingRefusal.ABSENT), BriefingRoute.validate(unread, GENERATION, selected(reading())))
    }

    @Test
    fun aPaneTheProjectionDoesNotPlaceIsRefused() {
        // The pane's own tab is not listed, so no walk can focus the pane through it.
        assertEquals(refused(BriefingRefusal.UNPLACED), BriefingRoute.validate(view(tabs = emptyList()), GENERATION, selected(reading())))
        assertEquals(
            refused(BriefingRefusal.UNPLACED),
            BriefingRoute.validate(view(tabs = listOf(tab(id = OTHER_TAB))), GENERATION, selected(reading())),
        )
        // The tab is listed in a workspace this projection does not list.
        assertEquals(
            refused(BriefingRefusal.UNPLACED),
            BriefingRoute.validate(view(workspaces = listOf(workspace(id = OTHER_WORKSPACE))), GENERATION, selected(reading())),
        )
    }

    @Test
    fun aRetainedOrChallengedProjectionRefusesEveryRow() {
        // The connection ended. Every row is the last report retained, and the projection still
        // lists the place, so the refusal is the ended connection and not a missing pane.
        val retained = view(disconnected = true, observations = listOf(reading(reading = MobileReading.OFFLINE)))
        assertEquals(refused(BriefingRefusal.OFFLINE), BriefingRoute.validate(retained, GENERATION, selected(reading())))
        // A projection whose host key was challenged is no more usable than an ended one.
        assertEquals(refused(BriefingRefusal.OFFLINE), BriefingRoute.validate(view(challenged = true), GENERATION, selected(reading())))
    }

    @Test
    fun aRowFromAnotherSavedConnectionIsRefused() {
        // The live projection was read from another saved connection. It lists the row's pane id,
        // and the row still names no session of it.
        val elsewhere = view(observations = listOf(reading(host = OTHER_HOST)))
        assertEquals(
            refused(BriefingRefusal.OTHER_CONNECTION),
            BriefingRoute.validate(elsewhere, GENERATION, selected(reading())),
        )
        // Readings of two connections name no single one, so neither row routes through them.
        val joined = view(observations = listOf(reading(), reading(host = OTHER_HOST, pane = OTHER_PANE)))
        assertEquals(refused(BriefingRefusal.OTHER_CONNECTION), BriefingRoute.validate(joined, GENERATION, selected(reading())))
        // A projection that published no reading is missing the session rather than foreign:
        // nothing it publishes says which connection it was read from.
        assertEquals(
            refused(BriefingRefusal.ABSENT),
            BriefingRoute.validate(view(observations = emptyList()), GENERATION, selected(reading())),
        )
    }

    @Test
    fun theAnchorReturnsTheSameRowToARefreshedRoster() {
        val anchor = ready(BriefingRoute.validate(view(), GENERATION, selected(reading()))).anchor
        // The same connection reports the row again, with another status, another revision and a
        // later time. The anchor names the same session, so the row it left is the row marked.
        val later = reading(status = "blocked", seq = 9u, revision = 12u, observedAt = LATER, lastSeen = LATER)
        val refreshed = view(observations = listOf(later))
        val back = ready(anchor.restore(refreshed, GENERATION))
        assertEquals(anchor.selection, back.anchor.selection)
        assertEquals(PANE, back.destination.pane)
        val roster = BriefingRoster.prepare(refreshed, GENERATION, back.anchor.selection, LATER.toLong())
        val chosen = (roster as BriefingList.Read).rows.single { row -> row.chosen }
        assertEquals(anchor.selection.key, chosen.key)
        assertEquals("blocked", chosen.status)
        assertEquals(BriefingAge.Elapsed(0), chosen.age)
    }

    @Test
    fun aReturnedAnchorRefusesWhatItCannotRouteAgain() {
        val anchor = ready(BriefingRoute.validate(view(), GENERATION, selected(reading()))).anchor
        // The connection reconnected before the return, so the anchored pane id names no session
        // the caller can vouch for.
        assertEquals(refused(BriefingRefusal.OTHER_GENERATION), anchor.restore(view(), GENERATION + 1))
        // The session is gone from the place it was, so no replacement is selected in its place.
        assertEquals(refused(BriefingRefusal.ABSENT), anchor.restore(view(panes = listOf(pane(id = OTHER_PANE))), GENERATION))
        // The projection now names the session twice, so which row it is cannot be answered.
        assertEquals(
            refused(BriefingRefusal.AMBIGUOUS),
            anchor.restore(view(observations = listOf(reading(), reading(status = "blocked"))), GENERATION),
        )
        // The connection ended while the person was away.
        assertEquals(refused(BriefingRefusal.OFFLINE), anchor.restore(view(disconnected = true), GENERATION))
        // Herdr restarted and reused the pane id while the person was away.
        assertEquals(
            refused(BriefingRefusal.OTHER_BOOT),
            anchor.restore(view(boot = OTHER_BOOT, observations = listOf(reading(boot = OTHER_BOOT))), GENERATION),
        )
    }

    @Test
    fun neitherARouteNorAnAnchorPrintsWhatItNames() {
        val route = ready(BriefingRoute.validate(view(), GENERATION, selected(reading())))
        val texts = listOf(route.destination.toString(), route.anchor.toString(), route.toString())
        for (text in texts) {
            for (part in listOf(HOST, OTHER_HOST, BOOT, OTHER_BOOT, WORKSPACE, OTHER_WORKSPACE, TAB, OTHER_TAB, PANE, OTHER_PANE)) {
                assertTrue("$part in $text", part !in text)
            }
        }
        // A refusal states its reason and no id either.
        val refusal = BriefingRoute.validate(view(disconnected = true), GENERATION, selected(reading()))
        for (part in listOf(HOST, BOOT, WORKSPACE, TAB, PANE)) {
            assertTrue("$part in $refusal", part !in refusal.toString())
        }
    }
}
