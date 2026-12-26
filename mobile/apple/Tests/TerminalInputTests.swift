// ABOUTME: Exercises the UIKit terminal input method across changes of pane.
// ABOUTME: Checks committed, provisional and cancelled keyboard composition.
import UIKit
import XCTest
@testable import SpaceportMobile

@MainActor
final class TerminalInputTests: XCTestCase {
    private func nextKeyboardUpdate() async {
        await withCheckedContinuation { continuation in
            DispatchQueue.main.async { continuation.resume() }
        }
    }

    func testPopupChangesFocusAfterTheViewUpdate() async throws {
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let window = UIWindow(windowScene: scene)
        window.rootViewController = UIViewController()
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        let input = TerminalInput.InputView()
        let target = InputTarget(connection: 1, bootId: "one", paneId: "a", popupId: "popup")
        input.attach(to: target) { _, _ in XCTFail("Focus changes should not send input") }
        input.wantsKeyboard = true
        window.addSubview(input)
        XCTAssertFalse(input.isFirstResponder)
        await nextKeyboardUpdate()
        XCTAssertTrue(input.isFirstResponder)

        input.wantsKeyboard = false
        XCTAssertTrue(input.isFirstResponder)
        await nextKeyboardUpdate()
        XCTAssertFalse(input.isFirstResponder)

        input.wantsKeyboard = true
        XCTAssertFalse(input.isFirstResponder)
        await nextKeyboardUpdate()
        XCTAssertTrue(input.isFirstResponder)
        input.invalidate()
        XCTAssertFalse(input.isFirstResponder)

        let replacement = TerminalInput.InputView()
        replacement.attach(to: target) { _, _ in XCTFail("Retired input sent a key") }
        window.addSubview(replacement)
        replacement.wantsKeyboard = true
        replacement.invalidate()
        await nextKeyboardUpdate()
        XCTAssertFalse(replacement.isFirstResponder)
    }

    func testRetiringAnEditorDropsLateCompositionAndDoesNotRedirectIt() {
        let target = InputTarget(connection: 1, bootId: "one", paneId: "a", popupId: nil)
        let other = InputTarget(connection: 1, bootId: "one", paneId: "b", popupId: nil)
        var submitted: [InputTarget] = []
        let first = TerminalInput.InputView()
        first.attach(to: target) { _, address in submitted.append(address) }
        first.setMarkedText("に", selectedRange: NSRange(location: 1, length: 0))
        XCTAssertTrue(submitted.isEmpty)
        first.invalidate()
        let second = TerminalInput.InputView()
        second.attach(to: other) { _, address in submitted.append(address) }
        first.insertText("日本")
        XCTAssertTrue(submitted.isEmpty)
        second.insertText("a")
        XCTAssertEqual(submitted, [other])
    }

    func testIMECommitReachesOriginalTargetOnce() {
        let target = InputTarget(connection: 2, bootId: "one", paneId: "a", popupId: nil)
        var text: [String] = []
        let input = TerminalInput.InputView()
        input.attach(to: target) { event, _ in
            if case let .text(value) = event { text.append(value) }
        }
        input.setMarkedText("に", selectedRange: NSRange(location: 1, length: 0))
        input.insertText("日本")
        input.unmarkText()
        XCTAssertEqual(text, ["日本"])
    }
}
