// ABOUTME: Names the unsent draft that ending a session would discard before it is lost.
// ABOUTME: Binds a person's answer to the exact connection, session, recipient, content and intent.
import Foundation

/// The two endings that discard a session's in-memory draft: an explicit leave and capacity
/// eviction. Parking a session or backgrounding the app keeps its draft, so neither asks.
enum DraftEnding: CaseIterable, Equatable {
    /// One more session than the window retains, so the oldest connection goes.
    case eviction
    /// The person ended the session themselves, as the app's Disconnect does.
    case leave
}

/// The pane a draft was addressed to, without its input epoch.
/// The epoch authorizes keystrokes rather than naming a destination
/// (`docs/briefing-routes.md` §3), so renewing it for the same pane keeps an answer valid.
struct DraftPane: Equatable {
    let connection: UInt64
    let bootId: String
    let paneId: String
    let popupId: String?

    init(_ target: InputTarget) {
        connection = target.connection
        bootId = target.bootId
        paneId = target.paneId
        popupId = target.popupId
    }
}

/// The one connection that owns a draft. A saved session names a host entry, not a live
/// connection, so a recreated connection for the same session owns a different draft even
/// when its text, pane and attachment match. It never leaves memory.
struct DraftOwner: Equatable {
    private let id = UUID()
    init() {}
}

/// One draft a person must agree to lose. It copies only what the answer is about, never a
/// second draft: the session's `TerminalDraft` stays the one store, so a later edit is visible.
struct DraftLoss: Equatable {
    let session: HostProfile.ID
    let owner: DraftOwner
    let ending: DraftEnding
    let pane: DraftPane?
    /// `DraftFile.id` or `DraftImage.id`. The bytes stay in the draft.
    let attachment: UUID?
    let text: String
}

/// One capacity eviction a person must agree to: the session they meant to open and the draft
/// that opening it would end. Keeping the two together stops an answer about one newcomer from
/// opening another, and stops an edited profile from reusing an answer about its earlier self.
struct DraftEviction: Equatable {
    /// The profile the person meant to open, whole: editing it after the question asks again.
    let opening: HostProfile
    let loss: DraftLoss
}

extension DraftLoss {
    /// The question to ask before `ending`, or `nil` when no draft would be lost.
    static func asking(before ending: DraftEnding, session: HostProfile.ID, owner: DraftOwner,
                       draft: TerminalDraft) -> DraftLoss? {
        guard !draft.isEmpty else { return nil }
        return DraftLoss(session: session, owner: owner, ending: ending, pane: draft.pane,
                         attachment: draft.file?.id ?? draft.image?.id, text: draft.text)
    }

    /// Whether the connection would still ask this exact question: an edit, a new recipient,
    /// a replaced attachment, the draft leaving for its terminal, another session holding
    /// the same draft, or a recreated connection for the same saved session all make the
    /// answer stale. Re-asking compares the bound session and owning connection too, so
    /// nothing here keeps a second copy of the draft.
    @MainActor
    func stillApplies(to connection: MobileConnection) -> Bool {
        connection.draftLoss(on: ending) == self
    }
}

extension TerminalDraft {
    /// The pane this draft was addressed to, if it has one yet.
    var pane: DraftPane? { destination.map { DraftPane($0.target) } }
}
