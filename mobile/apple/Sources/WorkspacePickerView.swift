// ABOUTME: Presents a workspace directory and its pane destinations on iPhone and Duo.
// ABOUTME: Marks the live terminal separately from the workspace being inspected.
import SwiftUI

struct BrowsedWorkspace: Hashable {
    let id: String
    let boot: String
    let label: String
}

struct WorkspacePickerView: View {
    let view: MobileView
    let picker: WorkspacePicker
    let location: BrowsedWorkspace?
    let query: String
    let profile: HostProfile
    let inspect: (MobileWorkspace) -> Void
    let choose: (GoToPane) -> Void
    let menu: (GoToPane) -> PaneContextMenu
    let create: ((MobileConnection.Creation) -> Void)?
    @State private var removedPane: String?
    @State private var namingWorkspace = false
    @State private var workspaceName = ""

    private struct ListedPane: Equatable {
        let id: String
        let title: String
    }

    var body: some View {
        if let location {
            if location.boot == view.bootId, let workspace = view.workspaces.first(where: { $0.id == location.id }) {
                let groups = picker.groups(in: workspace, matching: query)
                detail(workspace, groups: groups)
            } else {
                ContentUnavailableView("Workspace unavailable", systemImage: "folder.badge.questionmark",
                                       description: Text(verbatim: "“\(location.label)” is no longer in this session."))
            }
        } else {
            directory(picker)
        }
    }

    private func directory(_ picker: WorkspacePicker) -> some View {
        let matches = picker.workspaces(matching: query)
        return Section {
            if matches.isEmpty {
                if view.workspaces.isEmpty {
                    ContentUnavailableView("No workspaces", systemImage: "folder")
                } else {
                    ContentUnavailableView.search(text: query)
                }
            }
            ForEach(matches, id: \.id) { item in
                let summary = Self.summary(picker.counts(in: item))
                let here = item.id == view.focusedWorkspace
                Button { inspect(item) } label: {
                    HStack(spacing: 10) {
                        Image(systemName: "folder").font(.subheadline)
                            .foregroundStyle(here ? SessionChrome.focus : SessionChrome.secondary)
                            .frame(width: 32, height: 32)
                            .background(SessionChrome.field, in: .rect(cornerRadius: 8))
                        VStack(alignment: .leading, spacing: 3) {
                            Text(verbatim: item.label).font(.body.weight(.medium)).lineLimit(2)
                            Text(verbatim: summary).font(.caption).foregroundStyle(SessionChrome.secondary)
                        }
                        Spacer(minLength: 3)
                        if here { Image(systemName: "checkmark.circle.fill").foregroundStyle(SessionChrome.focus) }
                        Image(systemName: "chevron.right").font(.caption.weight(.semibold)).foregroundStyle(.secondary)
                    }
                    .frame(minHeight: 44).contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text(verbatim: item.label))
                .accessibilityValue(Text(verbatim: here ? "Current workspace, " + summary : summary))
                .accessibilityAddTraits(here ? .isSelected : [])
                .accessibilityIdentifier("goTo.workspace.\(item.id)")
            }
        } header: {
            if let create {
                creationHeader("Workspaces") {
                    Button("New Workspace", systemImage: "folder.badge.plus") {
                        workspaceName = ""
                        namingWorkspace = true
                    }
                    .disabled(!view.canCreateWorkspace)
                    .accessibilityIdentifier("goTo.newWorkspace")
                }
                .alert("New Workspace", isPresented: $namingWorkspace) {
                    TextField("Workspace name", text: $workspaceName)
                    Button("Cancel", role: .cancel) {}
                    Button("Create") { create(.workspace(name: trimmedName)) }
                        .disabled(trimmedName.isEmpty)
                } message: {
                    Text(verbatim: sessionLocation)
                }
            } else { Text("Workspaces") }
        }
    }

    private func creationHeader<Control: View>(_ title: LocalizedStringKey, @ViewBuilder control: () -> Control) -> some View {
        let heading = Text(title).font(.subheadline.weight(.semibold)).accessibilityAddTraits(.isHeader)
        let button = control().frame(minHeight: 44)
        return ViewThatFits(in: .horizontal) {
            HStack(spacing: 4) {
                heading.fixedSize()
                Spacer(minLength: 4)
                button.fixedSize()
            }
            HStack(spacing: 4) {
                heading.fixedSize()
                Spacer(minLength: 4)
                button.labelStyle(.titleOnly).fixedSize()
            }
            VStack(alignment: .leading, spacing: 0) {
                heading
                button
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .fixedSize(horizontal: false, vertical: true)
        .textCase(nil)
        .buttonStyle(.borderless)
    }

    private var trimmedName: String {
        workspaceName.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private var sessionLocation: String { "\(profile.session) on \(profile.address.destination)" }

    static func summary(_ counts: (tabs: Int, panes: Int)) -> String {
        "\(counts.tabs) \(counts.tabs == 1 ? "tab" : "tabs") · \(counts.panes) \(counts.panes == 1 ? "pane" : "panes")"
    }

    @ViewBuilder private func detail(_ workspace: MobileWorkspace, groups: [WorkspacePicker.Group]) -> some View {
        let listed = groups.flatMap { $0.panes.map { ListedPane(id: $0.id, title: title($0)) } }
        if let removedPane {
            Label { Text(verbatim: "“\(removedPane)” is no longer in this workspace.") } icon: {
                Image(systemName: "info.circle")
            }
            .font(.footnote).foregroundStyle(.secondary)
        }
        if groups.isEmpty {
            Section {
                if query.contains(where: { !$0.isWhitespace }) {
                    ContentUnavailableView.search(text: query)
                } else {
                    ContentUnavailableView("No panes in this workspace", systemImage: "rectangle.split.2x1")
                }
            } header: { terminalHeader(workspace) }
        }
        ForEach(groups) { group in
            Section {
                if group.panes.isEmpty { Text("No panes in this tab").foregroundStyle(.secondary) }
                ForEach(group.panes) { row in
                    paneRow(row)
                }
                if group.tab.id == view.focusedTab, workspace.id == view.focusedWorkspace,
                   query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
                   let map = view.paneMap, map.panes.count > 1 {
                    PaneMapView(view: view) { id in
                        if let pane = group.panes.first(where: { $0.id == id }) { choose(pane) }
                    }
                }
            } header: {
                VStack(alignment: .leading, spacing: 0) {
                    if group.id == groups.first?.id { terminalHeader(workspace) }
                    Text(verbatim: group.tab.label).textCase(nil)
                }
                .fixedSize(horizontal: false, vertical: true)
            }
        }
        .onChange(of: listed) { previous, now in
            let currentIDs = Set(now.map(\.id))
            let visibleLoss = previous.filter { !currentIDs.contains($0.id) }
            guard !visibleLoss.isEmpty else { return }
            // A pane hidden by the search query still exists in the roster.
            let liveIDs = Set(view.panes.map(\.id))
            if let lost = visibleLoss.first(where: { !liveIDs.contains($0.id) }) { removedPane = lost.title }
        }
    }

    @ViewBuilder private func terminalHeader(_ workspace: MobileWorkspace) -> some View {
        if let create {
            creationHeader("Terminals") {
                Button("New Terminal", systemImage: "plus.rectangle") {
                    create(.terminal(workspace: workspace.id))
                }
                .disabled(!view.canCreateTab)
                .accessibilityHint(Text(verbatim: "Opens a terminal in " + workspace.label))
                .accessibilityIdentifier("goTo.newTerminal")
            }
        }
    }

    private func title(_ row: GoToPane) -> String {
        AgentSelectorLabel.displayTitle(row.pane.terminalTitle, address: profile.address) ?? row.pane.label
    }

    private func paneRow(_ row: GoToPane) -> some View {
        let name = title(row)
        let detail = [row.pane.label == name ? nil : row.pane.label, row.pane.agentName]
            .compactMap { $0 }.joined(separator: " · ")
        let here = row.isFocused(in: view)
        return Button { choose(row) } label: {
            if row.pane.agentName != nil {
                let activity = PaneActivity(row.pane.status)
                BrowserAgentRow(label: row.browserLabel(address: profile.address), identity: row.pane.agentIdentity,
                                activity: activity, here: here, age: nil, showStatus: true)
                    .accessibilityLabel(Text(verbatim: detail.isEmpty ? name : "\(name), \(detail)"))
                    .accessibilityValue(Text(verbatim: activity?.title ?? ""))
            } else {
                HStack(spacing: 6) {
                    VStack(alignment: .leading, spacing: 3) {
                        Text(verbatim: name).font(.body.weight(.medium)).lineLimit(2)
                        if !detail.isEmpty { Text(verbatim: detail).font(.caption).foregroundStyle(.secondary).lineLimit(2) }
                    }
                    Spacer(minLength: 2)
                    if let activity = PaneActivity(row.pane.status) {
                        activity.sessionDot
                        Text(activity.title).font(.caption).foregroundStyle(activity.sessionTextColor)
                    }
                    if here { Image(systemName: "checkmark").font(.caption.weight(.bold)) }
                }
                .browserSelection(here)
            }
        }
        .buttonStyle(.plain)
        .browserAgentInsets()
        .accessibilityIdentifier("goTo.pane.\(row.id)")
        .modifier(menu(row))
    }
}
