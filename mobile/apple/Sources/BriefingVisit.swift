// ABOUTME: Owns the one Briefing visit a roster is showing: its exact row and the way back.
// ABOUTME: Answers reading a retained detail apart from entering that row's Terminal.
import Foundation

/// The row a person chose in the Briefing roster, and where they were in that
/// roster when they chose it.
///
/// The two are kept together because a position on its own says nothing about
/// where a person was reading, and because a return puts back the row and its
/// position or neither of them. `Anchor` is the caller's own description of
/// that position — a row index, a query, whatever the list needs — carried
/// unchanged and never read here, so nothing in this type invents a place to
/// come back to.
struct BriefingVisitChoice<Anchor>: Equatable where Anchor: Equatable {
    /// The exact place the person chose, and the connection generation that
    /// offered it.
    let selection: BriefingRosterSelection

    /// Where the person was in the roster, as the caller described it.
    let anchor: Anchor
}

/// The one Briefing visit the roster in hand is showing.
///
/// A tap names a place and nothing else. This type binds that place to the
/// connection generation the roster was read in and keeps it beside the
/// caller's own anchor for the return. It then answers two separate questions
/// from the projection in hand: whether the chosen row's detail can be read
/// now — a connection that has ended still holds the last report, and reading
/// it is what the person can still do — and whether its Terminal can be
/// entered, which needs a current, verified and unambiguous pane.
///
/// Choosing a row opens nothing. No session is focused, resized, attached to,
/// captured or written here, no request leaves the phone, and the projection is
/// only read: entering a Terminal stays the caller's own deliberate step,
/// through the navigation route the rest of the app already uses. A tap the
/// projection does not confirm — a place it lists twice, a place it no longer
/// lists, a selection from one connection ago — is refused, so the visit keeps
/// what it had rather than sliding to a nearby row.
struct BriefingVisit<Anchor> {
    /// The row the person chose and the way back to it, or `nil` until they
    /// choose one.
    private(set) var chosen: BriefingVisitChoice<Anchor>?

    /// A visit with no row chosen: the roster is showing and its person has not
    /// tapped one.
    init() {
        chosen = nil
    }

    /// Records the exact row `key` names — the key a prepared row
    /// ``BriefingRosterRow`` carries and the roster's own `select` callback
    /// hands back — drawn in `drawnIn` and still current in `generation`, and keeps `anchor` for
    /// the return. Answers the selection recorded, or `nil` when the projection
    /// in hand lists that place none or more than once, in which case nothing
    /// about the visit changes.
    ///
    /// The key is compared as the place it is — saved connection, daemon boot
    /// and pane — never by a title, an agent name, a status or the view's
    /// focus, so a status change is the same row and a pane id reused in
    /// another boot is not. Recording sends nothing and moves no focus; it is
    /// what the caller then reads a detail from and asks a route for.
    @discardableResult
    mutating func choose(_ key: BriefingRosterKey, in view: MobileView, generation: UUID,
                         drawnIn: UUID, from anchor: Anchor) -> BriefingRosterSelection? {
        guard drawnIn == generation, let stamp = view.rosterObservedAtMs, stamp > 0 else { return nil }
        guard let selection = BriefingRosterSelection(selecting: key, in: view,
                                                      generation: generation) else {
            return nil
        }
        chosen = BriefingVisitChoice(selection: selection, anchor: anchor)
        return selection
    }

    /// The route that enters the chosen row's Terminal in the projection in
    /// hand, or the reason it may not be entered; `nil` while no row is chosen.
    ///
    /// Ask it when the person deliberately opens the Terminal and again when
    /// they come back from it: the answer carries the row and the caller's own
    /// anchor, so both moments put them at the same place. Every check the
    /// choice was made under is made again, so another connection generation
    /// refuses as ``BriefingRouteRefusal/otherGeneration``, and a replaced,
    /// ended, duplicated or unplaced pane refuses with the reason that fits
    /// instead of opening whatever pane now answers to that id.
    func route(in view: MobileView, generation: UUID) -> BriefingRouteOutcome<Anchor>? {
        guard let chosen else { return nil }
        return BriefingRouteOutcome(selecting: chosen.selection, in: view,
                                    generation: generation, anchor: chosen.anchor)
    }

    /// The prepared row the chosen session's detail reads — the same reading and
    /// age the roster prepared — or `nil` while no row is chosen, in another
    /// connection generation, or once the projection in hand no longer lists
    /// that place exactly once.
    ///
    /// Reading the detail is not permission to enter the Terminal. An ended
    /// connection, a challenged host or a retained report leaves the last
    /// reading to read, stated as not reachable rather than as the status it
    /// kept, and only ``route(in:generation:)`` decides whether the pane may be
    /// opened. Nothing here draws, focuses, attaches to or sends.
    func detail(in view: MobileView, generation: UUID, at nowMs: UInt64) -> BriefingRosterRow? {
        guard let chosen, chosen.selection.isIn(generation: generation) else { return nil }
        guard case let .prepared(rows, _, _) = BriefingRosterRows(view, at: nowMs) else {
            return nil
        }
        return rows.first { $0.key == chosen.selection.key }
    }
}
