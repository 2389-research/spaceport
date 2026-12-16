// ABOUTME: Freezes the question a saved-session edit asks before its catalog write.
// ABOUTME: Binds the answer to the saved session, the name it saves and the draft it discards.
import Foundation

/// The question the edit sheet asks before a catalog write retires the saved session's retained
/// connection, which takes that connection's unsent draft with it. `SceneSessions.replacement(
/// opening:)` names the draft; the write stays with the caller, so a cancelled question writes
/// nothing and the sheet keeps the name the person typed.
///
/// The write is frozen exactly: the saved session the sheet read, the profile the write saves under
/// that saved session's ID, and the draft as it read. An edit to either one, or a catalog that no
/// longer holds the saved session, refuses the answer, so no name is saved over an edit the person
/// never saw and no draft goes that the question never named.
struct SavedSessionEditQuestion: Equatable {
    /// The saved session the sheet opened, exactly as its row read it.
    let saved: HostProfile
    /// The pair's own answer: the profile the write saves and the draft it discards. A changed or
    /// emptied draft, a moved pane, a replaced attachment, another session holding the same draft
    /// or a recreated connection for the same saved session all refuse it.
    let approval: DraftLossOnOpen
    /// The discarded draft's pane in the destination's own wording (`DraftDestination.label`), or
    /// `nil` before one was chosen.
    let destination: String?
    /// "Screenshot attached" or "<name> attached". The bytes stay in the draft.
    let attachment: String?
    /// Whether an earlier answer was refused because the connection or its draft changed under it.
    let askedAgain: Bool

    /// The most characters of the draft the question quotes: the bound the Disconnect question uses,
    /// because both quote one draft inside an alert's message. `loss.text` keeps every character for
    /// the stale check.
    static let previewLimit = DisconnectConfirmation.previewLimit

    /// The saved session as the write saves it: the same saved session under the new name.
    var renamed: HostProfile { approval.opening }

    /// The draft the write discards.
    var loss: DraftLoss { approval.loss }

    /// The draft's text as the question quotes it.
    var preview: String { loss.preview(limit: Self.previewLimit) }

    var title: String { "Save this edit and discard a draft?" }

    var confirmLabel: String { "Save and Discard" }

    /// The alert's message: what the write ends, then the draft the person answered about.
    var message: String {
        // A refused answer means the connection or the draft it holds moved on, so the note names
        // neither: a recreated connection keeps its text and still owes a fresh question.
        let note = askedAgain
            ? "Something changed after the last question. This is a new question about the "
                + "draft as it is now.\n\n"
            : ""
        var draft = ["\(saved.address.endpoint) · \(saved.session)"]
        if let destination { draft[0] += ", \(destination)" }
        if !loss.text.isEmpty { draft.append("“\(preview)”") }
        if let attachment { draft.append(attachment) }
        return note + "Saving the new name ends the older connection to "
            + "\(saved.address.endpoint) · \(saved.session) and discards its unsent draft. "
            + "The saved session keeps its place in Home.\n\n"
            + draft.joined(separator: "\n")
    }
}

extension SavedSessionEditQuestion {
    /// The question saving `renamed` over `saved` asks, or `nil` when the write discards no draft and
    /// may proceed. Asking only reads the retained pair: no connection is created and nothing is
    /// discarded. A session the sheet does not rename — an added one, or a name left unchanged —
    /// retires no connection, so it asks nothing either.
    @MainActor
    init?(renaming saved: HostProfile, to renamed: HostProfile, in sessions: SceneSessions,
          askedAgain: Bool = false) {
        guard saved.id == renamed.id,
              let approval = sessions.replacement(opening: renamed),
              let victim = sessions.replaced(for: renamed)
        else { return nil }
        let label = victim.draft.destination?.label
        self.init(saved: saved, approval: approval, destination: label?.isEmpty == false ? label : nil,
                  attachment: victim.draft.attachmentLabel, askedAgain: askedAgain)
    }

    /// Whether the write would still discard exactly this draft: an edited, emptied or sent draft, a
    /// moved pane, a replaced attachment, another session holding the same draft or a recreated
    /// connection for the same saved session all make the answer stale.
    @MainActor
    func stillApplies(in sessions: SceneSessions) -> Bool {
        sessions.stillReplaces(approval, opening: renamed)
    }

    /// Whether the saved catalog still holds exactly the session this question renames. The question
    /// was asked against the catalog the sheet read, so a session edited or removed since then fails
    /// closed: the write would save a name over something the person never saw.
    func stillSaved(in savedProfiles: [HostProfile]) -> Bool { savedProfiles.contains(saved) }

    /// The question that replaces a refused answer, or `nil` when the write now discards no draft.
    /// The refused approval is never replayed: reading the pair again either names the current draft
    /// or finds nothing left to lose, and no name is then saved on that old answer.
    @MainActor
    func askedAgain(in sessions: SceneSessions) -> SavedSessionEditQuestion? {
        SavedSessionEditQuestion(renaming: saved, to: renamed, in: sessions, askedAgain: true)
    }
}
