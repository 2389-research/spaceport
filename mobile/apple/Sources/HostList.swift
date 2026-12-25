// ABOUTME: Browses hosts, sessions, and their observed agents from Home or a terminal.
// ABOUTME: Keeps the current session attached while browsing its ancestors.
import SwiftUI

private enum HomeRoute: Hashable { case settings, host(UUID), session(SessionPresentation, browseSession: Bool, landing: SessionLanding, visit: UUID) }

private enum CatalogSheet: Identifiable {
    case addHost, editHost(SavedHost), session(SavedHost, HostProfile?)

    var id: String {
        switch self {
        case .addHost: "addHost"
        case let .editHost(host): "edit-\(host.id)"
        case let .session(host, profile): "session-\(host.id)-\(profile?.id.uuidString ?? "add")"
        }
    }
}

struct HostList: View {
    @AppStorage(TerminalAppearance.preference) private var terminalMode = TerminalAppearance.dark
    @Environment(\.usesSideActions) private var side
    @StateObject private var appearance = WindowTerminalAppearance()
    private let store = ProfileStore()
    @StateObject private var sessions = SceneSessions()
    @ObservedObject private var observers = RosterObservers.shared
    @Environment(\.scenePhase) private var scenePhase
    @State private var catalog = HostCatalog()
    @State private var loadedCatalog = false
    @State private var shortcutWindow = UUID()
    @State private var sheet: CatalogSheet?
    @State private var sessionAfterSheet: HostProfile?
    @State private var path: [HomeRoute] = []
    @AppStorage("home.hostTag") private var hostTag = ""
    @State private var homeScope = HostBrowserScope.allHosts
    @State private var homeQuery = ""
    @FocusState private var searchFocused: Bool
    @State private var ancestorQuery = ""
    @State private var browsingAncestors = false
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var reviewOnly = false
    @State private var markClock = Date()
    @State private var notice: String?
    @State private var removal: HostProfile?
    /// The draft question an explicit saved-session removal answers before its catalog write, and
    /// the question waiting for the surface it replaced to close.
    @State private var removalQuestion: DraftLossQuestion?
    @State private var requeuedRemovalQuestion: DraftLossQuestion?
    /// The question a saved-session edit answers before its catalog write, the question waiting for
    /// the surface it replaced to close, and the notice the edit sheet answers with.
    @State private var sessionEdit: DraftLossQuestion?
    @State private var requeuedSessionEdit: DraftLossQuestion?
    @State private var sheetNotice: String?
    @State private var leaving: LeavingRequest?
    @State private var requeuedLeaving: LeavingRequest?
    @State private var refreshing: HostProfile?
    @State private var refreshPass = UUID()
    @State private var refreshFailures: Set<UUID> = []
    @State private var eviction: DraftLossQuestion?
    @State private var refusedEviction: DraftLossQuestion?
    /// The card an explicit saved-host removal answers before its catalog write, and the question
    /// waiting for the card it replaced to close.
    @State private var hostRemoval: DraftLossQuestion?
    @State private var requeuedHostRemoval: DraftLossQuestion?

    private var navigation: some View {
        NavigationStack(path: $path) {
            Group {
                if loadedCatalog && catalog.hosts.isEmpty {
                    WelcomeCover(addHost: { sheet = .addHost }, settings: { path.append(.settings) })
                } else {
                    browser(scope: $homeScope, query: $homeQuery) { profile in
                        open(profile, browseSession: true)
                    }
                }
            }
            .toolbar(side && !catalog.hosts.isEmpty ? .visible : .hidden, for: .navigationBar)
            .navigationDestination(for: HomeRoute.self) { route in
                switch route {
                case .settings: MobileSettings(hosts: catalog.hosts, openHostDetails: { path.append(.host($0)) })

                case let .session(presentation, browseSession, landing, visit):
                    if let session = catalog.sessions.first(where: { $0.id == presentation.connection.profile.id }),
                       let host = catalog.hosts.first(where: { $0.id == session.hostID }) {
                        SessionScreen(presentation: presentation, browseSession: browseSession, landing: landing, hostID: host.id,
                                      hostTitle: host.listHeading(in: catalog.hosts), ancestors: { scope, select, terminal in
                            let connection = presentation.connection
                            let liveView = connection.phase == .ready ? connection.view : nil
                            let focus = HomeAgent.ID.focused(in: liveView, sessionID: connection.profile.id)
                            return AnyView(browser(scope: scope, query: $ancestorQuery, terminal: terminal, focused: focus) { profile in
                                if profile == presentation.connection.profile { select(profile) }
                                else { open(profile, browseSession: true) }
                            }.onAppear {
                                browsingAncestors = true
                                reload()
                            }.onDisappear {
                                browsingAncestors = false
                                ancestorQuery = ""
                            })
                        }, hostDetails: {
                            sessions.detach(presentation)
                            path = [.host(host.id)]
                        }, home: {
                            homeScope = .allHosts
                            sessions.detach(presentation)
                            path = []
                        }, briefingReviewed: { key in
                            briefingReviewed(key, for: presentation.connection.profile)
                        }, markBriefingReviewed: { key, live in
                            markBriefingReviewed(key, live: live,
                                                 for: presentation.connection.profile)
                        }) {
                            requestDisconnect(presentation.connection.profile) { path = [] }
                        }
                        .id(SessionDestination(visit: visit, presentation: presentation.id,
                                               browseSession: browseSession, landing: landing))
                    }
                case let .host(id):
                    if let host = catalog.hosts.first(where: { $0.id == id }) {
                        HostDetail(host: host,
                                   saveTags: { try store.tagHost(id, text: $0); reload() },
                                   edit: { sheet = .editHost(host) },
                                   askBeforeRemoving: { askBeforeRemoving(host) },
                                   remove: { try removeHost(id) })
                    }
                }
            }
        }
    }

    private var catalogNavigation: some View {
        navigation.sheet(item: $sheet, onDismiss: {
            // A question about a name this sheet held ends with the sheet, so a later one never
            // answers it, and a notice it never said goes with it.
            sessionEdit = nil
            requeuedSessionEdit = nil
            sheetNotice = nil
            if let profile = sessionAfterSheet { sessionAfterSheet = nil; open(profile) }
        }) { request in
            switch request {
            case .addHost:
                HostEditor { address, login, name in
                    let target = try HostProfile.make(hostname: address.hostname, port: String(address.port),
                                                      username: address.username, session: name, login: login)
                    if let existing = try store.load().first(where: {
                        $0.address == address && $0.login == login && $0.session == target.session
                    }) {
                        sessionAfterSheet = existing
                    } else {
                        try store.save(target)
                        sessionAfterSheet = target
                    }
                    reload()
                }
            case let .editHost(host):
                HostEditor(host: host) { address, login, name in
                    var updated = host
                    updated.address = address
                    updated.login = login
                    let trimmed = name.trimmingCharacters(in: .whitespacesAndNewlines)
                    updated.name = trimmed.isEmpty ? nil : trimmed
                    try store.saveHost(updated)
                    reload()
                }
            case let .session(host, profile):
                SessionEditor(profile: profile) { name in
                    try saveSession(named: name, on: host, editing: profile)
                }
                .modifier(DraftLossQuestionAlert(question: $sessionEdit, confirm: { answerSessionEdit($0) }))
                .modifier(SessionNoticeAlert(notice: $sheetNotice))
            }
        }
        .confirmationDialog("Remove \(removal?.session ?? "session") from this device?",
                            isPresented: Binding(get: { removal != nil }, set: { if !$0 { removal = nil } }),
                            titleVisibility: .visible, presenting: removal) { profile in
            Button("Remove Session", role: .destructive) { confirmRemoval(profile) }
        } message: { _ in Text("Its Herdr session keeps running on the host.") }
    }

    var body: some View {
        catalogNavigation.modifier(DraftLossQuestionAlert(question: $removalQuestion, confirm: { answerRemoval($0) }))
        .onChange(of: removalQuestion) { _, question in
            // The answered question closed without writing, so the fresh one opens on the following
            // turn instead of being dropped with the closing alert.
            if question == nil { presentRequeuedRemoval() }
        }
        .onChange(of: removal) { _, profile in
            // A draft appeared while the plain dialog was open, so the write waits for that
            // draft's own answer, which opens once the dialog has closed.
            if profile == nil { presentRequeuedRemoval() }
        }
        .onChange(of: sessionEdit) { _, question in
            // The answered question closed without writing, so the fresh one opens on the following
            // turn instead of being dropped with the closing alert.
            if question == nil { presentRequeuedSessionEdit() }
        }
        .modifier(DisconnectQuestionAlert(request: $leaving, answer: { answerDisconnect($0) }))
        .onChange(of: leaving == nil) { _, closed in
            guard closed, let next = requeuedLeaving else { return }
            requeuedLeaving = nil
            // SwiftUI dismisses an alert during its presentation update, so the next question
            // opens on the following turn instead of being dropped with the closing one.
            Task { @MainActor in if leaving == nil { leaving = next } }
        }
        .onAppear {
            reload()
            sessions.scenePhaseChanged(scenePhase)
            if scenePhase == .active { activateShortcuts() }
        }
        .onOpenURL { url in
            guard let destination = AgentWidgetSnapshot.destinationID(from: url) else { return }
            do { try openShortcut(.widgetNextWaiting(destination: destination)) }
            catch { notice = error.localizedDescription }
        }
        .onDisappear { SpaceportShortcutRouter.shared.deactivate(shortcutWindow) }
        .background { CatalogObserver { reload(whileInSession: sessions.current != nil && !browsingAncestors) } }
        .onChange(of: scenePhase) { _, phase in
            if phase == .active { markClock = Date() }
            sessions.scenePhaseChanged(phase)
            if phase == .active {
                activateShortcuts()
            } else {
                SpaceportShortcutRouter.shared.deactivate(shortcutWindow)
            }
        }
        .onChange(of: path) { previous, path in
            if previous.last != path.last {
                hostRemoval = nil
                requeuedHostRemoval = nil
            }
            if previous.last?.presentation != nil && path.last?.presentation == nil { reload() }
            if let current = sessions.current, !path.contains(where: { $0.presentation == current }) {
                sessions.detach(current)
            }
        }
        .onReceive(NotificationCenter.default.publisher(for: SceneSessions.forgotPin)) { notification in
            if let account = notification.object as? String {
                sessions.forget(pinAccount: account)
                closeInvalidPresentation()
            }
        }
        .environmentObject(appearance)
        .preferredColorScheme((appearance.reported ?? terminalMode).scheme)
        .task(id: homeRefreshTargets) { await refreshRosters(homeRefreshTargets) }
        .onChange(of: terminalMode) { _, mode in
            appearance.reported = nil
            GhosttyPaneSurface.controller.setTheme(mode.theme)
        }
        .task(id: snoozeDeadlines) {
            markClock = Date()
            for deadline in snoozeDeadlines {
                let delay = deadline.timeIntervalSinceNow
                if delay > 0 {
                    do { try await Task.sleep(for: .seconds(delay)) } catch { return }
                }
                markClock = Date()
            }
        }
        .modifier(SessionNoticeAlert(notice: $notice))
        .modifier(DraftLossQuestionAlert(question: $eviction, confirm: { answerOpen($0) }))
        .onChange(of: eviction) { _, question in
            // The answer arrived on a draft that changed, so that question closed without opening
            // anything. The saved catalog is read again before the pair: a session no longer saved
            // fails closed, and a draft that is now empty leaves nothing to ask. Neither opens on
            // the refused answer.
            guard question == nil, let refused = refusedEviction else { return }
            refusedEviction = nil
            guard stillSavedForOpen(refused) else { return }
            guard let again = refused.askedAgain(in: sessions) else {
                notice = "Nothing opened. The draft changed before your answer arrived."
                return
            }
            Task { @MainActor in
                if eviction == nil, leaving == nil, stillSavedForOpen(again) { eviction = again }
            }
        }
        .overlay {
            if let question = hostRemoval {
                HostRemovalQuestionCard(question: question) { answerHostRemoval(question, removing: $0) }
            }
        }
    }

    private func visibleAgents(matching query: String, in catalog: HostCatalog) -> [HomeAgent] {
        let rows = HomeAgent.search(query, in: catalog.observedAgents)
        guard reviewOnly else { return rows }
        return rows.filter { $0.section == .finished && $0.agent.marks?.settled != true && $0.displaySection(at: markClock) != .snoozed }
    }

    private var homeRefreshTargets: [HostProfile] {
        guard loadedCatalog, scenePhase == .active, path.isEmpty, sheet == nil, sessions.current == nil else { return [] }
        return catalog.sessions.filter { $0.lastOpened != nil }.sorted {
            ($0.lastOpened ?? .distantPast) > ($1.lastOpened ?? .distantPast)
        }.compactMap { catalog.profile($0) }.filter {
            sessions.permitsHomeRefresh($0) && sessions.hasParkedSession(for: $0)
        }
    }

    @MainActor
    private func refreshRosters(_ targets: [HostProfile]) async {
        let pass = UUID()
        refreshPass = pass
        refreshing = nil
        refreshFailures = []
        defer { if refreshPass == pass { refreshing = nil } }
        for profile in targets {
            guard !Task.isCancelled, refreshPass == pass, homeRefreshTargets.contains(profile) else { return }
            refreshing = profile
            do {
                let previouslySeen = catalog.sessions.first { $0.id == profile.id }?.lastStatus?.seenAt
                let roster = try await sessions.observeRetainedRoster(for: profile)
                try Task.checkCancellation()
                guard refreshPass == pass, homeRefreshTargets.contains(profile) else { return }
                guard let roster, let date = roster.rosterObservationDate else {
                    refreshFailures.insert(profile.id)
                    continue
                }
                try store.recordSeen(profile: profile, snapshot: SessionStatusSnapshot(view: roster, seenAt: date),
                                     source: .home(previouslySeen: previouslySeen))
            } catch {
                guard !Task.isCancelled, refreshPass == pass else { return }
                refreshFailures.insert(profile.id)
            }
        }
    }

    private var snoozeDeadlines: [Date] {
        catalog.sessions.flatMap { $0.lastStatus?.agents?.compactMap { $0.marks?.snoozeUntil } ?? [] }.sorted()
    }

    private func browser(scope: Binding<HostBrowserScope>, query: Binding<String>, terminal: (() -> Void)? = nil,
                         focused: HomeAgent.ID? = nil, select: @escaping (HostProfile) -> Void) -> some View {
        let allHosts = scope.wrappedValue == .allHosts
        let scoped = scope.wrappedValue.catalog(in: allHosts ? catalog.filtered(by: hostTag) : catalog)
        let host = allHosts ? nil : scoped.hosts.first
        let searching = query.wrappedValue.contains { !$0.isWhitespace }
        let groups = scoped.homeHosts(matching: query.wrappedValue)
        let agents = visibleAgents(matching: query.wrappedValue, in: scoped)
        let go: (HostBrowserScope) -> Void = { destination in
            query.wrappedValue = ""
            scope.wrappedValue = destination
        }
        return VStack(spacing: 0) {
            BrowserActions(spacing: 8, returnToTerminal: terminal) {
                if allHosts && !side {
                    ViewThatFits(in: .horizontal) {
                        Text("Spaceport").textCase(.uppercase).font(.headline.weight(.heavy)).fontWidth(.expanded).fixedSize()
                        Text("Spaceport").font(.headline).lineLimit(1).minimumScaleFactor(0.7)
                    }
                } else if !allHosts {
                    Button { go(.allHosts) } label: {
                        Image(systemName: "chevron.backward").frame(width: 44, height: 44)
                    }.accessibilityLabel("Back").accessibilityIdentifier("browser.back")
                }
                if !side { Spacer() }
                if let refreshing = refreshing ?? scoped.profiles.first(where: observers.connecting.contains) {
                    ProgressView().controlSize(.small)
                        .accessibilityLabel("Refreshing agents in \(refreshing.session)")
                        .accessibilityIdentifier("home.agents.refreshing")
                }
                filterMenu(allHosts: allHosts)
                Button("Settings", systemImage: "gearshape") { path.append(.settings) }
                    .labelStyle(.iconOnly).frame(minWidth: 44, minHeight: 44)
                    .accessibilityIdentifier("Settings")
            }.tint(SessionChrome.focus).padding(.horizontal)
            ZStack {
                VStack(spacing: 0) {
                    BrowserHeading(items: breadcrumbs(host: host, go: go)) {
                        Text(scopeSummary(host: host, catalog: scoped))
                    }
                    if !catalog.hosts.isEmpty {
                        BrowserSearch(prompt: host.map { "Search " + $0.title } ?? "Search all hosts",
                                      query: query, focused: $searchFocused)
                    }
                    List {
                        if !catalog.hosts.isEmpty && (!searching || !agents.isEmpty) {
                            HomeAgentsSection(agents: agents, reviewOnly: reviewOnly, searching: searching,
                                              showHost: scoped.hosts.count > 1, showSession: scoped.sessions.count > 1,
                                              focused: focused, now: markClock, mark: { row, action in
                                do { try store.mark(action, row: row); reload() }
                                catch { notice = error.localizedDescription }
                            }) { row in
                                terminal?()
                                visit(row)
                            }
                        }
                        if allHosts && !catalog.hosts.isEmpty {
                            Section {
                                ForEach(groups) { group in
                                    hostRow(group, go: go)
                                        .listRowBackground(Color.clear)
                                    if searching {
                                        ForEach(group.matches) { session in
                                            sessionRow(session, on: group.host, select: select, terminal: terminal)
                                        }
                                    }
                                }
                            } header: {
                                scopeAction("Hosts", action: "Add Host", id: "Add Host") { sheet = .addHost }
                            }
                        } else if let host {
                            Section {
                                ForEach(groups.first?.matches ?? []) { session in
                                    sessionRow(session, on: host, select: select, terminal: terminal)
                                }
                            } header: {
                                scopeAction("Sessions", action: "New Session", id: "home.newSession",
                                            label: "New Session on " + host.listHeading(in: catalog.hosts)) {
                                    sheet = .session(host, nil)
                                }
                            }
                        }
                        if searching && groups.isEmpty && agents.isEmpty {
                            ContentUnavailableView.search(text: query.wrappedValue).listRowBackground(Color.clear)
                        }
                    }.listStyle(.plain).textCase(nil)
                    .scrollContentBackground(.hidden)
                }
                .id(scope.wrappedValue)
                .transition(reduceMotion ? .identity : .move(edge: allHosts ? .leading : .trailing))
            }.clipped()
        }
        .frame(maxWidth: 760)
        .frame(maxWidth: .infinity)
        .background(SessionChrome.sidebar.ignoresSafeArea())
        .animation(reduceMotion ? nil : .easeOut(duration: 0.2), value: scope.wrappedValue)
        .onChange(of: scope.wrappedValue) { query.wrappedValue = "" }
        .onChange(of: catalog.hosts.map(\.id)) {
            if !allHosts && host == nil { go(.allHosts) }
        }
        .background {
            if terminal == nil, !allHosts, path.isEmpty {
                BrowserEdgeGestures(terminalAvailable: false, changed: { _ in }, completed: { _ in go(.allHosts) })
                    .allowsHitTesting(false)
            }
        }
    }

    private func breadcrumbs(host: SavedHost?, go: @escaping (HostBrowserScope) -> Void) -> [BrowserBreadcrumbs.Item] {
        guard let host else { return [.init(title: "All hosts", id: "browser.allHosts", open: nil)] }
        return [.init(title: "All hosts", id: "browser.allHosts", open: { go(.allHosts) }),
                .init(title: host.listHeading(in: catalog.hosts), id: "browser.host", open: nil)]
    }

    private func scopeSummary(host: SavedHost?, catalog: HostCatalog) -> String {
        let hosts = catalog.hosts.count
        let sessions = catalog.sessions.count
        let prefix = host == nil ? "\(hosts) host\(hosts == 1 ? "" : "s") · " : "Host · "
        return prefix + "\(sessions) \(host == nil ? "" : "saved ")session\(sessions == 1 ? "" : "s")"
    }

    private func filterMenu(allHosts: Bool) -> some View {
        Menu {
            Toggle("Finished for review", isOn: $reviewOnly)
            if allHosts && !catalog.availableTags.isEmpty {
                Picker("Host tag", selection: $hostTag) {
                    Text("All hosts").tag("")
                    ForEach(catalog.availableTags, id: \.self) { Text($0).tag($0.lowercased()) }
                }
            }
        } label: {
            Image(systemName: reviewOnly || (allHosts && !hostTag.isEmpty)
                  ? "line.3.horizontal.decrease.circle.fill" : "line.3.horizontal.decrease.circle")
                .frame(minWidth: 44, minHeight: 44)
        }.accessibilityLabel("Filter Home")
    }

    private func scopeAction(_ title: String, action: String, id: String, label: String? = nil,
                             perform: @escaping () -> Void) -> some View {
        HStack {
            Text(title).font(.headline).foregroundStyle(.primary)
            Spacer()
            Button(action, systemImage: "plus", action: perform)
                .tint(SessionChrome.focus)
                .frame(minHeight: 44).accessibilityLabel(label ?? action).accessibilityIdentifier(id)
        }
    }

    private func hostRow(_ group: HomeHostGroup, go: @escaping (HostBrowserScope) -> Void) -> some View {
        let title = group.host.listHeading(in: catalog.hosts)
        return HStack(spacing: 8) {
            Button { go(.host(group.id)) } label: {
                HStack {
                    VStack(alignment: .leading, spacing: 3) {
                        Text(verbatim: title).font(.headline)
                        Text("\(group.sessionCount) saved session\(group.sessionCount == 1 ? "" : "s")")
                            .font(.footnote).foregroundStyle(.secondary)
                    }
                    Spacer()
                    Image(systemName: "chevron.right").font(.caption.bold()).foregroundStyle(.tertiary)
                }.frame(minHeight: 44).contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(title).accessibilityIdentifier("home.host." + group.id.uuidString)
            .accessibilityValue("\(group.sessionCount) saved sessions")
            .accessibilityHint("Browse saved sessions on this host")
            Button { path.append(.host(group.id)) } label: {
                Image(systemName: "info.circle").frame(width: 44, height: 44)
            }.buttonStyle(.borderless).tint(SessionChrome.focus).accessibilityLabel("Host details for \(title)")
        }
    }

    private func sessionRow(_ session: SavedSession, on host: SavedHost, select: @escaping (HostProfile) -> Void,
                            terminal: (() -> Void)?) -> some View {
        let profile = host.profile(session: session)
        let title = host.listHeading(in: catalog.hosts)
        return Button { select(profile) } label: {
            HomeSessionRow(session: session, live: observers.isLive(profile),
                           refreshFailed: refreshFailures.contains(profile.id) || observers.failed.contains(profile))
        }
        .buttonStyle(.plain)
        .accessibilityLabel("\(title), \(session.name)")
        .accessibilityValue(accessibilityStatus(session, profile: profile))
        .accessibilityIdentifier("home.session." + session.id.uuidString)
        .listRowBackground(Color.clear)
        .accessibilityHint("Browse agents and workspaces in this session")
        .contextMenu {
            Button("Resume Terminal", systemImage: "terminal") { terminal?(); open(profile) }
            Button("Edit Session") { sheet = .session(host, profile) }
            if sessions.contains(profile) || observers.canPause(profile) {
                Button("Disconnect", systemImage: "power", role: .destructive) {
                    requestDisconnect(profile) { closeInvalidPresentation() }
                }.accessibilityIdentifier("session.disconnect")
            }
        }
        .swipeActions(allowsFullSwipe: false) {
            Button("Remove", role: .destructive) { requestRemoval(profile) }
            Button("Edit") { sheet = .session(host, profile) }.tint(.blue)
        }
    }

    /// Opens the agent a person tapped on Home or in a session's ancestor browser.
    ///
    /// A row tap is the one visit the saved Briefing entry choice answers for.
    /// A Briefing choice opens the session's Briefing roster (#753) with that
    /// agent's row seeded, reading the projection without focusing a pane; the
    /// terminal stays a separate step in that screen. An existing choice opens
    /// the agent's own terminal in its live pane, as this row always has.
    /// Reading the choice decides this visit only: no session ends, reconnects,
    /// replays input or drops a draft, and a terminal already on screen keeps
    /// what it shows unless the Briefing landing replaces it below. Resume
    /// Terminal, a shortcut, the widget, Compose and a session restored at
    /// relaunch name their own destination, so none of them comes through here.
    private func visit(_ row: HomeAgent) {
        let landing = BriefingEntry(storedIn: .standard).landing(
            for: .agentRow,
            briefingRow: BriefingRosterSeed(bootId: row.agent.bootId, paneId: row.agent.paneId))
        guard case .briefing = landing else {
            open(row.profile, agent: row.agent)
            return
        }
        open(row.profile, landing: landing)
    }

    private func open(_ profile: HostProfile, agent: SeenAgent? = nil, browseSession: Bool = false,
                      landing: SessionLanding = .terminal) {
        do {
            guard try store.load().contains(profile) else { reload(); return }
            let request = SessionOpenRequest(agent: agent, browseSession: browseSession, landing: landing)
            guard let question = DraftLossQuestion.open(opening: profile, request: request,
                                                        in: sessions) else {
                openNow(profile, request: request)
                return
            }
            eviction = question
        } catch { notice = error.localizedDescription }
    }

    /// Runs the open the person asked for. Any retirement here is the one `SceneSessions.open`
    /// performs, so a confirmed question ends exactly the session and draft it named. It never
    /// reloads the catalog: applying one retires every connection it no longer holds, which would
    /// discard drafts no question named.
    ///
    /// The route is replaced when another session, another landing or any Briefing visit is
    /// asked for; the new route carries a fresh visit token, so the screen is recreated on the
    /// landing the visit asked for. A Briefing tap on the session already showing its terminal
    /// therefore lands on the roster, and a repeat tap of the visited row lands there again even
    /// after the walk moved the screen to its terminal. A terminal open of the same presentation
    /// and landing keeps the route it has.
    private func openNow(_ profile: HostProfile, request: SessionOpenRequest) {
        ancestorQuery = ""
        let presentation = sessions.open(profile, agent: request.agent)
        let visit = UUID()
        let destination = SessionDestination(visit: visit, presentation: presentation.id,
                                             browseSession: request.browseSession,
                                             landing: request.landing)
        if destination.replaces(path.last?.destination) {
            path = [.session(presentation, browseSession: request.browseSession,
                             landing: request.landing, visit: visit)]
        }
    }

    /// Answers the open question. A refused answer opens nothing: the catalog is read again and
    /// the pair asks about the current draft, or nothing opens when the draft is now empty.
    private func answerOpen(_ question: DraftLossQuestion) {
        eviction = nil
        guard question.stillApplies(in: sessions) else {
            refusedEviction = question
            return
        }
        guard stillSavedForOpen(question) else { return }
        guard let opening = question.opening, let request = question.request else { return }
        openNow(opening, request: request)
    }

    /// Whether the saved catalog still holds the session `question` opens, read without applying it.
    /// A session removed or edited while the question was open fails closed: nothing opens and the
    /// catalog stays as it is.
    private func stillSavedForOpen(_ question: DraftLossQuestion) -> Bool {
        guard let opening = question.opening else { return false }
        do {
            guard question.stillSaved(in: try store.load()) else {
                notice = "\(opening.session) changed or was removed. Nothing opened."
                return false
            }
            return true
        } catch {
            notice = error.localizedDescription
            return false
        }
    }

    /// Opens the removal the person asked for. A session whose retained connection holds a draft
    /// owes that draft a question first; a session that holds none shows today's dialog, unchanged.
    private func requestRemoval(_ profile: HostProfile) {
        guard let question = sessions.removalQuestion(profile) else {
            removal = profile
            return
        }
        removalQuestion = question
    }

    /// Writes the removal the plain dialog asked about, unless a draft appeared while it was open:
    /// that draft owes its own question, so the write waits for the answer instead of discarding it
    /// silently. Nothing is written and nothing reloads until then.
    private func confirmRemoval(_ profile: HostProfile) {
        guard let question = sessions.removalQuestion(profile) else {
            remove(profile)
            return
        }
        requeuedRemovalQuestion = question
        presentRequeuedRemoval()
    }

    /// Answers the removal question. Only the exact saved session, owning connection and draft the
    /// question named may be written: a changed draft, a recreated connection or a saved session
    /// edited since fails closed, and the fresh question opens once the answered alert has closed.
    private func answerRemoval(_ question: DraftLossQuestion) {
        removalQuestion = nil
        guard question.stillApplies(in: sessions) else {
            requeuedRemovalQuestion = question.askedAgain(in: sessions)
            if requeuedRemovalQuestion == nil {
                notice = "Nothing was removed. The draft changed before your answer arrived."
            }
            presentRequeuedRemoval()
            return
        }
        guard stillSavedForRemoval(question) else { return }
        guard let profile = question.profile else { return }
        remove(profile)
    }

    /// Writes the removal. The write comes first: `reload()` applies the new catalog, and applying
    /// it is what retires the retained connections and the drafts they hold.
    private func remove(_ profile: HostProfile) {
        do { try store.remove(profile); reload() } catch { notice = error.localizedDescription }
    }

    /// Asks Home whether removing `host` must name drafts first. `true` means the card opened and
    /// the plain dialog writes nothing; `false` leaves today's dialog to write at once. Asking reads
    /// the saved catalog and this scene's drafts, and writes nothing.
    private func askBeforeRemoving(_ host: SavedHost) -> Bool {
        do {
            let live = try store.catalog()
            guard path.last == .host(host.id), live.hosts.contains(host),
                  live.groupedProfiles(of: host) == catalog.groupedProfiles(of: host) else {
                throw ProfileError.missingHost
            }
        } catch {
            notice = error.localizedDescription
            return true
        }
        guard let question = sessions.removalQuestion(removing: host, from: catalog) else {
            return false
        }
        hostRemoval = question
        return true
    }

    /// Answers the host-removal card. Only the exact saved host, its saved sessions and every draft
    /// the question named may be written: a changed draft, a recreated connection or a moved catalog
    /// row fails closed, and the fresh question opens once the answered card has closed.
    private func answerHostRemoval(_ question: DraftLossQuestion, removing: Bool) {
        hostRemoval = nil
        guard removing else { return }
        guard question.stillApplies(in: sessions) else {
            refuse(question)
            return
        }
        do {
            guard question.stillSaved(in: try store.catalog()) else {
                notice = "\(question.hostTitle) changed or was removed. Nothing was removed."
                return
            }
            guard let host = question.host else { return }
            try removeHost(host.id)
        } catch { notice = error.localizedDescription }
    }

    /// Answers a refused question. Nothing is written: the fresh question names the drafts as they
    /// are now, or nothing is asked when no draft would go.
    private func refuse(_ question: DraftLossQuestion) {
        let fresh: DraftLossQuestion?
        do {
            let latest = try store.catalog()
            guard question.stillSaved(in: latest) else { throw ProfileError.missingHost }
            fresh = question.askedAgain(in: sessions, from: latest)
        } catch {
            notice = error.localizedDescription
            return
        }
        guard let fresh else {
            notice = "Nothing was removed. The drafts changed before your answer arrived."
            return
        }
        requeuedHostRemoval = fresh
        presentRequeuedHostRemoval()
    }

    /// Writes the host removal and leaves its details screen. The write comes first: `reload()`
    /// applies the new catalog, and applying it is what retires the drafts the question named.
    private func removeHost(_ id: SavedHost.ID) throws {
        guard path.last == .host(id) else { throw ProfileError.missingHost }
        try store.removeHost(id)
        path.removeLast()
        reload()
    }

    /// Opens the buffered host question once the card it replaced has closed, retiring on the next
    /// turn when that card is still presented: SwiftUI dismisses during its update, so a question
    /// opened with that dismissal is dropped.
    private func presentRequeuedHostRemoval() {
        Task { @MainActor in
            guard hostRemoval == nil, removalQuestion == nil, removal == nil, leaving == nil,
                  eviction == nil, let next = requeuedHostRemoval else { return }
            requeuedHostRemoval = nil
            hostRemoval = next
        }
    }

    /// Opens the buffered removal question once the surface it replaced has closed, retiring on the
    /// next turn when that surface is still presented: SwiftUI dismisses during its presentation
    /// update, so a question opened with that dismissal is dropped.
    private func presentRequeuedRemoval() {
        guard requeuedRemovalQuestion != nil else { return }
        Task { @MainActor in
            guard removalQuestion == nil, removal == nil, let next = requeuedRemovalQuestion else { return }
            requeuedRemovalQuestion = nil
            guard leaving == nil, eviction == nil, hostRemoval == nil, requeuedHostRemoval == nil,
                  stillSavedForRemoval(next) else { return }
            removalQuestion = next
        }
    }

    /// Whether the saved catalog still holds the session `question` removes, read without applying
    /// it. A session removed or edited while the question was open fails closed: nothing is written
    /// and its retained draft stays.
    private func stillSavedForRemoval(_ question: DraftLossQuestion) -> Bool {
        guard let profile = question.profile else { return false }
        do {
            guard question.stillSaved(in: try store.load()) else {
                notice = "\(profile.session) changed or was removed. Nothing was removed."
                return false
            }
            return true
        } catch {
            notice = error.localizedDescription
            return false
        }
    }

    /// Saves the name the edit sheet holds. A retained draft the write would discard asks first, so
    /// nothing is written until that question is answered and the sheet keeps the typed name.
    private func saveSession(named name: String, on host: SavedHost, editing profile: HostProfile?)
        throws -> SessionEditOutcome {
        if let profile, !(try store.load()).contains(profile) { throw ProfileError.missingHost }
        let renamed = try store.sessionProfile(on: host.id, id: profile?.id, name: name)
        guard let profile,
              let question = DraftLossQuestion.sessionEdit(renaming: profile, to: renamed, in: sessions)
        else {
            try store.save(renamed)
            reload()
            return .written
        }
        sessionEdit = question
        return .asked
    }

    /// Answers the edit question by writing the exact name it froze. Only the exact saved session and
    /// draft it named may be written: a session edited or removed since, or a draft that changed
    /// under the answer, fails closed and leaves the sheet with the name still in it.
    private func answerSessionEdit(_ question: DraftLossQuestion) {
        sessionEdit = nil
        guard question.stillApplies(in: sessions) else {
            requeuedSessionEdit = question.askedAgain(in: sessions)
            if requeuedSessionEdit == nil {
                sheetNotice = "Nothing was saved. The draft changed before your answer arrived."
            }
            presentRequeuedSessionEdit()
            return
        }
        guard stillSavedForEdit(question) else { return }
        guard let renamed = question.renamed else { return }
        do {
            try store.save(renamed)
            reload()
            sheet = nil
        } catch { sheetNotice = error.localizedDescription }
    }

    /// Opens the fresh edit question once the answered alert has closed, retiring on the next turn
    /// when that alert is still presented: SwiftUI dismisses during its presentation update, so a
    /// question opened with that dismissal is dropped.
    private func presentRequeuedSessionEdit() {
        guard requeuedSessionEdit != nil else { return }
        Task { @MainActor in
            guard sessionEdit == nil, sheet != nil, let next = requeuedSessionEdit else { return }
            requeuedSessionEdit = nil
            guard stillSavedForEdit(next) else { return }
            sessionEdit = next
        }
    }

    /// Whether the saved catalog still holds the session `question` renames, read without writing
    /// it. A session edited or removed while the question was open fails closed, and the sheet it
    /// came from says so.
    private func stillSavedForEdit(_ question: DraftLossQuestion) -> Bool {
        guard let saved = question.saved else { return false }
        do {
            guard question.stillSaved(in: try store.load()) else {
                sheetNotice = "\(saved.session) changed or was removed. Nothing was saved."
                return false
            }
            return true
        } catch {
            sheetNotice = error.localizedDescription
            return false
        }
    }

    private func activateShortcuts() {
        do {
            try SpaceportShortcutRouter.shared.activate(shortcutWindow, handler: openShortcut)
        } catch {
            notice = error.localizedDescription
        }
    }

    private func openShortcut(_ request: SpaceportShortcut) throws {
        guard sheet == nil, removal == nil, removalQuestion == nil, requeuedRemovalQuestion == nil,
              leaving == nil, requeuedLeaving == nil, hostRemoval == nil, requeuedHostRemoval == nil,
              eviction == nil, refusedEviction == nil else { throw ShortcutFailure.editing }
        let presentation = try sessions.openShortcut(request, in: store.catalog())
        let visit = UUID()
        let destination = SessionDestination(visit: visit, presentation: presentation.id,
                                             browseSession: false, landing: .terminal)
        if destination.replaces(path.last?.destination) {
            path = [.session(presentation, browseSession: false, landing: .terminal, visit: visit)]
        }
    }

    /// Asks before an explicit Disconnect discards a draft; a session that holds none ends at
    /// once, as it always has. `finish` runs only after the session really ended, so a row read
    /// before its saved session moved cannot take the person away from a connection it does not end.
    private func requestDisconnect(_ profile: HostProfile, then finish: @escaping () -> Void) {
        guard sessions.permitsDisconnect(profile) else { return }
        guard let question = sessions.disconnectConfirmation(profile) else {
            sessions.disconnect(profile)
            finish()
            return
        }
        leaving = LeavingRequest(question: question, finish: finish)
    }

    /// Answers the Disconnect question. A changed connection or draft ends nothing; the fresh
    /// question opens on what would go now once the answered alert has closed.
    private func answerDisconnect(_ request: LeavingRequest) {
        leaving = nil
        switch sessions.answer(request.question) {
        case .disconnected:
            request.finish()
        case let .refused(fresh):
            requeuedLeaving = fresh.map { LeavingRequest(question: $0, finish: request.finish) }
        }
    }

    private func closeInvalidPresentation() {
        path.removeAll { route in
            if let presentation = route.presentation { return presentation != sessions.current }
            if case let .host(id) = route { return !catalog.hosts.contains(where: { $0.id == id }) }
            return false
        }
    }

    /// The saved agent row a Briefing row's stable key names on `profile`, or
    /// `nil` when the catalog no longer holds that exact boot and pane.
    private func briefingAgent(_ key: BriefingRosterKey, on profile: HostProfile,
                               in catalog: HostCatalog) -> HomeAgent? {
        catalog.observedAgents.first {
            $0.profile.id == profile.id && $0.agent.bootId == key.bootId &&
            $0.agent.paneId == key.paneId
        }
    }

    /// Whether one Briefing row already carries the local review marker.
    private func briefingReviewed(_ key: BriefingRosterKey, for profile: HostProfile) -> Bool {
        briefingAgent(key, on: profile, in: catalog)?.agent.marks?.settled == true
    }

    /// Marks exactly one Briefing row reviewed through the existing local
    /// review marker path. The live projection row and the saved row must both
    /// still be current finished work in the same daemon state; otherwise the
    /// tap is refused with a notice rather than writing nothing silently. No
    /// other row's marker changes and no terminal is written.
    private func markBriefingReviewed(_ key: BriefingRosterKey, live: MobileAgentObservation?,
                                      for profile: HostProfile) {
        do {
            try store.markBriefingReviewed(key, on: profile, live: live)
            reload()
        } catch { notice = error.localizedDescription }
    }

    private func reload(whileInSession: Bool = false) {
        switch CatalogReload(read: { try store.catalog() }) {
        case let .failed(error):
            // The catalog on screen, every retained connection with its draft, and the presented
            // session all stay: applying the empty catalog this read does not have would retire all
            // three. Only the read's own error is shown.
            notice = error.localizedDescription

        case let .applied(latest):
            // A status or local review marker change reaches the Briefing screen
            // without reconciling the retained connections and their drafts.
            if whileInSession && CatalogReload.adoptsWhileInSession(latest, over: catalog) {
                catalog = latest
                loadedCatalog = true
                return
            }
            catalog = latest
            if case let .host(id) = homeScope, !latest.hosts.contains(where: { $0.id == id }) { homeScope = .allHosts }
            if !catalog.availableTags.contains(where: { $0.lowercased() == hostTag }) { hostTag = "" }
            loadedCatalog = true
            sessions.reconcile(catalog.profiles)
            closeInvalidPresentation()
        }
    }

    private func accessibilityStatus(_ session: SavedSession, profile: HostProfile) -> String {
        guard let status = session.lastStatus else { return "Not opened yet" }
        let failed = refreshFailures.contains(session.id) || observers.failed.contains(profile)
        let prefix = observers.isLive(profile) ? "Live, " : (failed ? "Couldn’t refresh, " : "")
        return "\(prefix)\(status.blocked) need you, \(status.working) working, last seen \(status.seenAt.formatted(.relative(presentation: .named)))"
    }
}

private extension HomeRoute {
    var presentation: SessionPresentation? {
        if case let .session(presentation, _, _, _) = self { return presentation }
        return nil
    }

    /// Where this route lands, or `nil` for a route that is not a session.
    var destination: SessionDestination? {
        guard case let .session(presentation, browseSession, landing, visit) = self else { return nil }
        return SessionDestination(visit: visit, presentation: presentation.id,
                                  browseSession: browseSession, landing: landing)
    }
}

private struct CatalogObserver: View {
    @AppStorage(ProfileStore.catalogKey) private var storedCatalog: Data?
    let changed: () -> Void

    var body: some View {
        Color.clear.allowsHitTesting(false).onChange(of: storedCatalog) { changed() }
    }
}
