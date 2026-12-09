// ABOUTME: Exercises swipe navigation between a live terminal and its session browser.
// ABOUTME: Checks that browsing and returning preserve the pane and keyboard.
import XCTest

extension SessionWorkflowTests {
    @MainActor
    func testSwipeOutAndBackPreservesTheTerminal() async throws {
        let app = XCUIApplication()
        let (terminal, _) = try connect(in: app, sessionVariable: "SPACEPORT_TEST_ORDER_SESSION")
        let location = app.buttons["session.navigation"]
        XCTAssertEqual(location.label, "Session browser")
        location.tap()
        let reviewer = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@ AND label BEGINSWITH %@",
                                                        "goTo.needsYou.", "Reviewer")).firstMatch
        reviewer.tap()
        try await waitForText("Review is ready.", in: terminal)
        app.buttons["terminal.keyboard.toggle"].tap()
        let keyboard = app.keyboards.firstMatch
        XCTAssertTrue(keyboard.waitForExistence(timeout: 5))
        let browser = app.descendants(matching: .any)["session.browser.compact"].firstMatch
        terminal.swipeUp()
        terminal.swipeLeft()
        XCTAssertFalse(browser.exists)
        let origin = try XCTUnwrap(location.value as? String)
        terminal.swipeRight()
        guard browser.waitForExistence(timeout: 5) else { return XCTFail("A right swipe should reveal the compact browser.") }
        XCTAssertTrue(app.buttons["browser.terminal"].exists)
        XCTAssertFalse(app.buttons["goTo.done"].exists)
        XCTAssertTrue(reviewer.exists)
        let flight = workspace("Flight", in: app)
        reveal(flight, in: app)
        attachScreen("Compact browser with agents and workspaces", in: app)
        flight.tap()
        XCTAssertTrue(app.buttons["goTo.newTerminal"].waitForExistence(timeout: 5))
        attachScreen("Workspace terminals and ancestors", in: app)
        swipeBackToTerminal(in: app)
        XCTAssertTrue(browser.waitForNonExistence(timeout: 5))
        XCTAssertTrue(keyboard.waitForExistence(timeout: 5))
        XCTAssertEqual(location.value as? String, origin)
        try await waitForText("Review is ready.", in: terminal)
    }

    @MainActor
    func swipeBackToTerminal(in app: XCUIApplication) {
        let right = app.coordinate(withNormalizedOffset: CGVector(dx: 0.98, dy: 0.49))
        let left = app.coordinate(withNormalizedOffset: CGVector(dx: 0.18, dy: 0.49))
        right.press(forDuration: 0.1, thenDragTo: left)
    }

    @MainActor
    func testSwipeRightExpandsDuoAgentRail() throws {
        let app = XCUIApplication()
        let (terminal, _) = try connect(in: app, sessionVariable: "SPACEPORT_TEST_DUO_SESSION")
        let sidebar = app.buttons["browser.terminal"]
        XCTAssertTrue(sidebar.waitForExistence(timeout: 5))
        sidebar.tap()
        XCTAssertTrue(app.buttons["session.rail.expand"].waitForExistence(timeout: 5))
        terminal.swipeRight()
        XCTAssertTrue(sidebar.waitForExistence(timeout: 3))
        XCTAssertTrue(app.buttons["goTo.newWorkspace"].exists)
        XCTAssertFalse(app.buttons["goTo.done"].exists)
        XCTAssertTrue(terminal.exists)
    }
}
