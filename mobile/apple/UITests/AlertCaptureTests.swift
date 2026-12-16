// ABOUTME: Captures Home's real SwiftUI alerts over a synthetic row without a host.
// ABOUTME: Publishes only named PNGs; each alert is cancelled and its row checked again.
import Foundation
import XCTest

#if SPACEPORT_ALERT_FIXTURE && DEBUG && targetEnvironment(simulator)
final class AlertCaptureTests: XCTestCase {

    private struct Alert {
        let slug: String
        let trigger: String
        let title: String
        let dismiss: String
    }

    /// Home's five alerts, in the order its modifiers present them. Each title is the question's
    /// own wording, so a changed alert fails the test instead of publishing a stale image. The
    /// replacement and eviction questions share the same modifier; the rename question belongs to
    /// the edit sheet.
    private static let alerts = [
        Alert(slug: "removal", trigger: "alertFixture.removal",
              title: "Remove api and discard its draft?", dismiss: "Cancel"),
        Alert(slug: "eviction", trigger: "alertFixture.eviction",
              title: "Open docs and discard a draft?", dismiss: "Cancel"),
        Alert(slug: "disconnect", trigger: "alertFixture.disconnect",
              title: "Disconnect and discard draft?", dismiss: "Cancel"),
        Alert(slug: "replacement", trigger: "alertFixture.replacement",
              title: "Open renamed and discard a draft?", dismiss: "Cancel"),
        Alert(slug: "rename", trigger: "alertFixture.rename",
              title: "Save this edit and discard a draft?", dismiss: "Cancel"),
    ]

    /// Each capture is named `synthetic-alert-<alert>-<state>`, ASCII and free of spaces: that
    /// name is the whole handover, since `.github/workflows/ios-pr-tests.yml` exports exactly
    /// these names from the result bundle through `scripts/ios-fixture-images.py`.
    @MainActor
    func testEachHomeAlertPresentsOverTheSyntheticRow() throws {
        let app = XCUIApplication()
        continueAfterFailure = false
        app.launch()

        let row = app.staticTexts["api"]
        XCTAssertTrue(row.waitForExistence(timeout: 20),
                      "The fixture's Home row must render without a saved catalog")
        XCTAssertTrue(app.staticTexts["Live · 1 needs you · 1 working"].exists,
                      "The captured row is HomeSessionRow's own live wording")

        for alert in Self.alerts {
            let before = capture(app, named: "synthetic-alert-\(alert.slug)-before")
            app.buttons[alert.trigger].tap()
            let shown = app.alerts.firstMatch
            XCTAssertTrue(shown.waitForExistence(timeout: 5), "The \(alert.slug) alert must present")
            XCTAssertTrue(shown.staticTexts[alert.title].waitForExistence(timeout: 5),
                          "The \(alert.slug) alert keeps Home's title")
            let dismiss = shown.buttons[alert.dismiss]
            XCTAssertTrue(dismiss.waitForExistence(timeout: 5),
                          "The \(alert.slug) alert keeps Home's \(alert.dismiss) button")
            let shownCapture = capture(app, named: "synthetic-alert-\(alert.slug)-shown")
            XCTAssertNotEqual(before, shownCapture,
                              "The \(alert.slug) capture must hold the alert, not only the row")
            dismiss.tap()
            XCTAssertTrue(shown.waitForNonExistence(timeout: 5), "The \(alert.slug) alert must dismiss")
            XCTAssertTrue(row.waitForExistence(timeout: 5),
                          "The Home row stays after the \(alert.slug) alert is dismissed")
            capture(app, named: "synthetic-alert-\(alert.slug)-cancelled")
        }
    }

    /// Attaches the app element's current frame under `name`, and returns the same PNG so the
    /// caller can check the alert actually reached it.
    @MainActor
    @discardableResult
    private func capture(_ app: XCUIApplication, named name: String) -> Data {
        let png = app.screenshot().pngRepresentation
        let image = XCTAttachment(data: png, uniformTypeIdentifier: "public.png")
        image.name = name
        image.lifetime = .keepAlways
        add(image)
        return png
    }
}
#endif
