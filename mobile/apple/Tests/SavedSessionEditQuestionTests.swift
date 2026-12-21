// ABOUTME: Checks the question a saved-session edit asks before its catalog write.
// ABOUTME: Binds the answer to the exact saved session, the name it saves and the draft it ends.
import UIKit
import XCTest
@testable import SpaceportMobile

@MainActor
final class SavedSessionEditQuestionTests: XCTestCase {
    private func profile(_ name: String) throws -> HostProfile {
        try HostProfile.make(hostname: "edit.invalid", port: "22", username: "test", session: name,
                             login: .password)
    }

    /// The saved session `saved` becomes when the sheet saves `name`.
    private func renamed(_ saved: HostProfile, to name: String) throws -> HostProfile {
        try HostProfile.make(id: saved.id, hostname: saved.hostname, port: String(saved.port),
                             username: saved.username, session: name, login: saved.login)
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

    /// The sentence that names the write, before the draft's own lines.
    private let heading = "Saving the new name ends the older connection to edit.invalid · A and "
        + "discards its unsent draft. The saved session keeps its place in Home."

    /// Why a refused answer came back. It names no cause, so it reads the same for a changed draft
    /// and for a recreated connection holding an identical one.
    private let askedAgainNote = "Something changed after the last question. This is a new question "
        + "about the draft as it is now.\n\n"

    private func temporaryStore() throws -> (store: ProfileStore, defaults: UserDefaults, suite: String) {
        let suite = "spaceport.mobile.session-edit.\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        return (ProfileStore(defaults: defaults), defaults, suite)
    }

    func testASessionWithoutADraftSavesWithoutAQuestion() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        XCTAssertNil(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"), in: sessions),
                     "An empty draft loses nothing, so the name is saved at once")
        connection.draft.text = " \n"
        XCTAssertNotNil(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"), in: sessions),
                        "Whitespace is still text the person typed")
        connection.draft.text = ""
        XCTAssertNil(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"), in: sessions),
                     "A draft that left names nothing to answer about")
        XCTAssertNil(DraftLossQuestion.sessionEdit(renaming: a, to: a, in: sessions),
                     "Saving the name the session already has retires no connection")
        let unretained = try profile("B")
        XCTAssertNil(DraftLossQuestion.sessionEdit(renaming: unretained, to: try renamed(unretained, to: "B-2"),
                                                   in: sessions),
                     "A session the scene does not retain discards no draft")
    }

    func testAnAddedSessionSavesWithoutAQuestion() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        sessions.connection(for: a).draft.text = "unsent"
        XCTAssertNil(DraftLossQuestion.sessionEdit(renaming: a, to: try profile("C"), in: sessions),
                     "A name saved under a new saved session replaces nothing")
    }

    func testTheQuestionNamesTheSavedSessionTheNewNameAndTheDraft() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        connection.draft.open(at: destination())
        connection.draft.text = "Could you rerun the lint step?"
        connection.draft.image = try screenshot()
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"),
                                                                   in: sessions))
        XCTAssertEqual(question.saved, a, "The question names the saved session the sheet opened")
        XCTAssertEqual(question.renamed?.id, a.id, "The write keeps the saved session's ID")
        XCTAssertEqual(question.renamed?.session, "A-2", "The question binds the name the sheet holds")
        XCTAssertEqual(question.loss?.ending, .replacement)
        XCTAssertEqual(question.loss, connection.draftLoss(on: .replacement),
                       "The question is the connection's own replacement loss")
        XCTAssertEqual(question.destination, destination().label,
                       "The question names the pane the way the composer does")
        XCTAssertEqual(question.title, "Save this edit and discard a draft?")
        XCTAssertEqual(question.confirmLabel, "Save and Discard")
        XCTAssertEqual(question.message,
                       heading + "\n\n"
                           + "edit.invalid · A, shell · workspace api › tab 1\n"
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
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"),
                                                                   in: sessions))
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
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"),
                                                                   in: sessions))
        XCTAssertEqual(question.attachment, "\(url.lastPathComponent) attached")
        XCTAssertEqual(question.loss?.attachment, connection.draft.file?.id)
        XCTAssertEqual(question.message,
                       heading + "\n\n" + "edit.invalid · A\n\(url.lastPathComponent) attached")
        XCTAssertFalse(question.message.contains("“"), "An attachment-only draft has nothing to quote")
    }

    func testTheQuestionKeepsThePaneAndTextItWasAskedWith() throws {
        let sessions = SceneSessions()
        let a = try profile("A")
        let connection = sessions.connection(for: a)
        connection.draft.open(at: destination())
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"),
                                                                   in: sessions))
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
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"),
                                                                   in: sessions))
        connection.draft.text = "unsent, then ship"
        XCTAssertFalse(question.stillApplies(in: sessions), "An edit after the question refuses the answer")
        let reasked = try XCTUnwrap(question.askedAgain(in: sessions))
        XCTAssertEqual(reasked.saved, a)
        XCTAssertEqual(reasked.renamed, question.renamed, "The fresh question keeps the name it saves")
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
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"),
                                                                   in: sessions))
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
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"),
                                                                   in: sessions))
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

    func testTheSavedSessionEditedAfterTheQuestionFailsClosed() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let a = try profile("A")
        try store.save(a)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        sessions.connection(for: a).draft.text = "unsent"
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"),
                                                                   in: sessions))
        XCTAssertTrue(question.stillSaved(in: try store.load()))
        try store.save(try renamed(a, to: "typed-elsewhere"))
        XCTAssertFalse(question.stillSaved(in: try store.load()),
                       "The write would save a name over an edit the person never saw")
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
        let renamedConnection = sessions.connection(for: a)
        renamedConnection.draft.text = "unsent"
        let kept = sessions.connection(for: b)
        kept.draft.text = "still mine"
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: try renamed(a, to: "A-2"),
                                                                   in: sessions))
        let savedName = try XCTUnwrap(question.renamed)
        try store.save(savedName)
        let saved = try store.load()
        XCTAssertEqual(saved, [savedName, b],
                       "The write saves the exact name the question named and keeps every other session")
        XCTAssertEqual(sessions.retirements(applying: saved)?.losses, question.loss.map { [$0] },
                       "The write discards exactly the draft the question named")
        sessions.reconcile(saved)
        XCTAssertFalse(sessions.contains(a), "The renamed session's older connection ends")
        XCTAssertTrue(renamedConnection.draft.isEmpty, "And it takes its draft")
        XCTAssertNil(sessions.removalQuestion(savedName))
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
        let renamedProfile = try renamed(a, to: "A-2")
        let question = try XCTUnwrap(DraftLossQuestion.sessionEdit(renaming: a, to: renamedProfile, in: sessions))
        // Cancel answers nothing, so no write and no answer run; the next press names the same
        // question and a reload of the unchanged catalog keeps the draft.
        sessions.reconcile(try store.load())
        XCTAssertEqual(DraftLossQuestion.sessionEdit(renaming: try XCTUnwrap(store.load().first),
                                                     to: renamedProfile, in: sessions), question)
        XCTAssertEqual(try store.load(), [a], "Nothing was written")
        XCTAssertTrue(sessions.contains(a))
        XCTAssertEqual(connection.draft.text, "unsent")
        XCTAssertEqual(connection.draft.destination, destination())
    }
}
