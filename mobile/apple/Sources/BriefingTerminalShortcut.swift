// ABOUTME: Wires the roster row and detail Terminal shortcuts to the verified pane walk.
// ABOUTME: Names the visible shortcut and the refusal that keeps a person in Briefing.
import SwiftUI

/// What one activation of the Briefing Terminal shortcut does: open the exact
/// pane the projection verified through the existing native walk, or stay in
/// Briefing and state why that row has no Terminal now.
enum BriefingTerminalActivation<Anchor> {
    /// The verified route the existing pane walk opens.
    case open(BriefingRoute<Anchor>)
    /// No Terminal opens; staying in Briefing states `reason`.
    case stay(BriefingRouteRefusal)
    /// No row is chosen, or the route names another row, so nothing opens.
    case nothing
}

/// The one Terminal shortcut the Briefing roster and its detail share.
///
/// Both surfaces draw the same separate Terminal target and give it the same
/// hardware-keyboard shortcut, and both hand it to the same activation below,
/// so the row and the detail open the exact same verified pane through
/// `SessionScreen.openBriefingTerminal`. In the regular size class both
/// surfaces are on screen and both register the shortcut. That is deliberate:
/// both gates derive from the same `visit.route` outcome, so whichever one
/// SwiftUI resolves opens the identical verified pane for the row the person
/// chose. Activating never previews, replaces a session, sends input, replays
/// anything or substitutes the focused pane: a refused route returns `.stay`
/// with the existing refusal wording so the person stays in Briefing and reads
/// what changed.
enum BriefingTerminalShortcut {
    /// The shortcut's key: Return, paired with Command so selecting a row
    /// never opens its Terminal.
    static let key: KeyEquivalent = .return
    /// The modifier that keeps the shortcut apart from row selection.
    static let modifiers: EventModifiers = .command
    /// The key cap both Terminal actions draw beside their label.
    static let keyCap = "⌘↩"
    /// What a screen reader hears as the shortcut's hint.
    static let hint = "Command-Return opens the terminal."

    /// What the roster row's Terminal shortcut does for `offer`.
    static func activation(for offer: BriefingRosterOffer)
        -> BriefingTerminalActivation<BriefingRosterKey?> {
        switch offer {
        case let .terminal(route, _): .open(route)
        case let .unavailable(reason): .stay(reason)
        case .none: .nothing
        }
    }

    /// What the detail's Terminal shortcut does for `terminal`.
    static func activation<Anchor>(for terminal: BriefingDetailTerminal<Anchor>?)
        -> BriefingTerminalActivation<Anchor> {
        switch terminal {
        case let .open(route)?: .open(route)
        case let .unavailable(reason)?: .stay(reason)
        case nil: .nothing
        }
    }

    /// Runs `activation` through `open` for a verified route and answers that
    /// route; a refusal or an empty offer calls nothing and answers `nil`.
    @discardableResult
    static func run<Anchor>(_ activation: BriefingTerminalActivation<Anchor>,
                            open: (BriefingRoute<Anchor>) -> Void) -> BriefingRoute<Anchor>? {
        guard case let .open(route) = activation else { return nil }
        open(route)
        return route
    }

    /// What a screen reader hears on a Terminal action: the agent it opens and,
    /// when the caller has one, the location that keeps duplicate names apart
    /// on both the roster and the detail.
    static func controlSpeech(_ item: BriefingRosterItem, location: String) -> String {
        let place = location.trimmingCharacters(in: .whitespacesAndNewlines)
        return place.isEmpty ? "Terminal, \(item.name)" : "Terminal, \(item.name), \(place)"
    }
}

/// The key cap drawn beside a Terminal label so the shortcut is visible
/// without a keyboard to press.
struct BriefingTerminalKeyCap: View {
    var body: some View {
        Text(verbatim: BriefingTerminalShortcut.keyCap)
            .font(.caption.monospaced())
            .foregroundStyle(.secondary)
            .padding(.horizontal, 6).padding(.vertical, 2)
            .background(Color(uiColor: .tertiarySystemFill), in: RoundedRectangle(cornerRadius: 5))
            .accessibilityHidden(true)
    }
}
