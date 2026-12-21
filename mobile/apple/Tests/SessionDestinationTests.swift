// ABOUTME: Checks where one session visit lands in Home's navigation stack.
// ABOUTME: Pins the Briefing tap on an already-presented session and its seeded row.
import XCTest
@testable import SpaceportMobile

final class SessionDestinationTests: XCTestCase {
    private let session = UUID()
    private let otherSession = UUID()
    private let seed = BriefingRosterSeed(bootId: "fixture-boot-a", paneId: "fixture-pane-2")

    /// One published reading of one invented session.
    private func observation(pane: String, boot: String = "fixture-boot-a") -> MobileAgentObservation {
        MobileAgentObservation(host: "fixture-host", bootId: boot, paneId: pane, stateChangeSeq: 1,
                               revision: 7, status: "working", reading: .reported,
                               coverage: .none, observedAtMs: 1_766_016_000_000,
                               lastSeenMs: 1_766_016_000_000)
    }

    func testABriefingTapOnThePresentedSessionReplacesItsTerminalRoute() {
        // P1: the presented session's terminal is last on the stack and the
        // in-session ancestor browser taps an agent row with the Briefing choice
        // on. The Briefing landing differs from the terminal, so the route is
        // replaced and the screen identity (the destination) changes.
        let terminal = SessionDestination(presentation: session, browseSession: false, landing: .terminal)
        let briefing = SessionDestination(presentation: session, browseSession: false,
                                          landing: .briefing(row: seed))
        XCTAssertTrue(briefing.replaces(terminal),
                      "a Briefing tap on the presented session must replace its terminal route")
        XCTAssertNotEqual(briefing, terminal,
                          "the destination identity changes so SessionScreen is recreated on the Briefing landing")
        XCTAssertEqual(briefing.landing.briefingRow, seed)
        // The stack the tap leaves holds the Briefing destination.
        let stack: [SessionDestination] = briefing.replaces(terminal) ? [briefing] : [terminal]
        XCTAssertEqual(stack, [briefing])
        // The terminal that was replaced is what the existing choice keeps.
        XCTAssertFalse(terminal.replaces(terminal),
                       "the same presentation and terminal landing keep the route they have")
        let terminalBrowse = SessionDestination(presentation: session, browseSession: true, landing: .terminal)
        XCTAssertFalse(terminalBrowse.replaces(terminal),
                       "reopening the same session's terminal keeps the route it has")
    }

    func testAnotherSessionOrAnotherBriefingRowReplacesTheRoute() {
        let terminal = SessionDestination(presentation: session, browseSession: false, landing: .terminal)
        let briefing = SessionDestination(presentation: session, browseSession: false,
                                          landing: .briefing(row: seed))
        let other = SessionDestination(presentation: otherSession, browseSession: false, landing: .terminal)
        XCTAssertTrue(other.replaces(terminal), "another session replaces the route")
        XCTAssertTrue(other.replaces(briefing), "another session replaces a Briefing route too")
        let otherRow = SessionDestination(presentation: session, browseSession: false,
                                          landing: .briefing(row: BriefingRosterSeed(
                                              bootId: "fixture-boot-a", paneId: "fixture-pane-1")))
        XCTAssertTrue(otherRow.replaces(briefing),
                      "another agent row replaces the Briefing destination so the new row is selected")
        XCTAssertFalse(briefing.replaces(briefing))
        XCTAssertFalse(otherRow.replaces(otherRow))
        XCTAssertTrue(terminal.replaces(nil), "no session route on the stack opens the destination")
        XCTAssertTrue(briefing.replaces(nil))
    }

    func testASeedNamesOnlyItsOwnBootAndPane() throws {
        let key = try XCTUnwrap(BriefingRosterKey(observation(pane: "fixture-pane-2")))
        XCTAssertTrue(seed.names(key))
        // A pane id reused in another boot is another session.
        let rebooted = try XCTUnwrap(BriefingRosterKey(observation(pane: "fixture-pane-2",
                                                                  boot: "fixture-boot-b")))
        XCTAssertFalse(seed.names(rebooted))
        // A same-named neighbour in the same boot is another row.
        let neighbour = try XCTUnwrap(BriefingRosterKey(observation(pane: "fixture-pane-1")))
        XCTAssertFalse(seed.names(neighbour))
        XCTAssertNil(SessionLanding.terminal.briefingRow)
        XCTAssertEqual(SessionLanding.briefing(row: seed).briefingRow, seed)
        XCTAssertNil(SessionLanding.briefing(row: nil).briefingRow)
    }
}
