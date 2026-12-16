// ABOUTME: Checks the explicit Disconnect question, its copy and the answer it accepts.
// ABOUTME: Exercises the real retained-session pair and the session's only draft store.
import UIKit
import XCTest
@testable import SpaceportMobile

@MainActor
final class DisconnectConfirmationTests: XCTestCase {
    private let target = InputTarget(connection: 1, bootId: "boot", paneId: "one", popupId: nil)

    private func profile(_ name: String) throws -> HostProfile {
        try HostProfile.make(hostname: "disconnect.invalid", port: "22", username: "test", session: name,
                             login: .password)
    }

    private func destination(pane: String = "one", label: String = "shell") -> DraftDestination {
        DraftDestination(target: InputTarget(connection: 1, bootId: "boot", paneId: pane, popupId: nil),
                         workspaces: [MobileWorkspace(id: "w", label: "workspace api", status: "")],
                         tabs: [MobileTab(id: "t", workspaceId: "w", label: "tab 1", status: "")],
                         panes: [MobilePane(stateChangeSeq: nil, agentName: nil, id: pane, tabId: "t",
                                            label: label, status: "")])
    }

    private func screenshot() throws -> DraftImage {
        let renderer = UIGraphicsImageRenderer(size: CGSize(width: 4, height: 4))
        let png = renderer.pngData { context in
            UIColor.systemBlue.setFill()
            context.fill(CGRect(x: 0, y: 0, width: 4, height: 4))
        }
        return try DraftImage(data: png)
    }

    private func heading(_ name: String) -> String {
        "Disconnecting from disconnect.invalid · \(name) discards 1 unsent draft. "
            + "Its Herdr session keeps running on the host."
    }

    /// Why a refused answer came back. It names no cause, so it reads the same for a changed draft
    /// and for a recreated connection holding an identical one.
    private let askedAgainNote = "Something changed after the last question. This is a new question "
        + "about the session and its draft as they are now.\n\n"

    func testASessionWithoutADraftAsksNothing() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        XCTAssertNil(owner.disconnectConfirmation(a), "An empty draft loses nothing, so Disconnect acts at once")
        connection.draft.text = " \n"
        XCTAssertNotNil(owner.disconnectConfirmation(a), "Whitespace is still text the person typed")
        connection.draft.text = ""
        XCTAssertNil(owner.disconnectConfirmation(a))
    }

    func testTheQuestionNamesTheSessionThePaneAndTheDraft() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        connection.draft.open(at: destination())
        connection.draft.text = "Could you rerun the lint step?"
        connection.draft.image = try screenshot()
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        XCTAssertEqual(question.profile, a)
        XCTAssertEqual(question.loss.ending, .leave)
        XCTAssertEqual(question.loss, connection.draftLoss(on: .leave),
                       "The question is the connection's own Disconnect loss")
        XCTAssertEqual(question.destination, destination().label,
                       "The question names the pane the way the composer does")
        XCTAssertEqual(DisconnectConfirmation.title, "Disconnect and discard draft?")
        XCTAssertEqual(DisconnectConfirmation.confirmTitle, "Disconnect and Discard")
        XCTAssertEqual(question.message,
                       heading("A") + "\n\n"
                           + "disconnect.invalid · A, shell · workspace api › tab 1\n"
                           + "“Could you rerun the lint step?”\n"
                           + "Screenshot attached")
    }

    func testALongPasteIsCutWithAnEllipsisButTheWholeDraftStillDecides() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        let pasted = String(repeating: "paste ", count: 30)
        let cut = String(pasted.prefix(DisconnectConfirmation.previewLimit))
        connection.draft.text = pasted + "through the end"
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        XCTAssertEqual(question.loss.text, pasted + "through the end",
                       "The question keeps the whole paste for the stale check")
        XCTAssertEqual(question.preview, cut + "…")
        XCTAssertEqual(question.preview.count, DisconnectConfirmation.previewLimit + 1)
        XCTAssertTrue(question.message.contains("“\(cut)…”"), "The alert quotes the cut preview")
        XCTAssertFalse(question.message.contains("through the end"),
                       "A long paste cannot bury the question")
        connection.draft.text = pasted + "through the tail"
        guard case .refused = owner.answer(question) else {
            return XCTFail("An edit past the cut still changes the draft, so the answer is stale")
        }
    }

    func testAPasteWithinTheLimitIsQuotedWhole() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        let short = String(repeating: "x", count: DisconnectConfirmation.previewLimit)
        connection.draft.text = short
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        XCTAssertEqual(question.preview, short, "A draft at the limit needs no cut")
        XCTAssertTrue(question.message.contains("“\(short)”"))
    }

    func testAnAttachmentOnlyDraftNamesTheFileInsteadOfQuotingNothing() throws {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("notes-\(UUID().uuidString).md")
        try Data("note".utf8).write(to: url)
        defer { try? FileManager.default.removeItem(at: url) }
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        connection.draft.file = try DraftFile(url: url)
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        XCTAssertEqual(question.attachment, "\(url.lastPathComponent) attached")
        XCTAssertEqual(question.loss.attachment, connection.draft.file?.id)
        XCTAssertEqual(question.message,
                       heading("A") + "\n\n" + "disconnect.invalid · A\n\(url.lastPathComponent) attached")
        XCTAssertFalse(question.message.contains("“"), "An attachment-only draft has nothing to quote")
    }

    func testTheQuestionKeepsThePaneAndTextItWasAskedWith() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        connection.draft.open(at: destination())
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        connection.draft.retarget(to: destination(pane: "two", label: "vim"))
        connection.draft.text = "unsent, then ship"
        XCTAssertEqual(question.destination, "shell · workspace api › tab 1")
        XCTAssertEqual(question.loss.text, "unsent")
        XCTAssertTrue(question.message.contains("“unsent”"))
        XCTAssertFalse(question.message.contains("unsent, then ship"),
                       "The question keeps the state the person answered about")
    }

    func testAnsweringTheUnchangedDraftDisconnectsOnlyThatSession() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B")
        let first = owner.connection(for: a)
        first.draft.text = "unsent"
        let second = owner.connection(for: b)
        second.draft.text = "still mine"
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        XCTAssertEqual(owner.answer(question), .disconnected)
        XCTAssertFalse(owner.contains(a), "The answered session ends")
        XCTAssertFalse(owner.permitsHomeRefresh(a), "Disconnect still pauses its Home reads")
        XCTAssertTrue(first.draft.isEmpty, "The ended connection takes its draft")
        XCTAssertTrue(owner.contains(b), "Another retained session keeps its draft")
        XCTAssertEqual(second.draft.text, "still mine")
    }

    func testAnEditedDraftRefusesTheAnswerAndAsksAboutTheCurrentText() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        connection.draft.text = "unsent, then ship"
        guard case let .refused(fresh) = owner.answer(question) else {
            return XCTFail("An edit after the question must refuse the answer")
        }
        XCTAssertTrue(owner.contains(a), "A refused answer disconnects nothing")
        XCTAssertTrue(owner.permitsHomeRefresh(a))
        XCTAssertEqual(connection.draft.text, "unsent, then ship")
        let reasked = try XCTUnwrap(fresh)
        XCTAssertEqual(reasked.profile, a)
        XCTAssertEqual(reasked.loss.owner, question.loss.owner)
        XCTAssertEqual(reasked.loss.text, "unsent, then ship")
        XCTAssertNotEqual(reasked.loss, question.loss)
        XCTAssertTrue(reasked.askedAgain)
        XCTAssertTrue(reasked.message.hasPrefix(askedAgainNote))
        XCTAssertFalse(question.message.contains("Something changed"),
                       "The first question does not claim an earlier answer")
        XCTAssertEqual(owner.answer(reasked), .disconnected, "The fresh question is the one that ends it")
        XCTAssertFalse(owner.contains(a))
    }

    func testADraftThatLeftRefusesTheAnswerAndAsksNothing() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        connection.draft.text = ""
        XCTAssertEqual(owner.answer(question), .refused(nil))
        XCTAssertTrue(owner.contains(a))
        XCTAssertNil(owner.disconnectConfirmation(a), "The next press asks nothing because nothing would go")
    }

    func testAQuestionForASessionThatAlreadyEndedAnswersNothing() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        owner.disconnect(a)
        XCTAssertFalse(owner.contains(a))
        XCTAssertEqual(owner.answer(question), .refused(nil), "An answer never re-ends a session that is gone")
    }

    func testARecreatedConnectionRefusesAnIdenticalDraftAnswer() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = owner.connection(for: a)
        first.draft.text = "unsent"
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        _ = owner.connection(for: b)
        _ = owner.connection(for: c)
        XCTAssertFalse(owner.contains(a), "The two-session cap ended the answered connection")
        let recreated = owner.connection(for: a)
        recreated.draft.text = "unsent"
        guard case let .refused(fresh) = owner.answer(question) else {
            return XCTFail("A recreated connection's identical draft is not the answered draft")
        }
        XCTAssertTrue(owner.contains(a), "The recreated session stays connected")
        let reasked = try XCTUnwrap(fresh)
        XCTAssertEqual(reasked.loss.text, "unsent")
        XCTAssertNotEqual(reasked.loss.owner, question.loss.owner)
        XCTAssertTrue(reasked.askedAgain)
        XCTAssertTrue(reasked.message.hasPrefix(askedAgainNote),
                      "The session changed, not the text, so the re-ask must not claim the draft did")
        XCTAssertEqual(owner.answer(reasked), .disconnected)
    }

    func testAnOlderRowNeverEndsTheReplacementHoldingItsSession() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        connection.draft.text = "unsent"
        var moved = a
        moved.hostname = "moved.invalid"
        XCTAssertEqual(moved.id, a.id, "A saved session keeps its ID when its target moves")
        XCTAssertNil(owner.disconnectConfirmation(moved),
                     "A row read before the move cannot see the replacement's draft")
        XCTAssertFalse(owner.permitsDisconnect(moved),
                       "So it must not end the replacement and leave the person somewhere else")
        XCTAssertTrue(owner.contains(a), "Reading the rule ends nothing")
        XCTAssertEqual(connection.draft.text, "unsent")
        XCTAssertTrue(owner.permitsDisconnect(a), "The retained session still disconnects")
        let unretained = try profile("B")
        XCTAssertTrue(owner.permitsDisconnect(unretained),
                      "An observer-only row still disconnects without a retained session")
    }

    func testAskingIsReadOnlySoCancelKeepsEverythingForTheSameQuestion() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        connection.draft.open(at: destination())
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        // Cancel answers nothing, so no answer runs; the next press names the same question.
        XCTAssertEqual(owner.disconnectConfirmation(a), question)
        XCTAssertTrue(owner.contains(a))
        XCTAssertTrue(owner.permitsHomeRefresh(a))
        XCTAssertEqual(connection.draft.text, "unsent")
        XCTAssertEqual(connection.draft.destination?.target, target)
    }

    func testARenewedSignInMethodKeepsTheAnswerAboutTheSameDraft() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let connection = owner.connection(for: a)
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(owner.disconnectConfirmation(a))
        connection.adoptVerifiedPhoneKey()
        XCTAssertNotEqual(connection.profile, a, "The saved session now signs in with the phone key")
        XCTAssertEqual(owner.answer(question), .disconnected,
                       "A renewed sign-in method changes no draft, owner or session")
        XCTAssertFalse(owner.contains(connection.profile))
        XCTAssertTrue(connection.draft.isEmpty)
    }

    func testACleanSessionStillDisconnectsWithNoQuestion() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        _ = owner.connection(for: a)
        XCTAssertNil(owner.disconnectConfirmation(a))
        owner.disconnect(a)
        XCTAssertFalse(owner.contains(a))
        XCTAssertFalse(owner.permitsHomeRefresh(a))
    }
}
