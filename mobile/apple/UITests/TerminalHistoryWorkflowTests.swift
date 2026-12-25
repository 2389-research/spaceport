// ABOUTME: Finds old shell output through the iOS UI against a disposable SSH host.
// ABOUTME: Checks wrapped traversal, match copying and return to live Ghostty input.
import XCTest

extension SessionWorkflowTests {
    @MainActor
    func testTerminalLinkRequiresConfirmationAndLeavesSelectionAlone() async throws {
        let app = XCUIApplication()
        app.launchArguments += ["-terminalToolbarKeys", "shiftLeft,left,ctrl"]
        let (terminal, _) = try connect(in: app, sessionVariable: "SPACEPORT_TEST_HERDR_SESSION", suffix: "-links")
        XCTAssertTrue(app.buttons["terminal.key.shiftLeft"].waitForExistence(timeout: 5))
        app.buttons["terminal.keyboard.toggle"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        let address = "https://example.org/docs"
        app.typeText("printf '\\033[2J\\033[Hhttps://example.org/%s\\n' docs\n")
        try await waitForText(address, in: terminal)
        let link = terminal.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: 35, dy: 8))
        link.doubleTap()
        XCTAssertTrue(app.menuItems["Copy"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.menuItems["Open Link"].exists)
        app.menuItems["Open Link"].tap()
        let dialog = app.alerts["Open link?"]
        XCTAssertTrue(dialog.staticTexts[address].waitForExistence(timeout: 5))
        dialog.buttons["Cancel"].tap()
        XCTAssertTrue(dialog.waitForNonExistence(timeout: 5))
        XCTAssertTrue(terminal.exists)
        // Reselect the address to exercise the separate single-tap dismissal path.
        link.doubleTap()
        XCTAssertTrue(app.menuItems["Copy"].waitForExistence(timeout: 5))
        link.tap()
        XCTAssertTrue(app.menuItems["Copy"].waitForNonExistence(timeout: 5))
        XCTAssertFalse(dialog.exists)
        link.tap()
        XCTAssertTrue(dialog.staticTexts[address].waitForExistence(timeout: 5))
        XCTAssertTrue(dialog.buttons["Open"].exists)
        dialog.buttons["Cancel"].tap()
        XCTAssertTrue(dialog.waitForNonExistence(timeout: 5))
        XCTAssertTrue(terminal.exists)

        // Fill the first row and print a hard line break, as a TUI does when it redraws each row.
        app.typeText("printf '\\033[2J\\033[Hhttps://example.org/%0*d\\r\\n/%s\\n' $(($(tput cols)-20)) 1 last\n")
        try await waitForText("/last", in: terminal)
        let first = try XCTUnwrap((terminal.value as? String)?.split(separator: "\n").first)
        XCTAssertTrue(first.hasPrefix("https://example.org/"))
        let continuation = terminal.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: 15, dy: 27))
        for point in [continuation, link] {
            point.tap()
            XCTAssertTrue(dialog.staticTexts[String(first) + "/last"].waitForExistence(timeout: 5))
            dialog.buttons["Cancel"].tap()
            XCTAssertTrue(dialog.waitForNonExistence(timeout: 5))
        }

        // A TUI may redraw an address using the width from before a resize.
        app.typeText("printf '\\033[2J\\033[Hhttps://example.org/%0*d\\r\\n/docs?section=%s\\n' $(($(tput cols)-21)) 1 3\n")
        try await waitForText("/docs?section=3", in: terminal)
        let prefix = try XCTUnwrap((terminal.value as? String)?.split(separator: "\n").first)
        XCTAssertTrue(prefix.hasPrefix("https://example.org/"))
        XCTAssertEqual(prefix.count, first.count - 1)
        for point in [link, continuation] {
            point.tap()
            XCTAssertTrue(dialog.staticTexts[String(prefix) + "/docs?section=3"].waitForExistence(timeout: 5))
            dialog.buttons["Cancel"].tap()
            XCTAssertTrue(dialog.waitForNonExistence(timeout: 5))
        }
    }

    @MainActor
    func testFindInGhosttyTerminalHistory() async throws {
        let app = XCUIApplication()
        let (terminal, _) = try connect(in: app, sessionVariable: "SPACEPORT_TEST_HERDR_SESSION", suffix: "-find-g")
        app.buttons["terminal.keyboard.toggle"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        let nonce = String(UUID().uuidString.prefix(5)).lowercased()
        let query = "spf" + nonce
        app.typeText("n=\(nonce)\n")
        app.typeText("echo older-spf$n\n")
        try await waitForText("older-" + query, in: terminal)
        app.typeText("echo newer-spf$n\n")
        try await waitForText("newer-" + query, in: terminal)
        app.typeText("seq 1 120; echo ready-$n\n")
        try await waitForText("ready-" + nonce, in: terminal)
        XCTAssertFalse((terminal.value as? String ?? "").contains(query))
        app.buttons["session.navigation"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForNonExistence(timeout: 5))
        await tapCompactFind(in: app)
        let field = app.textFields["history.query"]
        XCTAssertTrue(field.waitForExistence(timeout: 5))
        field.tap()
        field.typeText(query)
        app.buttons["history.submit"].tap()
        let snippet = app.staticTexts["history.excerpt"]
        func waitForSnippet(_ text: String) async {
            let found = expectation(for: NSPredicate(format: "label CONTAINS %@", text), evaluatedWith: snippet)
            await fulfillment(of: [found], timeout: 10)
        }
        await waitForSnippet("newer-" + query)
        app.buttons["history.older"].tap()
        await waitForSnippet("older-" + query)
        app.buttons["history.older"].tap()
        await waitForSnippet("newer-" + query)
        app.buttons["history.newer"].tap()
        await waitForSnippet("older-" + query)
        app.buttons["history.copy"].tap()
        XCTAssertTrue(app.buttons["history.copy"].label.contains("Copied"))
        attachScreen("Ghostty history match", in: app)
        app.buttons["history.done"].tap()
        XCTAssertTrue(app.buttons["session.navigation"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["browser.terminal"].exists)
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
    }

    @MainActor
    func tapCompactFind(in app: XCUIApplication) async {
        let find = app.buttons["session.find"]
        // Wait for the drawer to settle before XCTest computes a screen-space tap.
        let settled = expectation(for: NSPredicate { _, _ in
            MainActor.assumeIsolated { find.exists && find.isHittable && find.frame.midX < app.frame.midX / 2 }
        }, evaluatedWith: find)
        await fulfillment(of: [settled], timeout: 5)
        find.tap()
    }
}
