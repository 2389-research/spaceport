// ABOUTME: Identifies the pane above its terminal and exposes session navigation.
// ABOUTME: Shows a waiting agent on the folded display and pane controls on the open display.
import SwiftUI

extension EnvironmentValues {
    var usesSideActions: Bool { SessionLayout.usesTerminalDock && usesVerticalSessionToolbar }

    var usesVerticalSessionToolbar: Bool {
        if #available(iOS 27.1, *) { return toolbarVerticalEdge != nil }
        return false
    }
}

struct TerminalHeader: View {
    @Environment(\.usesVerticalSessionToolbar) private var verticalToolbar
    @Environment(\.isEnabled) private var enabled
    @Environment(\.dynamicTypeSize) private var textSize
    let view: MobileView?
    let width: CGFloat
    let location: String
    let address: SSHAddress
    let folded: Bool
    let composing: Bool
    let navigate: () -> Void
    let select: (GoToPane) -> Void
    let find: () -> Void
    let home: () -> Void
    let newTerminal: () -> Void
    let compose: () -> Void

    nonisolated static func nextWaiting(_ agents: [GoToPane], focused: String?) -> GoToPane? {
        let waiting = agents.filter { PaneActivity($0.pane.status) == .blocked }
        guard let index = waiting.firstIndex(where: { $0.id == focused }) else { return waiting.first }
        guard waiting.count > 1 else { return nil }
        return waiting[(index + 1) % waiting.count]
    }

    var body: some View {
        let workspace = view?.workspaces.first { $0.id == view?.focusedWorkspace }
        let tab = view?.tabs.first { $0.id == view?.focusedTab && $0.workspaceId == workspace?.id }
        let homeButton = action("Home", symbol: "house", id: "session.header.home", perform: home)
        let newButton = action("New Terminal", symbol: "plus", id: "session.header.newTerminal", perform: newTerminal)
            .disabled(workspace == nil || tab == nil || view?.inputTarget == nil)
            .accessibilityHint("Opens a terminal tab in this workspace.")
        let findButton = action("Find in Terminal", symbol: "magnifyingglass", id: "session.header.find", perform: find)
            .disabled(view?.focusedPaneTarget == nil)
        let composeButton = action("Compose", symbol: "square.and.pencil", id: "session.compose", perform: compose)
        let pane = view?.panes.first { $0.id == view?.focusedPane && $0.tabId == tab?.id }
        let first = pane?.displayPaneTitle ?? tab?.label ?? ""
        let path = [workspace?.label, tab?.label == first ? nil : tab?.label].compactMap { $0 }.joined(separator: " › ")
        let stack = textSize.isAccessibilitySize ? AnyLayout(VStackLayout(spacing: 2)) : AnyLayout(HStackLayout(spacing: 2))
        stack {
            locationButton(pane, first: first, path: path)
            if composing {
                Text("Live").font(.caption).foregroundStyle(SessionChrome.secondary)
            } else {
                HStack(spacing: 2) {
                    if let view, folded {
                        let agents = GoToPane.agents(workspaces: view.workspaces, tabs: view.tabs, panes: view.panes)
                        if let next = Self.nextWaiting(agents, focused: view.focusedPane) { waitingButton(next) }
                    } else if !folded {
                        if let view, let workspace, let tab, let map = view.paneMap, map.panes.count >= 2 {
                            let panes = Dictionary(view.panes.filter { $0.tabId == tab.id }.map { ($0.id, $0) },
                                                   uniquingKeysWith: { first, _ in first })
                            paneTiles(map.panes.compactMap { panes[$0.id] }, in: workspace, tab: tab)
                        }
                        if !verticalToolbar { findButton }
                    }
                    if !verticalToolbar {
                        homeButton
                        newButton
                        composeButton.foregroundStyle(SessionChrome.focus)
                    }
                }
            }
        }
        .labelStyle(HeaderIcon())
        .buttonStyle(.plain)
        .padding(.horizontal, 8)
        .frame(minHeight: folded ? 50 : 44)
        .background(SessionChrome.sidebar)
        .overlay(alignment: .bottom) { Divider() }
        .toolbar {
            if verticalToolbar && !composing {
                ToolbarItemGroup(placement: .topBarTrailing) {
                    homeButton
                    newButton
                }
                ToolbarItemGroup(placement: .bottomBar) {
                    findButton
                    composeButton
                }
            }
        }
    }

    private func action(_ title: LocalizedStringKey, symbol: String, id: String, perform: @escaping () -> Void) -> some View {
        Button(action: perform) { Label(title, systemImage: symbol) }
            .accessibilityLabel(Text(title))
            .accessibilityIdentifier(id)
            .disabled(!enabled)
    }

    private struct HeaderIcon: LabelStyle {
        func makeBody(configuration: Configuration) -> some View {
            configuration.icon.font(.system(size: 18, weight: .medium)).frame(width: 44, height: 44).contentShape(Rectangle())
        }
    }

    private func locationButton(_ pane: MobilePane?, first: String, path: String) -> some View {
        let name = pane?.agentName ?? pane?.label ?? location
        let activity = pane.flatMap { PaneActivity($0.status) }
        let agentTitle = folded ? nil : AgentSelectorLabel.displayTitle(pane?.terminalTitle, address: address)
        return Button(action: navigate) {
            HStack(spacing: 4) {
                VStack(alignment: .leading, spacing: 2) {
                    ViewThatFits(in: .horizontal) {
                        if let agentTitle { Text(verbatim: agentTitle).fixedSize() }
                        Text(AgentSelectorLabel.heading(pane: first, title: name)).fixedSize()
                        Text(verbatim: first.isEmpty ? name : first).truncationMode(.middle)
                    }
                    .font(.subheadline.weight(.semibold))
                    if activity != nil || !path.isEmpty {
                        HStack(spacing: 5) {
                            if let activity {
                                activity.sessionDot
                                Text(activity.title).foregroundStyle(activity.sessionTextColor).layoutPriority(1)
                            }
                            if !path.isEmpty {
                                ViewThatFits(in: .horizontal) {
                                    Text(verbatim: activity == nil ? path : "· \(path)").fixedSize()
                                    if activity != nil { Color.clear.frame(width: 0, height: 0) }
                                    else { Text(verbatim: path).truncationMode(.middle) }
                                }
                            }
                        }
                        .font(.caption).foregroundStyle(SessionChrome.secondary)
                    }
                }
                Image(systemName: "chevron.down").font(.caption2.weight(.semibold))
                    .foregroundStyle(SessionChrome.secondary)
            }
            .lineLimit(1)
            .padding(.vertical, textSize.isAccessibilitySize ? 6 : 0)
            .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
            .contentShape(Rectangle())
        }
        .accessibilityLabel("Session browser")
        .accessibilityValue(Text(verbatim: [agentTitle, first, first == name || name == agentTitle ? nil : name, activity?.title, path].compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: ", ")))
        .accessibilityHint("Browse this session’s agents and workspaces.")
        .accessibilityIdentifier("session.navigation")
    }

    private func waitingButton(_ next: GoToPane) -> some View {
        let name = next.pane.agentName ?? next.pane.label
        // Reserve the three inline actions and, on a single row, the current pane.
        let available = width - 16 - 3 * 46 - (textSize.isAccessibilitySize ? 0 : 120)
        let limit = max(44, min(available, textSize.isAccessibilitySize ? 176 : 88))
        return Button { select(next) } label: {
            ViewThatFits(in: .horizontal) {
                HStack(spacing: 4) {
                    PaneActivity.blocked.sessionDot
                    Text(verbatim: name).font(.caption.weight(.semibold)).lineLimit(1)
                    Image(systemName: "chevron.right").font(.caption2)
                }.fixedSize()
                Image(systemName: "bell.badge.fill").font(.system(size: 16))
            }
            .padding(.horizontal, 9).frame(minHeight: 32)
            .foregroundStyle(PaneActivity.blocked.sessionTextColor)
            .background(SessionChrome.waitingBackground, in: Capsule())
            .frame(width: limit).frame(minHeight: 44).contentShape(Rectangle())
        }
        .accessibilityLabel(Text(verbatim: "\(name) needs you"))
        .accessibilityHint("Opens this agent’s pane.")
        .accessibilityIdentifier("session.header.waiting")
    }

    private func paneTiles(_ panes: [MobilePane], in workspace: MobileWorkspace, tab: MobileTab) -> some View {
        let stripWidth = SessionLayout.paneStripWidth(width: width, panes: panes.count, verticalToolbar: verticalToolbar)
        return ScrollViewReader { reader in
            ScrollView(.horizontal) {
                HStack(spacing: 0) {
                    ForEach(Array(panes.enumerated()), id: \.element.id) { index, pane in
                        let focused = pane.id == view?.focusedPane
                        let activity = PaneActivity(pane.status)
                        Button { select(GoToPane(workspace: workspace, tab: tab, pane: pane)) } label: {
                            let shape = RoundedRectangle(cornerRadius: 9)
                            Text((index + 1).formatted())
                                .font(.subheadline.monospacedDigit().weight(focused ? .bold : .medium))
                                .lineLimit(1).minimumScaleFactor(0.65)
                                .foregroundStyle(focused ? SessionChrome.focus : SessionChrome.secondary)
                                .frame(width: 36, height: 32)
                                .background(focused ? SessionChrome.selected : SessionChrome.field, in: shape)
                                .overlay { if focused { shape.strokeBorder(SessionChrome.focus, lineWidth: 1.5) } }
                                .overlay(alignment: .topTrailing) {
                                    if let activity {
                                        activity.dot.padding(1).background(SessionChrome.sidebar, in: Circle())
                                            .offset(x: 2, y: -2)
                                    }
                                }
                                .frame(width: 44, height: 44).contentShape(Rectangle())
                        }
                        .accessibilityLabel(Text(verbatim: pane.label))
                        .accessibilityValue(Text(verbatim: activity?.title ?? ""))
                        .accessibilityAddTraits(focused ? .isSelected : [])
                        .accessibilityIdentifier("session.header.pane.\(pane.id)")
                        .id(pane.id)
                    }
                }
            }
            .scrollIndicators(.hidden)
            .frame(width: stripWidth)
            .onChange(of: stripWidth) {
                if let pane = view?.focusedPane { reader.scrollTo(pane, anchor: .center) }
            }
            .onChange(of: view?.focusedPane, initial: true) { _, pane in
                if let pane { reader.scrollTo(pane, anchor: .center) }
            }
        }
    }
}

/// Bottom navigation for the terminal study. All actions retain the session's target checks.
struct TerminalDock: View {
    @Environment(\.usesSideActions) private var side
    @Environment(\.isEnabled) private var enabled
    let header: TerminalHeader
    let keyboard: Bool
    let hardware: Bool
    @Binding var showKeys: Bool
    @Binding var page: Int
    let toggleKeyboard: () -> Void
    var browsing = false
    var back: (() -> Void)?
    var forward: (() -> Void)?
    @AppStorage(TerminalPreferences.toolbarKeys) private var keys = TerminalKeyPages.initial
    @Environment(\.dynamicTypeSize) private var textSize
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    private var layout: TerminalDockLayout {
        TerminalDockLayout(width: header.width, keyboard: keyboard, hardware: hardware, showKeys: showKeys)
    }

    private var focused: MobilePane? {
        guard let view = header.view else { return nil }
        return view.panes.first { $0.id == view.focusedPane && $0.tabId == view.focusedTab }
    }

    private var neighbors: [GoToPane] {
        guard let view = header.view,
              let workspace = view.workspaces.first(where: { $0.id == view.focusedWorkspace }),
              let tab = view.tabs.first(where: { $0.id == view.focusedTab && $0.workspaceId == workspace.id }) else { return [] }
        let mapped = Set(view.paneMap?.panes.map(\.id) ?? [])
        return view.panes.filter { $0.tabId == tab.id && $0.id != view.focusedPane && mapped.contains($0.id) }
            .map { GoToPane(workspace: workspace, tab: tab, pane: $0) }
    }

    private var waiting: GoToPane? {
        guard let view = header.view else { return nil }
        let agents = GoToPane.agents(workspaces: view.workspaces, tabs: view.tabs, panes: view.panes)
        return TerminalHeader.nextWaiting(agents, focused: view.focusedPane)
    }

    var body: some View {
        let wide = layout.neighborSlots > 0
        let expanded = textSize.isAccessibilitySize
        let row = expanded ? AnyLayout(VStackLayout(spacing: 0)) : AnyLayout(HStackLayout(spacing: 1))
        row {
            destination
                .frame(maxWidth: wide && !expanded ? 220 : .infinity, alignment: .leading)
            HStack(spacing: 1) {
                if wide {
                    ForEach(neighbors.prefix(layout.neighborSlots)) { row in
                        neighbor(row, waiting: false)
                    }
                    Spacer(minLength: 0)
                    history
                    action("Find in Terminal", "magnifyingglass", "session.header.find", header.find)
                        .disabled(header.view?.focusedPaneTarget == nil)
                } else if !layout.keysVisible, header.width >= 348, let waiting {
                    neighbor(waiting, waiting: true)
                }
                if !side {
                    if wide || !layout.keysVisible { compose }
                    more
                }
                if layout.keysVisible {
                    pages
                    if !hardware {
                        action("Return to terminal view", "chevron.down", "terminal.keys.hide") {
                            showKeys = false
                            if keyboard { toggleKeyboard() }
                        }
                    }
                } else if !side {
                    keyboardButton
                        .foregroundStyle(SessionChrome.focus)
                        .background(SessionChrome.selected, in: RoundedRectangle(cornerRadius: 10))
                }
            }
            .labelStyle(DockIcon())
        }
        .buttonStyle(.plain)
        .padding(.horizontal, 5)
        .frame(maxWidth: .infinity, minHeight: side || layout.keysVisible ? 44 : 54, alignment: .leading)
        .background(SessionChrome.sidebar.ignoresSafeArea(edges: .bottom))
        .overlay(alignment: .top) { Divider() }
        .toolbar {
            if side && !browsing {
                ToolbarItemGroup(placement: .topBarTrailing) { sessionActions }
                ToolbarItemGroup(placement: .bottomBar) {
                    compose
                    more.disabled(!enabled)
                    if !layout.keysVisible { keyboardButton }
                }
            }
        }
    }

    private var compose: some View {
        action("Compose", "square.and.pencil", "session.compose", header.compose)
    }

    private var keyboardButton: some View {
        action("Show keyboard", "keyboard", "terminal.keyboard.toggle", toggleKeyboard)
    }

    private var destination: some View {
        let pane = focused
        let tab = header.view?.tabs.first { $0.id == pane?.tabId }
        let name = pane?.displayPaneTitle ?? tab?.label ?? header.location
        let agent = pane?.agentName
        let line = agent.flatMap { $0 == name ? nil : name + " · " + $0 } ?? name
        let path = [header.address.hostname, tab?.label].compactMap { $0 }.joined(separator: " · ")
        return Button(action: header.navigate) {
            HStack(spacing: 6) {
                if let status = pane.flatMap({ PaneActivity($0.status) }) { status.sessionDot }
                VStack(alignment: .leading, spacing: 1) {
                    Text(verbatim: line).font(.subheadline.weight(.semibold))
                    Text(verbatim: path).font(.caption).foregroundStyle(SessionChrome.secondary)
                }
                .lineLimit(1).minimumScaleFactor(textSize.isAccessibilitySize ? 1 : 0.88).truncationMode(.middle)
                Spacer(minLength: 0)
                Image(systemName: "chevron.up").font(.caption2.bold()).foregroundStyle(SessionChrome.focus)
            }
            .padding(.horizontal, 5)
            .frame(maxWidth: .infinity, minHeight: 44).contentShape(Rectangle())
        }
        .accessibilityLabel("Session browser")
        .accessibilityValue(Text(verbatim: line + ", " + path))
        .accessibilityHint("Browse this session’s agents and workspaces.")
        .accessibilityIdentifier("session.navigation")
    }

    private func neighbor(_ row: GoToPane, waiting: Bool) -> some View {
        let width: CGFloat = waiting ? 64 : 88
        let activity = PaneActivity(row.pane.status)
        let label = row.pane.displayPaneTitle ?? row.pane.agentName ?? row.pane.label
        return Button { header.select(row) } label: {
            HStack(spacing: 5) {
                if let activity { activity.sessionDot }
                Text(verbatim: label).font(.subheadline.weight(.medium)).lineLimit(1)
            }
            .foregroundStyle(activity == .blocked ? SessionChrome.waiting : Color.primary)
            .padding(.horizontal, 5)
            .frame(minWidth: 64, maxWidth: side && textSize.isAccessibilitySize ? .infinity : width, minHeight: 44)
            .contentShape(Rectangle())
        }
        .accessibilityLabel(Text(verbatim: label))
        .accessibilityValue(Text(verbatim: [row.pane.agentName, activity?.title].compactMap { $0 }.joined(separator: ", ")))
        .accessibilityIdentifier(waiting ? "session.header.waiting" : "session.header.pane.\(row.id)")
    }

    @ViewBuilder private var pages: some View {
        let deck = TerminalKeyDeck(width: header.width, keys: hardware ? TerminalKeyPages.hardware.keys : keys.keys)
        if deck.pages.count > 1 && header.width >= 184 {
            let current = min(page, deck.pages.count - 1)
            Button {
                withAnimation(reduceMotion ? nil : .snappy) { page = (current + 1) % deck.pages.count }
            } label: {
                Text("Keys").font(.caption.weight(.semibold)).lineLimit(1).minimumScaleFactor(0.7)
                    .foregroundStyle(SessionChrome.focus).frame(width: 44, height: 44)
            }
            .accessibilityLabel("Next key page")
            .accessibilityValue(Text("\(current + 1) of \(deck.pages.count)"))
            .accessibilityIdentifier("terminal.keys.next")
        }
    }

    @ViewBuilder private var history: some View {
        if let back { action("Previous pane", "chevron.backward", "terminal.history.back", back) }
        if let forward { action("Next pane in history", "chevron.forward", "terminal.history.forward", forward) }
    }

    @ViewBuilder private var sessionActions: some View {
        action("Home", "house", "session.header.home", header.home)
        action("New Terminal", "plus", "session.header.newTerminal", header.newTerminal)
            .disabled(focused == nil || header.view?.inputTarget == nil)
    }

    private var more: some View {
        Menu {
            if !side { sessionActions }
            if layout.neighborSlots == 0 {
                action("Find in Terminal", "magnifyingglass", "session.header.find", header.find)
                    .disabled(header.view?.focusedPaneTarget == nil)
                if !side && layout.keysVisible { compose }
                history
            }
            if !hardware && !keyboard {
                Button { showKeys.toggle() } label: {
                    Label(showKeys ? "Hide terminal keys" : "Show terminal keys", systemImage: "keyboard")
                }.accessibilityIdentifier("terminal.keys.toggle")
            }
        } label: {
            Image(systemName: "ellipsis").frame(width: 44, height: 44).contentShape(Rectangle())
        }
        .labelStyle(.titleAndIcon)
        .accessibilityLabel("Terminal actions")
        .accessibilityIdentifier("session.actions")
    }

    private func action(_ name: LocalizedStringKey, _ symbol: String, _ id: String,
                        _ perform: @escaping () -> Void) -> some View {
        Button(action: perform) {
            Label(name, systemImage: symbol)
        }.accessibilityIdentifier(id).disabled(!enabled)
    }

    private struct DockIcon: LabelStyle {
        func makeBody(configuration: Configuration) -> some View {
            configuration.icon.font(.system(size: 18)).frame(width: 44, height: 44).contentShape(Rectangle())
        }
    }
}
