// ABOUTME: Reads the one Briefing entry choice and decides what the next visit opens.
// ABOUTME: Keeps existing navigation for a missing, invalid or unreadable stored value.
import Foundation

/// The person's one Briefing entry choice for this installation.
///
/// The names are behaviors, not a per-host mode: one choice covers every saved
/// session in this app, and no daemon, host or terminal carries it. Choosing it
/// affects the next visit only. Reading it here moves no view, focuses no pane,
/// resizes no terminal, closes no session and sends no input, so a view that is
/// already open keeps the route it was opened with.
///
/// No view opens a destination from this choice yet: #729 connects the native
/// roster and detail, and until then every visit in this build keeps its
/// terminal. What is settled here is the choice and the route it names.
enum BriefingEntry: String {
    /// The app's navigation so far: the agent's own terminal in its live pane.
    case existing
    /// The selected agent's Briefing detail, without touching its terminal.
    case briefing

    /// The app preference this choice is stored under.
    static let preference = "briefingEntry"

    /// The choice stored in `defaults`, or `.existing` when none is stored or
    /// the stored value is not exactly one of the two words above.
    ///
    /// Missing is normal: an installation that has never chosen visits agents
    /// the way it always has. So is a value this build cannot read — another
    /// build's word, a different case, an empty string, or a value stored as a
    /// different type — and it falls back to existing navigation without being
    /// rewritten, so the build that stored it still reads what it wrote and no
    /// unrelated preference is touched. `@AppStorage(BriefingEntry.preference)`
    /// resolves an unparseable value to its declared default the same way.
    init(storedIn defaults: UserDefaults) {
        self = (defaults.object(forKey: Self.preference) as? String)
            .flatMap(Self.init(rawValue:)) ?? .existing
    }

    /// What a visit opens.
    enum Route: Equatable {
        /// The normal interactive terminal in the selected live pane.
        case terminal
        /// The selected agent's Briefing detail, with no terminal opened.
        case briefingDetail
    }

    /// What asked for the next visit.
    enum Origin: Equatable {
        /// A tap on an agent row while no terminal is on screen.
        case agentRow
        /// An explicit Terminal destination: Resume Terminal, a shortcut, a
        /// widget launch or Compose.
        case terminal
        /// A view coming back as it was, on a relaunch or a return to the
        /// foreground.
        case restored
    }

    /// The route a visit asked for by `origin` takes.
    ///
    /// Only an agent-row tap reads the choice. An explicit Terminal destination
    /// always opens that pane's terminal and a restored view keeps the route it
    /// was opened with, so neither is moved by a choice made later.
    func route(for origin: Origin) -> Route {
        origin == .agentRow && self == .briefing ? .briefingDetail : .terminal
    }
}
