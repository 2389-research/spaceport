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
        XCTAssertTrue(app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@", "goTo.needsYou.")).firstMatch.exists)
        return terminal
    }

    @MainActor
    func testHomeWorkspacesUseWideSidebar() throws {
        let app = XCUIApplication()
        let terminal = try openHostWorkspaces(app, sessionVariable: "SPACEPORT_TEST_WORKSPACE_DUO_SESSION")
        XCTAssertTrue(app.buttons["browser.terminal"].isHittable)
        XCTAssertTrue(terminal.isHittable)
        XCTAssertTrue(app.buttons["browser.allHosts"].exists)
        XCTAssertTrue(app.buttons["browser.host"].exists)
        attachScreen("Host workspaces beside the terminal", in: app)
    }

    @MainActor
    func testWorkspaceSurvivesNarrowingIPadWindow() throws {
        let app = XCUIApplication()
        let (terminal, _) = try connect(in: app, sessionVariable: "SPACEPORT_TEST_RESIZE_SESSION")
        let location = app.buttons["session.navigation"]
        let origin = try XCTUnwrap(location.value as? String)
        workspace("Flight", in: app).tap()
        let newTerminal = app.buttons["goTo.newTerminal"]
        XCTAssertTrue(newTerminal.waitForExistence(timeout: 5))
        let handle = app.coordinate(withNormalizedOffset: CGVector(dx: 0.993, dy: 0.995))
        let narrow = app.coordinate(withNormalizedOffset: CGVector(dx: 0.53, dy: 0.82))
        handle.press(forDuration: 0.4, thenDragTo: narrow)
        let compact = app.descendants(matching: .any)["session.browser.compact"].firstMatch
        XCTAssertTrue(compact.waitForExistence(timeout: 8))
        XCTAssertTrue(newTerminal.exists)
        XCTAssertTrue(app.staticTexts["browser.workspace"].exists)
        attachScreen("Flight remains open in the narrowed iPad window", in: app)
        app.buttons["browser.terminal"].tap()
        XCTAssertTrue(compact.waitForNonExistence(timeout: 5))
        XCTAssertTrue(terminal.isHittable)
        XCTAssertEqual(location.value as? String, origin)
    }

    @MainActor
    func testWidePaneTileWorksWhileBrowsingHost() async throws {
        let app = XCUIApplication()
        let (terminal, _) = try connect(in: app, sessionVariable: "SPACEPORT_TEST_WORKSPACE_DUO_SESSION")
        let reviewer = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@", "goTo.needsYou.")).firstMatch
        reviewer.tap()
        try await waitForText("Review is ready.", in: terminal)
        app.buttons["browser.host"].tap()
        XCTAssertTrue(app.staticTexts["browser.host"].waitForExistence(timeout: 5))
        let logs = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@ AND label == %@",
                                                    "session.header.pane.", "Logs")).firstMatch
        XCTAssertTrue(logs.waitForExistence(timeout: 5))
        logs.tap()
        try await waitForText("Log stream connected.", in: terminal)
        app.buttons["terminal.keyboard.toggle"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        let token = UUID().uuidString.prefix(6)
        app.typeText("printf '%s%s\\n' tile- " + token + "\n")
        try await waitForText("tile-" + token, in: terminal)
    }

    @MainActor
    func testHomeSessionUsesCompactBrowser() throws {
        let app = XCUIApplication()
        let terminal = try openHostWorkspaces(app, sessionVariable: "SPACEPORT_TEST_WORKSPACE_PHONE_SESSION")
        let done = app.buttons["browser.terminal"]
        XCTAssertTrue(done.waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["goTo.done"].exists)
        XCTAssertTrue(app.descendants(matching: .any)["session.browser.compact"].firstMatch.exists)
        attachScreen("Host workspaces on the compact display", in: app)
        done.tap()
        XCTAssertTrue(done.waitForNonExistence(timeout: 5))
        XCTAssertTrue(terminal.isHittable)
    }
}
