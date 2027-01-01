// ABOUTME: Checks decoding limits and placement of terminal images over Ghostty.
// ABOUTME: Uses synthetic pixels and malformed bytes like those a remote program could send.
import UIKit
import XCTest
@testable import SpaceportMobile

@MainActor
final class TerminalImagesTests: XCTestCase {
    private func placement(_ serial: UInt64, x: Double = 0, y: Double = 0) -> MobileImagePlacement {
        MobileImagePlacement(serial: serial, x: x, y: y, width: 4, height: 2,
                             cropX: 0.25, cropY: 0, cropWidth: 0.5, cropHeight: 1, z: 0)
    }

    private func png(_ width: Int, _ height: Int) -> Data {
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        return UIGraphicsImageRenderer(size: CGSize(width: width, height: height), format: format).pngData { context in
            UIColor.red.setFill()
            context.fill(CGRect(x: 0, y: 0, width: width, height: height))
        }
    }

    private let dot = MobileImage(format: .rgb, width: 2, height: 1, data: Data([255, 0, 0, 0, 0, 255]))

    func testEachFormatDecodes() throws {
        XCTAssertEqual(TerminalImageDecoder.decode(dot)?.width, 2)
        let clear = MobileImage(format: .rgba, width: 1, height: 2, data: Data(repeating: 9, count: 8))
        XCTAssertEqual(TerminalImageDecoder.decode(clear)?.height, 2)
        let picture = MobileImage(format: .png, width: 30, height: 20, data: png(30, 20))
        let decoded = try XCTUnwrap(TerminalImageDecoder.decode(picture))
        XCTAssertEqual([decoded.width, decoded.height], [30, 20])
    }

    func testMalformedAndOversizedImagesAreRefused() {
        let good = png(30, 20)
        let refused: [MobileImage] = [
            .init(format: .png, width: 31, height: 20, data: good),
            .init(format: .png, width: 30, height: 20, data: Data("not a png".utf8)),
            .init(format: .png, width: 30, height: 20, data: Data()),
            .init(format: .rgb, width: 2, height: 1, data: Data([1, 2, 3])),
            .init(format: .rgba, width: 0, height: 1, data: Data()),
            .init(format: .png, width: 10_001, height: 1, data: good),
            .init(format: .png, width: 10_000, height: 10_000, data: good),
        ]
        for image in refused { XCTAssertNil(TerminalImageDecoder.decode(image), "\(image.format) \(image.width)x\(image.height)") }
        let jpeg = UIImage(data: good)!.jpegData(compressionQuality: 1)!
        XCTAssertNil(TerminalImageDecoder.decode(.init(format: .png, width: 30, height: 20, data: jpeg)))
    }

    func testALargeImageShrinksToTheScreen() throws {
        let wide = MobileImage(format: .rgb, width: 6_000, height: 10, data: Data(count: 180_000))
        XCTAssertEqual(TerminalImageDecoder.decode(wide)?.width, TerminalImageDecoder.maxSide)
    }

    func testPlacementFollowsTheCellGridWithoutTakingTouches() throws {
        let view = TerminalImageView()
        view.frame = CGRect(x: 0, y: 0, width: 200, height: 200)
        view.cell = CGSize(width: 10, height: 20)
        view.show([placement(1, x: 1.5, y: 3), placement(2)], images: [1: try XCTUnwrap(TerminalImageDecoder.decode(dot))])
        // The second image has no picture yet, so its gap stays blank.
        let layer = try XCTUnwrap(view.layer.sublayers?.first)
        XCTAssertEqual(view.layer.sublayers?.count, 1)
        XCTAssertEqual(layer.frame, CGRect(x: 15, y: 60, width: 40, height: 40))
        XCTAssertEqual(layer.contentsRect, CGRect(x: 0.25, y: 0, width: 0.5, height: 1))
        view.cell = CGSize(width: 5, height: 10)
        XCTAssertEqual(layer.frame, CGRect(x: 7.5, y: 30, width: 20, height: 20))
        XCTAssertNil(view.hitTest(CGPoint(x: 20, y: 40), with: nil))
        view.show([], images: [:])
        XCTAssertTrue(view.layer.sublayers?.isEmpty ?? true)
    }

    func testAnImageMissedBetweenScenesLoadsWithTheNextOne() async throws {
        let dot = dot
        let loads = LoadLog()
        let missed = expectation(description: "first load missed"), shown = expectation(description: "image shown")
        let images = TerminalImages(load: { serial in
            loads.append(serial)
            if loads.serials.count > 1 { return dot }
            missed.fulfill()
            return nil
        }, changed: { _, pictures in
            if pictures[1] != nil { shown.fulfill() }
        })
        images.receive([placement(1)])
        await fulfillment(of: [missed], timeout: 5)
        images.receive([placement(1)])
        await fulfillment(of: [shown], timeout: 5)
        XCTAssertEqual(loads.serials, [1, 1])
    }

    func testTheSharedGridOnlyGrowsAroundAnAttachedPane() {
        let phone = Viewport(columns: 41, rows: 32, cellWidth: 29, cellHeight: 63)
        let open = Viewport.initial.growing(toHold: phone)
        XCTAssertEqual(open, Viewport(columns: 80, rows: 34, cellWidth: 29, cellHeight: 63))
        let keyboard = Viewport(columns: 41, rows: 19, cellWidth: 29, cellHeight: 63)
        XCTAssertEqual(open.growing(toHold: keyboard), open)
        let wide = Viewport(columns: 100, rows: 40, cellWidth: 20, cellHeight: 44)
        XCTAssertEqual(open.growing(toHold: wide), Viewport(columns: 103, rows: 42, cellWidth: 20, cellHeight: 44))
    }

    func testImagesDecodeOnceMoveAtOnceAndForgetBadBytes() async throws {
        let dot = dot
        let loads = LoadLog()
        let shown = expectation(description: "good image shown")
        shown.assertForOverFulfill = false
        var latest: ([MobileImagePlacement], [UInt64: CGImage]) = ([], [:])
        let images = TerminalImages(load: { serial in
            loads.append(serial)
            return serial == 1 ? MobileImage(format: .png, width: 1, height: 1, data: Data([0])) : dot
        }, changed: { placements, pictures in
            latest = (placements, pictures)
            if pictures[2] != nil { shown.fulfill() }
        })
        images.receive([placement(1), placement(2)])
        await fulfillment(of: [shown], timeout: 5)
        images.receive([placement(1, y: 4), placement(2, y: 5)])
        XCTAssertEqual(latest.0.map(\.y), [4, 5])
        XCTAssertEqual(Set(latest.1.keys), [2])
        XCTAssertEqual(loads.serials, [1, 2])
        images.receive([])
        XCTAssertTrue(latest.1.isEmpty)
    }
}

private final class LoadLog: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [UInt64] = []
    var serials: [UInt64] { lock.withLock { values } }
    func append(_ serial: UInt64) { lock.withLock { values.append(serial) } }
}
