// ABOUTME: Refreshes the live session browser at a bounded rate during SSH roster changes.
// ABOUTME: Tracks the revision so workspace changes also update sessions with no agents.
import Combine
import SwiftUI

struct LiveAgentList<Content: View>: View, Equatable {
    let connection: MobileConnection
    let presentation: UUID
    let focus: String?
    let actions: MobilePaneActions?
    let ready: Bool
    let navigating: Bool
    @ViewBuilder let render: ([AgentRail.Section]) -> Content
    private struct Roster {
        let revision: UInt64
        let sections: [AgentRail.Section]
    }
    @State private var roster: Roster?

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.connection === rhs.connection && lhs.presentation == rhs.presentation &&
            lhs.focus == rhs.focus && lhs.actions == rhs.actions && lhs.ready == rhs.ready && lhs.navigating == rhs.navigating
    }

    var body: some View {
        VStack(spacing: 0) { render(roster?.sections ?? AgentRail.groups(in: connection.view)) }
            .task {
                for await view in connection.$view.throttle(for: .milliseconds(500), scheduler: RunLoop.main, latest: true).values {
                    guard !Task.isCancelled else { return }
                    roster = view.map { Roster(revision: $0.version, sections: AgentRail.groups(in: $0)) }
                }
            }
    }
}
