// ABOUTME: Checks the Briefing roster rows one projection prepares and the listings it refuses.
// ABOUTME: Pins the daemon's order, the no-reading/empty distinction and every age to one clock.
import XCTest
@testable import SpaceportMobile

/// The fixture at `mobile/rust/tests/fixtures/briefing-roster.json`, which the
/// Rust projection test and the other Apple roster tests read. Every host,
/// boot, pane, status and time in it is invented.
private struct BriefingRowsFixture: Decodable {
    let cases: [BriefingRowsCase]
}

private struct BriefingRowsCase: Decodable {
    let id: String
    let host: String?
    let boot: String
    let revision: UInt64
    let observedAtMs: UInt64
    let disconnected: Bool
    let agents: [BriefingRowsAgent]
    let expect: [BriefingRowsReading]
}

private struct BriefingRowsAgent: Decodable {
    let pane: String
    let status: String
    let stateChangeSeq: UInt64
}

private struct BriefingRowsReading: Decodable {
    let pane: String
    let status: String
    let stateChangeSeq: UInt64
    let revision: UInt64
    let reading: String
    let coverage: String
    let observedAtMs: UInt64
    let lastSeenMs: UInt64
}

final class BriefingRosterRowsTests: XCTestCase {
    /// The readings' own time, so every age this file states is a number it
    /// chooses rather than one the machine's clock supplies.
    private let observedAt: UInt64 = 1_766_016_000_000

    /// The clock most cases prepare rows against: ninety seconds after the
    /// readings they hold.
    private var now: UInt64 { observedAt + 90_000 }

    /// The generation of the connection whose projection is under test.
    private let generation = UUID()

    /// The published words each closed vocabulary maps to, so a renamed case
    /// fails here instead of reading as something else.
    private let readingByWord: [String: MobileReading] = ["reported": .reported, "offline": .offline]
    private let coverageByWord: [String: MobileCoverage] = ["none": MobileCoverage.none,
                                                           "retained": MobileCoverage.retained]

    /// One published reading of an invented session.
    private func observation(host: String = "fixture-connection-laptop",
                             boot: String = "fixture-boot-a",
                             pane: String,
                             status: String = "blocked",
                             sequence: UInt64 = 1,
                             revision: UInt64 = 7,
                             reading: MobileReading = .reported,
                             coverage: MobileCoverage = .none,
                             observedAt: UInt64? = nil,
                             lastSeen: UInt64? = nil) -> MobileAgentObservation {
        let observed = observedAt ?? self.observedAt
        return MobileAgentObservation(host: host, bootId: boot, paneId: pane,
                                      stateChangeSeq: sequence, revision: revision,
                                      status: status, reading: reading, coverage: coverage,
                                      observedAtMs: observed, lastSeenMs: lastSeen ?? observed)
    }

    /// One projection publishing these readings, and nothing else.
    private func projection(boot: String = "fixture-boot-a", disconnected: Bool = false,
                            observations: [MobileAgentObservation]) -> MobileView {
        MobileView(version: 8, bootId: boot, workspaces: [], tabs: [], panes: [], paneMap: nil,
                   focusedWorkspace: nil, focusedTab: nil, focusedPane: nil, terminal: nil,
                   inputTarget: nil, error: nil, disconnected: disconnected, hostChallenge: nil,
                   goToPending: false, goToArrival: nil, rosterObservedAtMs: observedAt,
                   observations: observations)
    }

    /// The rows `view` prepared at `nowMs`, failing rather than answering for a
    /// roster that claims no reading at all.
    private func prepared(_ view: MobileView?, at nowMs: UInt64)
        -> (rows: [BriefingRosterRow], unidentified: Int, ambiguous: Int) {
        guard case let .prepared(rows, unidentified, ambiguous) = BriefingRosterRows(view, at: nowMs) else {
            XCTFail("the projection prepared no reading")
            return ([], 0, 0)
        }
        return (rows, unidentified, ambiguous)
    }

    func testNoProjectionIsNotAProjectionThatListedNothing() {
        // An absent reading has not answered yet; a reading that listed no
        // session answered with an empty list. Drawing one as the other would
        // claim the daemon said something it did not.
        XCTAssertEqual(BriefingRosterRows(nil, at: now), .unread)
        var waiting = projection(observations: [])
        waiting.rosterObservedAtMs = nil
        XCTAssertEqual(BriefingRosterRows(waiting, at: now), .unread)
        waiting.rosterObservedAtMs = 0
        XCTAssertEqual(BriefingRosterRows(waiting, at: now), .unread)
        let listedNothing = BriefingRosterRows(projection(observations: []), at: now)
        XCTAssertEqual(listedNothing, .prepared(rows: [], unidentified: 0, ambiguous: 0))
    }

    func testRowsKeepTheDaemonsOrderAndItsOwnReadings() throws {
        let blocked = observation(pane: "fixture-pane-1", status: "blocked", sequence: 9)
        let working = observation(pane: "fixture-pane-2", status: "working", sequence: 4,
                                  reading: .offline, coverage: .retained)
        let read = prepared(projection(observations: [blocked, working]), at: now)
        XCTAssertEqual(read.rows.map(\.observation), [blocked, working])
        XCTAssertEqual(read.rows.map(\.observation.status), ["blocked", "working"])
        XCTAssertEqual(read.rows.map(\.observation.reading), [.reported, .offline])
        XCTAssertEqual(read.rows.map(\.observation.coverage), [MobileCoverage.none, .retained])
        XCTAssertEqual(read.rows.map(\.key),
                       try [blocked, working].map { try XCTUnwrap(BriefingRosterKey($0)) })
        XCTAssertEqual(read.unidentified, 0)
        XCTAssertEqual(read.ambiguous, 0)
    }

    func testAPlaceListedTwiceGetsNoRowAndBothListingsAreCounted() throws {
        // The daemon listed one session twice with a different status, sequence
        // and reading. No rule may prefer the first listing, the later status
        // or the higher revision.
        let first = observation(pane: "fixture-pane-1", status: "done", sequence: 9)
        let second = observation(pane: "fixture-pane-1", status: "idle", sequence: 8, revision: 8,
                                 reading: .offline, coverage: .retained)
        let listedOnce = observation(pane: "fixture-pane-2", status: "working", sequence: 3)
        let read = prepared(projection(observations: [first, second, listedOnce]), at: now)
        let key = try XCTUnwrap(BriefingRosterKey(first))
        XCTAssertEqual(read.rows.map(\.key), [try XCTUnwrap(BriefingRosterKey(listedOnce))])
        XCTAssertFalse(read.rows.contains { $0.key == key })
        XCTAssertFalse(read.rows.contains { $0.observation.status == "done" || $0.observation.status == "idle" })
        XCTAssertEqual(read.ambiguous, 2)
        XCTAssertEqual(read.unidentified, 0)
    }

    func testAListingThatNamesNoSessionGetsNoRowAndIsCounted() throws {
        let named = observation(pane: "fixture-pane-1", status: "blocked", sequence: 9)
        let noPane = observation(pane: "")
        let noHost = observation(host: "", pane: "fixture-pane-2")
        let noBoot = observation(boot: "", pane: "fixture-pane-3")
        let read = prepared(projection(observations: [noPane, named, noHost, noBoot]), at: now)
        XCTAssertEqual(read.rows.map(\.key), [try XCTUnwrap(BriefingRosterKey(named))])
        XCTAssertFalse(read.rows.contains {
            $0.key.host.isEmpty || $0.key.bootId.isEmpty || $0.key.paneId.isEmpty
        })
        XCTAssertEqual(read.unidentified, 3)
        XCTAssertEqual(read.ambiguous, 0)
    }

    func testObservationAgeComesFromTheInjectedClockAndNeverFromTheFuture() {
        let reading = observation(pane: "fixture-pane-1")
        let view = projection(observations: [reading])
        XCTAssertEqual(prepared(view, at: observedAt + 90_000).rows.map(\.ageMs), [90_000])
        XCTAssertEqual(prepared(view, at: observedAt).rows.map(\.ageMs), [0])
        // A clock that stepped back states no age: zero would claim the
        // reading was taken just now, which that clock cannot support.
        XCTAssertEqual(prepared(view, at: observedAt - 1).rows.map(\.ageMs), [nil])
        // One clock and one reading answer one roster, so nothing here reads a
        // clock of its own.
        XCTAssertEqual(BriefingRosterRows(view, at: now), BriefingRosterRows(view, at: now))
    }

    func testAnOfflineReadingKeepsItsRetainedTimeAndItsAge() throws {
        let endedAt = observedAt - 600_000
        let ended = observation(pane: "fixture-pane-1", status: "blocked", sequence: 2, revision: 12,
                                reading: .offline, observedAt: observedAt, lastSeen: endedAt)
        let read = prepared(projection(disconnected: true, observations: [ended]), at: observedAt)
        let row = try XCTUnwrap(read.rows.first)
        // The report is the last one retained, drawn with the time it was read:
        // nothing claims the daemon still says it.
        XCTAssertEqual(row.observation.reading, .offline)
        XCTAssertEqual(row.observation.status, "blocked")
        XCTAssertEqual(row.observation.revision, 12)
        XCTAssertEqual(row.observation.lastSeenMs, endedAt)
        XCTAssertEqual(row.ageMs, 600_000)
        XCTAssertEqual(row.key, try XCTUnwrap(BriefingRosterKey(observation(pane: "fixture-pane-1"))))
    }

    func testARowSelectsItsPlaceThroughTheExistingSelection() throws {
        let blocked = observation(pane: "fixture-pane-1", status: "blocked", sequence: 9)
        let view = projection(observations: [blocked])
        let row = try XCTUnwrap(prepared(view, at: now).rows.first)
        let chosen = try XCTUnwrap(row.selection(in: view, generation: generation))
        XCTAssertEqual(chosen.resolve(in: view, generation: generation), blocked)
        // A status change is a new reading of the same place, so the row keeps
        // its identity and the selection answers with what the projection in
        // hand now says.
        let working = observation(pane: "fixture-pane-1", status: "working", sequence: 10, revision: 8)
        let changed = projection(observations: [working])
        XCTAssertEqual(row.id, try XCTUnwrap(BriefingRosterKey(working)))
        XCTAssertEqual(chosen.resolve(in: changed, generation: generation), working)
        // A place the projection now lists twice selects nothing, and a
        // reading from another connection generation is refused as before.
        let twice = projection(observations: [working, observation(pane: "fixture-pane-1",
                                                                  status: "done", sequence: 10)])
        XCTAssertNil(row.selection(in: twice, generation: generation))
        XCTAssertNil(chosen.resolve(in: view, generation: UUID()))
    }

    func testEveryRecordedCasePreparesTheRowsItExpects() throws {
        let cases = try fixtureCases()
        XCTAssertFalse(cases.isEmpty)
        for one in cases {
            let observations = listed(one)
            let read = prepared(projection(boot: one.boot, disconnected: one.disconnected,
                                           observations: observations),
                                at: one.observedAtMs + 90_000)
            XCTAssertEqual(read.rows.map(\.key.paneId), one.expect.map(\.pane), one.id)
            for (row, expected) in zip(read.rows, one.expect) {
                XCTAssertEqual(Optional(row.observation.host), one.host, one.id)
                XCTAssertEqual(row.observation.bootId, one.boot, one.id)
                XCTAssertEqual(row.observation.status, expected.status, one.id)
                XCTAssertEqual(row.observation.stateChangeSeq, expected.stateChangeSeq, one.id)
                XCTAssertEqual(row.observation.revision, expected.revision, one.id)
                XCTAssertEqual(readingByWord[expected.reading], Optional(row.observation.reading), one.id)
                XCTAssertEqual(coverageByWord[expected.coverage], Optional(row.observation.coverage), one.id)
                XCTAssertEqual(row.observation.observedAtMs, expected.observedAtMs, one.id)
                XCTAssertEqual(row.observation.lastSeenMs, expected.lastSeenMs, one.id)
                XCTAssertEqual(row.ageMs, 90_000, one.id)
            }
            // A case whose source published at all accounts for every listing
            // it made: each one became a row or was counted, so the roster
            // never reads as the whole list when it is not.
            if !observations.isEmpty {
                XCTAssertEqual(read.unidentified + read.ambiguous,
                               observations.count - read.rows.count, one.id)
            }
        }
    }

    /// Every listing one case made, or none when the case names no connection
    /// or boot: that source published no reading at all. Empty panes and
    /// repeated panes are kept, so the rows' own refusal is what drops them.
    private func listed(_ one: BriefingRowsCase) -> [MobileAgentObservation] {
        guard let host = one.host, !host.isEmpty, !one.boot.isEmpty else { return [] }
        let reading: MobileReading = one.disconnected ? .offline : .reported
        return one.agents.map { agent in
            observation(host: host, boot: one.boot, pane: agent.pane, status: agent.status,
                        sequence: agent.stateChangeSeq, revision: one.revision, reading: reading,
                        observedAt: one.observedAtMs, lastSeen: one.observedAtMs)
        }
    }

    private func fixtureCases() throws -> [BriefingRowsCase] {
        let file = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("mobile/rust/tests/fixtures/briefing-roster.json")
        guard let data = try? Data(contentsOf: file) else {
            throw XCTSkip("the shared briefing fixture is not readable from this test host: \(file.path)")
        }
        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        return try decoder.decode(BriefingRowsFixture.self, from: data).cases
    }
}
