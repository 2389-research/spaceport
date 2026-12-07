// ABOUTME: Checks how tapping a host on Home enters its workspace browser.
// ABOUTME: Exercises saved session routing before any SSH authentication is required.
import XCTest

extension SessionWorkflowTests {
    @MainActor
    func testHostHeadingOpensItsLiveWorkspaceDirectory() throws {
        let app = XCUIApplication()
        _ = try connect(in: app, sessionVariable: "SPACEPORT_TEST_WORKSPACE_PHONE_SESSION")
        openSessionHome(in: app)
        try browseFixtureWorkspaces(in: app, sessionVariable: "SPACEPORT_TEST_WORKSPACE_PHONE_SESSION")
        let mission = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@ AND label == %@",
                                                       "goTo.workspace.", "Mission")).firstMatch
        XCTAssertTrue(mission.waitForExistence(timeout: 12))
        attachScreen("Host workspace directory", in: app)
    }

    @MainActor
    func testHostHeadingScopesWorkspaceSessionChoices() {
        let app = XCUIApplication()
        let suffix = UUID().uuidString.prefix(8)
        let first = "first-\(suffix).invalid"
        let second = "second-\(suffix).invalid"
        app.launch()
        for (host, session) in [(first, "mission"), (second, "other"), (first, "flight")] {
            addHost(in: app, hostname: host, port: "22", user: "pilot", session: session, password: true)
            XCTAssertTrue(app.navigationBars["Connect"].waitForExistence(timeout: 5))
            app.terminate()
            app.launch()
        }

        let heading = app.buttons[first]
        reveal(heading, in: app)
        XCTAssertFalse(app.buttons["\(first), mission"].exists)
        heading.tap()
        reveal(app.buttons["Workspaces for mission on \(first)"], in: app)
        reveal(app.buttons["\(first), flight"], in: app)
        XCTAssertTrue(app.navigationBars["All sessions"].exists)
        attachScreen("Home with two sessions on one host", in: app)
        reveal(heading, in: app, towardTop: true)
        heading.tap()
        XCTAssertFalse(app.buttons["\(first), mission"].exists)
        heading.tap()

        let search = app.searchFields.firstMatch
        reveal(search, in: app, towardTop: true)
        search.tap()
        search.typeText("flight")
        let workspaces = app.buttons["Workspaces for flight on \(first)"]
        XCTAssertTrue(workspaces.waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["\(first), mission"].exists)
        XCTAssertFalse(app.buttons["\(second), other"].exists)
        attachScreen("Home search finds a saved session without agents", in: app)
        let cancel = app.navigationBars.buttons.matching(NSPredicate(format: "label IN %@", ["Close", "Cancel"])).firstMatch
        cancel.tap()
        // Leaving search restores the expanded rows, even when the list scrolls back to the top.
        reveal(app.buttons["\(first), mission"], in: app)
        reveal(workspaces, in: app)
        workspaces.tap()
        XCTAssertTrue(app.navigationBars["Connect"].waitForExistence(timeout: 5))
        app.terminate()
        app.launch()
        let otherHeading = app.buttons[second]
        reveal(otherHeading, in: app)
        otherHeading.tap()
        XCTAssertTrue(app.navigationBars["Connect"].waitForExistence(timeout: 5))
    }

    @MainActor
    func fixtureEndpoint(_ fixture: String = "SPACEPORT_TEST") throws -> String {
        let env = ProcessInfo.processInfo.environment
        let host = try XCTUnwrap(env[fixture + "_SSH_HOST"])
        let port = try XCTUnwrap(env[fixture + "_SSH_PORT"])
        return port == "22" ? host : "\(host):\(port)"
    }

    @MainActor
    func expandSessions(on endpoint: String, in app: XCUIApplication) {
        let heading = app.buttons[endpoint]
        reveal(heading, in: app)
        if (heading.value as? String) == "Collapsed" { heading.tap() }
    }

    @MainActor
    func browseFixtureWorkspaces(in app: XCUIApplication, sessionVariable: String) throws {
        let endpoint = try fixtureEndpoint()
        let session = try XCTUnwrap(ProcessInfo.processInfo.environment[sessionVariable])
        let heading = app.buttons[endpoint]
        reveal(heading, in: app)
        switch heading.value as? String {
        case "Collapsed": heading.tap()
        case "Expanded": break
        default:
            heading.tap()
            return
        }
        let action = app.buttons["Workspaces for \(session) on \(endpoint)"]
        reveal(action, in: app)
        action.tap()
    }
}
