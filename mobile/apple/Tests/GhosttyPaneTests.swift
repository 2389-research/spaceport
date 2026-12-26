// ABOUTME: Exercises the embedded terminal with a live Metal surface and byte transport.
// ABOUTME: Checks that remote clipboard control sequences leave the device pasteboard alone.
import SwiftUI
import XCTest
@testable import SpaceportMobile

@MainActor
final class GhosttyPaneTests: XCTestCase {
    private func terminal(in view: UIView) -> PhoneGhosttyView? {
        if let native = view as? PhoneGhosttyView { return native }
        return view.subviews.lazy.compactMap { self.terminal(in: $0) }.first
    }

    func testSelectingAHardWrappedAddressConfirmsTheWholeSelection() throws {
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let window = UIWindow(windowScene: scene)
        let host = UIViewController()
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        let view = PhoneGhosttyView(frame: host.view.bounds)
        host.view.addSubview(view)
        let first = "https://example.org/aaaaaaaaaaaaa"
        func open(_ text: String) -> UIAction? {
            let items = view.touchSelectionMenuItems(for: .init(sourcePoint: .zero, selectedText: text))
            return items.first { $0.title == "Open Link" } as? UIAction
        }
        for suffix in ["Done", "status=ok", " /docs?section=3", "/docs more", "https://other.test", "file:///tmp/docs",
                       "\n/docs", "//other.test/docs?section=3", "/docs\nDone", "/docs\nhttps://other.test"] {
            XCTAssertNil(open(first + "\n" + suffix), suffix)
        }
        XCTAssertNil(open("https://example.org\n.evil.test/path"))
        XCTAssertNil(open("https://example.org\n:8080/path"))
        XCTAssertNotNil(open(first + "\n/last"))
        XCTAssertNotNil(open(first + "\n/docs?section=3\n&page=2"))
        XCTAssertNotNil(open(first + "?\nsection=3"))
        XCTAssertNotNil(open(first + "?section=\n3"))
        let action = try XCTUnwrap(open(first + "\r\n/docs?section=3"))
        UIButton(primaryAction: action).sendActions(for: .touchUpInside)
        let dialog = try XCTUnwrap(host.presentedViewController as? UIAlertController)
        XCTAssertEqual(dialog.message, first + "/docs?section=3")
    }

    func testTapAcrossAnEarlyLineBreakRequiresAWebContinuation() {
        let first = "https://example.org/aaaaaaaaaaaaa"
        func link(_ suffix: String, row: Int, column: Int) -> String? {
            let rows = [first[...], suffix[...]]
            return GhosttyPaneSurface.wrappedLink(rows: rows, columns: 40, row: row, column: column) { line, _ in
                (nil, line == 0)
            }?.absoluteString
        }
        let path = "/docs?section=3"
        let query = [first + "?", "section=3"].map { $0[...] }
        let resolved = GhosttyPaneSurface.wrappedLink(rows: query, columns: 40, row: 1, column: 1) { row, _ in
            (nil, row == 0)
        }
        XCTAssertEqual(resolved?.absoluteString, first + "?section=3")
        XCTAssertEqual(link(path, row: 0, column: 0), first + path)
        XCTAssertEqual(link(path, row: 1, column: path.count - 1), first + path)
        XCTAssertNil(link(path, row: 0, column: first.count))
        XCTAssertNil(link(path, row: 1, column: path.count))
        for delimiter in "<>\"'" {
            XCTAssertNil(link("/tmp/log\(delimiter)status?x=1", row: 0, column: 1))
            XCTAssertEqual(link(path + String(delimiter), row: 1, column: 1), first + path)
        }
        for suffix in ["Done", "//other.test/docs?section=3", "/tmp/log", " /docs?section=3", "https://other.test/path?q=1", "status=ok"] {
            XCTAssertNil(link(suffix, row: 0, column: 1))
            XCTAssertNil(link(suffix, row: 1, column: 1))
        }
    }

    func testSelectionOffersOpenLinkBesideCopyOnlyForOneWebAddress() throws {
        let view = PhoneGhosttyView(frame: .zero)
        let system = UIMenu(title: "System", children: [])
        func items(_ selection: String) -> [UIMenuElement] {
            view.touchSelectionMenuItems(for: .init(sourcePoint: .zero, selectedText: selection, systemMenuItems: [system]))
        }
        let ordinary = items("ordinary text").map(\.title)
        XCTAssertEqual(ordinary.first, "Copy")
        XCTAssertEqual(ordinary.last, "System")
        for text in ["https://example.org/docs", "  http://localhost:3000/a?q=x#top  ", "HTTPS://example.org"] {
            XCTAssertEqual(items(text).map(\.title), ["Copy", "Open Link"] + ordinary.dropFirst(), text)
        }
        for text in ["", "example.org", "file:///tmp/a", "javascript:alert(1)", "https://user@example.org",
                     "see https://example.org", "https://a.test\nhttps://b.test", "https://a.test https://b.test",
                     "https://example.org/" + String(repeating: "x", count: 4096)] {
            XCTAssertEqual(items(text).map(\.title), ordinary)
        }
        XCTAssertFalse(view.touchMenuItems(for: .init(sourcePoint: .zero)).contains { $0.title == "Open Link" })
    }

    func testSelectionConfirmsTheCapturedAddressAndIgnoresCoveredPanes() throws {
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let window = UIWindow(windowScene: scene)
        let host = UIViewController()
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        let view = PhoneGhosttyView(frame: host.view.bounds)
        host.view.addSubview(view)
        let address = "https://example.org/path?q=a%20b#top"
        let menu = view.touchSelectionMenuItems(for: .init(sourcePoint: .zero, selectedText: "  " + address + " "))
        let action = try XCTUnwrap(menu.first { $0.title == "Open Link" } as? UIAction)
        let button = UIButton(primaryAction: action)
        view.accessibilityElementsHidden = true
        button.sendActions(for: .touchUpInside)
        XCTAssertNil(host.presentedViewController)
        view.accessibilityElementsHidden = false
        button.sendActions(for: .touchUpInside)
        let alert = try XCTUnwrap(host.presentedViewController as? UIAlertController)
        XCTAssertEqual(alert.message, address)
        XCTAssertEqual(alert.actions.compactMap(\.title), ["Cancel", "Open"])
    }

    func testWrappedLinkStaysInsideThePrintedAddress() {
        let first = "https://example.org/12345678901234567890"
        func link(_ text: String, row: Int = 1, column: Int = 0, width: Int = 40) -> String? {
            let rows = text.split(separator: "\n", omittingEmptySubsequences: false)
            return GhosttyPaneSurface.wrappedLink(rows: rows, columns: width, row: row, column: column) { line, _ in
                (nil, line == 0)
            }?.absoluteString
        }
        XCTAssertEqual(link("\(first)\n/last. more"), first + "/last")
        XCTAssertNil(link("\(first)\n/last. more", column: 5))
        XCTAssertNil(link("\(first)\n/last. more", column: 7))
        XCTAssertNil(link("\(first.dropLast())\n/last"))
        XCTAssertNil(link("\(first)\n /last"))
        XCTAssertNil(link("\(first)\nhttps://other.example/"))
        XCTAssertNil(link("https://example.org/\nDone", row: 0, width: 20))
        for unrelated in ["Next line", "$ ls", "Error: timed out", "Done"] {
            XCTAssertNil(link("\(first)\n\(unrelated)", row: 0))
            XCTAssertNil(link("\(first)\n\(unrelated)"))
        }
        XCTAssertNil(link("\(first)\nfile:///tmp/test"))
        let middle = String(repeating: "x", count: first.count)
        XCTAssertEqual(link("\(first)\n\(middle)\n/last", row: 2), first + middle + "/last")
        XCTAssertNil(link(first + String(repeating: "\n" + middle, count: 102)))
    }

    func testPrintedAddressesResolveAtTheirTerminalColumnsAndAcrossRows() async throws {
        let (widths, changes) = AsyncStream.makeStream(of: Int.self)
        defer { changes.finish() }
        let surface = GhosttyPaneSurface(write: { _ in true }, resize: { changes.yield(Int($0.columns)) })
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let pane = GhosttyPaneView(surface: surface, keyboard: .constant(false), modifiers: .constant(0))
        let host = UIHostingController(rootView: pane.frame(minWidth: 390))
        let window = UIWindow(windowScene: scene)
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        host.view.layoutIfNeeded()
        let view = try XCTUnwrap(terminal(in: host.view))
        let edge = try XCTUnwrap(view.viewportCell(at: CGPoint(x: view.bounds.maxX, y: 6)))
        // The view lays out before Ghostty's parser leaves its initial grid.
        let ready = expectation(description: "The parser has the visible width")
        let resize = Task {
            for await width in widths where width == edge.column + 1 {
                ready.fulfill()
                return
            }
        }
        defer { resize.cancel() }
        await fulfillment(of: [ready], timeout: 5)
        try await checkPrintedLinkColumns(in: view, surface: surface)
        let first = "https://example.org/".padding(toLength: edge.column + 1, withPad: "1234567890", startingAt: 0)
        let second = "/last"
        let start = CGPoint(x: 8, y: 6)
        let end = CGPoint(x: 8, y: 27)
        XCTAssertEqual(view.viewportCell(at: end)?.row, 1)
        for separator in ["", "\r\n"] {
            let parsed = expectation(description: "Address reached the visible grid")
            surface.receive(Data("\u{1b}[2J\u{1b}[H\(first)\(separator)\(second)".utf8)) { parsed.fulfill() }
            await fulfillment(of: [parsed], timeout: 5)
            XCTAssertEqual(surface.webLink(at: start)?.absoluteString, first + second, separator.debugDescription)
            XCTAssertEqual(surface.webLink(at: end)?.absoluteString, first + second, separator.debugDescription)
            XCTAssertNil(surface.webLink(at: CGPoint(x: 120, y: 27)))
        }
        // The TUI can wrap at a narrower width than the current terminal.
        let narrow = "https://example.org/aaaaaaaaaaaaa"
        let query = "/docs?section=3"
        let printed = expectation(description: "Early hard line break reached the grid")
        surface.receive(Data("\u{1b}[2J\u{1b}[H\(narrow)\r\n\(query)".utf8)) { printed.fulfill() }
        await fulfillment(of: [printed], timeout: 5)
        for point in [start, end] {
            XCTAssertEqual(surface.webLink(at: point)?.absoluteString, narrow + query)
        }
        for separator in ["", "\r\n"] {
            let parsed = expectation(description: "Word at the start of the next row")
            let base = String(first.dropLast()) + "/"
            surface.receive(Data("\u{1b}[2J\u{1b}[H\(base)\(separator)Done".utf8)) { parsed.fulfill() }
            await fulfillment(of: [parsed], timeout: 5)
            XCTAssertEqual(surface.webLink(at: start)?.absoluteString, separator.isEmpty ? base + "Done" : base)
            XCTAssertEqual(surface.webLink(at: end)?.absoluteString, separator.isEmpty ? base + "Done" : nil)
        }
        for target in [first, "https://example.org/actual", "file:///tmp/test"] {
            let parsed = expectation(description: "Explicit link reached the visible grid")
            let label = "\u{1b}]8;;\(target)\u{7}\(first)\u{1b}]8;;\u{7}"
            surface.receive(Data("\u{1b}[2J\u{1b}[H\(label)\r\n\(second)".utf8)) { parsed.fulfill() }
            await fulfillment(of: [parsed], timeout: 5)
            XCTAssertEqual(surface.webLink(at: start), GhosttyPaneSurface.webURL(target))
            XCTAssertNil(surface.webLink(at: end))

            let next = expectation(description: "Separate link on the second row")
            let separate = "\u{1b}]8;;\(target)\u{7}\(second)\u{1b}]8;;\u{7}"
            surface.receive(Data("\u{1b}[2J\u{1b}[H\(first)\r\n\(separate)".utf8)) { next.fulfill() }
            await fulfillment(of: [next], timeout: 5)
            XCTAssertEqual(surface.webLink(at: start)?.absoluteString, first)
            XCTAssertEqual(surface.webLink(at: end), GhosttyPaneSurface.webURL(target))
        }
    }

    func testOnlyTheVisibleTerminalPresentsALateLinkFailure() throws {
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let window = UIWindow(windowScene: scene)
        let host = UIViewController()
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        let view = PhoneGhosttyView(frame: host.view.bounds)
        host.view.addSubview(view)
        view.accessibilityElementsHidden = true
        view.links.showFailure(from: view)
        XCTAssertNil(host.presentedViewController)
        view.accessibilityElementsHidden = false
        view.links.showFailure(from: view)
        XCTAssertEqual(host.presentedViewController?.title, "Could not open link")
    }

    func testTapResolvesPrintedAndLabeledWebLinksOnTheLiveSurface() async throws {
        let surface = GhosttyPaneSurface(write: { _ in true }, resize: { _ in })
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let host = UIHostingController(rootView: GhosttyPaneView(surface: surface, keyboard: .constant(false), modifiers: .constant(0)))
        let window = UIWindow(windowScene: scene)
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        host.view.layoutIfNeeded()
        let point = CGPoint(x: 8, y: 6)
        let url = "https://example.org/docs"
        for (text, expected) in [("plain", nil), (url, url), (url + ".", url),
                                 ("http://localhost:5173/a?x=1#b", "http://localhost:5173/a?x=1#b"),
                                 ("\u{1b}]8;;\(url)\u{7}manual\u{1b}]8;;\u{7}", url),
                                 ("\u{1b}]8;;file:///tmp/a\u{7}manual\u{1b}]8;;\u{7}", nil)] {
            let parsed = expectation(description: "Live grid updated")
            surface.receive(Data("\u{1b}[H\u{1b}[2K\(text)".utf8)) { parsed.fulfill() }
            await fulfillment(of: [parsed], timeout: 5)
            XCTAssertEqual(surface.webLink(at: point)?.absoluteString, expected)
            XCTAssertNil(surface.webLink(at: CGPoint(x: 8, y: 90)))
        }
    }

    private func checkPrintedLinkColumns(in view: PhoneGhosttyView, surface: GhosttyPaneSurface) async throws {
        let url = "https://example.org/docs"
        let points = Dictionary(grouping: (0..<Int(view.bounds.width)).map { CGPoint(x: $0, y: 6) }) {
            view.viewportCell(at: $0)?.column
        }
        for (prefix, start) in [("中文中文中文 ", 13), ("", 0), ("界e\u{301} ", 4),
                                ("✈️ ", 3), ("中 http://a.co ", 15)] {
            let parsed = expectation(description: "Printed link reached the grid")
            surface.receive(Data("\u{1b}[H\u{1b}[2K\(prefix)\(url)".utf8)) { parsed.fulfill() }
            await fulfillment(of: [parsed], timeout: 5)
            let link = start..<(start + url.count)
            for column in max(0, start - 1)...link.upperBound {
                let samples = try XCTUnwrap(points[column])
                let tap = samples[samples.count / 2]
                XCTAssertEqual(surface.webLink(at: tap)?.absoluteString, link.contains(column) ? url : nil,
                               "\(prefix) column \(column)")
            }
        }
    }

    func testOnlyUnambiguousWebAddressesReachConfirmation() {
        for text in ["javascript:alert(1)", "file:///tmp/a", "https:///a", "https://me@example.org",
                     "https://example.org\n", "https://example.org/\u{202E}", "https://example.org:99999"] {
            XCTAssertNil(GhosttyPaneSurface.webURL(text), text)
        }
        let url = "http://localhost:3000/a?q=x#top"
        XCTAssertEqual(GhosttyPaneSurface.webURL(url)?.absoluteString, url)
    }

    func testWarmSwitchWaitsForQueuedOutputToReachTheGhosttyGrid() async throws {
        let surface = GhosttyPaneSurface(write: { _ in true }, resize: { _ in })
        let parsed = expectation(description: "Incoming screen is readable")
        surface.receive(Data("Incoming agent".utf8)) {
            XCTAssertTrue(surface.visibleText?.contains("Incoming agent") == true)
            parsed.fulfill()
        }
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let host = UIHostingController(rootView: GhosttyPaneView(surface: surface, keyboard: .constant(false), modifiers: .constant(0)))
        let window = UIWindow(windowScene: scene)
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        host.view.layoutIfNeeded()
        await fulfillment(of: [parsed], timeout: 5)
    }

    func testStartingFontSizeOnTheNativeTerminal() throws {
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        func fontSize(_ surface: GhosttyPaneSurface) throws -> Float {
            let host = UIHostingController(rootView: GhosttyPaneView(surface: surface, keyboard: .constant(false), modifiers: .constant(0)))
            let window = UIWindow(windowScene: scene)
            window.rootViewController = host
            window.makeKeyAndVisible()
            defer { window.isHidden = true }
            host.view.layoutIfNeeded()
            return try XCTUnwrap(terminal(in: host.view)?.configuration.fontSize)
        }
        let standard = GhosttyPaneSurface(write: { _ in true }, resize: { _ in })
        let custom = GhosttyPaneSurface(write: { _ in true }, resize: { _ in }, textSize: 17)
        XCTAssertEqual(try fontSize(standard), 12)
        XCTAssertEqual(try fontSize(custom), 17)
    }

    func testEveryToolbarKeyIsSendableThroughTheNativeTerminal() async throws {
        // The direct-attach surface is iOS's main input path: a catalog key
        // its vocabulary misses is a dead button in the toolbar. Drive the
        // real send route on a mounted view and require every toolbar key
        // plus a typed character to be accepted.
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let shiftedLeft = expectation(description: "Shift Left reaches the terminal as one modified arrow")
        let surface = GhosttyPaneSurface(write: { data in
            if data == Data("\u{1b}[1;2D".utf8) { shiftedLeft.fulfill() }
            return true
        }, resize: { _ in })
        let host = UIHostingController(rootView: GhosttyPaneView(surface: surface, keyboard: .constant(false), modifiers: .constant(0)))
        let window = UIWindow(windowScene: scene)
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        host.view.layoutIfNeeded()
        _ = try XCTUnwrap(terminal(in: host.view), "the Ghostty view must mount for sendKey to reach a surface")
        if case let .key(name, flags) = TerminalKey.shiftLeft.action {
            XCTAssertTrue(surface.sendKey(name, modifiers: flags))
        }
        await fulfillment(of: [shiftedLeft], timeout: 5)
        let names = ["Esc", "Tab", "Enter", "Backspace", "Delete", "Up", "Down", "Left", "Right",
                     "Home", "End", "PageUp", "PageDown", "Insert"]
            + (1...12).map { "F" + String($0) }
        for name in names {
            XCTAssertTrue(surface.sendKey(name, modifiers: 0), "\(name) must send through the native terminal")
        }
        XCTAssertTrue(surface.sendKey("a", modifiers: 2), "a typed character with Control must send")
    }

    func testProgramBackgroundAndResetFollowTheGhosttySurface() async throws {
        let controller = GhosttyPaneSurface.controller
        let previous = controller.theme
        controller.setTheme(TerminalAppearance.dark.theme)
        defer { controller.setTheme(previous) }
        let surface = GhosttyPaneSurface(write: { _ in true }, resize: { _ in })
        let host = UIHostingController(rootView: GhosttyPaneView(surface: surface, keyboard: .constant(false), modifiers: .constant(0)))
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let window = UIWindow(windowScene: scene)
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        host.view.layoutIfNeeded()
        func check(_ sequence: String, becomes mode: TerminalAppearance) async {
            let changed = expectation(description: "Ghostty reported the terminal background")
            let observation = surface.$reportedAppearance.first(where: { $0 == mode }).sink { _ in changed.fulfill() }
            surface.receive(Data(sequence.utf8))
            await fulfillment(of: [changed], timeout: 5)
            observation.cancel()
        }
        await check("\u{1b}]11;#ffffee\u{7}", becomes: .light)
        await check("\u{1b}]111\u{7}", becomes: .dark)
        controller.setTheme(TerminalAppearance.light.theme)
        XCTAssertEqual(TerminalAppearance(background: controller.backgroundColor), .light)
    }

    func testRemoteScreenAndClipboardPolicy() async throws {
        let surface = GhosttyPaneSurface(write: { _ in true }, resize: { _ in })
        let host = UIHostingController(rootView: GhosttyPaneView(surface: surface, keyboard: .constant(false), modifiers: .constant(0)))
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let window = UIWindow(windowScene: scene)
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        let start = UIPasteboard.general.changeCount
        surface.receive(Data("\u{1b}]52;c;Z2hvc3R0eQ==\u{7}Spaceport ready".utf8))
        let deadline = ContinuousClock.now + .seconds(5)
        while surface.visibleText?.contains("Spaceport ready") != true, ContinuousClock.now < deadline {
            try await Task.sleep(for: .milliseconds(50))
        }
        XCTAssertTrue(surface.visibleText?.contains("Spaceport ready") == true)
        XCTAssertEqual(UIPasteboard.general.changeCount, start)
    }
}

extension GhosttyPaneTests {
    func testComposerSendsOneFramedPasteAndKeepsRefusedInput() {
        let wanted = Data("\u{1b}[200~line one\nline two\u{1b}[201~\r".utf8)
        let attached = GhosttyPaneSurface(write: { $0 == wanted }, resize: { _ in })
        XCTAssertTrue(attached.paste("line one\nline two", pressReturn: true))
        XCTAssertFalse(attached.paste("different", pressReturn: true))
        let rejectsControls = GhosttyPaneSurface(write: { _ in XCTFail("unsafe input reached SSH"); return true },
                                                resize: { _ in })
        XCTAssertFalse(rejectsControls.paste("\u{1b}[201~\u{03}"))
        XCTAssertFalse(rejectsControls.paste("\u{9b}201~"))
        XCTAssertFalse(rejectsControls.paste(String(repeating: "x", count: 65_524), pressReturn: true))
        let boundary = GhosttyPaneSurface(write: { $0.count == 65_536 }, resize: { _ in })
        XCTAssertTrue(boundary.paste(String(repeating: "x", count: 65_523), pressReturn: true))
    }
}
