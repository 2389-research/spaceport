// ABOUTME: Checks the preflight an explicit saved-host removal reads before its catalog write.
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

    func testAHostWhoseRetainedSessionsHoldNoDraftNeedsNoPreflight() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let connection = sessions.connection(for: saved.profiles[0])
        XCTAssertNil(sessions.removalPreflight(removing: saved.host, from: try store.catalog()),
                     "Empty drafts leave the plain dialog to write at once")
        connection.draft.text = " \n"
        XCTAssertNotNil(sessions.removalPreflight(removing: saved.host, from: try store.catalog()),
                        "Whitespace is still text the person typed")
        connection.draft.text = ""
        XCTAssertNil(sessions.removalPreflight(removing: saved.host, from: try store.catalog()))
        let unopened = try saveHost(["C"], as: "unopened.invalid", in: store)
        XCTAssertNil(sessions.removalPreflight(removing: unopened.host, from: try store.catalog()),
                     "A host the scene retains no session for loses nothing")
        XCTAssertFalse(unopened.profiles.contains { sessions.contains($0) },
                       "Reading a preflight opens no connection")
    }

    func testThePreflightNamesTheHostItsSessionsAndEachRetainedDraft() throws {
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
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host,
                                                               from: try store.catalog()))
        XCTAssertEqual(preflight.host, saved.host, "The preflight names the saved host the write removes")
        XCTAssertEqual(preflight.profiles, group(saved.profiles),
                       "The preflight names every saved session the host groups")
        XCTAssertEqual(preflight.losses.map(\.session),
                       group([first.profile, second.profile]).map(\.id),
                       "One loss per retained connection holding a draft, in the group's order")
        XCTAssertEqual(preflight.losses.map(\.ending), [.removal, .removal])
        for connection in [first, second] {
            let loss = try XCTUnwrap(preflight.losses.first { $0.session == connection.profile.id })
            XCTAssertEqual(loss, connection.draftLoss(on: .removal),
                           "Each loss is that connection's own removal loss")
            XCTAssertEqual(loss.owner, connection.draftOwner)
        }
        XCTAssertEqual(preflight.losses.first { $0.session == first.profile.id }?.text, "first unsent")
        XCTAssertEqual(preflight.losses.first { $0.session == second.profile.id }?.text, "second unsent")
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
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host,
                                                               from: try store.catalog()))
        first.draft.text = "unsent, then ship"
        XCTAssertFalse(preflight.stillApplies(in: sessions),
                       "An edit after the preflight refuses the answer")
        let asked = try XCTUnwrap(preflight.askedAgain(in: sessions, from: try store.catalog()))
        XCTAssertEqual(asked.host, preflight.host)
        XCTAssertEqual(asked.profiles, preflight.profiles)
        XCTAssertEqual(asked.losses.first { $0.session == first.profile.id }?.text, "unsent, then ship")
        XCTAssertEqual(asked.losses.first { $0.session == second.profile.id },
                       preflight.losses.first { $0.session == second.profile.id },
                       "The draft the person did not edit keeps its exact loss")
        XCTAssertNotEqual(asked.losses, preflight.losses)
        XCTAssertTrue(asked.stillApplies(in: sessions),
                      "The fresh preflight is the one that may be written")
        XCTAssertTrue(sessions.contains(first.profile), "Refusing writes nothing and discards nothing")
        XCTAssertEqual(first.draft.text, "unsent, then ship")
    }

    func testADraftTypedAfterThePreflightRefusesTheAnswer() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let first = sessions.connection(for: saved.profiles[0])
        let second = sessions.connection(for: saved.profiles[1])
        first.draft.text = "unsent"
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host,
                                                               from: try store.catalog()))
        XCTAssertEqual(preflight.losses.map(\.session), [first.profile.id])
        second.draft.text = "typed later"
        XCTAssertFalse(preflight.stillApplies(in: sessions),
                       "A draft that joined the batch would go unnamed, so the answer is stale")
        let asked = try XCTUnwrap(preflight.askedAgain(in: sessions, from: try store.catalog()))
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
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host,
                                                               from: try store.catalog()))
        first.draft.text = ""
        second.draft.text = ""
        XCTAssertFalse(preflight.stillApplies(in: sessions))
        XCTAssertNil(preflight.askedAgain(in: sessions, from: try store.catalog()),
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
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host,
                                                               from: try store.catalog()))
        _ = sessions.connection(for: elsewhere.profiles[0])
        XCTAssertFalse(sessions.contains(saved.profiles[0]),
                       "The two-session cap ended the connection the preflight named")
        let recreated = sessions.connection(for: saved.profiles[0])
        recreated.draft.text = "unsent"
        XCTAssertFalse(preflight.stillApplies(in: sessions),
                       "A recreated connection's identical draft is not the draft the person saw")
        let asked = try XCTUnwrap(preflight.askedAgain(in: sessions, from: try store.catalog()))
        XCTAssertEqual(asked.losses.first?.text, "unsent")
        XCTAssertEqual(asked.losses.first?.owner, recreated.draftOwner,
                       "The fresh preflight names the draft that exists now")
        XCTAssertNotEqual(asked.losses, preflight.losses)
    }

    func testAChangedHostRowFailsClosed() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["A", "B"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let connection = sessions.connection(for: saved.profiles[0])
        connection.draft.text = "unsent"
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host,
                                                               from: try store.catalog()))
        XCTAssertTrue(preflight.stillSaved(in: try store.catalog()))
        try store.recordObserved(profile: saved.profiles[0],
                                 snapshot: SessionStatusSnapshot(seenAt: Date(timeIntervalSince1970: 0),
                                                                 blocked: 0, working: 0, hasIdle: true,
                                                                 location: []))
        XCTAssertTrue(preflight.stillSaved(in: try store.catalog()),
                      "A recorded observation changes neither the row nor its sessions")
        try store.tagHost(saved.host.id, text: "work")
        XCTAssertFalse(preflight.stillSaved(in: try store.catalog()),
                       "A re-tagged row is not the row the person answered about")
        try store.removeHost(saved.host.id)
        XCTAssertFalse(preflight.stillSaved(in: try store.catalog()))
        XCTAssertTrue(preflight.stillApplies(in: sessions), "Only the catalog check refuses here")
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
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host,
                                                               from: try store.catalog()))
        try store.saveSession(on: saved.host.id, id: saved.profiles[0].id, name: "A-renamed")
        XCTAssertFalse(preflight.stillSaved(in: try store.catalog()),
                       "The write would remove a session the person never saw")
        XCTAssertEqual(try store.catalog().profiles.count, saved.profiles.count,
                       "The renamed session stays in the host's group")
        XCTAssertTrue(preflight.stillApplies(in: sessions),
                      "The draft itself is unchanged, so only the catalog check refuses")
    }

    func testTheWriteRetiresExactlyTheDraftThePreflightNamed() throws {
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
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host,
                                                               from: try store.catalog()))
        XCTAssertEqual(preflight.losses.map(\.session), [removed.profile.id])
        try store.removeHost(saved.host.id)
        let written = try store.load()
        XCTAssertEqual(sessions.retirements(applying: written)?.losses, preflight.losses,
                       "The write discards exactly the drafts the preflight named")
        sessions.reconcile(written)
        XCTAssertFalse(sessions.contains(removed.profile), "The removed host's connection ends")
        XCTAssertTrue(removed.draft.isEmpty, "And it takes its draft")
        XCTAssertNil(sessions.removalPreflight(removing: saved.host, from: try store.catalog()),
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
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host,
                                                               from: try store.catalog()))
        // Cancel answers nothing, so no write and no answer run; the next press names the same
        // preflight and a reload of the unchanged catalog keeps every draft.
        sessions.reconcile(try store.load())
        XCTAssertEqual(sessions.removalPreflight(removing: saved.host, from: try store.catalog()),
                       preflight)
        XCTAssertEqual(try store.load(), saved.profiles, "Nothing was written")
        XCTAssertTrue(sessions.contains(first.profile))
        XCTAssertEqual(first.draft.text, "unsent")
    }
}
