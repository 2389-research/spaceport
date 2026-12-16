// ABOUTME: Freezes the question an explicit Disconnect asks before a session's draft goes.
// ABOUTME: Names the draft as it read when asked and answers only that exact draft.
import Foundation

/// The question an explicit Disconnect shows before one session's unsent draft goes. It records
/// the exact saved session and owning connection the answer is about, together with the pane and
/// attachment as they read when it was asked, so a later change cannot rewrite the question.
struct DisconnectConfirmation: Equatable {
    let profile: HostProfile
    let loss: DraftLoss
    /// The draft's pane in the destination's own wording, or `nil` before one was chosen.
    let destination: String?
    /// "Screenshot attached" or "<name> attached". The bytes stay in the draft.
    let attachment: String?
    /// Whether an earlier answer was refused because the draft changed under it.
    let askedAgain: Bool

    static let title = "Disconnect and discard draft?"
    static let confirmTitle = "Disconnect and Discard"
}

/// What answering the explicit Disconnect question did.
enum DisconnectAnswer: Equatable {
    /// The approved saved session, owning connection and draft were still current, so it ended.
    case disconnected
    /// The draft changed under the answer, so nothing ended. `fresh` is the question for the
    /// current draft, or `nil` when no draft would be discarded anymore.
    case refused(DisconnectConfirmation?)
}

extension DisconnectConfirmation {
    /// The question for `connection`'s only draft, or `nil` when it holds none. Nothing is copied
    /// but the question's own wording: the draft stays the one store, so an edit after this reads
    /// as a stale answer rather than a second copy.
    @MainActor
    init?(connection: MobileConnection, askedAgain: Bool = false) {
        guard let loss = connection.draftLoss(on: .leave) else { return nil }
        let draft = connection.draft
        var attachment: String?
        if let file = draft.file { attachment = "\(file.name) attached" }
        else if draft.image != nil { attachment = "Screenshot attached" }
        self.init(profile: connection.profile, loss: loss,
                  destination: draft.destination.map { destination in
                      [destination.path, destination.name].filter { !$0.isEmpty }.joined(separator: " › ")
                  },
                  attachment: attachment, askedAgain: askedAgain)
    }

    /// The alert's message: what Disconnect ends, then the draft the person answered about.
    var message: String {
        let note = askedAgain
            ? "The draft changed after the last question. This is a new question about the current text.\n\n"
            : ""
        var draft = ["\(profile.address.endpoint) · \(profile.session)"]
        if let destination { draft[0] += ", \(destination)" }
        if !loss.text.isEmpty { draft.append("“\(loss.text)”") }
        if let attachment { draft.append(attachment) }
        return note + "Disconnecting from \(profile.address.endpoint) · \(profile.session) "
            + "discards 1 unsent draft. Its Herdr session keeps running on the host.\n\n"
            + draft.joined(separator: "\n")
    }
}
