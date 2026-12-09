// ABOUTME: Browses a live session's agents, workspaces, and terminals at either width.
// ABOUTME: Returns to the terminal after Herdr confirms a selected pane and its input target.
import OSLog
import SwiftUI

enum GoToSection: String, Identifiable {
    case agents, workspaces
    var id: Self { self }
}

struct GoToBrowserState {
    var page: GoToSection?
    var workspace: BrowsedWorkspace?
    var query = ""
    var sheetRequest: GoToSheet.Jump?
    var sheetIssue: String?

    mutating func backToSession() {
        workspace = nil
        query = ""
    }
}

struct GoToSheet: View {
    enum Purpose { case navigation, draftRecipient }
    @Environment(\.scenePhase) private var scenePhase
    @Environment(\.dismiss) private var dismiss
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @ObservedObject var connection: MobileConnection
    let presentation: UUID
    @Binding var browser: GoToBrowserState
    var purpose: Purpose = .navigation
    var disconnect: (() -> Void)?
    var home: (() -> Void)?
    var browseHost: (() -> Void)?
    var returnToTerminal: (() -> Void)?
    var hostTitle: String?
    var findInTerminal: ((InputTarget) -> Void)?
    var onArrival: (() -> Void)?
    var onCreate: (() -> Void)?

    struct Sidebar {
        let expand: () -> Void
        let hostDetails: () -> Void
        let rail: Bool
        let expandedWidth: CGFloat?
        let keyboard: Binding<Bool>
        let keyboardHandoff: PaneKeyboardHandoff
        let request: Binding<Jump?>
        let revealAgentsID: UUID?
    }

    var sidebar: Sidebar?
    @State private var sheetSearching = false
    @State private var searchReturnTarget: InputTarget?
    @FocusState private var searching: Bool
    @State private var peek: Peek?
    private struct Peek: Identifiable {
        let row: GoToPane
        let boot: String
        let generation: UUID
        var id: String { row.id }
    }
    @State private var rename: Peek?
    @State private var renameLabel = ""
    private var request: Jump? {
        get { if let sidebar { return sidebar.request.wrappedValue }; return browser.sheetRequest }
        nonmutating set {
            if let sidebar { sidebar.request.wrappedValue = newValue } else { browser.sheetRequest = newValue }
        }
    }
    private func reportIssue(_ message: String) {
        if sidebar == nil { browser.sheetIssue = message } else { connection.message = message }
    }

    struct Jump {
        let started: ContinuousClock.Instant
        let pane: GoToPane
        let expectedAgent: String?
        let boot: String
        let generation: UUID
        let revision: UInt64
        enum Keyboard {
            case closed, restoreOnArrival, held

            @MainActor func showOnArrival(requested: Bool, handoff: PaneKeyboardHandoff, hasSurface: Bool) -> Bool {
                switch self {
                case .closed: requested
                case .restoreOnArrival: true
                case .held: requested && hasSurface && handoff.isFirstResponder
                }
            }
        }
        let keyboard: Keyboard

        @MainActor static func begin(to pane: GoToPane, view: MobileView, connection: MobileConnection,
                                     presentation: UUID, generation: UUID, expectedAgent: String?, restoreKeyboard: Bool, handoff: PaneKeyboardHandoff?, historyForward: Bool? = nil) -> Self? {
            guard connection.acceptsInput(from: presentation) else { return nil }
            let outgoing = connection.directPane?.surface
            let started = ContinuousClock.now
            guard let revision = connection.goTo(pane, boot: view.bootId, generation: generation, expectedAgent: expectedAgent, historyForward: historyForward) else { return nil }
            var keyboard: Keyboard = restoreKeyboard ? .restoreOnArrival : .closed
            if restoreKeyboard, let handoff, outgoing?.holdKeyboard(using: handoff) == true { keyboard = .held }
            return Jump(started: started, pane: pane, expectedAgent: expectedAgent, boot: view.bootId,
                        generation: generation, revision: revision, keyboard: keyboard)
        }
    }

    var body: some View {
        VStack(spacing: 0) { picker }
            .onChange(of: request?.revision, initial: true) { _, _ in checkArrival() }
            .onChange(of: connection.view?.version) { _, _ in checkArrival() }
            .onChange(of: sidebar?.revealAgentsID) { _, id in
                if id != nil { backToSession() }
            }
            .onChange(of: searching) { _, active in
                guard let sidebar else { return }
                if active {
                    if sidebar.keyboard.wrappedValue {
                        searchReturnTarget = connection.view?.focusedPaneTarget
                        sidebar.keyboard.wrappedValue = false
                    }
                } else {
                    let target = searchReturnTarget
                    searchReturnTarget = nil
                    if let target, target == connection.view?.focusedPaneTarget, request == nil,
                       scenePhase == .active, connection.acceptsInput(from: presentation) {
                        sidebar.keyboard.wrappedValue = true
                    }
                }
            }
            .onChange(of: scenePhase) { _, phase in
                if phase == .background { searchReturnTarget = nil }
            }
            .onDisappear {
                if connection.presentationID == presentation, let request {
                    endKeyboardHandoff(request)
                    self.request = nil
                    connection.cancelGoTo(generation: request.generation)
                }
            }
            .overlay(alignment: .bottom) {
                if let request {
                    GoToProgress(name: request.expectedAgent ?? request.pane.pane.label)
                        .id(request.revision)
                }
            }
            .sheet(item: $peek) { item in
                NavigationStack {
                    ScrollView { peekView(item) }
                        .navigationTitle("Pane preview").navigationBarTitleDisplayMode(.inline)
                        .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { peek = nil } } }
                }
                .presentationDetents([.medium, .large])
                .onChange(of: connection.view?.bootId) { _, boot in if boot != item.boot { peek = nil } }
            }
            .alert("Rename pane", isPresented: Binding(get: { rename != nil }, set: { if !$0 { rename = nil } }), presenting: rename) { item in
                TextField("Pane name", text: $renameLabel)
                Button("Rename") { apply(.rename(label: renameLabel), to: item) }
                Button("Cancel", role: .cancel) {}
            }
            .alert("Go To", isPresented: Binding(get: { sidebar == nil && browser.sheetIssue != nil }, set: {
                if sidebar == nil, !$0 { browser.sheetIssue = nil }
            })) {
                Button("OK") { browser.sheetIssue = nil }
            } message: { Text(browser.sheetIssue ?? "") }
    }
}

// MARK: - Picker

extension GoToSheet {
    private var agentSections: [AgentRail.Section] {
        return AgentRail.groups(in: connection.view)
    }

    private var workspacePicker: WorkspacePicker? {
        guard (purpose == .navigation || selectedPage == .workspaces), let view = connection.view else { return nil }
        return WorkspacePicker(workspaces: view.workspaces, tabs: view.tabs, panes: view.panes)
    }

    @ViewBuilder private var picker: some View {
        if let sidebar {
            if sidebar.rail {
                let view = connection.view
                let token = connection.generation
                AgentRail(sections: agentSections,
                          focused: view?.focusedPane, expand: sidebar.expand) { row in
                    guard let view else { return }
                    jump(to: row, view: view, token: token, expectedAgent: row.pane.agentName)
                }
                .frame(width: SessionLayout.Sidebar.rail.width)
                .transition(.opacity)
            } else {
                sessionBrowser
                    // Keep labels at their reading width while the column collapses.
                    .frame(width: sidebar.expandedWidth)
                    .background(SessionChrome.sidebar)
                    .transition(.opacity)
                    .accessibilityElement(children: .contain)
                    .accessibilityIdentifier("session.browser.sidebar")
            }
        } else if purpose == .draftRecipient {
            NavigationStack { recipientContent(workspaces: workspacePicker) }
                .presentationCornerRadius(34)
                .presentationDragIndicator(.visible)
        } else {
            sessionBrowser
        }
    }

    private var breadcrumbs: [BrowserBreadcrumbs.Item] {
        var items: [BrowserBreadcrumbs.Item] = [
            .init(title: "All hosts", id: "browser.allHosts", open: home),
            .init(title: hostTitle ?? connection.profile.address.endpoint, id: "browser.host", open: browseHost),
            .init(title: connection.profile.session, id: "browser.session",
                  open: browser.workspace == nil ? nil : backToSession)
        ]
        if let detail = browser.workspace {
            items.append(.init(title: workspaceTitle(detail), id: "browser.workspace", open: nil))
        }
        return items
    }

    private func backToSession() {
        clearSearch()
        browser.backToSession()
    }

    private var sessionBrowser: some View {
        let detailPicker = browser.workspace == nil ? nil : workspacePicker
        return VStack(spacing: 0) {
            HStack(spacing: 6) {
                Button {
                    if browser.workspace != nil { backToSession() } else { browseHost?() }
                } label: {
                    Image(systemName: "chevron.backward").frame(width: 44, height: 44)
                }
                .accessibilityLabel("Back")
                .accessibilityIdentifier(browser.workspace == nil ? "browser.back" : "goTo.workspace.back")
                Button {
                    if let target = connection.view?.inputTarget { findInTerminal?(target) }
                } label: {
                    Image(systemName: "text.magnifyingglass").frame(width: 44, height: 44)
                }
                .disabled(request != nil || connection.view?.inputTarget == nil || connection.view?.inputTarget?.popupId != nil)
                .accessibilityLabel("Find in Terminal")
                .accessibilityIdentifier("session.find")
                Spacer(minLength: 0)
                Button(action: { returnToTerminal?() }) {
                    ViewThatFits(in: .horizontal) {
                        Label("Return to terminal", systemImage: "terminal").fixedSize()
                        Text("Return to terminal")
                    }
                    .font(.subheadline.weight(.medium)).frame(minHeight: 44)
                }
                .accessibilityLabel("Return to terminal")
                .accessibilityIdentifier("browser.terminal")
            }.padding(.trailing, 10)
            VStack(spacing: 0) {
                VStack(alignment: .leading, spacing: 3) {
                    BrowserBreadcrumbs(items: breadcrumbs)
                    if let detail = browser.workspace {
                        counts(for: detail, in: detailPicker)
                    } else if connection.phase == .ready {
                        Text("Session · Connected").font(.caption).foregroundStyle(.secondary)
                    }
                }.frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 14)
                sidebarSearch
                choices(workspaces: detailPicker).listStyle(.plain).scrollContentBackground(.hidden)
                if sidebar == nil, let picker = detailPicker {
                    Divider()
                    currentTerminal(in: picker)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.horizontal).padding(.vertical, 6)
                }
            }
            .id(browser.workspace)
            .transition(reduceMotion ? .opacity : .move(edge: browser.workspace == nil ? .leading : .trailing))
        }
        .clipped()
        .animation(reduceMotion ? nil : .easeOut(duration: 0.22), value: browser.workspace)

    }

    private var sidebarSearch: some View {
        HStack(spacing: 6) {
            Image(systemName: "magnifyingglass").foregroundStyle(SessionChrome.secondary)
            TextField(searchPrompt, text: $browser.query)
                .focused($searching).font(.subheadline)
                .autocorrectionDisabled().textInputAutocapitalization(.never)
                .accessibilityLabel(Text(verbatim: searchPrompt)).accessibilityIdentifier(sidebar == nil ? "browser.search" : "session.sidebar.search")
                .submitLabel(.search)
                .overlay {
                    // Capture the terminal target before UIKit transfers first responder to search.
                    if let sidebar, sidebar.keyboard.wrappedValue, !searching {
                        Button {
                            searchReturnTarget = connection.view?.focusedPaneTarget
                            sidebar.keyboard.wrappedValue = false
                            searching = true
                        } label: { Color.clear.contentShape(Rectangle()) }
                        .buttonStyle(.plain).accessibilityLabel(Text(verbatim: searchPrompt))
                    }
                }
            if searching || isSearching {
                Button {
                    browser.query = ""
                    searching = false
                } label: {
                    Image(systemName: "xmark.circle.fill").frame(width: 44, height: 44)
                }.accessibilityLabel("Cancel search").accessibilityIdentifier("browser.clearSearch")
            }
        }
        .padding(.leading, 9).frame(height: 38)
        .background(SessionChrome.field, in: RoundedRectangle(cornerRadius: 10))
        .padding(.horizontal, 10).padding(.vertical, 3)
    }

    private func sidebarFooter(_ sidebar: Sidebar, sections: [AgentRail.Section], workspaces: WorkspacePicker?) -> some View {
        VStack(spacing: 0) {
            Divider()
            HStack(spacing: 6) {
                if browser.workspace != nil, let workspaces {
                    currentTerminal(in: workspaces)
                } else if connection.view != nil, connection.phase == .ready {
                    Text(verbatim: AgentRail.summary(sections))
                        .font(.caption).monospacedDigit().foregroundStyle(SessionChrome.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityIdentifier("session.agentCounts")
                }
                Spacer()
                Button(action: sidebar.hostDetails) {
                    Image(systemName: "info.circle").frame(width: 44, height: 44).contentShape(Rectangle())
                }.accessibilityLabel("Host details").accessibilityIdentifier("session.hostDetails")
            }.padding(.leading, 14).padding(.trailing, 4)
        }.buttonStyle(.plain)
    }

    private var pagePicker: some View {
        Picker("Browse", selection: Binding(get: { selectedPage }, set: { page in
            guard page != selectedPage else { return }
            selectPage(page)
        })) {
            Text("Agents").tag(GoToSection.agents)
            Text("Workspaces").tag(GoToSection.workspaces)
        }
        .pickerStyle(.segmented).padding(.horizontal, sidebar == nil ? 16 : 10).padding(.vertical, 4)
        .accessibilityIdentifier("goTo.browse")
    }

    private func selectPage(_ page: GoToSection) {
        clearSearch()
        browser.workspace = nil
        browser.page = page
    }

    private func clearSearch() {
        browser.query = ""
        searching = false
        sheetSearching = false
    }

    private func workspaceTitle(_ detail: BrowsedWorkspace) -> String {
        guard let view = connection.view, view.bootId == detail.boot else { return detail.label }
        return view.workspaces.first { $0.id == detail.id }?.label ?? detail.label
    }

    private var searchPrompt: String {
        if purpose == .navigation {
            return "Search " + (browser.workspace.map(workspaceTitle) ?? connection.profile.session)
        }
        guard selectedPage == .workspaces else { return "Search agents and panes" }
        return browser.workspace.map { "Search panes in " + workspaceTitle($0) } ?? "Search workspaces"
    }

    private var browseBackButton: some View {
        Button {
            clearSearch()
            browser.workspace = nil
        } label: {
            Label("Workspaces", systemImage: "chevron.backward")
        }
        .labelStyle(.titleAndIcon)
        .frame(minHeight: 44)
        .accessibilityIdentifier("goTo.workspace.back")
    }

    @ViewBuilder private func counts(for detail: BrowsedWorkspace, in picker: WorkspacePicker?) -> some View {
        if let view = connection.view, let picker, detail.boot == view.bootId,
           let workspace = view.workspaces.first(where: { $0.id == detail.id }) {
            let counts = picker.counts(in: workspace)
            let description = purpose == .draftRecipient ? WorkspacePickerView.summary(counts)
                : "Workspace · \(counts.panes.formatted()) \(counts.panes == 1 ? "terminal" : "terminals")"
            Text(verbatim: description).font(.caption).foregroundStyle(.secondary)
        }
    }

    private func currentTerminal(in picker: WorkspacePicker) -> some View {
        let view = connection.view
        let pane = picker.current(workspaceID: view?.focusedWorkspace, tabID: view?.focusedTab, paneID: view?.focusedPane)
        let path = pane.map { row in
            let name = AgentSelectorLabel.displayTitle(row.pane.terminalTitle, address: connection.profile.address) ?? row.pane.label
            return "\(row.location) › \(name)"
        } ?? "Unavailable"
        return VStack(alignment: .leading, spacing: 1) {
            Text("Current terminal").font(.caption2).foregroundStyle(.secondary)
            Text(verbatim: path).font(.caption.weight(.medium)).lineLimit(2)
        }
        .accessibilityElement(children: .combine)
        .accessibilityIdentifier("goTo.currentTerminal")
    }

    private func recipientContent(workspaces: WorkspacePicker?) -> some View {
        VStack(spacing: 0) {
            if browser.workspace == nil, !isSearching { pagePicker }
            if let browsed = browser.workspace, !sheetSearching {
                counts(for: browsed, in: workspaces)
                    .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal)
            }
            choices(workspaces: workspaces)
            if browser.workspace != nil, let workspaces {
                Divider()
                currentTerminal(in: workspaces)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal).padding(.vertical, 6)
            }
        }
            .searchable(text: $browser.query, isPresented: $sheetSearching, placement: .navigationBarDrawer(displayMode: .always),
                        prompt: Text(verbatim: searchPrompt))
            .navigationTitle(browser.workspace.map(workspaceTitle) ?? "Choose a pane")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    if browser.workspace != nil { browseBackButton }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done") { dismiss() }.accessibilityIdentifier("goTo.done")
                }
            }
    }

    @ViewBuilder private func choices(workspaces: WorkspacePicker?) -> some View {
        if let view = connection.view, browser.workspace == nil, !isSearching, purpose == .navigation || workspaces == nil {
            LiveAgentList(connection: connection, presentation: presentation, focus: view.focusedPane, actions: view.paneActions,
                          ready: connection.phase == .ready, navigating: request != nil) { rows in
                let picker = workspacePicker
                navigationList(rows, workspaces: picker).disabled(request != nil)
                if let sidebar { sidebarFooter(sidebar, sections: rows, workspaces: picker) }
            }
            .equatable()
            .id(connection.generation)
            .id(view.bootId)
        } else {
            let picker = workspaces ?? workspacePicker
            navigationList([], workspaces: picker).disabled(request != nil)
            if let sidebar {
                sidebarFooter(sidebar, sections: browser.workspace == nil ? agentSections : [], workspaces: picker)
            }
        }
    }

    private func navigationList(_ sections: [AgentRail.Section], workspaces: WorkspacePicker?) -> some View {
        List {
            if let view = connection.view {
                let token = connection.generation
                if browser.workspace == nil, purpose == .navigation || workspaces == nil {
                    if isSearching {
                        let rows = GoToPane.search(browser.query, workspaces: view.workspaces, tabs: view.tabs, panes: view.panes,
                                                   recent: connection.panePreviews.recent)
                        let agents = rows.filter { $0.pane.agentName != nil }
                        let panes = rows.filter { $0.pane.agentName == nil }
                        if !agents.isEmpty {
                            agentGroups(view, token: token, sections: AgentRail.groups(agents, confirmedAtMs: view.rosterObservedAtMs))
                        }
                        if !panes.isEmpty {
                            Section("Other panes") {
                                ForEach(panes) { row in destinationRow(row, in: view, token: token) }
                            }
                        }
                        if rows.isEmpty, workspaces?.workspaces(matching: browser.query).isEmpty != false {
                            ContentUnavailableView.search(text: browser.query)
                        }
                    } else {
                        agentGroups(view, token: token, sections: sections)
                    }
                }
                if let workspaces, purpose == .draftRecipient || browser.workspace != nil ||
                    !isSearching || !workspaces.workspaces(matching: browser.query).isEmpty {
                    workspaceRows(view, token: token, workspaces: workspaces)
                }
            }
            if let disconnect, purpose == .navigation, !isSearching, browser.workspace == nil {
                Section {
                    #if DEBUG
                    ServicePreviewControls(connection: connection)
                    #endif
                    Button("Copy connection diagnostics", systemImage: "doc.on.doc") {
                        UIPasteboard.general.string = connection.diagnosticReport()
                    }
                    Button("Disconnect", systemImage: "power", role: .destructive) {
                        if connection.presentationID == presentation { disconnect() }
                    }.accessibilityIdentifier("session.disconnect")
                }
            }
        }
    }

    private func workspaceRows(_ view: MobileView, token: UUID, workspaces: WorkspacePicker) -> some View {
        WorkspacePickerView(view: view, picker: workspaces, location: browser.workspace, query: browser.query, profile: connection.profile,
                            inspect: { item in
            clearSearch()
            if purpose == .draftRecipient { browser.page = .workspaces }
            browser.workspace = BrowsedWorkspace(id: item.id, boot: view.bootId, label: item.label)
        }, choose: { row in
            jump(to: row, view: view, token: token, expectedAgent: purpose == .draftRecipient ? row.pane.agentName : nil)
        }, menu: { row in
            paneMenu(row, in: view, token: token)
        }, create: purpose == .navigation ? { item in
            do {
                try connection.create(item, boot: view.bootId, generation: token, from: presentation)
                searchReturnTarget = nil
                clearSearch()
                sidebar?.keyboard.wrappedValue = false
                onCreate?()
                if sidebar == nil { finishPicking() }
            } catch { reportIssue(error.localizedDescription) }
        } : nil)
        .id(browser.workspace?.id)
        .id(view.bootId)
        .id(token)
        .disabled(!connection.acceptsInput(from: presentation) || view.goToPending || view.disconnected)
    }

    private var selectedPage: GoToSection {
        if let page = browser.page { return page }
        if let view = connection.view, !view.panes.contains(where: { $0.agentName != nil }) { return .workspaces }
        return .agents
    }

    private var isSearching: Bool { browser.query.contains { !$0.isWhitespace } }

    @ViewBuilder private func agentGroups(_ view: MobileView, token: UUID, sections: [AgentRail.Section]) -> some View {
        if purpose == .navigation {
            Section("Agents") {
                if sections.isEmpty {
                    Text("No agents in this session.").foregroundStyle(.secondary)
                }
                ForEach(sections) { section in
                    ForEach(section.rows) { row in destinationRow(row, in: view, token: token) }
                }
            }
        } else {
            ForEach(sections) { section in
                Section {
                    ForEach(section.rows) { row in destinationRow(row, in: view, token: token) }
                } header: {
                    HStack(spacing: 6) {
                        Text(section.kind.title)
                        Text(section.rows.count.formatted()).monospacedDigit().foregroundStyle(SessionChrome.secondary)
                    }.font(.caption.weight(.semibold)).textCase(nil)
                        .foregroundStyle(section.rows.first.flatMap { PaneActivity($0.pane.status) }?.sessionTextColor ?? SessionChrome.secondary)
                        .accessibilityElement(children: .combine)
                }
            }
            if sections.isEmpty && !isSearching { Text("No agents in this session.").foregroundStyle(.secondary).listRowBackground(Color.clear) }
        }
    }

    private func destinationRow(_ row: GoToPane, in view: MobileView, token: UUID) -> some View {
        Button {
            jump(to: row, view: view, token: token, expectedAgent: row.pane.agentName)
        } label: {
            GoToPaneRow(row: row, address: connection.profile.address, here: row.isFocused(in: view),
                        sidebar: sidebar != nil, searching: isSearching, age: row.sidebarAge(confirmedAtMs: view.rosterObservedAtMs))
                .equatable()
        }
        .buttonStyle(.plain)
        .listRowBackground(sidebar == nil ? nil : Color.clear)
        .listRowSeparator(sidebar == nil ? .automatic : .hidden)
        .listRowInsets(sidebar == nil ? nil : EdgeInsets(top: 1, leading: 8, bottom: 1, trailing: 8))
        .modifier(paneMenu(row, in: view, token: token))
    }

    private func paneMenu(_ row: GoToPane, in view: MobileView, token: UUID) -> PaneContextMenu {
        let item = Peek(row: row, boot: view.bootId, generation: token)
        return PaneContextMenu(offers: purpose == .navigation ? view.paneActions : nil, zoomed: row.tab.zoomed,
                               preview: peekView(item), showPeek: { peek = item },
                               edit: { action in apply(action, to: item) }, rename: {
            renameLabel = row.pane.label
            rename = item
        })
    }

    private func apply(_ action: MobilePaneAction, to item: Peek) {
        guard connection.acceptsInput(from: presentation) else { return }
        connection.editPane(item.row, boot: item.boot, generation: item.generation, action: action)
    }

    private func peekView(_ item: Peek) -> AgentPeek {
        AgentPeek(row: item.row, address: connection.profile.address) {
            connection.preview(pane: item.row.id, boot: item.boot)
        }
    }
}

// MARK: - Navigation

extension GoToSheet {
    private func jump(to pane: GoToPane, view: MobileView, token: UUID, expectedAgent: String? = nil) {
        guard connection.acceptsInput(from: presentation), request == nil else { return }
        let name = AgentSelectorLabel.displayTitle(pane.pane.terminalTitle, address: connection.profile.address) ?? pane.pane.label
        guard token == connection.generation, view.bootId == connection.view?.bootId,
              connection.view?.panes.contains(where: { $0.id == pane.id && $0.tabId == pane.tab.id }) == true else {
            reportIssue("“\(name)” is no longer available.")
            return
        }
        let restoreKeyboard = sidebar?.keyboard.wrappedValue == true ||
            (searchReturnTarget != nil && searchReturnTarget == connection.view?.focusedPaneTarget)
        guard let jump = Jump.begin(to: pane, view: view, connection: connection, presentation: presentation,
                                    generation: token, expectedAgent: expectedAgent, restoreKeyboard: restoreKeyboard, handoff: sidebar?.keyboardHandoff) else {
            let failure = connection.message ?? "The selected terminal changed."
            connection.message = nil
            reportIssue(failure)
            return
        }
        searchReturnTarget = nil
        searching = false
        if jump.keyboard != .held { sidebar?.keyboard.wrappedValue = false }
        request = jump
        checkArrival()
    }

    private func checkArrival() {
        guard let request else { return }
        guard connection.acceptsInput(from: presentation), let view = connection.view,
              view.bootId == request.boot, connection.generation == request.generation else {
            endKeyboardHandoff(request)
            self.request = nil
            if sidebar == nil { finishPicking() }
            return
        }
        guard view.version >= request.revision, !view.goToPending else { return }
        self.request = nil
        let agentMatches = request.expectedAgent.map { expected in
            view.panes.contains { $0.id == request.pane.id && $0.agentName == expected }
        } ?? true
        if view.confirmsInput(to: request.pane.id, revision: request.revision), agentMatches, request.pane.isFocused(in: view) {
            #if DEBUG
            let elapsed = request.started.duration(to: .now)
            Logger(subsystem: "ai.2389.spaceport.mobile", category: "Navigation")
                .notice("Go To input ready after \(elapsed.formatted(.units(allowed: [.milliseconds])), privacy: .public)")
            #endif
            onArrival?()
            if let sidebar {
                let show = scenePhase == .active && request.keyboard.showOnArrival(
                    requested: sidebar.keyboard.wrappedValue, handoff: sidebar.keyboardHandoff,
                    hasSurface: connection.directPane?.surface != nil)
                sidebar.keyboard.wrappedValue = show
                if !show { sidebar.keyboardHandoff.cancel() }
            } else { finishPicking() }
        } else {
            let name = AgentSelectorLabel.displayTitle(request.pane.pane.terminalTitle, address: connection.profile.address) ?? request.pane.pane.label
            endKeyboardHandoff(request)
            let stillPresent = view.panes.contains { $0.id == request.pane.id && $0.tabId == request.pane.tab.id }
            let failure = stillPresent ? (view.error ?? "Herdr could not confirm focus on “\(name)”.") : "“\(name)” is no longer available."
            connection.message = nil
            reportIssue(failure)
        }
    }

    private func finishPicking() {
        if purpose == .draftRecipient { dismiss() } else { returnToTerminal?() }
    }

    private func endKeyboardHandoff(_ jump: Jump) {
        guard jump.keyboard == .held, let sidebar else { return }
        sidebar.keyboard.wrappedValue = false
        sidebar.keyboardHandoff.cancel()
    }

}

struct PaneContextMenu: ViewModifier {
    let offers: MobilePaneActions?
    let zoomed: Bool
    let preview: AgentPeek
    let showPeek: () -> Void
    let edit: (MobilePaneAction) -> Void
    let rename: () -> Void

    func body(content: Content) -> some View {
        content.contextMenu {
            Button("Peek", systemImage: "eye", action: showPeek)
            if let offers {
                if offers.split {
                    Button("Split right", systemImage: "rectangle.split.2x1") { edit(.splitRight) }
                    Button("Split down", systemImage: "rectangle.split.1x2") { edit(.splitDown) }
                }
                if offers.zoom {
                    Button(zoomed ? "Restore panes" : "Zoom pane", systemImage: "arrow.up.left.and.arrow.down.right") {
                        edit(.zoom(enabled: !zoomed))
                    }
                }
                if offers.rename { Button("Rename pane", systemImage: "pencil", action: rename) }
            }
        } preview: { preview.frame(idealWidth: 320) }
        .accessibilityAction(named: "Peek") { showPeek() }
    }
}
