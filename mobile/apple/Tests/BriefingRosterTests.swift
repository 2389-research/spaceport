// ABOUTME: Decodes the shared synthetic Briefing roster fixture into the generated readings.
// ABOUTME: Checks the refusal rules and the published vocabulary on the Rust tests' own cases.
import XCTest
@testable import SpaceportMobile

/// The fixture at `mobile/rust/tests/fixtures/briefing-roster.json`. Every
/// host, boot, pane, status and time in it is invented, and the Rust
/// projection test reads the same cases.
private struct BriefingFixture: Decodable {
    let cases: [BriefingCase]
}

private struct BriefingCase: Decodable {
    let id: String
    let host: String?
    let boot: String
    let revision: UInt64
    let observedAtMs: UInt64
    let disconnected: Bool
    let agents: [BriefingAgent]
    let expect: [BriefingReading]
}

private struct BriefingAgent: Decodable {
    let pane: String
    let status: String
    let stateChangeSeq: UInt64
}

private struct BriefingReading: Decodable {
    let pane: String
    let status: String
    let stateChangeSeq: UInt64
    let revision: UInt64
    let reading: String
    let coverage: String
    let observedAtMs: UInt64
    let lastSeenMs: UInt64
}

final class BriefingRosterTests: XCTestCase {
    /// The published words each closed vocabulary maps to, so a renamed case
    /// fails here instead of reading as something else.
    private let readingByWord: [String: MobileReading] = ["reported": .reported, "offline": .offline]
    private let coverageByWord: [String: MobileCoverage] = ["retained": .retained, "none": .none]

    private func cases() throws -> [BriefingCase] {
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
        return try decoder.decode(BriefingFixture.self, from: data).cases
    }

    /// What the phone publishes for one case: a session that names no host, an
    /// empty one, or no daemon boot names nothing, so it publishes no reading
    /// at all, an entry that names no pane names no session either, and a pane
    /// the case lists twice names two readings of one session, so neither
    /// listing publishes one.
    private func readings(of one: BriefingCase) -> [MobileAgentObservation] {
        guard let host = one.host, !host.isEmpty, !one.boot.isEmpty else { return [] }
        var listings: [String: Int] = [:]
        for agent in one.agents where !agent.pane.isEmpty {
            listings[agent.pane, default: 0] += 1
        }
        return one.agents.compactMap { agent -> MobileAgentObservation? in
            // A pane id names a session only inside one daemon of one host,
            // and an empty one names no pane the daemon could have listed.
            guard !agent.pane.isEmpty else { return nil }
            guard listings[agent.pane, default: 0] <= 1 else { return nil }
            return MobileAgentObservation(
                host: host,
                bootId: one.boot,
                paneId: agent.pane,
                stateChangeSeq: agent.stateChangeSeq,
                revision: one.revision,
                status: agent.status,
                reading: one.disconnected ? .offline : .reported,
                coverage: .none,
                observedAtMs: one.observedAtMs,
                lastSeenMs: one.observedAtMs)
        }
    }

    /// An empty host is present rather than absent, so a reader that only
    /// checks for a nil host would publish over it. The case must really name
    /// an empty host and list a session that could otherwise publish.
    func testTheFixturesEmptyHostPublishesNoReading() throws {
        let cases = try cases()
        let one = try XCTUnwrap(cases.first { $0.id == "an-empty-host-names-no-session" })
        XCTAssertEqual(one.host, "")
        XCTAssertFalse(one.boot.isEmpty)
        XCTAssertTrue(one.agents.contains { !$0.pane.isEmpty }, "the case lists a named pane")
        XCTAssertTrue(one.expect.isEmpty)
        XCTAssertTrue(readings(of: one).isEmpty)
    }

    func testTheFixturesEmptyPanePublishesNoReading() throws {
        let cases = try cases()
        let one = try XCTUnwrap(cases.first { $0.id == "an-empty-pane-names-no-session" })
        // The case proves nothing about an unnamed pane unless it really lists
        // one.
        XCTAssertTrue(one.agents.contains { $0.pane.isEmpty }, "the case lists an empty pane")
        let published = readings(of: one)
        XCTAssertEqual(published.map(\.paneId), one.expect.map(\.pane))
        XCTAssertFalse(published.contains { $0.paneId.isEmpty })
    }

    func testEveryRecordedCasePublishesTheReadingsItExpects() throws {
        let cases = try cases()
        XCTAssertFalse(cases.isEmpty)
        for one in cases {
            let published = readings(of: one)
            XCTAssertEqual(published.count, one.expect.count, one.id)
            for (reading, expected) in zip(published, one.expect) {
                XCTAssertEqual(Optional(reading.host), one.host, one.id)
                XCTAssertEqual(reading.bootId, one.boot, one.id)
                XCTAssertEqual(reading.paneId, expected.pane, one.id)
                XCTAssertEqual(reading.status, expected.status, one.id)
                XCTAssertEqual(reading.stateChangeSeq, expected.stateChangeSeq, one.id)
                XCTAssertEqual(reading.revision, expected.revision, one.id)
                XCTAssertEqual(reading.observedAtMs, expected.observedAtMs, one.id)
                XCTAssertEqual(reading.lastSeenMs, expected.lastSeenMs, one.id)
                XCTAssertEqual(readingByWord[expected.reading], Optional(reading.reading), one.id)
                XCTAssertEqual(coverageByWord[expected.coverage], Optional(reading.coverage), one.id)
            }
        }
    }
}
