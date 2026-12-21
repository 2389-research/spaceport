// ABOUTME: Checks the question an explicit saved-session removal asks before its catalog write.
// ABOUTME: Binds the answer to the exact saved session, connection and draft the row named.
import UIKit
import XCTest
@testable import SpaceportMobile

@MainActor
final class RemovalQuestionTests: XCTestCase {
    private func profile(_ name: String) throws -> HostProfile {
        try HostProfile.make(hostname: "removal.invalid", port: "22", username: "test", session: name,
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

    /// The sentence that names the removal, before the draft's own lines.
    private func heading(_ name: String) -> String {
        "Removing \(name) from this device ends its retained session and discards 1 unsent draft. "
            + "Its Herdr session keeps running on the host."
    }

    /// Why a refused answer came back. It names no cause, so it reads the same for a changed draft
    /// and for a recreated connection holding an identical one.
    private let askedAgainNote = "Something changed after the last question. This is a new question "
        + "about the draft as it is now.\n\n"

    private func temporaryStore() throws -> (store: ProfileStore, defaults: UserDefaults, suite: String) {
        let suite = "spaceport.mobile.removal.\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        return (ProfileStore(defaults: defaults), defaults, suite)
    }

    func testASessionWithoutADraftKeepsTodaysDialog() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        XCTAssertNil(sessions.removalQuestion(a),
                     "An empty draft loses nothing, so the plain dialog writes at once")
        connection.draft.text = " \n"
        XCTAssertNotNil(sessions.removalQuestion(a), "Whitespace is still text the person typed")
        connection.draft.text = ""
        XCTAssertNil(sessions.removalQuestion(a))
        let unretained = try profile("B")
        XCTAssertNil(sessions.removalQuestion(unretained), "A session the scene does not retain asks nothing")
    }

    func testTheQuestionNamesTheRemovalThePaneAndTheDraft() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        connection.draft.open(at: destination())
        connection.draft.text = "Could you rerun the lint step?"
        connection.draft.image = try screenshot()
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        XCTAssertEqual(question.profile, a, "The question names the saved session the write removes")
        XCTAssertEqual(question.loss?.ending, .removal)
        XCTAssertEqual(question.loss, connection.draftLoss(on: .removal),
                       "The question is the connection's own removal loss")
        XCTAssertEqual(question.destination, destination().label,
                       "The question names the pane the way the composer does")
        XCTAssertEqual(question.title, "Remove A and discard its draft?")
        XCTAssertEqual(question.confirmLabel, "Remove and Discard")
        XCTAssertEqual(question.message,
                       heading("A") + "\n\n"
                           + "removal.invalid · A, shell · workspace api › tab 1\n"
                           + "“Could you rerun the lint step?”\n"
                           + "Screenshot attached")
        XCTAssertFalse(question.askedAgain, "The first question does not claim an earlier answer")
    }

    func testALongPasteIsCutWithAnEllipsisButTheWholeDraftStillDecides() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        let pasted = String(repeating: "paste ", count: 30)
        let cut = String(pasted.prefix(DraftLossQuestion.previewLimit))
        connection.draft.text = pasted + "through the end"
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        XCTAssertEqual(question.loss?.text, pasted + "through the end",
                       "The question keeps the whole paste for the stale check")
        XCTAssertEqual(question.preview, cut + "…")
        XCTAssertFalse(question.message.contains("through the end"),
                       "A long paste cannot bury the question")
        connection.draft.text = pasted + "through the tail"
        XCTAssertFalse(question.stillApplies(in: sessions),
                       "An edit past the cut still changes the draft")
    }

    func testAnAttachmentOnlyDraftNamesTheFileInsteadOfQuotingNothing() throws {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("notes-\(UUID().uuidString).md")
        try Data("note".utf8).write(to: url)
        defer { try? FileManager.default.removeItem(at: url) }
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        connection.draft.file = try DraftFile(url: url)
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        XCTAssertEqual(question.attachment, "\(url.lastPathComponent) attached")
        XCTAssertEqual(question.loss?.attachment, connection.draft.file?.id)
        XCTAssertEqual(question.message,
                       heading("A") + "\n\n" + "removal.invalid · A\n\(url.lastPathComponent) attached")
        XCTAssertFalse(question.message.contains("“"), "An attachment-only draft has nothing to quote")
    }

    func testTheQuestionKeepsThePaneAndTextItWasAskedWith() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        connection.draft.open(at: destination())
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        connection.draft.retarget(to: destination(pane: "two", label: "vim"))
        connection.draft.text = "unsent, then ship"
        XCTAssertEqual(question.destination, "shell · workspace api › tab 1")
        XCTAssertEqual(question.loss?.text, "unsent")
        XCTAssertFalse(question.message.contains("unsent, then ship"),
                       "The question keeps the state the person answered about")
    }

    func testAnEditedDraftRefusesTheAnswerAndAsksAboutTheCurrentText() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        connection.draft.text = "unsent, then ship"
        XCTAssertFalse(question.stillApplies(in: sessions), "An edit after the question refuses the answer")
        let reasked = try XCTUnwrap(question.askedAgain(in: sessions))
        XCTAssertEqual(reasked.profile, a)
        XCTAssertEqual(reasked.loss?.owner, question.loss?.owner)
        XCTAssertEqual(reasked.loss?.text, "unsent, then ship")
        XCTAssertNotEqual(reasked.loss, question.loss)
        XCTAssertTrue(reasked.askedAgain)
        XCTAssertTrue(reasked.message.hasPrefix(askedAgainNote))
        XCTAssertTrue(sessions.contains(a), "Refusing writes nothing and discards nothing")
        XCTAssertEqual(connection.draft.text, "unsent, then ship")
        XCTAssertTrue(reasked.stillApplies(in: sessions), "The fresh question is the one that may be written")
    }

    func testADraftThatLeftRefusesTheAnswerAndAsksNothing() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        connection.draft.text = ""
        XCTAssertFalse(question.stillApplies(in: sessions))
        XCTAssertNil(question.askedAgain(in: sessions), "Nothing would go, so nothing is asked again")
        XCTAssertTrue(sessions.contains(a))
    }

    func testARecreatedConnectionRefusesAnIdenticalDraftAnswer() throws {
        let sessions = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = sessions.connection(for: a)
        first.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        _ = sessions.connection(for: b)
        _ = sessions.connection(for: c)
        XCTAssertFalse(sessions.contains(a), "The two-session cap ended the answered connection")
        let recreated = sessions.connection(for: a)
        recreated.draft.text = "unsent"
        XCTAssertFalse(question.stillApplies(in: sessions),
                       "A recreated connection's identical draft is not the answered draft")
        let reasked = try XCTUnwrap(question.askedAgain(in: sessions))
        XCTAssertEqual(reasked.loss?.text, "unsent")
        XCTAssertNotEqual(reasked.loss?.owner, question.loss?.owner)
        XCTAssertTrue(reasked.askedAgain)
    }

    func testASavedSessionEditedAfterTheQuestionFailsClosed() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let a = try profile("A")
        try store.save(a)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        sessions.connection(for: a).draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        XCTAssertTrue(question.stillSaved(in: try store.load()))
        let edited = try HostProfile.make(id: a.id, hostname: "removal.invalid", port: "22",
                                          username: "test", session: "A-renamed", login: .password)
        try store.save(edited)
        XCTAssertThrowsError(try store.remove(a))
        XCTAssertEqual(try store.load(), [edited], "A stale plain confirmation cannot delete the edited session")
        XCTAssertFalse(question.stillSaved(in: try store.load()),
                       "The write would remove a session the person never saw")
        XCTAssertTrue(question.stillApplies(in: sessions),
                      "The draft itself is unchanged, so only the catalog check refuses")
    }

    func testTheWriteRetiresExactlyTheConnectionTheQuestionNamed() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let a = try profile("A"), b = try profile("B")
        try store.save(a)
        try store.save(b)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let removed = sessions.connection(for: a)
        removed.draft.text = "unsent"
        let kept = sessions.connection(for: b)
        kept.draft.text = "still mine"
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        try store.remove(try XCTUnwrap(question.profile))
        let saved = try store.load()
        XCTAssertEqual(sessions.retirements(applying: saved)?.losses, question.loss.map { [$0] },
                       "The write discards exactly the draft the question named")
        sessions.reconcile(saved)
        XCTAssertFalse(sessions.contains(a), "The removed saved session's connection ends")
        XCTAssertTrue(removed.draft.isEmpty, "And it takes its draft")
        XCTAssertNil(sessions.removalQuestion(a))
        XCTAssertTrue(sessions.contains(b), "Another saved session keeps its connection and draft")
        XCTAssertEqual(kept.draft.text, "still mine")
    }

    func testCancellingTheQuestionKeepsTheSessionTheConnectionAndTheDraft() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let a = try profile("A")
        try store.save(a)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let connection = sessions.connection(for: a)
        connection.draft.open(at: destination())
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(a))
        // Cancel answers nothing, so no write and no answer run; the next press names the same
        // question and a reload of the unchanged catalog keeps the draft.
        sessions.reconcile(try store.load())
        XCTAssertEqual(sessions.removalQuestion(a), question)
        XCTAssertEqual(try store.load(), [a], "Nothing was written")
        XCTAssertTrue(sessions.contains(a))
        XCTAssertEqual(connection.draft.text, "unsent")
        XCTAssertEqual(connection.draft.destination, destination())
    }

    func testAConnectionWhoseSavedSessionMovedIsAskedAboutRatherThanDiscarded() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let a = try profile("A")
        try store.save(a)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let connection = sessions.connection(for: a)
        connection.draft.text = "unsent"
        var moved = a
        moved.hostname = "moved.invalid"
        XCTAssertEqual(moved.id, a.id, "A saved session keeps its ID when its target moves")
        let question = try XCTUnwrap(sessions.removalQuestion(moved),
                                     "The reloaded catalog retires this connection, so its draft is named")
        XCTAssertEqual(question.profile, moved, "The question names the row the person removes")
        XCTAssertEqual(question.loss?.session, a.id)
        XCTAssertEqual(question.loss?.ending, .removal)
        XCTAssertTrue(question.stillApplies(in: sessions))
        XCTAssertFalse(question.stillSaved(in: try store.load()))
        XCTAssertThrowsError(try store.remove(try XCTUnwrap(question.profile)))
        XCTAssertEqual(try store.load(), [a])
        XCTAssertTrue(sessions.contains(a))
        XCTAssertEqual(connection.draft.text, "unsent")
    }
}
