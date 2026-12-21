// ABOUTME: Checks the Briefing roster screen's names, observation ages and keyed selection.
// ABOUTME: Feeds invented readings only, so no connection, saved default or app launch is read.
import XCTest
@testable import SpaceportMobile

/// The invented connection, boot and panes these cases publish. Every id is
/// synthetic: no host was dialled, no daemon answered and no terminal was read
/// for this file.
private enum ScreenFixture {
    static let host = "[\"fixture-pilot\",\"fixture-host-laptop\",22,\"fixture-session-default\",\"SHA256:fixture-pin-laptop\"]"
    static let boot = "fixture-boot-a"
    static let rebooted = "fixture-boot-b"
    static let observedAt: UInt64 = 1_766_016_000_000
    static let location = "default · laptop · laptop.example"

    static let workspace = MobileWorkspace(id: "fixture-workspace-1", label: "Briefing",
                                           status: "blocked")
    static let firstTab = MobileTab(id: "fixture-tab-1", workspaceId: "fixture-workspace-1",
                                    label: "Roster", status: "working")
    static let secondTab = MobileTab(id: "fixture-tab-2", workspaceId: "fixture-workspace-1",
                                     label: "Split", status: "working")
    static let firstPane = MobilePane(stateChangeSeq: 9, agentName: "Mira", id: "fixture-pane-1",
                                      tabId: "fixture-tab-1", label: "Fix the parser",
                                      status: "blocked")
    static let secondPane = MobilePane(stateChangeSeq: 4, agentName: "Mira", id: "fixture-pane-2",
                                       tabId: "fixture-tab-1", label: "Read the log",
                                       status: "working")
    static let thirdPane = MobilePane(stateChangeSeq: 2, agentName: "Ellis", id: "fixture-pane-3",
                                      tabId: "fixture-tab-2", label: "Trim the notes",
                                      status: "done")
}

@MainActor
final class BriefingRosterScreenTests: XCTestCase {
    /// The generation of the connection whose projection is under test.
    private let generation = UUID()

    /// The clock these cases ask their ages at: ninety seconds after the reading.
    private var now: UInt64 { ScreenFixture.observedAt + 90_000 }

    /// One published reading of the invented session.
    private func observation(host: String = ScreenFixture.host,
                             pane: String, status: String = "blocked",
                             reading: MobileReading = .reported,
                             boot: String = ScreenFixture.boot,
                             lastSeen: UInt64? = nil) -> MobileAgentObservation {
        MobileAgentObservation(host: host, bootId: boot, paneId: pane,
                               stateChangeSeq: 1, revision: 7, status: status, reading: reading,
                               coverage: .none, observedAtMs: ScreenFixture.observedAt,
                               lastSeenMs: lastSeen ?? ScreenFixture.observedAt)
    }

    /// One projection publishing these listings and placements.
    private func projection(panes: [MobilePane]? = nil,
                            observations: [MobileAgentObservation],
                            boot: String = ScreenFixture.boot,
                            disconnected: Bool = false) -> MobileView {
        MobileView(version: 8, bootId: boot, workspaces: [ScreenFixture.workspace],
                   tabs: [ScreenFixture.firstTab, ScreenFixture.secondTab],
                   panes: panes ?? [ScreenFixture.firstPane, ScreenFixture.secondPane,
                                    ScreenFixture.thirdPane],
                   paneMap: nil, focusedWorkspace: nil, focusedTab: nil, focusedPane: nil,
                   terminal: nil, inputTarget: nil, error: nil, disconnected: disconnected,
                   hostChallenge: nil, goToPending: false, goToArrival: nil,
                   rosterObservedAtMs: ScreenFixture.observedAt, observations: observations)
    }

    /// The key one published reading names.
    private func key(_ observation: MobileAgentObservation) throws -> BriefingRosterKey {
        try XCTUnwrap(BriefingRosterKey(observation))
    }

    /// The visit one tap on `key` leaves, drawn in `drawnIn` and read in `generation`.
    private func visit(choosing key: BriefingRosterKey, in view: MobileView,
                       drawnIn: UUID? = nil, generation: UUID? = nil)
        -> BriefingVisit<BriefingRosterKey?> {
        var visit = BriefingVisit<BriefingRosterKey?>()
        visit.choose(key, in: view, generation: generation ?? self.generation,
                     drawnIn: drawnIn ?? self.generation, from: nil)
        return visit
    }

    /// The rows `view` prepares at `now`, or a failure when it published none.
    private func rows(_ view: MobileView, at nowMs: UInt64? = nil,
                      file: StaticString = #filePath, line: UInt = #line) throws -> [BriefingRosterRow] {
        guard case let .prepared(prepared, _, _) = BriefingRosterRows(view, at: nowMs ?? now) else {
            XCTFail("the projection prepared no reading", file: file, line: line)
            return []
        }
        return prepared
    }

    /// What the screen offers the visit's chosen row in `view`.
    private func offer(_ visit: BriefingVisit<BriefingRosterKey?>, in view: MobileView?,
                       generation: UUID? = nil, at nowMs: UInt64? = nil) -> BriefingRosterOffer {
        BriefingRosterScreen.offer(for: visit, in: view, generation: generation ?? self.generation,
                                   at: nowMs ?? now) { key in
            BriefingRosterScreen.name(for: key, in: view)
        }
    }

    func testRowsAreNamedFromTheProjectionsOwnPaneLabels() throws {
        // The screen names a row from the projection's own pane facts and never
        // from the opaque key. An agent name wins, then its terminal title, then
        // its pane title; a pane id is never shown.
        let named = MobilePane(stateChangeSeq: nil, agentName: "Mira", id: "fixture-pane-1",
                               tabId: "fixture-tab-1", label: "Fix the parser", status: "blocked")
        let titled = MobilePane(stateChangeSeq: nil, agentName: nil, id: "fixture-pane-2",
                                tabId: "fixture-tab-1", label: "Read the log", status: "working",
                                terminalTitle: "pi · review")
        let panned = MobilePane(stateChangeSeq: nil, agentName: nil, id: "fixture-pane-3",
                                tabId: "fixture-tab-1", label: "Trim the notes", status: "idle")
        let bare = MobilePane(stateChangeSeq: nil, agentName: nil, id: "fixture-pane-4",
                              tabId: "fixture-tab-1", label: "fixture-pane-4", status: "idle")
        let view = projection(panes: [named, titled, panned, bare], observations: [])
        let observations = ["fixture-pane-1", "fixture-pane-2", "fixture-pane-3",
                            "fixture-pane-4"].map { observation(pane: $0) }

        XCTAssertEqual(try observations.map { BriefingRosterScreen.name(for: try key($0), in: view) },
                       ["Mira", "pi · review", "Trim the notes", ""])
        // A key another boot or no projection at all names no pane here.
        let otherBoot = observation(pane: ScreenFixture.firstPane.id, boot: ScreenFixture.rebooted)
        XCTAssertEqual(BriefingRosterScreen.name(for: try key(otherBoot), in: view), "")
        for one in observations {
            XCTAssertEqual(BriefingRosterScreen.name(for: try key(one), in: nil), "")
        }
        // The empty name is what lets the roster state an unnamed agent rather
        // than publishing the pane id as its name.
        let unnamed = BriefingRosterView.item(
            for: BriefingRosterRow(key: try key(observations[3]), observation: observations[3], ageMs: 0),
            name: { key in BriefingRosterScreen.name(for: key, in: view) })
        XCTAssertEqual(unnamed.name, BriefingRosterView.unnamedText)
        XCTAssertFalse(unnamed.name.contains(bare.id))
    }

    func testDuplicateNamesStayTwoRowsAndSelectTheKeyedRow() throws {
        // Two sessions share one name. The rows stay separate by their stable
        // keys, and each key's Terminal offer names that row's own pane and
        // status rather than its same-named neighbour.
        let blocked = observation(pane: ScreenFixture.firstPane.id, status: "blocked")
        let working = observation(pane: ScreenFixture.secondPane.id, status: "working")
        let view = projection(observations: [blocked, working])
        let blockedKey = try key(blocked)
        let workingKey = try key(working)
        let prepared = try rows(view)
        let items = BriefingRosterView.items(in: prepared) { BriefingRosterScreen.name(for: $0, in: view) }
        XCTAssertEqual(items.map(\.name), ["Mira", "Mira"])
        XCTAssertEqual(items.map(\.status), [.waiting, .working])
        XCTAssertEqual(items.map(\.age), ["1m", "1m"])
        XCTAssertEqual(Set(items.map(\.id)), [blockedKey, workingKey])

        let chosen = visit(choosing: workingKey, in: view)
        guard case let .terminal(workingRoute, workingItem) = offer(chosen, in: view) else {
            return XCTFail("the second Mira's Terminal opens its verified pane")
        }
        XCTAssertEqual(workingRoute.selection.key, workingKey)
        XCTAssertEqual(workingRoute.pane.pane.id, ScreenFixture.secondPane.id)
        XCTAssertEqual(workingItem.id, workingKey)
        XCTAssertEqual(workingItem.name, "Mira")
        XCTAssertEqual(workingItem.status, .working)
        XCTAssertEqual(workingItem.age, "1m")
        XCTAssertEqual(workingItem, BriefingRosterView.item(
            for: try XCTUnwrap(prepared.first { $0.key == workingKey }),
            name: { BriefingRosterScreen.name(for: $0, in: view) }))

        // The same key still names its own pane after the daemon reorders its
        // sessions and selects the first row instead.
        let reordered = projection(observations: [working, blocked])
        guard case let .terminal(reorderedRoute, _) = offer(chosen, in: reordered) else {
            return XCTFail("a reordered reading keeps the chosen key verified")
        }
        XCTAssertEqual(reorderedRoute.selection.key, workingKey)
        XCTAssertEqual(reorderedRoute.pane.pane.id, ScreenFixture.secondPane.id)
        guard case let .terminal(firstRoute, firstItem) = offer(visit(choosing: blockedKey, in: view),
                                                               in: view) else {
            return XCTFail("the first Mira's Terminal opens its verified pane")
        }
        XCTAssertEqual(firstRoute.pane.pane.id, ScreenFixture.firstPane.id)
        XCTAssertEqual(firstItem.status, .waiting)
    }

    func testNoAgentsStatesTheEmptyReadingAndOffersNothing() throws {
        // A reading that listed no agent says so; it is not the unread state and
        // there is no row to choose or open.
        let view = projection(observations: [])
        let prepared = try rows(view)
        XCTAssertTrue(prepared.isEmpty)
        XCTAssertEqual(BriefingRosterRows(view, at: now), .prepared(rows: [], unidentified: 0, ambiguous: 0))
        XCTAssertEqual(BriefingRosterView.emptyText, "No agents are running in this session.")
        XCTAssertNotEqual(BriefingRosterView.emptyText, BriefingRosterView.unreadText)
        var empty = BriefingVisit<BriefingRosterKey?>()
        XCTAssertNil(empty.chosen)
        guard case .none = offer(empty, in: view) else {
            return XCTFail("no row chosen offers no Terminal")
        }
        // A connection that published no reading yet is the unread state.
        XCTAssertEqual(BriefingRosterRows(nil, at: now), .unread)
        // A key this projection does not list records no selection.
        empty.choose(try key(observation(pane: ScreenFixture.firstPane.id)), in: view,
                     generation: generation, drawnIn: generation, from: nil)
        XCTAssertNil(empty.chosen, "a key the projection lists no times cannot be chosen")
    }

    func testARetainedReportShowsNotReachableAndRefusesTerminal() throws {
        // The connection ended: a row keeps the age of the last report and says
        // "Not reachable" rather than the status it kept, and Terminal stays in
        // Briefing with the reason.
        let kept = observation(pane: ScreenFixture.firstPane.id, status: "blocked",
                               reading: .offline, lastSeen: now - 900_000)
        let view = projection(observations: [kept], disconnected: true)
        let prepared = try rows(view)
        let item = BriefingRosterView.item(for: try XCTUnwrap(prepared.first)) {
            BriefingRosterScreen.name(for: $0, in: view)
        }
        XCTAssertEqual(item.status, .offline)
        XCTAssertEqual(item.status.title, "Not reachable")
        XCTAssertNotEqual(item.status.title, BriefingRosterStatus.waiting.title)
        XCTAssertNil(item.status.activity)
        XCTAssertEqual(item.age, "15m")
        XCTAssertEqual(item.spoken, "Mira, Not reachable, last seen 15m ago")
        // The selection is still recorded by its stable key, so the row stays
        // chosen while the reason is stated in its place.
        let chosen = visit(choosing: try key(kept), in: view)
        XCTAssertEqual(chosen.chosen?.selection.key, try key(kept))
        guard case let .unavailable(reason) = offer(chosen, in: view) else {
            return XCTFail("a retained report opens no Terminal")
        }
        XCTAssertEqual(reason, .offline)
        XCTAssertEqual(reason.statement, "Terminal needs an active, verified connection.")
    }

    func testAStaleObservationKeepsItsReportedStatusAndStatesItsAge() throws {
        // A reading that is old but current still says what the daemon reported:
        // its age is the client clock against the report, and a clock that
        // stepped back states no age rather than claiming it was read just now.
        let stale = observation(pane: ScreenFixture.firstPane.id, status: "blocked",
                                lastSeen: now - 7_200_000)
        let staleAt = now - 7_200_000
        let view = projection(observations: [stale])
        let item = BriefingRosterView.item(for: try XCTUnwrap(try rows(view).first)) {
            BriefingRosterScreen.name(for: $0, in: view)
        }
        XCTAssertEqual(item.status, .waiting)
        XCTAssertEqual(item.status.title, "Waiting for you")
        XCTAssertEqual(item.age, "2h")
        XCTAssertEqual(item.spoken, "Mira, Waiting for you, last seen 2h ago")
        guard case .terminal = offer(visit(choosing: try key(stale), in: view), in: view) else {
            return XCTFail("a stale but verified reading still opens its own pane")
        }
        // Offline and stale stay distinguishable: the retained report is not
        // reachable, while the stale report keeps its status and its age.
        let retained = observation(pane: ScreenFixture.secondPane.id, status: "blocked",
                                   reading: .offline, lastSeen: now - 7_200_000)
        let mixed = projection(observations: [stale, retained])
        let statuses = try rows(mixed).map { BriefingRosterStatus($0.observation) }
        XCTAssertEqual(statuses, [.waiting, .offline])

        // A clock that stepped behind the report states no age rather than
        // claiming the reading was taken just now.
        let early = BriefingRosterView.item(for: try XCTUnwrap(
            try rows(view, at: staleAt - 1).first)) {
            BriefingRosterScreen.name(for: $0, in: view)
        }
        XCTAssertNil(early.age)
        XCTAssertEqual(early.spoken, "Mira, Waiting for you, last seen at an unknown time")
    }

    func testAnOldSelectionStaysInBriefingAndStatesWhyThereIsNoTerminal() throws {
        // A chosen row is revalidated against the projection in hand. A
        // different generation, boot, listing or placement stays in Briefing
        // with the reason and keeps the selection where it was.
        let blocked = observation(pane: ScreenFixture.firstPane.id)
        let view = projection(observations: [blocked])
        let chosen = visit(choosing: try key(blocked), in: view)

        guard case let .unavailable(generationReason) = offer(chosen, in: view, generation: UUID()) else {
            return XCTFail("a selection made one connection ago is refused")
        }
        XCTAssertEqual(generationReason, .otherGeneration)
        XCTAssertEqual(generationReason.statement,
                       "This row was read on another connection. Choose it again.")

        guard case let .unavailable(bootReason) = offer(chosen, in: projection(
            observations: [blocked], boot: ScreenFixture.rebooted)) else {
            return XCTFail("a restarted daemon refuses the old boot")
        }
        XCTAssertEqual(bootReason, .otherBoot)

        let reopened = visit(choosing: try key(blocked), in: view)
        guard case let .unavailable(goneReason) = offer(reopened, in: projection(observations: [])) else {
            return XCTFail("a session no longer listed is refused")
        }
        XCTAssertEqual(goneReason, .noReading)
        XCTAssertEqual(goneReason.statement, "This session is no longer listed.")

        guard case let .unavailable(duplicateReason) = offer(reopened, in: projection(
            observations: [blocked, blocked])) else {
            return XCTFail("a session listed twice chooses no single pane")
        }
        XCTAssertEqual(duplicateReason, .duplicate)

        guard case let .unavailable(unplacedReason) = offer(reopened, in: projection(
            panes: [ScreenFixture.secondPane], observations: [blocked])) else {
            return XCTFail("a pane with no path of ids is refused")
        }
        XCTAssertEqual(unplacedReason, .unplacedPane)

        guard case let .unavailable(offlineReason) = offer(reopened, in: nil) else {
            return XCTFail("no projection offers no Terminal")
        }
        XCTAssertEqual(offlineReason, .offline)

        // A tap drawn in another generation records nothing, so the screen
        // keeps the previous selection rather than sliding to a row it did not
        // draw.
        let staleTap = visit(choosing: try key(blocked), in: view, drawnIn: UUID())
        XCTAssertNil(staleTap.chosen)
        guard case .none = offer(staleTap, in: view) else {
            return XCTFail("a refused tap leaves no row chosen")
        }
    }

    func testAVisitSeededAtARowSelectsThatRowByStableKey() throws {
        // A Briefing tap on Home or in the in-session ancestor browser names
        // the agent row it came from. The roster selects that exact row —
        // including the second of two same-named rows — and never a neighbour.
        let blocked = observation(pane: ScreenFixture.firstPane.id, status: "blocked")
        let working = observation(pane: ScreenFixture.secondPane.id, status: "working")
        let view = projection(observations: [blocked, working])
        let workingKey = try key(working)
        let seed = BriefingRosterSeed(bootId: ScreenFixture.boot, paneId: ScreenFixture.secondPane.id)
        let seeded = BriefingRosterScreen.seeded(BriefingVisit<BriefingRosterKey?>(), seed: seed,
                                                 in: view, generation: generation, at: now)
        XCTAssertEqual(seeded.chosen?.selection.key, workingKey)
        guard case let .terminal(route, item) = offer(seeded, in: view) else {
            return XCTFail("the seeded row's Terminal is ready")
        }
        XCTAssertEqual(route.pane.pane.id, ScreenFixture.secondPane.id)
        XCTAssertEqual(item.name, "Mira")
        XCTAssertEqual(item.status, .working)

        // A seed from another boot or for a pane the reading does not list
        // selects nothing rather than a same-named neighbour.
        let rebooted = BriefingRosterScreen.seeded(
            BriefingVisit<BriefingRosterKey?>(),
            seed: BriefingRosterSeed(bootId: ScreenFixture.rebooted, paneId: ScreenFixture.secondPane.id),
            in: view, generation: generation, at: now)
        XCTAssertNil(rebooted.chosen)
        let missing = BriefingRosterScreen.seeded(
            BriefingVisit<BriefingRosterKey?>(),
            seed: BriefingRosterSeed(bootId: ScreenFixture.boot, paneId: "fixture-pane-unknown"),
            in: view, generation: generation, at: now)
        XCTAssertNil(missing.chosen)
        // No projection, or a row a person already chose, keeps the visit as it was.
        let unread = BriefingRosterScreen.seeded(BriefingVisit<BriefingRosterKey?>(), seed: seed,
                                                 in: nil, generation: generation, at: now)
        XCTAssertNil(unread.chosen)
        let chosen = visit(choosing: try key(blocked), in: view)
        let kept = BriefingRosterScreen.seeded(chosen, seed: seed, in: view,
                                               generation: generation, at: now)
        XCTAssertEqual(kept.chosen?.selection.key, try key(blocked))
    }

    func testTheTerminalShortcutNamesItsAgentAndLocation() throws {
        // The Terminal target is separate and announces the agent it opens and
        // the location it belongs to, so duplicate names stay distinguishable.
        let named = observation(pane: ScreenFixture.secondPane.id, status: "working")
        let view = projection(observations: [named])
        let item = BriefingRosterView.item(for: try XCTUnwrap(try rows(view).first)) {
            BriefingRosterScreen.name(for: $0, in: view)
        }
        XCTAssertEqual(BriefingRosterScreen.terminalSpeech(item, location: ScreenFixture.location),
                       "Terminal, Mira, default · laptop · laptop.example")
        XCTAssertEqual(BriefingRosterScreen.terminalSpeech(item, location: "   "),
                       "Terminal, Mira")
    }

    func testTheDetailShowsTheChosenRowsEvidenceAndGaps() throws {
        // Choosing a finished row opens that row's own detail: the latest report
        // it was read with, its status and age, and the absent history stated as
        // a gap rather than as a quiet interval.
        let finished = observation(pane: ScreenFixture.thirdPane.id, status: "done")
        let waiting = observation(pane: ScreenFixture.firstPane.id, status: "blocked")
        let view = projection(observations: [finished, waiting])
        let chosen = visit(choosing: try key(finished), in: view)
        let detail = try XCTUnwrap(chosen.detail(in: view, generation: generation, at: now))
        let item = BriefingRosterView.item(for: detail) {
            BriefingRosterScreen.name(for: $0, in: view)
        }
        XCTAssertEqual(item.id, try key(finished))
        XCTAssertEqual(item.name, "Ellis")
        XCTAssertEqual(item.status, .finished)
        XCTAssertEqual(item.age, "1m")
        XCTAssertNotEqual(item.id, try key(waiting))
        XCTAssertEqual(BriefingDetailView<BriefingRosterKey?>.statements(item.status),
                       [BriefingDetailView<BriefingRosterKey?>.currentReadingText, BriefingDetailView<BriefingRosterKey?>.noHistoryText])

        // A retained report keeps its evidence and states its gap beside it,
        // instead of claiming the connection is still current.
        let retainedView = projection(observations: [
            observation(pane: ScreenFixture.thirdPane.id, status: "done", reading: .offline)
        ], disconnected: true)
        let retained = try XCTUnwrap(visit(choosing: try key(finished), in: retainedView)
            .detail(in: retainedView, generation: generation, at: now))
        XCTAssertEqual(BriefingDetailView<BriefingRosterKey?>.statements(BriefingRosterStatus(retained.observation)),
                       [BriefingDetailView<BriefingRosterKey?>.retainedReadingText, BriefingDetailView<BriefingRosterKey?>.noHistoryText])
        XCTAssertNotEqual(BriefingDetailView<BriefingRosterKey?>.currentReadingText,
                          BriefingDetailView<BriefingRosterKey?>.retainedReadingText)
    }

    func testMarkingOneRowReviewedLeavesEveryOtherRowsMarkerUnchanged() throws {
        // The local review marker moves for the one chosen row only. Two rows
        // share one name, so the marker follows the stable key rather than the
        // name or the row's place in the list.
        let first = observation(pane: ScreenFixture.firstPane.id, status: "done")
        let second = observation(pane: ScreenFixture.secondPane.id, status: "done")
        let third = observation(pane: ScreenFixture.thirdPane.id, status: "done")
        let view = projection(observations: [first, second, third])
        let keys = try [first, second, third].map { try key($0) }
        var marks: [BriefingRosterKey: AgentMarks] = [:]
        func reviewed(_ key: BriefingRosterKey) -> Bool { marks[key]?.settled == true }
        func review(_ chosen: BriefingVisit<BriefingRosterKey?>) -> BriefingReviewOffer {
            BriefingRosterScreen.reviewOffer(for: chosen, in: view, generation: generation,
                                             at: now, reviewed: reviewed)
        }
        let chosen = visit(choosing: keys[0], in: view)
        XCTAssertEqual(review(chosen), .mark(keys[0]))
        let marked = BriefingRosterScreen.markReviewed(review(chosen)) { key in
            var mark = marks[key] ?? AgentMarks()
            mark.apply(.settle(true), status: "done")
            marks[key] = mark
        }
        XCTAssertEqual(marked, keys[0])
        XCTAssertEqual(review(chosen), .marked(keys[0]))

        // Every other row keeps the marker it had, and the roster draws the
        // marked row's own words only.
        for other in keys.dropFirst() {
            XCTAssertNil(marks[other]?.settled, "\(other)")
            XCTAssertEqual(review(visit(choosing: other, in: view)), .mark(other))
        }
        let items = BriefingRosterView.items(in: try rows(view)) {
            BriefingRosterScreen.name(for: $0, in: view)
        }
        XCTAssertEqual(items.map { reviewed($0.id) }, [true, false, false])

        // Re-marking a row that already carries the marker writes nothing.
        var writes = 0
        XCTAssertNil(BriefingRosterScreen.markReviewed(.marked(keys[0])) { _ in writes += 1 })
        XCTAssertEqual(writes, 0)
    }

    func testReturningFromTheDetailKeepsTheSelectionAndOtherMarkers() throws {
        let finished = observation(pane: ScreenFixture.thirdPane.id, status: "done")
        let waiting = observation(pane: ScreenFixture.firstPane.id, status: "blocked")
        let view = projection(observations: [finished, waiting])
        var marks: [BriefingRosterKey: AgentMarks] = [:]
        func reviewed(_ key: BriefingRosterKey) -> Bool { marks[key]?.settled == true }
        let chosen = visit(choosing: try key(finished), in: view)
        let review = BriefingRosterScreen.reviewOffer(for: chosen, in: view, generation: generation,
                                                      at: now, reviewed: reviewed)
        BriefingRosterScreen.markReviewed(review) { key in
            var mark = AgentMarks()
            mark.apply(.settle(true), status: "done")
            marks[key] = mark
        }

        // Reading the detail and returning to the roster moves no selection and
        // no other row's marker; the chosen row's Terminal stays verified.
        XCTAssertNotNil(chosen.detail(in: view, generation: generation, at: now))
        XCTAssertEqual(chosen.chosen?.selection.key, try key(finished))
        guard case let .terminal(route, _) = offer(chosen, in: view) else {
            return XCTFail("the chosen row's Terminal stays verified after return")
        }
        XCTAssertEqual(route.selection.key, try key(finished))
        XCTAssertEqual(route.pane.pane.id, ScreenFixture.thirdPane.id)
        XCTAssertNil(marks[try key(waiting)]?.settled)

        // A visit seeded at a row selects it and shows the same marker state
        // when its detail is opened, without selecting a neighbour.
        let seed = BriefingRosterSeed(bootId: ScreenFixture.boot,
                                      paneId: ScreenFixture.thirdPane.id)
        let seeded = BriefingRosterScreen.seeded(BriefingVisit<BriefingRosterKey?>(), seed: seed,
                                                 in: view, generation: generation, at: now)
        XCTAssertEqual(seeded.chosen?.selection.key, try key(finished))
        XCTAssertEqual(BriefingRosterScreen.reviewOffer(for: seeded, in: view,
                                                        generation: generation, at: now,
                                                        reviewed: reviewed), .marked(try key(finished)))
    }

    func testAnOldOrChangedSelectionOffersNoReviewOrTerminal() throws {
        let finished = observation(pane: ScreenFixture.thirdPane.id, status: "done")
        let finishedKey = try key(finished)
        let view = projection(observations: [finished])
        let chosen = visit(choosing: finishedKey, in: view)
        func review(_ other: MobileView?, generation otherGeneration: UUID? = nil) -> BriefingReviewOffer {
            BriefingRosterScreen.reviewOffer(for: chosen, in: other,
                                             generation: otherGeneration ?? generation,
                                             at: now, reviewed: { _ in false })
        }

        // Another connection, another daemon boot, a retained report, no
        // projection, a removed row and a duplicated row each offer no local
        // review action and move no marker.
        XCTAssertEqual(review(view, generation: UUID()), .none)
        let rebooted = projection(observations: [
            observation(pane: ScreenFixture.thirdPane.id, status: "done",
                        boot: ScreenFixture.rebooted)
        ], boot: ScreenFixture.rebooted)
        XCTAssertEqual(review(rebooted), .none)
        let retained = projection(observations: [
            observation(pane: ScreenFixture.thirdPane.id, status: "done", reading: .offline)
        ], disconnected: true)
        XCTAssertEqual(review(retained), .none)
        // A marker already on the row stays stated when the report is
        // retained; it is not moved and no action is offered.
        XCTAssertEqual(BriefingRosterScreen.reviewOffer(for: chosen, in: retained,
                                                        generation: generation, at: now,
                                                        reviewed: { $0 == finishedKey }),
                       .marked(finishedKey))
        XCTAssertEqual(review(nil), .none)
        let removed = projection(observations: [
            observation(pane: ScreenFixture.firstPane.id, status: "done")
        ])
        XCTAssertEqual(review(removed), .none)
        let duplicated = projection(observations: [finished, finished])
        XCTAssertEqual(review(duplicated), .none)

        // The Terminal refusal states what changed, and a row that is not
        // finished work stays readable without offering the review marker.
        guard case let .unavailable(reason) = offer(chosen, in: retained) else {
            return XCTFail("a retained report offers no Terminal")
        }
        XCTAssertEqual(reason, .offline)
        let waiting = observation(pane: ScreenFixture.firstPane.id, status: "blocked")
        let waitingView = projection(observations: [waiting])
        let waitingVisit = visit(choosing: try key(waiting), in: waitingView)
        XCTAssertNotNil(waitingVisit.detail(in: waitingView, generation: generation, at: now))
        XCTAssertEqual(BriefingRosterScreen.reviewOffer(for: waitingVisit, in: waitingView,
                                                        generation: generation, at: now,
                                                        reviewed: { _ in false }), .none)
    }

    func testTheTerminalStillOpensTheChosenRowsExactPane() throws {
        let finished = observation(pane: ScreenFixture.thirdPane.id, status: "done")
        let view = projection(observations: [finished])
        let chosen = visit(choosing: try key(finished), in: view)
        guard case let .terminal(route, item) = offer(chosen, in: view) else {
            return XCTFail("the finished row's Terminal opens its verified pane")
        }
        XCTAssertEqual(route.pane, GoToPane(workspace: ScreenFixture.workspace,
                                            tab: ScreenFixture.secondTab,
                                            pane: ScreenFixture.thirdPane))
        XCTAssertEqual(route.selection.key, try key(finished))
        XCTAssertEqual(item.id, try key(finished))
        XCTAssertEqual(item.status, .finished)
        // Offering it focused, resized or wrote nothing.
        XCTAssertNil(view.focusedPane)
        XCTAssertNil(view.inputTarget)
        XCTAssertFalse(view.goToPending)
    }

    func testTheRowTerminalShortcutOpensTheExactPaneForTheSelectedKey() throws {
        // The roster's Terminal shortcut runs the same activation the pinned
        // Terminal button does: one action opens the exact verified pane of the
        // row chosen by its stable key, and two same-named rows stay apart.
        let blocked = observation(pane: ScreenFixture.firstPane.id, status: "blocked")
        let working = observation(pane: ScreenFixture.secondPane.id, status: "working")
        let view = projection(observations: [blocked, working])
        let blockedKey = try key(blocked)
        let workingKey = try key(working)

        XCTAssertEqual(BriefingTerminalShortcut.key, .return)
        XCTAssertEqual(BriefingTerminalShortcut.modifiers, .command)
        XCTAssertEqual(BriefingTerminalShortcut.keyCap, "⌘↩")
        XCTAssertEqual(BriefingTerminalShortcut.hint, "Command-Return opens the terminal.")

        for (selected, pane, tab) in [(workingKey, ScreenFixture.secondPane, ScreenFixture.firstTab),
                                      (blockedKey, ScreenFixture.firstPane, ScreenFixture.firstTab)] {
            let activation = BriefingTerminalShortcut.activation(
                for: offer(visit(choosing: selected, in: view), in: view))
            var opened: [BriefingRoute<BriefingRosterKey?>] = []
            let route = BriefingTerminalShortcut.run(activation) { opened.append($0) }
            XCTAssertEqual(opened.count, 1)
            XCTAssertEqual(route?.selection.key, selected)
            XCTAssertEqual(route?.pane, GoToPane(workspace: ScreenFixture.workspace,
                                                 tab: tab, pane: pane))
        }
        // Activating the shortcut focused, resized, attached and wrote nothing.
        XCTAssertNil(view.focusedPane)
        XCTAssertNil(view.inputTarget)
        XCTAssertFalse(view.goToPending)
        // With no row chosen the shortcut has nothing to open or explain.
        var none = 0
        let empty = BriefingTerminalShortcut.activation(
            for: offer(BriefingVisit<BriefingRosterKey?>(), in: view))
        guard case .nothing = empty else { return XCTFail("no chosen row has no shortcut") }
        XCTAssertNil(BriefingTerminalShortcut.run(empty) { _ in none += 1 })
        XCTAssertEqual(none, 0)
    }

    func testTheRowTerminalShortcutStaysInBriefingWhenThePaneIsMissingOrStale() throws {
        // Every refusal keeps the person in Briefing: the shortcut calls no
        // open callback and carries the existing refusal wording.
        let blocked = observation(pane: ScreenFixture.firstPane.id)
        let view = projection(observations: [blocked])
        let chosen = visit(choosing: try key(blocked), in: view)
        let otherHost = "[\"fixture-pilot\",\"fixture-host-box\",22,\"fixture-session-default\",\"SHA256:fixture-pin-box\"]"
        let elsewhere = observation(host: otherHost, pane: ScreenFixture.firstPane.id)
        let cases: [(MobileView?, UUID, BriefingRouteRefusal)] = [
            (view, UUID(), .otherGeneration),
            (projection(observations: [elsewhere]), generation, .otherHost),
            (projection(observations: [blocked], boot: ScreenFixture.rebooted), generation, .otherBoot),
            (projection(observations: [blocked], disconnected: true), generation, .offline),
            (projection(observations: []), generation, .noReading),
            (projection(observations: [blocked, blocked]), generation, .duplicate),
            (projection(panes: [ScreenFixture.secondPane], observations: [blocked]), generation,
             .unplacedPane),
            (nil, generation, .offline)
        ]
        for (other, otherGeneration, expected) in cases {
            let activation = BriefingTerminalShortcut.activation(
                for: offer(chosen, in: other, generation: otherGeneration))
            guard case let .stay(reason) = activation else {
                return XCTFail("\(expected) stays in Briefing")
            }
            XCTAssertEqual(reason, expected)
            XCTAssertEqual(reason.statement, expected.statement)
            XCTAssertFalse(reason.statement.isEmpty)
            var opens = 0
            XCTAssertNil(BriefingTerminalShortcut.run(activation) { _ in opens += 1 })
            XCTAssertEqual(opens, 0, "\(expected)")
        }
    }

    private func assertMissingAgent(_ body: @autoclosure () throws -> Void,
                                    file: StaticString = #filePath, line: UInt = #line) {
        XCTAssertThrowsError(try body(), file: file, line: line) { error in
            guard case ProfileError.missingAgent = error else {
                return XCTFail("expected missingAgent, got \(error)", file: file, line: line)
            }
        }
    }

    func testTheMarkPathRecordsOnlyOneFinishedRowAndRefusesAStaleSavedRow() throws {
        let suite = "spaceport.briefing.mark.\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        addTeardownBlock { defaults.removePersistentDomain(forName: suite) }
        let store = ProfileStore(defaults: defaults)
        let profile = try HostProfile.make(hostname: "briefing.fixture", port: "22",
                                           username: "pilot", session: "default")
        try store.save(profile)
        let start = Date(timeIntervalSince1970: 1_766_016_000)
        func savedAgent(pane: String, status: String, sequence: UInt64) -> SeenAgent {
            SeenAgent(bootId: ScreenFixture.boot, workspaceId: ScreenFixture.workspace.id,
                      tabId: ScreenFixture.firstTab.id, paneId: pane, name: "Mira",
                      status: status, location: "Briefing", stateChangeSeq: sequence)
        }
        func snapshot(_ agents: [SeenAgent], at date: Date) -> SessionStatusSnapshot {
            SessionStatusSnapshot(seenAt: date, blocked: 0, working: 0, hasIdle: true,
                                  location: [], agents: agents)
        }
        try store.recordSeen(profile: profile, snapshot: snapshot([
            savedAgent(pane: ScreenFixture.firstPane.id, status: "done", sequence: 1),
            savedAgent(pane: ScreenFixture.secondPane.id, status: "done", sequence: 1)
        ], at: start))

        let firstLive = observation(pane: ScreenFixture.firstPane.id, status: "done")
        let firstKey = try key(firstLive)
        try store.markBriefingReviewed(firstKey, on: profile, live: firstLive)
        // Only the one finished row the tap named carries the saved marker.
        let marked = try store.catalog().observedAgents
        XCTAssertEqual(marked.first { $0.agent.paneId == ScreenFixture.firstPane.id }?
            .agent.marks?.settled, true)
        XCTAssertNil(marked.first { $0.agent.paneId == ScreenFixture.secondPane.id }?
            .agent.marks?.settled)

        // The live reading moved off finished work: refuse and write nothing.
        let secondLive = observation(pane: ScreenFixture.secondPane.id, status: "done")
        let secondKey = try key(secondLive)
        assertMissingAgent(try store.markBriefingReviewed(
            secondKey, on: profile,
            live: observation(pane: ScreenFixture.secondPane.id, status: "working")))
        XCTAssertNil(try store.catalog().observedAgents.first {
            $0.agent.paneId == ScreenFixture.secondPane.id
        }?.agent.marks?.settled)

        // The saved snapshot moved off finished work while the live reading is
        // still done: refuse instead of writing nothing silently.
        try store.recordSeen(profile: profile, snapshot: snapshot([
            savedAgent(pane: ScreenFixture.firstPane.id, status: "done", sequence: 1),
            savedAgent(pane: ScreenFixture.secondPane.id, status: "working", sequence: 2)
        ], at: start.addingTimeInterval(60)))
        let liveSecondDone = MobileAgentObservation(
            host: ScreenFixture.host, bootId: ScreenFixture.boot,
            paneId: ScreenFixture.secondPane.id, stateChangeSeq: 2, revision: 7,
            status: "done", reading: .reported, coverage: .none,
            observedAtMs: ScreenFixture.observedAt, lastSeenMs: ScreenFixture.observedAt)
        assertMissingAgent(try store.markBriefingReviewed(secondKey, on: profile,
                                                         live: liveSecondDone))
        XCTAssertNil(try store.catalog().observedAgents.first {
            $0.agent.paneId == ScreenFixture.secondPane.id
        }?.agent.marks?.settled)

        // A changed daemon state sequence or a missing saved row also fails
        // closed, and the already-reviewed row keeps its marker.
        let changedSequence = MobileAgentObservation(
            host: ScreenFixture.host, bootId: ScreenFixture.boot,
            paneId: ScreenFixture.firstPane.id, stateChangeSeq: 2, revision: 7,
            status: "done", reading: .reported, coverage: .none,
            observedAtMs: ScreenFixture.observedAt, lastSeenMs: ScreenFixture.observedAt)
        assertMissingAgent(try store.markBriefingReviewed(firstKey, on: profile,
                                                         live: changedSequence))
        let missingLive = observation(pane: "fixture-pane-missing", status: "done")
        assertMissingAgent(try store.markBriefingReviewed(try key(missingLive), on: profile,
                                                         live: missingLive))
        XCTAssertEqual(try store.catalog().observedAgents.first {
            $0.agent.paneId == ScreenFixture.firstPane.id
        }?.agent.marks?.settled, true)
    }

    func testTheInSessionReloadAdoptsOnlyAnUnchangedHostAndProfiles() {
        let host = SavedHost(id: UUID(),
                             address: SSHAddress(hostname: "briefing.fixture", port: 22,
                                                 username: "pilot"),
                             login: .phoneKey)
        let session = SavedSession(id: UUID(), hostID: host.id, name: "default")
        var current = HostCatalog()
        current.hosts = [host]
        current.sessions = [session]
        var observed = current
        observed.sessions[0].lastStatus = SessionStatusSnapshot(
            seenAt: Date(timeIntervalSince1970: 1_766_016_000), blocked: 0, working: 0,
            hasIdle: true, location: [], agents: [])
        XCTAssertTrue(CatalogReload.adoptsWhileInSession(observed, over: current))
        var retagged = current
        retagged.hosts[0].tags = ["review"]
        XCTAssertFalse(CatalogReload.adoptsWhileInSession(retagged, over: current))
        var renamed = current
        renamed.sessions[0].name = "other"
        XCTAssertFalse(CatalogReload.adoptsWhileInSession(renamed, over: current))
    }

    func testAReturnToBriefingPutsBackTheSameRowItsDetailAndItsReadingPosition() throws {
        let first = observation(pane: ScreenFixture.firstPane.id, status: "blocked")
        let second = observation(pane: ScreenFixture.secondPane.id, status: "working")
        let firstKey = try key(first)
        let secondKey = try key(second)
        let after = projection(panes: [ScreenFixture.secondPane, ScreenFixture.firstPane,
                                       ScreenFixture.thirdPane],
                               observations: [second, first])
        let record = BriefingReturn(generation: generation, selection: secondKey,
                                    anchor: firstKey, detail: true)
        let restored = record.restore(in: after, generation: generation)
        let next = BriefingRosterScreen.returned(BriefingVisit<BriefingRosterKey?>(),
                                                 to: restored, in: after, generation: generation,
                                                 anchor: nil, detail: false)
        // The row in the visit is the one that was left, not its same-named
        // neighbour, and the detail and reading position come back with it.
        XCTAssertEqual(next.visit.chosen?.selection.key, secondKey)
        XCTAssertEqual(next.anchor, firstKey)
        XCTAssertTrue(next.detail)
        XCTAssertEqual(next.visit.detail(in: after, generation: generation, at: now)?.key, secondKey)
        // The returned row's Terminal is its own verified pane and nothing is
        // opened, focused or sent by the return itself.
        guard case let .terminal(route, item) = offer(next.visit, in: after) else {
            return XCTFail("the returned row offers its Terminal")
        }
        XCTAssertEqual(route.selection.key, secondKey)
        XCTAssertEqual(route.pane.pane.id, ScreenFixture.secondPane.id)
        XCTAssertEqual(item.id, secondKey)
        XCTAssertNil(after.focusedPane)
        XCTAssertNil(after.inputTarget)
        XCTAssertFalse(after.goToPending)
        // The existing return entry's seed does not move a restored visit to the
        // row that was tapped.
        let seed = BriefingRosterSeed(bootId: ScreenFixture.boot, paneId: ScreenFixture.firstPane.id)
        let seeded = BriefingRosterScreen.seeded(next.visit, seed: seed, in: after,
                                                 generation: generation, at: now)
        XCTAssertEqual(seeded.chosen?.selection.key, secondKey)
    }

    func testAReturnOnAnotherGenerationOrBootLeavesTheEntryToItsSeed() throws {
        let first = observation(pane: ScreenFixture.firstPane.id)
        let second = observation(pane: ScreenFixture.secondPane.id)
        let view = projection(observations: [first, second])
        let firstKey = try key(first)
        let secondKey = try key(second)
        let record = BriefingReturn(generation: generation, selection: secondKey,
                                    anchor: firstKey, detail: true, draft: secondKey)
        let nothing = BriefingReturn.Restored(selection: nil, anchor: nil, detail: false,
                                              draft: nil)
        // Another connection generation or a restarted daemon keeps nothing, so no
        // row, detail, reading position or sendable draft target is inherited.
        let other = UUID()
        let stale = record.restore(in: view, generation: other)
        XCTAssertEqual(stale, nothing)
        let next = BriefingRosterScreen.returned(BriefingVisit<BriefingRosterKey?>(), to: stale,
                                                 in: view, generation: other, anchor: nil,
                                                 detail: false)
        XCTAssertNil(next.visit.chosen)
        XCTAssertNil(next.anchor)
        XCTAssertFalse(next.detail)
        // The existing entry still selects the row a person tapped, by its stable key.
        let seed = BriefingRosterSeed(bootId: ScreenFixture.boot, paneId: ScreenFixture.firstPane.id)
        let seeded = BriefingRosterScreen.seeded(next.visit, seed: seed, in: view,
                                                 generation: other, at: now)
        XCTAssertEqual(seeded.chosen?.selection.key, firstKey)
        // A rebooted daemon restores nothing either, and a seed from the old boot
        // selects no row in the rebooted reading.
        let rebooted = projection(observations: [observation(pane: ScreenFixture.firstPane.id,
                                                             boot: ScreenFixture.rebooted),
                                                 observation(pane: ScreenFixture.secondPane.id,
                                                             boot: ScreenFixture.rebooted)],
                                  boot: ScreenFixture.rebooted)
        XCTAssertEqual(record.restore(in: rebooted, generation: generation), nothing)
        let rebootedSeed = BriefingRosterScreen.seeded(
            BriefingVisit<BriefingRosterKey?>(), seed: seed, in: rebooted,
            generation: generation, at: now)
        XCTAssertNil(rebootedSeed.chosen,
                     "a seed from the old boot selects no row in the rebooted reading")
    }
}
