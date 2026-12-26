// ABOUTME: Hosts one Ghostty terminal for one direct Herdr attachment.
// ABOUTME: Keeps keyboard focus, terminal geometry, and input tied to that surface.
import GhosttyTerminal
import SwiftUI
import UIKit

@MainActor
final class GhosttyPaneSurface: TerminalSurfaceOpenURLHandlingDelegate, TerminalSurfaceColorChangeDelegate,
                               TerminalSurfaceHoverLinkDelegate, TerminalSurfaceGridResizeDelegate,
                               TerminalSurfaceMouseShapeDelegate {
    @Published private(set) var reportedAppearance: TerminalAppearance?

    func terminalDidChangeColor(_ change: TerminalColorChange) {
        guard change.kind == .background else { return }
        let appearance = TerminalAppearance(background: change.color)
        if appearance != reportedAppearance { reportedAppearance = appearance }
    }

    // Each attachment owns a separate terminal grid. The font and Metal runtime are shared.
    static let controller = TerminalController(theme: (TerminalAppearance(rawValue:
        UserDefaults.standard.string(forKey: TerminalAppearance.preference) ?? "") ?? .dark).theme) { config in
        config.withWindowPaddingX(0)
        config.withWindowPaddingY(0)
        config.withCustom("clipboard-read", "deny")
        config.withCustom("clipboard-write", "deny")
        config.withCustom("desktop-notifications", "false")
        config.withCustom("image-storage-limit", "0")
        // Only explicit links supply a target. A printed URL still gets the link pointer.
        config.withCustom("link-previews", "osc8")
    }

    private static let keys: [String: GhosttyTerminal.TerminalKey] = [
        "Esc": .escape, "Escape": .escape, "Tab": .tab, "Enter": .enter, "Backspace": .backspace,
        "Delete": .delete, "Up": .arrowUp, "Down": .arrowDown, "Left": .arrowLeft, "Right": .arrowRight,
        "Home": .home, "End": .end, "PageUp": .pageUp, "PageDown": .pageDown, "Insert": .insert,
        "F1": .f1, "F2": .f2, "F3": .f3, "F4": .f4, "F5": .f5, "F6": .f6, "F7": .f7,
        "F8": .f8, "F9": .f9, "F10": .f10, "F11": .f11, "F12": .f12,
    ]

    private let textSize: Int
    private let session: InMemoryTerminalSession
    private let write: @Sendable (Data) -> Bool
    private weak var nativeView: PhoneGhosttyView?
    private var hoverLink: String?
    private var linkPointer = false
    private var grid: TerminalGridMetrics?

    func terminalDidResize(_ size: TerminalGridMetrics) {
        grid = size
    }

    init(write: @escaping @Sendable (Data) -> Bool, resize: @escaping @Sendable (Viewport) -> Void,
         textSize: Int? = nil) {
        self.write = write
        self.textSize = textSize ?? TerminalPreferences.defaultTextSize
        session = InMemoryTerminalSession(write: { _ = write($0) }, resize: { grid in
            guard grid.columns > 0, grid.rows > 0 else { return }
            resize(Viewport(columns: grid.columns, rows: grid.rows,
                            cellWidth: grid.cellWidthPixels, cellHeight: grid.cellHeightPixels))
        })
    }

    fileprivate func attach(to view: PhoneGhosttyView) {
        nativeView = view
        view.readScreen = { [weak self] in self?.visibleText }
        view.isAccessibilityElement = true
        view.accessibilityLabel = "Terminal display"
        view.accessibilityIdentifier = "terminal.ghostty"
        view.delegate = self
        view.installLinkTap()
        view.configuration = TerminalSurfaceOptions(backend: .inMemory(session), fontSize: Float(textSize))
        view.controller = Self.controller
        view.inputAccessoryItems = []
    }

    func terminalShouldHandleOpenURL(_ url: String, kind: TerminalOpenURLKind) -> Bool {
        // Consume even refused requests. Ghostty must never fall through to its own opener.
        if let destination = Self.webURL(url) { nativeView?.confirmLink(destination) }
        return true
    }

    private static let maxAddressBytes = 4096

    static func webURL(_ text: String) -> URL? {
        guard text.utf8.count <= maxAddressBytes, text.utf8.allSatisfy({ (33...126).contains($0) }),
              let url = URL(string: text, encodingInvalidCharacters: false),
              let scheme = url.scheme?.lowercased(), scheme == "https" || scheme == "http",
              let host = url.host, !host.isEmpty, url.user == nil, url.password == nil,
              (0...65535).contains(url.port ?? 0) else { return nil }
        return url
    }

    func terminalDidUpdateHoverLink(_ url: String?) {
        hoverLink = url
    }

    func terminalDidChangeMouseShape(_ shape: TerminalMouseShape) {
        linkPointer = shape == .pointer
    }

    func webLink(at point: CGPoint) -> URL? {
        guard let nativeView, !nativeView.hasTerminalSelection, let surface = nativeView.surface else { return nil }
        // Shift selects local link handling when a terminal program tracks the mouse.
        let flags: TerminalInputModifiers = surface.isMouseCaptured ? [.super_, .shift] : [.super_]
        func inspect(_ point: CGPoint) -> (explicit: String?, detected: Bool) {
            hoverLink = nil
            linkPointer = false
            surface.sendMousePos(x: point.x, y: point.y, modifiers: flags)
            defer { surface.sendMousePos(x: -1, y: -1) }
            return (hoverLink, linkPointer)
        }
        let hit = inspect(point)
        if let explicit = hit.explicit { return Self.webURL(explicit) }
        guard let grid, let cell = nativeView.viewportCell(at: point), let text = visibleText else { return nil }
        let scale = nativeView.window?.screen.nativeScale ?? nativeView.traitCollection.displayScale
        let rows = text.split(separator: "\n", omittingEmptySubsequences: false)
        guard rows.indices.contains(cell.row) else { return nil }
        let wrapped = Self.wrappedLink(rows: rows, columns: Int(grid.columns), row: cell.row, column: cell.column) { row, column in
            if row == cell.row { return hit }
            return inspect(CGPoint(x: (CGFloat(column) + 0.5) * CGFloat(grid.cellWidthPixels) / scale,
                                   y: (CGFloat(row) + 0.5) * CGFloat(grid.cellHeightPixels) / scale))
        }
        if let wrapped { return wrapped }
        guard hit.detected else { return nil }
        let line = rows[cell.row]
        for match in line.matches(of: #/\bhttps?://[^\s<>"']+/#.ignoresCase()) {
            let offset = Self.linkColumn(after: line[..<match.range.lowerBound])
            let address = Self.trimAddress(String(match.output))
            if (offset..<(offset + address.count)).contains(cell.column) { return Self.webURL(address) }
        }
        return nil
    }

    // Ghostty reports cells. Only the prefix can contain wide graphemes because webURL requires ASCII.
    private static func linkColumn(after prefix: Substring) -> Int {
        prefix.reduce(0) { column, character in
            if character.isASCII { return column + 1 }
            // Ghostty uses the first scalar's width unless an emoji presentation selector overrides it.
            let scalars = character.unicodeScalars
            if scalars.first?.properties.isEmoji == true {
                if scalars.contains("\u{FE0F}") { return column + 2 }
                if scalars.contains("\u{FE0E}") { return column + 1 }
            }
            let wide = String(character).range(of: #"^[\p{ea=W}\p{ea=F}]"#, options: .regularExpression)
            return column + (wide == nil ? 1 : 2)
        }
    }

    private static func trimAddress(_ text: String) -> String {
        var address = text
        while let end = address.last, ".,;:!?".contains(end) { address.removeLast() }
        if address.last == ")", address.filter({ $0 == ")" }).count > address.filter({ $0 == "(" }).count {
            address.removeLast()
        }
        return address
    }

    static func selectedWebURL(_ selection: String) -> URL? {
        let text = selection.trimmingCharacters(in: .whitespacesAndNewlines)
        // Bound the raw selection before splitting. The joined URL still has the normal byte limit.
        guard text.utf8.count <= maxAddressBytes * 2 else { return nil }
        let lines = text.split(omittingEmptySubsequences: false) { $0 == "\n" || $0 == "\r\n" }
        guard let first = lines.first, let origin = webURL(String(first)) else { return nil }
        guard lines.count > 1 else { return origin }
        for (previous, part) in zip(lines, lines.dropFirst()) {
            guard isContinuation(part, after: previous) else { return nil }
        }
        return continuedURL(lines.joined(), origin: origin)
    }

    private static func continuedURL(_ address: String, origin: URL) -> URL? {
        guard let url = webURL(address), url.host == origin.host, url.port == origin.port else { return nil }
        return url
    }

    private static func isContinuation(_ part: Substring, after line: Substring, detected: Bool = false) -> Bool {
        guard !part.isEmpty, !part.hasPrefix("//"), !part.contains("://"),
              part.utf8.allSatisfy({ (33...126).contains($0) }) else { return false }
        // A bare key=value on its own line can be terminal status output.
        return detected || part.contains(where: "/?#&".contains) || part.hasPrefix("=")
            || continuesQuery(line, with: part)
    }

    private static func continuesQuery(_ line: Substring, with part: Substring) -> Bool {
        if line.hasSuffix("?") || line.hasSuffix("&") { return part.contains("=") }
        return line.hasSuffix("=") && (line.contains("?") || line.contains("&")) && !part.isEmpty
    }

    private static func linkToken(_ line: Substring) -> Substring {
        line.prefix { !$0.isWhitespace && !"<>\"'".contains($0) }
    }

    // A TUI can wrap inside a column narrower than the terminal. A bare path on
    // the next line could be unrelated, so require query syntax at an early break.
    static func canWrap(_ line: Substring, into next: Substring, columns: Int) -> Bool {
        let token = linkToken(next)
        guard let first = token.first else { return false }
        if line.count == columns { return true }
        guard line.count < columns else { return false }
        if continuesQuery(line, with: token) { return true }
        return "/?&".contains(first) && (first == "&" || token.contains("?")) && token.contains("=")
    }

    // Programs that paint rows separately lose Ghostty's soft-wrap marker.
    static func wrappedLink(rows: [Substring], columns: Int, row: Int, column: Int,
                            inspect: ((Int, Int) -> (explicit: String?, detected: Bool))? = nil) -> URL? {
        guard rows.indices.contains(row), (0..<columns).contains(column) else { return nil }
        var start = row
        var distance = 0
        while start > 0, !rows[start].contains("://"),
              !rows[start - 1].hasSuffix(" "), canWrap(rows[start - 1], into: rows[start], columns: columns) {
            start -= 1
            distance += rows[start].utf8.count
            if distance > maxAddressBytes { return nil }
        }
        let line = rows[start]
        guard line.count <= columns, line.utf8.allSatisfy({ $0 < 128 }),
              let match = line.range(of: #"\bhttps?://[^\s<>"']+$"#, options: [.regularExpression, .caseInsensitive])
        else { return nil }
        let first = String(line[match])
        let offset = line.count - first.count
        let index = distance + column - offset
        guard index >= 0, column < rows[row].count, let prefix = webURL(first) else { return nil }
        // Snapshot cells contain only printed text. Live panes must also match Ghostty's link hit.
        if let origin = inspect?(start, offset), origin.explicit != nil || !origin.detected { return nil }
        var address = first
        var last = start
        while last + 1 < rows.count, canWrap(rows[last], into: rows[last + 1], columns: columns) {
            let next = rows[last + 1]
            let part = linkToken(next)
            guard !part.isEmpty else { break }
            let continuation = inspect?(last + 1, 0)
            guard continuation?.explicit == nil,
                  isContinuation(part, after: rows[last], detected: continuation?.detected == true || part.count == columns) else { break }
            guard address.utf8.count + part.utf8.count <= maxAddressBytes else { return nil }
            last += 1
            address += part
            if part.count != next.count { break }
        }
        address = trimAddress(address)
        guard last > start, row <= last, index < address.count else { return nil }
        return continuedURL(address, origin: prefix)
    }

    var visibleText: String? { session.readViewportText() }

    func holdKeyboard(using handoff: PaneKeyboardHandoff) -> Bool {
        guard let nativeView else { return false }
        return handoff.hold(from: nativeView)
    }

    func receive(_ data: Data, whenParsed: (@MainActor @Sendable () -> Void)? = nil) {
        if let whenParsed {
            // A fresh native view can still be mounting. Ghostty drains buffered bytes after it attaches.
            session.setOutputBacklogHandler(highWater: 1, lowWater: 0) { [weak self] waiting in
                guard !waiting else { return }
                Task { @MainActor in
                    guard let self else { return }
                    self.session.setOutputBacklogHandler(highWater: 1, lowWater: 0, nil)
                    whenParsed()
                }
            }
        }
        session.receive(data)
    }

    @discardableResult
    func sendKey(_ key: String, modifiers: UInt8) -> Bool {
        let flags = TerminalInputModifiers(rawValue: UInt32(modifiers & 7))
        guard let nativeView else { return false }
        if let physical = Self.keys[key] { return nativeView.sendKey(physical, modifiers: flags) }
        guard key.count == 1, let character = key.first,
              let press = TerminalKeyPress(typing: character, modifiers: flags) else { return false }
        return nativeView.sendKey(press)
    }

    @discardableResult
    func paste(_ text: String, pressReturn: Bool = false) -> Bool {
        // Herdr direct attach enables bracketed paste in terminal_setup before accepting input.
        // One PTY write keeps Return with its draft and reports the actual queue result.
        let overhead = 12 + (pressReturn ? 1 : 0)
        guard !text.isEmpty, text.utf8.count <= 64 * 1024 - overhead,
              text.unicodeScalars.allSatisfy({ scalar in
                  let code = scalar.value
                  return code == 9 || code == 10 || code == 13 || (code >= 32 && !(127...159).contains(code))
              }) else { return false }
        var bytes = Data("\u{1b}[200~".utf8)
        bytes.append(contentsOf: text.utf8)
        bytes.append(contentsOf: "\u{1b}[201~".utf8)
        if pressReturn { bytes.append(13) }
        return write(bytes)
    }
}

final class PhoneGhosttyView: UITerminalView {
    let agentSwipe = AgentListSwipe()
    var readScreen: (() -> String?)?
    var shiftArmed = false
    var updatingModifiers = false
    var keyboardTapped: (() -> Void)?
    var keyboardDismissed: (() -> Void)?
    private let linkTap = UITapGestureRecognizer()
    private var tappedLink: URL?
    let links = TerminalLinkMenu()

    var hasTerminalSelection: Bool {
        canPerformAction(#selector(UIResponderStandardEditActions.copy(_:)), withSender: nil)
    }

    fileprivate func installLinkTap() {
        linkTap.allowedTouchTypes = [NSNumber(value: UITouch.TouchType.direct.rawValue)]
        linkTap.delegate = self
        linkTap.addTarget(self, action: #selector(handleLinkTap))
        // Give word selection priority. Only a confirmed hit takes the single tap
        // away from Ghostty's keyboard toggle and terminal mouse click.
        for case let tap as UITapGestureRecognizer in gestureRecognizers ?? [] {
            if tap.numberOfTapsRequired == 1 { tap.require(toFail: linkTap) }
            if tap.numberOfTapsRequired == 2 { linkTap.require(toFail: tap) }
        }
        addGestureRecognizer(linkTap)
    }

    override func gestureRecognizerShouldBegin(_ gesture: UIGestureRecognizer) -> Bool {
        guard gesture === linkTap else { return super.gestureRecognizerShouldBegin(gesture) }
        guard !accessibilityElementsHidden, let pane = delegate as? GhosttyPaneSurface else { return false }
        tappedLink = pane.webLink(at: gesture.location(in: self))
        return tappedLink != nil
    }

    @objc private func handleLinkTap() {
        if let tappedLink { confirmLink(tappedLink) }
        tappedLink = nil
    }

    override func touchSelectionMenuItems(for context: TerminalTouchSelectionMenuContext) -> [UIMenuElement] {
        links.items(super.touchSelectionMenuItems(for: context), url: GhosttyPaneSurface.selectedWebURL(context.selectedText), in: self)
    }

    fileprivate func confirmLink(_ url: URL) {
        links.confirm(url, from: self)
    }

    fileprivate func dismissLink() {
        links.dismiss()
        tappedLink = nil
    }

    var wantsKeyboard = false {
        didSet { if wantsKeyboard != oldValue { updateKeyboard() } }
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        if window != nil { updateKeyboard() }
    }

    private func updateKeyboard() {
        DispatchQueue.main.async { [weak self] in
            guard let self, window != nil else { return }
            if wantsKeyboard && !isFirstResponder { becomeFirstResponder() }
            if !wantsKeyboard && isFirstResponder { _ = resignFirstResponder() }
        }
    }

    override func resignFirstResponder() -> Bool {
        // A dictation session cannot outlive first responder, and UIKit does
        // not promise a result callback when it ends this way.
        isDictating = false
        let result = super.resignFirstResponder()
        if result && wantsKeyboard {
            DispatchQueue.main.async { [weak self] in
                guard let self, window != nil, !isFirstResponder, wantsKeyboard else { return }
                keyboardDismissed?()
            }
        }
        return result
    }
    var didSpendShift: (() -> Void)?

    override var accessibilityValue: String? {
        get { readScreen?() ?? super.accessibilityValue }
        set { super.accessibilityValue = newValue }
    }

    override func toggleSoftwareKeyboard() {
        if let keyboardTapped { keyboardTapped() }
        else { super.toggleSoftwareKeyboard() }
    }

    var modifierFlags: UInt8 {
        (shiftArmed ? 1 : 0) | (stickyActivation(for: .ctrl) == .inactive ? 0 : 2)
            | (stickyActivation(for: .alt) == .inactive ? 0 : 4)
    }

    func setModifiers(_ flags: UInt8) {
        guard flags != modifierFlags else { return }
        updatingModifiers = true
        defer { updatingModifiers = false }
        resetStickyModifiers()
        shiftArmed = flags & 1 != 0
        if flags & 2 != 0 { toggleStickyModifier(.ctrl) }
        if flags & 4 != 0 { toggleStickyModifier(.alt) }
    }

    override func insertText(_ text: String) {
        guard shiftArmed, markedTextRange == nil, text.count == 1, let char = text.first,
              let key = TerminalKeyPress(typing: char, modifiers: [.shift]) else {
            super.insertText(text)
            return
        }
        shiftArmed = false
        _ = sendKey(key)
        didSpendShift?()
    }

    /// True while UIKit is dictating into this pane.
    private(set) var isDictating = false

    private lazy var dictationGate = DictationInputGate(view: self)

    override var inputDelegate: (any UITextInputDelegate)? {
        get { dictationGate.isForwarding ? dictationGate : nil }
        set { dictationGate.install(newValue) }
    }

    // libghostty notifies its input delegate around every insert and reloads the
    // input views when the grid changes. Dictation reads both as an outside
    // change and stops listening, so hold them back until it is over.
    override func reloadInputViews() {
        guard !isDictating else { return }
        super.reloadInputViews()
    }

    @objc var insertDictationResultPlaceholder: Any {
        isDictating = true
        return NSObject()
    }

    @objc func frame(forDictationResultPlaceholder placeholder: Any) -> CGRect {
        // UIKit draws its listening placeholder over the cell the caret sits in.
        caretRect(for: selectedTextRange?.start ?? beginningOfDocument)
    }

    @objc func removeDictationResultPlaceholder(_ placeholder: Any, willInsertResult: Bool) {
        // A pending result keeps its own write quiet instead, and a failed
        // recognition ends the session here.
        isDictating = false
    }

    @objc func insertDictationResult(_ dictationResult: [UIDictationPhrase]) {
        let text = PhoneGhosttyView.dictatedText(dictationResult)
        guard !text.isEmpty else { return }
        // UIKit often removes its placeholder before the last phrase arrives, so
        // keep the gate closed for the write itself. A dictated phrase is not a
        // typed key: it never spends an armed shift.
        let wasDictating = isDictating
        isDictating = true
        super.insertText(text)
        isDictating = wasDictating
    }

    @objc func dictationRecordingDidEnd() {
        isDictating = false
    }

    @objc func dictationRecognitionFailed() {
        isDictating = false
    }

    /// The words UIKit recognized, in the order they were spoken.
    static func dictatedText(_ phrases: [UIDictationPhrase]) -> String {
        phrases.map(\.text).joined()
    }
}

@MainActor
final class DictationInputGate: NSObject, UITextInputDelegate {
    // UIKit keeps its own delegate alive; the view keeps this gate alive.
    private weak var target: (any UITextInputDelegate)?
    private weak var view: PhoneGhosttyView?

    init(view: PhoneGhosttyView) {
        self.view = view
        super.init()
    }

    /// True once UIKit has installed a delegate to forward to.
    var isForwarding: Bool { target != nil }

    func install(_ delegate: (any UITextInputDelegate)?) {
        target = delegate
    }

    func selectionWillChange(_ textInput: (any UITextInput)?) { forward { $0.selectionWillChange(textInput) } }

    func selectionDidChange(_ textInput: (any UITextInput)?) { forward { $0.selectionDidChange(textInput) } }

    @available(iOS 18.4, *)
    func conversationContext(_ context: UIConversationContext?, didChange textInput: (any UITextInput)?) {
        forward { $0.conversationContext(context, didChange: textInput) }
    }

    func textWillChange(_ textInput: (any UITextInput)?) { forward { $0.textWillChange(textInput) } }

    func textDidChange(_ textInput: (any UITextInput)?) { forward { $0.textDidChange(textInput) } }

    private func forward(_ notify: (any UITextInputDelegate) -> Void) {
        guard let view, !view.isDictating, let delegate = target else { return }
        notify(delegate)
    }
}

struct GhosttyPaneView: UIViewRepresentable {
    let surface: GhosttyPaneSurface
    @Binding var keyboard: Bool
    @Binding var modifiers: UInt8
    var openAgents: (() -> Void)? = nil
    var browserDrag: ((CGFloat) -> Void)?
    var covered = false

    func makeUIView(context: Context) -> PhoneGhosttyView {
        let view = PhoneGhosttyView(frame: .zero)
        view.agentSwipe.canStart = { [weak view] in view?.hasTerminalSelection == false }
        view.addGestureRecognizer(view.agentSwipe)
        surface.attach(to: view)
        return view
    }

    func updateUIView(_ view: PhoneGhosttyView, context: Context) {
        if covered { view.dismissLink() }
        view.isAccessibilityElement = !covered
        view.accessibilityElementsHidden = covered
        view.agentSwipe.openAgents = openAgents
        view.agentSwipe.dragChanged = browserDrag
        view.keyboardTapped = { keyboard.toggle() }
        view.keyboardDismissed = { keyboard = false }
        view.wantsKeyboard = keyboard
        view.didSpendShift = { [weak view] in modifiers = view?.modifierFlags ?? 0 }
        view.setStickyModifierChangeHandler { [weak view] in
            guard let view, !view.updatingModifiers, modifiers != view.modifierFlags else { return }
            modifiers = view.modifierFlags
        }
        view.setModifiers(modifiers)
    }

    static func dismantleUIView(_ view: PhoneGhosttyView, coordinator: ()) {
        view.dismissLink()
        view.agentSwipe.openAgents = nil
        view.agentSwipe.dragChanged = nil
        view.keyboardTapped = nil
        view.keyboardDismissed = nil
        view.didSpendShift = nil
        view.setStickyModifierChangeHandler(nil)
        view.wantsKeyboard = false
        view.setSurfaceVisible(false)
    }
}
