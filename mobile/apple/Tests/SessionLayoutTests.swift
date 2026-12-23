// ABOUTME: Checks sidebar space against the current session window and terminal width.
// ABOUTME: Covers both Duo displays, narrow Split View, and a collapsed sidebar.
import XCTest
@testable import SpaceportMobile

final class SessionLayoutTests: XCTestCase {
    func testOnlyOffersSidebarWhenBothColumnsFitInARegularWindow() {
        XCTAssertNil(SessionLayout.sidebarWidth(in: 390, regular: false))
        XCTAssertNil(SessionLayout.sidebarWidth(in: 700, regular: false))
        XCTAssertNil(SessionLayout.sidebarWidth(in: 580, regular: true))
        XCTAssertEqual(SessionLayout.sidebarWidth(in: 669, regular: true), 248)
        XCTAssertEqual(SessionLayout.sidebarWidth(in: 951, regular: true), 280)
    }

    func testCompactKeyMenuKeepsConfiguredOrderAndShowsEveryKeyOnce() throws {
        let pages = try XCTUnwrap(TerminalKeyPages(rawValue: "esc,left,alt|left,tab,enter"))
        XCTAssertEqual(pages.compactMenuKeys, [.left, .alt, .tab, .enter])
    }

    func testToolbarFitsFullKeysThenShrinksThenPagesBeforeUsingTheCompactMenu() {
        // keyRow takes the width after trail buttons; 68 points of chrome come
        // off inside. Shrunk keycaps are 36 points; the pager needs pagerWidth.
        XCTAssertEqual(SessionLayout.keyRow(width: 183, keyCount: 6), .compact)
        XCTAssertEqual(SessionLayout.keyRow(width: 184, keyCount: 6), .paged)
        XCTAssertEqual(SessionLayout.keyRow(width: 283, keyCount: 6), .paged)
        XCTAssertEqual(SessionLayout.keyRow(width: 284, keyCount: 6), .shrunk)
        XCTAssertEqual(SessionLayout.keyRow(width: 331, keyCount: 6), .shrunk)
        XCTAssertEqual(SessionLayout.keyRow(width: 332, keyCount: 6), .flat)
        XCTAssertEqual(SessionLayout.keyRow(width: 499, keyCount: 12), .paged)
        XCTAssertEqual(SessionLayout.keyRow(width: 500, keyCount: 12), .shrunk)
        XCTAssertEqual(SessionLayout.keyRow(width: 595, keyCount: 12), .shrunk)
        XCTAssertEqual(SessionLayout.keyRow(width: 596, keyCount: 12), .flat)
    }

    func testDefaultToolbarHoldsEveryKeyOnTheDevicesItShips() {
        // Trail buttons take 46 points each and are subtracted before keyRow.
        // The 12-key default stays flat on iPad (any orientation) and iPhone
        // landscape from the 744-point class up, and wraps into two pages of
        // common keys on a phone. (Smaller landscape phones, like iPhone SE's
        // 667 points, shrink instead of staying flat.)
        let count = 12
        for width in [CGFloat(744), 768, 820, 852, 1024, 1194] {
            XCTAssertEqual(SessionLayout.keyRow(width: width - 92, keyCount: count), .flat, "width \(width)")
        }
        XCTAssertEqual(SessionLayout.keyRow(width: 852, keyCount: count), .flat)
        XCTAssertEqual(SessionLayout.keyRow(width: 667 - 92, keyCount: count), .shrunk)
        XCTAssertEqual(SessionLayout.keyRow(width: 393, keyCount: count), .paged)
        XCTAssertEqual(SessionLayout.keyRow(width: 375, keyCount: count), .paged)
        XCTAssertEqual(SessionLayout.keyRow(width: 393 - 92, keyCount: count), .paged)
        // The widest phone wraps the default into exactly two pages: 8 then 4.
        XCTAssertEqual(SessionLayout.keysPerPage(width: 393), 8)
        XCTAssertLessThanOrEqual(count, 2 * SessionLayout.keysPerPage(width: 393))
    }

    func testHardwareKeysKeepFullTargetsAndPageBetweenHistoryAndKeyboard() {
        let keys = TerminalKeyPages.hardware
        XCTAssertEqual(keys.keys, [.esc, .left, .up, .down, .right, .enter])
        let width: CGFloat = 375 - 92
        XCTAssertEqual(SessionLayout.keyRow(width: width, keyCount: keys.keys.count, hardwareKeyboard: true), .paged)
        XCTAssertEqual(SessionLayout.keysPerPage(width: width, hardwareKeyboard: true), 4)
        XCTAssertEqual(SessionLayout.keyRow(width: 423 - 92, keyCount: keys.keys.count, hardwareKeyboard: true), .paged)
        XCTAssertEqual(SessionLayout.keyRow(width: 424 - 92, keyCount: keys.keys.count, hardwareKeyboard: true), .flat)
        XCTAssertEqual(SessionLayout.keyRow(width: 183, keyCount: keys.keys.count, hardwareKeyboard: true), .compact)
        XCTAssertEqual(keys.compactMenuKeys, Array(keys.keys.dropFirst()))
    }

    func testHardwareKeyboardCollapsesTheRowToTheKeysHardwareLacks() {
        // A software keyboard stands tall; a hardware keyboard leaves only its
        // thin accessory bar; hidden reports zero and decides nothing.
        XCTAssertFalse(SessionLayout.isHardwareKeyboard(frameHeight: 0, coalesced: false))
        XCTAssertFalse(SessionLayout.isHardwareKeyboard(frameHeight: 216, coalesced: false))
        XCTAssertFalse(SessionLayout.isHardwareKeyboard(frameHeight: 346, coalesced: false))
        XCTAssertTrue(SessionLayout.isHardwareKeyboard(frameHeight: 44, coalesced: false))
        XCTAssertTrue(SessionLayout.isHardwareKeyboard(frameHeight: 54, coalesced: false))
        XCTAssertTrue(SessionLayout.isHardwareKeyboard(frameHeight: 71, coalesced: false))
        XCTAssertTrue(SessionLayout.isHardwareKeyboard(frameHeight: 99, coalesced: false))
        XCTAssertFalse(SessionLayout.isHardwareKeyboard(frameHeight: 100, coalesced: false))
    }

    func testConnectedHardwareKeyboardCollapsesTheRowWithoutAnyFrameChange() {
        // A session that opens with a hardware keyboard already attached gets
        // no frame change at all, so the connection alone has to decide it.
        XCTAssertTrue(SessionLayout.isHardwareKeyboard(frameHeight: 0, coalesced: true))
        XCTAssertTrue(SessionLayout.isHardwareKeyboard(frameHeight: 300, coalesced: true))
        XCTAssertFalse(SessionLayout.isHardwareKeyboard(frameHeight: 0, coalesced: false))
        XCTAssertTrue(SessionLayout.isHardwareKeyboard(frameHeight: 44, coalesced: false))
        XCTAssertFalse(SessionLayout.isHardwareKeyboard(frameHeight: 300, coalesced: false))
    }

    func testOrientationMatrixForTheDefaultToolbar() {
        // Four orientations across the device classes the app ships to. The
        // 12-key default holds flat on every iPad orientation and iPhone
        // landscape, and wraps into two pages of common keys in portrait.
        let count = 12
        let iPad = [CGFloat(744), 768, 820, 834, 1024, 1194, 1366]
        for width in iPad {
            XCTAssertEqual(SessionLayout.keyRow(width: width - 92, keyCount: count), .flat, "iPad width \(width)")
            XCTAssertEqual(SessionLayout.keyRow(width: width, keyCount: count), .flat, "iPad width \(width)")
        }
        XCTAssertEqual(SessionLayout.keyRow(width: 852, keyCount: count), .flat, "iPhone landscape")
        XCTAssertEqual(SessionLayout.keyRow(width: 667 - 92, keyCount: count), .shrunk, "iPhone SE landscape")
        for width in [CGFloat(320), 375, 393, 402, 430] {
            XCTAssertEqual(SessionLayout.keyRow(width: width, keyCount: count), .paged, "iPhone portrait \(width)")
            XCTAssertEqual(SessionLayout.keyRow(width: width - 92, keyCount: count), .paged, "iPhone portrait with history \(width)")
        }
    }

    func testPagerCarriesSixteenKeysInsteadOfCollapsing() {
        // A user-built 16-key toolbar pages instead of collapsing to the menu.
        XCTAssertEqual(SessionLayout.keyRow(width: 393, keyCount: 16), .paged)
        XCTAssertEqual(SessionLayout.keyRow(width: 375 - 46, keyCount: 16), .paged)
        XCTAssertEqual(SessionLayout.keyRow(width: 320, keyCount: 16), .paged)
    }

    func testPagerPagesFitTheirWidthEvenWithTrailButtons() {
        // keysPerPage takes the same width keyRow takes (trail buttons already
        // subtracted). A page must fit the strip the pager actually renders in:
        // 68 points of chrome and 8 of pager padding come off, 36 per key.
        // iPhone portrait with both trail buttons: keyRowWidth 301, page ≈ 225.
        XCTAssertEqual(SessionLayout.keysPerPage(width: 301), 6)
        XCTAssertEqual(SessionLayout.keysPerPage(width: 184), 3)
        XCTAssertEqual(SessionLayout.keysPerPage(width: 1194 - 92), 28)
        XCTAssertEqual(SessionLayout.keysPerPage(width: 0), 1)
        // A page stays inside the strip it renders in: keyRowWidth minus the
        // toggle (46), outer padding (16), HStack gap (6) and pager padding (8).
        for width in [CGFloat(184), 283, 301, 320, 393] {
            XCTAssertLessThanOrEqual(CGFloat(SessionLayout.keysPerPage(width: width)) * 36, width - 76, "width \(width)")
        }
    }

    func testTypingAndComposingOnBothDisplays() {
        for (width, regular, keyboard, composing, collapsed, expected): (CGFloat, Bool, Bool, Bool, Bool, SessionLayout.Sidebar) in [
            (840, true, false, false, false, .full(252)),
            (840, true, true, false, false, .rail),
            (840, true, false, false, true, .rail),
            (840, true, true, true, false, .hidden),
            (390, false, true, false, false, .hidden)
        ] {
            XCTAssertEqual(SessionLayout.sidebar(width: width, regular: regular, keyboard: keyboard,
                                                  composing: composing, userCollapsed: collapsed), expected)
        }
    }

    func testSidebarMotionRespectsReduceMotionAndCompactWindows() {
        let full = SessionLayout.Sidebar.full(248)
        let rail = SessionLayout.Sidebar.rail
        XCTAssertNotNil(full.transitionAnimation(reduceMotion: false))
        XCTAssertEqual(full.transitionAnimation(reduceMotion: false), rail.transitionAnimation(reduceMotion: false))
        XCTAssertNil(full.transitionAnimation(reduceMotion: true))
        XCTAssertNil(rail.transitionAnimation(reduceMotion: true))
        XCTAssertNil(SessionLayout.Sidebar.hidden.transitionAnimation(reduceMotion: false))
    }

    func testWaitingInterruptFollowsNewTransitionsAndHonorsLater() {
        var waiting = WaitingInterrupt()
        func update(_ events: [String: UInt64], typing: Bool = true, boot: String = "a") {
            waiting.update(boot: boot, waiting: events, focused: "here", typing: typing)
        }
        update(["already": 1])
        XCTAssertNil(waiting.pane)
        update(["already": 1, "here": 2, "new": 3])
        XCTAssertEqual(waiting.pane, "new")
        waiting.dismiss()
        update(["already": 1, "here": 2, "new": 3])
        XCTAssertNil(waiting.pane)
        update(["first": 4, "second": 5])
        XCTAssertEqual(waiting.pane, "second")
        update(["first": 4])
        XCTAssertNil(waiting.pane)
        update(["offline": 9], typing: false)
        update(["offline": 9])
        XCTAssertNil(waiting.pane)
        update(["otherBoot": 10], boot: "b")
        XCTAssertNil(waiting.pane)
    }
}
