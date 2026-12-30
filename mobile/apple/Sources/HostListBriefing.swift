// ABOUTME: The Briefing decisions HostList makes: a row's landing and its review-marker lookup.
// ABOUTME: Pure helpers over the catalog so HostList.swift keeps room under the 1,000-line ceiling.
import Foundation

/// The Briefing wiring a Home or session row tap goes through.
///
/// `HostList` keeps the state and the navigation; these are the decisions it asks
/// for: what landing a row tap opens, which saved agent row a Briefing key names
/// and whether that row already carries the local review marker.
enum HostListBriefing {
    /// The landing a tap on `row` opens.
    ///
    /// A row tap is the one visit the saved Briefing entry choice answers for: a
    /// Briefing choice opens the session's Briefing roster (#753) with that agent's
    /// row seeded, reading the projection without focusing a pane; the terminal
    /// stays a separate step in that screen. An existing choice opens the agent's
    /// own terminal in its live pane, as the row always has, which is `nil` here.
    /// Reading the choice decides this visit only: no session ends, reconnects,
    /// replays input or drops a draft, and a terminal already on screen keeps
    /// what it shows unless the Briefing landing replaces it. Resume Terminal, a
    /// shortcut, the widget, Compose and a session restored at relaunch name
    /// their own destination, so none of them comes through here.
    static func landing(for row: HomeAgent, in defaults: UserDefaults = .standard) -> SessionLanding? {
        let landing = BriefingEntry(storedIn: defaults).landing(
            for: .agentRow,
            briefingRow: BriefingRosterSeed(bootId: row.agent.bootId, paneId: row.agent.paneId))
        guard case .briefing = landing else { return nil }
        return landing
    }

    /// The saved agent row a Briefing row's stable key names on `profile`, or `nil`
    /// when the catalog no longer holds that exact boot and pane.
    static func agent(_ key: BriefingRosterKey, on profile: HostProfile,
                      in catalog: HostCatalog) -> HomeAgent? {
        catalog.observedAgents.first {
            $0.profile.id == profile.id && $0.agent.bootId == key.bootId &&
            $0.agent.paneId == key.paneId
        }
    }

    /// Whether one Briefing row already carries the local review marker.
    static func reviewed(_ key: BriefingRosterKey, on profile: HostProfile,
                         in catalog: HostCatalog) -> Bool {
        agent(key, on: profile, in: catalog)?.agent.marks?.settled == true
    }
}
