// ABOUTME: Checks the questions an explicit session open asks before a draft would go.
// ABOUTME: Refuses a stale answer, re-asks on the current draft, and opens nothing on a changed catalog.
import XCTest
@testable import SpaceportMobile

@MainActor
final class EvictionQuestionTests: XCTestCase {
    private func profile(_ name: String) throws -> HostProfile {
        try HostProfile.make(hostname: "eviction.invalid", port: "22", username: "test", session: name,
                             login: .password)
    }

    private func request() -> SessionOpenRequest { SessionOpenRequest(agent: nil, browseSession: false) }

    /// Two retained connections — the oldest holding `text` — and the third saved session to open.
    /// Every saved session names `eviction.invalid`, so asking opens no connection or socket.
    private func staged(_ text: String = "unfinished") throws
        -> (sessions: SceneSessions, oldest: HostProfile, other: HostProfile, opening: HostProfile,
            oldestConnection: MobileConnection) {
        let sessions = SceneSessions()
        let oldest = try profile("api"), other = try profile("web"), opening = try profile("docs")
        let oldestConnection = sessions.connection(for: oldest)
        _ = sessions.connection(for: other)
        oldestConnection.draft.text = text
        return (sessions, oldest, other, opening, oldestConnection)
    }

    /// The pane, workspace and tab naming the draft's recipient without a roster from a host.
    private func destination(_ paneId: String) -> DraftDestination {
        let workspace = MobileWorkspace(id: "api", label: "api", status: "idle")
        let tab = MobileTab(id: "api-1", workspaceId: workspace.id, label: "1", status: "idle")
        let pane = MobilePane(stateChangeSeq: nil, agentName: nil, id: paneId, tabId: tab.id, label: "shell",
                              status: "idle")
        let target = InputTarget(connection: 1, bootId: "eviction-boot", paneId: paneId, popupId: nil)
        return DraftDestination(target: target, workspaces: [workspace], tabs: [tab], panes: [pane])
    }

    func testShortcutsCannotDiscardOrReplaceADraft() throws {
        let (sessions, oldest, other, opening, connection) = try staged()
        var edited = oldest
        edited.session = "changed"
        var catalog = HostCatalog()
        for profile in [edited, other, opening] { catalog.append(profile) }
        for profile in [edited, opening] {
            XCTAssertThrowsError(try sessions.shortcutDestination(.resume(session: profile.id), in: catalog)) { error in
                guard case ShortcutFailure.draftAtRisk = error else { return XCTFail("Expected a draft refusal") }
            }
        }
        XCTAssertEqual(connection.draft.text, "unfinished")
        XCTAssertNil(sessions.current)
        XCTAssertTrue(sessions.contains(oldest))
        XCTAssertEqual(try sessions.shortcutDestination(.resume(session: other.id), in: catalog).profile, other)
    }

    func testAnOpenThatEndsNoDraftAsksNothing() throws {
        let (sessions, oldest, other, opening, _) = try staged("")
        XCTAssertNil(DraftLossQuestion.open(opening: opening, request: request(), in: sessions),
                     "The least recent session's draft is empty, so nothing would be lost")
        XCTAssertNil(DraftLossQuestion.open(opening: oldest, request: request(), in: sessions),
                     "A retained session ends nothing")
        XCTAssertNil(DraftLossQuestion.open(opening: other, request: request(), in: sessions))
        XCTAssertFalse(sessions.contains(opening), "Asking opens nothing")
    }

    func testAThirdOpenNamesTheDraftItWouldDiscardWithoutOpening() throws {
        let (sessions, oldest, other, opening, oldestConnection) = try staged()
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: opening, request: request(), in: sessions))
        XCTAssertEqual(question.opening, opening)
        XCTAssertEqual(question.victim, oldest)
        XCTAssertEqual(question.loss?.ending, .eviction)
        XCTAssertEqual(question.loss?.text, "unfinished")
        XCTAssertTrue(sessions.contains(oldest), "Asking discards no session")
        XCTAssertTrue(sessions.contains(other))
        XCTAssertFalse(sessions.contains(opening), "Asking creates no connection for the session it would open")
        XCTAssertNil(sessions.current, "Asking presents nothing")
        XCTAssertEqual(oldestConnection.draft.text, "unfinished", "Asking discards no draft")
        XCTAssertEqual(DraftLossQuestion.open(opening: opening, request: request(), in: sessions), question,
                       "Asking twice names the same answer")
        XCTAssertTrue(question.stillApplies(in: sessions))
    }

    func testTheQuestionNamesTheSessionTheDraftAndItsPane() throws {
        let (sessions, _, _, opening, oldestConnection) = try staged("")
        let pane = destination("api-1")
        oldestConnection.draft.open(at: pane)
        oldestConnection.draft.text = "unfinished"
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: opening, request: request(), in: sessions))
        XCTAssertEqual(question.title, "Open docs and discard a draft?")
        XCTAssertEqual(question.confirmLabel, "Open and Discard")
        XCTAssertTrue(question.message.contains(
            "Opening eviction.invalid · docs ends the least recently used session, eviction.invalid · api, "
                + "and discards its unsent draft."), question.message)
        XCTAssertEqual(question.destination, pane.label, "The pane the draft was addressed to")
        XCTAssertTrue(question.message.contains(pane.label), question.message)
        XCTAssertTrue(question.message.contains("“unfinished”"), "A short draft arrives whole in the preview")
        XCTAssertFalse(question.message.contains("attachment"), "A text-only draft names no attachment")
    }

    func testALongDraftShowsOneBoundedLine() throws {
        let long = String(repeating: "review the parser ", count: 20) + "\nsecond line"
        let (sessions, _, _, opening, _) = try staged(long)
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: opening, request: request(), in: sessions))
        XCTAssertEqual(question.loss?.text, long, "The approval still names the whole draft")
        XCTAssertFalse(question.message.contains(long), "The whole draft never travels in the alert")
        XCTAssertFalse(question.message.contains("second line"), "A draft's own line break never reaches the message")
        XCTAssertTrue(question.message.contains("…"), "The preview stops at one bounded line")
    }

    func testAnAttachmentIsNamedWhenOnlyItWouldGo() throws {
        let sessions = SceneSessions()
        let oldest = try profile("api"), other = try profile("web"), opening = try profile("docs")
        let oldestConnection = sessions.connection(for: oldest)
        _ = sessions.connection(for: other)
        let file = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try Data([0, 23, 255]).write(to: file)
        defer { try? FileManager.default.removeItem(at: file) }
        oldestConnection.draft.file = try DraftFile(url: file)
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: opening, request: request(), in: sessions))
        XCTAssertNotNil(question.loss?.attachment)
        XCTAssertTrue(question.message.contains("An attachment goes with it."), question.message)
        XCTAssertFalse(question.message.contains("“"), "An attachment-only draft quotes no text")
    }

    func testAChangedDraftRefusesTheAnswerAndAsksAgainOnTheCurrentText() throws {
        let (sessions, oldest, other, opening, oldestConnection) = try staged()
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: opening, request: request(), in: sessions))
        oldestConnection.draft.text = "a newer sentence"
        XCTAssertFalse(question.stillApplies(in: sessions), "The answer was given for text that has changed")
        let again = try XCTUnwrap(question.askedAgain(in: sessions))
        XCTAssertNotEqual(again, question, "The refused answer is not the question asked next")
        XCTAssertEqual(again.loss?.text, "a newer sentence")
        XCTAssertEqual(again.opening, opening)
        XCTAssertTrue(again.stillApplies(in: sessions))
        XCTAssertTrue(sessions.contains(oldest), "A refused answer discards nothing")
        XCTAssertTrue(sessions.contains(other))
        XCTAssertEqual(oldestConnection.draft.text, "a newer sentence")
    }

    func testAnEmptiedDraftLeavesNothingToAskAndOpensNothingOnTheOldAnswer() throws {
        let (sessions, oldest, _, opening, oldestConnection) = try staged()
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: opening, request: request(), in: sessions))
        oldestConnection.draft.text = ""
        XCTAssertFalse(question.stillApplies(in: sessions))
        XCTAssertNil(question.askedAgain(in: sessions), "No draft is left, so nothing is asked again")
        XCTAssertTrue(sessions.contains(oldest), "A refused answer discards no session")
        XCTAssertFalse(sessions.contains(opening), "A refused answer opens nothing, even with no draft left")
        XCTAssertNil(sessions.current, "A refused answer presents nothing")
    }

    func testAQuestionOpensOnlyWhileTheCatalogStillSavesIt() throws {
        let (sessions, _, other, opening, _) = try staged()
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: opening, request: request(), in: sessions))
        XCTAssertFalse(question.stillSaved(in: [other]), "A removed session fails closed")
        XCTAssertFalse(question.stillSaved(in: []), "An empty catalog fails closed")
        var edited = opening
        edited.session = "docs-2"
        XCTAssertFalse(question.stillSaved(in: [edited]),
                       "An edit under the same saved ID is a different open, so the answer no longer applies")
        XCTAssertTrue(question.stillSaved(in: [other, opening]))
        XCTAssertTrue(question.stillSaved(in: [opening, other]), "The catalog's order is not part of the session")
    }

    func testAnotherSessionBecomingTheVictimRefusesTheAnswer() throws {
        let (sessions, _, other, opening, _) = try staged()
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: opening, request: request(), in: sessions))
        // Revisiting the oldest session moves it to the newest end, so the other one is next to go.
        _ = sessions.connection(for: try XCTUnwrap(question.victim))
        XCTAssertFalse(question.stillApplies(in: sessions), "The question names a session that no longer ends")
        XCTAssertNil(question.askedAgain(in: sessions),
                     "The new victim holds no draft, so nothing is left to ask")
        XCTAssertTrue(sessions.contains(other))
    }

    func testConfirmingOpensTheIntendedSessionAndEndsTheNamedDraft() throws {
        let (sessions, oldest, other, opening, oldestConnection) = try staged()
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: opening, request: request(), in: sessions))
        XCTAssertTrue(question.stillApplies(in: sessions))
        let target = try XCTUnwrap(question.opening)
        let request = try XCTUnwrap(question.request)
        let presentation = sessions.open(target, agent: request.agent)
        XCTAssertEqual(presentation.connection.profile, opening)
        XCTAssertFalse(sessions.contains(oldest), "The confirmed open ended the session the question named")
        XCTAssertTrue(oldestConnection.draft.isEmpty, "Its draft went with it")
        XCTAssertTrue(sessions.contains(other), "The other retained session keeps its place")
    }

    /// The saved session under a name it no longer has. The edit keeps the saved identity, so
    /// opening it reuses the session and retires the connection under the old name.
    private func renamed(_ saved: HostProfile, to session: String) -> HostProfile {
        var edited = saved
        edited.session = session
        return edited
    }

    func testOpeningAnEditedProfileAsksAboutItsOlderConnectionsDraft() throws {
        let (sessions, saved, other, _, oldestConnection) = try staged()
        let edited = renamed(saved, to: "api-2")
        XCTAssertEqual(edited.id, saved.id, "The edit keeps the saved session's identity")
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: edited, request: request(), in: sessions))
        XCTAssertEqual(question.opening, edited, "The question names the edit the person tapped")
        XCTAssertEqual(question.victim, saved, "It names the older connection the edit retires")
        XCTAssertEqual(question.loss?.ending, .replacement)
        XCTAssertEqual(question.loss?.text, "unfinished")
        XCTAssertNil(sessions.eviction(opening: edited), "An edit retires without reaching the capacity limit")
        XCTAssertTrue(sessions.contains(saved), "Asking retires nothing")
        XCTAssertTrue(sessions.contains(other))
        XCTAssertFalse(sessions.contains(edited), "Asking opens nothing")
        XCTAssertNil(sessions.current, "Asking presents nothing")
        XCTAssertEqual(oldestConnection.draft.text, "unfinished", "Asking discards no draft")
        XCTAssertTrue(question.stillApplies(in: sessions))
        XCTAssertEqual(DraftLossQuestion.open(opening: edited, request: request(), in: sessions), question,
                       "Asking twice names the same answer")
    }

    func testTheEditQuestionNamesTheOlderConnectionAndItsDraft() throws {
        let (sessions, saved, _, _, oldestConnection) = try staged("")
        let pane = destination("api-1")
        oldestConnection.draft.open(at: pane)
        oldestConnection.draft.text = "unfinished"
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: renamed(saved, to: "api-2"),
                                                            request: request(), in: sessions))
        XCTAssertEqual(question.title, "Open api-2 and discard a draft?")
        XCTAssertEqual(question.confirmLabel, "Open and Discard")
        XCTAssertTrue(question.message.contains(
            "Opening eviction.invalid · api-2 ends the older connection to eviction.invalid · api "
                + "and discards its unsent draft."), question.message)
        XCTAssertFalse(question.message.contains("Spaceport keeps"),
                       "An edit ends no capacity, so its question claims no limit")
        XCTAssertEqual(question.destination, pane.label, "The pane the draft was addressed to")
        XCTAssertTrue(question.message.contains(pane.label), question.message)
        XCTAssertTrue(question.message.contains("“unfinished”"))
    }

    func testAnEditWhoseOlderConnectionHoldsNoDraftAsksNothing() throws {
        let (sessions, saved, _, _, _) = try staged("")
        let edited = renamed(saved, to: "api-2")
        XCTAssertNotNil(sessions.replaced(for: edited), "The edit still retires the older connection")
        XCTAssertNil(DraftLossQuestion.open(opening: edited, request: request(), in: sessions),
                     "Nothing would be lost, so the open proceeds without a question")
    }

    func testAChangedDraftRefusesTheEditQuestionAndAsksAgainOnTheCurrentText() throws {
        let (sessions, saved, _, _, oldestConnection) = try staged()
        let edited = renamed(saved, to: "api-2")
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: edited, request: request(), in: sessions))
        oldestConnection.draft.text = "a newer sentence"
        XCTAssertFalse(question.stillApplies(in: sessions), "The answer was given for text that has changed")
        let again = try XCTUnwrap(question.askedAgain(in: sessions))
        XCTAssertNotEqual(again, question, "The refused answer is not the question asked next")
        XCTAssertEqual(again.loss?.ending, .replacement, "The fresh question names the same ending")
        XCTAssertEqual(again.loss?.text, "a newer sentence")
        XCTAssertTrue(again.stillApplies(in: sessions))
        XCTAssertTrue(sessions.contains(saved), "A refused answer retires nothing")
        XCTAssertFalse(sessions.contains(edited), "A refused answer opens nothing")
    }

    func testConfirmingTheEditQuestionOpensTheSavedSessionAndEndsTheOlderDraft() throws {
        let (sessions, saved, other, _, oldestConnection) = try staged()
        let edited = renamed(saved, to: "api-2")
        let question = try XCTUnwrap(DraftLossQuestion.open(opening: edited, request: request(), in: sessions))
        XCTAssertTrue(question.stillApplies(in: sessions))
        let opening = try XCTUnwrap(question.opening)
        let request = try XCTUnwrap(question.request)
        let presentation = sessions.open(opening, agent: request.agent)
        XCTAssertEqual(presentation.connection.profile, edited)
        XCTAssertFalse(sessions.contains(saved), "The confirmed open retired the older connection")
        XCTAssertTrue(oldestConnection.draft.isEmpty, "Its draft went with it")
        XCTAssertTrue(sessions.contains(other), "The other retained session keeps its place")
    }
}
