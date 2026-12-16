// ABOUTME: Checks the question an explicit saved-host removal asks before its catalog write.
// ABOUTME: Binds the answer to the exact host, its sessions and every draft the list names.
import XCTest
@testable import SpaceportMobile

@MainActor
final class HostRemovalQuestionTests: XCTestCase {
    private func profile(_ name: String, host: String = "removal.invalid") throws -> HostProfile {
        try HostProfile.make(hostname: host, port: "22", username: "test", session: name, login: .password)
    }

    private func temporaryStore() throws -> (store: ProfileStore, defaults: UserDefaults, suite: String) {
        let suite = "spaceport.mobile.host-removal-question.\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        return (ProfileStore(defaults: defaults), defaults, suite)
    }

    /// Saves one host that groups `names`, then reads it back as the row a details screen shows and
    /// the saved sessions it groups.
    private func saveHost(_ names: [String], as hostname: String = "removal.invalid",
                          in store: ProfileStore) throws -> (host: SavedHost, profiles: [HostProfile]) {
        for name in names { try store.save(try profile(name, host: hostname)) }
        let catalog = try store.catalog()
        return (try XCTUnwrap(catalog.hosts.first { $0.address.hostname == hostname }),
                catalog.profiles.filter { $0.hostname == hostname })
    }

    /// The question the details screen asks for `saved`, read against the store as it is now.
    private func question(_ saved: (host: SavedHost, profiles: [HostProfile]), in sessions: SceneSessions,
                          store: ProfileStore) throws -> HostRemovalQuestion {
        try XCTUnwrap(HostRemovalQuestion(removing: saved.host, from: try store.catalog(), in: sessions))
    }

    func testAHostWhoseRetainedSessionsHoldNoDraftKeepsTodaysDialog() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api", "web"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        XCTAssertNil(HostRemovalQuestion(removing: saved.host, from: try store.catalog(), in: sessions),
                     "An empty draft loses nothing, so the plain dialog writes at once")
        let connection = sessions.connection(for: saved.profiles[0])
        connection.draft.text = " \n"
        XCTAssertNotNil(HostRemovalQuestion(removing: saved.host, from: try store.catalog(), in: sessions),
                        "Whitespace is still text the person typed")
        connection.draft.text = ""
        XCTAssertNil(HostRemovalQuestion(removing: saved.host, from: try store.catalog(), in: sessions))
        let unopened = try saveHost(["spare"], as: "unopened.invalid", in: store)
        XCTAssertNil(HostRemovalQuestion(removing: unopened.host, from: try store.catalog(), in: sessions),
                     "A host this scene retains no session for loses nothing")
    }

    func testTheQuestionNamesTheHostItsSavedSessionsAndEveryDraft() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api", "web", "spare"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        // The scene retains two connections, so the third saved session goes without a draft.
        let api = sessions.connection(for: saved.profiles[0])
        let web = sessions.connection(for: saved.profiles[1])
        api.draft.text = "Could you rerun the lint step?"
        web.draft.text = "ship the release"
        let catalog = try store.catalog()
        let preflight = try XCTUnwrap(sessions.removalPreflight(removing: saved.host, from: catalog))
        let asked = try question(saved, in: sessions, store: store)
        XCTAssertEqual(asked.preflight, preflight, "The question is the preflight the removal reads")
        XCTAssertEqual(asked.hostTitle, "removal.invalid")
        XCTAssertEqual(asked.title, "Remove removal.invalid and discard 2 drafts?",
                       "The title states the count the list shows")
        XCTAssertEqual(asked.confirmLabel, "Remove and Discard")
        XCTAssertEqual(asked.draftsLabel, "2 drafts that will be discarded")
        XCTAssertEqual(asked.drafts.count, preflight.losses.count,
                       "The count comes from the list, so the two cannot disagree")
        XCTAssertEqual(asked.drafts.map(\.id), preflight.losses.map(\.session),
                       "One line per draft, in the batch's own order")
        XCTAssertEqual(Set(asked.drafts.map(\.preview)), ["Could you rerun the lint step?", "ship the release"])
        for draft in asked.drafts {
            XCTAssertEqual(draft.heading, "removal.invalid · \(draft.session)")
        }
        XCTAssertTrue(asked.message.hasPrefix("Removing removal.invalid from this device ends its "
                                              + "3 saved sessions and discards 2 unsent drafts on "))
        XCTAssertTrue(asked.message.hasSuffix(". Herdr keeps running on the host."))
        XCTAssertTrue(asked.message.contains("api") && asked.message.contains("web"),
                      "Every session whose draft goes is named")
        XCTAssertFalse(asked.message.contains("spare"),
                       "A session with no draft is not named as losing one")
        let row = try XCTUnwrap(asked.drafts.first { $0.session == "api" })
        XCTAssertEqual(row.accessibilityLabel, "removal.invalid · api, “Could you rerun the lint step?”",
                       "A screen reader reads the session, then the draft it would take")
        XCTAssertFalse(asked.askedAgain, "The first question does not claim an earlier answer")
    }

    func testOneDraftReadsAsOneDraftOfOneSavedSession() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        sessions.connection(for: saved.profiles[0]).draft.text = "unsent"
        let asked = try question(saved, in: sessions, store: store)
        XCTAssertEqual(asked.title, "Remove removal.invalid and discard 1 draft?")
        XCTAssertEqual(asked.draftsLabel, "1 draft that will be discarded")
        XCTAssertEqual(asked.message, "Removing removal.invalid from this device ends its 1 saved "
                       + "session and discards 1 unsent draft on api. Herdr keeps running on the host.")
    }

    func testALongDraftIsCutOnItsOwnLineButStillDecidesTheAnswer() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api", "web"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let api = sessions.connection(for: saved.profiles[0])
        let web = sessions.connection(for: saved.profiles[1])
        let pasted = String(repeating: "paste ", count: 30)
        api.draft.text = pasted + "through the end"
        web.draft.text = "ship the release"
        let asked = try question(saved, in: sessions, store: store)
        let row = try XCTUnwrap(asked.drafts.first { $0.session == "api" })
        XCTAssertEqual(row.preview, String(pasted.prefix(HostRemovalQuestion.previewLimit)) + "…")
        XCTAssertFalse(row.accessibilityLabel.contains("through the end"),
                       "A long paste cannot bury the question")
        XCTAssertEqual(asked.preflight.losses.first { $0.session == saved.profiles[0].id }?.text,
                       pasted + "through the end",
                       "The loss keeps the whole paste for the stale check")
        api.draft.text = pasted + "through the tail"
        XCTAssertFalse(asked.stillApplies(in: sessions),
                       "An edit past the cut still changes the drafts the answer was given for")
    }

    func testADraftWithOnlyAnAttachmentIsNamedWithoutAQuote() throws {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("notes-\(UUID().uuidString).md")
        try Data("note".utf8).write(to: url)
        defer { try? FileManager.default.removeItem(at: url) }
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        sessions.connection(for: saved.profiles[0]).draft.file = try DraftFile(url: url)
        let asked = try question(saved, in: sessions, store: store)
        let row = try XCTUnwrap(asked.drafts.first)
        XCTAssertEqual(row.preview, "", "An attachment-only draft has nothing to quote")
        XCTAssertEqual(row.attachment, "An attachment goes with it.")
        XCTAssertEqual(row.accessibilityLabel, "removal.invalid · api, An attachment goes with it.")
        XCTAssertFalse(row.accessibilityLabel.contains("“"))
    }

    func testAnEditedDraftRefusesTheAnswerAndAsksAboutTheCurrentDrafts() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api", "web"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let api = sessions.connection(for: saved.profiles[0])
        let web = sessions.connection(for: saved.profiles[1])
        api.draft.text = "unsent"
        web.draft.text = "still mine"
        let asked = try question(saved, in: sessions, store: store)
        api.draft.text = "unsent, then ship"
        XCTAssertFalse(asked.stillApplies(in: sessions), "An edit after the question refuses the answer")
        let again = try XCTUnwrap(asked.askedAgain(in: sessions, from: try store.catalog()))
        XCTAssertTrue(again.askedAgain, "The fresh question says why it came back")
        XCTAssertEqual(again.preflight.host, asked.preflight.host)
        XCTAssertEqual(again.preflight.profiles, asked.preflight.profiles,
                       "The same host and the same saved sessions are named again")
        XCTAssertEqual(again.drafts.first { $0.session == "api" }?.preview, "unsent, then ship")
        XCTAssertEqual(again.drafts.first { $0.session == "web" }?.preview, "still mine",
                       "The draft the person did not edit keeps its exact line")
        XCTAssertTrue(again.stillApplies(in: sessions),
                      "The fresh question is the one that may be written")
        XCTAssertTrue(sessions.contains(saved.profiles[0]), "Refusing writes nothing and discards nothing")
        XCTAssertEqual(api.draft.text, "unsent, then ship")
    }

    func testDraftsThatLeftRefuseTheAnswerAndAskNothing() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api", "web"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let api = sessions.connection(for: saved.profiles[0])
        let web = sessions.connection(for: saved.profiles[1])
        api.draft.text = "unsent"
        web.draft.text = "still mine"
        let asked = try question(saved, in: sessions, store: store)
        api.draft.text = ""
        web.draft.text = ""
        XCTAssertFalse(asked.stillApplies(in: sessions))
        XCTAssertNil(asked.askedAgain(in: sessions, from: try store.catalog()),
                     "Nothing would go, so nothing is asked again")
        XCTAssertTrue(sessions.contains(saved.profiles[0]))
        XCTAssertTrue(sessions.contains(saved.profiles[1]))
    }

    func testAChangedHostRowFailsClosedAndAFreshQuestionNamesTheRowAsItIsNow() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api", "web"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let api = sessions.connection(for: saved.profiles[0])
        api.draft.text = "unsent"
        let asked = try question(saved, in: sessions, store: store)
        XCTAssertTrue(asked.stillSaved(in: try store.catalog()))
        try store.tagHost(saved.host.id, text: "work")
        XCTAssertFalse(asked.stillSaved(in: try store.catalog()),
                       "A re-tagged row is not the row the person answered about")
        XCTAssertTrue(asked.stillApplies(in: sessions),
                      "The drafts themselves are unchanged, so only the catalog check refuses")
        let latest = try store.catalog()
        let current = try XCTUnwrap(latest.hosts.first { $0.id == saved.host.id })
        let retry = try XCTUnwrap(asked.askedAgain(in: sessions, from: latest))
        XCTAssertEqual(retry.preflight.host, current, "A fresh question names the changed row as it is now")
        XCTAssertTrue(retry.stillSaved(in: latest), "The fresh question is approvable")
        XCTAssertNotEqual(retry.preflight.host, asked.preflight.host)
        let fresh = try XCTUnwrap(HostRemovalQuestion(removing: current, from: latest, in: sessions))
        XCTAssertTrue(fresh.stillSaved(in: latest))
        XCTAssertEqual(api.draft.text, "unsent", "Refusing wrote nothing")
    }

    func testASessionAddedToTheGroupFailsClosed() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        sessions.connection(for: saved.profiles[0]).draft.text = "unsent"
        let asked = try question(saved, in: sessions, store: store)
        try store.saveSession(on: saved.host.id, id: nil, name: "late")
        XCTAssertFalse(asked.stillSaved(in: try store.catalog()),
                       "The write would remove a session the person never saw")
        XCTAssertEqual(try store.load().count, 2, "The added session stays saved")
        XCTAssertTrue(asked.stillApplies(in: sessions),
                      "Only the catalog check refuses when no draft came with the new session")
    }

    func testAnotherWindowsIdenticalDraftsCannotApproveThisWindowsRemoval() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api"], in: store)
        let mine = SceneSessions()
        let other = SceneSessions()
        mine.reconcile(try store.load())
        other.reconcile(try store.load())
        let mineConnection = mine.connection(for: saved.profiles[0])
        let otherConnection = other.connection(for: saved.profiles[0])
        mineConnection.draft.text = "unsent"
        otherConnection.draft.text = "unsent"
        let catalog = try store.catalog()
        let asked = try XCTUnwrap(HostRemovalQuestion(removing: saved.host, from: catalog, in: mine))
        let elsewhere = try XCTUnwrap(HostRemovalQuestion(removing: saved.host, from: catalog, in: other))
        XCTAssertEqual(asked.drafts.map(\.preview), elsewhere.drafts.map(\.preview),
                       "Both windows read the same text")
        XCTAssertNotEqual(asked.preflight.losses, elsewhere.preflight.losses,
                          "Each window's answer names its own connections")
        XCTAssertTrue(asked.stillApplies(in: mine))
        XCTAssertFalse(asked.stillApplies(in: other),
                       "Another window's identical draft never answers this window's question")
        XCTAssertFalse(elsewhere.stillApplies(in: mine))
        try store.removeHost(saved.host.id)
        let written = try store.load()
        XCTAssertEqual(other.retirements(applying: written)?.losses, elsewhere.preflight.losses,
                       "The other window's write discards exactly the drafts its own question named")
        other.reconcile(written)
        XCTAssertTrue(otherConnection.draft.isEmpty)
        XCTAssertTrue(mine.contains(saved.profiles[0]),
                      "This window's connection waits for its own catalog read")
        XCTAssertEqual(mineConnection.draft.text, "unsent")
    }

    func testTheWriteRetiresExactlyTheDraftsTheQuestionNamed() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api", "web"], in: store)
        let kept = try saveHost(["runner"], as: "other.invalid", in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let api = sessions.connection(for: saved.profiles[0])
        let web = sessions.connection(for: saved.profiles[1])
        api.draft.text = "unsent"
        web.draft.text = "still mine"
        let asked = try question(saved, in: sessions, store: store)
        XCTAssertEqual(asked.drafts.count, 2)
        try store.removeHost(asked.preflight.host.id)
        let written = try store.load()
        XCTAssertEqual(sessions.retirements(applying: written)?.losses, asked.preflight.losses,
                       "The write discards exactly the drafts the question listed")
        sessions.reconcile(written)
        XCTAssertFalse(sessions.contains(saved.profiles[0]), "The removed host's connections end")
        XCTAssertTrue(api.draft.isEmpty, "And they take their drafts")
        XCTAssertTrue(web.draft.isEmpty)
        XCTAssertNil(sessions.removalPreflight(removing: saved.host, from: try store.catalog()),
                     "Nothing is left to ask about")
        XCTAssertEqual(written, kept.profiles, "Another host's saved sessions stay")
    }

    func testCancellingKeepsTheHostTheSessionsAndTheirDrafts() throws {
        let (store, defaults, suite) = try temporaryStore()
        defer { defaults.removePersistentDomain(forName: suite) }
        let saved = try saveHost(["api", "web"], in: store)
        let sessions = SceneSessions()
        sessions.reconcile(try store.load())
        let api = sessions.connection(for: saved.profiles[0])
        sessions.connection(for: saved.profiles[1]).draft.text = "still mine"
        api.draft.text = "unsent"
        let asked = try question(saved, in: sessions, store: store)
        // Cancel answers nothing, so no write and no answer run; the next press names the same
        // question and a reload of the unchanged catalog keeps every draft.
        sessions.reconcile(try store.load())
        XCTAssertEqual(try question(saved, in: sessions, store: store), asked)
        XCTAssertEqual(try store.load(), saved.profiles, "Nothing was written")
        XCTAssertTrue(sessions.contains(saved.profiles[0]))
        XCTAssertEqual(api.draft.text, "unsent")
    }
}
