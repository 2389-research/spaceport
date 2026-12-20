// ABOUTME: Selects the localized count, time and accessibility words for agent status.
// ABOUTME: Foundation only, so the app, the widget and the tests read one wording source.
import Foundation

enum AgentStatusWording {
    enum CountKind: String, CaseIterable {
        case waiting, working, idle
    }

    struct CountRow: Identifiable, Equatable {
        let kind: CountKind
        let text: String
        var id: CountKind { kind }
    }

    struct IslandSummary: Equatable {
        let kind: CountKind
        let count: Int
        let symbol: String
    }

    static var title: String { localized("agentStatus.title") }
    static var expandedTitle: String { localized("agentStatus.expandedTitle") }
    static var lastSeen: String { localized("agentStatus.lastSeen") }
    static var lastSeenAgentStatus: String { localized("agentStatus.lastSeenAgentStatus") }

    static func isStale(isStale: Bool, paused: Bool) -> Bool {
        isStale || paused
    }

    static func countRows(_ counts: AgentCounts) -> [CountRow] {
        CountKind.allCases.map { kind in
            CountRow(kind: kind, text: countLabel(kind, count: count(kind, in: counts)))
        }
    }

    static func countLabel(_ kind: CountKind, count: Int) -> String {
        localizedFormat("agentStatus.count.\(kind.rawValue)", count)
    }

    static func islandSummary(_ counts: AgentCounts) -> IslandSummary {
        if counts.waiting > 0 {
            return IslandSummary(kind: .waiting, count: counts.waiting, symbol: "exclamationmark")
        }
        if counts.working > 0 {
            return IslandSummary(kind: .working, count: counts.working, symbol: "bolt.fill")
        }
        return IslandSummary(kind: .idle, count: counts.idle, symbol: "moon.fill")
    }

    static func islandAccessibilityLabel(_ summary: IslandSummary, stale: Bool) -> String {
        let kind = summary.kind.rawValue
        let key = stale ? "agentStatus.lastSeenIsland.\(kind)" : "agentStatus.island.\(kind)"
        return localizedFormat(key, summary.count)
    }

    static func compactAccessibilityLabel(stale: Bool) -> String {
        stale ? lastSeen : title
    }

    static func observationTime(_ date: Date, stale: Bool, locale: Locale = .autoupdatingCurrent,
                                timeZone: TimeZone = .autoupdatingCurrent) -> String {
        let time = formatTime(date, locale: locale, timeZone: timeZone)
        return localizedFormat(stale ? "agentStatus.lastSeenTime" : "agentStatus.seenTime", time)
    }

    static func observationAccessibilityLabel(_ date: Date, stale: Bool,
                                              locale: Locale = .autoupdatingCurrent,
                                              timeZone: TimeZone = .autoupdatingCurrent) -> String {
        let time = formatTime(date, locale: locale, timeZone: timeZone)
        return localizedFormat(stale ? "agentStatus.lastSeenTimePaused" : "agentStatus.seenTime", time)
    }

    private static func count(_ kind: CountKind, in counts: AgentCounts) -> Int {
        switch kind {
        case .waiting: return counts.waiting
        case .working: return counts.working
        case .idle: return counts.idle
        }
    }

    private static func formatTime(_ date: Date, locale: Locale, timeZone: TimeZone) -> String {
        let style = Date.FormatStyle(date: .omitted, time: .shortened, locale: locale, timeZone: timeZone)
        return date.formatted(style)
    }

    private static func localized(_ key: String) -> String {
        NSLocalizedString(key, bundle: .main, comment: "")
    }

    private static func localizedFormat(_ key: String, _ count: Int) -> String {
        String.localizedStringWithFormat(localized(key), count)
    }

    private static func localizedFormat(_ key: String, _ text: String) -> String {
        String.localizedStringWithFormat(localized(key), text)
    }
}
