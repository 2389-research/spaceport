// ABOUTME: Groups live and saved agents using Spaceport’s shared idle age bands.
// ABOUTME: Orders undated agents by Herdr sequence within each saved session.
import Foundation

enum HomeAgentSection: Int, CaseIterable {
    case pinned, waiting, working, finished, recentIdle, idleHours, oldIdle, idle, quiet, other, snoozed

    init(status: String, firstIdleMs: UInt64?, onsetObserved: Bool, confirmedAtMs: UInt64?) {
        switch status {
        case "blocked": self = .waiting
        case "working": self = .working
        case "done": self = .finished
        case "idle":
            guard let confirmedAtMs, let firstIdleMs, firstIdleMs > 0, confirmedAtMs >= firstIdleMs else {
                self = .idle
                return
            }
            if confirmedAtMs - firstIdleMs >= 86_400_000 {
                self = .quiet
                return
            }
            switch idleAgeGroup(firstObservedMs: firstIdleMs, onsetObserved: onsetObserved, confirmedAtMs: confirmedAtMs) {
            case .recent: self = .recentIdle
            case .oneToFiveHours: self = .idleHours
            case .fiveHoursOrMore: self = .oldIdle
            case .unplaced: self = .idle
            }
        default: self = .other
        }
    }

    var title: String {
        switch self {
        case .pinned: "Pinned"
        case .snoozed: "Snoozed"
        case .waiting: "Waiting for you"
        case .finished: "Finished for review"
        case .quiet: "Quiet"
        case .working: "Working"
        case .recentIdle: "Idle · under 1 hour"
        case .idleHours: "Idle · 1–5 hours"
        case .oldIdle: "Idle · 5+ hours"
        case .idle: "Idle"
        case .other: "Other agents"
        }
    }
}

struct HomeAgent: Identifiable {
    struct ID: Hashable {
        let sessionID: UUID
        let bootId: String
        let paneId: String

        static func focused(in view: MobileView?, sessionID: UUID) -> Self? {
            guard let view, !view.disconnected, let paneID = view.focusedPane,
                  view.tabs.contains(where: { $0.id == view.focusedTab && $0.workspaceId == view.focusedWorkspace }),
                  let pane = view.panes.first(where: { $0.id == paneID && $0.tabId == view.focusedTab }),
                  pane.agentName != nil else { return nil }
            return Self(sessionID: sessionID, bootId: view.bootId, paneId: paneID)
        }
    }
    let host: SavedHost
    let profile: HostProfile
    let agent: SeenAgent
    let seenAt: Date
    let section: HomeAgentSection
    let ageLabel: String?
    fileprivate(set) var sortValue: Double
    var id: ID { ID(sessionID: profile.id, bootId: agent.bootId, paneId: agent.paneId) }

    private init(agent: SeenAgent, seenAt: Date, host: SavedHost, profile: HostProfile) {
        self.host = host
        self.profile = profile
        self.agent = agent
        self.seenAt = seenAt
        sortValue = seenAt.timeIntervalSince1970
        let confirmed = Self.milliseconds(seenAt)
        // Old catalogs have a local sort date but no reliable onset provenance.
        let first = agent.idleOnsetObserved == nil ? nil : agent.changeObservedAt.map(Self.milliseconds)
        section = HomeAgentSection(status: agent.status, firstIdleMs: first, onsetObserved: agent.idleOnsetObserved == true,
                                   confirmedAtMs: confirmed)
        if agent.status == "idle" {
            if section != .idle, let first {
                let elapsed = confirmed - first
                ageLabel = Self.idleLabel(elapsedMs: elapsed, observedOnset: agent.idleOnsetObserved == true)
                sortValue = -Double(elapsed)
                return
            }
            sortValue = agent.changeObservedAt?.timeIntervalSince1970 ?? sortValue
        }
        ageLabel = nil
    }

    static func search(_ query: String, in rows: [Self]) -> [Self] {
        let search = AgentQuery(query)
        guard !search.words.isEmpty else { return rows }
        return rows.filter { row in
            search.score(names: [row.agent.name, row.agent.terminalTitle, row.agent.paneTitle],
                         location: [row.agent.location, row.host.title, row.profile.address.destination, row.profile.session]
                            .joined(separator: " ")) != nil
        }
    }

    static func idleLabel(elapsedMs: UInt64, observedOnset: Bool) -> String {
        let seconds = elapsedMs / 1_000
        let value: String
        switch seconds {
        case ..<60: value = "<1m"
        case ..<3_600: value = "\(seconds / 60)m"
        default: value = "\(seconds / 3_600)h"
        }
        return observedOnset ? value : value + "+"
    }

    static func milliseconds(_ date: Date) -> UInt64 {
        let ms = (date.timeIntervalSince1970 * 1_000).rounded()
        guard ms > 0, ms < Double(UInt64.max) else { return 0 }
        return UInt64(ms)
    }

    static func rows(from snapshot: SessionStatusSnapshot, host: SavedHost, profile: HostProfile) -> [Self] {
        let rows = (snapshot.agents ?? []).map { Self(agent: $0, seenAt: snapshot.seenAt, host: host, profile: profile) }
        let undated = rows.filter { $0.section == .idle }.sorted {
            ($0.agent.stateChangeSeq ?? 0) > ($1.agent.stateChangeSeq ?? 0)
        }
        // Sequence numbers belong to one daemon. Keep its order while interleaving
        // sessions on their own observation dates.
        var newestPossible = Double.infinity
        return rows.filter { $0.section != .idle } + undated.map { row in
            var row = row
            newestPossible = min(newestPossible, row.sortValue)
            row.sortValue = newestPossible
            return row
        }
    }
}
