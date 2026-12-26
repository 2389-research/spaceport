// ABOUTME: Exercises the terminal pane's dictation callbacks and input delegate gate.
// ABOUTME: Verifies UIKit hears nothing from libghostty while dictation is running.
import UIKit
import XCTest
@testable import SpaceportMobile

@MainActor
final class GhosttyDictationTests: XCTestCase {
    func testTheInputDelegateStaysSilentWhileDictating() throws {
        let view = PhoneGhosttyView(frame: .zero)
        XCTAssertNil(view.inputDelegate, "UIKit has not installed a delegate yet")
        let listener = DictationListener()
        view.inputDelegate = listener
        let gate = try XCTUnwrap(view.inputDelegate, "UIKit reads the gate back once it installs a delegate")
        gate.textWillChange(view)
        gate.textDidChange(view)
        gate.selectionWillChange(view)
        gate.selectionDidChange(view)
        XCTAssertEqual(listener.messages, ["textWill", "textDid", "selectionWill", "selectionDid"])
        listener.messages = []
        let placeholder = view.insertDictationResultPlaceholder
        XCTAssertTrue(view.isDictating)
        gate.textWillChange(view)
        gate.textDidChange(view)
        gate.selectionWillChange(view)
        gate.selectionDidChange(view)
        XCTAssertEqual(listener.messages, [], "a notification during dictation can end the session")
        view.removeDictationResultPlaceholder(placeholder, willInsertResult: true)
        XCTAssertFalse(view.isDictating)
        gate.textDidChange(view)
        XCTAssertEqual(listener.messages, ["textDid"], "the delegate hears the pane again afterwards")
    }

    func testDictationEndsWithTheRecordingAndWithAFailedRecognition() {
        let view = PhoneGhosttyView(frame: .zero)
        _ = view.insertDictationResultPlaceholder
        view.dictationRecordingDidEnd()
        XCTAssertFalse(view.isDictating)
        _ = view.insertDictationResultPlaceholder
        view.dictationRecognitionFailed()
        XCTAssertFalse(view.isDictating)
    }

    func testDictationEndsWhenThePaneLosesFirstResponder() {
        let view = PhoneGhosttyView(frame: .zero)
        _ = view.insertDictationResultPlaceholder
        XCTAssertTrue(view.isDictating)
        // UIKit promises no result callback when a session ends this way.
        _ = view.resignFirstResponder()
        XCTAssertFalse(view.isDictating)
    }

    func testRecognizedPhrasesJoinInSpokenOrder() {
        let phrases = [SpokenPhrase("hello"), SpokenPhrase(" "), SpokenPhrase("world")]
        XCTAssertEqual(PhoneGhosttyView.dictatedText(phrases), "hello world")
        XCTAssertEqual(PhoneGhosttyView.dictatedText([]), "")
    }

    func testTypedInputGoesQuietOnlyWhileDictating() {
        let view = PhoneGhosttyView(frame: .zero)
        let listener = DictationListener()
        view.inputDelegate = listener
        view.insertText("a")
        XCTAssertEqual(listener.messages, ["textWill", "textDid"], "typing still tells UIKit about the change")
        listener.messages = []
        _ = view.insertDictationResultPlaceholder
        view.insertText("b")
        XCTAssertEqual(listener.messages, [], "an insert during dictation notifies nobody")
    }

    func testADictatedPhraseReachesTheTerminalTextInputWithoutSpendingShift() {
        let view = PhoneGhosttyView(frame: .zero)
        view.setMarkedText("hel", selectedRange: NSRange(location: 3, length: 0))
        XCTAssertNotNil(view.markedTextRange, "a composition is in progress")
        view.shiftArmed = true
        view.insertDictationResult([SpokenPhrase("hel"), SpokenPhrase("lo")])
        XCTAssertNil(view.markedTextRange, "the terminal's text input took the phrase")
        XCTAssertTrue(view.shiftArmed, "a dictated phrase is not a typed key")
    }
}

/// Records what UIKit's text input system would have heard from the pane.
@MainActor
private final class DictationListener: NSObject, UITextInputDelegate {
    var messages: [String] = []

    func selectionWillChange(_ textInput: (any UITextInput)?) { messages.append("selectionWill") }

    func selectionDidChange(_ textInput: (any UITextInput)?) { messages.append("selectionDid") }

    func textWillChange(_ textInput: (any UITextInput)?) { messages.append("textWill") }

    func textDidChange(_ textInput: (any UITextInput)?) { messages.append("textDid") }

    @available(iOS 18.4, *)
    func conversationContext(_ context: UIConversationContext?, didChange textInput: (any UITextInput)?) {
        messages.append("conversationContext")
    }
}

/// A phrase UIKit would hand over, with no dictation engine behind it.
@MainActor
private final class SpokenPhrase: UIDictationPhrase {
    private let spoken: String

    init(_ spoken: String) {
        self.spoken = spoken
        super.init()
    }

    override var text: String { spoken }
}
