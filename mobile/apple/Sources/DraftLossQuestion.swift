// ABOUTME: Holds the one draft-loss question every ending that discards an unsent draft asks.
// ABOUTME: Names the action, the drafts it would lose and the wording, and refuses a stale answer.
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

/// What answering the explicit Disconnect question did.
enum DisconnectAnswer: Equatable {
    /// The approved saved session, owning connection and draft were still current, so it ended.
    case disconnected
    /// The connection or its draft changed under the answer, so nothing ended. `fresh` is the
    /// question for the connection that now holds the saved session, or `nil` when no draft would
    /// be discarded anymore.
    case refused(DraftLossQuestion?)
}

/// One draft-loss confirmation: the action a person asked for, the drafts their answer agrees to
/// lose and the words Home shows for it.
///
/// Every ending that would discard an unsent draft asks through this one type, so an answer is
/// always bound to the exact action, owning connections, saved catalog and drafts it was given
/// for. Nothing is copied but the question's own wording: the draft stays its connection's one
/// store, so a later edit reads as a stale answer rather than a second copy.
struct DraftLossQuestion: Equatable {
    /// What the person asked for that would discard the drafts.
    enum Subject: Equatable {
        /// An explicit Disconnect of one saved session's retained connection.
        case disconnect(HostProfile)
        /// An explicit saved-session removal whose catalog write retires its retained connection.
        case remove(HostProfile)
        /// A saved-session edit whose catalog write retires the connection under the old name.
        case edit(saved: HostProfile, renamed: HostProfile)
        /// An explicit open that ends a retained connection first: capacity eviction or replacement.
        case open(opening: HostProfile, victim: HostProfile, request: SessionOpenRequest)
        /// An explicit saved-host removal that retires every session the host groups.
        case removeHost(host: SavedHost, profiles: [HostProfile])
    }

    let subject: Subject
    /// The drafts the answer agrees to lose, in the action's own order. Every single-draft action
    /// carries one; the saved-host removal carries one per retained connection holding a draft.
    let losses: [DraftLoss]
    /// The discarded draft's pane in the destination's own wording (`DraftDestination.label`), or
    /// `nil` before one was chosen. Display only: the loss decides whether the answer is current.
    let destination: String?
    /// "Screenshot attached" or "<name> attached" for the single draft, or `nil` when it carries
    /// none. The bytes stay in the draft.
    let attachment: String?
    /// Whether an earlier answer was refused because a connection, draft or catalog changed under
    /// it, so the question says why it came back.
    let askedAgain: Bool
}

extension DraftLossQuestion {
    /// The saved session an explicit Disconnect or saved-session removal names, or `nil` for
    /// another action.
    var profile: HostProfile? {
        switch subject {
        case let .disconnect(profile), let .remove(profile): return profile
        case .edit, .open, .removeHost: return nil
        }
    }

    /// The saved session the edit sheet opened, or `nil` for another action.
    var saved: HostProfile? {
        guard case let .edit(saved, _) = subject else { return nil }
        return saved
    }

    /// The saved session as the write saves it: the same saved session under the new name.
    var renamed: HostProfile? {
        guard case let .edit(_, renamed) = subject else { return nil }
        return renamed
    }

    /// The session the person asked to open, or `nil` for another action.
    var opening: HostProfile? {
        guard case let .open(opening, _, _) = subject else { return nil }
        return opening
    }

    /// The retained session that ends, named for the person rather than by its saved ID.
    var victim: HostProfile? {
        guard case let .open(_, victim, _) = subject else { return nil }
        return victim
    }

    /// The landing an explicit open asked for, or `nil` for another action.
    var request: SessionOpenRequest? {
        guard case let .open(_, _, request) = subject else { return nil }
        return request
    }

    /// The saved host the write removes, or `nil` for another action.
    var host: SavedHost? {
        guard case let .removeHost(host, _) = subject else { return nil }
        return host
    }

    /// The saved sessions the saved host groups, or `nil` for another action.
    var profiles: [HostProfile]? {
        guard case let .removeHost(_, profiles) = subject else { return nil }
        return profiles
    }

    /// The saved host the write removes, named as its details screen names it.
    var hostTitle: String { host?.title ?? "" }

    /// The most characters each draft's line or the alert's quote keeps, so a long paste cannot
    /// bury the question. `DraftLoss.text` keeps every character for the stale check. An explicit
    /// open collapses its draft to one shorter line instead.
    static let previewLimit = 120

    /// A system alert carries one paragraph, so the capacity and replacement question stops its
    /// draft preview at one bounded line.
    private static let openPreviewLength = 80

    /// The draft as the question quotes it: the single draft's text cut at `previewLimit`, or one
    /// collapsed line for an explicit open. `""` when the action lists its drafts instead.
    var preview: String {
        switch subject {
        case .removeHost:
            return ""
        case .open:
            return Self.oneLinePreview(of: loss?.text ?? "", limit: Self.openPreviewLength) ?? ""
        case .disconnect, .remove, .edit:
            return loss?.preview(limit: Self.previewLimit) ?? ""
        }
    }

    /// The title the alert or the removal card shows.
    var title: String {
        switch subject {
        case .disconnect:
            return "Disconnect and discard draft?"
        case let .remove(profile):
            return "Remove \(profile.session) and discard its draft?"
        case .edit:
            return "Save this edit and discard a draft?"
        case let .open(opening, _, _):
            return "Open \(opening.session) and discard a draft?"
        case let .removeHost(host, _):
            return "Remove \(host.title) and discard \(Self.count(drafts.count, "draft"))?"
        }
    }

    /// The destructive button's label.
    var confirmLabel: String {
        switch subject {
        case .disconnect: return "Disconnect and Discard"
        case .remove, .removeHost: return "Remove and Discard"
        case .edit: return "Save and Discard"
        case .open: return "Open and Discard"
        }
    }

    /// The alert's or card's message: what the action ends, then the drafts the person answered
    /// about. A system alert carries one title, one message and its buttons, so an explicit open
    /// keeps the destination, a bounded preview and its attachment inside this message.
    var message: String {
        switch subject {
        case let .disconnect(profile):
            return draftMessage(
                note: askedAgain ? Self.sessionNote : "",
                heading: "Disconnecting from \(profile.address.endpoint) · \(profile.session) "
                    + "discards 1 unsent draft. Its Herdr session keeps running on the host.",
                profile: profile)
        case let .remove(profile):
            return draftMessage(
                note: askedAgain ? Self.draftNote : "",
                heading: "Removing \(profile.session) from this device ends its retained session "
                    + "and discards 1 unsent draft. Its Herdr session keeps running on the host.",
                profile: profile)
        case let .edit(saved, _):
            return draftMessage(
                note: askedAgain ? Self.draftNote : "",
                heading: "Saving the new name ends the older connection to "
                    + "\(saved.address.endpoint) · \(saved.session) and discards its unsent draft. "
                    + "The saved session keeps its place in Home.",
                profile: saved)
        case let .open(opening, victim, _):
            return openMessage(opening: opening, victim: victim)
        case let .removeHost(host, profiles):
            let list = drafts(in: profiles)
            let note = askedAgain ? Self.draftsNote : ""
            return note + "Removing \(host.title) from this device ends its "
                + "\(Self.count(profiles.count, "saved session")) and discards "
                + "\(Self.count(list.count, "unsent draft")) on "
                + "\(Self.listWords(list.map(\.session))). Herdr keeps running on the host."
        }
    }

    /// What the list says it is, so a screen reader can name the group before its lines.
    var draftsLabel: String { "\(Self.count(drafts.count, "draft")) that will be discarded" }

    /// One line per draft the saved-host removal would discard, in the batch's own order.
    var drafts: [HostRemovalDraft] {
        guard case let .removeHost(_, profiles) = subject else { return [] }
        return drafts(in: profiles)
    }

    /// The alert's message for a single-draft action: what the action ends, then the draft the
    /// person answered about.
    private func draftMessage(note: String, heading: String, profile: HostProfile) -> String {
        var draft = ["\(profile.address.endpoint) · \(profile.session)"]
        if let destination { draft[0] += ", \(destination)" }
        if let loss, !loss.text.isEmpty { draft.append("“\(preview)”") }
        if let attachment { draft.append(attachment) }
        return note + heading + "\n\n" + draft.joined(separator: "\n")
    }

    /// The capacity or replacement question's message: what the open does, the session it ends,
    /// then the draft the person answered about.
    private func openMessage(opening: HostProfile, victim: HostProfile) -> String {
        let victimLine = Self.label(victim)
        var lines = [endingLine(opening: opening, victimLine: victimLine), "", victimLine]
        if let destination { lines.append(destination) }
        if !preview.isEmpty { lines.append("“\(preview)”") }
        if attachment != nil { lines.append("An attachment goes with it.") }
        return lines.joined(separator: "\n")
    }

    /// What an explicit open does to the session it names. The capacity sentence claims the two
    /// sessions Home keeps, which an edit's older connection never needs.
    private func endingLine(opening: HostProfile, victimLine: String) -> String {
        switch loss?.ending {
        case .replacement:
            return "Opening \(Self.label(opening)) ends the older connection to \(victimLine) "
                + "and discards its unsent draft."
        case .eviction:
            return "Spaceport keeps \(SceneSessions.retainedLimit) sessions connected. Opening "
                + "\(Self.label(opening)) ends the least recently used session, \(victimLine), "
                + "and discards its unsent draft."
        case .leave, .removal, nil:
            // A Disconnect and a catalog reload ask their own questions, and `stillApplies`
            // refuses an answer that carries either, so this line only keeps the ending switch
            // exhaustive.
            return "Opening \(Self.label(opening)) ends \(victimLine) and discards its unsent draft."
        }
    }

    /// Why a refused Disconnect answer came back. It names no cause, so it reads the same for an
    /// edited draft and for a recreated connection holding an identical one.
    private static let sessionNote = "Something changed after the last question. This is a new "
        + "question about the session and its draft as they are now.\n\n"

    /// Why a refused saved-session removal or edit answer came back.
    private static let draftNote = "Something changed after the last question. This is a new "
        + "question about the draft as it is now.\n\n"

    /// Why a refused saved-host removal answer came back.
    private static let draftsNote = "Something changed after the last question. This is a new "
        + "question about the drafts as they are now.\n\n"

    private static func label(_ profile: HostProfile) -> String {
        "\(profile.hostname) · \(profile.session)"
    }

    /// The draft as one bounded line: the alert's own line structure survives whatever the draft
    /// holds, and only the preview travels — never the whole unsent text.
    private static func oneLinePreview(of text: String, limit: Int) -> String? {
        let line = text.split(whereSeparator: \.isWhitespace).joined(separator: " ")
        guard !line.isEmpty else { return nil }
        return line.count > limit ? String(line.prefix(limit)) + "…" : line
    }

    private func drafts(in profiles: [HostProfile]) -> [HostRemovalDraft] {
        profiles.compactMap { profile in
            guard let loss = losses.first(where: { $0.session == profile.id }) else { return nil }
            return HostRemovalDraft(id: profile.id, session: profile.session,
                                    endpoint: profile.address.endpoint,
                                    preview: loss.preview(limit: Self.previewLimit),
                                    attached: loss.attachment != nil)
        }
    }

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

extension DraftLossQuestion {
    /// The stored action's single draft, or `nil` when the action lists several.
    var loss: DraftLoss? { losses.count == 1 ? losses.first : nil }

    /// Whether the action would still discard exactly these drafts and name the same saved
    /// catalog. An edited, emptied or sent draft, a moved pane, a replaced attachment, another
    /// connection holding the same draft, a recreated connection or another intended session all
    /// make the answer stale.
    @MainActor
    func stillApplies(in sessions: SceneSessions) -> Bool {
        switch subject {
        case .disconnect:
            // A Disconnect answer is checked against its owning connection in
            // `SceneSessions.answer(_:)`, which also names the fresh question.
            return false
        case let .remove(profile):
            guard let loss else { return false }
            return sessions.draftLoss(removing: profile) == loss
        case .edit:
            guard let opening = renamed, let approval = approval(opening: opening) else { return false }
            return sessions.stillReplaces(approval, opening: opening)
        case let .open(opening, _, _):
            guard let approval = approval(opening: opening) else { return false }
            switch loss?.ending {
            case .eviction: return sessions.stillEvicts(approval, opening: opening)
            case .replacement: return sessions.stillReplaces(approval, opening: opening)
            case .leave, .removal, nil: return false
            }
        case let .removeHost(_, profiles):
            return sessions.removalLosses(for: profiles) == losses
        }
    }

    /// Whether the saved catalog still holds exactly the saved session this question names. The
    /// question was asked against the catalog read at the tap, so a session edited or removed
    /// since then fails closed: the write or open would act on something the person never saw.
    func stillSaved(in saved: [HostProfile]) -> Bool {
        switch subject {
        case let .remove(profile): return saved.contains(profile)
        case let .edit(opened, _): return saved.contains(opened)
        case let .open(opening, _, _): return saved.contains(opening)
        case .disconnect, .removeHost: return false
        }
    }

    /// Whether the saved catalog still holds exactly the host and the saved sessions it grouped.
    /// A row that moved, a session renamed under the same ID or a session added to the group
    /// fails closed, so the write never removes something the person never saw.
    func stillSaved(in catalog: HostCatalog) -> Bool {
        guard case let .removeHost(host, profiles) = subject else { return false }
        return catalog.hosts.contains(host) && catalog.groupedProfiles(of: host) == profiles
    }

    /// The question that replaces a refused answer, or `nil` when the action now ends no draft.
    /// The refused answer is never replayed: reading the pair again either names the current
    /// draft or finds nothing left to lose, and nothing then opens, writes or ends on that old
    /// answer.
    @MainActor
    func askedAgain(in sessions: SceneSessions) -> DraftLossQuestion? {
        switch subject {
        case let .remove(profile):
            return sessions.removalQuestion(profile, askedAgain: true)
        case let .edit(saved, renamed):
            return DraftLossQuestion.sessionEdit(renaming: saved, to: renamed, in: sessions,
                                                 askedAgain: true)
        case let .open(opening, _, request):
            return DraftLossQuestion.open(opening: opening, request: request, in: sessions)
        case .disconnect, .removeHost:
            return nil
        }
    }

    /// The saved-host question that replaces a refused answer, or `nil` when the removal now ends
    /// no draft. A renamed, re-tagged or edited host still has the same ID, so the fresh question
    /// reads that current row or it would keep failing `stillSaved`.
    @MainActor
    func askedAgain(in sessions: SceneSessions, from catalog: HostCatalog) -> DraftLossQuestion? {
        guard case let .removeHost(host, _) = subject,
              let current = catalog.hosts.first(where: { $0.id == host.id }) else { return nil }
        return DraftLossQuestion.removeHost(removing: current, from: catalog, in: sessions,
                                            askedAgain: true)
    }

    /// The pair's own answer for an open: the intended profile and the draft it would discard.
    private func approval(opening: HostProfile) -> DraftLossOnOpen? {
        loss.map { DraftLossOnOpen(opening: opening, loss: $0) }
    }
}

extension DraftLossQuestion {
    /// The question an explicit Disconnect asks before `connection`'s only draft goes, or `nil`
    /// when it holds none.
    @MainActor
    static func disconnect(_ connection: MobileConnection,
                           askedAgain: Bool = false) -> DraftLossQuestion? {
        guard let loss = connection.draftLoss(on: .leave) else { return nil }
        let draft = connection.draft
        return DraftLossQuestion(subject: .disconnect(connection.profile), losses: [loss],
                                 destination: draft.destination?.label,
                                 attachment: draft.attachmentLabel, askedAgain: askedAgain)
    }

    /// The question an explicit saved-session removal asks before its catalog write retires
    /// `profile`'s retained connection, or `nil` when the connection holds no draft. The write
    /// stays with the caller, so a cancelled question writes nothing and discards nothing.
    @MainActor
    static func removal(connection: MobileConnection, removing profile: HostProfile,
                        askedAgain: Bool = false) -> DraftLossQuestion? {
        guard let loss = connection.draftLoss(on: .removal) else { return nil }
        return DraftLossQuestion(subject: .remove(profile), losses: [loss],
                                 destination: connection.draft.destination?.label,
                                 attachment: connection.draft.attachmentLabel, askedAgain: askedAgain)
    }

    /// The question saving `renamed` over `saved` asks, or `nil` when the write discards no draft
    /// and may proceed. Asking only reads the retained pair: no connection is created and nothing
    /// is discarded. A session the sheet does not rename — an added one, or a name left unchanged
    /// — retires no connection, so it asks nothing either.
    @MainActor
    static func sessionEdit(renaming saved: HostProfile, to renamed: HostProfile,
                            in sessions: SceneSessions,
                            askedAgain: Bool = false) -> DraftLossQuestion? {
        guard saved.id == renamed.id,
              let approval = sessions.replacement(opening: renamed),
              let victim = sessions.replaced(for: renamed) else { return nil }
        let label = victim.draft.destination?.label
        return DraftLossQuestion(subject: .edit(saved: saved, renamed: renamed),
                                 losses: [approval.loss],
                                 destination: label?.isEmpty == false ? label : nil,
                                 attachment: victim.draft.attachmentLabel, askedAgain: askedAgain)
    }

    /// The question an explicit open asks, or `nil` when that open ends no draft and may proceed.
    /// Asking only reads the retained pair: no connection is created and nothing is discarded.
    ///
    /// An explicit open reaches two endings and both ask here: the capacity eviction a session
    /// past `SceneSessions.retainedLimit` needs, and the older connection a saved session retires
    /// under the same ID after an edit. `loss.ending` records which one an answer was given for,
    /// so a capacity answer never opens an edit.
    @MainActor
    static func open(opening profile: HostProfile, request: SessionOpenRequest,
                     in sessions: SceneSessions) -> DraftLossQuestion? {
        guard let ending = ending(opening: profile, in: sessions) else { return nil }
        return DraftLossQuestion(subject: .open(opening: profile, victim: ending.victim.profile,
                                                request: request),
                                 losses: [ending.approval.loss],
                                 destination: paneLabel(of: ending.victim),
                                 attachment: ending.victim.draft.attachmentLabel,
                                 askedAgain: false)
    }

    /// The question an explicit saved-host removal asks before the catalog write that retires
    /// every session the host groups, or `nil` when the write would discard no unsent draft and
    /// today's plain dialog may go ahead. Asking discards nothing.
    @MainActor
    static func removeHost(removing host: SavedHost, from catalog: HostCatalog,
                           in sessions: SceneSessions,
                           askedAgain: Bool = false) -> DraftLossQuestion? {
        let profiles = catalog.groupedProfiles(of: host)
        let losses = sessions.removalLosses(for: profiles)
        guard !losses.isEmpty else { return nil }
        return DraftLossQuestion(subject: .removeHost(host: host, profiles: profiles), losses: losses,
                                 destination: nil, attachment: nil, askedAgain: askedAgain)
    }

    /// The connection the open retires and the draft it holds, or `nil` when it retires no draft.
    /// The capacity victim is read first because that is the retirement
    /// `SceneSessions.connection(for:)` performs first; an edited profile's older connection is
    /// the other. A scene holds at most `SceneSessions.retainedLimit` sessions, and the connection
    /// an edit replaces is already one of them, so the two endings never apply to the same open.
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

    /// The victim's pane in the destination's own wording, or `nil` when it names none.
    @MainActor
    private static func paneLabel(of victim: MobileConnection) -> String? {
        guard let label = victim.draft.destination?.label, !label.isEmpty else { return nil }
        return label
    }
}

/// One draft the saved-host removal question lists: the saved session it belongs to and the draft
/// as the question quotes it. Only the bounded preview travels; the text stays in its draft, so a
/// later edit is what makes the answer stale.
struct HostRemovalDraft: Identifiable, Equatable {
    /// The saved session holding the draft. One connection holds one draft, so this is unique.
    let id: HostProfile.ID
    /// The session's name, as Home names it.
    let session: String
    /// The host the session connects to, as its details screen names it.
    let endpoint: String
    /// The draft's text as the list quotes it, cut at `DraftLossQuestion.previewLimit`.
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

extension HostCatalog {
    /// The saved sessions `host` groups, as the profiles the removal reads, ordered by session ID so
    /// the write, the question and its answer all name one batch.
    func groupedProfiles(of host: SavedHost) -> [HostProfile] {
        sessions.filter { $0.hostID == host.id }
            .map { host.profile(session: $0) }
            .sorted { $0.id.uuidString < $1.id.uuidString }
    }
}
