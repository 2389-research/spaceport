// ABOUTME: Checks the Briefing roster's words, ages and session-keyed rows.
// ABOUTME: Feeds invented readings only, so no connection, saved default or app launch is read.
import XCTest
@testable import SpaceportMobile

@MainActor
final class BriefingRosterViewTests: XCTestCase {
    /// The readings' own time, so every age this file states is a number it
    /// chooses rather than one the machine's clock supplies.
    private let observedAt: UInt64 = 1_766_016_000_000

    /// The clock most cases ask their ages at: ninety seconds after the reading.
    private var now: UInt64 { observedAt + 90_000 }

    /// One invented reading of one invented session.
    private func observation(host: String = "fixture-connection-laptop",
                             boot: String = "fixture-boot-a",
                             pane: String,
                             status: String = "blocked",
                             sequence: UInt64 = 1,
                             reading: MobileReading = .reported,
                             lastSeen: UInt64? = nil) -> MobileAgentObservation {
        MobileAgentObservation(host: host, bootId: boot, paneId: pane, stateChangeSeq: sequence,
                               revision: 7, status: status, reading: reading, coverage: .none,
                               observedAtMs: observedAt, lastSeenMs: lastSeen ?? observedAt)
    }

    /// One projection publishing these readings, and nothing else.
    private func projection(_ observations: [MobileAgentObservation]) -> MobileView {
        MobileView(version: 8, bootId: "fixture-boot-a", workspaces: [], tabs: [], panes: [], paneMap: nil,
                   focusedWorkspace: nil, focusedTab: nil, focusedPane: nil, terminal: nil,
                   inputTarget: nil, error: nil, disconnected: false, hostChallenge: nil,
                   goToPending: false, goToArrival: nil, rosterObservedAtMs: observedAt,
                   observations: observations)
    }

    /// The drawn rows of `view` at `nowMs`, named by `name`.
    private func items(_ view: MobileView?, at nowMs: UInt64,
                       name: (BriefingRosterKey) -> String,
                       file: StaticString = #filePath, line: UInt = #line) -> [BriefingRosterItem] {
        guard case let .prepared(rows, _, _) = BriefingRosterRows(view, at: nowMs) else {
            XCTFail("the projection prepared no reading", file: file, line: line)
            return []
        }
        return BriefingRosterView.items(in: rows, name: name)
    }

    func testEachStatusKeepsItsOwnWordAndTheAppsDot() {
        typealias Case = (status: String, title: String, activity: PaneActivity?)
        let cases: [Case] = [
            ("blocked", "Waiting for you", .blocked),
            ("working", "Working", .working),
            ("done", "Finished for review", .idle),
            ("idle", "Idle", .idle),
            ("unknown", "Status unknown", nil)
        ]
        for one in cases {
            let status = BriefingRosterStatus(observation(pane: "fixture-pane-1", status: one.status))
            XCTAssertEqual(status.title, one.title, one.status)
            XCTAssertEqual(status.activity, one.activity, one.status)
        }
        // Finished work is never drawn as idle, even though the app's idle dot
        // is what draws it.
        XCTAssertNotEqual(BriefingRosterStatus.finished.title, BriefingRosterStatus.idle.title)
        // A daemon that named no status answered without one; it is not offline.
        XCTAssertEqual(BriefingRosterStatus(observation(pane: "fixture-pane-1", status: "")), .unknown)
    }

    func testARetainedReportIsNotReachableWhateverStatusItKept() {
        for kept in ["blocked", "working", "done", "idle", "unknown"] {
            let status = BriefingRosterStatus(observation(pane: "fixture-pane-1", status: kept,
                                                          reading: .offline))
            XCTAssertEqual(status, .offline, kept)
            XCTAssertEqual(status.title, "Not reachable", kept)
            XCTAssertNil(status.activity, kept)
        }
    }

    func testRowsKeepTheDaemonsOrderAndNameTheSessionEachRowIs() throws {
        let waiting = observation(pane: "fixture-pane-1", status: "blocked", sequence: 4)
        let finished = observation(pane: "fixture-pane-2", status: "done", sequence: 2)
        let keys = try [waiting, finished].map { try XCTUnwrap(BriefingRosterKey($0)) }
        var named: [BriefingRosterKey] = []
        let rows = items(projection([waiting, finished]), at: now, name: { key in
            named.append(key)
            return key.paneId == "fixture-pane-1" ? "Mira" : "Ellis"
        })
        XCTAssertEqual(rows.map(\.id), keys)
        XCTAssertEqual(rows.map(\.name), ["Mira", "Ellis"])
        XCTAssertEqual(rows.map(\.status), [.waiting, .finished])
        // The caller's name is asked for the row's own session, in the order the
        // daemon listed them.
        XCTAssertEqual(named, keys)
    }

    func testAReorderedReadingDrawsTheSameSessionAsTheSameRow() {
        let first = observation(pane: "fixture-pane-1", status: "blocked", sequence: 3)
        let second = observation(pane: "fixture-pane-2", status: "working", sequence: 2)
        func name(_ key: BriefingRosterKey) -> String {
            key.paneId == "fixture-pane-1" ? "Mira" : "Ellis"
        }
        let before = items(projection([first, second]), at: now, name: name)
        let after = items(projection([second, first]), at: now, name: name)
        XCTAssertEqual(before.map(\.id), Array(after.map(\.id).reversed()))
        for row in after {
            XCTAssertEqual(before.first { $0.id == row.id }?.name, row.name, row.name)
            XCTAssertEqual(before.first { $0.id == row.id }?.status, row.status, row.name)
        }
    }

    func testTheSamePaneIdInAnotherBootIsAnotherRow() {
        let earlier = observation(boot: "fixture-boot-a", pane: "fixture-pane-1")
        let later = observation(boot: "fixture-boot-b", pane: "fixture-pane-1", status: "working")
        let rows = items(projection([earlier, later]), at: now, name: {
            $0.bootId == "fixture-boot-a" ? "Mira" : "Pilot"
        })
        XCTAssertEqual(rows.map(\.name), ["Mira", "Pilot"])
        XCTAssertEqual(Set(rows.map(\.id)).count, 2)
    }

    func testAnUnnamedSessionIsNeverShownOrAnnouncedAsItsKey() throws {
        let one = observation(pane: "fixture-pane-7")
        let key = try XCTUnwrap(BriefingRosterKey(one))
        let row = try XCTUnwrap(items(projection([one]), at: now, name: { _ in "" }).first)
        XCTAssertEqual(row.name, BriefingRosterView.unnamedText)
        for hidden in [key.host, key.bootId, key.paneId] {
            XCTAssertFalse(hidden.isEmpty)
            XCTAssertFalse(row.name.contains(hidden))
            XCTAssertFalse(row.spoken.contains(hidden))
        }
    }

    func testAnAgeIsTheCallersClockAndAnEarlierClockStatesNone() {
        let read = observation(pane: "fixture-pane-1")
        let row = items(projection([read]), at: now, name: { _ in "Mira" }).first
        XCTAssertEqual(row?.age, "1m")
        XCTAssertEqual(row?.spoken, "Mira, Waiting for you, last seen 1m ago")
        // A clock that stepped back cannot support an age, and `0` would claim
        // the report was read just now.
        let steppedBack = items(projection([read]), at: observedAt - 1, name: { _ in "Mira" }).first
        XCTAssertNil(steppedBack?.age)
        XCTAssertEqual(steppedBack?.spoken, "Mira, Waiting for you, last seen at an unknown time")
        // The same compact words the app's own agent rows use.
        XCTAssertNil(BriefingRosterView.ageText(nil))
        XCTAssertEqual(BriefingRosterView.ageText(59_000), "<1m")
        XCTAssertEqual(BriefingRosterView.ageText(3_600_000), "1h")
    }

    func testEveryReadingStatesWhatItCouldNotDraw() {
        XCTAssertEqual(BriefingRosterView.unreadText, "Reading the agents in this session…")
        XCTAssertEqual(BriefingRosterView.emptyText, "No agents are running in this session.")
        XCTAssertEqual(BriefingRosterView.unidentifiedText(1), "One agent named no pane, so it has no row.")
        XCTAssertEqual(BriefingRosterView.unidentifiedText(2), "2 agents named no pane, so they have no rows.")
        XCTAssertEqual(BriefingRosterView.ambiguousText(1), "One agent is listed twice, so it has no row.")
        XCTAssertEqual(BriefingRosterView.ambiguousText(3), "3 agents are listed twice, so they have no rows.")
    }

    func testAReviewMarkerIsAnnouncedBesideTheRowsOwnWords() throws {
        let row = try XCTUnwrap(items(projection([observation(pane: "fixture-pane-1",
                                                             status: "done")]),
                                      at: now, name: { _ in "Mira" }).first)
        XCTAssertEqual(row.spoken, "Mira, Finished for review, last seen 1m ago")
        XCTAssertEqual(row.spoken(reviewed: false), row.spoken)
        XCTAssertEqual(BriefingRosterView.reviewedText, "Reviewed")
        XCTAssertEqual(row.spoken(reviewed: true),
                       "Mira, Finished for review, last seen 1m ago, Reviewed")
        // The marker names no key part and does not change the row's own words.
        let key = try XCTUnwrap(BriefingRosterKey(observation(pane: "fixture-pane-1",
                                                             status: "done")))
        for hidden in [key.host, key.bootId, key.paneId] {
            XCTAssertFalse(row.spoken(reviewed: true).contains(hidden))
        }
    }
}
