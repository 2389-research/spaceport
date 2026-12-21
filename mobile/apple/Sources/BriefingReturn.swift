// ABOUTME: Keeps one Briefing visit left for a Terminal in memory until the return.
// ABOUTME: Restores each part on its own stable key; a changed generation or boot keeps nothing.
import Foundation

/// One Briefing visit a person left for a Terminal, kept in memory for their return.
///
/// Returning to Briefing should put someone back where they left: the row they
/// had chosen and its detail, where the roster was reading, and the conversation
/// their unsent text belonged to. Every part is named by the stable
/// ``BriefingRosterKey`` the projection published rather than by a row number,
/// because the roster is ordered by what changed and is expected to move while
/// the person is away. A row that moved is still the row; a place that was
/// replaced, and another connection generation or daemon boot, keep nothing
/// rather than carrying a part to a neighbour.
///
/// The record lives only in memory. It holds no terminal cells and no draft
/// text — the text stays in the connection's own `TerminalDraft` — and it is
/// never written anywhere, so a restart loses it. Nothing here focuses, resizes,
/// attaches, sends, replays or marks anything reviewed. A restored draft target
/// is not permission to send the text it belongs to: the draft's own
/// `TerminalDraft.canSend(to:)` gate revalidates the live input target before
/// anything leaves.
///
/// This is the Swift counterpart of `spaceport_client::briefing_return` and the
/// desktop window's `briefing::return_path`, with the phone projection's own
/// key — saved connection, daemon boot and pane — in place of the provider
/// conversation identity the phone does not publish.
struct BriefingReturn: Equatable {
    /// The connection generation the visit was read in.
    let generation: UUID
    /// The row the person chose, and the session this visit was reading.
    let selection: BriefingRosterKey
    /// The roster's reading position when the person left: the row drawn at the
    /// top of the list, or `nil` when the list named none.
    let anchor: BriefingRosterKey?
    /// Whether the compact layout was showing the chosen row's detail.
    let detail: Bool
    /// The conversation the person's unsent text belonged to, or `nil` when no
    /// draft named this visit's own pane.
    let draft: BriefingRosterKey?

    init(generation: UUID, selection: BriefingRosterKey, anchor: BriefingRosterKey? = nil,
         detail: Bool = false, draft: BriefingRosterKey? = nil) {
        self.generation = generation
        self.selection = selection
        self.anchor = anchor
        self.detail = detail
        self.draft = draft
    }

    /// What the projection in hand and the current connection generation still
    /// keep of this visit.
    ///
    /// Every part is resolved on its own key, so a kept selection never pulls a
    /// draft with it, and the detail flag comes back only with the selection it
    /// belonged to.
    struct Restored: Equatable {
        /// The row to select again, or `nil` when the live reading no longer lists
        /// that place exactly once.
        let selection: BriefingRosterKey?
        /// The roster's reading position, or `nil` when its row is gone.
        let anchor: BriefingRosterKey?
        /// Whether the compact detail comes back; only with the selection it belonged to.
        let detail: Bool
        /// The conversation the unsent text belongs to; a target, never permission to send.
        let draft: BriefingRosterKey?
    }

    /// The same visit, naming the conversation the unsent draft `draft` belongs to
    /// when it is non-empty and addressed to this visit's own pane in `view`. A
    /// draft for another pane, a popup or another boot names nothing here; its
    /// text stays with the connection's own draft.
    func notingDraft(_ draft: TerminalDraft, in view: MobileView?) -> BriefingReturn {
        guard !draft.isEmpty, let target = draft.destination?.target, target.popupId == nil,
              target.bootId == selection.bootId, target.paneId == selection.paneId,
              view?.bootId == target.bootId else { return self }
        return BriefingReturn(generation: generation, selection: selection, anchor: anchor,
                              detail: detail, draft: selection)
    }

    /// What `view` in `generation` still keeps of this visit.
    ///
    /// Another connection generation, another host or daemon boot, a roster
    /// reading not yet taken, or a place the projection lists zero or more than
    /// once keeps nothing: a replacement is never offered to a neighbouring row,
    /// and a changed generation or boot never inherits a sendable draft target.
    func restore(in view: MobileView?, generation: UUID) -> Restored {
        let nothing = Restored(selection: nil, anchor: nil, detail: false, draft: nil)
        guard generation == self.generation, let view,
              let stamp = view.rosterObservedAtMs, stamp > 0,
              view.bootId == selection.bootId,
              view.observations.allSatisfy({ $0.host == selection.host }) else { return nothing }
        let listed: (BriefingRosterKey) -> Bool = { key in
            key.bootId == view.bootId
                && BriefingRosterSelection(selecting: key, in: view, generation: generation) != nil
        }
        let kept = listed(selection) ? selection : nil
        return Restored(selection: kept,
                        anchor: anchor.flatMap { listed($0) ? $0 : nil },
                        detail: kept == nil ? false : detail,
                        draft: draft.flatMap { listed($0) ? $0 : nil })
    }
}

/// The one Briefing visit a connection left for a Terminal, kept in memory until
/// the person comes back to Briefing.
///
/// A later leave replaces the visit left before it, because one Terminal visit
/// is open at a time, and a return is answered once: ``take()`` spends the
/// record, so coming back a second time cannot offer the same selection or draft
/// to a row that by then shows something else.
struct BriefingReturnPath: Equatable {
    /// The visit waiting for its return, or `nil` until one is left and again
    /// once it is taken.
    private(set) var pending: BriefingReturn?

    /// Keeps `visit` for the person's return, replacing any earlier visit.
    mutating func leave(_ visit: BriefingReturn) {
        pending = visit
    }

    /// The visit waiting for its return, spent as it is read, or `nil` when none
    /// was left.
    mutating func take() -> BriefingReturn? {
        defer { pending = nil }
        return pending
    }

    /// Ends a leave whose Terminal never opened, so no return restores a visit
    /// the person did not leave.
    mutating func forget() {
        pending = nil
    }
}
