// ABOUTME: Captures Home's real saved-host removal card over the synthetic fixture screen.
// ABOUTME: Publishes only named PNGs; Cancel is the card's own button and the row outlives it.
import Foundation
import XCTest

#if SPACEPORT_ALERT_FIXTURE && DEBUG && targetEnvironment(simulator)
final class HostRemovalCardCaptureTests: XCTestCase {

    /// The fixture's frozen question, word for word, so a changed question fails this test instead
    /// of publishing a stale image. The counts are its own: three saved sessions, two holding a
    /// draft.
    private static let title = "Remove Draft fixture and discard 2 drafts?"
    private static let draftsLabel = "2 drafts that will be discarded"
    private static let messageDetail = "discards 2 unsent drafts on web and api"

    /// Each capture is named `synthetic-draft-host-removal-<state>`, ASCII and free of spaces: that
    /// name is the whole handover, since `.github/workflows/ios-pr-tests.yml` exports exactly these
    /// names from the result bundle through `scripts/ios-fixture-images.py`.
    @MainActor
    func testTheHostRemovalCardListsBothSyntheticDraftsAndCancelKeepsThem() throws {
        let app = XCUIApplication()
        continueAfterFailure = false
        app.launch()

        let row = app.staticTexts["api"]
        XCTAssertTrue(row.waitForExistence(timeout: 20),
                      "The fixture's Home row must render without a saved catalog")
        let before = capture(app, named: "synthetic-draft-host-removal-before")

        app.buttons["hostCardFixture.show"].tap()
        let card = app.descendants(matching: .any)
            .matching(identifier: "home.hostRemoval").firstMatch
        XCTAssertTrue(card.waitForExistence(timeout: 5), "Home's own removal card must present")
        XCTAssertTrue(card.staticTexts[Self.title].waitForExistence(timeout: 5),
                      "The card keeps the question's title")
        let drafts = app.descendants(matching: .any)
            .matching(identifier: "home.hostRemoval.drafts").firstMatch
        XCTAssertTrue(drafts.waitForExistence(timeout: 5), "The card groups the drafts it lists")
        XCTAssertEqual(drafts.label, Self.draftsLabel,
                       "The card names the group as the question does")
        for session in ["api", "web"] {
            let heading = "draft-fixture.invalid · " + session
            let line = app.descendants(matching: .any)
                .matching(NSPredicate(format: "label CONTAINS %@", heading)).firstMatch
            XCTAssertTrue(line.exists, "The card must list the \(session) draft")
        }
        let message = app.descendants(matching: .any)
            .matching(NSPredicate(format: "label CONTAINS %@", Self.messageDetail)).firstMatch
        XCTAssertTrue(message.exists, "The card keeps the question's message")
        let cancel = app.buttons["home.hostRemoval.cancel"]
        XCTAssertTrue(cancel.waitForExistence(timeout: 5), "The card keeps its Cancel button")
        XCTAssertEqual(cancel.label, "Cancel")
        XCTAssertEqual(app.buttons["home.hostRemoval.confirm"].label, "Remove and Discard",
                       "The card keeps the question's destructive answer")

        let shown = capture(app, named: "synthetic-draft-host-removal-shown")
        XCTAssertNotEqual(before, shown, "The shown capture must hold the card, not only the row")
        cancel.tap()
        XCTAssertTrue(card.waitForNonExistence(timeout: 5), "Cancel must close the card")
        XCTAssertTrue(row.waitForExistence(timeout: 5),
                      "Cancel keeps the screen the card covered, so no host was removed")
        capture(app, named: "synthetic-draft-host-removal-cancelled")
    }

    /// Attaches the app element's current frame under `name`, and returns the same PNG so the
    /// caller can check the card actually reached it.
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
