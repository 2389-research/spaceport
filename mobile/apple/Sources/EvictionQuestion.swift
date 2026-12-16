// ABOUTME: Holds the question an explicit session open answers before it discards a draft.
// ABOUTME: Reads the retained pair through SceneSessions and never opens on a stale answer.
import Foundation

/// How an open should land once its question is answered: the agent the person tapped, and whether
/// the session screen opens already browsing that session's ancestors.
struct SessionOpenRequest: Equatable {
    let agent: SeenAgent?
    let browseSession: Bool
}

/// One explicit open held at the two-session capacity question. Nothing has opened yet: confirming
/// runs the same `SceneSessions.open` the tap would have run, so the eviction is the one
/// `connection(for:)` performs, and cancelling leaves both sessions and their drafts alone.
struct EvictionQuestion: Equatable {
    /// The pair's own answer. A changed or emptied draft, a moved pane, a replaced attachment, a
    /// recreated connection or another intended session all refuse it.
    let approval: DraftLossOnOpen
    /// The pane the discarded draft was addressed to, when the draft names one. Display only: the
    /// approval's pane decides whether the answer is still current.
    let destination: String?
    let request: SessionOpenRequest
    /// The retained session that ends, named for the person rather than by its saved ID.
    let victim: HostProfile

    /// The question an explicit open asks, or `nil` when that open ends no draft and may proceed.
    /// Asking only reads the retained pair: no connection is created and nothing is discarded.
    @MainActor
    init?(opening profile: HostProfile, request: SessionOpenRequest, in sessions: SceneSessions) {
        guard let approval = sessions.eviction(opening: profile),
              let victim = sessions.evicted(for: profile) else { return nil }
        self.approval = approval
        destination = Self.destination(of: victim)
        self.request = request
        self.victim = victim.profile
    }

    /// The session the person asked to open.
    var opening: HostProfile { approval.opening }

    var title: String { "Open \(opening.session) and discard a draft?" }

    var confirmLabel: String { "Open and Discard" }

    /// A system alert carries one title, one message and its buttons, so the destination, a bounded
    /// preview of the draft and its attachment travel inside this message.
    var message: String {
        let victimLine = Self.label(victim)
        var lines = [
            "Spaceport keeps \(SceneSessions.retainedLimit) sessions connected. Opening "
                + "\(Self.label(opening)) ends the least recently used session, \(victimLine), "
                + "and discards its unsent draft.",
            "",
            victimLine
        ]
        if let destination { lines.append(destination) }
        if let preview = Self.preview(of: approval.loss.text) { lines.append("“\(preview)”") }
        if approval.loss.attachment != nil { lines.append("An attachment goes with it.") }
        return lines.joined(separator: "\n")
    }

    /// Whether the pair still answers with exactly this approval: the same least recent session
    /// holding the same draft, for the same intended session.
    @MainActor
    func stillApplies(in sessions: SceneSessions) -> Bool {
        sessions.stillEvicts(approval, opening: opening)
    }

    /// Whether the saved catalog still holds exactly the session this question opens. The question
    /// was asked against the catalog read at the tap, so a session removed or edited since then
    /// fails closed: opening it would attach to a target the person never asked for, and applying
    /// that catalog instead retires connections no question named (`DraftEnding.removal`).
    func stillSaved(in saved: [HostProfile]) -> Bool { saved.contains(opening) }

    /// The question that replaces a refused answer, or `nil` when the open now ends no draft. The
    /// refused approval is never replayed: reading the pair again either names the current draft or
    /// finds nothing left to lose, and nothing then opens on that old answer. The saved catalog is
    /// rechecked with `stillSaved(in:)` before this is called.
    @MainActor
    func askedAgain(in sessions: SceneSessions) -> EvictionQuestion? {
        EvictionQuestion(opening: opening, request: request, in: sessions)
    }

    private static func label(_ profile: HostProfile) -> String {
        "\(profile.hostname) · \(profile.session)"
    }

    @MainActor
    private static func destination(of victim: MobileConnection) -> String? {
        guard let label = victim.draft.destination?.label, !label.isEmpty else { return nil }
        return label
    }

    /// A system alert carries one paragraph, so a draft preview stops at one bounded line.
    private static let previewLength = 80

    /// The draft as one bounded line: the alert's own line structure survives whatever the draft
    /// holds, and only the preview travels — never the whole unsent text.
    private static func preview(of text: String) -> String? {
        let line = text.split(whereSeparator: \.isWhitespace).joined(separator: " ")
        guard !line.isEmpty else { return nil }
        return line.count > previewLength ? String(line.prefix(previewLength)) + "…" : line
    }
}
