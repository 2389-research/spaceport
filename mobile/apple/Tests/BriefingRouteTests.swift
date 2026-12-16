// ABOUTME: Checks the pane a Briefing selection routes to and every answer that refuses the visit.
// ABOUTME: Pins the exact ids, the caller's own return anchor and each stale, ended or ambiguous projection.
import XCTest
@testable import SpaceportMobile

/// The invented session these cases publish, and the roster place its row was
/// chosen at. Every id is synthetic: no host was dialled, no daemon answered and
/// no terminal was read for this file.
private enum Fixture {
    static let host = "[\"fixture-pilot\",\"fixture-host-laptop\",22,\"fixture-session-default\",\"SHA256:fixture-pin-laptop\"]"
    static let otherHost = "[\"fixture-pilot\",\"fixture-host-box\",22,\"fixture-session-default\",\"SHA256:fixture-pin-box\"]"
    static let boot = "fixture-boot-a"
    static let rebooted = "fixture-boot-b"

    static let workspace = MobileWorkspace(id: "fixture-workspace-1", label: "Briefing", status: "blocked")
    static let tab = MobileTab(id: "fixture-tab-1", workspaceId: "fixture-workspace-1",
                               label: "Roster", status: "working")
    static let splitTab = MobileTab(id: "fixture-tab-2", workspaceId: "fixture-workspace-1",
                                    label: "Split", status: "working")
    static let pane = MobilePane(stateChangeSeq: 9, agentName: "Pi", id: "fixture-pane-1",
                                 tabId: "fixture-tab-1", label: "Fix the parser", status: "blocked")
    static let otherPane = MobilePane(stateChangeSeq: 4, agentName: "Codex", id: "fixture-pane-2",
                                      tabId: "fixture-tab-1", label: "Read the log", status: "working")
}

/// Where the person was in the roster, as the caller describes it. The route
/// carries this value unchanged, so a test can tell a copied anchor from an
/// invented one.
private struct FixtureAnchor: Equatable {
    let row: Int
    let query: String
}

final class BriefingRouteTests: XCTestCase {
    /// The generation of the connection whose projection is under test.
    private let generation = UUID()

    /// One published reading of the invented session.
    private func observation(host: String = Fixture.host, boot: String = Fixture.boot,
                             pane: String = Fixture.pane.id, status: String = "blocked",
                             reading: MobileReading = .reported) -> MobileAgentObservation {
        MobileAgentObservation(host: host, bootId: boot, paneId: pane, stateChangeSeq: 9,
                               revision: 7, status: status, reading: reading,
                               coverage: MobileCoverage.none,
                               observedAtMs: 1_766_016_000_000, lastSeenMs: 1_766_016_000_000)
    }

    /// One projection publishing these listings and placement.
    private func projection(boot: String = Fixture.boot, disconnected: Bool = false,
                            focusedPane: String? = nil,
                            workspaces: [MobileWorkspace] = [Fixture.workspace],
                            tabs: [MobileTab] = [Fixture.tab],
                            panes: [MobilePane] = [Fixture.pane, Fixture.otherPane],
                            observations: [MobileAgentObservation]) -> MobileView {
        MobileView(version: 8, bootId: boot, workspaces: workspaces, tabs: tabs, panes: panes,
                   paneMap: nil, focusedWorkspace: nil, focusedTab: nil, focusedPane: focusedPane,
                   terminal: nil, inputTarget: nil, error: nil, disconnected: disconnected,
                   hostChallenge: nil, goToPending: false, goToArrival: nil,
                   rosterObservedAtMs: 1_766_016_000_000, observations: observations)
    }

    /// The choice a person makes by tapping the one row a projection lists.
    private func selected(in view: MobileView) throws -> BriefingRosterSelection {
        let reading = try XCTUnwrap(view.observations.first)
        let key = try XCTUnwrap(BriefingRosterKey(reading))
        return try XCTUnwrap(BriefingRosterSelection(selecting: key, in: view, generation: generation))
    }

    private func readyRoute(_ outcome: BriefingRouteOutcome<FixtureAnchor>) -> BriefingRoute<FixtureAnchor>? {
        guard case .ready(let route) = outcome else { return nil }
        return route
    }

    private func refusedReason(_ outcome: BriefingRouteOutcome<FixtureAnchor>) -> BriefingRouteRefusal? {
        guard case .refused(let reason) = outcome else { return nil }
        return reason
    }

    private func outcome(selecting selection: BriefingRosterSelection, in view: MobileView,
                         generation: UUID? = nil,
                         anchor: FixtureAnchor = FixtureAnchor(row: 1, query: "")) -> BriefingRouteOutcome<FixtureAnchor> {
        BriefingRouteOutcome(selecting: selection, in: view, generation: generation ?? self.generation,
                             anchor: anchor)
    }

    func testASelectedRowRoutesToTheExactPaneAndReturnsToTheSameSelection() throws {
        let view = projection(focusedPane: Fixture.otherPane.id, observations: [observation()])
        let selection = try selected(in: view)
        let anchor = FixtureAnchor(row: 3, query: "parser")
        let route = try XCTUnwrap(readyRoute(outcome(selecting: selection, in: view, anchor: anchor)))
        // The destination is the projection's own three ids, not a label, a
        // title or a status.
        XCTAssertEqual(route.pane, GoToPane(workspace: Fixture.workspace, tab: Fixture.tab,
                                            pane: Fixture.pane))
        XCTAssertEqual(route.pane.id, Fixture.pane.id)
        XCTAssertEqual(route.pane.tab.id, Fixture.tab.id)
        XCTAssertEqual(route.pane.workspace.id, Fixture.workspace.id)
        XCTAssertEqual(route.bootId, Fixture.boot)
        XCTAssertEqual(route.selection, selection)
        XCTAssertEqual(route.anchor, anchor)
        // The view's focus and its displayed terminal name nothing here: another
        // pane is focused and no input is offered, and the route still names the
        // pane the row was chosen for.
        XCTAssertEqual(view.focusedPane, Fixture.otherPane.id)
        XCTAssertNil(view.inputTarget)
        // Returning restores the same selection, the same pane and the caller's
        // own anchor.
        let returned = try XCTUnwrap(readyRoute(route.returning(in: view, generation: generation)))
        XCTAssertEqual(returned.selection, selection)
        XCTAssertEqual(returned.pane, route.pane)
        XCTAssertEqual(returned.anchor, anchor)
    }

    func testADisplayNameAndTitleNameNothingInTheRoute() throws {
        // A title, an agent name and a label are text the daemon also reports,
        // and the route is the ids the snapshot listed under them: clearing the
        // name and renaming the label leaves the destination unchanged.
        var renamed = Fixture.pane
        renamed.agentName = nil
        renamed.label = "A label the person renamed"
        renamed.terminalTitle = "a title the daemon also reports"
        let view = projection(panes: [renamed], observations: [observation()])
        let selection = try selected(in: view)
        let route = try XCTUnwrap(readyRoute(outcome(selecting: selection, in: view)))
        XCTAssertEqual(route.pane.pane, renamed)
        XCTAssertEqual(route.pane.id, Fixture.pane.id)
        XCTAssertEqual(route.pane.tab.id, Fixture.tab.id)
        XCTAssertNil(route.pane.pane.agentName)
    }

    func testARouteFollowsAStatusChangeAndTheAnchorIsNotDerivedFromIt() throws {
        let blocked = projection(observations: [observation(status: "blocked")])
        let selection = try selected(in: blocked)
        let chosen = try XCTUnwrap(readyRoute(outcome(selecting: selection, in: blocked,
                                                      anchor: FixtureAnchor(row: 1, query: ""))))
        // A status change is a new reading of the same place, so the same
        // destination comes back.
        let working = projection(observations: [observation(status: "working")])
        let afterChange = try XCTUnwrap(readyRoute(chosen.returning(in: working, generation: generation)))
        XCTAssertEqual(afterChange.pane, chosen.pane)
        XCTAssertEqual(afterChange.anchor, chosen.anchor)
        // Two roster positions choose two anchors for one place, and each comes
        // back with its own.
        let elsewhere = FixtureAnchor(row: 9, query: "log")
        let second = try XCTUnwrap(readyRoute(outcome(selecting: selection, in: blocked,
                                                      anchor: elsewhere)))
        XCTAssertEqual(second.pane, chosen.pane)
        XCTAssertNotEqual(second.anchor, chosen.anchor)
        XCTAssertEqual(readyRoute(second.returning(in: blocked, generation: generation))?.anchor,
                       elsewhere)
    }

    func testAProjectionFromAnotherConnectionGenerationIsRefused() throws {
        let view = projection(observations: [observation()])
        let selection = try selected(in: view)
        // The place is listed again, but not by the connection the choice was
        // made in.
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: view, generation: UUID())),
                       .otherGeneration)
        let route = try XCTUnwrap(readyRoute(outcome(selecting: selection, in: view)))
        XCTAssertEqual(refusedReason(route.returning(in: view, generation: UUID())),
                       .otherGeneration)
    }

    func testAProjectionThatReadAnotherConnectionIsRefused() throws {
        let laptop = projection(observations: [observation()])
        let selection = try selected(in: laptop)
        // Another saved connection lists the same pane id in the same boot.
        let box = projection(observations: [observation(host: Fixture.otherHost)])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: box)), .otherHost)
        // A projection that names two connections answers for neither.
        let mixed = projection(observations: [observation(),
                                              observation(host: Fixture.otherHost,
                                                          pane: Fixture.otherPane.id)])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: mixed)), .otherHost)
    }

    func testAProjectionFromAnotherBootIsRefused() throws {
        let view = projection(observations: [observation()])
        let selection = try selected(in: view)
        // A restarted daemon lists the same pane id in a new boot, which is
        // another session.
        let rebooted = projection(boot: Fixture.rebooted,
                                  observations: [observation(boot: Fixture.rebooted)])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: rebooted)), .otherBoot)
        let route = try XCTUnwrap(readyRoute(outcome(selecting: selection, in: view)))
        XCTAssertEqual(refusedReason(route.returning(in: rebooted, generation: generation)),
                       .otherBoot)
    }

    func testAnEndedConnectionRefusesItsLastReport() throws {
        let view = projection(observations: [observation()])
        let selection = try selected(in: view)
        var challenged = view
        challenged.hostChallenge = HostChallenge(fingerprint: "fixture", changed: true)
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: challenged)), .offline)
        var unread = view
        unread.rosterObservedAtMs = nil
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: unread)), .noReading)
        let ended = projection(disconnected: true, observations: [observation()])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: ended)), .offline)
        // A reading that says the connection had ended is refused even when the
        // projection has not marked itself disconnected.
        let retained = projection(observations: [observation(reading: .offline)])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: retained)), .offline)
        let route = try XCTUnwrap(readyRoute(outcome(selecting: selection, in: view)))
        XCTAssertEqual(refusedReason(route.returning(in: ended, generation: generation)), .offline)
    }

    func testAPlaceTheProjectionNoLongerListsIsRefused() throws {
        let view = projection(observations: [observation()])
        let selection = try selected(in: view)
        // The roster moved on to another session.
        let movedOn = projection(observations: [observation(pane: Fixture.otherPane.id)])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: movedOn)), .noReading)
        // And then it published nothing at all.
        let unread = projection(observations: [])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: unread)), .noReading)
        let route = try XCTUnwrap(readyRoute(outcome(selecting: selection, in: view)))
        XCTAssertEqual(refusedReason(route.returning(in: unread, generation: generation)),
                       .noReading)
    }

    func testAPlaceTheProjectionListsTwiceIsRefused() throws {
        let listedOnce = projection(observations: [observation()])
        let selection = try selected(in: listedOnce)
        // No rule prefers the first listing, the later status or the higher
        // revision.
        let listedTwice = projection(observations: [observation(status: "idle"),
                                                    observation(status: "blocked")])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: listedTwice)), .duplicate)
        let route = try XCTUnwrap(readyRoute(outcome(selecting: selection, in: listedOnce)))
        XCTAssertEqual(refusedReason(route.returning(in: listedTwice, generation: generation)),
                       .duplicate)
    }

    func testAPaneTheProjectionListsTwiceIsRefused() throws {
        let view = projection(observations: [observation()])
        let selection = try selected(in: view)
        // The daemon listed one pane id in two tabs, so no single pane owns the
        // route.
        let copy = MobilePane(stateChangeSeq: 9, agentName: "Pi", id: Fixture.pane.id,
                              tabId: Fixture.splitTab.id, label: "Fix the parser", status: "blocked")
        let doubled = projection(tabs: [Fixture.tab, Fixture.splitTab],
                                 panes: [Fixture.pane, copy], observations: [observation()])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: doubled)), .duplicate)
    }

    func testAPaneTheProjectionDoesNotPlaceIsRefused() throws {
        let view = projection(observations: [observation()])
        let selection = try selected(in: view)
        // The listed pane is gone from the projection's panes.
        let withoutPane = projection(panes: [Fixture.otherPane], observations: [observation()])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: withoutPane)),
                       .unplacedPane)
        // Its tab is gone.
        let withoutTab = projection(tabs: [], observations: [observation()])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: withoutTab)),
                       .unplacedPane)
        // Its tab's workspace is gone.
        let withoutWorkspace = projection(workspaces: [], observations: [observation()])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: withoutWorkspace)),
                       .unplacedPane)
        // Two tabs of one id place the pane nowhere.
        let doubledTab = projection(tabs: [Fixture.tab, Fixture.tab], observations: [observation()])
        XCTAssertEqual(refusedReason(outcome(selecting: selection, in: doubledTab)),
                       .unplacedPane)
    }
}
