// ABOUTME: Exercises the embedded terminal with a live Metal surface and byte transport.
// ABOUTME: Checks that remote clipboard control sequences leave the device pasteboard alone.
import SwiftUI
import XCTest
@testable import SpaceportMobile

@MainActor
final class GhosttyPaneTests: XCTestCase {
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
        view.showLinkFailure()
        XCTAssertNil(host.presentedViewController)
        view.accessibilityElementsHidden = false
        view.showLinkFailure()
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
        for (text, expected) in [("plain", nil), (url, url),
                                 ("\u{1b}]8;;\(url)\u{7}manual\u{1b}]8;;\u{7}", url),
                                 ("\u{1b}]8;;file:///tmp/a\u{7}manual\u{1b}]8;;\u{7}", nil)] {
            let parsed = expectation(description: "Live grid updated")
            surface.receive(Data("\u{1b}[H\u{1b}[2K\(text)".utf8)) { parsed.fulfill() }
            await fulfillment(of: [parsed], timeout: 5)
            XCTAssertEqual(surface.webLink(at: point)?.absoluteString, expected)
            XCTAssertNil(surface.webLink(at: CGPoint(x: 8, y: 90)))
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
            func terminal(in view: UIView) -> PhoneGhosttyView? {
                if let native = view as? PhoneGhosttyView { return native }
                return view.subviews.lazy.compactMap { terminal(in: $0) }.first
            }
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
        func native(in view: UIView) -> PhoneGhosttyView? {
            if let attached = view as? PhoneGhosttyView { return attached }
            return view.subviews.lazy.compactMap { native(in: $0) }.first
        }
        _ = try XCTUnwrap(native(in: host.view), "the Ghostty view must mount for sendKey to reach a surface")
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
