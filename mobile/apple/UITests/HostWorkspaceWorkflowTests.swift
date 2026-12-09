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
        let mission = workspace("Mission", in: app)
        XCTAssertTrue(mission.waitForExistence(timeout: 12))
        XCTAssertTrue(app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@", "goTo.needsYou.")).firstMatch.exists)
        attachScreen("Session with its agents and workspaces", in: app)
        mission.tap()
        XCTAssertTrue(app.buttons["goTo.newTerminal"].waitForExistence(timeout: 5))
        let left = app.coordinate(withNormalizedOffset: CGVector(dx: 0.02, dy: 0.49))
        let right = app.coordinate(withNormalizedOffset: CGVector(dx: 0.72, dy: 0.49))
        left.press(forDuration: 0.1, thenDragTo: right)
        XCTAssertTrue(mission.waitForExistence(timeout: 5))
        mission.tap()
        app.buttons["browser.session"].tap()
        XCTAssertTrue(mission.waitForExistence(timeout: 5))
        app.buttons["browser.host"].tap()
        let session = try XCTUnwrap(ProcessInfo.processInfo.environment["SPACEPORT_TEST_WORKSPACE_PHONE_SESSION"])
        XCTAssertTrue(app.staticTexts["browser.host"].waitForExistence(timeout: 5))
        reveal(app.buttons["\(try fixtureEndpoint()), \(session)"], in: app)
        app.buttons["browser.allHosts"].tap()
        XCTAssertTrue(app.staticTexts["browser.allHosts"].waitForExistence(timeout: 5))
        reveal(app.buttons[try fixtureEndpoint()], in: app)
        XCTAssertTrue(app.buttons["browser.terminal"].isHittable)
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
        attachScreen("All hosts on Home", in: app)
        heading.tap()
        XCTAssertTrue(app.staticTexts["browser.host"].waitForExistence(timeout: 5))
        reveal(app.buttons["\(first), mission"], in: app)
        reveal(app.buttons["\(first), flight"], in: app)
        XCTAssertFalse(app.buttons["\(second), other"].exists)
        attachScreen("Home with two sessions on one host", in: app)
        let sessionRowY = app.buttons["\(first), flight"].frame.midY / app.frame.height
        let left = app.coordinate(withNormalizedOffset: CGVector(dx: 0.02, dy: sessionRowY))
        let right = app.coordinate(withNormalizedOffset: CGVector(dx: 0.72, dy: sessionRowY))
        left.press(forDuration: 0.1, thenDragTo: right)
        XCTAssertTrue(app.staticTexts["browser.allHosts"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["\(first), mission"].exists)
        reveal(heading, in: app)
        heading.tap()

        let search = app.textFields["browser.search"]
        reveal(search, in: app, towardTop: true)
        search.tap()
        search.typeText("flight")
        let flight = app.buttons["\(first), flight"]
        XCTAssertTrue(flight.waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["\(first), mission"].exists)
        XCTAssertFalse(app.buttons["\(second), other"].exists)
        attachScreen("Home search finds a saved session without agents", in: app)
        app.buttons["browser.clearSearch"].tap()
        // Clearing host search restores all of its sessions.
        reveal(app.buttons["\(first), mission"], in: app)
        reveal(flight, in: app)
        flight.tap()
        XCTAssertTrue(app.navigationBars["Connect"].waitForExistence(timeout: 5))
        app.terminate()
        app.launch()
        let otherHeading = app.buttons[second]
        reveal(otherHeading, in: app)
        otherHeading.tap()
        XCTAssertTrue(app.buttons["\(second), other"].waitForExistence(timeout: 5))
    }

    @MainActor
    func workspace(_ name: String, in app: XCUIApplication) -> XCUIElement {
        app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@ AND label == %@", "goTo.workspace.", name)).firstMatch
    }

    @MainActor
    func fixtureEndpoint(_ fixture: String = "SPACEPORT_TEST") throws -> String {
        let env = ProcessInfo.processInfo.environment
        let host = try XCTUnwrap(env[fixture + "_SSH_HOST"])
        let port = try XCTUnwrap(env[fixture + "_SSH_PORT"])
        return port == "22" ? host : "\(host):\(port)"
    }

    @MainActor
    func resumeTerminal(from row: XCUIElement, in app: XCUIApplication) {
        row.press(forDuration: 0.8)
        app.buttons["Resume Terminal"].tap()
    }

    @MainActor
    func openHost(_ endpoint: String, in app: XCUIApplication) {
        let heading = app.buttons[endpoint]
        reveal(heading, in: app)
        heading.tap()
        XCTAssertTrue(app.staticTexts["browser.host"].waitForExistence(timeout: 5))
    }

    @MainActor
    func browseFixtureWorkspaces(in app: XCUIApplication, sessionVariable: String) throws {
        let endpoint = try fixtureEndpoint()
        let session = try XCTUnwrap(ProcessInfo.processInfo.environment[sessionVariable])
        openHost(endpoint, in: app)
        let action = app.buttons["\(endpoint), \(session)"]
        reveal(action, in: app)
        action.tap()
    }
}
