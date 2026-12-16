// ABOUTME: Freezes the question an explicit saved-session removal asks before its catalog write.
// ABOUTME: Names the draft as it read when asked and lets only that exact draft go.
import Foundation

/// The question an explicit saved-session removal asks before the catalog write that retires the
/// saved session's retained connection. `SceneSessions.removalQuestion(_:)` asks it; the write
/// itself stays with the caller, so a cancelled question writes nothing and discards nothing.
///
/// The removal is frozen exactly: the saved session the row named, the connection holding its
/// draft, and the draft as it read. An edit to either one refuses the answer, so nothing is
/// removed and no draft goes that the person never saw.
struct RemovalQuestion: Equatable {
    /// The saved session the write removes, exactly as the row read it.
    let profile: HostProfile
    /// The draft the write would discard, bound to the saved session and the owning connection.
    let loss: DraftLoss
    /// The draft's pane in the destination's own wording (`DraftDestination.label`), or `nil`
    /// before one was chosen.
    let destination: String?
    /// "Screenshot attached" or "<name> attached". The bytes stay in the draft.
    let attachment: String?
    /// Whether an earlier answer was refused because the connection or its draft changed under it.
    let askedAgain: Bool

    /// The most characters of the draft the question quotes: the bound the Disconnect question
    /// uses, because both quote one draft inside an alert's message. `loss.text` keeps every
    /// character for the stale check.
    static let previewLimit = DisconnectConfirmation.previewLimit

    /// The draft's text as the question quotes it.
    var preview: String { loss.preview(limit: Self.previewLimit) }

    var title: String { "Remove \(profile.session) and discard its draft?" }

    var confirmLabel: String { "Remove and Discard" }

    /// The alert's message: what the removal ends, then the draft the person answered about.
    var message: String {
        // A refused answer means the connection or the draft it holds moved on, so the note names
        // neither: a recreated connection keeps its text and still owes a fresh question.
        let note = askedAgain
            ? "Something changed after the last question. This is a new question about the "
                + "draft as it is now.\n\n"
            : ""
        var draft = ["\(profile.address.endpoint) · \(profile.session)"]
        if let destination { draft[0] += ", \(destination)" }
        if !loss.text.isEmpty { draft.append("“\(preview)”") }
        if let attachment { draft.append(attachment) }
        return note + "Removing \(profile.session) from this device ends its retained session and "
            + "discards 1 unsent draft. Its Herdr session keeps running on the host.\n\n"
            + draft.joined(separator: "\n")
    }
}

extension RemovalQuestion {
    /// The question for the draft `connection` holds, or `nil` when it holds none. Nothing is
    /// copied but the question's own wording: the draft stays the one store, so an edit after this
    /// reads as a stale answer rather than a second copy.
    @MainActor
    init?(connection: MobileConnection, removing profile: HostProfile, askedAgain: Bool = false) {
        guard let loss = connection.draftLoss(on: .removal) else { return nil }
        self.init(profile: profile, loss: loss, destination: connection.draft.destination?.label,
                  attachment: connection.draft.attachmentLabel, askedAgain: askedAgain)
    }

    /// Whether the write would still discard exactly this draft: an edited, emptied or sent draft,
    /// a moved pane, a replaced attachment, another session holding the same draft or a recreated
    /// connection for the same saved session all make the answer stale.
    @MainActor
    func stillApplies(in sessions: SceneSessions) -> Bool {
        sessions.draftLoss(removing: profile) == loss
    }

    /// Whether the saved catalog still holds exactly the session this question removes. The
    /// question was asked against the catalog read at the tap, so a session edited or removed
    /// since then fails closed: the write would remove something the person never saw.
    func stillSaved(in saved: [HostProfile]) -> Bool { saved.contains(profile) }

    /// The question that replaces a refused answer, or `nil` when the removal now ends no draft.
    /// The refused approval is never replayed: reading the pair again either names the current
    /// draft or finds nothing left to lose, and nothing is then written on that old answer.
    @MainActor
    func askedAgain(in sessions: SceneSessions) -> RemovalQuestion? {
        sessions.removalQuestion(profile, askedAgain: true)
    }
}
