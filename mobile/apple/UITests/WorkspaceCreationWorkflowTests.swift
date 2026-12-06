// ABOUTME: Creates a named workspace through the iPhone workspace browser.
// ABOUTME: Opens a terminal in a browsed workspace while another workspace has focus.
import XCTest

extension SessionWorkflowTests {
    @MainActor
    func testCreateWorkspaceAndTerminalFromBrowser() async throws {
        let app = XCUIApplication()
        let (terminal, _) = try connect(in: app, sessionVariable: "SPACEPORT_TEST_HERDR_SESSION", suffix: "-create")
        let location = app.buttons["session.navigation"]
        func browse() {
            location.tap()
            app.segmentedControls["goTo.browse"].buttons["Workspaces"].tap()
        }
        browse()
        let origin = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@ AND value BEGINSWITH %@",
                                                       "goTo.workspace.", "Current workspace")).firstMatch
        let originID = try XCTUnwrap(origin.waitForExistence(timeout: 5) ? origin.identifier : nil)
        let originLabel = origin.label
        let create = app.buttons["goTo.newWorkspace"]
        XCTAssertTrue(create.waitForExistence(timeout: 3))
        attachScreen("New Workspace in the session", in: app)
        create.tap()
        let prompt = app.alerts["New Workspace"]
        XCTAssertFalse(prompt.buttons["Create"].isEnabled)
        prompt.buttons["Cancel"].tap()
        create.tap()
        let name = "Launch-" + UUID().uuidString.prefix(6)
        prompt.textFields.firstMatch.typeText(name)
        prompt.buttons["Create"].tap()
        try await waitForText(name, in: location)

        browse()
        app.buttons[originID].tap()
        let newTerminal = app.buttons["goTo.newTerminal"]
        XCTAssertTrue(newTerminal.waitForExistence(timeout: 3))
        attachScreen("New Terminal in the browsed workspace", in: app)
        newTerminal.tap()
        try await waitForText(originLabel, in: location)
        app.buttons["terminal.keyboard.toggle"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        let marker = String(UUID().uuidString.prefix(6))
        app.typeText("printf '%s%s\\n' terminal- " + marker + "\n")
        try await waitForText("terminal-" + marker, in: terminal)
    }
}
