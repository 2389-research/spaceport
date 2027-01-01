// ABOUTME: Shows a synthetic terminal image over SSH and checks where the app draws it.
// ABOUTME: Requires a disposable session with mobile/test-support/show-terminal-image on its PATH.
import XCTest

final class TerminalImageWorkflowTests: XCTestCase {
    @MainActor
    func testTerminalImageAppearsAndScrollsWithItsText() async throws {
        let app = XCUIApplication()
        let workflow = SessionWorkflowTests()
        let (terminal, _) = try workflow.connect(in: app, sessionVariable: "SPACEPORT_TEST_IMAGE_SESSION")
        app.buttons["terminal.keyboard.toggle"].tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        // The session may still show an earlier run.
        app.typeText("clear\n")
        try await waitFor("last row", in: terminal, shown: false)
        app.typeText("show-terminal-image\n")
        try await waitFor("last row", in: terminal)
        // Herdr answers a pixel query only when the attachment reports a real size.
        XCTAssertFalse((terminal.value as? String)?.contains("pixels none") == true)
        let (first, divider) = try await chart(in: terminal)
        capture("Terminal image")
        // Seven rows between the two lines of text, 32 columns wide.
        let row = first.height / 7
        XCTAssertEqual(first.minX, 0, accuracy: 1)
        // The colors meet in the middle only when the whole picture is there.
        XCTAssertEqual(divider, first.midX, accuracy: 1)
        XCTAssertEqual(first.minY, row, accuracy: 2)
        app.typeText("seq 1 40\n")
        try await waitFor("40", in: terminal)
        try await chartLeaves(terminal)
        capture("Terminal image scrolled away")
        app.typeText("show-terminal-image\n")
        try await waitFor("last row", in: terminal)
        let (again, _) = try await chart(in: terminal)
        XCTAssertEqual(again, first)
        app.typeText("show-terminal-image --clear\n")
        try await waitFor("images cleared", in: terminal)
        try await chartLeaves(terminal)
    }

    /// Waits for the chart's two colors. Returns their bounds and where they meet, in points.
    @MainActor
    private func chart(in terminal: XCUIElement) async throws -> (CGRect, CGFloat) {
        for _ in 0..<20 {
            if let found = Self.bounds(in: terminal.screenshot().image) { return found }
            try await Task.sleep(for: .milliseconds(100))
        }
        return try XCTUnwrap(nil as (CGRect, CGFloat)?, "The terminal image never appeared.")
    }

    @MainActor
    private func chartLeaves(_ terminal: XCUIElement) async throws {
        for _ in 0..<20 {
            if Self.bounds(in: terminal.screenshot().image) == nil { return }
            try await Task.sleep(for: .milliseconds(100))
        }
        XCTFail("The terminal image stayed after its text left.")
    }

    private static func bounds(in shot: UIImage) -> (CGRect, CGFloat)? {
        guard let image = shot.cgImage, let space = CGColorSpace(name: CGColorSpace.sRGB) else { return nil }
        let width = image.width, height = image.height
        var pixels = [UInt8](repeating: 0, count: width * height * 4)
        guard let context = CGContext(data: &pixels, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
                                      space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return nil }
        context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
        func near(_ start: Int, _ color: [Int]) -> Bool {
            zip(0..<3, color).allSatisfy { abs(Int(pixels[start + $0]) - $1) < 24 }
        }
        var left = width, right = -1, top = height, bottom = -1, divider = width, blue = 0, orange = 0
        for y in 0..<height {
            for x in 0..<width {
                let start = (y * width + x) * 4
                let isBlue = near(start, [0x00, 0x66, 0xbb]), isOrange = near(start, [0xd7, 0x55, 0x13])
                guard isBlue || isOrange else { continue }
                if isBlue { blue += 1 } else { orange += 1; divider = min(divider, x) }
                (left, right, top, bottom) = (min(left, x), max(right, x), min(top, y), max(bottom, y))
            }
        }
        guard blue > 1_000, orange > 1_000 else { return nil }
        let scale = shot.scale
        let frame = CGRect(x: CGFloat(left) / scale, y: CGFloat(top) / scale,
                           width: CGFloat(right - left + 1) / scale, height: CGFloat(bottom - top + 1) / scale)
        return (frame, CGFloat(divider) / scale)
    }

    @MainActor
    private func waitFor(_ text: String, in terminal: XCUIElement, shown: Bool = true) async throws {
        let settled = expectation(for: NSPredicate { value, _ in
            MainActor.assumeIsolated { ((value as? XCUIElement)?.value as? String)?.contains(text) == shown }
        }, evaluatedWith: terminal)
        await fulfillment(of: [settled], timeout: 10)
    }

    @MainActor
    private func capture(_ name: String) {
        let shot = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
    }
}
