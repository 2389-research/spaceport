// ABOUTME: Checks the Briefing entry switch across a relaunch, with no SSH fixture.
// ABOUTME: Leaves the phone on the choice it found and reads no session.
import XCTest

extension SessionWorkflowTests {
    /// The switch is one stored preference: a restart shows the choice the last
    /// run wrote, and switching it back writes nothing else about the phone.
    @MainActor
    func testBriefingEntrySwitchPersistsOnRelaunch() throws {
        let app = XCUIApplication()
        func openSetting() -> XCUIElement {
            app.launch()
            app.buttons["Settings"].tap()
            let toggle = app.switches["settings.briefingEntry"]
            reveal(toggle, in: app)
            return toggle
        }
        let toggle = openSetting()
        let original = try XCTUnwrap(toggle.value as? String)
        toggle.coordinate(withNormalizedOffset: CGVector(dx: 0.94, dy: 0.5)).tap()
        app.terminate()
        let saved = openSetting()
        XCTAssertEqual(saved.value as? String, original == "1" ? "0" : "1",
                       "the choice survives a restart")
        attachScreen("Briefing entry setting", in: app)
        saved.coordinate(withNormalizedOffset: CGVector(dx: 0.94, dy: 0.5)).tap()
        XCTAssertEqual(saved.value as? String, original)
        app.terminate()
    }
}
