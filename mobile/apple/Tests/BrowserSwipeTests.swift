// ABOUTME: Checks that browser drags follow the finger without taking over row actions.
// ABOUTME: Covers the opposite edges for returning to a terminal and browsing a parent.
import XCTest
@testable import SpaceportMobile

final class BrowserSwipeTests: XCTestCase {
    func testClosedAndOpenBrowserClampAtBothEnds() {
        XCTAssertEqual(BrowserSwipe.offset(open: false, drag: 95, width: 320), 95)
        XCTAssertEqual(BrowserSwipe.offset(open: true, drag: -95, width: 320), 225)
        XCTAssertEqual(BrowserSwipe.offset(open: false, drag: -5, width: 320), 0)
        XCTAssertEqual(BrowserSwipe.offset(open: true, drag: 30, width: 320), 320)
        XCTAssertEqual(BrowserSwipe.offset(open: false, drag: 440, width: 320), 320)
    }

    func testBrowserEdgesRespectDirectionAndLeaveRowsAndScrollingAlone() {
        func action(_ x: CGFloat, _ dx: CGFloat, _ dy: CGFloat = 0) -> BrowserSwipe.Edge? {
            BrowserSwipe.edge(start: x, translation: CGSize(width: dx, height: dy), width: 320)
        }
        XCTAssertEqual(action(319, -75), .terminal)
        XCTAssertEqual(action(2, 75), .parent)
        XCTAssertNil(action(140, 80))
        XCTAssertNil(action(319, 80))
        XCTAssertNil(action(2, -80))
        XCTAssertNil(action(319, -30, 52))
        XCTAssertNil(action(2, 0))
    }
}
