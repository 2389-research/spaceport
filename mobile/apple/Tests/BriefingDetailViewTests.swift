// ABOUTME: Checks the facts a Briefing detail states and the row its Terminal may open.
// ABOUTME: Feeds invented readings only, so no connection, saved default or app launch is read.
import XCTest
@testable import SpaceportMobile

/// Where the person was in the roster, as the caller describes it. The visit
/// carries this value unchanged, so a case can tell the caller's own anchor from
/// an invented one.
private struct FixtureAnchor: Equatable {
    let row: Int
    let query: String
}

/// The invented connection and session these cases publish. Every id is
/// synthetic: no host was dialled, no daemon answered and no terminal was read
/// for this file.
private enum Fixture {
    static let host = "[\"fixture-pilot\",\"fixture-host-laptop\",22,\"fixture-session-default\",\"SHA256:fixture-pin-laptop\"]"
    static let otherHost = "[\"fixture-pilot\",\"fixture-host-box\",22,\"fixture-session-default\",\"SHA256:fixture-pin-box\"]"
    static let boot = "fixture-boot-a"
    static let rebooted = "fixture-boot-b"
    static let observedAt: UInt64 = 1_766_016_000_000

    static let workspace = MobileWorkspace(id: "fixture-workspace-1", label: "Briefing",
                                           status: "blocked")
    static let tab = MobileTab(id: "fixture-tab-1", workspaceId: "fixture-workspace-1",
                               label: "Roster", status: "working")
    static let pane = MobilePane(stateChangeSeq: 9, agentName: "Pi", id: "fixture-pane-1",
                                 tabId: "fixture-tab-1", label: "Fix the parser",
                                 status: "blocked")
    static let otherPane = MobilePane(stateChangeSeq: 4, agentName: "Codex", id: "fixture-pane-2",
                                      tabId: "fixture-tab-1", label: "Read the log",
                                      status: "working")
}

@MainActor
final class BriefingDetailViewTests: XCTestCase {
    private typealias Detail = BriefingDetailView<FixtureAnchor>
    /// The generation of the connection whose projection is under test.
    private let generation = UUID()

    /// The clock these cases ask the detail about, ninety seconds after the
    /// readings they publish.
    private var now: UInt64 { Fixture.observedAt + 90_000 }

    /// The caller's own name for the invented sessions.
    private func name(_ key: BriefingRosterKey) -> String {
        key.paneId == Fixture.pane.id ? "Mira" : "Ellis"
    }

    /// One published reading of the invented session.
    private func observation(host: String = Fixture.host, boot: String = Fixture.boot,
                             pane: String = Fixture.pane.id, status: String = "blocked",
                             reading: MobileReading = .reported) -> MobileAgentObservation {
        MobileAgentObservation(host: host, bootId: boot, paneId: pane, stateChangeSeq: 9,
                               revision: 7, status: status, reading: reading,
                               coverage: MobileCoverage.none,
                               observedAtMs: Fixture.observedAt, lastSeenMs: Fixture.observedAt)
    }

    /// One projection publishing these listings and placement.
    private func projection(boot: String = Fixture.boot, disconnected: Bool = false,
                            observations: [MobileAgentObservation]) -> MobileView {
        MobileView(version: 8, bootId: boot, workspaces: [Fixture.workspace],
                   tabs: [Fixture.tab], panes: [Fixture.pane, Fixture.otherPane], paneMap: nil,
                   focusedWorkspace: nil, focusedTab: nil, focusedPane: nil, terminal: nil,
                   inputTarget: nil, error: nil, disconnected: disconnected, hostChallenge: nil,
                   goToPending: false, goToArrival: nil, rosterObservedAtMs: Fixture.observedAt,
                   observations: observations)
    }

    /// The key one published reading names.
    private func rosterKey(of observation: MobileAgentObservation) throws -> BriefingRosterKey {
        try XCTUnwrap(BriefingRosterKey(observation))
    }

    /// The rows `view` prepares at `now`, or a failure when it published no
    /// reading.
    private func rosterRows(_ view: MobileView, file: StaticString = #filePath,
                            line: UInt = #line) -> [BriefingRosterRow] {
        guard case let .prepared(rows, _, _) = BriefingRosterRows(view, at: now) else {
            XCTFail("the projection prepared no reading", file: file, line: line)
            return []
        }
        return rows
    }

    /// The visit one tap on `key` leaves while reading `view`.
    private func tapped(_ key: BriefingRosterKey, in view: MobileView,
                        from anchor: FixtureAnchor = FixtureAnchor(row: 1, query: ""))
        -> BriefingVisit<FixtureAnchor> {
        var visit = BriefingVisit<FixtureAnchor>()
        visit.choose(key, in: view, generation: generation, drawnIn: generation, from: anchor)
        return visit
    }

    /// The facts the detail draws for the visit's chosen row, named by `name`.
    private func detailItem(_ visit: BriefingVisit<FixtureAnchor>, in view: MobileView,
                            name: (BriefingRosterKey) -> String,
                            file: StaticString = #filePath, line: UInt = #line) throws
        -> BriefingRosterItem {
        let detail = try XCTUnwrap(visit.detail(in: view, generation: generation, at: now),
                                   "the visit read no detail", file: file, line: line)
        return BriefingRosterView.item(for: detail, name: name)
    }

    /// The Terminal the detail offers for `item`, from the route `view` answers
    /// for the visit in `generation`.
    private func terminal(for item: BriefingRosterItem, _ visit: BriefingVisit<FixtureAnchor>,
                          in view: MobileView, generation: UUID? = nil)
        -> BriefingDetailTerminal<FixtureAnchor>? {
        guard let outcome = visit.route(in: view, generation: generation ?? self.generation) else {
            return nil
        }
        return BriefingDetailView.terminal(outcome, for: item)
    }

    private func opened(_ terminal: BriefingDetailTerminal<FixtureAnchor>?)
        -> BriefingRoute<FixtureAnchor>? {
        guard case let .open(route)? = terminal else { return nil }
        return route
    }

    private func unavailableReason(_ terminal: BriefingDetailTerminal<FixtureAnchor>?)
        -> BriefingRouteRefusal? {
        guard case let .unavailable(reason)? = terminal else { return nil }
        return reason
    }

    func testTheDetailStatesTheCallersNameTheDaemonsStatusAndTheRowsAge() throws {
        let view = projection(observations: [observation()])
        let visit = tapped(try rosterKey(of: observation()), in: view)
        let item = try detailItem(visit, in: view, name: name)
        XCTAssertEqual(item.id, try rosterKey(of: observation()))
        XCTAssertEqual(item.name, "Mira")
        XCTAssertEqual(item.status, .waiting)
        XCTAssertEqual(item.age, "1m")
        // The sentence a screen reader hears is the roster's own, and the detail
        // adds no fact of its own to it.
        XCTAssertEqual(item.spoken, "Mira, Waiting for you, last seen 1m ago")
    }

    func testEveryDrawnFactIsTheRostersOwnReadingOfTheSameRow() throws {
        let view = projection(observations: [observation(),
                                             observation(pane: Fixture.otherPane.id,
                                                         status: "working")])
        let visit = tapped(try rosterKey(of: observation()), in: view)
        let alone = try detailItem(visit, in: view, name: name)
        let drawnRows = BriefingRosterView.items(in: rosterRows(view), name: name)
        // One reading of one session draws the same facts on both screens, so a
        // person cannot read a status or an age here that the roster contradicts.
        XCTAssertEqual(alone, drawnRows.first { $0.id == alone.id })
    }

    func testAnUnnamedSessionIsNeverShownOrAnnouncedAsItsKey() throws {
        let view = projection(observations: [observation()])
        let visit = tapped(try rosterKey(of: observation()), in: view)
        let key = try rosterKey(of: observation())
        let item = try detailItem(visit, in: view, name: { _ in "" })
        XCTAssertEqual(item.name, BriefingRosterView.unnamedText)
        for hidden in [key.host, key.bootId, key.paneId] {
            XCTAssertFalse(item.name.contains(hidden))
            XCTAssertFalse(item.spoken.contains(hidden))
            XCTAssertFalse(Detail.terminalSpeech(item).contains(hidden))
        }
    }

    func testARetainedReportIsReadAndStatesItIsNotCurrent() throws {
        // The connection ended and the daemon's last reading was retained, so
        // the detail still has a report to read and says it is not current.
        let ended = projection(disconnected: true, observations: [observation(reading: .offline)])
        let visit = tapped(try rosterKey(of: observation()), in: ended)
        let item = try detailItem(visit, in: ended, name: name)
        XCTAssertEqual(item.status, .offline)
        XCTAssertEqual(item.age, "1m")
        XCTAssertEqual(Detail.readingText(item.status),
                       Detail.retainedReadingText)
        XCTAssertNotEqual(Detail.currentReadingText,
                          Detail.retainedReadingText)
        // Every other status is a reading the projection in hand published.
        for status: BriefingRosterStatus in [.waiting, .working, .finished, .idle, .unknown] {
            XCTAssertEqual(Detail.readingText(status),
                           Detail.currentReadingText, status.title)
        }
    }

    func testTheDetailStatesThatItHoldsNoChangeHistory() throws {
        // The detail reads one report and keeps no record of what changed, so it
        // says so rather than leaving the absence to read as a quiet interval.
        let key = try rosterKey(of: observation())
        let text = Detail.noHistoryText
        XCTAssertFalse(text.isEmpty)
        for status: BriefingRosterStatus in [.waiting, .working, .finished, .idle, .unknown,
                                             .offline] {
            // It is one of the statements the detail draws for every reading, and
            // never the reading's own sentence or the status's word.
            XCTAssertTrue(Detail.statements(status).contains(text), status.title)
            XCTAssertNotEqual(text, Detail.readingText(status), status.title)
            XCTAssertNotEqual(text, status.title, status.title)
        }
        let reasons: [BriefingRouteRefusal] = [.otherGeneration, .otherHost, .otherBoot, .offline,
                                               .noReading, .duplicate, .unplacedPane]
        for reason in reasons {
            XCTAssertNotEqual(text, Detail.unavailableText(reason), "\(reason)")
        }
        for hidden in [key.host, key.bootId, key.paneId] {
            XCTAssertFalse(text.contains(hidden))
        }
    }

    func testTheTerminalOpensOnlyTheRouteThatNamesTheDrawnRow() throws {
        let view = projection(observations: [observation(),
                                             observation(pane: Fixture.otherPane.id,
                                                         status: "working")])
        let visit = tapped(try rosterKey(of: observation()), in: view)
        let item = try detailItem(visit, in: view, name: name)
        let route = try XCTUnwrap(opened(terminal(for: item, visit, in: view)))
        XCTAssertEqual(route.pane, GoToPane(workspace: Fixture.workspace, tab: Fixture.tab,
                                            pane: Fixture.pane))
        // The same outcome, read beside another row, offers no Terminal there.
        let elsewhere = try XCTUnwrap(rosterRows(view)
            .first { $0.key.paneId == Fixture.otherPane.id })
        let otherItem = BriefingRosterView.item(for: elsewhere, name: name)
        XCTAssertNil(terminal(for: otherItem, visit, in: view))
    }

    func testTheTerminalCarriesTheCallersAnchorSoAReturnKeepsItsPlace() throws {
        let view = projection(observations: [observation()])
        let anchor = FixtureAnchor(row: 4, query: "release")
        let visit = tapped(try rosterKey(of: observation()), in: view, from: anchor)
        let item = try detailItem(visit, in: view, name: name)
        let route = try XCTUnwrap(opened(terminal(for: item, visit, in: view)))
        XCTAssertEqual(route.anchor, anchor)
        XCTAssertEqual(route.selection, visit.chosen?.selection)
        // Offering the route opened and focused nothing.
        XCTAssertNil(view.inputTarget)
        XCTAssertNil(view.focusedPane)
        XCTAssertFalse(view.goToPending)
    }

    func testAnEndedConnectionKeepsTheReportAndOffersNoTerminal() throws {
        let view = projection(disconnected: true, observations: [observation(reading: .offline)])
        let visit = tapped(try rosterKey(of: observation()), in: view)
        let item = try detailItem(visit, in: view, name: name)
        let offered = terminal(for: item, visit, in: view)
        XCTAssertNil(opened(offered))
        XCTAssertEqual(unavailableReason(offered), .offline)
        // The report is still what the person reads, so the reason is stated
        // beside it rather than in place of it.
        XCTAssertEqual(item.status, .offline)
    }

    func testAnotherGenerationOrAnotherPlaceOffersNoTerminal() throws {
        let view = projection(observations: [observation()])
        let visit = tapped(try rosterKey(of: observation()), in: view)
        let item = try detailItem(visit, in: view, name: name)
        // The caller moved on to another connection, so the visit refuses the
        // route and the detail is left with the reason and no Terminal.
        XCTAssertEqual(unavailableReason(terminal(for: item, visit, in: view,
                                                  generation: UUID())), .otherGeneration)
        // A restarted daemon lists the same pane id in a new boot, and another
        // saved connection lists it under another host: neither is this row.
        let rebooted = projection(boot: Fixture.rebooted,
                                  observations: [observation(boot: Fixture.rebooted)])
        XCTAssertEqual(unavailableReason(terminal(for: item, visit, in: rebooted)), .otherBoot)
        let box = projection(observations: [observation(host: Fixture.otherHost)])
        XCTAssertEqual(unavailableReason(terminal(for: item, visit, in: box)), .otherHost)
    }

    func testEveryRefusalSaysWhatChangedAndNamesNoOtherPane() throws {
        let reasons: [BriefingRouteRefusal] = [.otherGeneration, .otherHost, .otherBoot, .offline,
                                               .noReading, .duplicate, .unplacedPane]
        let key = try rosterKey(of: observation())
        let words = reasons.map(Detail.unavailableText)
        XCTAssertEqual(Set(words).count, reasons.count)
        for (reason, text) in zip(reasons, words) {
            XCTAssertFalse(text.isEmpty, "\(reason)")
            for hidden in [key.host, key.bootId, key.paneId] {
                XCTAssertFalse(text.contains(hidden), "\(reason)")
            }
        }
    }

    func testTheTerminalIsAnnouncedWithTheAgentItOpens() throws {
        let view = projection(observations: [observation()])
        let visit = tapped(try rosterKey(of: observation()), in: view)
        let item = try detailItem(visit, in: view, name: name)
        XCTAssertEqual(Detail.terminalSpeech(item), "Terminal, Mira")
    }

    func testTheDetailTerminalShortcutOpensTheDrawnRowAndStaysOnRefusal() throws {
        // The detail's Terminal shortcut runs the same shared activation: it
        // opens the exact pane and anchor the route names, and a refused route
        // calls nothing and stays in Briefing with the existing wording.
        let view = projection(observations: [observation(),
                                             observation(pane: Fixture.otherPane.id,
                                                         status: "working")])
        let anchor = FixtureAnchor(row: 2, query: "release")
        let visit = tapped(try rosterKey(of: observation()), in: view, from: anchor)
        let item = try detailItem(visit, in: view, name: name)
        let offered = terminal(for: item, visit, in: view)
        var opened: [BriefingRoute<FixtureAnchor>] = []
        let route = BriefingTerminalShortcut.run(
            BriefingTerminalShortcut.activation(for: offered)) { opened.append($0) }
        XCTAssertEqual(opened.count, 1)
        XCTAssertEqual(route?.pane, GoToPane(workspace: Fixture.workspace, tab: Fixture.tab,
                                             pane: Fixture.pane))
        XCTAssertEqual(route?.selection.key, try rosterKey(of: observation()))
        XCTAssertEqual(route?.anchor, anchor)
        // Activating the shortcut focused, resized, attached and wrote nothing.
        XCTAssertNil(view.focusedPane)
        XCTAssertNil(view.inputTarget)
        XCTAssertFalse(view.goToPending)

        // An ended connection keeps the retained report and refuses the
        // shortcut in place: no open callback, existing refusal wording.
        let ended = projection(disconnected: true, observations: [observation(reading: .offline)])
        let endedVisit = tapped(try rosterKey(of: observation()), in: ended, from: anchor)
        let endedItem = try detailItem(endedVisit, in: ended, name: name)
        let activation = BriefingTerminalShortcut.activation(
            for: terminal(for: endedItem, endedVisit, in: ended))
        guard case let .stay(reason) = activation else {
            return XCTFail("a retained report stays in Briefing")
        }
        XCTAssertEqual(reason, .offline)
        XCTAssertEqual(reason.statement, "Terminal needs an active, verified connection.")
        var refusedOpens = 0
        XCTAssertNil(BriefingTerminalShortcut.run(activation) { _ in refusedOpens += 1 })
        XCTAssertEqual(refusedOpens, 0)

        // An outcome that names another row has no detail Terminal shortcut.
        let other = try XCTUnwrap(rosterRows(view)
            .first { $0.key.paneId == Fixture.otherPane.id })
        let otherItem = BriefingRosterView.item(for: other, name: name)
        guard case .nothing = BriefingTerminalShortcut.activation(
            for: terminal(for: otherItem, visit, in: view)) else {
            return XCTFail("another row's outcome offers no detail shortcut")
        }
    }

    func testTheDetailTerminalShortcutNamesTheHostForDuplicateNames() throws {
        let view = projection(observations: [observation()])
        let visit = tapped(try rosterKey(of: observation()), in: view)
        let item = try detailItem(visit, in: view, name: name)
        let location = "default · laptop · laptop.example"
        XCTAssertEqual(Detail.terminalSpeech(item, location: location),
                       "Terminal, Mira, \(location)")
        XCTAssertEqual(Detail.terminalSpeech(item, location: "   "), "Terminal, Mira")
        // Without a location the existing announcement stays exactly as it was.
        XCTAssertEqual(Detail.terminalSpeech(item), "Terminal, Mira")
    }

    func testTheReviewActionAndMarkerNameTheDrawnAgent() throws {
        let finished = observation(status: "done")
        let view = projection(observations: [finished])
        let visit = tapped(try rosterKey(of: finished), in: view)
        let item = try detailItem(visit, in: view, name: name)
        XCTAssertEqual(item.status, .finished)
        XCTAssertEqual(Detail.markReviewedText, "Mark reviewed")
        XCTAssertEqual(Detail.reviewedText, "Reviewed")
        XCTAssertEqual(Detail.reviewSpeech(item), "Mark reviewed, Mira")
        XCTAssertEqual(Detail.reviewedSpeech(item), "Mira, Reviewed")
        let key = try rosterKey(of: finished)
        for hidden in [key.host, Fixture.boot, Fixture.pane.id] {
            XCTAssertFalse(Detail.reviewSpeech(item).contains(hidden))
            XCTAssertFalse(Detail.reviewedSpeech(item).contains(hidden))
        }
        // Drawing or reading the detail itself writes no marker; the review
        // offer is asked separately from the caller's own marker path.
        XCTAssertNil(view.inputTarget)
        XCTAssertNil(view.focusedPane)
    }
}
