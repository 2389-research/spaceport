// ABOUTME: Checks the stored Briefing entry choice across repeated reads and its next-visit route.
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

    /// Reopen the isolated domain in this process. This is not a process restart.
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

    func testEachChosenValueReadsBackFromTheSameDomain() throws {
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
        XCTAssertTrue(defaults.object(forKey: BriefingEntry.preference) is NSNumber)
        XCTAssertEqual(defaults.integer(forKey: BriefingEntry.preference), 1)
        // An empty domain uses the same fallback.
        let absent = try XCTUnwrap(UserDefaults(suiteName: "spaceport.briefing.entry.\(UUID())"))
        XCTAssertEqual(BriefingEntry(storedIn: absent), .existing)
    }

    func testOnlyAnAgentRowTapTakesTheBriefingRoute() {
        // A person who chose Briefing gets Briefing from an agent-row tap and
        // from nothing else: an explicit Terminal destination and a restored
        // view keep their own route.
        XCTAssertEqual(BriefingEntry.briefing.route(for: .agentRow), .briefing)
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
                       .briefing)
        // Clearing the choice is the missing value again, not an error.
        defaults.removeObject(forKey: BriefingEntry.preference)
        XCTAssertEqual(BriefingEntry(storedIn: try relaunched(suite)), .existing)
    }

    func testThisBuildPresentsBriefingForAnAgentRowAndKeepsEveryOtherTerminal() {
        // #753 presents the session's Briefing roster, so a Briefing choice on
        // Home's agent row lands there instead of the terminal. Every other
        // origin keeps the terminal the app has always opened, and the existing
        // choice never leaves it.
        XCTAssertTrue(BriefingEntry.presented)
        XCTAssertFalse(BriefingEntry.briefing.opensTerminal(for: .agentRow))
        XCTAssertEqual(BriefingEntry.briefing.landing(for: .agentRow), .briefing(row: nil))
        let seed = BriefingRosterSeed(bootId: "fixture-boot-a", paneId: "fixture-pane-1")
        XCTAssertEqual(BriefingEntry.briefing.landing(for: .agentRow, briefingRow: seed),
                       .briefing(row: seed))
        for origin in [BriefingEntry.Origin.terminal, .restored] {
            XCTAssertTrue(BriefingEntry.briefing.opensTerminal(for: origin), "\(origin)")
            XCTAssertEqual(BriefingEntry.briefing.landing(for: origin, briefingRow: seed), .terminal,
                           "\(origin)")
        }
        for origin in [BriefingEntry.Origin.agentRow, .terminal, .restored] {
            XCTAssertTrue(BriefingEntry.existing.opensTerminal(for: origin), "\(origin)")
            XCTAssertEqual(BriefingEntry.existing.landing(for: origin, briefingRow: seed), .terminal,
                           "\(origin)")
        }
    }

    func testTheSwitchWritesItsOwnPreferenceAndNothingElse() throws {
        let (suite, defaults) = try isolatedDefaults()
        // The other settings a phone already holds, one per store the app uses.
        defaults.set(15, forKey: TerminalPreferences.textSize)
        defaults.set(TerminalPreferences.defaultComposeReturn, forKey: TerminalPreferences.composeReturn)
        defaults.set("dark", forKey: TerminalAppearance.preference)
        // Switching on and off again is the raw word `@AppStorage` writes, and
        // no other key changes with it.
        for choice in [BriefingEntry.briefing, .existing] {
            defaults.set(choice.rawValue, forKey: BriefingEntry.preference)
            let saved = try XCTUnwrap(try relaunched(suite).persistentDomain(forName: suite))
            XCTAssertEqual(saved[BriefingEntry.preference] as? String, choice.rawValue)
            XCTAssertEqual(saved[TerminalPreferences.textSize] as? Int, 15)
            XCTAssertEqual(saved[TerminalPreferences.composeReturn] as? Bool,
                           TerminalPreferences.defaultComposeReturn)
            XCTAssertEqual(saved[TerminalAppearance.preference] as? String, "dark")
            XCTAssertEqual(Set(saved.keys), [BriefingEntry.preference, TerminalPreferences.textSize,
                                             TerminalPreferences.composeReturn,
                                             TerminalAppearance.preference])
        }
    }

    @MainActor
    func testTurningTheChoiceOffLeavesEveryDraftWithItsRecipient() throws {
        // A retained session with an unsent draft is the state the choice must
        // never touch. Reading it, and switching it either way, changes no
        // draft and ends no session: nothing here reaches a connection, a
        // terminal or a session.
        let fixture = SyntheticDraftFixture()
        let evicted = fixture.evicted
        XCTAssertTrue(evicted === fixture.connection, "the staged draft is the one at risk")
        let (_, defaults) = try isolatedDefaults()
        for (choice, opensTerminal) in [(BriefingEntry.briefing, false), (BriefingEntry.existing, true)] {
            defaults.set(choice.rawValue, forKey: BriefingEntry.preference)
            XCTAssertEqual(BriefingEntry(storedIn: defaults).opensTerminal(for: .agentRow), opensTerminal,
                           "\(choice)")
            XCTAssertEqual(fixture.connection.draft.text, SyntheticDraftFixture.draftText, "\(choice)")
            XCTAssertEqual(fixture.connection.draft.destination?.name, "shell", "\(choice)")
            XCTAssertTrue(fixture.evicted === evicted, "the same session and draft remain, \(choice)")
        }
    }
}
