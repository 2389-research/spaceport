// ABOUTME: Stores the terminal keyboard layout and the app's terminal preferences.
// ABOUTME: Resolves configured keys to the commands and modifiers Herdr accepts.
import Foundation

enum TerminalPreferences {
    static let toolbarKeys = "terminalToolbarKeys"
    static let textSize = "terminalTextSize"
    static let textRange = 9...24
    static let defaultTextSize = 12
    static let composeReturn = "composePressReturn"
    static let defaultComposeReturn = true
    static let pressReturnLabel = "Press Return After Pasting"
}

enum TerminalKey: String, CaseIterable {
    case ctrl, shift, alt, esc, tab, shiftTab, enter, backspace, delete
    case up, down, left, shiftLeft, right, home, end, pageUp, pageDown
    case insert, f1, f2, f3, f4, f5, f6, f7, f8, f9, f10, f11, f12

    var title: String {
        switch self {
        case .ctrl: "Control"
        case .esc: "Escape"
        case .shiftTab: "Shift Tab"
        case .shiftLeft: "Shift Left Arrow"
        case .up, .down, .left, .right: "\(rawValue.capitalized) Arrow"
        case .pageUp: "Page Up"
        case .pageDown: "Page Down"
        case .f1, .f2, .f3, .f4, .f5, .f6, .f7, .f8, .f9, .f10, .f11, .f12:
            rawValue.uppercased()
        default: rawValue.capitalized
        }
    }

    var keycap: String {
        switch self {
        case .ctrl: "Ctrl"
        case .esc: "Esc"
        case .shiftTab: "⇧ Tab"
        case .backspace: "⌫"
        case .delete: "Del"
        case .insert: "Ins"
        case .f1, .f2, .f3, .f4, .f5, .f6, .f7, .f8, .f9: rawValue.uppercased()
        case .f10, .f11, .f12: rawValue.uppercased()
        case .up: "↑"
        case .down: "↓"
        case .left: "←"
        case .shiftLeft: "⇧←"
        case .right: "→"
        case .pageUp: "PgUp"
        case .pageDown: "PgDn"
        default: title
        }
    }

    enum Action: Equatable {
        case arm(UInt8)
        case key(String, UInt8)
    }

    var action: Action {
        switch self {
        case .shift: .arm(1)
        case .ctrl: .arm(2)
        case .alt: .arm(4)
        case .shiftTab: .key("Tab", 1)
        case .shiftLeft: .key("Left", 1)
        case .pageUp: .key("PageUp", 0)
        case .pageDown: .key("PageDown", 0)
        case .f1, .f2, .f3, .f4, .f5, .f6, .f7, .f8, .f9, .f10, .f11, .f12:
            .key(rawValue.uppercased(), 0)
        case .insert: .key("Insert", 0)
        default: .key(rawValue.capitalized, 0)
        }
    }
}

struct TerminalKeyPages: RawRepresentable, Equatable {
    /// The storage groups keys in threes for compatibility with earlier
    /// releases; the model is one flat, ordered list the toolbar wraps by
    /// width, the same model Android's editor edits.
    private(set) var pages: [[TerminalKey]]
    /// Twelve keys of the most common terminal traffic: the modifiers,
    /// Escape, Tab with Shift, the arrows, Return, Backspace and Delete.
    /// On a phone this wraps into two pages; iPad and landscape hold it flat.
    static let standard = Self(keys: [.ctrl, .alt, .esc, .tab, .shiftTab,
                                      .left, .up, .down, .right, .enter,
                                      .backspace, .delete])
    static let terminalStudy = Self(keys: [.ctrl, .alt, .shift, .esc, .tab, .shiftTab, .shiftLeft,
                                          .left, .up, .down, .right, .enter, .backspace, .delete])
    static var initial: Self { SessionLayout.usesTerminalDock ? .terminalStudy : .standard }
    static let hardware = Self(keys: [.esc, .left, .up, .down, .right, .enter])
    private init(pages: [[TerminalKey]]) { self.pages = pages }
    private init(keys: [TerminalKey]) { self.pages = Self.group(keys) }

    /// Groups the flat list into storage pages of at most three.
    private static func group(_ keys: [TerminalKey]) -> [[TerminalKey]] {
        stride(from: 0, to: keys.count, by: 3).map { Array(keys[$0..<min($0 + 3, keys.count)]) }
    }

    init?(rawValue: String) {
        var pages = [[TerminalKey]]()
        for encoded in rawValue.split(separator: "|", omittingEmptySubsequences: false) {
            let slots = encoded.split(separator: ",", omittingEmptySubsequences: false)
            let keys = slots.compactMap { TerminalKey(rawValue: String($0)) }
            // Pages hold one to three keys: the default's last page carries two,
            // and a value that cannot reparse would silently drop a user's set.
            guard (1...3).contains(keys.count), slots.count == keys.count else { return nil }
            pages.append(keys)
        }
        guard !pages.isEmpty else { return nil }
        self.pages = pages
    }

    /// The ordered keys the toolbar wraps to the screen's width.
    var keys: [TerminalKey] { Array(pages.joined()) }

    /// Whether another key stays inside the sixteen-key budget.
    var canAddKey: Bool { keys.count < 16 }

    var compactMenuKeys: [TerminalKey] {
        var seen: Set<TerminalKey> = [.esc]
        return keys.filter { seen.insert($0).inserted }
    }

    var rawValue: String {
        pages.map { $0.map(\.rawValue).joined(separator: ",") }.joined(separator: "|")
    }

    mutating func replace(index: Int, with key: TerminalKey) {
        var flat = keys
        guard flat.indices.contains(index) else { return }
        flat[index] = key
        pages = Self.group(flat)
    }

    mutating func append(_ key: TerminalKey) {
        guard canAddKey else { return }
        pages = Self.group(keys + [key])
    }

    /// Deletes the given positions. A deletion that would empty the list is
    /// refused: the toolbar needs at least one key to show.
    mutating func delete(at offsets: IndexSet) {
        var flat = keys
        guard flat.count > offsets.count else { return }
        for offset in offsets.sorted(by: >) where flat.indices.contains(offset) { flat.remove(at: offset) }
        pages = Self.group(flat)
    }
}
