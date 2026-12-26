// ABOUTME: Uses UIKit's marked-text API to exercise the draft editor's paste guard.
// ABOUTME: Verifies that a paste can read the native text only after the IME commits.
import SwiftUI
import UIKit
import XCTest
@testable import SpaceportMobile

@MainActor
final class DraftEditorTests: XCTestCase {
    func testDraftKeepsItsEditorAndCaretAboveTheLandscapeKeyboard() throws {
        let fixture = SyntheticDraftFixture()
        let connection = fixture.connection
        connection.draft.text = "rotate me 42"
        let composer = DraftComposer(draft: Binding(get: { connection.draft }, set: { connection.draft = $0 }),
                                     connection: connection, presentation: UUID(), inline: false, close: {})
        let host = UIHostingController(rootView: composer.environment(\.scenePhase, .active))
        host.safeAreaRegions = []
        let scene = try XCTUnwrap(UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first)
        let window = UIWindow(windowScene: scene)
        window.rootViewController = UIViewController()
        window.isHidden = false
        defer { window.isHidden = true }
        window.rootViewController?.view.addSubview(host.view)
        func editor(in view: UIView) -> DraftTextView? {
            if let editor = view as? DraftTextView { return editor }
            return view.subviews.compactMap { editor(in: $0) }.first
        }
        func resize(_ width: CGFloat, _ height: CGFloat) throws -> DraftTextView {
            host.view.frame = CGRect(x: 0, y: 0, width: width, height: height)
            host.view.layoutIfNeeded()
            let field = try XCTUnwrap(editor(in: host.view), "Editor missing at \(width) × \(height)")
            let frame = field.convert(field.bounds, to: host.view)
            XCTAssertTrue(host.view.bounds.contains(frame), "\(frame) in \(host.view.bounds)")
            XCTAssertGreaterThanOrEqual(frame.height, 44)
            return field
        }
        let field = try resize(390, 480)
        let selection = NSRange(location: 7, length: 0)
        field.selectedRange = selection
        // Rotate with the keyboard up, dismiss and reopen it, then return to portrait.
        let sizes: [(CGFloat, CGFloat)] = [(750, 202), (750, 355), (750, 140), (390, 480)]
        for (width, height) in sizes {
            XCTAssertTrue(try resize(width, height) === field)
            XCTAssertEqual(field.text, "rotate me 42")
            XCTAssertEqual(field.selectedRange, selection)
            let caret = field.caretRect(for: try XCTUnwrap(field.selectedTextRange?.end))
            XCTAssertTrue(field.bounds.contains(caret), "\(caret) in \(field.bounds)")
            XCTAssertEqual(connection.draft.destination?.target, fixture.pane)
        }
    }

    func testAcceptingMarkedTextVerbatimUpdatesTheDraftBeforeTheNextRefresh() {
        var stored = "A "
        let editor = DraftTextView(content: Binding(get: { stored }, set: { stored = $0 }))
        editor.selectedRange = NSRange(location: 2, length: 0)
        editor.setMarkedText("かな", selectedRange: NSRange(location: 2, length: 0))
        XCTAssertNil(editor.committedText)
        XCTAssertEqual(stored, "A ")
        editor.display(stored)
        XCTAssertEqual(editor.text, "A かな")
        editor.unmarkText()
        XCTAssertEqual(stored, "A かな")
        editor.display(stored)
        XCTAssertEqual(editor.committedText, "A かな")
    }

    func testPasteReadsOnlyCommittedEditorText() {
        let editing = DraftEditing()
        XCTAssertNil(editing.committedText)
        let editor = DraftTextView(content: .constant(""))
        editing.editor = editor
        editor.text = "A "
        editor.selectedRange = NSRange(location: 2, length: 0)
        editor.setMarkedText("に", selectedRange: NSRange(location: 1, length: 0))
        XCTAssertNotNil(editor.markedTextRange)
        XCTAssertNil(editing.committedText)
        editor.insertText("日本")
        editor.unmarkText()
        XCTAssertEqual(editing.committedText, "A 日本")
    }
}
