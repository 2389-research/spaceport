// ABOUTME: Presents a Go To pane in the expanded sidebar and the navigation sheet.
// ABOUTME: Shares the pane's title, activity and accessible status across both layouts.
import SwiftUI

extension GoToPane {
    var browserName: String { pane.agentName.flatMap { $0.isEmpty ? nil : $0 } ?? pane.label }

    func browserLabel(address: SSHAddress) -> AgentSelectorLabel {
        AgentSelectorLabel(name: browserName, terminalTitle: pane.terminalTitle,
                           workspace: workspace.label, tab: tab.label, font: BrowserAgentRow.titleFont,
                           paneTitle: pane.displayPaneTitle, isAgent: pane.agentName != nil, address: address)
    }
}

struct GoToPaneRow: View, Equatable {
    let row: GoToPane
    let address: SSHAddress
    let here: Bool
    let sidebar: Bool
    let searching: Bool
    let age: String?

    private var activity: PaneActivity? { PaneActivity(row.pane.status) }
    private var label: AgentSelectorLabel { row.browserLabel(address: address) }

    var body: some View {
        let name = row.browserName
        let role = row.pane.agentName == nil ? "result" : (activity == .blocked ? "needsYou" : "agent")
        let value = [String(label.heading.characters), row.location, activity?.title, here ? "Here" : nil]
            .compactMap { $0 }.joined(separator: ", ")
        Group {
            if sidebar {
                sidebarLabel.browserSelection(here)
            } else {
                BrowserAgentRow(label: label, identity: row.pane.agentIdentity, activity: activity, here: here,
                                age: age, showStatus: searching && row.pane.agentName == nil)
                    .accessibilityLabel(Text(verbatim: name == row.pane.label ? name : "\(name), \(row.pane.label)"))
            }
        }
        .accessibilityValue(Text(verbatim: value))
        .accessibilityIdentifier("goTo.\(role).\(row.id)")
    }

    private var sidebarLabel: some View {
        HStack(spacing: 9) {
            if row.pane.agentName != nil {
                AgentRowBadge(identity: row.pane.agentIdentity, activity: activity,
                              background: here ? SessionChrome.selected : SessionChrome.sidebar,
                              statusColor: activity?.sessionColor ?? .secondary)
            } else if let activity { activity.sessionDot }
            VStack(alignment: .leading, spacing: 3) {
                Text(label.heading).font(.subheadline.weight(.semibold)).lineLimit(2)
                Text(label.context).font(.caption).lineLimit(2)
            }
            Spacer(minLength: 2)
            if let age {
                Text(verbatim: age).font(.caption.monospacedDigit()).foregroundStyle(SessionChrome.secondary)
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: row.browserName))
    }
}

struct BrowserAgentRow: View {
    static let titleFont = Font.body.weight(.medium)
    let label: AgentSelectorLabel
    let identity: String?
    let activity: PaneActivity?
    let here: Bool
    let age: String?
    var showStatus = false
    var wake: Date?

    var body: some View {
        HStack(spacing: 10) {
            if label.isAgent {
                AgentRowBadge(identity: identity, activity: activity,
                              background: here ? SessionChrome.selected : SessionChrome.sidebar,
                              statusColor: activity?.color ?? .secondary)
            }
            label
            Spacer(minLength: 4)
            VStack(alignment: .trailing, spacing: 3) {
                HStack(spacing: 4) {
                    if let wake {
                        Text(wake, style: .relative)
                    } else if showStatus, let activity {
                        Text(activity.title).foregroundStyle(activity.textColor)
                    } else if let age, activity == .idle {
                        Text(verbatim: age).monospacedDigit()
                    }
                }
                if here {
                    Text("Here").fontWeight(.semibold).foregroundStyle(SessionChrome.focus)
                        .accessibilityIdentifier("goTo.here")
                }
            }
            .font(.footnote).foregroundStyle(.secondary)
            .layoutPriority(1)
        }
        .foregroundStyle(.primary)
        .browserSelection(here)
    }
}

extension View {
    func browserSelection(_ here: Bool) -> some View {
        padding(.horizontal, 9).padding(.vertical, 8).frame(minHeight: 44)
            .background(here ? SessionChrome.selected : .clear, in: RoundedRectangle(cornerRadius: 12))
            .overlay {
                if here { RoundedRectangle(cornerRadius: 12).strokeBorder(SessionChrome.focus.opacity(0.65)) }
            }
            .contentShape(Rectangle())
            .accessibilityAddTraits(here ? .isSelected : [])
    }

    func browserAgentInsets(navigation: Bool = true) -> some View {
        listRowBackground(navigation ? Color.clear : nil)
            .listRowSeparator(navigation ? .hidden : .automatic)
            .listRowInsets(navigation ? EdgeInsets(top: 1, leading: 8, bottom: 1, trailing: 8) : nil)
    }
}
