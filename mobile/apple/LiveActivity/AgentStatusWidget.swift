// ABOUTME: Shows the selected Herdr session’s agent counts on the Lock Screen and Dynamic Island.
// ABOUTME: Every presentation signals when a displayed observation is out of date.
import ActivityKit
import SwiftUI
import WidgetKit

struct AgentStatusWidget: Widget {
    var body: some WidgetConfiguration {
        ActivityConfiguration(for: AgentStatusAttributes.self) { context in
            let stale = AgentStatusWording.isStale(isStale: context.isStale, paused: context.state.paused)
            VStack(alignment: .leading, spacing: 8) {
                Label(AgentStatusWording.title, systemImage: "terminal").font(.headline)
                AgentTotals(counts: context.state.counts)
                ObservationTime(date: context.state.observedAt, stale: stale)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding()
        } dynamicIsland: { context in
            let stale = AgentStatusWording.isStale(isStale: context.isStale, paused: context.state.paused)
            let counts = context.state.counts
            return DynamicIsland {
                DynamicIslandExpandedRegion(.leading) {
                    Label(AgentStatusWording.expandedTitle, systemImage: "terminal").font(.headline)
                }
                DynamicIslandExpandedRegion(.bottom) {
                    VStack(alignment: .leading, spacing: 6) {
                        AgentTotals(counts: counts)
                        ObservationTime(date: context.state.observedAt, stale: stale)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
            } compactLeading: {
                Image(systemName: stale ? "clock" : "terminal")
                    .accessibilityLabel(Text(verbatim: AgentStatusWording.compactAccessibilityLabel(stale: stale)))
            } compactTrailing: {
                IslandCount(counts: counts, stale: stale)
            } minimal: {
                if stale {
                    Image(systemName: "clock")
                        .accessibilityLabel(Text(verbatim: AgentStatusWording.lastSeenAgentStatus))
                } else {
                    IslandCount(counts: counts, stale: false)
                }
            }
        }
    }
}

private struct AgentTotals: View {
    let counts: AgentCounts

    var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 16) { labels }
            VStack(alignment: .leading) { labels }
        }
        .font(.subheadline.weight(.semibold))
        .monospacedDigit()
    }

    @ViewBuilder private var labels: some View {
        ForEach(AgentStatusWording.countRows(counts)) { row in
            Text(row.text)
        }
    }
}

private struct ObservationTime: View {
    let date: Date
    let stale: Bool

    var body: some View {
        Label {
            Text(AgentStatusWording.observationTime(date, stale: stale))
        } icon: {
            Image(systemName: stale ? "clock" : "checkmark.circle")
        }
        .font(.caption)
        .foregroundStyle(.secondary)
        .accessibilityLabel(Text(verbatim: AgentStatusWording.observationAccessibilityLabel(date, stale: stale)))
    }
}

private struct IslandCount: View {
    let counts: AgentCounts
    let stale: Bool

    var body: some View {
        let summary = AgentStatusWording.islandSummary(counts)
        HStack(spacing: 1) {
            Image(systemName: summary.symbol).imageScale(.small)
            Text(summary.count.formatted()).monospacedDigit()
        }
        .lineLimit(1)
        .minimumScaleFactor(0.7)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: AgentStatusWording.islandAccessibilityLabel(summary, stale: stale)))
    }
}
