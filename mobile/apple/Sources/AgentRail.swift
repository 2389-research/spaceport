// ABOUTME: Keeps live agent status and confirmed pane navigation within thumb reach while typing.
// ABOUTME: Shares the attention-first roster and colors with the expanded session sidebar.
import SwiftUI

enum SessionChrome {
    static let terminal = Color(uiColor: UIColor { $0.userInterfaceStyle == .dark ? UIColor(white: 0.055, alpha: 1) : UIColor(white: 0.97, alpha: 1) })
    static let sidebar = ink(light: 0xEFF4F9, dark: 0x151F2C)
    static let surface = ink(light: 0xFFFFFF, dark: 0x213043)
    static let field = Color(uiColor: .tertiarySystemFill)
    static let selected = ink(light: 0xD2E8F7, dark: 0x243E54)
    static let focus = ink(light: 0x075982, dark: 0x92DBFF)
    static let key = ink(light: 0xFFFFFF, dark: 0x304055)
    static let keyboard = sidebar
    static let secondary = ink(light: 0x485E70, dark: 0xBBCADD)
    static let waiting = Color.accentColor
    static let working = PaneActivity.working.color
    static let idle = Color(uiColor: .systemGray)
    static let waitingBackground = Color.accentColor.opacity(0.14)

    static func ink(light: UInt32, dark: UInt32) -> Color {
        Color(uiColor: UIColor { traits in
            let rgb = traits.userInterfaceStyle == .dark ? dark : light
            return UIColor(red: CGFloat(rgb >> 16) / 255, green: CGFloat((rgb >> 8) & 255) / 255,
                           blue: CGFloat(rgb & 255) / 255, alpha: 1)
        })
    }
}

extension PaneActivity {
    var sessionColor: Color {
        switch self {
        case .blocked: SessionChrome.waiting
        case .working: SessionChrome.working
        case .idle: SessionChrome.idle
        }
    }

    var sessionTextColor: Color {
        self == .idle ? SessionChrome.secondary : textColor
    }

    var sessionDot: some View {
        agentDot(in: sessionColor)
    }
}

struct AgentRail: View {
    struct Section: Identifiable {
        let kind: HomeAgentSection
        let rows: [GoToPane]
        var id: HomeAgentSection { kind }
    }

    let sections: [Section]
    let focused: String?
    let expand: () -> Void
    let select: (GoToPane) -> Void

    static func groups(in view: MobileView?) -> [Section] {
        guard let view else { return [] }
        return groups(GoToPane.agents(workspaces: view.workspaces, tabs: view.tabs, panes: view.panes),
                      confirmedAtMs: view.rosterObservedAtMs)
    }

    nonisolated static func groups(_ agents: [GoToPane], confirmedAtMs: UInt64? = nil) -> [Section] {
        let grouped = Dictionary(grouping: agents) { $0.section(confirmedAtMs: confirmedAtMs) }
        return HomeAgentSection.allCases.compactMap { kind in
            grouped[kind].map { Section(kind: kind, rows: $0) }
        }
    }

    static func summary(_ sections: [Section]) -> String {
        guard !sections.isEmpty else { return "No agents" }
        var counts: [String: Int] = [:]
        for section in sections {
            let label = switch section.kind {
            case .waiting: "waiting"
            case .working: "working"
            case .finished: "finished"
            case .other: "other"
            default: "idle"
            }
            counts[label, default: 0] += section.rows.count
        }
        return ["waiting", "working", "finished", "idle", "other"].compactMap { label in
            counts[label].map { "\($0.formatted()) \(label)" }
        }.joined(separator: " · ")
    }

    static func captions(in sections: [Section]) -> [String: String] {
        let rows = sections.flatMap(\.rows)
        let names = Dictionary(grouping: rows) { $0.pane.agentName ?? $0.pane.label }
        var captions: [String: String] = [:]
        for (name, matches) in names {
            for row in matches {
                captions[row.id] = matches.count == 1 ? name : row.pane.displayPaneTitle ?? row.tab.label
            }
        }
        return captions
    }

    var body: some View {
        let captions = Self.captions(in: sections)
        VStack(spacing: 0) {
            Button(action: expand) {
                Image(systemName: "sidebar.leading").frame(width: 44, height: 44)
            }
            .accessibilityLabel("Expand agents sidebar")
            .accessibilityIdentifier("session.rail.expand")
            Divider().padding(.horizontal, 8)
            rows { row in agentButton(row, caption: captions[row.id] ?? row.pane.label) }
        }
        .buttonStyle(.plain)
        .background(SessionChrome.sidebar)
        .accessibilityElement(children: .contain)
        .accessibilityIdentifier("session.rail")
    }

    func rows<Row: View>(@ViewBuilder content: @escaping (GoToPane) -> Row) -> some View {
        ScrollView {
            LazyVStack(spacing: 2) {
                ForEach(sections) { section in
                    ForEach(section.rows) { row in
                        content(row)
                            .padding(.top, section.id != sections.first?.id && row.id == section.rows.first?.id ? 8 : 0)
                    }
                }
            }.padding(.vertical, 8)
        }
    }

    private func agentButton(_ row: GoToPane, caption: String) -> some View {
        let name = row.pane.agentName ?? row.pane.label
        let activity = PaneActivity(row.pane.status)
        let selected = row.id == focused
        let shape = RoundedRectangle(cornerRadius: 12)
        return Button { select(row) } label: {
            VStack(spacing: 4) {
                AgentBadge(identity: row.pane.agentIdentity, fallbackName: name)
                    .frame(width: 20, height: 20)
                Text(verbatim: caption).font(.caption2.weight(.semibold))
                    .foregroundStyle(selected ? SessionChrome.focus : SessionChrome.secondary)
                    .lineLimit(1).truncationMode(.middle)
            }
            .padding(.vertical, 7)
            .frame(width: 56)
            .background(selected ? SessionChrome.selected : .clear, in: shape)
            .overlay {
                if selected { shape.strokeBorder(SessionChrome.focus, lineWidth: 1.5) }
            }
            .overlay(alignment: .topTrailing) {
                if let activity {
                    activity.sessionDot.padding(2)
                        .background(SessionChrome.sidebar, in: Circle()).padding(3)
                }
            }
            .contentShape(Rectangle())
        }
        .accessibilityLabel(Text(verbatim: [name, activity?.title].compactMap { $0 }.joined(separator: ", ")))
        .accessibilityValue(Text(verbatim: [row.location, row.pane.displayPaneTitle].compactMap { $0 }.joined(separator: " › ")))
        .accessibilityAddTraits(selected ? .isSelected : [])
        .accessibilityIdentifier("session.rail.agent.\(row.id)")
    }
}
