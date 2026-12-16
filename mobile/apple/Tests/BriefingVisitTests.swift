// ABOUTME: Checks the row a Briefing visit records, what it may read and what its Terminal may open.
// ABOUTME: Pins the exact place and generation of a tap, the refusals that keep the visit as it was, and the return anchor.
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
    static let pane = MobilePane(stateChangeSeq: 9, agentName: "Pi", id: "fixture-pane-1",
                                 tabId: "fixture-tab-1", label: "Fix the parser", status: "blocked")
    static let otherPane = MobilePane(stateChangeSeq: 4, agentName: "Codex", id: "fixture-pane-2",
                                      tabId: "fixture-tab-1", label: "Read the log", status: "working")
    static let observedAt: UInt64 = 1_766_016_000_000
}

/// Where the person was in the roster, as the caller describes it. The visit
/// carries this value unchanged, so a test can tell a kept anchor from an
/// invented one.
private struct FixtureAnchor: Equatable {
    let row: Int
    let query: String
}

final class BriefingVisitTests: XCTestCase {
    /// The generation of the connection whose projection is under test.
    private let generation = UUID()

    /// The clock these cases ask the detail about, ninety seconds after the
    /// readings they publish.
    private var now: UInt64 { Fixture.observedAt + 90_000 }

    /// One published reading of the invented session.
    private func observation(host: String = Fixture.host, boot: String = Fixture.boot,
                             pane: String = Fixture.pane.id, status: String = "blocked",
                             reading: MobileReading = .reported,
                             lastSeen: UInt64 = Fixture.observedAt) -> MobileAgentObservation {
        MobileAgentObservation(host: host, bootId: boot, paneId: pane, stateChangeSeq: 9,
                               revision: 7, status: status, reading: reading,
                               coverage: MobileCoverage.none,
                               observedAtMs: Fixture.observedAt, lastSeenMs: lastSeen)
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
                   rosterObservedAtMs: Fixture.observedAt, observations: observations)
    }

    /// The key one published reading names.
    private func rosterKey(of observation: MobileAgentObservation) throws -> BriefingRosterKey {
        try XCTUnwrap(BriefingRosterKey(observation))
    }

    /// The visit one tap on `key` leaves, chosen at `anchor` while reading the
    /// connection in hand.
    private func tapped(_ key: BriefingRosterKey, in view: MobileView,
                        at anchor: FixtureAnchor = FixtureAnchor(row: 1, query: ""),
                        generation: UUID? = nil) throws -> BriefingVisit<FixtureAnchor> {
        var visit = BriefingVisit<FixtureAnchor>()
        XCTAssertEqual(visit.choose(key, in: view, generation: generation ?? self.generation,
                                    drawnIn: generation ?? self.generation, from: anchor)?.key, key)
        return visit
    }

    private func readyRoute(_ outcome: BriefingRouteOutcome<FixtureAnchor>?)
        -> BriefingRoute<FixtureAnchor>? {
        guard let outcome, case .ready(let route) = outcome else { return nil }
        return route
    }

    private func refusedReason(_ outcome: BriefingRouteOutcome<FixtureAnchor>?)
        -> BriefingRouteRefusal? {
        guard let outcome, case .refused(let reason) = outcome else { return nil }
        return reason
    }

    func testATapRecordsTheExactPlaceItsGenerationAndTheCallersAnchor() throws {
        let view = projection(focusedPane: Fixture.otherPane.id, observations: [observation()])
        let key = try rosterKey(of: observation())
        let anchor = FixtureAnchor(row: 3, query: "parser")
        var visit = BriefingVisit<FixtureAnchor>()
        let recorded = try XCTUnwrap(visit.choose(key, in: view, generation: generation,
                                                  drawnIn: generation, from: anchor))
        // The place is the projection's own key, and the connection it was
        // chosen in is the one the roster was read in.
        XCTAssertEqual(recorded.key, key)
        XCTAssertTrue(recorded.isIn(generation: generation))
        XCTAssertFalse(recorded.isIn(generation: UUID()))
        XCTAssertEqual(visit.chosen?.selection, recorded)
        XCTAssertEqual(visit.chosen?.anchor, anchor)
        // The route is the projection's own three ids, not a label, a title or a
        // status, and it is the same whether the view focuses this pane or not.
        let route = try XCTUnwrap(readyRoute(visit.route(in: view, generation: generation)))
        XCTAssertEqual(route.pane, GoToPane(workspace: Fixture.workspace, tab: Fixture.tab,
                                            pane: Fixture.pane))
        XCTAssertEqual(route.bootId, Fixture.boot)
        XCTAssertEqual(route.anchor, anchor)
        // A ready route is not input authorization: the view offers no input
        // target and another pane is focused, and this type asks for neither.
        XCTAssertNil(view.inputTarget)
        XCTAssertEqual(view.focusedPane, Fixture.otherPane.id)
        XCTAssertFalse(view.goToPending)
    }

    func testATapForAPlaceTheProjectionListsTwiceKeepsTheVisitAsItWas() throws {
        let listedOnce = projection(observations: [observation()])
        let key = try rosterKey(of: observation())
        let anchor = FixtureAnchor(row: 2, query: "parser")
        var visit = try tapped(key, in: listedOnce, at: anchor)
        // No rule prefers the first listing, the later status or the higher
        // revision, so the tap is refused and the earlier choice stands.
        let listedTwice = projection(observations: [observation(status: "idle"),
                                                    observation(status: "blocked")])
        XCTAssertNil(visit.choose(key, in: listedTwice, generation: generation, drawnIn: generation,
                                  from: FixtureAnchor(row: 9, query: "log")))
        XCTAssertEqual(visit.chosen?.anchor, anchor)
        XCTAssertEqual(refusedReason(visit.route(in: listedTwice, generation: generation)),
                       .duplicate)
        XCTAssertNil(visit.detail(in: listedTwice, generation: generation, at: now))
    }

    func testATapForAPlaceTheProjectionNoLongerListsKeepsTheVisitAsItWas() throws {
        let key = try rosterKey(of: observation())
        let movedOn = projection(observations: [observation(pane: Fixture.otherPane.id)])
        var visit = BriefingVisit<FixtureAnchor>()
        XCTAssertNil(visit.choose(key, in: movedOn, generation: generation, drawnIn: generation,
                                  from: FixtureAnchor(row: 1, query: "")))
        XCTAssertNil(visit.chosen)
        XCTAssertNil(visit.route(in: movedOn, generation: generation))
        XCTAssertNil(visit.detail(in: movedOn, generation: generation, at: now))
        // A reading that names no session at all records nothing either.
        XCTAssertNil(visit.choose(key, in: projection(observations: []), generation: generation, drawnIn: generation,
                                  from: FixtureAnchor(row: 1, query: "")))
        XCTAssertNil(visit.chosen)
    }

    func testAVisitChosenInOneConnectionGenerationReadsNothingInAnother() throws {
        let view = projection(observations: [observation()])
        let key = try rosterKey(of: observation())
        var visit = try tapped(key, in: view)
        // The projection is the one that was read, but the caller is now on
        // another connection, so the visit answers for nothing it holds.
        let later = UUID()
        XCTAssertEqual(refusedReason(visit.route(in: view, generation: later)), .otherGeneration)
        XCTAssertNil(visit.detail(in: view, generation: later, at: now))
        // The same place listed again may be chosen again, in that connection.
        let anchor = FixtureAnchor(row: 5, query: "log")
        let original = visit.chosen?.anchor
        XCTAssertNil(visit.choose(key, in: view, generation: later, drawnIn: generation, from: anchor))
        var unread = view
        unread.rosterObservedAtMs = nil
        XCTAssertNil(visit.choose(key, in: unread, generation: later, drawnIn: later, from: anchor))
        XCTAssertEqual(visit.chosen?.anchor, original)
        XCTAssertEqual(visit.choose(key, in: view, generation: later, drawnIn: later, from: anchor)?.key, key)
        XCTAssertEqual(visit.chosen?.selection.isIn(generation: later), true)
        XCTAssertEqual(visit.chosen?.anchor, anchor)
    }

    func testAnEndedConnectionReadsTheRetainedDetailWhileTheTerminalIsRefused() throws {
        let live = projection(observations: [observation()])
        let visit = try tapped(try rosterKey(of: observation()), in: live)
        // The connection ended and the daemon's last reading was retained, so
        // the detail still has a report to read and says it is not reachable.
        let ended = projection(disconnected: true, observations: [observation(reading: .offline)])
        let detail = try XCTUnwrap(visit.detail(in: ended, generation: generation, at: now))
        XCTAssertEqual(detail.key, try rosterKey(of: observation()))
        XCTAssertEqual(BriefingRosterStatus(detail.observation), .offline)
        XCTAssertEqual(detail.ageMs, 90_000)
        XCTAssertEqual(refusedReason(visit.route(in: ended, generation: generation)), .offline)
        // A projection that says the connection ended refuses the Terminal even
        // while the reading it kept still says reported.
        let dropped = projection(disconnected: true, observations: [observation()])
        XCTAssertNotNil(visit.detail(in: dropped, generation: generation, at: now))
        XCTAssertEqual(refusedReason(visit.route(in: dropped, generation: generation)), .offline)
    }

    func testAReturnFromTheTerminalRestoresTheSameRowAndPosition() throws {
        let before = projection(observations: [observation(status: "blocked")])
        let anchor = FixtureAnchor(row: 4, query: "release")
        let visit = try tapped(try rosterKey(of: observation()), in: before, at: anchor)
        // The session changed status and the roster reordered around it while
        // the person was in its Terminal.
        let after = projection(panes: [Fixture.otherPane, Fixture.pane],
                               observations: [observation(pane: Fixture.otherPane.id,
                                                          status: "working"),
                                              observation(status: "done")])
        let returned = try XCTUnwrap(readyRoute(visit.route(in: after, generation: generation)))
        XCTAssertEqual(returned.pane.id, Fixture.pane.id)
        XCTAssertEqual(returned.selection, visit.chosen?.selection)
        XCTAssertEqual(returned.anchor, anchor)
        XCTAssertEqual(visit.detail(in: after, generation: generation, at: now)?.key,
                       try rosterKey(of: observation()))
    }

    func testAReturnToAReplacedOrUnplacedPlaceOpensNothingAndRestoresNothing() throws {
        let view = projection(observations: [observation()])
        let visit = try tapped(try rosterKey(of: observation()), in: view)
        // A restarted daemon lists the same pane id in a new boot, which is
        // another session.
        let rebooted = projection(boot: Fixture.rebooted,
                                  observations: [observation(boot: Fixture.rebooted)])
        XCTAssertEqual(refusedReason(visit.route(in: rebooted, generation: generation)),
                       .otherBoot)
        XCTAssertNil(visit.detail(in: rebooted, generation: generation, at: now))
        // Another saved connection lists the same pane id in the same boot.
        let box = projection(observations: [observation(host: Fixture.otherHost)])
        XCTAssertEqual(refusedReason(visit.route(in: box, generation: generation)), .otherHost)
        XCTAssertNil(visit.detail(in: box, generation: generation, at: now))
        // The pane left the workspace, so there is no path of ids to it.
        let unplaced = projection(workspaces: [], observations: [observation()])
        XCTAssertEqual(refusedReason(visit.route(in: unplaced, generation: generation)),
                       .unplacedPane)
        // The roster moved on to another session altogether.
        let movedOn = projection(observations: [observation(pane: Fixture.otherPane.id)])
        XCTAssertEqual(refusedReason(visit.route(in: movedOn, generation: generation)),
                       .noReading)
        XCTAssertNil(visit.detail(in: movedOn, generation: generation, at: now))
    }

    func testAVisitWithNoRowChosenReadsNothingAndOpensNothing() {
        let view = projection(observations: [observation()])
        let visit = BriefingVisit<FixtureAnchor>()
        XCTAssertNil(visit.chosen)
        XCTAssertNil(visit.route(in: view, generation: generation))
        XCTAssertNil(visit.detail(in: view, generation: generation, at: now))
    }

    func testADetailAgeComesFromTheAskingClockAndNeverFromTheVisit() throws {
        let view = projection(observations: [observation()])
        let visit = try tapped(try rosterKey(of: observation()), in: view)
        let fresh = try XCTUnwrap(visit.detail(in: view, generation: generation,
                                               at: Fixture.observedAt))
        XCTAssertEqual(fresh.ageMs, 0)
        let aged = try XCTUnwrap(visit.detail(in: view, generation: generation, at: now))
        XCTAssertEqual(aged.ageMs, 90_000)
        // A clock that read earlier than the report states no age at all,
        // rather than reading the report as a fresh one.
        let earlier = try XCTUnwrap(visit.detail(in: view, generation: generation,
                                                 at: Fixture.observedAt - 1_000))
        XCTAssertNil(earlier.ageMs)
    }

    func testAProjectionWithNoRosterReadingReadsNoDetailAndRefusesTheTerminal() throws {
        let view = projection(observations: [observation()])
        let visit = try tapped(try rosterKey(of: observation()), in: view)
        var unread = view
        unread.rosterObservedAtMs = nil
        XCTAssertNil(visit.detail(in: unread, generation: generation, at: now))
        XCTAssertEqual(refusedReason(visit.route(in: unread, generation: generation)),
                       .noReading)
    }
}
