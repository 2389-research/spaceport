// ABOUTME: Checks the device consent and model availability gate in front of local Briefing generation.
// ABOUTME: Injects stored consent and availability only, so no device, model, network or app state is read.
import Foundation
import XCTest
@testable import SpaceportMobile

final class BriefingModelGateTests: XCTestCase {
    /// Every consent word this build stores.
    private static let consents: [BriefingModelConsent] = [.off, .granted, .declined, .revoked]

    /// Every availability the gate can be handed.
    private static let availabilities: [BriefingModelAvailability] = [
        .ready, .unsupportedOS, .deviceNotEligible, .appleIntelligenceNotEnabled, .modelNotReady,
    ]

    /// One isolated preferences domain, so no case reads the simulator's own app
    /// preferences and no case leaves anything behind.
    private func isolatedDefaults() throws -> (suite: String, defaults: UserDefaults) {
        let suite = "spaceport.briefing.model.\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        addTeardownBlock { defaults.removePersistentDomain(forName: suite) }
        return (suite, defaults)
    }

    /// Reopen the isolated domain in this process. This is not a process restart.
    private func relaunched(_ suite: String) throws -> UserDefaults {
        try XCTUnwrap(UserDefaults(suiteName: suite))
    }

    /// What the acceptance rule requires for `consent` and `availability`,
    /// stated here rather than read from the gate: only a grant with a ready
    /// model allows generation, and every other pair names its own reason.
    private func requiredDecision(_ consent: BriefingModelConsent,
                                  _ availability: BriefingModelAvailability)
        -> BriefingModelDecision {
        switch consent {
        case .off:
            return .refused(.off)
        case .declined:
            return .refused(.declined)
        case .revoked:
            return .refused(.revoked)
        case .granted:
            switch availability {
            case .ready:
                return .allowed
            case .unsupportedOS:
                return .refused(.unsupportedOS)
            case .deviceNotEligible:
                return .refused(.deviceNotEligible)
            case .appleIntelligenceNotEnabled:
                return .refused(.appleIntelligenceNotEnabled)
            case .modelNotReady:
                return .refused(.modelNotReady)
            }
        }
    }

    func testAnInstallationThatNeverChoseHasNoConsentAndGenerationIsOff() throws {
        let (suite, defaults) = try isolatedDefaults()
        XCTAssertNil(defaults.object(forKey: BriefingModelConsent.preference))
        let gate = BriefingModelGate(storedIn: defaults)
        XCTAssertEqual(gate.consent, .off)
        for availability in Self.availabilities {
            XCTAssertEqual(gate.decision(availability: availability), .refused(.off), "\(availability)")
        }
        // Reading a missing consent writes nothing.
        XCTAssertNil(try relaunched(suite).object(forKey: BriefingModelConsent.preference))
    }

    func testEachConsentWordReadsBackFromTheSameDomain() throws {
        XCTAssertEqual(BriefingModelConsent.preference, "briefingModelConsent")
        let (suite, defaults) = try isolatedDefaults()
        for (stored, consent) in [("off", BriefingModelConsent.off),
                                  ("granted", .granted),
                                  ("declined", .declined),
                                  ("revoked", .revoked)] {
            defaults.set(stored, forKey: BriefingModelConsent.preference)
            let gate = BriefingModelGate(storedIn: try relaunched(suite))
            XCTAssertEqual(gate.consent, consent, stored)
            XCTAssertEqual(gate.decision(availability: .ready), requiredDecision(consent, .ready), stored)
        }
    }

    func testAnUnreadableStoredConsentReadsAsOffAndIsLeftAlone() throws {
        // A different case, padding, an empty or unknown word, and a word from
        // another vocabulary are each unreadable here, and none is rewritten.
        let (suite, defaults) = try isolatedDefaults()
        for value in ["Granted", "granted ", "", "allow", "true", "false", "grant"] {
            defaults.set(value, forKey: BriefingModelConsent.preference)
            let gate = BriefingModelGate(storedIn: defaults)
            XCTAssertEqual(gate.consent, .off, value)
            XCTAssertEqual(gate.decision(availability: .ready), .refused(.off), value)
            // Still stored, so the build that wrote it reads what it wrote.
            XCTAssertEqual(try relaunched(suite).string(forKey: BriefingModelConsent.preference), value)
        }
        // A value stored as another type is unreadable too, and stays as it was
        // rather than being replaced by a word this build would understand.
        defaults.set(1, forKey: BriefingModelConsent.preference)
        XCTAssertEqual(BriefingModelGate(storedIn: defaults).consent, .off)
        XCTAssertTrue(defaults.object(forKey: BriefingModelConsent.preference) is NSNumber)
        XCTAssertEqual(defaults.integer(forKey: BriefingModelConsent.preference), 1)
        // An empty domain uses the same fallback.
        let absent = try XCTUnwrap(UserDefaults(suiteName: "spaceport.briefing.model.\(UUID())"))
        XCTAssertEqual(BriefingModelGate(storedIn: absent).consent, .off)
    }

    func testAGrantWithAReadyModelAllowsLocalGeneration() throws {
        let (suite, defaults) = try isolatedDefaults()
        defaults.set("granted", forKey: BriefingModelConsent.preference)
        let gate = BriefingModelGate(storedIn: try relaunched(suite))
        XCTAssertEqual(gate.consent, .granted)
        XCTAssertEqual(gate.decision(availability: .ready), .allowed)
        XCTAssertEqual(BriefingModelGate(consent: .granted).decision(availability: .ready), .allowed)
    }

    func testOnlyAGrantWithAReadyModelAllowsGeneration() {
        // Every consent with every availability: only one pair allows, and each
        // other pair refuses with the reason the acceptance names.
        for consent in Self.consents {
            for availability in Self.availabilities {
                let decision = BriefingModelGate(consent: consent).decision(availability: availability)
                XCTAssertEqual(decision, requiredDecision(consent, availability),
                               "\(consent) \(availability)")
                XCTAssertEqual(decision == .allowed, consent == .granted && availability == .ready,
                               "\(consent) \(availability)")
            }
        }
    }

    func testEachRefusalReasonIsItsOwnTypedDecision() {
        // The named refusal cases the acceptance lists, each one reachable from
        // the gate rather than collapsed into a single "unavailable".
        XCTAssertEqual(BriefingModelGate(consent: .off).decision(availability: .ready), .refused(.off))
        XCTAssertEqual(BriefingModelGate(consent: .declined).decision(availability: .ready),
                       .refused(.declined))
        XCTAssertEqual(BriefingModelGate(consent: .revoked).decision(availability: .ready),
                       .refused(.revoked))
        let granted = BriefingModelGate(consent: .granted)
        XCTAssertEqual(granted.decision(availability: .unsupportedOS), .refused(.unsupportedOS))
        XCTAssertEqual(granted.decision(availability: .deviceNotEligible), .refused(.deviceNotEligible))
        XCTAssertEqual(granted.decision(availability: .appleIntelligenceNotEnabled),
                       .refused(.appleIntelligenceNotEnabled))
        XCTAssertEqual(granted.decision(availability: .modelNotReady), .refused(.modelNotReady))
    }

    func testRevokingAfterAGrantRefusesAndClearingItIsOffAgain() throws {
        let (suite, defaults) = try isolatedDefaults()
        defaults.set("granted", forKey: BriefingModelConsent.preference)
        XCTAssertEqual(BriefingModelGate(storedIn: try relaunched(suite)).decision(availability: .ready),
                       .allowed)
        // Revoking is a stored word the next gate reads; even a ready model is
        // refused.
        defaults.set("revoked", forKey: BriefingModelConsent.preference)
        let revoked = BriefingModelGate(storedIn: try relaunched(suite))
        XCTAssertEqual(revoked.consent, .revoked)
        XCTAssertEqual(revoked.decision(availability: .ready), .refused(.revoked))
        XCTAssertEqual(revoked.decision(availability: .modelNotReady), .refused(.revoked))
        // Clearing the grant is the missing value again, which is off.
        defaults.removeObject(forKey: BriefingModelConsent.preference)
        let cleared = BriefingModelGate(storedIn: try relaunched(suite))
        XCTAssertEqual(cleared.consent, .off)
        XCTAssertEqual(cleared.decision(availability: .ready), .refused(.off))
    }

    func testTheGateHoldsOnlyTheConsentWordAndNoGeneratedText() {
        let gate = BriefingModelGate(consent: .granted)
        let held = Mirror(reflecting: gate)
        XCTAssertEqual(held.children.map(\.label), ["consent"])
        // Neither an allowed nor a refused decision carries any text: the
        // decision is an enum of names, and a refusal carries only its reason.
        let allowed = gate.decision(availability: .ready)
        XCTAssertEqual(allowed, .allowed)
        XCTAssertTrue(Mirror(reflecting: allowed).children.isEmpty)
        let refused = gate.decision(availability: .modelNotReady)
        guard case let .refused(reason) = refused else {
            return XCTFail("a model that is not ready was not refused")
        }
        XCTAssertEqual(Mirror(reflecting: refused).children.map(\.label), ["refused"])
        XCTAssertTrue(Mirror(reflecting: reason).children.isEmpty)
    }

    func testGatingWritesNothingBesideTheStoredConsent() throws {
        let (suite, defaults) = try isolatedDefaults()
        // The other settings a phone already holds, one per store the app uses.
        defaults.set(15, forKey: TerminalPreferences.textSize)
        defaults.set(TerminalPreferences.defaultComposeReturn, forKey: TerminalPreferences.composeReturn)
        defaults.set("briefing", forKey: BriefingEntry.preference)
        defaults.set("granted", forKey: BriefingModelConsent.preference)
        let gate = BriefingModelGate(storedIn: try relaunched(suite))
        // A decision, allowed or refused, stores no generated text and no
        // availability reading: the saved domain is exactly what it was.
        for availability in Self.availabilities {
            _ = gate.decision(availability: availability)
        }
        let saved = try XCTUnwrap(try relaunched(suite).persistentDomain(forName: suite))
        XCTAssertEqual(saved[BriefingModelConsent.preference] as? String, "granted")
        XCTAssertEqual(saved[TerminalPreferences.textSize] as? Int, 15)
        XCTAssertEqual(saved[TerminalPreferences.composeReturn] as? Bool,
                       TerminalPreferences.defaultComposeReturn)
        XCTAssertEqual(saved[BriefingEntry.preference] as? String, "briefing")
        XCTAssertEqual(Set(saved.keys), [BriefingModelConsent.preference, TerminalPreferences.textSize,
                                         TerminalPreferences.composeReturn, BriefingEntry.preference])
    }

    func testTheSystemProbeOnThisRuntimeKeepsTheGateRule() {
        // The production adapter runs on the simulator or device this suite is
        // on: whatever the system reports, the same rule holds and no consent
        // never allows generation.
        let availability = BriefingModelAvailability.current()
        for consent in Self.consents {
            XCTAssertEqual(BriefingModelGate(consent: consent).decision(availability: availability),
                           requiredDecision(consent, availability), "\(consent) on \(availability)")
        }
        XCTAssertEqual(BriefingModelGate(consent: .off).decision(availability: availability),
                       .refused(.off), "\(availability)")
    }
}
