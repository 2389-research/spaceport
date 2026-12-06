// ABOUTME: Checks how tapping a host on Home enters its workspace browser.
// ABOUTME: Exercises saved session routing before any SSH authentication is required.
import XCTest

extension SessionWorkflowTests {
    @MainActor
    func testHostHeadingOpensItsLiveWorkspaceDirectory() throws {
        let app = XCUIApplication()
        let (_, savedRow) = try connect(in: app, sessionVariable: "SPACEPORT_TEST_WORKSPACE_PHONE_SESSION")
        openSessionHome(in: app)
        reveal(savedRow, in: app)
        let sessionLabel = savedRow.label
        let endpoint = try XCTUnwrap(sessionLabel.components(separatedBy: ", ").first)
        let heading = app.buttons[endpoint]
        reveal(heading, in: app, towardTop: true)
        heading.tap()
        if app.navigationBars["Choose a session"].exists {
            app.buttons[sessionLabel].tap()
        }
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
        heading.tap()
        XCTAssertTrue(app.navigationBars["Choose a session"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["\(first), mission"].exists)
        XCTAssertTrue(app.buttons["\(first), flight"].exists)
        XCTAssertFalse(app.buttons["\(second), other"].exists)

        app.navigationBars.buttons.element(boundBy: 0).tap()
        let otherHeading = app.buttons[second]
        reveal(otherHeading, in: app)
        otherHeading.tap()
        XCTAssertTrue(app.navigationBars["Connect"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.navigationBars["Choose a session"].exists)
    }
}
