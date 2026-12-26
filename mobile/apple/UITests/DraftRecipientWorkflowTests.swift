// ABOUTME: Verifies that choosing a draft recipient only offers existing destinations.
// ABOUTME: Checks cancellation and confirmed selection against a live split workspace.
import XCTest

extension SessionWorkflowTests {
    @MainActor
    func testLandscapeKeyboardKeepsTheDraftAndSendReachable() async throws {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        defer { XCUIDevice.shared.orientation = .portrait }
        let app = XCUIApplication()
        _ = try connect(in: app, sessionVariable: "SPACEPORT_TEST_HERDR_SESSION")
        let compose = app.buttons["session.compose"]
        let editor = app.textViews["draft.editor"]
        let destination = app.buttons["draft.destination"]
        let keyboard = app.keyboards.firstMatch
        compose.tap()
        editor.tap()
        editor.typeText("rotate me 42")
        let original = destination.label
        XCUIDevice.shared.orientation = .landscapeLeft

        for reopen in [false, true] {
            if reopen {
                app.buttons["draft.done"].tap()
                XCTAssertTrue(keyboard.waitForNonExistence(timeout: 5))
                compose.tap()
                editor.tap()
            }
            let shown = expectation(for: NSPredicate { _, _ in
                MainActor.assumeIsolated { keyboard.exists && keyboard.frame.width > keyboard.frame.height * 2 }
            }, evaluatedWith: app)
            await fulfillment(of: [shown], timeout: 8)
            XCTAssertEqual(editor.value as? String, "rotate me 42")
            for control in [editor, destination, app.switches["draft.pressReturn"], app.buttons["draft.send"]] {
                XCTAssertTrue(control.isHittable, control.identifier)
                XCTAssertLessThanOrEqual(control.frame.maxY, keyboard.frame.minY, control.identifier)
            }
            attachScreen(reopen ? "Reopened landscape draft" : "Rotated draft", in: app)
        }
        XCUIDevice.shared.orientation = .portrait
        let restored = expectation(for: NSPredicate(format: "label == %@", original), evaluatedWith: destination)
        await fulfillment(of: [restored], timeout: 8)
        XCTAssertEqual(editor.value as? String, "rotate me 42")
    }

    @MainActor
    func testChooseExistingDraftRecipient() async throws {
        let app = XCUIApplication()
        _ = try connect(in: app, sessionVariable: "SPACEPORT_TEST_WORKSPACE_PHONE_SESSION")
        app.buttons["session.navigation"].tap()
        XCTAssertTrue(app.buttons["goTo.newWorkspace"].waitForExistence(timeout: 5))
        app.buttons["browser.terminal"].tap()
        app.buttons["session.compose"].tap()
        let draft = app.textViews["draft.editor"]
        let destination = app.buttons["draft.destination"]
        draft.tap()
        let text = "Unsent " + UUID().uuidString.prefix(6)
        draft.typeText(text)
        let original = destination.label
        destination.tap()
        let picker = app.navigationBars["Choose a pane"]
        XCTAssertTrue(picker.waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["session.find"].exists)
        app.segmentedControls["goTo.browse"].buttons["Workspaces"].tap()
        XCTAssertFalse(app.buttons["goTo.newWorkspace"].exists)
        let flight = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@ AND label == %@",
                                                       "goTo.workspace.", "Flight")).firstMatch
        flight.tap()
        XCTAssertFalse(app.buttons["goTo.newTerminal"].exists)
        app.buttons["goTo.done"].tap()
        XCTAssertEqual(destination.label, original)
        XCTAssertEqual(draft.value as? String, text)

        destination.tap()
        let reviewer = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@ AND label CONTAINS %@",
                                                         "goTo.needsYou.", "Reviewer")).firstMatch
        XCTAssertTrue(reviewer.waitForExistence(timeout: 5))
        reviewer.tap()
        XCTAssertTrue(destination.waitForExistence(timeout: 10))
        XCTAssertTrue(destination.label.contains("Reviewer"))
        XCTAssertEqual(draft.value as? String, text)
        XCTAssertTrue(app.buttons["draft.send"].isEnabled)
    }
}
