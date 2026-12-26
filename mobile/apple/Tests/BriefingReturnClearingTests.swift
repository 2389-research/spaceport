// ABOUTME: Checks the two call sites that clear a Briefing return record: Leave and a refused Terminal.
// ABOUTME: Drives the real connection and session screen; no host, daemon or socket is read.
import SwiftUI
import XCTest
@testable import SpaceportMobile

/// The invented connection, boot, panes and draft these cases publish. Every id
/// is synthetic: no host was dialled, no daemon answered and no terminal was
/// read for this file.
private enum ClearingFixture {
    static let host = "[\"fixture-pilot\",\"fixture-host-laptop\",22,\"fixture-session-default\",\"SHA256:fixture-pin-laptop\"]"
    static let boot = "fixture-boot-a"
    static let observedAt: UInt64 = 1_766_016_000_000
    static let draftText = "ship the release notes"

    static let workspace = MobileWorkspace(id: "fixture-workspace-1", label: "Briefing",
                                           status: "blocked")
    static let tab = MobileTab(id: "fixture-tab-1", workspaceId: "fixture-workspace-1",
                               label: "Roster", status: "working")
    static let firstPane = MobilePane(stateChangeSeq: 9, agentName: "Mira", id: "fixture-pane-1",
                                      tabId: "fixture-tab-1", label: "Fix the parser",
                                      status: "blocked")
    static let secondPane = MobilePane(stateChangeSeq: 4, agentName: "Mira", id: "fixture-pane-2",
                                       tabId: "fixture-tab-1", label: "Read the log",
                                       status: "working")
}

@MainActor
final class BriefingReturnClearingTests: XCTestCase {
    /// A saved session on a host that refuses nothing, so no connection, socket
    /// or keychain item is reached: every case here constructs a
    /// `MobileConnection` and never calls `present`, `connect` or `firstOpen`.
    private func profile() throws -> HostProfile {
        try HostProfile.make(hostname: "clearing.invalid", port: "22", username: "pilot",
                             session: "default", login: .password)
    }

    /// One published reading of the invented session.
    private func observation(pane: String, status: String) -> MobileAgentObservation {
        MobileAgentObservation(host: ClearingFixture.host, bootId: ClearingFixture.boot, paneId: pane,
                               stateChangeSeq: 9, revision: 7, status: status, reading: .reported,
                               coverage: MobileCoverage.none, observedAtMs: ClearingFixture.observedAt,
                               lastSeenMs: ClearingFixture.observedAt)
    }

    /// One projection publishing these listings and placement in the invented boot.
    private func projection(_ observations: [MobileAgentObservation]) -> MobileView {
        MobileView(version: 8, bootId: ClearingFixture.boot, workspaces: [ClearingFixture.workspace],
                   tabs: [ClearingFixture.tab],
                   panes: [ClearingFixture.firstPane, ClearingFixture.secondPane],
                   paneMap: nil, focusedWorkspace: nil, focusedTab: nil, focusedPane: nil,
                   terminal: nil, inputTarget: nil, error: nil, disconnected: false,
                   hostChallenge: nil, goToPending: false, goToArrival: nil,
                   rosterObservedAtMs: ClearingFixture.observedAt, observations: observations)
    }

    /// The live input target for one pane of the fixture boot.
    private func target(pane: String) -> InputTarget {
        InputTarget(connection: 1, bootId: ClearingFixture.boot, paneId: pane, popupId: nil,
                    inputEpoch: 5)
    }

    /// The visit left for the Terminal with the chosen row `selection` and the
    /// roster reading position `anchor`.
    private func left(_ selection: BriefingRosterKey, anchor: BriefingRosterKey?,
                      generation: UUID) -> BriefingReturn {
        BriefingReturn(generation: generation, selection: selection, anchor: anchor, detail: true)
    }

    /// The session screen the app draws for `connection`. Its own callbacks are
    /// stubbed: the screen is never rendered here, so no catalog, ancestor
    /// browser, navigation or disconnect is reached.
    private func screen(for connection: MobileConnection) -> SessionScreen {
        SessionScreen(presentation: .init(connection: connection), hostID: connection.profile.id,
                      hostTitle: connection.profile.hostname,
                      ancestors: { _, _, _ in AnyView(EmptyView()) },
                      hostDetails: {}, home: {}, disconnect: {})
    }

    /// The verified pane walk the roster offers the chosen row `key` in `view`
    /// for `generation`, or a failure when the row has none.
    private func verifiedRoute(for key: BriefingRosterKey, in view: MobileView, generation: UUID,
                               file: StaticString = #filePath,
                               line: UInt = #line) -> BriefingRoute<BriefingRosterKey?>? {
        guard let choice = BriefingRosterSelection(selecting: key, in: view, generation: generation) else {
            XCTFail("the chosen row is not listed once in this projection", file: file, line: line)
            return nil
        }
        let outcome: BriefingRouteOutcome<BriefingRosterKey?> = BriefingRouteOutcome(
            selecting: choice, in: view, generation: generation, anchor: nil)
        guard case let .ready(route) = outcome else {
            XCTFail("the chosen row verified no Terminal", file: file, line: line)
            return nil
        }
        return route
    }

    func testLeavingTheSessionClearsTheVisitWaitingForItsReturn() throws {
        let connection = MobileConnection(profile: try profile())
        let first = observation(pane: ClearingFixture.firstPane.id, status: "blocked")
        let second = observation(pane: ClearingFixture.secondPane.id, status: "working")
        let view = projection([first, second])
        let readIn = connection.generation
        let selection = try XCTUnwrap(BriefingRosterKey(second))
        let anchor = try XCTUnwrap(BriefingRosterKey(first))

        // The person's own unsent text is addressed to the row they chose, which
        // is what names the draft on the visit they leave.
        connection.draft.open(at: DraftDestination(target: target(pane: ClearingFixture.secondPane.id),
                                                   workspaces: [ClearingFixture.workspace],
                                                   tabs: [ClearingFixture.tab],
                                                   panes: [ClearingFixture.firstPane,
                                                           ClearingFixture.secondPane]))
        connection.draft.text = ClearingFixture.draftText
        let record = left(selection, anchor: anchor, generation: readIn)
            .notingDraft(connection.draft, in: view)
        XCTAssertEqual(record.draft, selection, "the unsent text names the visit's own pane")
        XCTAssertEqual(record.restore(in: view, generation: readIn).selection, selection,
                       "before the leave the record still resolves its row in this connection")
        connection.briefingReturn.leave(record)
        XCTAssertEqual(connection.briefingReturn.pending, record, "the visit waits for its return")

        connection.leave()

        XCTAssertNil(connection.briefingReturn.pending,
                     "Leave ends the visit that was waiting for a return")
        XCTAssertNil(connection.briefingReturn.take(),
                     "the next Briefing visit takes nothing, so it restores no row or draft")
        XCTAssertNotEqual(connection.generation, readIn,
                          "the next visit is another connection generation, which keeps nothing")
        XCTAssertTrue(connection.draft.isEmpty, "Leave takes the draft with the record")
    }

    func testARefusedTerminalForgetsTheVisitWaitingForItsReturn() throws {
        let connection = MobileConnection(profile: try profile())
        let first = observation(pane: ClearingFixture.firstPane.id, status: "blocked")
        let second = observation(pane: ClearingFixture.secondPane.id, status: "working")
        let view = projection([first, second])
        let selection = try XCTUnwrap(BriefingRosterKey(second))
        let route = try XCTUnwrap(verifiedRoute(for: selection, in: view,
                                                generation: connection.generation))
        XCTAssertEqual(route.pane.pane.id, ClearingFixture.secondPane.id,
                       "the route names the chosen row's own pane")
        connection.briefingReturn.leave(left(selection, anchor: try XCTUnwrap(BriefingRosterKey(first)),
                                             generation: connection.generation))
        XCTAssertNotNil(connection.briefingReturn.pending, "the visit waits for its return")
        connection.draft.text = ClearingFixture.draftText

        // The connection holds no projection yet, so it cannot take the walk: the
        // screen refuses the Terminal and keeps the person in Briefing.
        screen(for: connection).openBriefingTerminal(route)

        XCTAssertNil(connection.briefingReturn.pending,
                     "a refused Terminal leaves no visit waiting for a return")
        XCTAssertNil(connection.briefingReturn.take(),
                     "the next Briefing visit takes nothing, so it restores no row or draft")
        XCTAssertNil(connection.view, "the refusal took no projection of its own")
        XCTAssertEqual(connection.phase, .credentials, "the refusal opened no connection")
        XCTAssertEqual(connection.draft.text, ClearingFixture.draftText,
                       "the refusal ends only the return record, not the connection's draft")
    }
}
