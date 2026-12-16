// ABOUTME: Preflights the local drafts an explicit saved-host removal would discard.
// ABOUTME: Binds one answer to the exact saved host, its sessions and each draft's owner and text.
import Foundation

/// The preflight an explicit saved-host removal reads before the catalog write that retires the
/// host's retained sessions. The write stays with the caller, so a refused preflight writes nothing
/// and discards nothing.
///
/// Removing a saved host removes every session it groups in one write, so one answer has to name the
/// whole batch and every local draft that goes with it. The batch is frozen exactly: the saved host
/// the row named, the sessions it grouped and one loss per retained connection that holds a draft.
/// An edited, added or removed session, a changed host row, an edited or newly typed draft, or a
/// recreated connection refuses the answer, so nothing is removed and no draft goes unnamed.
///
/// Reading it touches only this device: the scene's retained connections and the saved catalog. It
/// opens no connection, observes no roster and sends nothing to a host.
struct HostRemovalPreflight: Equatable {
    /// The saved host the write removes, exactly as the row read it.
    let host: SavedHost
    /// The saved sessions the host grouped, ordered by session ID so one catalog reads one batch
    /// however it lists them. Including the sessions no connection retains keeps the write's own
    /// scope in the answer.
    let profiles: [HostProfile]
    /// One loss per retained connection holding a draft, in `profiles` order. Each loss is that
    /// connection's own `.removal` loss, so its owner and text decide whether the answer still
    /// applies and the draft stays its only store.
    let losses: [DraftLoss]

    /// The preflight removing `host` needs, or `nil` when the write would discard no unsent draft
    /// and today's plain dialog may go ahead. A host the catalog no longer holds groups no sessions,
    /// so it reads as no preflight too: the write would remove nothing. Asking discards nothing —
    /// every draft stays in its connection and nothing is written.
    @MainActor
    init?(removing host: SavedHost, from catalog: HostCatalog, in sessions: SceneSessions) {
        let profiles = catalog.groupedProfiles(of: host)
        let losses = sessions.removalLosses(for: profiles)
        guard !losses.isEmpty else { return nil }
        self.host = host
        self.profiles = profiles
        self.losses = losses
    }

    /// Whether the write would still discard exactly these drafts. An edited, emptied or sent draft,
    /// a moved pane, a replaced attachment, another connection holding the same draft or a recreated
    /// connection for any of the host's sessions all make the answer stale.
    @MainActor
    func stillApplies(in sessions: SceneSessions) -> Bool {
        sessions.removalLosses(for: profiles) == losses
    }

    /// Whether the saved catalog still holds exactly this host and exactly the sessions it grouped.
    /// The row is checked whole, so an edit that moves, renames or re-tags it, a renamed session under
    /// the same ID, a session added to the host or a host already removed fails closed: the write
    /// would remove something the person never saw. Recorded observations compare equal, so a roster
    /// refresh between the question and the answer changes nothing here.
    func stillSaved(in catalog: HostCatalog) -> Bool {
        catalog.hosts.contains(host) && catalog.groupedProfiles(of: host) == profiles
    }

    /// The preflight that replaces a refused answer, or `nil` when the removal now ends no draft. The
    /// refused approval is never replayed: reading the group again either names the drafts as they
    /// are now or finds nothing left to lose, and nothing is then written on that old answer.
    @MainActor
    func askedAgain(in sessions: SceneSessions, from catalog: HostCatalog) -> HostRemovalPreflight? {
        // A renamed, re-tagged or edited host still has the same ID; rebuilding the preflight
        // must read that current row or the fresh question would keep failing stillSaved.
        guard let current = catalog.hosts.first(where: { $0.id == host.id }) else { return nil }
        return HostRemovalPreflight(removing: current, from: catalog, in: sessions)
    }
}

private extension HostCatalog {
    /// The saved sessions `host` groups, as the profiles the removal reads, ordered by session ID so
    /// the write, the question and its answer all name one batch.
    func groupedProfiles(of host: SavedHost) -> [HostProfile] {
        sessions.filter { $0.hostID == host.id }
            .map { host.profile(session: $0) }
            .sorted { $0.id.uuidString < $1.id.uuidString }
    }
}
