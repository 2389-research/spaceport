// ABOUTME: Retains the two most recently opened SSH sessions for one window scene.
// ABOUTME: Separates presentation lifetime from transport lifetime and revokes obsolete targets.
import Combine
import Network
import SwiftUI

struct SessionPresentation: Identifiable, Hashable {
    let id = UUID()
    let connection: MobileConnection

    static func == (lhs: Self, rhs: Self) -> Bool { lhs.id == rhs.id }
    func hash(into hasher: inout Hasher) { hasher.combine(id) }
}

@MainActor
final class SceneSessions: ObservableObject {
    static let forgotPin = Notification.Name("SpaceportForgotHostPin")
    /// `nonisolated` so a draft question's copy can name the cap off the scene's actor.
    nonisolated static let retainedLimit = 2
    private let sceneID = UUID()
    private var profiles: [HostProfile] = []
    private var active = false
    private var readiness: AnyCancellable?
    private var currentReady = false
    private var enrollment: AnyCancellable?
    @Published private var disconnected: Set<UUID> = []
    @Published private var forgottenPins: Set<String> = []
    private var recent: [MobileConnection] = []
    /// The network path this scene is on: a change of it marks every retained link
    /// suspect, so the controller proves the path it has now.
    private let paths = NWPathMonitor()
    private var path: PathSignature?
    @Published private(set) var current: SessionPresentation? {
        didSet {
            readiness = nil
            currentReady = false
            readiness = current?.connection.$phase.map { $0 == .ready }.removeDuplicates().sink { [weak self] ready in
                self?.currentReady = ready
                self?.publishClaims()
            }
        }
    }

    /// What the scene remembers of the network path it is on: the status and the
    /// interfaces (by index, so a move between two Wi-Fi networks is a change too).
    typealias PathSignature = (status: NWPath.Status, indexes: Set<Int>)

    init() {
        paths.pathUpdateHandler = { [weak self] path in
            let seen: PathSignature = (path.status, Set(path.availableInterfaces.map(\.index)))
            Task { @MainActor in self?.pathChanged(to: seen) }
        }
        paths.start(queue: .main)
        enrollment = ProfileStore.verifiedPhoneKeyProfiles.sink { [weak self] previous in
            guard let self else { return }
            for connection in recent where previous.contains(connection.profile) {
                connection.adoptVerifiedPhoneKey()
            }
        }
    }

    deinit {
        paths.cancel()
        let owned = recent
        let sceneID = sceneID
        Task { @MainActor in
            RosterObservers.shared.remove(scene: sceneID)
            owned.forEach { $0.leave() }
        }
    }

    func contains(_ profile: HostProfile) -> Bool { recent.contains { $0.profile == profile } }

    func permitsHomeRefresh(_ profile: HostProfile) -> Bool {
        !disconnected.contains(profile.id) && !forgottenPins.contains(profile.pinAccount)
    }

    func hasParkedSession(for profile: HostProfile) -> Bool {
        recent.contains { $0.profile == profile && $0.presentationID == nil && $0.hasParkedSession }
    }

    func observeRetainedRoster(for profile: HostProfile) async throws -> MobileView? {
        guard current == nil, permitsHomeRefresh(profile) else { throw CancellationError() }
        let roster: MobileView?
        do {
            roster = try await recent.first { $0.profile == profile }?.observeParkedRoster()
        } catch MobileError.Disconnected {
            roster = nil
        }
        try Task.checkCancellation()
        guard current == nil, permitsHomeRefresh(profile) else { throw CancellationError() }
        return roster
    }

    func connection(for profile: HostProfile) -> MobileConnection {
        if let evicted = evicted(for: profile) { discard(evicted) }
        discard { isReplaced($0, by: profile) }
        if let index = recent.firstIndex(where: { $0.profile == profile }) {
            let connection = recent.remove(at: index)
            recent.append(connection)
            return connection
        }
        let connection = MobileConnection(profile: profile)
        connection.parkedRosterChanged = { [weak self] in self?.publishClaims() }
        recent.append(connection)
        return connection
    }

    func open(_ profile: HostProfile, agent: SeenAgent?) -> SessionPresentation {
        disconnected.remove(profile.id)
        forgottenPins.remove(profile.pinAccount)
        if let current {
            if current.connection.profile == profile {
                current.connection.present(current.id, agent: agent, alreadyOpen: true)
                return current
            }
            detach(current)
        }
        let connection = connection(for: profile)
        let presentation = SessionPresentation(connection: connection)
        current = presentation
        updateObservers()
        RosterObservers.shared.resume(profile)
        connection.present(presentation.id, agent: agent, alreadyOpen: false)
        return presentation
    }

    func detach(_ presentation: SessionPresentation) {
        guard presentation == current else { return }
        current = nil
        let connection = presentation.connection
        if !connection.keepOnHome() { discard(connection) }
        updateObservers()
    }

    /// The session `connection(for:)` would end to make room for `profile`, or `nil` when a
    /// connection for it ends nothing. `eviction(opening:)` names the draft that goes with it.
    func evicted(for profile: HostProfile) -> MobileConnection? {
        let remaining = recent.filter { $0.profile.id != profile.id }
        guard !recent.contains(where: { $0.profile == profile }), remaining.count >= Self.retainedLimit
        else { return nil }
        return remaining.first
    }

    /// A draft lost to the capacity limit. An edited profile uses `replacement(opening:)` instead.
    /// Asking discards nothing: `connection(for:)` still performs the eviction afterwards.
    func eviction(opening profile: HostProfile) -> DraftLossOnOpen? {
        guard let victim = evicted(for: profile),
              let loss = victim.draftLoss(on: .eviction) else { return nil }
        return DraftLossOnOpen(opening: profile, loss: loss)
    }

    /// Whether opening `profile` would still discard exactly `approval`. An edited, emptied or
    /// sent draft, a different oldest session, or a different intended session all make the
    /// answer stale, so an old approval never opens something else.
    func stillEvicts(_ approval: DraftLossOnOpen, opening profile: HostProfile) -> Bool {
        eviction(opening: profile) == approval
    }

    /// The retained connection `connection(for:)` would retire because the saved session now names
    /// a different profile, or `nil` when the pair holds none. `replacement(opening:)` names the
    /// draft that goes with it.
    func replaced(for profile: HostProfile) -> MobileConnection? {
        recent.first { isReplaced($0, by: profile) }
    }

    /// The draft that opening an edited `profile` would discard by retiring its older connection,
    /// or `nil` when the edit ends no draft. Asking discards nothing: `connection(for:)` still
    /// performs the retirement afterwards, independently of capacity eviction.
    func replacement(opening profile: HostProfile) -> DraftLossOnOpen? {
        guard let victim = replaced(for: profile),
              let loss = victim.draftLoss(on: .replacement) else { return nil }
        return DraftLossOnOpen(opening: profile, loss: loss)
    }

    /// Whether opening `profile` would still discard exactly `approval`. A changed or emptied
    /// draft, a different older connection, or another edit of the same saved session all make
    /// the answer stale, so an old approval never opens something else.
    func stillReplaces(_ approval: DraftLossOnOpen, opening profile: HostProfile) -> Bool {
        replacement(opening: profile) == approval
    }

    /// Whether `connection` is retired by `profile` because the saved session still names its ID
    /// while the target moved. An unchanged profile reuses its connection instead.
    private func isReplaced(_ connection: MobileConnection, by profile: HostProfile) -> Bool {
        connection.profile.id == profile.id && connection.profile != profile
    }

    /// The drafts applying `profiles` would discard, or `nil` when the reload retires no draft.
    /// `reconcile(_:)` retires every connection whose saved session the catalog no longer holds
    /// exactly: a deleted session (`.removal`) and an edit under the same ID (`.replacement`) both
    /// end a draft before anything is opened. Asking discards nothing, so a cancelled question
    /// leaves the sessions and their drafts in place.
    func retirements(applying profiles: [HostProfile]) -> DraftLossOnReconcile? {
        let saved = Set(profiles)
        let losses = recent
            .filter { !retains($0, in: saved) }
            .compactMap { connection -> DraftLoss? in
                let stillSaved = saved.contains { $0.id == connection.profile.id }
                return connection.draftLoss(on: stillSaved ? .replacement : .removal)
            }
            .sorted { $0.session.uuidString < $1.session.uuidString }
        guard !losses.isEmpty else { return nil }
        return DraftLossOnReconcile(saved: saved, losses: losses)
    }

    /// Whether applying `profiles` would still discard exactly `approval`. An edited or emptied
    /// draft, a session that stops retiring, another saved catalog or a connection recreated for
    /// the same saved session all make the answer stale, so an old approval never discards
    /// something else. Reordering the saved sessions or the retained connections changes neither.
    func stillRetires(_ approval: DraftLossOnReconcile, applying profiles: [HostProfile]) -> Bool {
        retirements(applying: profiles) == approval
    }

    /// Whether the saved catalog still holds `connection`'s session exactly. A reload retires every
    /// connection this rejects, so `reconcile(_:)` and `retirements(applying:)` read one rule.
    private func retains(_ connection: MobileConnection, in saved: Set<HostProfile>) -> Bool {
        saved.contains(connection.profile)
    }

    /// The question an explicit Disconnect asks before `profile`'s unsent draft goes, or `nil`
    /// when the retained session holds none. Reading it asks nothing and changes nothing, so a
    /// cancelled question leaves the session and its draft in place. `askedAgain` marks the fresh
    /// question after a refused answer, so it says why it came back.
    func disconnectConfirmation(_ profile: HostProfile, askedAgain: Bool = false) -> DraftLossQuestion? {
        recent.first { $0.profile == profile }
            .flatMap { DraftLossQuestion.disconnect($0, askedAgain: askedAgain) }
    }

    /// Answers `question`. Only the exact saved session, owning connection and draft the question
    /// named may end: an edit, a new recipient, a replaced attachment, a draft that left for its
    /// terminal or a connection recreated for the same saved session refuses the answer and names
    /// the fresh question. The owning connection is the gate, so a replacement that inherited the
    /// saved session's ID is asked about, never ended.
    func answer(_ question: DraftLossQuestion) -> DisconnectAnswer {
        guard case .disconnect = question.subject, let loss = question.loss,
              let connection = recent.first(where: { $0.profile.id == loss.session }) else {
            return .refused(nil)
        }
        guard loss.stillApplies(to: connection) else {
            return .refused(DraftLossQuestion.disconnect(connection, askedAgain: true))
        }
        disconnect(connection.profile)
        return .disconnected
    }

    /// Whether an explicit Disconnect for `profile` may act. `connection(for:)` retires the retained
    /// session an edited profile replaces, so a row read before that edit names the same saved
    /// session as a connection it no longer describes: ending nothing would still take the person
    /// away from a session that keeps running, and ending the replacement would throw its draft
    /// away without the question `replacement(opening:)` asks. A session the scene does not retain
    /// still disconnects, which is how an observer-only row pauses its passive reads.
    func permitsDisconnect(_ profile: HostProfile) -> Bool {
        replaced(for: profile) == nil
    }

    /// Ends `profile`'s retained session, or pauses its passive reads when the scene holds none.
    /// The profile matches exactly: a replacement that inherited the saved session's ID after an
    /// edit is not this row's to end. `permitsDisconnect(_:)` reads the same rule before asking.
    func disconnect(_ profile: HostProfile) {
        RosterObservers.shared.pause(profile)
        disconnected.insert(profile.id)
        discard { $0.profile == profile }
        updateObservers()
    }

    /// The question an explicit saved-session removal asks before its catalog write, or `nil` when
    /// the retained connection holds no draft and today's dialog may write at once. Reading it
    /// writes nothing and changes nothing, so a cancelled question leaves the saved session and its
    /// draft in place.
    func removalQuestion(_ profile: HostProfile, askedAgain: Bool = false) -> DraftLossQuestion? {
        removalConnection(for: profile)
            .flatMap { DraftLossQuestion.removal(connection: $0, removing: profile, askedAgain: askedAgain) }
    }

    /// The draft removing `profile` would discard. `removalQuestion(_:)` asks the same rule, so a
    /// refused answer and the question it replaces read one loss.
    func draftLoss(removing profile: HostProfile) -> DraftLoss? {
        removalConnection(for: profile)?.draftLoss(on: .removal)
    }

    /// The question an explicit saved-host removal asks before its catalog write, or `nil` when the
    /// write would discard no unsent draft and the plain dialog may go ahead. Reading it writes
    /// nothing and changes nothing, so a cancelled question leaves the host, its sessions and
    /// their drafts in place.
    func removalQuestion(removing host: SavedHost, from catalog: HostCatalog,
                         askedAgain: Bool = false) -> DraftLossQuestion? {
        DraftLossQuestion.removeHost(removing: host, from: catalog, in: self, askedAgain: askedAgain)
    }

    /// The drafts removing `profiles` would discard, one per retained connection that holds a draft,
    /// in the saved sessions' own order. `removalQuestion(removing:from:)` and its answer read this
    /// one rule, so a refused answer names exactly what the fresh question asks about.
    func removalLosses(for profiles: [HostProfile]) -> [DraftLoss] {
        profiles.compactMap { removalConnection(for: $0)?.draftLoss(on: .removal) }
    }

    /// The retained connection removing `profile` retires: the one holding the saved session's ID.
    /// A connection whose saved session moved under the same ID ends with the write too, because
    /// `reconcile(_:)` retires every connection the reloaded catalog no longer holds, so it is
    /// asked about rather than discarded unnamed. `draftLoss(removing:)` and `removalLosses(for:)`
    /// both read it, so one saved session and a host's group name connections by one rule.
    private func removalConnection(for profile: HostProfile) -> MobileConnection? {
        recent.first { $0.profile.id == profile.id }
    }

    func reconcile(_ profiles: [HostProfile]) {
        self.profiles = profiles
        RosterObservers.shared.replaceCatalog(profiles)
        let saved = Set(profiles)
        disconnected.formIntersection(profiles.map(\.id))
        forgottenPins.formIntersection(profiles.map(\.pinAccount))
        discard { !retains($0, in: saved) }
        updateObservers()
    }

    func forget(pinAccount: String) {
        for profile in profiles where profile.pinAccount == pinAccount {
            RosterObservers.shared.pause(profile)
        }
        forgottenPins.insert(pinAccount)
        discard { $0.profile.pinAccount == pinAccount }
        updateObservers()
    }

    func scenePhaseChanged(_ phase: ScenePhase) {
        active = phase == .active
        if !active { updateObservers() }
        if phase == .background {
            for connection in recent { connection.background() }
        } else if phase == .inactive {
            current?.connection.sceneInactive()
        } else if phase == .active {
            current?.connection.foreground()
            updateObservers()
        }
    }

    /// Whether a path report is a change the scene should tell its links about: the
    /// first report only records where the scene started, and a repeat of the path it
    /// already knew is not a change.
    nonisolated static func pathIsNew(was: PathSignature?, now: PathSignature) -> Bool {
        guard let was else { return false }
        return was != now
    }

    /// A network path the scene was not on before: every retained connection hears
    /// it, and the first report only records where the scene started.
    private func pathChanged(to seen: PathSignature) {
        let was = path
        path = seen
        guard Self.pathIsNew(was: was, now: seen) else { return }
        for connection in recent { connection.linkPathChanged() }
    }

    private func updateObservers() {
        for connection in recent {
            connection.observeParkedRoster(active && current?.connection !== connection)
        }
        publishClaims()
    }

    private func publishClaims() {
        let observers = RosterObservers.shared
        guard active else { observers.remove(scene: sceneID); return }
        var owned = Set(recent.filter(\.hasParkedSession).map(\.profile))
        if let current { owned.insert(current.connection.profile) }
        var live = Set(recent.filter(\.isObservingParkedRoster).map(\.profile))
        if let connection = current?.connection, currentReady { live.insert(connection.profile) }
        observers.update(scene: sceneID, owned: owned, live: live)
    }

    private func discard(_ matching: (MobileConnection) -> Bool) {
        for connection in recent.filter(matching) { discard(connection) }
    }

    private func discard(_ connection: MobileConnection) {
        objectWillChange.send()
        if current?.connection === connection { current = nil }
        recent.removeAll { $0 === connection }
        connection.parkedRosterChanged = nil
        connection.leave()
    }
}
