// ABOUTME: Checks which Briefing roster reading a selected place names in the projection in hand.
// ABOUTME: Refuses a place the projection lists twice, names no session, or read one connection ago.
import XCTest
@testable import SpaceportMobile

/// The fixture at `mobile/rust/tests/fixtures/briefing-roster.json`, which the
/// Rust projection test and the Apple and Android decode tests read. Every
/// host, boot, pane, status and time in it is invented.
private struct BriefingSelectionFixture: Decodable {
    let cases: [BriefingSelectionCase]
}

private struct BriefingSelectionCase: Decodable {
    let id: String
    let host: String?
    let boot: String
    let disconnected: Bool
    let expect: [BriefingSelectionReading]
}

private struct BriefingSelectionReading: Decodable {
    let pane: String
    let status: String
    let stateChangeSeq: UInt64
    let revision: UInt64
    let reading: String
    let coverage: String
    let observedAtMs: UInt64
    let lastSeenMs: UInt64
}

final class BriefingRosterSelectionTests: XCTestCase {
    /// The published words each closed vocabulary maps to, so a renamed case
    /// fails here instead of reading as something else.
    private let readingByWord: [String: MobileReading] = ["reported": .reported, "offline": .offline]
    private let coverageByWord: [String: MobileCoverage] = ["none": MobileCoverage.none,
                                                            "retained": MobileCoverage.retained]

    /// The generation of the connection whose projection is under test.
    private let generation = UUID()

    /// One published reading of an invented session.
    private func observation(host: String = "fixture-connection-laptop",
                             boot: String = "fixture-boot-a",
                             pane: String,
                             status: String = "blocked",
                             sequence: UInt64 = 1,
                             revision: UInt64 = 7,
                             reading: MobileReading = .reported,
                             coverage: MobileCoverage = .none,
                             observedAt: UInt64 = 1_766_016_000_000,
                             lastSeen: UInt64? = nil) -> MobileAgentObservation {
        MobileAgentObservation(host: host, bootId: boot, paneId: pane, stateChangeSeq: sequence,
                               revision: revision, status: status, reading: reading,
                               coverage: coverage, observedAtMs: observedAt, lastSeenMs: lastSeen ?? observedAt)
    }

    /// One projection publishing these readings, and nothing else.
    private func projection(boot: String = "fixture-boot-a", disconnected: Bool = false,
                            observations: [MobileAgentObservation]) -> MobileView {
        MobileView(version: 8, bootId: boot, workspaces: [], tabs: [], panes: [], paneMap: nil,
                   focusedWorkspace: nil, focusedTab: nil, focusedPane: nil, terminal: nil,
                   inputTarget: nil, error: nil, disconnected: disconnected, hostChallenge: nil,
                   goToPending: false, goToArrival: nil, observations: observations)
    }

    private func selected(_ observation: MobileAgentObservation,
                          in view: MobileView) throws -> BriefingRosterSelection {
        let key = try XCTUnwrap(BriefingRosterKey(observation))
        return try XCTUnwrap(BriefingRosterSelection(selecting: key, in: view, generation: generation))
    }

    private func fixtureCases() throws -> [BriefingSelectionCase] {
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
        return try decoder.decode(BriefingSelectionFixture.self, from: data).cases
    }

    func testEveryFixtureReadingSelectsAndResolvesToItself() throws {
        var checked = 0
        for one in try fixtureCases() {
            // A case that names no connection or no boot publishes no reading,
            // so it has nothing to select.
            guard let host = one.host, !host.isEmpty, !one.boot.isEmpty else { continue }
            let observations = try one.expect.map { expected in
                observation(host: host, boot: one.boot, pane: expected.pane, status: expected.status,
                            sequence: expected.stateChangeSeq, revision: expected.revision,
                            reading: try XCTUnwrap(readingByWord[expected.reading], one.id),
                            coverage: try XCTUnwrap(coverageByWord[expected.coverage], one.id),
                            observedAt: expected.observedAtMs, lastSeen: expected.lastSeenMs)
            }
            let view = projection(boot: one.boot, disconnected: one.disconnected,
                                  observations: observations)
            for (reading, expected) in zip(observations, one.expect) {
                XCTAssertEqual(reading.paneId, expected.pane, one.id)
                XCTAssertEqual(reading.lastSeenMs, expected.lastSeenMs, one.id)
                let chosen = try selected(reading, in: view)
                XCTAssertEqual(chosen.key, try XCTUnwrap(BriefingRosterKey(reading)), one.id)
                // The projection in hand answers for itself, and nothing is
                // borrowed from another connection generation.
                XCTAssertEqual(chosen.resolve(in: view, generation: generation), reading, one.id)
                XCTAssertNil(chosen.resolve(in: view, generation: UUID()), one.id)
            }
            checked += 1
        }
        XCTAssertGreaterThan(checked, 0, "the fixture records at least one case that publishes readings")
    }

    func testASelectionReportsWhatTheCurrentProjectionPublishes() throws {
        let blocked = observation(pane: "fixture-pane-1", status: "blocked", sequence: 9)
        let working = observation(pane: "fixture-pane-1", status: "working", sequence: 10, revision: 8)
        let chosen = try selected(blocked, in: projection(observations: [blocked]))
        // A status change is a new fact about the same session, not a new
        // selection, so nothing is replayed from the row the person tapped.
        XCTAssertEqual(chosen.resolve(in: projection(observations: [working]), generation: generation), working)
        let resolved = try XCTUnwrap(chosen.resolve(in: projection(observations: [working]), generation: generation))
        XCTAssertEqual(resolved.status, "working")
        XCTAssertEqual(resolved.stateChangeSeq, 10)
        XCTAssertEqual(resolved.revision, 8)
        // A projection that no longer lists the place names nothing, a place it
        // does not list cannot become a selection, and a session with no
        // projection in hand names nothing either.
        let elsewhere = projection(observations: [observation(pane: "fixture-pane-2")])
        XCTAssertNil(chosen.resolve(in: elsewhere, generation: generation))
        XCTAssertNil(BriefingRosterSelection(selecting: chosen.key, in: elsewhere,
                                             generation: generation))
        XCTAssertNil(chosen.resolve(in: nil, generation: generation))
    }

    func testAPlaceTheProjectionListsTwiceSelectsAndResolvesNothing() throws {
        // The daemon listed one session twice with a different status, sequence
        // and coverage. No rule may prefer the first listing, the later status
        // or the higher revision.
        let first = observation(pane: "fixture-pane-1", status: "done", sequence: 9,
                                coverage: MobileCoverage.none)
        let second = observation(pane: "fixture-pane-1", status: "idle", sequence: 8,
                                 revision: 8, coverage: MobileCoverage.retained)
        let listedOnce = projection(observations: [first])
        let listedTwice = projection(observations: [first, second])
        let key = try XCTUnwrap(BriefingRosterKey(first))
        XCTAssertNil(BriefingRosterSelection(selecting: key, in: listedTwice, generation: generation))
        // A selection made while the place was listed once is not carried into
        // the ambiguous projection.
        let chosen = try XCTUnwrap(BriefingRosterSelection(selecting: key, in: listedOnce,
                                                           generation: generation))
        XCTAssertEqual(chosen.resolve(in: listedOnce, generation: generation), first)
        XCTAssertNil(chosen.resolve(in: listedTwice, generation: generation))
    }

    func testAReadingThatNamesNoConnectionBootOrPaneNamesNoKey() {
        XCTAssertNil(BriefingRosterKey(observation(host: "", pane: "fixture-pane-1")))
        XCTAssertNil(BriefingRosterKey(observation(boot: "", pane: "fixture-pane-1")))
        XCTAssertNil(BriefingRosterKey(observation(pane: "")))
    }

    func testAProjectionFromAnotherConnectionGenerationIsRefused() throws {
        let reading = observation(pane: "fixture-pane-1")
        let view = projection(observations: [reading])
        let chosen = try selected(reading, in: view)
        XCTAssertEqual(chosen.resolve(in: view, generation: generation), reading)
        // The same host, boot and pane listed again after this connection ended
        // is a session the choice never saw.
        XCTAssertNil(chosen.resolve(in: view, generation: UUID()))
    }

    func testOnePaneIdOnAnotherConnectionOrBootNamesAnotherSession() throws {
        let laptop = observation(host: "fixture-connection-laptop", boot: "fixture-boot-a",
                                 pane: "fixture-pane-1")
        let otherAccount = observation(host: "fixture-connection-box", boot: "fixture-boot-a",
                                       pane: "fixture-pane-1")
        let rebooted = observation(host: "fixture-connection-laptop", boot: "fixture-boot-b",
                                   pane: "fixture-pane-1")
        let view = projection(observations: [laptop, otherAccount, rebooted])
        let keys = try [laptop, otherAccount, rebooted].map { try XCTUnwrap(BriefingRosterKey($0)) }
        XCTAssertEqual(Set(keys).count, 3, "a pane id alone names no session")
        XCTAssertEqual(try selected(laptop, in: view).resolve(in: view, generation: generation), laptop)
        XCTAssertEqual(try selected(otherAccount, in: view).resolve(in: view, generation: generation),
                       otherAccount)
    }

    func testDistinctStatusesAndCoveragesStayDistinctThroughTheSelection() throws {
        // The roster reports the daemon's own words: nothing decides that
        // `done` is `idle`, or that a retained interval is a stated gap.
        let finished = observation(pane: "fixture-pane-1", status: "done",
                                   reading: MobileReading.offline, coverage: MobileCoverage.none)
        let idle = observation(pane: "fixture-pane-2", status: "idle",
                               reading: MobileReading.reported, coverage: MobileCoverage.retained)
        let view = projection(observations: [finished, idle])
        let finishedReading = try XCTUnwrap(try selected(finished, in: view).resolve(in: view, generation: generation))
        let idleReading = try XCTUnwrap(try selected(idle, in: view).resolve(in: view, generation: generation))
        XCTAssertEqual(finishedReading.status, "done")
        XCTAssertEqual(idleReading.status, "idle")
        XCTAssertNotEqual(finishedReading.status, idleReading.status)
        XCTAssertEqual(finishedReading.reading, MobileReading.offline)
        XCTAssertEqual(idleReading.reading, MobileReading.reported)
        XCTAssertNotEqual(finishedReading.reading, idleReading.reading)
        XCTAssertEqual(finishedReading.coverage, MobileCoverage.none)
        XCTAssertEqual(idleReading.coverage, MobileCoverage.retained)
        XCTAssertNotEqual(finishedReading.coverage, idleReading.coverage)
    }
}
