// ABOUTME: Pins the localized words and accessibility labels the agent activity presents.
// ABOUTME: Covers zero, singular, plural, stale, paused, fresh and the absence of session details.
import XCTest
@testable import SpaceportMobile

final class AgentStatusPresentationTests: XCTestCase {
    private let observed = Date(timeIntervalSince1970: 1_750_000_000)

    private func bundleTable(_ extensionName: String) throws -> [String: Any] {
        let url = try XCTUnwrap(Bundle.main.url(forResource: "Localizable", withExtension: extensionName),
                                "missing Localizable.\(extensionName) in the app bundle")
        let data = try Data(contentsOf: url)
        return try XCTUnwrap(PropertyListSerialization.propertyList(from: data, format: nil) as? [String: Any])
    }

    func testTitlesAndCompactLabelsComeFromTheCatalog() {
        XCTAssertEqual(AgentStatusWording.title, "Spaceport agents")
        XCTAssertEqual(AgentStatusWording.expandedTitle, "Agents")
        XCTAssertEqual(AgentStatusWording.lastSeen, "Last seen")
        XCTAssertEqual(AgentStatusWording.lastSeenAgentStatus, "Last seen agent status")
        XCTAssertEqual(AgentStatusWording.compactAccessibilityLabel(stale: false), "Spaceport agents")
        XCTAssertEqual(AgentStatusWording.compactAccessibilityLabel(stale: true), "Last seen")
        for word in [AgentStatusWording.title, AgentStatusWording.expandedTitle, AgentStatusWording.lastSeenAgentStatus] {
            XCTAssertFalse(word.contains("agentStatus."), "Unlocalized key leaked into: \(word)")
        }
    }

    func testCountWordsCoverZeroSingularAndPlural() {
        XCTAssertEqual(AgentStatusWording.countLabel(.waiting, count: 0), "0 waiting")
        XCTAssertEqual(AgentStatusWording.countLabel(.waiting, count: 1), "1 waiting")
        XCTAssertEqual(AgentStatusWording.countLabel(.waiting, count: 12), "12 waiting")
        XCTAssertEqual(AgentStatusWording.countLabel(.working, count: 0), "0 working")
        XCTAssertEqual(AgentStatusWording.countLabel(.working, count: 1), "1 working")
        XCTAssertEqual(AgentStatusWording.countLabel(.working, count: 3), "3 working")
        XCTAssertEqual(AgentStatusWording.countLabel(.idle, count: 0), "0 idle")
        XCTAssertEqual(AgentStatusWording.countLabel(.idle, count: 1), "1 idle")
        XCTAssertEqual(AgentStatusWording.countLabel(.idle, count: 2), "2 idle")

        let rows = AgentStatusWording.countRows(AgentCounts(waiting: 2, working: 0, idle: 5))
        XCTAssertEqual(rows.map(\.kind), [.waiting, .working, .idle])
        XCTAssertEqual(rows.map(\.text), ["2 waiting", "0 working", "5 idle"])
    }

    func testIslandSummaryChoosesWaitingThenWorkingThenIdle() {
        XCTAssertEqual(AgentStatusWording.islandSummary(AgentCounts(waiting: 0, working: 0, idle: 0)),
                       .init(kind: .idle, count: 0, symbol: "moon.fill"))
        XCTAssertEqual(AgentStatusWording.islandSummary(AgentCounts(waiting: 0, working: 2, idle: 3)),
                       .init(kind: .working, count: 2, symbol: "bolt.fill"))
        XCTAssertEqual(AgentStatusWording.islandSummary(AgentCounts(waiting: 1, working: 2, idle: 3)),
                       .init(kind: .waiting, count: 1, symbol: "exclamationmark"))
        XCTAssertEqual(AgentStatusWording.islandSummary(AgentCounts(waiting: 0, working: 0, idle: 4)),
                       .init(kind: .idle, count: 4, symbol: "moon.fill"))
    }

    func testIslandAccessibilityLabelsCoverZeroSingularPluralAndStale() {
        for kind in AgentStatusWording.CountKind.allCases {
            let name = kind.rawValue
            for count in [0, 1, 4] {
                let summary = AgentStatusWording.IslandSummary(kind: kind, count: count, symbol: "")
                XCTAssertEqual(AgentStatusWording.islandAccessibilityLabel(summary, stale: false), "\(count) \(name)")
                XCTAssertEqual(AgentStatusWording.islandAccessibilityLabel(summary, stale: true),
                               "Last seen, \(count) \(name)")
            }
        }
    }

    func testObservationTimeWordsCoverFreshStaleAndPaused() throws {
        let zone = try XCTUnwrap(TimeZone(identifier: "UTC"))
        let locale = Locale(identifier: "en_GB")
        XCTAssertEqual(AgentStatusWording.observationTime(observed, stale: false, locale: locale, timeZone: zone),
                       "Seen 15:06")
        XCTAssertEqual(AgentStatusWording.observationAccessibilityLabel(
            observed, stale: false, locale: locale, timeZone: zone), "Seen 15:06")
        XCTAssertEqual(AgentStatusWording.observationTime(observed, stale: true, locale: locale, timeZone: zone),
                       "Last seen 15:06")
        XCTAssertEqual(AgentStatusWording.observationAccessibilityLabel(
            observed, stale: true, locale: locale, timeZone: zone), "Last seen 15:06, updates paused")

        // A paused observation is stale even before the system stale date passes.
        XCTAssertTrue(AgentStatusWording.isStale(isStale: false, paused: true))
        XCTAssertTrue(AgentStatusWording.isStale(isStale: true, paused: false))
        XCTAssertTrue(AgentStatusWording.isStale(isStale: true, paused: true))
        XCTAssertFalse(AgentStatusWording.isStale(isStale: false, paused: false))
        let paused = AgentStatusWording.isStale(isStale: false, paused: true)
        XCTAssertEqual(AgentStatusWording.observationAccessibilityLabel(
            observed, stale: paused, locale: locale, timeZone: zone), "Last seen 15:06, updates paused")
    }

    func testCatalogShipsPluralVariationsForCountsAndAccessibilityLabels() throws {
        let stringsdict = try bundleTable("stringsdict")
        let pluralKeys = [
            "agentStatus.count.waiting": "%lld waiting",
            "agentStatus.count.working": "%lld working",
            "agentStatus.count.idle": "%lld idle",
            "agentStatus.island.waiting": "%lld waiting",
            "agentStatus.island.working": "%lld working",
            "agentStatus.island.idle": "%lld idle",
            "agentStatus.lastSeenIsland.waiting": "Last seen, %lld waiting",
            "agentStatus.lastSeenIsland.working": "Last seen, %lld working",
            "agentStatus.lastSeenIsland.idle": "Last seen, %lld idle",
        ]
        for (key, expected) in pluralKeys {
            let entry = try XCTUnwrap(stringsdict[key] as? [String: Any], "missing plural entry for \(key)")
            let format = try XCTUnwrap(entry["NSStringLocalizedFormatKey"] as? String, key)
            XCTAssertTrue(format.hasPrefix("%#@") && format.hasSuffix("@"), "\(key): \(format)")
            let plural = entry.values.compactMap { $0 as? [String: Any] }.first {
                $0["NSStringFormatSpecTypeKey"] as? String == "NSStringPluralRuleType"
            }
            let value = try XCTUnwrap(plural, "missing plural rule for \(key)")
            XCTAssertEqual(value["NSStringFormatValueTypeKey"] as? String, "lld", key)
            XCTAssertEqual(value["one"] as? String, expected, key)
            XCTAssertEqual(value["other"] as? String, expected, key)
        }
    }

    func testCatalogShipsTheFixedWords() throws {
        let strings = try bundleTable("strings")
        let fixed = [
            "agentStatus.title": "Spaceport agents",
            "agentStatus.expandedTitle": "Agents",
            "agentStatus.lastSeen": "Last seen",
            "agentStatus.lastSeenAgentStatus": "Last seen agent status",
            "agentStatus.seenTime": "Seen %@",
            "agentStatus.lastSeenTime": "Last seen %@",
            "agentStatus.lastSeenTimePaused": "Last seen %@, updates paused",
        ]
        for (key, expected) in fixed {
            XCTAssertEqual(strings[key] as? String, expected, key)
        }
    }

    func testWordsCarryNoSessionIdentity() {
        let privateWords = ["Fixture Workspace", "Fixture Builder", "fixture-host", "fixture-pane",
                            "fixture-boot", "private", "secret"]
        var spoken = [AgentStatusWording.title, AgentStatusWording.expandedTitle,
                      AgentStatusWording.lastSeen, AgentStatusWording.lastSeenAgentStatus]
        let counts = AgentCounts(waiting: 1, working: 2, idle: 3)
        spoken.append(contentsOf: AgentStatusWording.countRows(counts).map(\.text))
        let summary = AgentStatusWording.islandSummary(counts)
        for stale in [false, true] {
            spoken.append(AgentStatusWording.compactAccessibilityLabel(stale: stale))
            spoken.append(AgentStatusWording.islandAccessibilityLabel(summary, stale: stale))
            spoken.append(AgentStatusWording.observationTime(observed, stale: stale))
            spoken.append(AgentStatusWording.observationAccessibilityLabel(observed, stale: stale))
        }
        for word in spoken {
            for detail in privateWords {
                XCTAssertFalse(word.localizedCaseInsensitiveContains(detail), "\(word) mentions \(detail)")
            }
        }
    }
}
