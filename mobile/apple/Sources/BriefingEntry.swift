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
/// Home's agent row reads the choice for the one visit it begins. This build
/// presents the session's Briefing roster (#753), so a Briefing choice opens
/// that roster without focusing any pane; the selected row's detail is #759.
/// What is settled here is the choice, the route it names and the fallback.
enum BriefingEntry: String {
    /// The app's navigation so far: the agent's own terminal in its live pane.
    case existing
    /// The selected agent's Briefing, without touching its terminal.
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
        /// The session's Briefing roster, with no terminal opened.
        case briefing
    }

    /// What asked for the next visit.
    enum Origin: Equatable {
        /// A tap on an agent row while no terminal is on screen.
        case agentRow
        /// An explicit Terminal destination: Resume Terminal, a shortcut, a
        /// widget launch or Compose.
        case terminal
        /// An existing terminal restored on relaunch or return to the foreground.
        case restored
    }

    /// The route a visit asked for by `origin` takes.
    ///
    /// Only an agent-row tap reads the choice. An explicit Terminal destination
    /// and a restored terminal both bypass the preference. Restoring a future
    /// Briefing detail is not an agent selection and must not use this helper.
    func route(for origin: Origin) -> Route {
        origin == .agentRow && self == .briefing ? .briefing : .terminal
    }

    /// Whether this build presents an agent's Briefing at all.
    ///
    /// Yes: #753 presents the session's Briefing roster behind Home's agent row,
    /// so a Briefing choice lands there instead of the terminal. The selected
    /// row's detail is #759 and stays inside that Briefing surface. Every other
    /// origin keeps the terminal the app has always opened.
    static let presented = true

    /// Whether a visit asked for by `origin` opens the agent's terminal in this
    /// build.
    ///
    /// A Briefing choice opens Briefing only where this build presents one;
    /// every other answer, a Briefing choice included, opens the terminal the
    /// app has always opened. Reading this decides the next visit and nothing
    /// else: it ends no session, reconnects nothing, focuses no pane, replays
    /// no input and leaves every draft with the recipient it was typed for.
    func opensTerminal(for origin: Origin) -> Bool {
        !(Self.presented && route(for: origin) == .briefing)
    }

    /// The landing a visit asked for by `origin` takes in this build.
    ///
    /// The Briefing roster only where this build presents one and the route is
    /// Briefing; every other answer opens the terminal, as
    /// ``opensTerminal(for:)`` decides. A Briefing landing carries
    /// `briefingRow` — the agent row the visit began at — so the roster selects
    /// that row once the live projection names it; a terminal landing drops it.
    func landing(for origin: Origin, briefingRow: BriefingRosterSeed? = nil) -> SessionLanding {
        opensTerminal(for: origin) ? .terminal : .briefing(row: briefingRow)
    }
}
