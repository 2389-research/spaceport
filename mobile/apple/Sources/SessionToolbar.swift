// ABOUTME: Fits configured terminal keys and the keyboard toggle to the available width.
// ABOUTME: Docks controls above the keyboard and preserves armed modifiers across key pages.
import SwiftUI

struct SessionToolbar: View {
    static let rowHeight: CGFloat = 46

    let width: CGFloat
    let keyboard: Bool
    var hardwareKeyboard: Bool = false
    @Binding var modifiers: UInt8
    let sendKey: (String, UInt8) -> Void
    let toggleKeyboard: () -> Void
    var back: (() -> Void)?
    var forward: (() -> Void)?
    var dockPage: Binding<Int>?
    @AppStorage(TerminalPreferences.toolbarKeys) private var keys = TerminalKeyPages.initial
    @State private var keyPage = 0
    @Environment(\.accessibilityReduceMotion) private var reduceMotion

    var body: some View {
        Group {
            if let dockPage {
                dockedKeys(dockPage)
            } else if #available(iOS 26.0, *) {
                GlassEffectContainer(spacing: 0) { controls }
            } else {
                controls
            }
        }
        .padding(.horizontal, dockPage == nil ? 8 : 4)
        .buttonStyle(.plain)
        .foregroundStyle(.primary)
        .background {
            if keyboard { SessionChrome.keyboard.ignoresSafeArea(edges: .bottom) }
        }
        .overlay(alignment: .top) { if keyboard { Divider() } }
        .onChange(of: displayedKeys) { _, _ in keyPage = 0; dockPage?.wrappedValue = 0 }
    }

    private var displayedKeys: TerminalKeyPages { hardwareKeyboard ? .hardware : keys }
    private var allKeys: [TerminalKey] { displayedKeys.keys }

    /// The row's width with the trail buttons subtracted: what both the
    /// ladder decision and the pager's page sizing measure against.
    private var keyRowWidth: CGFloat {
        width - (back == nil ? 0 : 46) - (forward == nil ? 0 : 46)
    }

    private var controls: some View {
        return HStack(spacing: 6) {
            if let back { trailButton("Previous pane", symbol: "chevron.backward", action: back) }
            if let forward { trailButton("Next pane in history", symbol: "chevron.forward", action: forward) }
            Group {
                let row = SessionLayout.keyRow(width: keyRowWidth, keyCount: allKeys.count,
                                               hardwareKeyboard: hardwareKeyboard)
                switch row {
                case .compact:
                    compactKeyStrip
                case .paged:
                    keyStrip
                case .flat, .shrunk:
                    HStack(spacing: 0) {
                        ForEach(Array(allKeys.enumerated()), id: \.offset) { _, key in
                            keycap(key, shrunk: row == .shrunk)
                        }
                    }
                }
            }
            .frame(maxWidth: .infinity, minHeight: Self.rowHeight, maxHeight: Self.rowHeight, alignment: .leading)
            .background(keyboard ? Color.clear : SessionChrome.keyboard, in: RoundedRectangle(cornerRadius: 16))
            let armed = TerminalKey.allCases.filter(isArmed)
            Button(action: toggleKeyboard) {
                VStack(spacing: 1) {
                    if !armed.isEmpty {
                        HStack(spacing: 1) {
                            if armed.count == 1, let key = armed.first {
                                Text(verbatim: key.keycap)
                            } else {
                                ForEach(armed, id: \.self) { key in
                                    switch key {
                                    case .ctrl: Image(systemName: "control")
                                    case .shift: Image(systemName: "shift.fill")
                                    case .alt: Image(systemName: "option")
                                    default: EmptyView()
                                    }
                                }
                            }
                        }
                        .font(.system(size: 10, weight: .bold))
                        .padding(.horizontal, 4).padding(.vertical, 1)
                        .foregroundStyle(SessionChrome.sidebar)
                        .background(SessionChrome.focus, in: .rect(cornerRadius: 4))
                    }
                    Image(systemName: keyboard ? "keyboard.chevron.compact.down" : "keyboard")
                        .font(.system(size: armed.isEmpty ? 18 : 15, weight: .medium))
                }
                .foregroundStyle(SessionChrome.focus)
                .frame(width: 46, height: Self.rowHeight).contentShape(Rectangle())
            }
            .accessibilityLabel(keyboard ? "Hide keyboard" : "Show keyboard")
            .accessibilityValue(Text(verbatim: armed.map(\.title).joined(separator: ", ")))
            .accessibilityIdentifier("terminal.keyboard.toggle")
            .terminalCapsule(docked: keyboard, interactive: true)
        }
    }

    private func trailButton(_ title: LocalizedStringKey, symbol: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: symbol).frame(width: 40, height: Self.rowHeight).contentShape(Rectangle())
        }
        .accessibilityLabel(Text(title))
        .terminalCapsule(docked: keyboard, interactive: true)
    }

    private var compactKeyStrip: some View {
        HStack(spacing: 0) {
            keycap(.esc)
            if !displayedKeys.compactMenuKeys.isEmpty {
                Menu {
                    ForEach(displayedKeys.compactMenuKeys, id: \.self) { key in
                        Button { activate(key) } label: {
                            if isArmed(key) { Label(key.title, systemImage: "checkmark") }
                            else { Text(key.title) }
                        }
                    }
                } label: {
                    Image(systemName: "ellipsis").frame(width: 44, height: 44)
                }
                .accessibilityLabel("More terminal keys")
                .accessibilityIdentifier("terminal.keys.more")
            }
        }
    }

    private var keyStrip: some View {
        let perPage = SessionLayout.keysPerPage(width: keyRowWidth, hardwareKeyboard: hardwareKeyboard)
        let pages = SessionLayout.keyPages(allKeys, capacity: perPage)
        let fullSizeCapacity = SessionLayout.keysPerPage(width: keyRowWidth, hardwareKeyboard: true)
        return pager(pages, fullSizeCapacity: fullSizeCapacity, page: $keyPage)
    }

    private func pager(_ pages: [[TerminalKey]], fullSizeCapacity: Int, page: Binding<Int>) -> some View {
        // Clamp against pages shrinking when the width drops or keys are edited.
        let current = min(page.wrappedValue, pages.count - 1)
        let selection = Binding(
            get: { current },
            set: { page.wrappedValue = $0 }
        )
        return TabView(selection: selection) {
            ForEach(Array(pages.enumerated()), id: \.offset) { index, pageKeys in
                HStack(spacing: 0) {
                    ForEach(Array(pageKeys.enumerated()), id: \.offset) { _, key in
                        keycap(key, shrunk: pageKeys.count > fullSizeCapacity)
                            .accessibilityAction(named: "Next key page") {
                                withAnimation(reduceMotion ? nil : .snappy) { page.wrappedValue = (current + 1) % pages.count }
                            }
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .tag(index)
            }
        }
        .tabViewStyle(.page(indexDisplayMode: .never))
        .frame(maxWidth: .infinity, minHeight: Self.rowHeight, maxHeight: Self.rowHeight)
        .padding(.horizontal, dockPage == nil ? 4 : 0)
        .overlay(alignment: .bottom) {
            // Decorative: swiping pages, and the keycaps keep the row's touches.
            if pages.count > 1 {
                HStack(spacing: 3) {
                    ForEach(pages.indices, id: \.self) { i in
                        Capsule().fill(i == current ? SessionChrome.focus : SessionChrome.secondary.opacity(0.65))
                            .frame(width: i == current ? 11 : 4, height: 3)
                    }
                }.padding(.bottom, 2).allowsHitTesting(false).accessibilityHidden(true)
            }
        }
    }

    private func isArmed(_ key: TerminalKey) -> Bool {
        if case let .arm(flag) = key.action { return modifiers & flag != 0 }
        return false
    }

    private func activate(_ key: TerminalKey) {
        switch key.action {
        case let .arm(flag): modifiers ^= flag
        case let .key(name, flags): sendKey(name, flags)
        }
    }

    private func keycap(_ key: TerminalKey, shrunk: Bool = false) -> some View {
        let armed = isArmed(key)
        return Button { activate(key) } label: {
            Group {
                switch key {
                case .left: Image(systemName: "arrow.left")
                case .right: Image(systemName: "arrow.right")
                case .up: Image(systemName: "arrow.up")
                case .down: Image(systemName: "arrow.down")
                case .enter: Image(systemName: "return")
                case .backspace: Image(systemName: "delete.left")
                default: Text(key.keycap.replacingOccurrences(of: "⇧ ", with: "⇧")).minimumScaleFactor(0.7).lineLimit(1)
                }
            }
            .font(.system(size: shrunk ? 13 : 14, weight: .semibold, design: .rounded))
            .foregroundStyle(armed ? SessionChrome.sidebar : (dockPage != nil && key.isModifier ? SessionChrome.focus : Color.primary))
            .frame(minWidth: shrunk ? 32 : 40, maxWidth: 54, minHeight: 32, maxHeight: 32)
            .background(armed ? SessionChrome.focus : SessionChrome.key, in: RoundedRectangle(cornerRadius: 9))
            .padding(.horizontal, 2)
            .frame(maxWidth: .infinity, minHeight: 44, maxHeight: 44).contentShape(Rectangle())
        }
        .accessibilityLabel(key.title)
        .accessibilityAddTraits(armed ? .isSelected : [])
        .accessibilityIdentifier("terminal.key." + key.rawValue)
    }
}

private extension View {
    @ViewBuilder func terminalCapsule(docked: Bool, interactive: Bool = false) -> some View {
        if #available(iOS 26.0, *) {
            glassEffect(docked ? .identity : .regular.interactive(interactive), in: Capsule())
        } else if docked {
            self
        } else {
            background(Color(uiColor: .secondarySystemBackground), in: Capsule())
                .overlay { Capsule().strokeBorder(.primary.opacity(0.14), lineWidth: 0.5).allowsHitTesting(false) }
        }
    }
}

private extension TerminalKey {
    var isModifier: Bool {
        if case .arm = action { return true }
        return false
    }
}

private extension SessionToolbar {
    func dockedKeys(_ page: Binding<Int>) -> some View {
        let deck = TerminalKeyDeck(width: width, keys: allKeys)
        // Round down so pixel alignment cannot push the rightmost key past the safe area.
        let slots = deck.pinned.count + (deck.pages.map(\.count).max() ?? 0) + 1
        let slot = min(64, ((width - 8) / CGFloat(slots)).rounded(.down))
        return HStack(spacing: 0) {
            if width < 184 {
                compactKeyStrip
            } else {
                ForEach(Array(deck.pinned.enumerated()), id: \.offset) { _, key in
                    keycap(key).frame(width: slot)
                }
                if deck.pages.count > 1 {
                    pager(deck.pages, fullSizeCapacity: allKeys.count, page: page)
                } else {
                    ForEach(Array((deck.pages.first ?? []).enumerated()), id: \.offset) { _, key in
                        keycap(key).frame(width: slot)
                    }
                }
            }
            Button(action: toggleKeyboard) {
                Image(systemName: keyboard ? "keyboard.chevron.compact.down" : "keyboard")
                    .foregroundStyle(SessionChrome.focus)
                    .frame(width: slot, height: 44).contentShape(Rectangle())
            }
            .accessibilityLabel(keyboard ? "Hide keyboard" : "Show keyboard")
            .accessibilityValue(Text(verbatim: TerminalKey.allCases.filter(isArmed).map(\.title).joined(separator: ", ")))
            .accessibilityIdentifier("terminal.keyboard.toggle")
        }
        .frame(maxWidth: .infinity, minHeight: Self.rowHeight, maxHeight: Self.rowHeight)
    }
}
