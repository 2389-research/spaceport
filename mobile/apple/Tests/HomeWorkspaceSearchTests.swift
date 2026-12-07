// ABOUTME: Tests searching saved hosts and their sessions independently of observed agents.
// ABOUTME: Checks empty hosts, account disambiguation and the existing host tag filter.
import XCTest
@testable import SpaceportMobile

final class HomeWorkspaceSearchTests: XCTestCase {
    func testSavedSessionsMatchTheirOwnHostAndName() throws {
        var catalog = HostCatalog()
        for (user, session) in [("pilot", "flight"), ("pilot", "mission"), ("deploy", "flight")] {
            catalog.append(try HostProfile.make(hostname: "falcon", port: "2222", username: user, session: session))
        }
        catalog.hosts[0].name = "Launch"
        catalog.hosts[0].tags = ["Lab"]
        XCTAssertTrue(catalog.observedAgents.isEmpty)
        let groups = catalog.homeHosts(matching: "PILOT mission")
        XCTAssertEqual(groups.map(\.host.id), [catalog.hosts[0].id])
        XCTAssertEqual(groups.first?.sessionCount, 2)
        XCTAssertEqual(groups.first?.matches.map(\.name), ["mission"])
        XCTAssertEqual(catalog.homeHosts(matching: "Launch").first?.matches.map(\.name), ["flight", "mission"])
        XCTAssertEqual(catalog.filtered(by: "lab").homeHosts(matching: "flight").map(\.host.id), [catalog.hosts[0].id])
        catalog.sessions.removeAll()
        XCTAssertEqual(catalog.homeHosts(matching: "launch").map(\.host.id), [catalog.hosts[0].id])
        XCTAssertTrue(catalog.homeHosts(matching: "mission").isEmpty)
    }
}
