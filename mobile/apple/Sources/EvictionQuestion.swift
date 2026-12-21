// ABOUTME: Holds the question an explicit session open answers before it discards a draft.
// ABOUTME: Reads the retained pair through SceneSessions and never opens on a stale answer.
import Foundation

/// How an open should land once its question is answered: the agent the person tapped, whether
/// the session screen opens already browsing that session's ancestors, and whether it opens on the
/// session's Briefing roster or its live terminal.
struct SessionOpenRequest: Equatable {
    let agent: SeenAgent?
    let browseSession: Bool
    let landing: SessionLanding

    init(agent: SeenAgent?, browseSession: Bool, landing: SessionLanding = .terminal) {
        self.agent = agent
        self.browseSession = browseSession
        self.landing = landing
    }
}

/// One explicit open held at a draft it would discard. Nothing has opened yet: confirming runs the
/// same `SceneSessions.open` the tap would have run, so the ending is the one `connection(for:)`
/// performs, and cancelling leaves both sessions and their drafts alone.
///
/// An explicit open reaches two endings and both ask here: the capacity eviction a session past
/// `SceneSessions.retainedLimit` needs, and the older connection a saved session retires under the
/// same ID after an edit. `approval.loss.ending` records which one an answer was given for, so a
/// capacity answer never opens an edit.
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

    /// The session the person asked to open.
    var opening: HostProfile { approval.opening }

    var title: String { "Open \(opening.session) and discard a draft?" }

    var confirmLabel: String { "Open and Discard" }

    /// A system alert carries one title, one message and its buttons, so the destination, a bounded
    /// preview of the draft and its attachment travel inside this message.
    var message: String {
        let victimLine = Self.label(victim)
        var lines = [endingLine(victimLine), "", victimLine]
        if let destination { lines.append(destination) }
        if let preview = Self.preview(of: approval.loss.text) { lines.append("“\(preview)”") }
        if approval.loss.attachment != nil { lines.append("An attachment goes with it.") }
        return lines.joined(separator: "\n")
    }

    /// What this open does to the session it names. The capacity sentence claims the two sessions
    /// Home keeps, which an edit's older connection never needs.
    private func endingLine(_ victimLine: String) -> String {
        switch approval.loss.ending {
        case .replacement:
            return "Opening \(Self.label(opening)) ends the older connection to \(victimLine) "
                + "and discards its unsent draft."
        case .eviction:
            return "Spaceport keeps \(SceneSessions.retainedLimit) sessions connected. Opening "
                + "\(Self.label(opening)) ends the least recently used session, \(victimLine), "
                + "and discards its unsent draft."
        case .leave, .removal:
            // A Disconnect and a catalog reload ask their own questions, and `stillApplies` refuses
            // an answer that carries either, so this line only keeps the ending switch exhaustive.
            return "Opening \(Self.label(opening)) ends \(victimLine) and discards its unsent draft."
        }
    }

    /// Whether the pair still answers with exactly this approval: the same session holding the same
    /// draft, ended the same way, for the same intended session.
    @MainActor
    func stillApplies(in sessions: SceneSessions) -> Bool {
        switch approval.loss.ending {
        case .eviction: return sessions.stillEvicts(approval, opening: opening)
        case .replacement: return sessions.stillReplaces(approval, opening: opening)
        // A Disconnect and a catalog reload have their own answers, so an open never carries them.
        case .leave, .removal: return false
        }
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

/// The initializer lives in an extension so the question can also be built from an approval a
/// caller already froze, exactly as `RemovalQuestion` and `DisconnectConfirmation` can.
extension EvictionQuestion {
    /// The question an explicit open asks, or `nil` when that open ends no draft and may proceed.
    /// Asking only reads the retained pair: no connection is created and nothing is discarded.
    @MainActor
    init?(opening profile: HostProfile, request: SessionOpenRequest, in sessions: SceneSessions) {
        guard let ending = Self.ending(opening: profile, in: sessions) else { return nil }
        approval = ending.approval
        destination = Self.destination(of: ending.victim)
        self.request = request
        victim = ending.victim.profile
    }

    /// The connection the open retires and the draft it holds, or `nil` when it retires no draft.
    /// The capacity victim is read first because that is the retirement `connection(for:)` performs
    /// first; an edited profile's older connection is the other. A scene holds at most
    /// `SceneSessions.retainedLimit` sessions, and the connection an edit replaces is already one of
    /// them, so the two endings never apply to the same open.
    @MainActor
    private static func ending(opening profile: HostProfile, in sessions: SceneSessions)
        -> (approval: DraftLossOnOpen, victim: MobileConnection)? {
        if let approval = sessions.eviction(opening: profile),
           let victim = sessions.evicted(for: profile) {
            return (approval, victim)
        }
        guard let approval = sessions.replacement(opening: profile),
              let victim = sessions.replaced(for: profile) else { return nil }
        return (approval, victim)
    }
}
