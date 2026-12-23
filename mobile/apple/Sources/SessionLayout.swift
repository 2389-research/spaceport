// ABOUTME: Fits the agent sidebar and keyboard controls to the usable session width.
// ABOUTME: Reserves enough space for terminal input as the window changes size.
import SwiftUI

enum SessionLayout {
    enum Sidebar: Equatable {
        case full(CGFloat), rail, hidden
        func transitionAnimation(reduceMotion: Bool) -> Animation? {
            guard self != .hidden, !reduceMotion else { return nil }
            return .smooth(duration: 0.28)
        }

        var width: CGFloat {
            switch self {
            case let .full(width): width
            case .rail: 64
            case .hidden: 0
            }
        }
    }

    enum KeyRow {
        /// Every key fits at its full 44-point target.
        case flat
        /// Every key fits once the keycaps shrink to 36 points.
        case shrunk
        /// A swipeable pager shows one page of keys at a time.
        case paged
        /// Escape plus the overflow menu: the row's last resort.
        case compact
    }
    enum BrowserPlacement { case compact, sidebar }
    static let composerWidth: CGFloat = 360

    static func sidebarWidth(in width: CGFloat, regular: Bool) -> CGFloat? {
        guard regular, width >= 620 else { return nil }
        return min(280, max(248, width * 0.30))
    }

    static func homeBrowser(width: CGFloat, regular: Bool, ready: Bool, browser: GoToBrowserState,
                            sidebarRequest: GoToSheet.Jump? = nil) -> BrowserPlacement? {
        guard ready, width > 0, browser.sheetRequest == nil, sidebarRequest == nil,
              browser.sheetIssue == nil else { return nil }
        return sidebarWidth(in: width, regular: regular) == nil ? .compact : .sidebar
    }

    static func sidebar(width: CGFloat, regular: Bool, keyboard: Bool, composing: Bool, userCollapsed: Bool) -> Sidebar {
        guard !composing, let full = sidebarWidth(in: width, regular: regular) else { return .hidden }
        return keyboard || userCollapsed ? .rail : .full(full)
    }

    static func keyRow(width: CGFloat, keyCount: Int, hardwareKeyboard: Bool = false) -> KeyRow {
        // The toggle, horizontal padding and gap take 68 points; trail buttons
        // were already subtracted by the caller. Keycaps shrink before the row
        // pages, so a phone keeps every key visible until shrinking cannot fit.
        let available = width - 68
        if CGFloat(keyCount) * 44 <= available { return .flat }
        if !hardwareKeyboard, CGFloat(keyCount) * 36 <= available { return .shrunk }
        if available >= pagerWidth { return .paged }
        return .compact
    }

    /// The smallest useful pager: three shrunk keys, gaps and padding.
    static let pagerWidth: CGFloat = 116

    /// The hardware strip keeps full-size keys even when it pages.
    /// The caller has already reserved the history buttons.
    static func keysPerPage(width: CGFloat, hardwareKeyboard: Bool = false) -> Int {
        max(1, Int((width - 68 - 8) / (hardwareKeyboard ? 44 : 36)))
    }

    /// Whether a hardware keyboard is attached. A connected keyboard proves it
    /// outright, and is the only signal available when a session opens with the
    /// keyboard already attached, since the software keyboard never rises and
    /// iOS posts no frame change. Otherwise read the frame UIKit reports: a
    /// software keyboard stands taller than 100 points, while a hardware
    /// keyboard leaves only its thin accessory bar, so a height between 1 and
    /// 100 is the bar's word alone. A hidden keyboard reports a zero frame and
    /// proves nothing either way.
    static func isHardwareKeyboard(frameHeight: CGFloat, coalesced: Bool) -> Bool {
        if coalesced { return true }
        return frameHeight > 1 && frameHeight < 100
    }
}

// Herdr sequences order simultaneous arrivals. A first snapshot establishes a baseline.
struct WaitingInterrupt {
    private var boot: String?
    private var previous: [String: UInt64] = [:]
    private(set) var pane: String?

    mutating func update(boot: String, waiting: [String: UInt64], focused: String?, typing: Bool) {
        defer { self.boot = boot; previous = waiting }
        guard self.boot == boot, typing else { pane = nil; return }
        if let pane, pane == focused || waiting[pane] == nil { self.pane = nil }
        let arrivals = waiting.filter { $0.key != focused && previous[$0.key] == nil }
        if let latest = arrivals.max(by: { ($0.value, $0.key) < ($1.value, $1.key) }) {
            pane = latest.key
        }
    }

    mutating func dismiss() { pane = nil }
}
