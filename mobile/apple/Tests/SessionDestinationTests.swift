// ABOUTME: Checks where one session visit lands in Home's navigation stack.
// ABOUTME: Pins the Briefing tap on an already-presented session and its seeded row.
import XCTest
@testable import SpaceportMobile

final class SessionDestinationTests: XCTestCase {
    private let session = UUID()
    private let otherSession = UUID()
    private let seed = BriefingRosterSeed(bootId: "fixture-boot-a", paneId: "fixture-pane-2")

    /// One destination for `session` with a fresh visit token.
    private func destination(_ landing: SessionLanding, browseSession: Bool = false,
                             presentation: UUID? = nil) -> SessionDestination {
        SessionDestination(visit: UUID(), presentation: presentation ?? session,
                           browseSession: browseSession, landing: landing)
    }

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
        let terminal = destination(.terminal)
        let briefing = destination(.briefing(row: seed))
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
        let terminalBrowse = destination(.terminal, browseSession: true)
        XCTAssertFalse(terminalBrowse.replaces(terminal),
                       "reopening the same session's terminal keeps the route it has")
    }

    func testARepeatBriefingTapReplacesAfterTheWalkMovedTheScreenToItsTerminal() {
        // P2 residual: the walk flipped only the screen's own landing to
        // `.terminal`, while the pushed route still names the Briefing landing
        // of the visited row. A repeat tap of that row must recreate the
        // destination and land on the roster again instead of being treated as
        // the same route.
        let pushed = destination(.briefing(row: seed))
        let repeatTap = destination(.briefing(row: seed))
        XCTAssertTrue(repeatTap.replaces(pushed),
                      "a repeat Briefing tap of the same row lands on the roster again")
        XCTAssertNotEqual(repeatTap.visit, pushed.visit,
                          "the new route carries a fresh visit token so the screen is recreated")
        XCTAssertTrue(repeatTap.landing == pushed.landing)
        // The route the screen left behind still reads Briefing while the
        // screen shows the terminal; a terminal open of the same presentation
        // replaces that stale Briefing route to bring the two in step.
        let terminal = destination(.terminal)
        XCTAssertTrue(terminal.replaces(pushed))
        // The terminal route that replaced it keeps its own route on a repeat.
        XCTAssertFalse(destination(.terminal).replaces(terminal))
    }

    func testAnotherSessionOrAnotherBriefingRowReplacesTheRoute() {
        let terminal = destination(.terminal)
        let briefing = destination(.briefing(row: seed))
        let other = destination(.terminal, presentation: otherSession)
        XCTAssertTrue(other.replaces(terminal), "another session replaces the route")
        XCTAssertTrue(other.replaces(briefing), "another session replaces a Briefing route too")
        let otherRow = destination(.briefing(row: BriefingRosterSeed(
            bootId: "fixture-boot-a", paneId: "fixture-pane-1")))
        XCTAssertTrue(otherRow.replaces(briefing),
                      "another agent row replaces the Briefing destination so the new row is selected")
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
