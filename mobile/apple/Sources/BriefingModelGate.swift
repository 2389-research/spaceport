// ABOUTME: Reads one device's consent for local Briefing generation and gates it on a ready model.
// ABOUTME: Refuses without a grant or a usable model, keeps the deterministic Briefing, and holds no generated text.
import Foundation

/// The consent stored for local Briefing generation on this device.
///
/// The choice is per device and covers every saved host and session in this
/// app: no daemon, host, pane or terminal carries it, and no cloud model stands
/// in when it is off. The stored word is one of the four raw values below,
/// written the way `BriefingEntry` writes its choice. An installation that
/// never chose, a value this build cannot read and a value stored as another
/// type all read as `.off` without being rewritten, so a build that wrote
/// another word still reads what it wrote and no unrelated preference is
/// touched. `@AppStorage(BriefingModelConsent.preference)` resolves an
/// unparseable value to its declared default the same way.
enum BriefingModelConsent: String {
    /// No consent to run local generation. This is the default for an
    /// installation that has never chosen and the answer for any stored value
    /// this build cannot read.
    case off
    /// The person allowed local generation on this device.
    case granted
    /// The person said no. No inference runs while this is stored.
    case declined
    /// The person withdrew an earlier grant. No inference runs while this is
    /// stored.
    case revoked

    /// The app preference this consent is stored under.
    static let preference = "briefingModelConsent"

    /// The consent stored in `defaults`, or `.off` when none is stored or the
    /// stored value is not exactly one of the four words above.
    init(storedIn defaults: UserDefaults) {
        self = (defaults.object(forKey: Self.preference) as? String)
            .flatMap(Self.init(rawValue:)) ?? .off
    }
}

/// Whether this device's system can run the on-device Briefing model now.
///
/// The caller reads the system's answer with `BriefingModelAvailability.current()`
/// and passes it into the gate, so the gate is a plain value and a test can
/// hand it any case without a device, a model or an Apple Intelligence setting.
/// Every case other than `.ready` refuses; there is no cloud fallback for any
/// of them.
enum BriefingModelAvailability: Equatable {
    /// The on-device model reports itself available.
    case ready
    /// The system is older than iOS 26 or its SDK has no FoundationModels
    /// module, so no on-device model exists here.
    case unsupportedOS
    /// This device is not eligible for Apple Intelligence.
    case deviceNotEligible
    /// Apple Intelligence is turned off in the device's settings.
    case appleIntelligenceNotEnabled
    /// The model is not ready yet, for example while it is still downloading.
    case modelNotReady
}

/// Why local Briefing generation is refused on this device.
///
/// Every case means the same thing to the caller — draw the deterministic
/// Briefing and generate nothing — and each is kept apart so a screen can say
/// what changed: no grant or a withdrawal on this device, or a system that has
/// no model to offer now. A refusal never falls back to a cloud model.
enum BriefingModelRefusal: Equatable {
    /// No consent is stored on this device: the person has not granted local
    /// generation.
    case off
    /// The person declined local generation on this device.
    case declined
    /// The person revoked an earlier grant.
    case revoked
    /// This system has no on-device model.
    case unsupportedOS
    /// This device is not eligible for Apple Intelligence.
    case deviceNotEligible
    /// Apple Intelligence is turned off in the device's settings.
    case appleIntelligenceNotEnabled
    /// The on-device model is not ready yet.
    case modelNotReady
}

/// What the gate permits for one decision.
enum BriefingModelDecision: Equatable {
    /// Local generation may run for this decision, on the bounded evidence K1
    /// selects and nothing else.
    case allowed
    /// Local generation must not run, for `reason`. The caller draws the
    /// deterministic Briefing it already has, with no cloud fallback.
    case refused(BriefingModelRefusal)
}

/// Whether local Briefing generation may run on this device, from the consent
/// stored for it and the model availability the caller read.
///
/// The gate holds one value — the consent word — and no generated text, no
/// request and no source: `decision(availability:)` is a pure comparison of
/// that word with the availability passed in, so nothing a model wrote is
/// retained here by construction, nothing is read from a store, clock, device
/// or model, and no pane is focused, sent to or marked reviewed. A refusal is
/// the answer, not an error to retry or send elsewhere: the deterministic
/// Briefing is already on screen and there is no cloud fallback.
///
/// The consent is read once when the gate is made, from the defaults the
/// caller gives; make one per decision so a revocation stored since the last
/// one is seen. Nothing in this type writes consent, and no screen presents a
/// consent control yet: #818 adds the local model call and its control with
/// the mockup and captures a visible change needs.
struct BriefingModelGate {
    /// The consent stored for this device when the gate was made.
    let consent: BriefingModelConsent

    /// Reads the consent stored in `defaults` for this device.
    init(storedIn defaults: UserDefaults) {
        self.init(consent: BriefingModelConsent(storedIn: defaults))
    }

    /// Uses `consent` directly, for a caller that already read it and for a
    /// test that injects one.
    init(consent: BriefingModelConsent) {
        self.consent = consent
    }

    /// Whether local generation may run, given the model `availability` the
    /// caller read for this device now.
    ///
    /// Consent is checked before availability: without a grant there is no
    /// inference whatever the system reports, and a person who declined,
    /// revoked or never granted is told that rather than what the model is
    /// doing. Only `.granted` with `.ready` allows generation; every other
    /// answer refuses with its own reason and the caller keeps the
    /// deterministic Briefing.
    func decision(availability: BriefingModelAvailability) -> BriefingModelDecision {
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
}
