// ABOUTME: Checks that ending a session asks about its unsent draft and refuses a stale answer.
// ABOUTME: Exercises the real retained-session pair and the session's only draft store.
import SwiftUI
import UIKit
import XCTest
@testable import SpaceportMobile

@MainActor
final class DraftLossTests: XCTestCase {
    private func profile(_ name: String) throws -> HostProfile {
        try HostProfile.make(hostname: "draft-loss.invalid", port: "22", username: "test", session: name, login: .password)
    }

    func testTwoParkedSessionsKeepSeparateDraftsAndEvictNothing() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B")
        let first = owner.connection(for: a)
        let second = owner.connection(for: b)
        first.draft.text = "one"
        second.draft.text = "two"
        XCTAssertNil(owner.evicted(for: a), "Reopening a retained session ends nothing")
        XCTAssertNil(owner.evicted(for: b))
        XCTAssertEqual(first.draftLoss(on: .leave)?.session, a.id)
        XCTAssertEqual(second.draftLoss(on: .leave)?.session, b.id)
        XCTAssertEqual(first.draft.text, "one")
        XCTAssertEqual(second.draft.text, "two")
    }

    func testAThirdSessionNamesTheOldestDirtyDraftItWouldDiscard() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = owner.connection(for: a)
        let second = owner.connection(for: b)
        first.draft.text = "unfinished"
        let evicted = try XCTUnwrap(owner.evicted(for: c))
        XCTAssertTrue(evicted === first, "The pair evicts its oldest session, not the dirtiest")
        XCTAssertNil(second.draftLoss(on: .eviction), "An empty draft asks nothing")
        let loss = try XCTUnwrap(evicted.draftLoss(on: .eviction))
        XCTAssertEqual(loss.session, a.id)
        XCTAssertEqual(loss.ending, .eviction)
        XCTAssertEqual(loss.text, "unfinished")
        XCTAssertTrue(loss.stillApplies(to: first))
    }

    func testCancellingTheEvictionQuestionKeepsBothSessionsAndTheDraft() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = owner.connection(for: a)
        first.draft.text = "unfinished"
        _ = owner.connection(for: b)
        let loss = try XCTUnwrap(owner.evicted(for: c)?.draftLoss(on: .eviction))
        // Asking is read-only, so a cancelled question names the same session next time.
        XCTAssertEqual(owner.evicted(for: c)?.draftLoss(on: .eviction), loss)
        XCTAssertTrue(owner.contains(a))
        XCTAssertTrue(owner.contains(b))
        XCTAssertEqual(first.draft.text, "unfinished")
        XCTAssertTrue(loss.stillApplies(to: first))
    }

    func testWithoutAConfirmationAThirdSessionStillDiscardsTheDraft() throws {
        // Home asks first. This lower-level call performs the eviction without asking.
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = owner.connection(for: a)
        first.draft.text = "unfinished"
        _ = owner.connection(for: b)
        XCTAssertNotNil(first.draftLoss(on: .eviction))
        _ = owner.connection(for: c)
        XCTAssertFalse(owner.contains(a))
        XCTAssertTrue(first.draft.isEmpty)
    }

    func testOpeningAThirdSessionPreflightsTheLossWithoutEndingAnything() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = owner.connection(for: a)
        let second = owner.connection(for: b)
        first.draft.text = "unfinished"
        let approval = try XCTUnwrap(owner.eviction(opening: c))
        XCTAssertEqual(approval.opening, c, "The answer names the session the person meant to open")
        XCTAssertEqual(approval.loss.session, a.id)
        XCTAssertEqual(approval.loss.ending, .eviction)
        XCTAssertEqual(approval.loss.text, "unfinished")
        XCTAssertNil(owner.eviction(opening: a), "A retained session ends nothing")
        XCTAssertNil(owner.eviction(opening: b))
        XCTAssertTrue(owner.contains(a), "Asking opens nothing")
        XCTAssertTrue(owner.contains(b))
        XCTAssertFalse(owner.contains(c))
        XCTAssertEqual(first.draft.text, "unfinished")
        XCTAssertTrue(second.draft.isEmpty)
        XCTAssertEqual(owner.eviction(opening: c), approval, "Asking twice names the same answer")
        XCTAssertTrue(owner.stillEvicts(approval, opening: c))
    }

    func testACleanOldestSessionAsksNothingBeforeItGoes() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        _ = owner.connection(for: a)
        _ = owner.connection(for: b)
        XCTAssertNil(owner.eviction(opening: c), "An empty draft asks nothing")
    }

    func testAnotherIntendedSessionCannotReuseTheApproval() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C"), d = try profile("D")
        let first = owner.connection(for: a)
        _ = owner.connection(for: b)
        first.draft.text = "unfinished"
        let approval = try XCTUnwrap(owner.eviction(opening: c))
        let other = try XCTUnwrap(owner.eviction(opening: d))
        XCTAssertEqual(other.loss, approval.loss, "Both would discard the same victim draft")
        XCTAssertNotEqual(other, approval)
        XCTAssertFalse(owner.stillEvicts(approval, opening: d),
                       "An approval for one session never opens another")
        XCTAssertTrue(owner.stillEvicts(approval, opening: c))
    }

    func testAnEditToTheIntendedProfileMakesTheApprovalStale() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B")
        let c = try profile("C")
        let first = owner.connection(for: a)
        _ = owner.connection(for: b)
        first.draft.text = "unfinished"
        let approval = try XCTUnwrap(owner.eviction(opening: c))
        let edited = try HostProfile.make(id: c.id, hostname: "draft-loss.invalid", port: "22",
                                          username: "test", session: "C-renamed", login: .password)
        XCTAssertEqual(edited.id, c.id, "The edit keeps the saved session's identity")
        XCTAssertFalse(owner.stillEvicts(approval, opening: edited),
                       "An edited profile is not the session the person agreed to open")
        XCTAssertTrue(owner.stillEvicts(approval, opening: c))
    }

    func testAnEditedVictimDraftMakesTheApprovalStale() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = owner.connection(for: a)
        _ = owner.connection(for: b)
        first.draft.text = "unfinished"
        let approval = try XCTUnwrap(owner.eviction(opening: c))
        first.draft.text = "unfinished, then ship"
        XCTAssertFalse(owner.stillEvicts(approval, opening: c))
        first.draft.text = "unfinished"
        XCTAssertTrue(owner.stillEvicts(approval, opening: c), "Restoring the text revives the same answer")
        first.draft.text = ""
        XCTAssertNil(owner.eviction(opening: c), "An emptied draft asks nothing")
        XCTAssertFalse(owner.stillEvicts(approval, opening: c))
    }

    func testAReorderedVictimMakesTheApprovalStale() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = owner.connection(for: a)
        let second = owner.connection(for: b)
        first.draft.text = "unfinished"
        second.draft.text = "later"
        let approval = try XCTUnwrap(owner.eviction(opening: c))
        XCTAssertEqual(approval.loss.session, a.id)
        _ = owner.connection(for: a)
        let moved = try XCTUnwrap(owner.eviction(opening: c))
        XCTAssertEqual(moved.loss.session, b.id, "Reopening the oldest session makes the other one oldest")
        XCTAssertEqual(moved.loss.text, "later")
        XCTAssertFalse(owner.stillEvicts(approval, opening: c),
                       "The approved session is no longer the victim")
        XCTAssertTrue(owner.stillEvicts(moved, opening: c))
        XCTAssertTrue(owner.contains(a))
        XCTAssertTrue(owner.contains(b))
    }

    func testOpeningAnEditedProfileNamesTheDraftItsOlderConnectionWouldDiscard() throws {
        let owner = SceneSessions()
        let saved = try profile("A")
        let older = owner.connection(for: saved)
        let pane = InputTarget(connection: 1, bootId: "boot", paneId: "one", popupId: nil)
        older.draft.open(at: DraftDestination(target: pane, workspaces: [], tabs: [], panes: []))
        older.draft.text = "unfinished"
        let edited = try HostProfile.make(id: saved.id, hostname: "draft-loss.invalid", port: "22",
                                          username: "test", session: "A-renamed", login: .password)
        XCTAssertEqual(edited.id, saved.id, "The edit keeps the saved session's identity")
        XCTAssertNotEqual(edited, saved)
        XCTAssertTrue(owner.replaced(for: edited) === older)
        let approval = try XCTUnwrap(owner.replacement(opening: edited))
        XCTAssertEqual(approval.opening, edited, "The answer names the profile the person meant to open")
        XCTAssertEqual(approval.loss.session, saved.id)
        XCTAssertEqual(approval.loss.owner, older.draftOwner)
        XCTAssertEqual(approval.loss.ending, .replacement)
        XCTAssertEqual(approval.loss.pane, DraftPane(pane))
        XCTAssertEqual(approval.loss.text, "unfinished")
        XCTAssertNotEqual(older.draftLoss(on: .eviction), approval.loss,
                          "An eviction answer is not a replacement answer")
        XCTAssertNotEqual(older.draftLoss(on: .leave), approval.loss)
        XCTAssertNil(owner.eviction(opening: edited), "A replaced connection is not a capacity eviction")
        XCTAssertNil(owner.replacement(opening: saved), "A retained session replaces nothing")
        XCTAssertNil(owner.replaced(for: saved))
        XCTAssertTrue(owner.contains(saved), "Asking retires nothing")
        XCTAssertEqual(older.draft.text, "unfinished")
        XCTAssertEqual(owner.replacement(opening: edited), approval, "Asking twice names the same answer")
        XCTAssertTrue(owner.stillReplaces(approval, opening: edited))
    }

    func testACleanOlderConnectionAsksNothingBeforeAnEditReplacesIt() throws {
        let owner = SceneSessions()
        let saved = try profile("A")
        _ = owner.connection(for: saved)
        let edited = try HostProfile.make(id: saved.id, hostname: "draft-loss.invalid", port: "22",
                                          username: "test", session: "A-renamed", login: .password)
        XCTAssertNotNil(owner.replaced(for: edited), "The edit still retires the older connection")
        XCTAssertNil(owner.replacement(opening: edited), "An empty draft asks nothing")
    }

    func testAnotherEditOfTheSameSavedSessionCannotReuseTheReplacement() throws {
        let owner = SceneSessions()
        let saved = try profile("A")
        let older = owner.connection(for: saved)
        older.draft.text = "unfinished"
        let renamed = try HostProfile.make(id: saved.id, hostname: "draft-loss.invalid", port: "22",
                                           username: "test", session: "A-renamed", login: .password)
        let moved = try HostProfile.make(id: saved.id, hostname: "draft-loss.invalid", port: "22",
                                         username: "test", session: "A-moved", login: .password)
        let approval = try XCTUnwrap(owner.replacement(opening: renamed))
        let other = try XCTUnwrap(owner.replacement(opening: moved))
        XCTAssertEqual(other.loss, approval.loss, "Both edits would discard the same victim draft")
        XCTAssertNotEqual(other, approval)
        XCTAssertFalse(owner.stillReplaces(approval, opening: moved),
                       "An approval for one edit never opens another")
        XCTAssertTrue(owner.stillReplaces(approval, opening: renamed))
    }

    func testAnEditedVictimDraftMakesTheReplacementStale() throws {
        let owner = SceneSessions()
        let saved = try profile("A")
        let older = owner.connection(for: saved)
        older.draft.text = "unfinished"
        let edited = try HostProfile.make(id: saved.id, hostname: "draft-loss.invalid", port: "22",
                                          username: "test", session: "A-renamed", login: .password)
        let approval = try XCTUnwrap(owner.replacement(opening: edited))
        older.draft.text = "unfinished, then ship"
        XCTAssertFalse(owner.stillReplaces(approval, opening: edited))
        older.draft.text = "unfinished"
        XCTAssertTrue(owner.stillReplaces(approval, opening: edited),
                      "Restoring the text revives the same answer")
        older.draft.text = ""
        XCTAssertNil(owner.replacement(opening: edited), "An emptied draft asks nothing")
        XCTAssertFalse(owner.stillReplaces(approval, opening: edited))
    }

    func testWithoutAConfirmationOpeningAnEditedProfileStillDiscardsTheDraft() throws {
        // The decision layer only names the loss; a caller that opens without asking still loses
        // the draft. Home asks through `DraftLossQuestion`, which is the caller's choice to make.
        let owner = SceneSessions()
        let saved = try profile("A")
        let older = owner.connection(for: saved)
        older.draft.text = "unfinished"
        let edited = try HostProfile.make(id: saved.id, hostname: "draft-loss.invalid", port: "22",
                                          username: "test", session: "A-renamed", login: .password)
        let approval = try XCTUnwrap(owner.replacement(opening: edited))
        XCTAssertFalse(owner.connection(for: edited) === older)
        XCTAssertFalse(owner.contains(saved))
        XCTAssertTrue(older.draft.isEmpty)
        XCTAssertTrue(owner.contains(edited))
        XCTAssertNil(owner.replacement(opening: edited), "The replacement already happened")
        XCTAssertFalse(owner.stillReplaces(approval, opening: edited), "The answered connection is gone")
    }

    func testARecreatedOlderConnectionNeverSatisfiesAnEarlierReplacement() throws {
        let owner = SceneSessions()
        let saved = try profile("A")
        let older = owner.connection(for: saved)
        older.draft.text = "unfinished"
        let edited = try HostProfile.make(id: saved.id, hostname: "draft-loss.invalid", port: "22",
                                          username: "test", session: "A-renamed", login: .password)
        let approval = try XCTUnwrap(owner.replacement(opening: edited))
        _ = owner.connection(for: edited)
        let recreated = owner.connection(for: saved)
        recreated.draft.text = "unfinished"
        let later = try XCTUnwrap(owner.replacement(opening: edited))
        XCTAssertEqual(later.loss.session, approval.loss.session)
        XCTAssertEqual(later.loss.ending, approval.loss.ending)
        XCTAssertEqual(later.loss.text, approval.loss.text)
        XCTAssertNotEqual(later.loss.owner, approval.loss.owner)
        XCTAssertNotEqual(later, approval, "The saved session's UUID alone is not a connection")
        XCTAssertFalse(owner.stillReplaces(approval, opening: edited),
                       "A recreated connection's identical draft is not the answered draft")
        XCTAssertTrue(owner.stillReplaces(later, opening: edited))
    }

    func testAReloadThatDropsASavedSessionNamesItsDraftBeforeItGoes() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = owner.connection(for: a)
        _ = owner.connection(for: b)
        let pane = InputTarget(connection: 1, bootId: "boot", paneId: "one", popupId: nil)
        first.draft.open(at: DraftDestination(target: pane, workspaces: [], tabs: [], panes: []))
        first.draft.text = "unfinished"
        let approval = try XCTUnwrap(owner.retirements(applying: [b]))
        XCTAssertEqual(approval.saved, [b], "The answer names the catalog the person agreed to apply")
        XCTAssertEqual(approval.losses.count, 1, "A kept saved session names no draft")
        let loss = try XCTUnwrap(approval.losses.first)
        XCTAssertEqual(loss.session, a.id)
        XCTAssertEqual(loss.owner, first.draftOwner)
        XCTAssertEqual(loss.ending, .removal)
        XCTAssertEqual(loss.pane, DraftPane(pane))
        XCTAssertEqual(loss.text, "unfinished")
        XCTAssertTrue(loss.stillApplies(to: first))
        XCTAssertNil(owner.retirements(applying: [a, b]), "An unchanged catalog retires no draft")
        XCTAssertTrue(owner.contains(a), "Asking retires nothing")
        XCTAssertEqual(first.draft.text, "unfinished")
        XCTAssertEqual(owner.retirements(applying: [b]), approval, "Asking twice names the same answer")
        XCTAssertTrue(owner.stillRetires(approval, applying: [b]))
        XCTAssertFalse(owner.stillRetires(approval, applying: [b, c]),
                       "A different saved catalog re-asks even while the same draft retires")
        XCTAssertFalse(owner.stillRetires(approval, applying: []),
                       "Dropping a second saved session is not the answer the person gave")
    }

    func testAReloadNamesTheDraftOfTheSessionOnScreen() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B")
        let presentation = owner.open(a, agent: nil)
        presentation.connection.draft.text = "unfinished"
        _ = owner.connection(for: b)
        let approval = try XCTUnwrap(owner.retirements(applying: [b]))
        XCTAssertEqual(approval.losses.map(\.session), [a.id], "The open session's draft is at risk too")
        owner.reconcile([b])
        XCTAssertNil(owner.current, "The reload ended the presentation")
        XCTAssertTrue(presentation.connection.draft.isEmpty)
    }

    func testAReloadNamesEveryDraftItWouldDiscardIncludingAnEditedSessions() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B")
        let first = owner.connection(for: a)
        let second = owner.connection(for: b)
        first.draft.text = "one"
        second.draft.text = "two"
        let edited = try HostProfile.make(id: b.id, hostname: "draft-loss.invalid", port: "22",
                                          username: "test", session: "B-renamed", login: .password)
        let approval = try XCTUnwrap(owner.retirements(applying: [edited]))
        XCTAssertEqual(approval.losses.count, 2, "Both retained connections retire")
        XCTAssertEqual(Set(approval.losses.map(\.session)), [a.id, b.id])
        XCTAssertEqual(Set(approval.losses.map(\.text)), ["one", "two"])
        XCTAssertEqual(approval.losses.first { $0.session == a.id }?.ending, .removal)
        XCTAssertEqual(approval.losses.first { $0.session == b.id }?.ending, .replacement,
                       "The saved session still names the ID, so the edit replaces its connection")
        XCTAssertEqual(approval.losses,
                       approval.losses.sorted { $0.session.uuidString < $1.session.uuidString },
                       "The preview reads the same however the connections were opened")
        let opened = try XCTUnwrap(owner.replacement(opening: edited))
        let editedLoss = try XCTUnwrap(approval.losses.first { $0.session == b.id })
        XCTAssertEqual(editedLoss, opened.loss,
                       "A reload and an open name the same draft, owner, content and ending")
        XCTAssertTrue(owner.contains(a), "Asking retires nothing")
        XCTAssertTrue(owner.contains(b))
        XCTAssertEqual(first.draft.text, "one")
        XCTAssertEqual(second.draft.text, "two")
    }

    func testACleanSessionRetiringUnderAReloadAsksNothing() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B")
        let first = owner.connection(for: a)
        _ = owner.connection(for: b)
        XCTAssertNil(owner.retirements(applying: []), "Neither empty draft asks anything")
        first.draft.text = "unfinished"
        let approval = try XCTUnwrap(owner.retirements(applying: []))
        XCTAssertEqual(approval.losses.map(\.session), [a.id], "The clean session retires without a question")
    }

    func testCancellingTheReloadQuestionKeepsEverySessionAndDraft() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B")
        let first = owner.connection(for: a)
        let second = owner.connection(for: b)
        first.draft.text = "one"
        second.draft.text = "two"
        let approval = try XCTUnwrap(owner.retirements(applying: []))
        // Asking is read-only, so a cancelled question names the same sessions next time.
        XCTAssertEqual(owner.retirements(applying: []), approval)
        XCTAssertEqual(approval.losses.map(\.text).sorted(), ["one", "two"])
        XCTAssertTrue(owner.contains(a))
        XCTAssertTrue(owner.contains(b))
        XCTAssertEqual(first.draft.text, "one")
        XCTAssertEqual(second.draft.text, "two")
        XCTAssertTrue(owner.stillRetires(approval, applying: []))
    }

    func testWithoutAConfirmationAReloadStillDiscardsEveryDraft() throws {
        // The decision layer only names the losses; no screen asks about a reload yet.
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B")
        let first = owner.connection(for: a)
        let second = owner.connection(for: b)
        first.draft.text = "one"
        second.draft.text = "two"
        XCTAssertNotNil(owner.retirements(applying: []))
        owner.reconcile([])
        XCTAssertFalse(owner.contains(a))
        XCTAssertFalse(owner.contains(b))
        XCTAssertTrue(first.draft.isEmpty)
        XCTAssertTrue(second.draft.isEmpty)
        XCTAssertNil(owner.retirements(applying: []), "The retiring sessions are already gone")
    }

    func testAnUnchangedSavedSessionIsNeverNamedByAReload() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C")
        let first = owner.connection(for: a)
        let second = owner.connection(for: b)
        first.draft.text = "one"
        second.draft.text = "two"
        let approval = try XCTUnwrap(owner.retirements(applying: [a, c]))
        XCTAssertEqual(approval.losses.map(\.session), [b.id], "Only the deleted session has a draft at risk")
        owner.reconcile([a, c])
        XCTAssertTrue(owner.connection(for: a) === first, "A kept saved session keeps its connection")
        XCTAssertEqual(first.draft.text, "one")
        XCTAssertFalse(owner.contains(b))
        XCTAssertTrue(second.draft.isEmpty)
    }

    func testReorderingRetainedSessionsOrTheCatalogKeepsTheSameAnswer() throws {
        let owner = SceneSessions()
        let a = try profile("A"), b = try profile("B"), c = try profile("C"), d = try profile("D")
        let first = owner.connection(for: a)
        let second = owner.connection(for: b)
        first.draft.text = "one"
        second.draft.text = "two"
        let approval = try XCTUnwrap(owner.retirements(applying: [c, d]))
        _ = owner.connection(for: a)
        XCTAssertEqual(owner.retirements(applying: [c, d]), approval,
                       "The retained order is not part of the answer")
        XCTAssertTrue(owner.stillRetires(approval, applying: [d, c]),
                      "The catalog's order is not part of the answer")
        first.draft.text = "one, revised"
        XCTAssertFalse(owner.stillRetires(approval, applying: [c, d]),
                       "An edit after the question is a stale answer")
        XCTAssertEqual(second.draft.text, "two")
    }

    func testARecreatedConnectionNeverSatisfiesAnEarlierReload() throws {
        let owner = SceneSessions()
        let a = try profile("A")
        let first = owner.connection(for: a)
        first.draft.text = "unfinished"
        let approval = try XCTUnwrap(owner.retirements(applying: []))
        owner.reconcile([])
        XCTAssertFalse(owner.contains(a))
        let recreated = owner.connection(for: a)
        recreated.draft.text = "unfinished"
        let later = try XCTUnwrap(owner.retirements(applying: []))
        XCTAssertEqual(later.losses.map(\.session), approval.losses.map(\.session))
        XCTAssertEqual(later.losses.map(\.text), approval.losses.map(\.text))
        XCTAssertEqual(later.losses.first?.ending, approval.losses.first?.ending)
        XCTAssertNotEqual(later.losses.first?.owner, approval.losses.first?.owner)
        XCTAssertNotEqual(later, approval, "The saved session's UUID alone is not a connection")
        XCTAssertFalse(owner.stillRetires(approval, applying: []),
                       "A recreated connection's identical draft is not the answered draft")
        XCTAssertTrue(owner.stillRetires(later, applying: []))
    }

    func testExplicitLeaveAsksOnlyWhileTheDraftIsNotEmpty() throws {
        let connection = MobileConnection(profile: try profile("A"))
        XCTAssertNil(connection.draftLoss(on: .leave))
        connection.draft.text = "unsent"
        let loss = try XCTUnwrap(connection.draftLoss(on: .leave))
        XCTAssertEqual(loss.session, connection.profile.id)
        XCTAssertEqual(loss.ending, .leave)
        XCTAssertTrue(loss.stillApplies(to: connection))
        XCTAssertNotEqual(connection.draftLoss(on: .eviction), loss, "An eviction answer is not a Disconnect answer")
        connection.leave()
        XCTAssertTrue(connection.draft.isEmpty)
        XCTAssertNil(connection.draftLoss(on: .leave))
        XCTAssertFalse(loss.stillApplies(to: connection), "An emptied draft no longer matches the answer")
    }

    func testBackgroundingParksWithoutAnEndingQuestion() throws {
        let owner = SceneSessions()
        let saved = try profile("A")
        let connection = owner.connection(for: saved)
        connection.draft.text = "half written"
        owner.scenePhaseChanged(.background)
        XCTAssertTrue(owner.contains(saved))
        XCTAssertEqual(connection.draft.text, "half written")
        XCTAssertNotNil(connection.draftLoss(on: .eviction), "Backgrounding answered nothing")
        for ending in DraftEnding.allCases {
            XCTAssertNotNil(connection.draftLoss(on: ending),
                            "Backgrounding is not an ending, so every ending still asks")
        }
    }

    func testAnEditOrANewRecipientMakesTheAnswerStale() throws {
        let connection = MobileConnection(profile: try profile("A"))
        let pane = InputTarget(connection: 1, bootId: "boot", paneId: "one", popupId: nil)
        connection.draft.open(at: DraftDestination(target: pane, workspaces: [], tabs: [], panes: []))
        connection.draft.text = "review this"
        let loss = try XCTUnwrap(connection.draftLoss(on: .leave))
        XCTAssertEqual(loss.pane, DraftPane(pane))
        XCTAssertTrue(loss.stillApplies(to: connection))
        connection.draft.text += " then ship"
        XCTAssertFalse(loss.stillApplies(to: connection), "An edit after the question is a stale answer")
        connection.draft.text = "review this"
        XCTAssertTrue(loss.stillApplies(to: connection), "Restoring the text revives the same answer")
        var other = pane
        other.paneId = "two"
        connection.draft.retarget(to: DraftDestination(target: other, workspaces: [], tabs: [], panes: []))
        XCTAssertFalse(loss.stillApplies(to: connection), "A new recipient is a different draft")
        connection.draft.retarget(to: DraftDestination(target: pane, workspaces: [], tabs: [], panes: []))
        XCTAssertTrue(loss.stillApplies(to: connection))
        var resumed = pane
        resumed.inputEpoch += 1
        connection.draft.open(at: DraftDestination(target: resumed, workspaces: [], tabs: [], panes: []))
        XCTAssertTrue(loss.stillApplies(to: connection), "A renewed input epoch authorizes the same pane")
    }

    func testAnIdenticalDraftOnAnotherSessionIsNotTheAnsweredDraft() throws {
        let answered = MobileConnection(profile: try profile("A"))
        let other = MobileConnection(profile: try profile("B"))
        let pane = InputTarget(connection: 1, bootId: "boot", paneId: "one", popupId: nil)
        let destination = DraftDestination(target: pane, workspaces: [], tabs: [], panes: [])
        answered.draft.open(at: destination)
        answered.draft.text = "deploy the staging build"
        other.draft.open(at: destination)
        other.draft.text = "deploy the staging build"
        let loss = try XCTUnwrap(answered.draftLoss(on: .leave))
        let elsewhere = try XCTUnwrap(other.draftLoss(on: .leave))
        XCTAssertEqual(loss.pane, elsewhere.pane)
        XCTAssertEqual(loss.attachment, elsewhere.attachment)
        XCTAssertEqual(loss.text, elsewhere.text)
        XCTAssertNotEqual(loss.session, elsewhere.session)
        XCTAssertEqual(elsewhere,
                       DraftLoss(session: other.profile.id, owner: other.draftOwner, ending: loss.ending,
                                 pane: loss.pane, attachment: loss.attachment, text: loss.text),
                       "Only the bound session and its owning connection separate the two identical drafts")
        XCTAssertFalse(loss.stillApplies(to: other),
                       "Another session's identical draft is not the answered draft")
        XCTAssertTrue(loss.stillApplies(to: answered))
    }

    func testARecreatedConnectionForTheSameSavedSessionRefusesAnIdenticalDraftAnswer() throws {
        let saved = try profile("A")
        let pane = InputTarget(connection: 1, bootId: "boot", paneId: "one", popupId: nil)
        let destination = DraftDestination(target: pane, workspaces: [], tabs: [], panes: [])
        let answered = MobileConnection(profile: saved)
        answered.draft.open(at: destination)
        answered.draft.text = "deploy the staging build"
        let loss = try XCTUnwrap(answered.draftLoss(on: .leave))
        let recreated = MobileConnection(profile: saved)
        recreated.draft.open(at: destination)
        recreated.draft.text = "deploy the staging build"
        let twin = try XCTUnwrap(recreated.draftLoss(on: .leave))
        XCTAssertEqual(twin.session, loss.session, "The saved session's UUID alone is not a connection")
        XCTAssertEqual(twin.pane, loss.pane)
        XCTAssertEqual(twin.attachment, loss.attachment)
        XCTAssertEqual(twin.text, loss.text)
        XCTAssertNotEqual(twin.owner, loss.owner)
        XCTAssertNotEqual(twin, loss)
        XCTAssertFalse(loss.stillApplies(to: recreated),
                       "A recreated connection's identical draft is not the answered draft")
        XCTAssertTrue(loss.stillApplies(to: answered), "The answered draft still matches its own connection")
    }

    func testAnAttachmentOnlyDraftIsNamedByItsIdentityNotItsBytes() throws {
        let renderer = UIGraphicsImageRenderer(size: CGSize(width: 4, height: 4))
        let png = renderer.pngData { context in
            UIColor.systemBlue.setFill()
            context.fill(CGRect(x: 0, y: 0, width: 4, height: 4))
        }
        let connection = MobileConnection(profile: try profile("A"))
        connection.draft.image = try DraftImage(data: png)
        let loss = try XCTUnwrap(connection.draftLoss(on: .leave))
        XCTAssertEqual(loss.attachment, connection.draft.image?.id)
        XCTAssertTrue(loss.stillApplies(to: connection))
        connection.draft.image = try DraftImage(data: png)
        XCTAssertNotEqual(loss.attachment, connection.draft.image?.id)
        XCTAssertFalse(loss.stillApplies(to: connection), "A replaced screenshot is a different draft")
    }
}
