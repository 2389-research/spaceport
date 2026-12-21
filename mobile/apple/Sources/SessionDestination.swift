// ABOUTME: Names where one iOS session visit lands in Home's navigation stack.
// ABOUTME: Keeps the screen identity landing-aware so a Briefing tap reaches an open session.
import Foundation

/// The agent row a Briefing visit began at: the daemon boot and pane the row was
/// seen at.
///
/// The roster joins these parts with the live projection's own reading and
/// selects that exact row. A same-named neighbour, another boot's pane id or a
/// row index is never selected in its place.
struct BriefingRosterSeed: Hashable {
    let bootId: String
    let paneId: String

    /// Whether this seed names the place `key` names.
    func names(_ key: BriefingRosterKey) -> Bool {
        key.bootId == bootId && key.paneId == paneId
    }
}

/// What one session presentation opens on: its live terminal, or the session's
/// Briefing roster with the terminal still a separate step.
enum SessionLanding: Hashable {
    case terminal
    /// The Briefing roster, selecting the agent row the visit began at when one
    /// is named.
    case briefing(row: BriefingRosterSeed?)

    /// The agent row a Briefing landing starts from, if the visit named one.
    var briefingRow: BriefingRosterSeed? {
        if case let .briefing(row) = self { return row }
        return nil
    }
}

/// Where one session visit lands in Home's navigation stack.
///
/// The stack keys the session screen by this value, so the landing and the
/// Briefing row are part of the destination's identity and an open screen keeps
/// the landing it was opened with.
struct SessionDestination: Hashable {
    /// The presented session's identity, which the navigation stack keeps as
    /// the presentation it belongs to.
    let presentation: UUID

    /// Whether the session screen opens already browsing its ancestors.
    let browseSession: Bool

    /// What the screen opens on.
    let landing: SessionLanding

    /// Whether this open replaces the session route last on the stack.
    ///
    /// Another session, or the same session with another landing or Briefing
    /// row, replaces the route so the destination identity changes and the
    /// screen lands where this visit asked. A repeat of the presentation and
    /// landing already on the stack keeps the route it has.
    func replaces(_ last: SessionDestination?) -> Bool {
        guard let last else { return true }
        return last.presentation != presentation || last.landing != landing
    }
}
