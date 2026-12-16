// ABOUTME: Checks what one Home catalog read may change, and what a failed read must leave alone.
// ABOUTME: Injects an unreadable saved catalog so a retained draft and the open screen stay put.
import XCTest
@testable import SpaceportMobile

@MainActor
final class CatalogReloadTests: XCTestCase {
    private func profile(_ name: String) throws -> HostProfile {
        try HostProfile.make(hostname: "reload.invalid", port: "22", username: "test", session: name,
                             login: .password)
    }

    /// A store whose saved catalog cannot be read, which is what a failed reload reads.
    private func unreadableStore() throws -> ProfileStore {
        let suite = "spaceport.catalog-reload.\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        addTeardownBlock { defaults.removePersistentDomain(forName: suite) }
        defaults.set("not a saved catalog", forKey: ProfileStore.catalogKey)
        return ProfileStore(defaults: defaults)
    }

    func testAFailedReadReportsItsOwnErrorAndOffersNoCatalogToApply() throws {
        let store = try unreadableStore()
        let reload = CatalogReload { try store.catalog() }
        guard case let .failed(error) = reload else { return XCTFail("A failed read applies no catalog") }
        guard case ProfileError.invalidCatalog = error else { return XCTFail("Unexpected error: \(error)") }
    }

    func testAFailedReadKeepsTheRetainedConnectionAndItsDraft() throws {
        let store = try unreadableStore()
        let owner = SceneSessions()
        let saved = try profile("Home")
        let connection = owner.connection(for: saved)
        connection.draft.text = "unfinished"

        // Home shows and reconciles only inside this branch, and the reconcile here is the one a
        // failed read skips. A failure that ever became an applied empty catalog would retire the
        // connection and discard its draft at this point.
        let reload = CatalogReload { try store.catalog() }
        if case let .applied(latest) = reload { owner.reconcile(latest.profiles) }

        XCTAssertTrue(owner.contains(saved), "A failed read retires no connection")
        XCTAssertTrue(owner.connection(for: saved) === connection, "The same connection stays retained")
        XCTAssertEqual(connection.draft.text, "unfinished", "Its unsent draft is not discarded")
        XCTAssertNil(owner.current, "A failed read does not present a session")
    }

    func testAnAppliedEmptyCatalogStillRetiresEveryConnection() throws {
        // A first launch or a real removal reads an empty catalog, which must still retire what the
        // saved catalog no longer holds. Only a failed read keeps everything.
        let owner = SceneSessions()
        let saved = try profile("Home")
        let connection = owner.connection(for: saved)
        connection.draft.text = "unfinished"
        guard case let .applied(latest) = CatalogReload(read: { HostCatalog() }) else {
            return XCTFail("An empty catalog the read really returned is applied")
        }
        XCTAssertTrue(latest.profiles.isEmpty)
        owner.reconcile(latest.profiles)
        XCTAssertFalse(owner.contains(saved))
        XCTAssertTrue(connection.draft.isEmpty)
    }
}
