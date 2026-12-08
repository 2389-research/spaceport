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
    @AppStorage(TerminalPreferences.toolbarKeys) private var keys = TerminalKeyPages.standard
    @State private var keyPage = 0

    var body: some View {
        Group {
            if #available(iOS 26.0, *) {
                GlassEffectContainer(spacing: 0) { controls }
            } else {
                controls
            }
        }
        .padding(.horizontal, 8)
        .buttonStyle(.plain)
        .foregroundStyle(.primary)
        .background {
            if keyboard { SessionChrome.keyboard.ignoresSafeArea(edges: .bottom) }
        }
        .overlay(alignment: .top) { if keyboard { Divider() } }
        .onChange(of: keys) { _, _ in keyPage = 0 }
    }

    /// The configured keys in display order, from the saved flat list.
    private var allKeys: [TerminalKey] { keys.keys }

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
                if hardwareKeyboard {
                    minimalKeyStrip
                } else {
                    switch SessionLayout.keyRow(width: keyRowWidth, keyCount: allKeys.count) {
                    case .compact:
                        compactKeyStrip
                    case .paged:
                        keyStrip
                    case .shrunk:
                        HStack(spacing: 0) {
                            ForEach(Array(allKeys.enumerated()), id: \.offset) { _, key in
                                keycap(key, shrunk: true).frame(maxWidth: .infinity)
                            }
                        }
                    case .flat:
                        HStack(spacing: 0) {
                            ForEach(Array(allKeys.enumerated()), id: \.offset) { _, key in
                                keycap(key).frame(maxWidth: .infinity)
                            }
                        }
                    }
                }
            }
            .frame(maxWidth: .infinity, minHeight: Self.rowHeight, maxHeight: Self.rowHeight, alignment: .leading)
            .terminalCapsule(docked: keyboard)
            Button(action: toggleKeyboard) {
                Image(systemName: keyboard ? "keyboard.chevron.compact.down" : "keyboard")
                    .frame(width: 46, height: Self.rowHeight).contentShape(Rectangle())
            }
            .accessibilityLabel(keyboard ? "Hide keyboard" : "Show keyboard")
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

    /// With a hardware keyboard attached, only the keys the hardware lacks:
    /// Escape, the arrows and Return, at full size.
    private var minimalKeyStrip: some View {
        HStack(spacing: 0) {
            ForEach(Array([TerminalKey.esc, .left, .up, .down, .right, .enter].enumerated()),
                    id: \.offset) { _, key in
                keycap(key).frame(maxWidth: .infinity)
            }
        }
    }

    private var compactKeyStrip: some View {
        HStack(spacing: 0) {
            keycap(.esc)
            if !keys.compactMenuKeys.isEmpty {
                Menu {
                    ForEach(keys.compactMenuKeys, id: \.self) { key in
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
        let perPage = SessionLayout.keysPerPage(width: keyRowWidth)
        let pages = pages(of: perPage)
        // Clamp against pages shrinking when the width drops or keys are edited.
        let current = min(keyPage, pages.count - 1)
        let selection = Binding(
            get: { current },
            set: { keyPage = $0 }
        )
        let page = pages[current]
        return TabView(selection: selection) {
            ForEach(Array(pages.enumerated()), id: \.offset) { index, pageKeys in
                HStack(spacing: 0) {
                    ForEach(Array(pageKeys.enumerated()), id: \.offset) { _, key in
                        keycap(key, shrunk: true).accessibilityAction(named: "Next key page") {
                            withAnimation { keyPage = (current + 1) % pages.count }
                        }
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .tag(index)
            }
        }
        .tabViewStyle(.page(indexDisplayMode: .never))
        .frame(maxWidth: .infinity, minHeight: Self.rowHeight, maxHeight: Self.rowHeight)
        .padding(.horizontal, 4)
        .overlay(alignment: .bottom) {
            // Decorative: swiping pages, and the keycaps keep the row's touches.
            if pages.count > 1 && !page.contains(where: isArmed) {
                HStack(spacing: 3) {
                    ForEach(pages.indices, id: \.self) { i in
                        Circle().fill(.primary.opacity(i == current ? 0.75 : 0.34))
                            .frame(width: 5, height: 5)
                    }
                }.padding(.bottom, 3).allowsHitTesting(false).accessibilityHidden(true)
            }
        }
    }

    /// Regroups the configured keys into pages of `perPage` keys.
    private func pages(of perPage: Int) -> [[TerminalKey]] {
        stride(from: 0, to: allKeys.count, by: perPage).map {
            Array(allKeys[$0..<min($0 + perPage, allKeys.count)])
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
            Text(key.keycap.lowercased().replacingOccurrences(of: "⇧ ", with: "⇧"))
                .font(.system(size: shrunk ? 10 : 12, weight: .medium, design: .monospaced))
                .minimumScaleFactor(0.7)
                .lineLimit(1)
                .foregroundStyle(armed ? Color(uiColor: .systemBackground) : .primary)
                .frame(width: shrunk ? 28 : 32, height: shrunk ? 28 : 32)
                .background(armed ? Color(uiColor: .label) : Color.clear, in: Circle())
                .frame(width: shrunk ? 36 : 44, height: 44).contentShape(Rectangle())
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
