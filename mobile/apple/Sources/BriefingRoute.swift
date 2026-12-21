// ABOUTME: Validates a Briefing selection against the projection in hand before its pane is visited.
// ABOUTME: Carries the caller's own return anchor back, and names what made a destination unusable.
import Foundation

/// Why a Briefing selection names no pane to visit in the projection in hand.
///
/// Every case is decided from the projection alone, so a refusal happens before
/// any request leaves the phone: nothing here focuses, resizes, attaches to,
/// spawns or writes to a terminal, and a destination that cannot be verified is
/// refused rather than replaced by a nearby reading
/// (`docs/briefing-routes.md` §4).
enum BriefingRouteRefusal: Equatable {
    /// The projection was read in another connection generation than the one
    /// this choice was made in, so it is not the connection the person chose in.
    case otherGeneration

    /// The projection's readings were taken over another saved connection, so
    /// this pane id names a session on another host.
    case otherHost

    /// The projection belongs to another daemon boot, so the pane id it lists
    /// names another session even on the same connection.
    case otherBoot

    /// The connection has ended, so what the projection holds is the last
    /// report rather than a current one.
    case offline

    /// The projection lists this choice's place no times: the session is gone,
    /// and a missing reading is never guessed.
    case noReading

    /// The projection lists this choice's place, or the pane it names, more
    /// than once, so no reading is preferred and no single pane is chosen.
    case duplicate

    /// The projection lists the pane but does not place it under exactly one
    /// tab and workspace, so there is no path of ids to it.
    case unplacedPane
}

extension BriefingRouteRefusal {
    /// Why this selection has no Terminal to open, in this client's own words.
    ///
    /// Each reason says what changed, so a person chooses the row again or opens
    /// it themselves; none of them suggests another pane.
    var statement: String {
        switch self {
        case .otherGeneration: "This row was read on another connection. Choose it again."
        case .otherHost: "This row was read on another host. Choose it again."
        case .otherBoot: "The host restarted its session service. Choose the session again."
        case .offline: "Terminal needs an active, verified connection."
        case .noReading: "This session is no longer listed."
        case .duplicate: "This session is listed twice, so no single pane is chosen."
        case .unplacedPane: "This pane is not in exactly one tab and workspace."
        }
    }
}

/// The exact pane one Briefing selection visits, and the way back to that
/// selection.
///
/// The route holds the projection's own ``GoToPane`` — the workspace, tab and
/// pane values the daemon listed — so visiting it asks for the destination the
/// other lists already use. Its identity is the place and its boot, never a
/// title, an agent name, a status or the view's focus: the route is the same
/// whether the daemon reported the pane as focused or not, and nothing here
/// reads either.
///
/// `Anchor` is the caller's own description of where the person was in the
/// roster. It is carried unchanged and never read, so returning puts the person
/// back where they chose or nowhere: this type cannot invent a position from a
/// display name, an index or the focused pane.
struct BriefingRoute<Anchor> {
    /// The choice this route was made for.
    let selection: BriefingRosterSelection

    /// The exact destination that choice resolves to in the projection.
    let pane: GoToPane

    /// Where the person was in the roster when they chose, as the caller
    /// described it.
    let anchor: Anchor

    /// The daemon boot the destination's pane id belongs to, as an existing
    /// navigation request takes it.
    var bootId: String { selection.key.bootId }
}

/// What a Briefing selection comes to in the projection in hand: the route to
/// visit, or the reason it cannot be visited.
enum BriefingRouteOutcome<Anchor> {
    /// The exact pane to visit, and the way back to this selection.
    case ready(BriefingRoute<Anchor>)

    /// The selection cannot be visited; the reason says what changed.
    case refused(BriefingRouteRefusal)
}

extension BriefingRouteOutcome {
    /// The route `selection` becomes in `view` for the connection `generation`,
    /// carrying `anchor` for the way back, or the reason there is none.
    ///
    /// The checks run in one place so that entering and returning agree: which
    /// connection, host and boot the projection describes, whether it still
    /// holds a current reading of the place exactly once, and whether that
    /// place is the one tab and workspace path the destination needs. Reading
    /// them sends nothing and moves no focus.
    init(selecting selection: BriefingRosterSelection, in view: MobileView,
         generation: UUID, anchor: Anchor) {
        guard selection.isIn(generation: generation) else {
            self = .refused(.otherGeneration)
            return
        }
        // One view is one connection, so every reading it publishes names the
        // same saved connection. A reading from another one means this
        // projection cannot answer for the choice, and an empty roster answers
        // for nothing.
        guard view.observations.allSatisfy({ $0.host == selection.key.host }) else {
            self = .refused(.otherHost)
            return
        }
        guard view.bootId == selection.key.bootId else {
            self = .refused(.otherBoot)
            return
        }
        guard !view.disconnected, view.hostChallenge == nil else {
            self = .refused(.offline)
            return
        }
        guard let stamp = view.rosterObservedAtMs, stamp > 0 else {
            self = .refused(.noReading)
            return
        }
        guard let reading = selection.resolve(in: view, generation: generation) else {
            let listed = view.observations.contains { BriefingRosterKey($0) == selection.key }
            self = .refused(listed ? .duplicate : .noReading)
            return
        }
        // A reading that says its connection had ended is the last report even
        // when the projection has not marked itself disconnected.
        guard reading.reading == .reported else {
            self = .refused(.offline)
            return
        }
        guard let pane = exactlyOne(view.panes, named: selection.key.paneId, by: { $0.id }) else {
            let listed = view.panes.contains { $0.id == selection.key.paneId }
            self = .refused(listed ? .duplicate : .unplacedPane)
            return
        }
        guard !pane.tabId.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
              let tab = exactlyOne(view.tabs, named: pane.tabId, by: { $0.id }),
              !tab.workspaceId.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
              let workspace = exactlyOne(view.workspaces, named: tab.workspaceId, by: { $0.id }) else {
            self = .refused(.unplacedPane)
            return
        }
        self = .ready(BriefingRoute(selection: selection,
                                    pane: GoToPane(workspace: workspace, tab: tab, pane: pane),
                                    anchor: anchor))
    }
}

extension BriefingRoute {
    /// The same selection and anchor again, when `view` still names this
    /// route's place for `generation`.
    ///
    /// Returning runs every check the visit ran, so a roster that moved on — a
    /// restarted daemon, a replaced connection, a dropped or duplicated
    /// reading, a pane that left its tab — comes back refused with its anchor
    /// unclaimed instead of restoring a position nothing names.
    func returning(in view: MobileView, generation: UUID) -> BriefingRouteOutcome<Anchor> {
        BriefingRouteOutcome(selecting: selection, in: view, generation: generation, anchor: anchor)
    }
}

/// The one element of `items` with this identity, or `nil` when they name it
/// none or more than once.
///
/// Two listings of one id name neither: no rule here prefers the first listing
/// over the later one.
private func exactlyOne<Element>(_ items: [Element], named id: String,
                                 by identity: (Element) -> String) -> Element? {
    var found: Element?
    for item in items where identity(item) == id {
        guard found == nil else { return nil }
        found = item
    }
    return found
}
