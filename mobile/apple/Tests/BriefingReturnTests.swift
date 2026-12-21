// ABOUTME: Checks the Briefing visit left for the Terminal and what the return restores.
// ABOUTME: Two same-named rows round-trip by stable key; another generation or boot keeps nothing.
import XCTest
@testable import SpaceportMobile

/// The invented connection, boot and panes these cases publish. Every id is
/// synthetic: no host was dialled, no daemon answered and no terminal was read
/// for this file.
private enum ReturnFixture {
    static let host = "[\"fixture-pilot\",\"fixture-host-laptop\",22,\"fixture-session-default\",\"SHA256:fixture-pin-laptop\"]"
    static let otherHost = "[\"fixture-pilot\",\"fixture-host-box\",22,\"fixture-session-default\",\"SHA256:fixture-pin-box\"]"
    static let boot = "fixture-boot-a"
    static let rebooted = "fixture-boot-b"
    static let observedAt: UInt64 = 1_766_016_000_000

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

final class BriefingReturnTests: XCTestCase {
    /// The generation of the connection whose projection is under test.
    private let generation = UUID()

    /// The clock these cases ask the detail about, ninety seconds after the reading.
    private var now: UInt64 { ReturnFixture.observedAt + 90_000 }

    /// One published reading of an invented session.
    private func observation(host: String = ReturnFixture.host, boot: String = ReturnFixture.boot,
                             pane: String = ReturnFixture.firstPane.id,
                             status: String = "blocked",
                             reading: MobileReading = .reported) -> MobileAgentObservation {
        MobileAgentObservation(host: host, bootId: boot, paneId: pane, stateChangeSeq: 9,
                               revision: 7, status: status, reading: reading,
                               coverage: MobileCoverage.none,
                               observedAtMs: ReturnFixture.observedAt,
                               lastSeenMs: ReturnFixture.observedAt)
    }

    /// One projection publishing these listings and placement.
    private func projection(panes: [MobilePane]? = nil,
                            observations: [MobileAgentObservation],
                            boot: String = ReturnFixture.boot,
                            disconnected: Bool = false,
                            observedAtMs: UInt64? = ReturnFixture.observedAt) -> MobileView {
        MobileView(version: 8, bootId: boot, workspaces: [ReturnFixture.workspace],
                   tabs: [ReturnFixture.firstTab, ReturnFixture.secondTab],
                   panes: panes ?? [ReturnFixture.firstPane, ReturnFixture.secondPane,
                                    ReturnFixture.thirdPane],
                   paneMap: nil, focusedWorkspace: nil, focusedTab: nil, focusedPane: nil,
                   terminal: nil, inputTarget: nil, error: nil, disconnected: disconnected,
                   hostChallenge: nil, goToPending: false, goToArrival: nil,
                   rosterObservedAtMs: observedAtMs, observations: observations)
    }

    /// The key one published reading names.
    private func key(_ observation: MobileAgentObservation) throws -> BriefingRosterKey {
        try XCTUnwrap(BriefingRosterKey(observation))
    }

    /// The live input target for one pane of the fixture boot.
    private func target(pane: String, boot: String = ReturnFixture.boot,
                        connection: UInt64 = 1, popup: String? = nil) -> InputTarget {
        InputTarget(connection: connection, bootId: boot, paneId: pane, popupId: popup,
                    inputEpoch: 5)
    }

    /// One unsent draft addressed to `target` with `text`.
    private func draft(for target: InputTarget, text: String = "ship the release notes") -> TerminalDraft {
        var draft = TerminalDraft()
        draft.open(at: DraftDestination(target: target, workspaces: [], tabs: [], panes: []))
        draft.text = text
        return draft
    }

    /// The visit left for the Terminal with the chosen row `selection`, the roster
    /// reading position `anchor` and whether the compact detail was showing.
    private func left(_ selection: BriefingRosterKey, anchor: BriefingRosterKey?,
                      detail: Bool = true, generation: UUID? = nil) -> BriefingReturn {
        BriefingReturn(generation: generation ?? self.generation, selection: selection,
                       anchor: anchor, detail: detail)
    }

    /// The ready route one restored visit resolves to in `view`, or a failure when
    /// the visit gives none.
    private func route(_ restored: BriefingReturn.Restored, in view: MobileView,
                       generation: UUID? = nil, file: StaticString = #filePath,
                       line: UInt = #line) -> BriefingRoute<BriefingRosterKey?>? {
        var visit = BriefingVisit<BriefingRosterKey?>()
        guard let selection = restored.selection,
              visit.choose(selection, in: view, generation: generation ?? self.generation,
                           drawnIn: generation ?? self.generation,
                           from: restored.anchor) != nil else {
            XCTFail("the returned selection recorded no visit", file: file, line: line)
            return nil
        }
        guard case let .ready(route) = visit.route(in: view, generation: generation ?? self.generation) else {
            XCTFail("the returned selection verified no route", file: file, line: line)
            return nil
        }
        return route
    }

    func testAnUnchangedVisitComesBackWithItsRowPositionDetailAndDraft() throws {
        let first = observation(pane: ReturnFixture.firstPane.id, status: "blocked")
        let second = observation(pane: ReturnFixture.secondPane.id, status: "working")
        let firstKey = try key(first)
        let secondKey = try key(second)
        let before = projection(observations: [first, second])
        let target = target(pane: ReturnFixture.secondPane.id)
        let record = left(secondKey, anchor: firstKey)
            .notingDraft(draft(for: target), in: before)
        XCTAssertEqual(record.draft, secondKey, "the unsent text names the visit's own pane")

        // The roster moved on while the person was in the Terminal: a status
        // changed, a row reordered and a pane was listed first.
        let after = projection(panes: [ReturnFixture.secondPane, ReturnFixture.firstPane,
                                       ReturnFixture.thirdPane],
                               observations: [first, second])
        let restored = record.restore(in: after, generation: generation)
        XCTAssertEqual(restored.selection, secondKey)
        XCTAssertEqual(restored.anchor, firstKey)
        XCTAssertTrue(restored.detail)
        XCTAssertEqual(restored.draft, secondKey)

        // The same-named neighbour is not selected in the chosen row's place, and
        // its Terminal is the exact verified pane through the existing walk.
        let returned = try XCTUnwrap(route(restored, in: after))
        XCTAssertEqual(returned.selection.key, secondKey)
        XCTAssertEqual(returned.pane.pane.id, ReturnFixture.secondPane.id)
        XCTAssertEqual(returned.pane.tab.id, ReturnFixture.firstTab.id)
        XCTAssertEqual(returned.pane.workspace.id, ReturnFixture.workspace.id)
        XCTAssertEqual(returned.anchor, firstKey)
        // Returning reads nothing and moves no focus or input authorization.
        XCTAssertNil(after.focusedPane)
        XCTAssertNil(after.inputTarget)
        XCTAssertFalse(after.goToPending)

        // The record holds only the conversation's key; the text stayed with the
        // connection's draft and is sendable only to the same live target.
        var kept = draft(for: target)
        XCTAssertEqual(kept.text, "ship the release notes")
        XCTAssertTrue(kept.canSend(to: target))
        kept.open(at: DraftDestination(target: target, workspaces: [], tabs: [], panes: []))
        XCTAssertEqual(kept.text, "ship the release notes")
    }

    func testTwoSameNamedRowsRoundTripToTheirOwnRowAndPane() throws {
        let first = observation(pane: ReturnFixture.firstPane.id, status: "blocked")
        let second = observation(pane: ReturnFixture.secondPane.id, status: "working")
        let firstKey = try key(first)
        let secondKey = try key(second)
        let before = projection(observations: [first, second])
        let after = projection(panes: [ReturnFixture.secondPane, ReturnFixture.firstPane,
                                       ReturnFixture.thirdPane],
                               observations: [second, first])

        // Both same-named Mira rows round-trip to their own key, reading position
        // and pane, with their own unsent draft.
        for (chosen, chosenPane, otherPane, anchor) in [
            (firstKey, ReturnFixture.firstPane.id, ReturnFixture.secondPane.id, secondKey),
            (secondKey, ReturnFixture.secondPane.id, ReturnFixture.firstPane.id, firstKey)
        ] {
            let target = target(pane: chosenPane)
            let record = left(chosen, anchor: anchor)
                .notingDraft(draft(for: target), in: before)
            let restored = record.restore(in: after, generation: generation)
            XCTAssertEqual(restored.selection, chosen)
            XCTAssertEqual(restored.anchor, anchor)
            XCTAssertEqual(restored.draft, chosen)
            let route = try XCTUnwrap(route(restored, in: after))
            XCTAssertEqual(route.selection.key, chosen)
            XCTAssertEqual(route.pane.pane.id, chosenPane)
            XCTAssertNotEqual(route.selection.key, anchor)
            XCTAssertNotEqual(route.pane.pane.id, otherPane)
            XCTAssertTrue(draft(for: target).canSend(to: target))
        }
    }

    func testAnotherConnectionGenerationKeepsNothingAndTheDraftIsNotSendable() throws {
        let second = observation(pane: ReturnFixture.secondPane.id, status: "working")
        let view = projection(observations: [observation(pane: ReturnFixture.firstPane.id), second])
        let selection = try key(second)
        let anchor = try key(observation(pane: ReturnFixture.firstPane.id))
        let live = target(pane: ReturnFixture.secondPane.id, connection: 1)
        let unsent = draft(for: live)
        let record = left(selection, anchor: anchor).notingDraft(unsent, in: view)
        // The same generation keeps the visit and the draft target.
        let kept = record.restore(in: view, generation: generation)
        XCTAssertEqual(kept.selection, selection)
        XCTAssertEqual(kept.draft, selection)
        XCTAssertTrue(unsent.canSend(to: live))

        // Another connection generation keeps nothing at all: no selection, no
        // position, no detail and no draft target.
        let other = UUID()
        XCTAssertEqual(record.restore(in: view, generation: other),
                       BriefingReturn.Restored(selection: nil, anchor: nil, detail: false, draft: nil))
        // The connection's draft still holds its text but cannot send to the new
        // connection's target, nor to the pane id reused by another daemon boot.
        let resumed = target(pane: ReturnFixture.secondPane.id, connection: 2)
        let rebooted = target(pane: ReturnFixture.secondPane.id, boot: ReturnFixture.rebooted)
        XCTAssertFalse(unsent.canSend(to: resumed))
        XCTAssertFalse(unsent.canSend(to: rebooted))
        XCTAssertEqual(unsent.text, "ship the release notes")
    }

    func testAnotherBootHostOrMissingRowKeepsOnlyThePartsTheReadingStillNames() throws {
        let first = observation(pane: ReturnFixture.firstPane.id)
        let second = observation(pane: ReturnFixture.secondPane.id)
        let selection = try key(second)
        let anchor = try key(first)
        let record = left(selection, anchor: anchor).notingDraft(draft(for: target(pane: second.paneId)),
                                                                 in: projection(observations: [first, second]))
        let nothing = BriefingReturn.Restored(selection: nil, anchor: nil, detail: false, draft: nil)

        // A restarted daemon lists the same pane id in another boot.
        let rebooted = projection(observations: [observation(boot: ReturnFixture.rebooted,
                                                             pane: first.paneId),
                                                 observation(boot: ReturnFixture.rebooted,
                                                             pane: second.paneId)],
                                  boot: ReturnFixture.rebooted)
        XCTAssertEqual(record.restore(in: rebooted, generation: generation), nothing)
        // Another saved connection lists the same place.
        let elsewhere = projection(observations: [observation(host: ReturnFixture.otherHost,
                                                              pane: first.paneId),
                                                  observation(host: ReturnFixture.otherHost,
                                                              pane: second.paneId)])
        XCTAssertEqual(record.restore(in: elsewhere, generation: generation), nothing)
        // The chosen place is listed twice, so neither listing is chosen for it;
        // the reading position still names its own row and comes back alone.
        let duplicated = projection(observations: [first, second, second])
        let ambiguous = record.restore(in: duplicated, generation: generation)
        XCTAssertNil(ambiguous.selection)
        XCTAssertFalse(ambiguous.detail)
        XCTAssertNil(ambiguous.draft)
        XCTAssertEqual(ambiguous.anchor, anchor)
        // The chosen session is gone from the reading; only the reading position
        // it still names comes back, never a substitute row.
        let movedOn = projection(observations: [first])
        let gone = record.restore(in: movedOn, generation: generation)
        XCTAssertNil(gone.selection)
        XCTAssertFalse(gone.detail)
        XCTAssertNil(gone.draft)
        XCTAssertEqual(gone.anchor, anchor)
        // No roster reading was taken yet.
        let unread = projection(observations: [first, second], observedAtMs: nil)
        XCTAssertEqual(record.restore(in: unread, generation: generation), nothing)
        let blank = projection(observations: [first, second], observedAtMs: 0)
        XCTAssertEqual(record.restore(in: blank, generation: generation), nothing)
        // No projection in hand keeps nothing either.
        XCTAssertEqual(record.restore(in: nil, generation: generation), nothing)

        // A retained report still names its session, so the returned row and its
        // detail come back while the Terminal stays refused and the draft cannot send.
        let ended = projection(observations: [first, observation(pane: second.paneId,
                                                                 reading: .offline)],
                               disconnected: true)
        let retained = record.restore(in: ended, generation: generation)
        XCTAssertEqual(retained.selection, selection)
        XCTAssertEqual(retained.anchor, anchor)
        XCTAssertTrue(retained.detail)
        XCTAssertEqual(retained.draft, selection)
        var visit = BriefingVisit<BriefingRosterKey?>()
        XCTAssertNotNil(visit.choose(selection, in: ended, generation: generation,
                                     drawnIn: generation, from: retained.anchor))
        XCTAssertEqual(visit.detail(in: ended, generation: generation, at: now)?.key, selection)
        guard case let .refused(reason) = visit.route(in: ended, generation: generation) else {
            return XCTFail("an ended connection refuses the Terminal")
        }
        XCTAssertEqual(reason, .offline)
        XCTAssertFalse(draft(for: target(pane: second.paneId)).canSend(to: ended.inputTarget))
    }

    func testTheDraftIsNamedOnlyForTheVisitsOwnPaneAndBoot() throws {
        let first = observation(pane: ReturnFixture.firstPane.id)
        let second = observation(pane: ReturnFixture.secondPane.id)
        let view = projection(observations: [first, second])
        let selection = try key(second)
        let record = left(selection, anchor: try key(first))
        XCTAssertNil(record.draft)

        // Another pane, a popup, another boot and an empty draft name nothing.
        XCTAssertNil(record.notingDraft(draft(for: target(pane: ReturnFixture.firstPane.id)),
                                        in: view).draft)
        XCTAssertNil(record.notingDraft(draft(for: target(pane: ReturnFixture.secondPane.id,
                                                          popup: "prompt")), in: view).draft)
        XCTAssertNil(record.notingDraft(draft(for: target(pane: ReturnFixture.secondPane.id,
                                                          boot: ReturnFixture.rebooted)),
                                        in: view).draft)
        XCTAssertNil(record.notingDraft(draft(for: target(pane: ReturnFixture.secondPane.id),
                                              text: ""), in: view).draft)
        // The visit's own pane in the boot it was read in is named.
        XCTAssertEqual(record.notingDraft(draft(for: target(pane: ReturnFixture.secondPane.id)),
                                          in: view).draft, selection)
    }

    func testAReturnIsAnsweredOnceAndALaterLeaveReplacesTheEarlierVisit() throws {
        let first = try key(observation(pane: ReturnFixture.firstPane.id))
        let second = try key(observation(pane: ReturnFixture.secondPane.id))
        let firstVisit = left(first, anchor: first)
        let secondVisit = left(second, anchor: first)
        var path = BriefingReturnPath()
        XCTAssertNil(path.pending)
        XCTAssertNil(path.take(), "a return never guesses a visit nobody left")
        path.leave(firstVisit)
        XCTAssertEqual(path.pending, firstVisit)
        // A later leave replaces the earlier visit; one terminal visit is open at a time.
        path.leave(secondVisit)
        XCTAssertEqual(path.take(), secondVisit)
        XCTAssertNil(path.pending, "the return spends the record")
        XCTAssertNil(path.take(), "a second return cannot offer the same visit again")
        path.leave(firstVisit)
        path.forget()
        XCTAssertNil(path.take(), "a Terminal that never opened leaves no visit to restore")
    }

    func testThePartsComeBackOnlyWithTheirOwnRow() throws {
        let first = observation(pane: ReturnFixture.firstPane.id)
        let second = observation(pane: ReturnFixture.secondPane.id)
        let selection = try key(second)
        let anchor = try key(first)
        let record = left(selection, anchor: anchor).notingDraft(draft(for: target(pane: second.paneId)),
                                                                 in: projection(observations: [first, second]))

        // The chosen row was replaced while the reading position stayed: only
        // the position returns, and the detail does not come back without its row.
        let replaced = record.restore(in: projection(observations: [first]),
                                      generation: generation)
        XCTAssertNil(replaced.selection)
        XCTAssertEqual(replaced.anchor, anchor)
        XCTAssertFalse(replaced.detail)
        XCTAssertNil(replaced.draft)

        // The reading position's row is gone while the chosen row stayed: the
        // selection, its detail and its draft come back, and the position is unset
        // rather than moved to whatever row now sits at the top.
        let moved = record.restore(in: projection(observations: [second]),
                                   generation: generation)
        XCTAssertEqual(moved.selection, selection)
        XCTAssertNil(moved.anchor)
        XCTAssertTrue(moved.detail)
        XCTAssertEqual(moved.draft, selection)
    }
}
