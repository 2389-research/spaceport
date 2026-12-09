// ABOUTME: Checks the catalog shown at each level of the Home browser.
// ABOUTME: Keeps hosts with matching names and missing hosts isolated.
import XCTest
@testable import SpaceportMobile

final class HomeBrowserHierarchyTests: XCTestCase {
    func testHostScopeContainsOnlySessionsSavedToThatAccount() throws {
        var catalog = HostCatalog()
        for (account, name) in [("pilot", "mission"), ("pilot", "flight"), ("crew", "mission")] {
            catalog.append(try HostProfile.make(hostname: "falcon", port: "22", username: account, session: name))
        }
        let pilot = try XCTUnwrap(catalog.hosts.first)
        let scoped = HostBrowserScope.host(pilot.id).catalog(in: catalog)
        XCTAssertEqual(scoped.hosts.map(\.id), [pilot.id])
        XCTAssertEqual(scoped.sessions.map(\.id), catalog.sessions.prefix(2).map(\.id))
        XCTAssertEqual(HostBrowserScope.allHosts.catalog(in: catalog).profiles, catalog.profiles)
        XCTAssertTrue(HostBrowserScope.host(UUID()).catalog(in: catalog).profiles.isEmpty)
    }
}
