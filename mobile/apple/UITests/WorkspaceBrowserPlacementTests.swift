// ABOUTME: Verifies that opening a host's workspaces uses the current screen width.
// ABOUTME: Checks the terminal remains usable beside the wide workspace browser.
import XCTest

extension SessionWorkflowTests {
    @MainActor
    private func openHostWorkspaces(_ app: XCUIApplication, sessionVariable: String) throws -> XCUIElement {
        let (terminal, _) = try connect(in: app, sessionVariable: sessionVariable)
        app.buttons["session.header.home"].tap()
        try browseFixtureWorkspaces(in: app, sessionVariable: sessionVariable)
        XCTAssertTrue(app.buttons["goTo.newWorkspace"].waitForExistence(timeout: 12))
        return terminal
    }

    @MainActor
    func testHomeWorkspacesUseWideSidebar() throws {
        let app = XCUIApplication()
        let terminal = try openHostWorkspaces(app, sessionVariable: "SPACEPORT_TEST_WORKSPACE_DUO_SESSION")
        XCTAssertFalse(app.buttons["goTo.done"].exists)
        XCTAssertTrue(app.buttons["session.sidebar.hide"].isHittable)
        XCTAssertTrue(terminal.isHittable)
        attachScreen("Host workspaces beside the terminal", in: app)
    }

    @MainActor
    func testHomeWorkspacesUseCompactSheet() throws {
        let app = XCUIApplication()
        let terminal = try openHostWorkspaces(app, sessionVariable: "SPACEPORT_TEST_WORKSPACE_PHONE_SESSION")
        let done = app.buttons["goTo.done"]
        XCTAssertTrue(done.isHittable)
        XCTAssertFalse(app.buttons["session.sidebar.hide"].exists)
        attachScreen("Host workspaces on the compact display", in: app)
        done.tap()
        XCTAssertTrue(done.waitForNonExistence(timeout: 5))
        XCTAssertTrue(terminal.isHittable)
    }
}
