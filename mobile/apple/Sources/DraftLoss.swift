// ABOUTME: Names the unsent draft that ending a session or reloading the catalog would discard.
// ABOUTME: Binds a person's answer to the exact connection, session, recipient, content and intent.
import Foundation

/// The endings that discard a session's in-memory draft: an explicit leave, capacity eviction, and
/// the saved catalog retiring a connection whose session was deleted or edited. Parking a session
/// or backgrounding the app keeps its draft, so neither asks.
enum DraftEnding: CaseIterable, Equatable {
    /// One more session than the window retains, so the oldest connection goes.
    case eviction
    /// The person ended the session themselves, as the app's Disconnect does.
    case leave
    /// The reloaded catalog no longer holds the saved session, so its connection retires.
    case removal
    /// The saved session now names a different profile, so opening that edit — or reloading the
    /// catalog that holds the edit — retires its older connection. No capacity limit is involved.
    case replacement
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

/// The intended profile and the draft opening it would discard. The loss records
/// whether the connection would be evicted for space or replaced after an edit.
/// An answer for one profile must not apply to another version of that profile.
struct DraftLossOnOpen: Equatable {
    let opening: HostProfile
    let loss: DraftLoss
}

/// The saved catalog a reload applies and every draft that applying it would discard. A reload
/// retires a connection whose saved session was deleted (`.removal`) or edited under the same ID
/// (`.replacement`), so it can end a draft before anything is opened. An answer for one catalog
/// must not apply to another.
struct DraftLossOnReconcile: Equatable {
    /// The saved sessions the preview was read against, without their order: the same saved
    /// sessions retire the same connections however the catalog lists them.
    let saved: Set<HostProfile>
    /// One entry per retiring connection that holds a draft, ordered by saved session so the same
    /// retirements read the same however the connections were opened.
    let losses: [DraftLoss]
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

    /// How a one-draft alert names the attachment, or `nil` when the draft carries none. The bytes
    /// stay in the draft.
    var attachmentLabel: String? {
        if let file { return "\(file.name) attached" }
        return image == nil ? nil : "Screenshot attached"
    }
}

extension DraftLoss {
    /// The draft as the question quotes it: the whole text when it fits, cut at `limit` with an
    /// ellipsis when it does not, so a long paste cannot bury the question. `text` keeps every
    /// character for the stale check.
    func preview(limit: Int) -> String {
        guard text.count > limit else { return text }
        return String(text.prefix(limit)) + "…"
    }
}
