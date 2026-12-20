// ABOUTME: Asks the system whether the on-device model can run, behind an iOS 26 OS check.
// ABOUTME: Keeps FoundationModels out of the gate, so the gate stays one deterministic value.
import Foundation
#if canImport(FoundationModels)
import FoundationModels
#endif

extension BriefingModelAvailability {
    /// What this system reports for the on-device Briefing model now.
    ///
    /// This is the one place the app asks the OS about the model before a
    /// decision: the gate itself reads no system state. Before iOS 26, or in a
    /// toolchain without the FoundationModels module, there is no on-device
    /// model and the answer is `.unsupportedOS`. On iOS 26 and later the
    /// system's own availability is mapped to this gate's cases, and a reason
    /// this build does not name is treated as not ready so the gate refuses
    /// rather than allow. Reading it runs no inference, keeps no generated
    /// text, starts no download and makes no network request: it reports
    /// whether the local model is ready to be asked.
    static func current() -> BriefingModelAvailability {
        #if canImport(FoundationModels)
        if #available(iOS 26.0, *) {
            switch SystemLanguageModel.default.availability {
            case .available:
                return .ready
            case let .unavailable(reason):
                switch reason {
                case .deviceNotEligible:
                    return .deviceNotEligible
                case .appleIntelligenceNotEnabled:
                    return .appleIntelligenceNotEnabled
                case .modelNotReady:
                    return .modelNotReady
                @unknown default:
                    // A reason this build does not name is still no model to
                    // ask now: refuse instead of allowing an unknown state.
                    return .modelNotReady
                }
            }
        }
        #endif
        return .unsupportedOS
    }
}
