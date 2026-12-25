// ABOUTME: Presents observed agents and saved sessions on Home.
// ABOUTME: Labels cached activity with the relative time of the observation.
import SwiftUI

enum HostBrowserScope: Hashable {
    case allHosts
    case host(UUID)

    func catalog(in catalog: HostCatalog) -> HostCatalog {
        switch self {
        case .allHosts: catalog
        case let .host(id):
            HostCatalog(hosts: catalog.hosts.filter { $0.id == id },
                        sessions: catalog.sessions.filter { $0.hostID == id })
        }
    }
}

struct HomeHostGroup: Identifiable {
    let host: SavedHost
    let sessionCount: Int
    let matches: [SavedSession]
    var id: UUID { host.id }
}

struct BrowserHeading<Detail: View>: View {
    let items: [BrowserBreadcrumbs.Item]
    @ViewBuilder let detail: Detail

    var body: some View {
        VStack(alignment: .leading, spacing: 3) {
            BrowserBreadcrumbs(items: items).tint(SessionChrome.focus)
            detail.font(.caption).foregroundStyle(SessionChrome.secondary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(.horizontal, 14)
    }
}

struct BrowserSearch: View {
    let prompt: String
    @Binding var query: String
    @FocusState.Binding var focused: Bool
    var sidebar = false
    var prepareFocus: (() -> Void)?

    var body: some View {
        HStack(spacing: 6) {
            Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
            TextField(prompt, text: $query, prompt: Text(verbatim: prompt).foregroundColor(SessionChrome.secondary))
                .focused($focused).font(.subheadline)
                .textInputAutocapitalization(.never).autocorrectionDisabled().submitLabel(.search)
                .accessibilityLabel(Text(verbatim: prompt))
                .accessibilityIdentifier(sidebar ? "session.sidebar.search" : "browser.search")
                .overlay {
                    // Record the terminal target before UIKit transfers first responder.
                    if let prepareFocus, !focused {
                        Button {
                            prepareFocus()
                            focused = true
                        } label: { Color.clear.contentShape(Rectangle()) }
                        .buttonStyle(.plain).accessibilityLabel(Text(verbatim: prompt))
                    }
                }
            if focused || query.contains(where: { !$0.isWhitespace }) {
                Button {
                    query = ""
                    focused = false
                } label: {
                    Image(systemName: "xmark.circle.fill").frame(width: 44, height: 44)
                }.accessibilityLabel("Cancel search").accessibilityIdentifier("browser.clearSearch")
            }
        }
        .padding(.leading, 9).frame(minHeight: 44)
        .background(SessionChrome.field, in: RoundedRectangle(cornerRadius: 10))
        .padding(.horizontal, 10).padding(.vertical, 3)
    }
}

extension HostCatalog {
    func homeHosts(matching query: String) -> [HomeHostGroup] {
        let search = AgentQuery(query)
        let byHost = Dictionary(grouping: sessions, by: \.hostID)
        return hosts.compactMap { host in
            let saved = byHost[host.id] ?? []
            let location = [host.title, host.address.destination, host.login.title].joined(separator: " ")
            let hostMatches = search.words.isEmpty || search.score(names: [], location: location) != nil
            let matches = hostMatches ? saved : saved.filter { search.score(names: [$0.name], location: location) != nil }
            guard hostMatches || !matches.isEmpty else { return nil }
            return HomeHostGroup(host: host, sessionCount: saved.count, matches: matches)
        }
    }
}

private extension SessionStatusSnapshot {
    var activity: PaneActivity? {
        if blocked > 0 { return .blocked }
        if working > 0 { return .working }
        return hasIdle ? .idle : nil
    }

    var blockedLabel: String { blocked == 1 ? "1 needs you" : "\(blocked) need you" }
    var labels: [String] {
        var labels: [String] = []
        if blocked > 0 { labels.append(blockedLabel) }
        if working > 0 { labels.append("\(working) working") }
        if labels.isEmpty && hasIdle { labels.append("Idle") }
        return labels
    }
}

struct AgentSectionHeader: View {
    let section: HomeAgentSection
    let count: Int

    private var color: Color {
        switch section {
        case .waiting: PaneActivity.blocked.sessionTextColor
        case .working: PaneActivity.working.sessionTextColor
        default: SessionChrome.secondary
        }
    }

    var body: some View {
        HStack(spacing: 6) {
            Text(section.title)
            Text(count.formatted()).monospacedDigit().foregroundStyle(SessionChrome.secondary)
        }
        .font(.subheadline.weight(.semibold)).foregroundStyle(color).textCase(nil)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(section.title))
        .accessibilityValue(Text(count.formatted()))
        .accessibilityAddTraits(.isHeader)
    }
}

struct HomeAgentsSection: View {
    let agents: [HomeAgent]
    let reviewOnly: Bool
    let searching: Bool
    let showHost: Bool
    let showSession: Bool
    let focused: HomeAgent.ID?
    let now: Date
    let mark: (HomeAgent, AgentMarkAction) -> Void
    let open: (HomeAgent) -> Void

    @State private var showQuiet = false

    private var emptyMessage: String {
        if searching { return "No matching agents." }
        return reviewOnly ? "No agents have finished work to review." : "Open a session to see its agents here."
    }

    private struct LabelPath: Hashable {
        let hostname: String
        let session: String
        let name: String
        let location: String

        init(_ row: HomeAgent) {
            hostname = row.profile.hostname
            session = row.profile.session
            name = row.agent.name
            location = row.agent.location
        }
    }

    var body: some View {
        let groups = Dictionary(grouping: agents, by: LabelPath.init)
        let multipleSessions = Set(agents.map { $0.profile.id }).count > 1
        let accountCount = Set(agents.map { $0.profile.address }).count
        let bySection = Dictionary(grouping: agents) { $0.displaySection(at: now) }
        let sections = HomeAgentSection.allCases.filter { bySection[$0] != nil }
        if agents.isEmpty {
            Section {
                Text(emptyMessage)
                    .font(.subheadline).foregroundStyle(.secondary).listRowBackground(Color.clear)
            }
        }
        ForEach(sections, id: \.self) { section in
            Section {
                ForEach(section == .quiet && !showQuiet && !searching ? [] : bySection[section] ?? []) { row in
                    let duplicates = groups[LabelPath(row)] ?? []
                    let hasSamePane = duplicates.contains { $0.agent.paneId == row.agent.paneId && $0.id != row.id }
                    let detail = [
                        duplicates.contains { $0.profile.port != row.profile.port } ? "Port \(row.profile.port)" : "",
                        duplicates.contains { $0.profile.username != row.profile.username } ? "Account " + row.profile.username : "",
                        duplicates.count > 1 ? "Pane \(row.agent.paneId)" : "",
                        hasSamePane ? row.profile.login.title : ""
                    ].filter { !$0.isEmpty }.joined(separator: " · ")
                    let activity = PaneActivity(row.agent.status)
                    let markLabel: String? = switch section {
                    case .snoozed: row.agent.marks?.snoozeUntil.map { "Snoozed until " + $0.formatted(date: .abbreviated, time: .shortened) }
                    case .pinned: "Pinned"
                    default: nil
                    }
                    let spokenStatus = [markLabel, activity?.title, row.ageLabel].compactMap { $0 }.joined(separator: " ")
                    let path = row.agent.locationLabels
                    let label = AgentSelectorLabel(name: row.agent.name, terminalTitle: row.agent.terminalTitle,
                                                   workspace: path.workspace, tab: path.tab,
                                                   host: showHost ? row.host.title : "",
                                                   session: showSession ? row.profile.session : "",
                                                   detail: detail, font: BrowserAgentRow.titleFont, paneTitle: row.agent.paneTitle, address: row.profile.address)
                    let spokenLabel = [row.agent.name, row.profile.hostname, row.profile.session, row.agent.location, detail]
                        .filter { !$0.isEmpty }.joined(separator: ", ")
                    let here = focused == row.id
                    Button { open(row) } label: {
                        BrowserAgentRow(label: label, identity: row.agent.agentIdentity, activity: activity,
                                        here: here, age: row.ageLabel,
                                        wake: section == .snoozed ? row.agent.marks?.snoozeUntil : nil)
                    }
                    .buttonStyle(.plain)
                    .browserAgentInsets()
                    .accessibilityLabel(Text(verbatim: spokenLabel))
                    .accessibilityValue(Text("\(String(label.heading.characters)), \(spokenStatus), last seen \(row.seenAt, format: .relative(presentation: .named))"))
                    .accessibilityIdentifier("home.agent.\(row.profile.id).\(row.agent.bootId).\(row.agent.paneId)")
                    .modifier(AgentMarkActions(row: row, snoozed: section == .snoozed) { mark(row, $0) })
                }
            } header: {
                if section == .quiet && !searching {
                    Button { showQuiet.toggle() } label: {
                        Label("Quiet (\(bySection[section]?.count ?? 0))", systemImage: showQuiet ? "chevron.down" : "chevron.right")
                    }.accessibilityValue(showQuiet ? "Expanded" : "Collapsed")
                } else {
                    AgentSectionHeader(section: section, count: bySection[section]?.count ?? 0)
                }
            }
        }
        if let first = agents.first, let latest = agents.map(\.seenAt).max() {
            Group {
                if accountCount > 1 {
                    Text("From \(accountCount) SSH accounts · Latest observation \(latest, format: .relative(presentation: .named))")
                } else if multipleSessions {
                    Text("From agents on \(first.host.title) · Latest observation \(latest, format: .relative(presentation: .named))")
                } else {
                    Text("From agents on \(first.host.title) · Last seen \(latest, format: .relative(presentation: .named))")
                }
            }
            .font(.caption).foregroundStyle(SessionChrome.secondary)
            .listRowBackground(Color.clear).listRowSeparator(.hidden)
        }
    }
}

struct HomeSessionRow: View {
    let session: SavedSession
    var live = false
    var refreshFailed = false

    var body: some View {
        HStack(spacing: 12) {
            if let status = session.lastStatus {
                status.activity?.dot
            } else {
                Circle().strokeBorder(style: StrokeStyle(lineWidth: 1.5, dash: [2, 2]))
                    .foregroundStyle(.secondary).frame(width: 9, height: 9).accessibilityHidden(true)
            }
            VStack(alignment: .leading, spacing: 3) {
                Text(session.name).foregroundStyle(.primary)
                if let status = session.lastStatus {
                    let labels = status.labels.joined(separator: " · ")
                    Group {
                        if live {
                            Text(labels.isEmpty ? "Live" : "Live · " + labels)
                        } else {
                            Text("\(labels.isEmpty ? "" : labels + " · ")Last seen \(status.seenAt, format: .relative(presentation: .named))")
                        }
                    }
                    .font(.footnote).foregroundStyle(.secondary)
                    if refreshFailed && !live { Text("Couldn’t refresh").font(.footnote).foregroundStyle(.secondary) }
                } else {
                    Text("Not opened yet").font(.footnote).foregroundStyle(.secondary)
                }
            }
            Spacer()
            Image(systemName: "chevron.right").font(.caption.weight(.semibold)).foregroundStyle(.tertiary)
        }
        .padding(.vertical, 3).contentShape(Rectangle())
    }
}
