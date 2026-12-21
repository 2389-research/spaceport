// ABOUTME: Checks the question an explicit saved-host removal reads before its catalog write.
// ABOUTME: Binds the answer to the exact host, its saved sessions and every local draft at risk.
import XCTest
@testable import SpaceportMobile

@MainActor
final class HostRemovalPreflightTests: XCTestCase {
    private func profile(_ name: String, host: String = "removal.invalid") throws -> HostProfile {
        try HostProfile.make(hostname: host, port: "22", username: "test", session: name, login: .password)
    }

    private func temporaryStore() throws -> (store: ProfileStore, defaults: UserDefaults, suite: String) {
        let suite = "spaceport.mobile.host-removal.\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        return (ProfileStore(defaults: defaults), defaults, suite)
    }

    /// Saves one host that groups `names`, then reads it back as the row a details screen shows and
    /// the saved sessions it groups, in the order the catalog lists them.
    private func saveHost(_ names: [String], as hostname: String = "removal.invalid",
                          in store: ProfileStore) throws -> (host: SavedHost, profiles: [HostProfile]) {
        for name in names { try store.save(try profile(name, host: hostname)) }
        let catalog = try store.catalog()
        return (try XCTUnwrap(catalog.hosts.first { $0.address.hostname == hostname }),
                catalog.profiles.filter { $0.hostname == hostname })
    }

    private func group(_ profiles: [HostProfile]) -> [HostProfile] {
        profiles.sorted { $0.id.uuidString < $1.id.uuidString }
    }

    func testAHostWhoseRetainedSessionsHoldNoDraftAsksNothing() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let connection = sessions.connection(for: saved.profiles[0])
        XCTAssertNil(sessions.removalQuestion(removing: saved.host, from: try store.catalog()),
                     "Empty drafts leave the plain dialog to write at once")
        connection.draft.text = " \n"
        XCTAssertNotNil(sessions.removalQuestion(removing: saved.host, from: try store.catalog()),
                        "Whitespace is still text the person typed")
        connection.draft.text = ""
        XCTAssertNil(sessions.removalQuestion(removing: saved.host, from: try store.catalog()))
        let unopened = try saveHost(["C"], as: "unopened.invalid", in: store)
        XCTAssertNil(sessions.removalQuestion(removing: unopened.host, from: try store.catalog()),
                     "A host the scene retains no session for loses nothing")
        XCTAssertFalse(unopened.profiles.contains { sessions.contains($0) },
                       "Reading a question opens no connection")
    }

    func testTheQuestionNamesTheHostItsSessionsAndEachRetainedDraft() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B", "C"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        // The scene keeps two connections, so the third saved session goes without a draft.
        let first = sessions.connection(for: saved.profiles[0])
        let second = sessions.connection(for: saved.profiles[1])
        first.draft.text = "first unsent"
        second.draft.text = "second unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(removing: saved.host,
                                                               from: try store.catalog()))
        XCTAssertEqual(question.host, saved.host, "The question names the saved host the write removes")
        XCTAssertEqual(question.profiles, group(saved.profiles),
                       "The question names every saved session the host groups")
        XCTAssertEqual(question.losses.map(\.session),
                       group([first.profile, second.profile]).map(\.id),
                       "One loss per retained connection holding a draft, in the group's order")
        XCTAssertEqual(question.losses.map(\.ending), [.removal, .removal])
        for connection in [first, second] {
            let loss = try XCTUnwrap(question.losses.first { $0.session == connection.profile.id })
            XCTAssertEqual(loss, connection.draftLoss(on: .removal),
                           "Each loss is that connection's own removal loss")
            XCTAssertEqual(loss.owner, connection.draftOwner)
        }
        XCTAssertEqual(question.losses.first { $0.session == first.profile.id }?.text, "first unsent")
        XCTAssertEqual(question.losses.first { $0.session == second.profile.id }?.text, "second unsent")
    }

    func testAnEditedDraftRefusesTheAnswerAndAsksAboutTheCurrentDrafts() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let first = sessions.connection(for: saved.profiles[0])
        let second = sessions.connection(for: saved.profiles[1])
        first.draft.text = "unsent"
        second.draft.text = "still mine"
        let question = try XCTUnwrap(sessions.removalQuestion(removing: saved.host,
                                                               from: try store.catalog()))
        first.draft.text = "unsent, then ship"
        XCTAssertFalse(question.stillApplies(in: sessions),
                       "An edit after the question refuses the answer")
        let asked = try XCTUnwrap(question.askedAgain(in: sessions, from: try store.catalog()))
        XCTAssertEqual(asked.host, question.host)
        XCTAssertEqual(asked.profiles, question.profiles)
        XCTAssertEqual(asked.losses.first { $0.session == first.profile.id }?.text, "unsent, then ship")
        XCTAssertEqual(asked.losses.first { $0.session == second.profile.id },
                       question.losses.first { $0.session == second.profile.id },
                       "The draft the person did not edit keeps its exact loss")
        XCTAssertNotEqual(asked.losses, question.losses)
        XCTAssertTrue(asked.stillApplies(in: sessions),
                      "The fresh question is the one that may be written")
        XCTAssertTrue(sessions.contains(first.profile), "Refusing writes nothing and discards nothing")
        XCTAssertEqual(first.draft.text, "unsent, then ship")
    }

    func testADraftTypedAfterTheQuestionRefusesTheAnswer() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let first = sessions.connection(for: saved.profiles[0])
        let second = sessions.connection(for: saved.profiles[1])
        first.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(removing: saved.host,
                                                               from: try store.catalog()))
        XCTAssertEqual(question.losses.map(\.session), [first.profile.id])
        second.draft.text = "typed later"
        XCTAssertFalse(question.stillApplies(in: sessions),
                       "A draft that joined the batch would go unnamed, so the answer is stale")
        let asked = try XCTUnwrap(question.askedAgain(in: sessions, from: try store.catalog()))
        XCTAssertEqual(asked.losses.map(\.session), group([first.profile, second.profile]).map(\.id))
    }

    func testDraftsThatLeftRefuseTheAnswerAndAskNothing() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let first = sessions.connection(for: saved.profiles[0])
        let second = sessions.connection(for: saved.profiles[1])
        first.draft.text = "unsent"
        second.draft.text = "still mine"
        let question = try XCTUnwrap(sessions.removalQuestion(removing: saved.host,
                                                               from: try store.catalog()))
        first.draft.text = ""
        second.draft.text = ""
        XCTAssertFalse(question.stillApplies(in: sessions))
        XCTAssertNil(question.askedAgain(in: sessions, from: try store.catalog()),
                     "Nothing would go, so nothing is asked again")
        XCTAssertTrue(sessions.contains(first.profile))
        XCTAssertTrue(sessions.contains(second.profile))
    }

    func testARecreatedConnectionRefusesAnIdenticalBatchAnswer() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let elsewhere = try saveHost(["C"], as: "elsewhere.invalid", in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let first = sessions.connection(for: saved.profiles[0])
        _ = sessions.connection(for: saved.profiles[1])
        first.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(removing: saved.host,
                                                               from: try store.catalog()))
        _ = sessions.connection(for: elsewhere.profiles[0])
        XCTAssertFalse(sessions.contains(saved.profiles[0]),
                       "The two-session cap ended the connection the question named")
        let recreated = sessions.connection(for: saved.profiles[0])
        recreated.draft.text = "unsent"
        XCTAssertFalse(question.stillApplies(in: sessions),
                       "A recreated connection's identical draft is not the draft the person saw")
        let asked = try XCTUnwrap(question.askedAgain(in: sessions, from: try store.catalog()))
        XCTAssertEqual(asked.losses.first?.text, "unsent")
        XCTAssertEqual(asked.losses.first?.owner, recreated.draftOwner,
                       "The fresh question names the draft that exists now")
        XCTAssertNotEqual(asked.losses, question.losses)
    }

    func testAChangedHostRowFailsClosed() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let connection = sessions.connection(for: saved.profiles[0])
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(removing: saved.host,
                                                               from: try store.catalog()))
        XCTAssertTrue(question.stillSaved(in: try store.catalog()))
        try store.recordObserved(profile: saved.profiles[0],
                                 snapshot: SessionStatusSnapshot(seenAt: Date(timeIntervalSince1970: 0),
                                                                 blocked: 0, working: 0, hasIdle: true,
                                                                 location: []))
        XCTAssertTrue(question.stillSaved(in: try store.catalog()),
                      "A recorded observation changes neither the row nor its sessions")
        try store.tagHost(saved.host.id, text: "work")
        XCTAssertFalse(question.stillSaved(in: try store.catalog()),
                       "A re-tagged row is not the row the person answered about")
        try store.removeHost(saved.host.id)
        XCTAssertFalse(question.stillSaved(in: try store.catalog()))
        XCTAssertTrue(question.stillApplies(in: sessions), "Only the catalog check refuses here")
        XCTAssertEqual(connection.draft.text, "unsent")
    }

    func testAnEditedSessionInTheGroupFailsClosed() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let connection = sessions.connection(for: saved.profiles[0])
        connection.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(removing: saved.host,
                                                               from: try store.catalog()))
        try store.saveSession(on: saved.host.id, id: saved.profiles[0].id, name: "A-renamed")
        XCTAssertFalse(question.stillSaved(in: try store.catalog()),
                       "The write would remove a session the person never saw")
        XCTAssertEqual(try store.catalog().profiles.count, saved.profiles.count,
                       "The renamed session stays in the host's group")
        XCTAssertTrue(question.stillApplies(in: sessions),
                      "The draft itself is unchanged, so only the catalog check refuses")
    }

    func testTheWriteRetiresExactlyTheDraftTheQuestionNamed() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let elsewhere = try saveHost(["D"], as: "other.invalid", in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let removed = sessions.connection(for: saved.profiles[0])
        removed.draft.text = "unsent"
        let kept = sessions.connection(for: elsewhere.profiles[0])
        kept.draft.text = "still mine"
        let question = try XCTUnwrap(sessions.removalQuestion(removing: saved.host,
                                                               from: try store.catalog()))
        XCTAssertEqual(question.losses.map(\.session), [removed.profile.id])
        try store.removeHost(saved.host.id)
        let written = try store.load()
        XCTAssertEqual(sessions.retirements(applying: written)?.losses, question.losses,
                       "The write discards exactly the drafts the question named")
        sessions.reconcile(written)
        XCTAssertFalse(sessions.contains(removed.profile), "The removed host's connection ends")
        XCTAssertTrue(removed.draft.isEmpty, "And it takes its draft")
        XCTAssertNil(sessions.removalQuestion(removing: saved.host, from: try store.catalog()),
                     "Nothing is left to ask about")
        XCTAssertTrue(sessions.contains(kept.profile), "Another host keeps its connection")
        XCTAssertEqual(kept.draft.text, "still mine")
    }

    func testCancellingKeepsTheHostTheSessionsAndTheirDrafts() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let first = sessions.connection(for: saved.profiles[0])
        first.draft.text = "unsent"
        let question = try XCTUnwrap(sessions.removalQuestion(removing: saved.host,
                                                               from: try store.catalog()))
        // Cancel answers nothing, so no write and no answer run; the next press names the same
        // question and a reload of the unchanged catalog keeps every draft.
        sessions.reconcile(try store.load())
        XCTAssertEqual(sessions.removalQuestion(removing: saved.host, from: try store.catalog()),
                       question)
        XCTAssertEqual(try store.load(), saved.profiles, "Nothing was written")
        XCTAssertTrue(sessions.contains(first.profile))
        XCTAssertEqual(first.draft.text, "unsent")
    }
}
