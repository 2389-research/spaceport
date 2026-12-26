// ABOUTME: Attaches an SSH profile and renders one live Herdr pane on the phone.
// ABOUTME: Keeps navigation, login decisions and approvals scoped to this session.
import GameController
import SwiftUI
import UIKit

struct SessionScreen: View {
    @Environment(\.dismiss) private var dismiss
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.scenePhase) private var scenePhase
    @Environment(\.horizontalSizeClass) private var horizontalSizeClass
    @Environment(\.verticalSizeClass) private var verticalSizeClass
    @Environment(\.usesVerticalSessionToolbar) private var verticalToolbar
    @Environment(\.displayScale) private var displayScale
    @ObservedObject private var connection: MobileConnection
    private let presentation: UUID
    private let hostID: UUID
    private let hostTitle: String
    private let ancestors: (Binding<HostBrowserScope>, @escaping (HostProfile) -> Void, @escaping () -> Void) -> AnyView
    private let hostDetails: () -> Void
    private let home: () -> Void
    private let briefingReviewed: (BriefingRosterKey) -> Bool
    private let markBriefingReviewed: (BriefingRosterKey, MobileAgentObservation?) -> Void
    private let disconnect: () -> Void
    @State private var revealAgentsID: UUID?
    @State private var sidebarCollapsed = false
    @State private var expandedWhileTyping = false
    @State private var interrupt = WaitingInterrupt()
    @State private var historyTarget: InputTarget?
    @State private var historyFromBrowser = false

    @State private var sidebarRequest: GoToSheet.Jump?
    @State private var shortcutLayout: UUID?
    @State private var keyboard = false
    @State private var showTerminalKeys = false
    @State private var dockPage = 0
    @State private var hardwareKeyboard = false
    @State private var keyboardFrameHeight: CGFloat = 0
    @StateObject private var keyboardHandoff = PaneKeyboardHandoff()
    @State private var measured = false
    @State private var compactBrowserOpen = false
    @State private var browser = GoToBrowserState()
    @State private var ancestor: HostBrowserScope?
    @State private var browserDrag: CGFloat = 0
    @State private var returnDrag: CGFloat = 0
    @State private var keyboardBeforeNavigation: Bool?
    @State private var keyboardReturnTarget: InputTarget?
    @State private var wantsBrowser: Bool
    @State private var landing: SessionLanding
    @State private var composing = false
    @State private var modifiers: UInt8 = 0
    @State private var selectedText: String?

    @AppStorage(TerminalPreferences.textSize) private var savedTextSize: Int?
    private var showsDirectPane: Bool { connection.view?.terminal == nil }
    private var metrics: TerminalMetrics { TerminalMetrics(textSize: savedTextSize ?? TerminalPreferences.defaultTextSize) }

    private var showsTerminal: Bool {
        connection.phase == .ready || connection.phase == .locatingAgent || connection.hasParkedSession
            || (connection.phase == .connecting && connection.reconnectFrame != nil)
    }

    private var showsBriefing: Bool {
        if case .briefing = landing, connection.phase == .ready { return true }
        return false
    }

    init(presentation: SessionPresentation, browseSession: Bool = false,
         landing: SessionLanding = .terminal,
         hostID: UUID, hostTitle: String,
         ancestors: @escaping (Binding<HostBrowserScope>, @escaping (HostProfile) -> Void, @escaping () -> Void) -> AnyView,
         hostDetails: @escaping () -> Void, home: @escaping () -> Void,
         briefingReviewed: @escaping (BriefingRosterKey) -> Bool = { _ in false },
         markBriefingReviewed: @escaping (BriefingRosterKey, MobileAgentObservation?) -> Void = { _, _ in },
         disconnect: @escaping () -> Void) {
        self.presentation = presentation.id
        self.hostID = hostID
        self.hostTitle = hostTitle
        self.ancestors = ancestors
        self.hostDetails = hostDetails
        self.home = home
        self.briefingReviewed = briefingReviewed
        self.markBriefingReviewed = markBriefingReviewed
        self.disconnect = disconnect
        _wantsBrowser = State(initialValue: browseSession)
        _landing = State(initialValue: landing)
        _connection = ObservedObject(wrappedValue: presentation.connection)
    }

    var body: some View {
        VStack(spacing: 0) {
            switch connection.phase {
            case .credentials, .closed: loginForm
            case .trust:
                if let challenge = connection.challenge {
                    VerifyHostView(address: connection.profile.address, challenge: challenge,
                                   trustLabel: "Trust and Connect", trust: { if connection.presentationID == presentation { connection.trust() } },
                                   cancel: { dismiss() }, openHostDetails: hostDetails)
                }
            case .connecting where !showsTerminal: transition
            case .ready, .locatingAgent, .connecting:
                if showsBriefing { briefingRoster } else { terminal }
            }
        }
        .navigationTitle(showsBriefing ? "Briefing"
                         : (showsTerminal ? (verticalToolbar ? "" : connection.profile.session) : "Connect"))
        .navigationBarTitleDisplayMode(.inline)
        .navigationBarBackButtonHidden(showsTerminal && !showsBriefing)
        .toolbar(showsTerminal && !showsBriefing && (!verticalToolbar || composing || (compactBrowserOpen && !SessionLayout.usesTerminalDock))
                 ? .hidden : .visible, for: .navigationBar)
        .sheet(isPresented: $selectedText.presented) {
            NavigationStack {
                SelectableTerminalText(text: selectedText ?? "")
                    .navigationTitle("Terminal text")
                    .navigationBarTitleDisplayMode(.inline)
                    .toolbar { Button("Done") { selectedText = nil } }
            }
        }
        .sheet(isPresented: Binding(get: { historyTarget != nil }, set: { if !$0 { historyTarget = nil } }), onDismiss: {
            historyFromBrowser = false
            if !compactBrowserOpen { finishNavigation() }
        }) {
            if let target = historyTarget {
                NavigationStack {
                    TerminalHistoryView(connection: connection, presentation: presentation, target: target, done: finishHistory)
                        .toolbar {
                            if historyFromBrowser {
                                ToolbarItem(placement: .cancellationAction) {
                                    Button("Back") { historyTarget = nil }
                                }
                            }
                        }
                }
            }
        }
        .alert("Session", isPresented: $connection.message.presented) {
            Button("OK") { connection.message = nil }
        } message: { Text(connection.message ?? "") }
        .overlay(alignment: .top) {
            if showsTerminal, let notice = connection.enrollmentNotice {
                HStack {
                    Text(notice).font(.footnote)
                    Button { connection.enrollmentNotice = nil } label: {
                        Image(systemName: "xmark.circle.fill")
                    }.accessibilityLabel("Dismiss Phone Key notice")
                }
                .padding().background(.regularMaterial, in: .rect(cornerRadius: 16)).padding()
            }
        }
        .onAppear { refreshHardwareKeyboard() }
        .onDisappear {
            keyboard = false
            hardwareKeyboard = false
            keyboardFrameHeight = 0
            keyboardHandoff.cancel()
        }
        .onChange(of: scenePhase) { _, phase in
            if phase == .active {
                refreshHardwareKeyboard()
            } else if phase == .background {
                keyboardBeforeNavigation = nil
                keyboardReturnTarget = nil
                browserDrag = 0
                if compactBrowserOpen { wantsBrowser = false; ancestor = nil }
                compactBrowserOpen = false
                historyTarget = nil
                interrupt.dismiss()
                composing = false
                selectedText = nil
                keyboard = false
                modifiers = 0
            }
        }
        .background {
            SessionPrivacyWindow(concealed: scenePhase != .active).allowsHitTesting(false)
        }
    }
}

// MARK: - Connection

extension SessionScreen {
    private var transition: some View {
        ConnectionWait {
            VStack(spacing: 8) {
                Text(connection.phase == .locatingAgent ? "Opening agent…" : "Connecting to Herdr…")
                    .font(.headline)
                if let agent = connection.openingAgent {
                    let path = agent.locationLabels
                    AgentSelectorLabel(name: agent.name, terminalTitle: agent.terminalTitle, workspace: path.workspace,
                                       tab: path.tab, font: .subheadline, paneTitle: agent.paneTitle, address: connection.profile.address)
                }
                if showsTerminal { Button("Home", action: home) }
            }
        }
        .padding(.horizontal)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Color(uiColor: .systemBackground))
    }

    private var loginForm: some View {
        Form {
            Section {
                VStack(spacing: 10) {
                    Image(systemName: connection.phase == .closed ? "bolt.slash" : "lock.fill")
                        .font(.title).foregroundStyle(.tint)
                        .frame(width: 56, height: 56).background(.tint.opacity(0.12), in: .rect(cornerRadius: 16))
                    Text(connection.phase == .closed ? "Disconnected from \(connection.profile.address.endpoint)" : "Sign in to \(connection.profile.address.endpoint)")
                        .font(.title2.bold()).multilineTextAlignment(.center)
                    Text("Account \(connection.profile.username)")
                        .font(.callout.monospaced()).foregroundStyle(.secondary)
                    if connection.phase == .closed {
                        Text("Herdr keeps your agents running.").font(.footnote).foregroundStyle(.secondary)
                    }
                }
                .frame(maxWidth: .infinity)
            }.listRowBackground(Color.clear)
            Section {
                Picker("Login method", selection: Binding(get: { connection.method }, set: { connection.chooseMethod($0, from: presentation) })) {
                    ForEach(LoginMethod.allCases, id: \.self) { Text($0.title).tag($0) }
                }.pickerStyle(.segmented)
                if connection.method == .password {
                    SecureField("SSH password", text: $connection.password)
                        .textContentType(.password).onSubmit(signIn)
                    Toggle("Authorize This Phone", isOn: $connection.authorizeThisPhone)
                        .disabled(!SecurePhoneKey.isAvailable)
                }
            } header: { Text("Sign In With") } footer: {
                if connection.method == .phoneKey {
                    Text("This host must trust your Secure Enclave public key. Install it from Settings → Phone Key.")
                } else if !SecurePhoneKey.isAvailable {
                    Text("Phone Key requires a device with a Secure Enclave. You can sign in with your password.")
                } else if connection.authorizeThisPhone {
                    Text("Install this phone’s public key for this SSH account and verify a key-only login. Future sign-ins will use Phone Key.")
                } else {
                    Text("Sign in with your password for this session.")
                }
            }
            Section {
                Button(action: signIn) {
                    Text(connection.phase == .closed ? "Reconnect" : "Sign In").frame(maxWidth: .infinity, minHeight: 44)
                }
                .buttonStyle(.borderedProminent).buttonBorderShape(.capsule)
                .disabled(connection.method == .password && connection.password.isEmpty)
                if connection.phase == .closed {
                    Button("Copy connection diagnostics", systemImage: "doc.on.doc") {
                        UIPasteboard.general.string = connection.diagnosticReport()
                    }
                    Button("Back to Sessions", action: home).frame(maxWidth: .infinity)
                }
            }.listRowBackground(Color.clear)
        }
    }

    private func signIn() {
        guard connection.presentationID == presentation,
              connection.method == .phoneKey || !connection.password.isEmpty else { return }
        connection.connect()
    }
}

// MARK: - Session layout

extension SessionScreen {
    private var terminal: some View {
        GeometryReader { geometry in
            let width = geometry.size.width
            let regular = !SessionLayout.usesTerminalDock && horizontalSizeClass == .regular && verticalSizeClass != .compact
            let expandedWidth = SessionLayout.sidebarWidth(in: width, regular: regular)
            let wide = expandedWidth != nil
            let sidebar = SessionLayout.sidebar(width: width, regular: regular,
                                               keyboard: keyboard && !expandedWhileTyping,
                                               composing: composing, userCollapsed: sidebarCollapsed)
            let sidebarAnimation = sidebar.transitionAnimation(reduceMotion: reduceMotion)
            let column = composing && wide ? SessionLayout.composerWidth : sidebar.width
            let drawer = SessionLayout.usesTerminalDock && width >= 620
            let bottom = SessionLayout.bottomClearance(wide: wide || drawer,
                verticalToolbar: verticalToolbar && SessionLayout.usesTerminalDock, keyboard: keyboard,
                composing: composing, safeArea: geometry.safeAreaInsets.bottom)
            let compactOpen = compactBrowserOpen
            let browserWidth = drawer ? min(370, width * 0.5) : width
            let travel = BrowserSwipe.offset(open: compactOpen,
                                             drag: reduceMotion ? 0 : browserDrag + returnDrag, width: browserWidth)
            ZStack(alignment: .leading) {
                if compactOpen || (!wide && browserDrag > 0) {
                    if drawer {
                        Color.black.opacity(0.4 * travel / browserWidth)
                            .onTapGesture { if !browserBusy { closeCompactBrowser() } }
                            .zIndex(1)
                    }
                    sessionBrowser(sidebar: nil)
                        .frame(width: browserWidth).frame(maxHeight: .infinity)
                        .background(SessionChrome.sidebar)
                        .offset(x: (travel - browserWidth) * (drawer ? 1 : 0.37))
                        .zIndex(drawer ? 2 : 0)
                        .transition(reduceMotion ? .identity : .offset(x: -width * 0.37))
                        .accessibilityHidden(!compactOpen)
                        .allowsHitTesting(compactOpen)
                        .accessibilityElement(children: .contain)
                        .accessibilityAddTraits(compactOpen ? .isModal : [])
                        .accessibilityIdentifier("session.browser.compact")
                }
                terminalSurface(width: width, wide: wide, sidebar: sidebar, expandedWidth: expandedWidth,
                                column: column, sidebarAnimation: sidebarAnimation, compactOpen: compactOpen)
                    .padding(.bottom, bottom ?? 0)
                    .ignoresSafeArea(.keyboard, edges: keyboardBeforeNavigation == nil ? [] : .bottom)
                    .accessibilityHidden(compactOpen)
                    .allowsHitTesting(!compactOpen)
                    .offset(x: drawer ? 0 : travel)
            }
            // The swipe boundary must include the toolbar's full bottom margin.
            .clipped()
            .ignoresSafeArea(.container, edges: bottom != nil ? .bottom : [])
            .onChange(of: connection.generation) { _, _ in browserDrag = 0 }
            .onChange(of: wide) { _, _ in browserDrag = 0 }
            .onChange(of: browser.workspace) { _, workspace in
                if wide, workspace != nil { wantsBrowser = true }
            }
            .onChange(of: browser.query.isEmpty) { _, empty in
                if wide, !empty { wantsBrowser = true }
            }
            .onChange(of: SessionLayout.homeBrowser(width: width, regular: regular, ready: readyForHomeBrowser,
                                                    browser: browser, sidebarRequest: sidebarRequest), initial: true) { _, placement in
                guard wantsBrowser else { return }
                switch placement {
                case .sidebar:
                    if compactBrowserOpen {
                        keyboardBeforeNavigation = nil
                        keyboardReturnTarget = nil
                        compactBrowserOpen = false
                    }
                    expandSidebar()
                case .compact:
                    if !compactBrowserOpen { presentCompactBrowser() }
                case nil: break
                }
            }
            .onChange(of: scenePhase == .active ? connection.readyShortcutID : nil, initial: true) { _, request in
                if let request { presentShortcut(request, wide: wide) }
            }
        }
        .onChange(of: connection.view?.version, initial: true) { _, _ in updateInterrupt() }
        .onReceive(NotificationCenter.default.publisher(for: UIApplication.keyboardWillChangeFrameNotification)) { note in
            // A hardware keyboard collapses the software keyboard to its thin
            // accessory bar; the toolbar then shrinks to the keys a hardware
            // keyboard lacks.
            guard let frame = note.userInfo?[UIApplication.keyboardFrameEndUserInfoKey] as? CGRect else { return }
            keyboardFrameHeight = frame.height
            refreshHardwareKeyboard()
        }
        .onReceive(NotificationCenter.default.publisher(for: .GCKeyboardDidConnect)) { _ in refreshHardwareKeyboard() }
        .onReceive(NotificationCenter.default.publisher(for: .GCKeyboardDidDisconnect)) { _ in refreshHardwareKeyboard() }
        .onChange(of: keyboard) { _, active in
            if active {
                wantsBrowser = false
            } else {
                if SessionLayout.usesTerminalDock { modifiers = 0 }
                keyboardHandoff.cancel()
                expandedWhileTyping = false
                interrupt.dismiss()
            }
        }
    }


    private func terminalSurface(width: CGFloat, wide: Bool, sidebar: SessionLayout.Sidebar, expandedWidth: CGFloat?,
                                 column: CGFloat, sidebarAnimation: Animation?, compactOpen: Bool) -> some View {
        let docked = SessionLayout.usesTerminalDock
        let keysVisible = !composing && (!docked || TerminalDockLayout(width: width, keyboard: keyboard,
            hardware: hardwareKeyboard, showKeys: showTerminalKeys).keysVisible)
        return ZStack(alignment: .bottomLeading) {
            HStack(spacing: 0) {
                if (!compactOpen && sidebar != .hidden) || sidebarRequest != nil {
                    sessionBrowser(sidebar: .init(expand: expandSidebar,
                                                  hostDetails: hostDetails, rail: sidebar == .rail,
                                                  expandedWidth: expandedWidth, keyboard: $keyboard,
                                                  keyboardHandoff: keyboardHandoff, request: $sidebarRequest,
                                                  revealAgentsID: revealAgentsID))
                        .frame(width: sidebar.width, alignment: .leading)
                        .background(SessionChrome.sidebar).clipped()
                        .padding(.bottom, keyboard && !composing ? SessionToolbar.rowHeight : 0)
                        .accessibilityHidden(sidebar == .hidden).allowsHitTesting(sidebar != .hidden)
                        .disabled(connection.phase != .ready)
                }
                if composing && wide { Color.clear.frame(width: column) }
                if column > 0 { Divider() }
                terminalContent(width: width - column - (column > 0 ? 1 : 0), wide: wide)
                    .padding(.bottom, keysVisible ? SessionToolbar.rowHeight : 0)
                    .background(TerminalDisplay.background.ignoresSafeArea(edges: .bottom))
                    .disabled(composing)
            }
            .animation(sidebarAnimation, value: sidebar == .rail)
            .overlay(alignment: .bottomTrailing) {
                if keysVisible {
                    let inset = keyboard || column == 0 ? 0 : column + 1
                    SessionToolbar(width: width - inset, keyboard: keyboard, hardwareKeyboard: hardwareKeyboard, modifiers: $modifiers, sendKey: { key, flags in
                        guard sidebarRequest == nil, connection.acceptsInput(from: presentation) else { return }
                        guard let target = connection.view?.inputTarget else { connection.inputUnavailable(); return }
                        send(.key(key, flags), target: target)
                    }, toggleKeyboard: {
                        toggleTerminalKeyboard()
                    }, back: docked ? nil : historyAction(forward: false), forward: docked ? nil : historyAction(forward: true),
                    dockPage: docked ? $dockPage : nil)
                    .animation(sidebarAnimation) { toolbar in
                        toolbar.frame(width: width - inset)
                    }
                    .disabled(connection.phase != .ready)
                    .modifier(TerminalChromeVisibility(covered: compactOpen && returnDrag == 0))
                }
            }
            .accessibilityHidden(composing && !wide)
            // One editor owns marked text, keyboard focus, and an in-flight image across display changes.
            if composing {
                DraftComposer(draft: $connection.draft, connection: connection, presentation: presentation,
                              inline: wide, close: { composing = false })
                    .frame(width: wide ? column : width)
                    .padding(.top, wide ? 0 : 8)
                    .background(.black.opacity(wide ? 0 : 0.45))
                    .accessibilityAddTraits(wide ? [] : .isModal)
            }
        }
        .overlay(alignment: .bottom) {
            SessionContinuityNotice(wide: wide) {
                guard connection.phase == .ready, connection.view?.focusedPaneTarget != nil else { return nil }
                return connection.draft.isEmpty ? "Same pane" : "Draft kept"
            }
        }
    }

    /// Reads the connection from GameController, the signal that survives a
    /// session opened with a hardware keyboard already attached, then decides
    /// the toolbar from it and the last frame UIKit reported.
    private func refreshHardwareKeyboard() {
        let connected = GCKeyboard.coalesced != nil
        hardwareKeyboard = SessionLayout.isHardwareKeyboard(frameHeight: keyboardFrameHeight,
                                                            coalesced: connected)
    }

    private func expandSidebar() {
        sidebarCollapsed = false
        expandedWhileTyping = keyboard
    }

    private func revealAgents() {
        ancestor = nil
        wantsBrowser = true
        revealAgentsID = UUID()
        expandSidebar()
    }

    private func presentShortcut(_ id: UUID, wide: Bool) {
        guard connection.readyShortcutID == id,
              let action = connection.takeShortcut(from: presentation), let view = connection.view else { return }
        wantsBrowser = false
        browser = GoToBrowserState()
        keyboardBeforeNavigation = nil
        keyboardReturnTarget = nil
        ancestor = nil
        browserDrag = 0
        historyTarget = nil
        selectedText = nil
        composing = false
        keyboard = false
        modifiers = 0
        interrupt.dismiss()
        sidebarRequest = nil
        switch action {
        case .revealTerminal:
            shortcutLayout = id
            compactBrowserOpen = false
        case .compose:
            shortcutLayout = id
            compactBrowserOpen = false
            composing = true
        case .nextWaiting:
            let agents = GoToPane.agents(workspaces: view.workspaces, tabs: view.tabs, panes: view.panes)
            if let next = TerminalHeader.nextWaiting(agents, focused: view.focusedPane) {
                compactBrowserOpen = false
                select(next, in: view, generation: connection.generation)
            } else if agents.contains(where: { $0.isFocused(in: view) && PaneActivity($0.pane.status) == .blocked }) {
                compactBrowserOpen = false
            } else if wide {
                shortcutLayout = id
                compactBrowserOpen = false
                revealAgents()
            } else {
                shortcutLayout = id
                openSessionBrowser()
            }
        }
    }

    private func openComposer() {
        wantsBrowser = false
        keyboard = false
        modifiers = 0
        connection.draft.open(at: connection.draftDestination)
        composing = true
    }

    private func historyAction(forward: Bool) -> (() -> Void)? {
        guard let view = connection.view, let id = forward ? view.forwardPane : view.backPane,
              let pane = view.panes.first(where: { $0.id == id }),
              let tab = view.tabs.first(where: { $0.id == pane.tabId }),
              let workspace = view.workspaces.first(where: { $0.id == tab.workspaceId }) else { return nil }
        let row = GoToPane(workspace: workspace, tab: tab, pane: pane)
        let token = connection.generation
        return { select(row, in: view, generation: token, historyForward: forward) }
    }

    private func select(_ row: GoToPane, in view: MobileView?, generation: UUID, historyForward: Bool? = nil) {
        guard sidebarRequest == nil, let view, view.bootId == connection.view?.bootId,
              let jump = GoToSheet.Jump.begin(to: row, view: view, connection: connection,
                                              presentation: presentation, generation: generation,
                                              expectedAgent: historyForward == nil ? row.pane.agentName : nil, restoreKeyboard: keyboard, handoff: keyboardHandoff, historyForward: historyForward) else { return }
        ancestor = nil
        sidebarRequest = jump
        if jump.keyboard != .held { keyboard = false }
        modifiers = 0
        interrupt.dismiss()
    }

    /// Opens the selected Briefing row's Terminal through the native pane walk
    /// the rest of the session screen uses.
    ///
    /// The route is checked against the projection in hand again before the
    /// walk, and the walk revalidates the pane before focusing it: no preview,
    /// replacement session, generated input or replay. A projection that moved
    /// on, or a connection that can no longer accept the walk, leaves the person
    /// in Briefing.
    ///
    /// The app-target tests call this directly to check that a refused walk
    /// forgets the connection's return record, so it is not private.
    func openBriefingTerminal(_ route: BriefingRoute<BriefingRosterKey?>) {
        guard let view = connection.view, connection.acceptsInput(from: presentation),
              sidebarRequest == nil,
              case let .ready(verified) = BriefingRouteOutcome(selecting: route.selection, in: view,
                                                               generation: connection.generation,
                                                               anchor: route.anchor),
              verified.pane == route.pane else {
            connection.briefingReturn.forget()
            return
        }
        select(verified.pane, in: view, generation: connection.generation)
        // The walk is only entered once the existing navigation issued it: a
        // refused jump leaves the person in Briefing with their selection and no
        // visit left for a return.
        guard sidebarRequest != nil else {
            connection.briefingReturn.forget()
            return
        }
        landing = .terminal
    }

    /// Keeps the Briefing visit the person left for the Terminal, naming the
    /// conversation an unsent draft belongs to, in memory on this connection.
    private func briefingLeave(_ visit: BriefingReturn) {
        connection.briefingReturn.leave(visit.notingDraft(connection.draft, in: connection.view))
    }

    private func updateInterrupt() {
        guard let view = connection.view, connection.phase == .ready else {
            interrupt = WaitingInterrupt()
            return
        }
        var waiting: [String: UInt64] = [:]
        for pane in view.panes where pane.agentName != nil && PaneActivity(pane.status) == .blocked {
            waiting[pane.id] = pane.stateChangeSeq ?? 0
        }
        let previous = interrupt.pane
        interrupt.update(boot: view.bootId, waiting: waiting, focused: view.focusedPane,
                         typing: keyboard && !composing && sidebarRequest == nil && scenePhase == .active)
        if previous != interrupt.pane, let row = interruptRow {
            UIAccessibility.post(notification: .announcement, argument: "\(row.pane.agentName ?? row.pane.label) needs you")
        }
    }

    private var interruptRow: GoToPane? {
        guard let id = interrupt.pane, let view = connection.view else { return nil }
        return GoToPane.agents(workspaces: view.workspaces, tabs: view.tabs, panes: view.panes).first { $0.id == id }
    }

    private var briefingRoster: some View {
        BriefingRosterScreen(view: connection.view, generation: connection.generation,
                             location: "\(connection.profile.session) · \(hostTitle)",
                             seed: landing.briefingRow,
                             openTerminal: openBriefingTerminal,
                             leave: briefingLeave,
                             takeReturn: { connection.briefingReturn.take() },
                             reviewed: briefingReviewed,
                             markReviewed: { key in
                                 markBriefingReviewed(key, connection.view?.observations.first {
                                     BriefingRosterKey($0) == key
                                 })
                             })
    }

    private func terminalContent(width: CGFloat, wide: Bool) -> some View {
        VStack(spacing: 0) {
            let view = connection.view
            let generation = connection.generation
            let openAgents = {
                guard connection.acceptsInput(from: presentation), generation == connection.generation, !composing else { return }
                if wide { revealAgents() } else { openSessionBrowser() }
            }
            let header = TerminalHeader(view: view, width: width, location: connection.draftDestination?.name ?? connection.profile.session,
                           address: connection.profile.address, folded: !wide, composing: composing, navigate: openAgents,
                           select: { select($0, in: view, generation: generation) }, find: {
                guard generation == connection.generation, let target = view?.focusedPaneTarget,
                      target == connection.view?.focusedPaneTarget else { return }
                openHistory(target, fromBrowser: false)
            }, home: {
                if wide { revealAgents() } else { openSessionBrowser() }
                showAncestor(.allHosts)
            }, newTerminal: {
                guard let view, let workspace = view.focusedWorkspace, let tab = view.focusedTab,
                      generation == connection.generation else { return }
                wantsBrowser = false
                connection.createTab(workspace: workspace, sourceTab: tab, boot: view.bootId, from: presentation)
            }, compose: openComposer)
            if !SessionLayout.usesTerminalDock {
                header.disabled(connection.phase != .ready)
                    .modifier(TerminalChromeVisibility(covered: compactBrowserOpen && returnDrag == 0))
            }
            if keyboard, let row = interruptRow {
                HStack {
                    VStack(alignment: .leading) {
                        Text(verbatim: "\(row.pane.agentName ?? row.pane.label) needs you").font(.subheadline.bold())
                        Text(verbatim: "\(row.location) · Your typing stays here").font(.caption)
                    }
                    Spacer()
                    Button("Later") { interrupt.dismiss() }
                        .frame(minHeight: 44).accessibilityIdentifier("session.interrupt.later")
                    Button("Jump") { select(row, in: view, generation: generation) }
                        .buttonStyle(.borderedProminent).accessibilityIdentifier("session.interrupt.jump")
                }
                .padding(.horizontal, 10)
                .background(SessionChrome.waitingBackground, in: RoundedRectangle(cornerRadius: 12))
                .padding(.horizontal, 6)
            }
            GeometryReader { proxy in
                ZStack(alignment: .topLeading) {
                    TerminalDisplay.background
                    if connection.phase == .connecting && (connection.reconnectFrame != nil || connection.hasParkedSession) {
                        if let lastFrame = connection.reconnectFrame {
                            TerminalDisplay(terminal: lastFrame, metrics: metrics)
                                .opacity(0.4).accessibilityHidden(true)
                        }
                        ConnectionWait { Text("Reconnecting…").font(.headline) }
                            .padding(.horizontal, 16).padding(.vertical, 10)
                            .background(.regularMaterial, in: .rect(cornerRadius: 16))
                            .frame(maxWidth: .infinity, maxHeight: .infinity)
                    } else if connection.phase != .ready {
                        transition
                    } else if showsDirectPane {
                        if sidebarRequest == nil, let pane = connection.directPane {
                            DirectPaneDisplay(pane: pane, keyboard: $keyboard, modifiers: $modifiers,
                                              pointSize: metrics.pointSize, retry: connection.retryDirectPane, openAgents: openAgents,
                                              browserDrag: wide ? nil : updateBrowserDrag, covered: compactBrowserOpen)
                                .id(pane.id)
                        } else if let jump = sidebarRequest, jump.generation == generation, jump.boot == view?.bootId,
                                  let pane = view?.panes.first(where: { $0.id == jump.pane.id }),
                                  jump.expectedAgent == nil || pane.agentName == jump.expectedAgent,
                                  let screen = connection.panePreviews.viewport(pane: pane.id, boot: jump.boot, agent: pane.agentName) {
                            CachedPaneViewport(text: screen, pointSize: metrics.pointSize)
                        } else {
                            ConnectionWait { Text("Waiting for the terminal…").font(.headline) }
                                .frame(maxWidth: .infinity, maxHeight: .infinity)
                        }
                    } else if let surface = connection.view?.terminal {
                        let target = connection.view?.inputTarget
                        let display = TerminalDisplay(terminal: surface, metrics: metrics)
                        let arrow: (String) -> Void = { key in
                            guard let target else { connection.inputUnavailable(); return }
                            send(.key(key, 0), target: target)
                        }
                        display
                            .overlay {
                                TerminalGestures(tap: showKeyboard, openAgents: openAgents,
                                                 browserDrag: wide ? nil : updateBrowserDrag, scroll: { start, delta in
                                    scroll(surface, size: proxy.size, target: target, start: start, delta: delta)
                                }, arrow: arrow, actions: { point in
                                    let word = display.word(at: point, in: proxy.size)
                                    let copy = UIAction(title: "Copy", image: UIImage(systemName: "doc.on.doc"),
                                                        identifier: UIAction.Identifier("terminal.copy"),
                                                        attributes: word == nil ? .disabled : []) { _ in
                                        if let word { UIPasteboard.general.string = word.text }
                                    }
                                    let paste = UIAction(title: "Paste", image: UIImage(systemName: "doc.on.clipboard")) { _ in
                                        self.paste(to: target)
                                    }
                                    let all = UIAction(title: "Select All", image: UIImage(systemName: "selection.pin.in.out")) { _ in
                                        selectedText = display.visibleText
                                    }
                                    return ([copy, paste, all], word)
                                })
                                // Retire the gesture along with its pane, including during a projection gap.
                                .id(target)
                                .accessibilityHidden(true)
                            }
                            .accessibilityAction { showKeyboard() }
                            .accessibilityAction(named: "Arrow up") { arrow("Up") }
                            .accessibilityAction(named: "Arrow down") { arrow("Down") }
                            .accessibilityAction(named: "Arrow left") { arrow("Left") }
                            .accessibilityAction(named: "Arrow right") { arrow("Right") }
                            .accessibilityAction(named: "Select terminal text") { selectedText = display.visibleText }
                            .accessibilityAction(named: "Paste") { paste(to: target) }
                            .accessibilityAction(named: "Scroll up") { if connection.acceptsInput(from: presentation) { connection.scroll(target: target, lines: 8) } }
                            .accessibilityAction(named: "Scroll down") { if connection.acceptsInput(from: presentation) { connection.scroll(target: target, lines: -8) } }
                    } else {
                        Text(connection.view?.panes.isEmpty == true ? "No terminal panes in this session." : "Waiting for the terminal…")
                            .font(.callout).foregroundStyle(.secondary).padding()
                    }
                }
                .contentShape(Rectangle())
                .overlay(alignment: .bottom) {
                    if let status = connection.inputStatus {
                        Text(status).font(.footnote).multilineTextAlignment(.center)
                            .padding(.horizontal, 12).padding(.vertical, 8)
                            .background(.regularMaterial, in: Capsule()).padding(8)
                            .accessibilityAddTraits(.isStaticText)
                    }
                }
                .task(id: viewport(in: proxy.size)) {
                    guard let size = viewport(in: proxy.size) else { return }
                    if measured {
                        // As on desktop, let a keyboard or rotation animation settle before resizing the host tab.
                        do { try await Task.sleep(for: .milliseconds(150)) } catch { return }
                    }
                    measured = true
                    if connection.acceptsInput(from: presentation) { connection.resize(size) }
                }
            }
            if !showsDirectPane {
                let editorTarget = connection.editorTarget
                TerminalInput(target: editorTarget, keyboard: sidebarRequest == nil && keyboard && connection.phase == .ready, pointSize: metrics.pointSize, ready: connection.view?.inputTarget != nil,
                              send: { input, target in send(input, target: target) },
                              dismissed: { if editorTarget == connection.editorTarget { keyboard = false } })
                    .id(editorTarget)
                    .frame(height: keyboard ? metrics.cell.height + 5 : 1)
                    .background(TerminalDisplay.background)
                    .accessibilityHidden(!keyboard || connection.phase != .ready)
            }
            if SessionLayout.usesTerminalDock && !composing {
                TerminalDock(header: header, keyboard: keyboard, hardware: hardwareKeyboard,
                             showKeys: $showTerminalKeys, page: $dockPage, toggleKeyboard: toggleTerminalKeyboard,
                             browsing: compactBrowserOpen,
                             back: historyAction(forward: false), forward: historyAction(forward: true))
                    .disabled(connection.phase != .ready || sidebarRequest != nil)
                    .modifier(TerminalChromeVisibility(covered: compactBrowserOpen && returnDrag == 0))
            }
        }
        .background(TerminalDisplay.background.ignoresSafeArea())
        .onChange(of: showTerminalKeys) { _, visible in
            if !visible { modifiers = 0; dockPage = 0 }
        }
        .onChange(of: connection.editorTarget) { _, _ in modifiers = 0 }
    }

    private func viewport(in size: CGSize) -> Viewport? {
        guard !showsDirectPane, connection.phase == .ready, keyboardBeforeNavigation == nil, size.width > 0, size.height > 0 else { return nil }
        return metrics.viewport(size: size, scale: displayScale)
    }
}

// MARK: - Navigation and input

extension SessionScreen {
    private var browserAnimation: Animation? { reduceMotion ? nil : .easeOut(duration: 0.22) }

    private var browserBusy: Bool {
        browser.sheetRequest != nil || sidebarRequest != nil || connection.view?.goToPending == true
    }

    private func updateBrowserDrag(_ value: CGFloat) {
        if value == 0 {
            withAnimation(browserAnimation) { browserDrag = 0 }
        } else if scenePhase == .active, !compactBrowserOpen, !browserBusy, !composing,
                  connection.acceptsInput(from: presentation) {
            if browserDrag == 0 {
                // A swipe always uncovers the active session, including its first interactive frame.
                ancestor = nil
                browser = GoToBrowserState()
            }
            browserDrag = value
        }
    }

    private func collapseSidebar() {
        wantsBrowser = false
        ancestor = nil
        sidebarCollapsed = true
        expandedWhileTyping = false
    }

    private func closeCompactBrowser() {
        wantsBrowser = false
        withAnimation(browserAnimation) {
            compactBrowserOpen = false
            browserDrag = 0
        }
        finishNavigation()
    }

    private func showAncestor(_ scope: HostBrowserScope) {
        guard !browserBusy else { return }
        withAnimation(browserAnimation) {
            browser.backToSession()
            ancestor = scope
            wantsBrowser = true
        }
    }

    private func backInBrowser() {
        if let ancestor {
            if case .host = ancestor { showAncestor(.allHosts) }
        } else if browser.workspace != nil {
            withAnimation(browserAnimation) { browser.backToSession() }
        } else {
            showAncestor(.host(hostID))
        }
    }

    private func sessionBrowser(sidebar: GoToSheet.Sidebar?) -> some View {
        let close = sidebar == nil ? closeCompactBrowser : collapseSidebar
        return Group {
            if let ancestor, sidebar?.rail != true {
                ancestors(Binding(get: { self.ancestor ?? ancestor }, set: showAncestor), { profile in
                    guard profile.id == connection.profile.id else { return }
                    withAnimation(browserAnimation) { self.ancestor = nil }
                }, close)
                .transition(reduceMotion ? .identity : .move(edge: .leading))
            } else {
                GoToSheet(connection: connection, presentation: presentation, browser: $browser, disconnect: disconnect,
                          home: { showAncestor(.allHosts) }, browseHost: { showAncestor(.host(hostID)) },
                          returnToTerminal: close, hostTitle: hostTitle,
                          findInTerminal: { openHistory($0, fromBrowser: true) },
                          onArrival: {
                              wantsBrowser = false
                              if sidebar == nil { keyboardReturnTarget = connection.view?.focusedPaneTarget }
                          }, onCreate: { wantsBrowser = false; keyboardReturnTarget = nil },
                          sidebar: sidebar)
                .id(shortcutLayout)
                // The compact container already slides this browser in from the left.
                .transition(.identity)
            }
        }
        .background {
            if !browserBusy, sidebar.map({ !$0.rail }) ?? compactBrowserOpen {
                BrowserEdgeGestures(changed: { value in
                    if sidebar == nil { returnDrag = value }
                }, completed: { edge in
                    switch edge {
                    case .parent: backInBrowser()
                    case .terminal: close()
                    }
                })
                .allowsHitTesting(false)
            }
        }
    }

    private var readyForHomeBrowser: Bool {
        wantsBrowser && scenePhase == .active && connection.acceptsInput(from: presentation)
            && connection.view?.goToPending != true && connection.message == nil
    }

    private func openSessionBrowser() {
        guard sidebarRequest == nil, !composing else { return }
        ancestor = nil
        browser = GoToBrowserState()
        wantsBrowser = true
        presentCompactBrowser()
    }

    private func presentCompactBrowser() {
        keyboardBeforeNavigation = keyboard
        keyboardReturnTarget = connection.view?.inputTarget
        keyboard = false
        modifiers = 0
        withAnimation(browserAnimation) {
            compactBrowserOpen = true
            browserDrag = 0
        }
    }

    private func openHistory(_ target: InputTarget, fromBrowser: Bool) {
        guard connection.acceptsInput(from: presentation), connection.view?.inputTarget == target else { return }
        if !compactBrowserOpen {
            keyboardBeforeNavigation = keyboard
            keyboardReturnTarget = target
            keyboard = false
            modifiers = 0
        }
        historyFromBrowser = fromBrowser
        historyTarget = target
    }

    private func finishHistory() {
        if historyFromBrowser {
            if compactBrowserOpen {
                wantsBrowser = false
                compactBrowserOpen = false
            } else {
                collapseSidebar()
            }
        }
        historyTarget = nil
    }

    private func finishNavigation() {
        let restore = keyboardBeforeNavigation == true && keyboardReturnTarget != nil
            && keyboardReturnTarget == connection.view?.inputTarget
        keyboardBeforeNavigation = nil
        keyboardReturnTarget = nil
        guard restore, scenePhase == .active, connection.acceptsInput(from: presentation) else { return }
        keyboard = true
    }

    private func toggleTerminalKeyboard() {
        if keyboard { keyboard = false } else { showKeyboard() }
    }

    private func showKeyboard() {
        guard sidebarRequest == nil, connection.acceptsInput(from: presentation) else { return }
        guard connection.editorTarget != nil else { connection.inputUnavailable(); return }
        if !showsDirectPane { connection.claimSize() }
        keyboard = true
    }

    private func paste(to target: InputTarget?) {
        guard connection.acceptsInput(from: presentation) else { return }
        guard let target, target == connection.view?.inputTarget else { connection.inputUnavailable(); return }
        if let text = UIPasteboard.general.string { send(.paste(text), target: target) }
    }

    private func scroll(_ surface: MobileTerminal, size: CGSize, target: InputTarget?, start: CGPoint, delta: CGSize) {
        guard connection.acceptsInput(from: presentation) else { return }
        guard abs(delta.height) > abs(delta.width), surface.width > 0, surface.height > 0 else { return }
        let fitted = metrics.fittedCell(in: size, columns: Int(surface.width), rows: Int(surface.height))
        let w = fitted.width
        let h = fitted.height
        guard w > 0, h > 0 else { return }
        let column = UInt16(min(CGFloat(surface.width - 1), max(0, start.x / w)))
        let row = UInt16(min(CGFloat(surface.height - 1), max(0, start.y / h)))
        let distance = max(1, min(32, Int(abs(delta.height) / h)))
        connection.scroll(target: target, lines: Int16(delta.height > 0 ? distance : -distance), column: column, row: row)
    }

    private func send(_ input: MobileConnection.Input, target: InputTarget) {
        guard sidebarRequest == nil else { return }
        switch input {
        case let .text(text) where modifiers != 0 && text.count == 1:
            connection.send(.key(text, modifiers), to: target, from: presentation)
        case let .key(key, existing): connection.send(.key(key, modifiers | existing), to: target, from: presentation)
        default: connection.send(input, to: target, from: presentation)
        }
        modifiers = 0
    }
}

// Keep the original terminal dimensions while the browser owns its controls.
private struct TerminalChromeVisibility: ViewModifier {
    let covered: Bool
    @ViewBuilder
    func body(content: Content) -> some View {
        if covered { content.hidden() } else { content }
    }
}

private struct SelectableTerminalText: UIViewRepresentable {
    let text: String
    func makeCoordinator() -> TerminalLinkMenu { TerminalLinkMenu() }
    func makeUIView(context: Context) -> UITextView {
        let view = UITextView()
        view.delegate = context.coordinator
        view.isEditable = false
        view.isSelectable = true
        view.font = .monospacedSystemFont(ofSize: 15, weight: .regular)
        view.textContainerInset = UIEdgeInsets(top: 12, left: 12, bottom: 12, right: 12)
        return view
    }
    func updateUIView(_ view: UITextView, context: Context) {
        if view.text != text {
            view.text = text
            view.selectedRange = NSRange(location: 0, length: (text as NSString).length)
        }
    }
}
