// ABOUTME: Checks the stored Briefing entry choice across a relaunch and its next-visit route.
// ABOUTME: Covers missing, invalid and unreadable values, and the routes a choice never moves.
import Foundation
import XCTest
@testable import SpaceportMobile

final class BriefingEntryTests: XCTestCase {
    /// One isolated preferences domain, so no case reads the simulator's own app
    /// preferences and no case leaves anything behind.
    private func isolatedDefaults() throws -> (suite: String, defaults: UserDefaults) {
        let suite = "spaceport.briefing.entry.\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        addTeardownBlock { defaults.removePersistentDomain(forName: suite) }
        return (suite, defaults)
    }

    /// The preferences a later launch of the same installation reads: its own
    /// stored domain, opened as a new process would.
    private func relaunched(_ suite: String) throws -> UserDefaults {
        try XCTUnwrap(UserDefaults(suiteName: suite))
    }

    func testAnInstallationThatNeverChoseVisitsAgentsTheExistingWay() throws {
        let (suite, defaults) = try isolatedDefaults()
        XCTAssertNil(defaults.object(forKey: BriefingEntry.preference))
        let entry = BriefingEntry(storedIn: defaults)
        XCTAssertEqual(entry, .existing)
        XCTAssertEqual(entry.route(for: .agentRow), .terminal)
        // Reading a missing choice writes nothing.
        XCTAssertNil(try relaunched(suite).object(forKey: BriefingEntry.preference))
    }

    func testEachChosenValueSurvivesARelaunch() throws {
        // One choice per installation, persisted, and a later launch reads
        // exactly the word the person's build wrote.
        let (suite, defaults) = try isolatedDefaults()
        for (stored, expected) in [("briefing", BriefingEntry.briefing),
                                   ("existing", BriefingEntry.existing)] {
            defaults.set(stored, forKey: BriefingEntry.preference)
            XCTAssertEqual(BriefingEntry(storedIn: try relaunched(suite)), expected, stored)
        }
    }

    func testAnUnreadableStoredChoiceKeepsExistingNavigationAndIsLeftAlone() throws {
        // An older or newer build's word, a different case, a padded or empty
        // string are each unreadable here, and none of them is rewritten.
        let (suite, defaults) = try isolatedDefaults()
        for value in ["Briefing", "briefing ", "", "acp", "true", "false"] {
            defaults.set(value, forKey: BriefingEntry.preference)
            XCTAssertEqual(BriefingEntry(storedIn: defaults), .existing, value)
            XCTAssertEqual(BriefingEntry(storedIn: defaults).route(for: .agentRow), .terminal, value)
            // Still stored, so the build that wrote it reads what it wrote.
            XCTAssertEqual(try relaunched(suite).string(forKey: BriefingEntry.preference), value)
        }
        // A value stored as another type is unreadable too, and stays as it was
        // rather than being replaced by a word this build would understand.
        defaults.set(1, forKey: BriefingEntry.preference)
        XCTAssertEqual(BriefingEntry(storedIn: defaults), .existing)
        XCTAssertNil(defaults.string(forKey: BriefingEntry.preference))
        XCTAssertEqual(defaults.integer(forKey: BriefingEntry.preference), 1)
        // A domain that cannot be opened resolves to the same fallback rather
        // than to an error or a guess.
        let absent = try XCTUnwrap(UserDefaults(suiteName: "spaceport.briefing.entry.\(UUID())"))
        XCTAssertEqual(BriefingEntry(storedIn: absent), .existing)
    }

    func testOnlyAnAgentRowTapTakesTheBriefingRoute() {
        // A person who chose Briefing gets the detail from an agent-row tap and
        // from nothing else: an explicit Terminal destination and a restored
        // view keep their own route.
        XCTAssertEqual(BriefingEntry.briefing.route(for: .agentRow), .briefingDetail)
        XCTAssertEqual(BriefingEntry.briefing.route(for: .terminal), .terminal)
        XCTAssertEqual(BriefingEntry.briefing.route(for: .restored), .terminal)
        for origin in [BriefingEntry.Origin.agentRow, .terminal, .restored] {
            XCTAssertEqual(BriefingEntry.existing.route(for: origin), .terminal, "\(origin)")
        }
    }

    func testTheNextVisitTakesTheStoredChoiceAndClearingItRestoresExisting() throws {
        let (suite, defaults) = try isolatedDefaults()
        defaults.set("briefing", forKey: BriefingEntry.preference)
        XCTAssertEqual(BriefingEntry(storedIn: try relaunched(suite)).route(for: .agentRow),
                       .briefingDetail)
        // Clearing the choice is the missing value again, not an error.
        defaults.removeObject(forKey: BriefingEntry.preference)
        XCTAssertEqual(BriefingEntry(storedIn: try relaunched(suite)), .existing)
    }
}
