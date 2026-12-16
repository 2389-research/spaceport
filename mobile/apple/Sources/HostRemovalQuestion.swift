// ABOUTME: Freezes the question an explicit saved-host removal asks before its catalog write.
// ABOUTME: Names the host, its saved sessions and every draft, as one batch the answer is bound to.
import Foundation

/// The question an explicit saved-host removal asks before the catalog write that retires every
/// session the host groups. `SceneSessions.removalPreflight(removing:from:)` answers it; the write
/// stays with the caller, so a cancelled question writes nothing and discards nothing.
///
/// A system alert carries one message, so a question that must list several drafts is drawn as the
/// app's own card (`HostRemovalQuestionCard`). The card reads every word it shows from this type,
/// and the count in the title comes from `drafts`, so the count and the list cannot disagree.
struct HostRemovalQuestion: Equatable {
    /// The batch the write removes, frozen exactly: the saved host, its sessions and every loss.
    let preflight: HostRemovalPreflight
    /// Whether an earlier answer was refused because a draft or the catalog changed under it.
    let askedAgain: Bool

    /// The question removing `host` asks, or `nil` when the write would discard no unsent draft and
    /// today's plain dialog may go ahead. Asking discards nothing.
    @MainActor
    init?(removing host: SavedHost, from catalog: HostCatalog, in sessions: SceneSessions,
          askedAgain: Bool = false) {
        guard let preflight = sessions.removalPreflight(removing: host, from: catalog) else { return nil }
        self.init(preflight: preflight, askedAgain: askedAgain)
    }

    init(preflight: HostRemovalPreflight, askedAgain: Bool = false) {
        self.preflight = preflight
        self.askedAgain = askedAgain
    }

    /// The most characters each draft's line quotes: the bound the single-draft removal question
    /// uses, because both quote one draft per block. `DraftLoss.text` keeps every character for the
    /// stale check.
    static let previewLimit = RemovalQuestion.previewLimit

    /// The saved host the write removes, named as its details screen names it.
    var hostTitle: String { preflight.host.title }

    var title: String {
        "Remove \(hostTitle) and discard \(Self.count(drafts.count, "draft"))?"
    }

    var confirmLabel: String { "Remove and Discard" }

    /// What the removal does, before the list: the sessions it ends and the drafts it takes with
    /// them. The count and the names come from the batch, so neither can outrun the list.
    var message: String {
        let note = askedAgain ? Self.askedAgainNote : ""
        return note + "Removing \(hostTitle) from this device ends its "
            + "\(Self.count(preflight.profiles.count, "saved session")) and discards "
            + "\(Self.count(drafts.count, "unsent draft")) on "
            + "\(Self.listWords(drafts.map(\.session))). Herdr keeps running on the host."
    }

    /// What the list says it is, so a screen reader can name the group before its lines.
    var draftsLabel: String { "\(Self.count(drafts.count, "draft")) that will be discarded" }

    /// One line per draft the write would discard, in the batch's own order.
    var drafts: [HostRemovalDraft] {
        preflight.profiles.compactMap { profile in
            guard let loss = preflight.losses.first(where: { $0.session == profile.id }) else { return nil }
            return HostRemovalDraft(id: profile.id, session: profile.session,
                                    endpoint: profile.address.endpoint,
                                    preview: loss.preview(limit: Self.previewLimit),
                                    attached: loss.attachment != nil)
        }
    }

    /// Whether the write would still discard exactly these drafts. An edited, emptied or sent draft,
    /// a moved pane, a replaced attachment, another connection holding the same draft or a recreated
    /// connection for any of the host's sessions all make the answer stale.
    @MainActor
    func stillApplies(in sessions: SceneSessions) -> Bool { preflight.stillApplies(in: sessions) }

    /// Whether the saved catalog still holds exactly this host and exactly the sessions it grouped.
    /// A row that moved, a session renamed under the same ID or a session added to the group fails
    /// closed, so the write never removes something the person never saw.
    func stillSaved(in catalog: HostCatalog) -> Bool { preflight.stillSaved(in: catalog) }

    /// The question that replaces a refused answer, or `nil` when the removal now ends no draft.
    /// The refused approval is never replayed: reading the group again either names the drafts as
    /// they are now or finds nothing left to lose.
    @MainActor
    func askedAgain(in sessions: SceneSessions, from catalog: HostCatalog) -> HostRemovalQuestion? {
        preflight.askedAgain(in: sessions, from: catalog)
            .map { HostRemovalQuestion(preflight: $0, askedAgain: true) }
    }

    /// Why a refused answer came back. It names no cause, so it reads the same for an edited draft
    /// and for a recreated connection holding an identical one.
    private static let askedAgainNote = "Something changed after the last question. This is a new "
        + "question about the drafts as they are now.\n\n"

    private static func count(_ number: Int, _ noun: String) -> String {
        "\(number) \(noun)\(number == 1 ? "" : "s")"
    }

    /// The session names as one phrase: "api", "api and web", "api, web and runner".
    private static func listWords(_ names: [String]) -> String {
        guard let last = names.last else { return "no saved session" }
        guard names.count > 1 else { return last }
        return names.dropLast().joined(separator: ", ") + " and " + last
    }
}

/// One draft the question lists: the saved session it belongs to and the draft as the question
/// quotes it. Only the bounded preview travels; the text stays in its draft, so a later edit is
/// what makes the answer stale.
struct HostRemovalDraft: Identifiable, Equatable {
    /// The saved session holding the draft. One connection holds one draft, so this is unique.
    let id: HostProfile.ID
    /// The session's name, as Home names it.
    let session: String
    /// The host the session connects to, as its details screen names it.
    let endpoint: String
    /// The draft's text as the list quotes it, cut at `HostRemovalQuestion.previewLimit`.
    let preview: String
    /// Whether a file or screenshot goes with the draft. The bytes stay in the draft.
    let attached: Bool

    /// "build-7.invalid · api", the way the removal names the session.
    var heading: String { "\(endpoint) · \(session)" }

    /// The attachment line, or `nil` when the draft carries none.
    var attachment: String? { attached ? "An attachment goes with it." : nil }

    /// One line of the list, in reading order, for a screen reader.
    var accessibilityLabel: String {
        [heading, preview.isEmpty ? nil : "“\(preview)”", attachment].compactMap { $0 }
            .joined(separator: ", ")
    }
}
