// ABOUTME: Checks persisted keyboard layouts and the geometry used by terminal rendering.
// ABOUTME: Covers custom slots, corrupt preferences and host resize dimensions.
import SwiftUI
import XCTest
@testable import SpaceportMobile

final class TerminalPreferencesTests: XCTestCase {
    @MainActor
    func testHardwareToolbarFitsHistoryAndKeyboardOnBothDuoDisplays() {
        for width: CGFloat in [320, 375, 390, 420, 423, 424, 670] {
            for history in 0...2 {
                let toolbar = SessionToolbar(width: width, keyboard: false, hardwareKeyboard: true,
                                             modifiers: .constant(0), sendKey: { _, _ in }, toggleKeyboard: {},
                                             back: history > 0 ? {} : nil, forward: history > 1 ? {} : nil)
                let host = UIHostingController(rootView: toolbar)
                let size = host.sizeThatFits(in: CGSize(width: width, height: 100))
                XCTAssertLessThanOrEqual(size.width, width, "Width \(width), history buttons \(history)")
                XCTAssertEqual(size.height, SessionToolbar.rowHeight)
            }
        }
    }

    @MainActor
    func testToolbarUsesOneRowAtPhoneAndTabletWidths() {
        for width: CGFloat in [208, 320, 375, 669, 951] {
            let sidebar = SessionLayout.sidebarWidth(in: width, regular: width >= 600)
            let terminalWidth = width - (sidebar ?? 0)
            let toolbar = SessionToolbar(width: terminalWidth, keyboard: true, modifiers: .constant(0),
                                         sendKey: { _, _ in }, toggleKeyboard: {})
            let host = UIHostingController(rootView: toolbar)
            let size = host.sizeThatFits(in: CGSize(width: terminalWidth, height: 500))
            XCTAssertLessThanOrEqual(size.height, 48, "Toolbar height at width \(width)")
            XCTAssertLessThanOrEqual(size.width, terminalWidth)
        }
    }

    @MainActor
    func testOnlyTheDockedToolbarPaintsTheOuterMargin() throws {
        // The toolbar is one row at every key count, so its height is fixed and
        // the margin probe is a point, not a search: three points into the
        // eight-point horizontal padding, on the middle row, clear of both the
        // image edge and the keycaps that begin at the padding's inner edge.
        let size = CGSize(width: 720, height: SessionToolbar.rowHeight)
        let sample = CGPoint(x: 3, y: size.height / 2)
        for keyboard in [false, true] {
            let toolbar = SessionToolbar(width: size.width, keyboard: keyboard, modifiers: .constant(0),
                                         sendKey: { _, _ in }, toggleKeyboard: {})
            let renderer = ImageRenderer(content: toolbar.frame(width: size.width, height: size.height)
                .environment(\.colorScheme, .light))
            // Rasterize into a bitmap this test owns. The renderer's cgImage
            // export yields nil with no stated reason when it cannot produce
            // one, which leaves a failed run saying nothing about the pixels;
            // its drawing closure always runs, so the probe below reports what
            // the renderer actually painted.
            let context = try XCTUnwrap(CGContext(data: nil, width: Int(size.width), height: Int(size.height),
                                                  bitsPerComponent: 8, bytesPerRow: Int(size.width) * 4,
                                                  space: CGColorSpaceCreateDeviceRGB(),
                                                  bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue))
            var drawn = CGSize.zero
            renderer.render(rasterizationScale: 1) { reported, draw in
                drawn = reported
                draw(context)
            }
            XCTAssertEqual(drawn, size, "keyboard=\(keyboard)")
            let alphaOffset = Int(sample.y) * Int(size.width) * 4 + Int(sample.x) * 4 + 3
            let opacity = try XCTUnwrap(context.data).load(fromByteOffset: alphaOffset, as: UInt8.self)
            XCTAssertEqual(opacity, keyboard ? 255 : 0,
                           "keyboard=\(keyboard), sample=\(sample), size=\(drawn)")
        }
    }

    @MainActor
    func testOpenTerminalHeaderFitsOneControlRow() {
        for width: CGFloat in [320, 590] {
            let header = TerminalHeader(view: nil, width: width, location: "A long session name on the open display",
                                        address: SSHAddress(hostname: "example.test", port: 22, username: "pilot"),
                                        folded: false, composing: false, navigate: {}, select: { _ in },
                                        find: {}, home: {}, newTerminal: {}, compose: {})
            let host = UIHostingController(rootView: header)
            let size = host.sizeThatFits(in: CGSize(width: width, height: 120))
            XCTAssertEqual(size.height, 44, accuracy: 0.5)
            XCTAssertLessThanOrEqual(size.width, width)
        }
    }

    @MainActor
    func testSessionHeaderFitsWithSplitPanesAndAWaitingAgent() {
        let panes = ["Search", "API", "Docs"].enumerated().map { index, name in
            MobilePane(stateChangeSeq: nil, agentName: "Agent for \(name)", id: name, tabId: "t",
                       label: name, status: index == 1 ? "blocked" : "working")
        }
        let map = MobilePaneMap(columns: 90, rows: 30, panes: panes.enumerated().map { index, pane in
            MobilePaneRect(id: pane.id, x: UInt16(30 * index), y: 0, width: 30, height: 30)
        })
        let view = MobileView(version: 1, bootId: "boot", workspaces: [.init(id: "w", label: "Atlas", status: "working")],
                              tabs: [.init(id: "t", workspaceId: "w", label: "Client", status: "working")],
                              panes: panes, paneMap: map, focusedWorkspace: "w", focusedTab: "t", focusedPane: "Search",
                              terminal: nil, inputTarget: nil, error: nil, disconnected: false, hostChallenge: nil,
                              goToPending: false, goToArrival: nil)
        for (width, folded) in [(CGFloat(320), false), (371, false), (420, false), (370, true), (390, true)] {
            let header = TerminalHeader(view: view, width: width, location: "Atlas",
                                        address: SSHAddress(hostname: "example.test", port: 22, username: "pilot"),
                                        folded: folded, composing: false, navigate: {}, select: { _ in },
                                        find: {}, home: {}, newTerminal: {}, compose: {})
            for textSize in [DynamicTypeSize.large, .accessibility2] {
                let host = UIHostingController(rootView: header.dynamicTypeSize(textSize))
                let size = host.sizeThatFits(in: CGSize(width: width, height: 160))
                XCTAssertLessThanOrEqual(size.width, width, "\(width) pt, \(textSize)")
                if textSize == .large {
                    XCTAssertEqual(size.height, folded ? 50 : 44, accuracy: 0.5)
                } else {
                    XCTAssertGreaterThanOrEqual(size.height, 88, "Give the location and actions their own rows")
                }
            }
        }
    }

    func testShiftLeftIsOneSavedKeyAndLeavesLeftAlone() throws {
        let layout = try XCTUnwrap(TerminalKeyPages(rawValue: "shiftLeft,left"))
        XCTAssertEqual(layout.keys.map(\.keycap), ["⇧←", "←"])
        XCTAssertEqual(layout.keys.map(\.action), [.key("Left", 1), .key("Left", 0)])
        XCTAssertEqual(TerminalKeyPages(rawValue: layout.rawValue), layout)
    }

    func testCustomKeysSurviveSavingAndDeletingSlots() throws {
        // The model is one flat ordered list; the storage groups it in threes.
        let keys = try XCTUnwrap(TerminalKeyPages(rawValue: "shiftTab,shift,alt|left,pageDown,right"))
        let suite = "spaceport-tests." + UUID().uuidString
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        defaults.set(keys.rawValue, forKey: TerminalPreferences.toolbarKeys)
        let saved = try XCTUnwrap(defaults.string(forKey: TerminalPreferences.toolbarKeys))
        let reloaded = try XCTUnwrap(TerminalKeyPages(rawValue: saved))
        XCTAssertEqual(reloaded.keys, [.shiftTab, .shift, .alt, .left, .pageDown, .right])
    }

    func testFlatEditingAppendsReplacesAndDeletesWithinTheBudget() {
        var keys = TerminalKeyPages.standard
        XCTAssertEqual(keys.keys.count, 12)
        keys.append(.f5)
        XCTAssertEqual(keys.keys.last, .f5)
        keys.replace(index: 0, with: .alt)
        XCTAssertEqual(keys.keys.first, .alt)
        keys.delete(at: IndexSet(integer: 0))
        XCTAssertEqual(keys.keys.count, 12)
        // The budget holds at sixteen and the last key cannot be removed.
        while keys.canAddKey { keys.append(.esc) }
        XCTAssertEqual(keys.keys.count, 16)
        keys.append(.esc)
        XCTAssertEqual(keys.keys.count, 16)
        // Delete the substituted first slot, then everything after it: the
        // only survivor is Escape, the editor's own default for a new slot.
        keys.delete(at: IndexSet(integer: 0))
        keys.delete(at: IndexSet((1..<keys.keys.count)))
        XCTAssertEqual(keys.keys.count, 1)
        XCTAssertEqual(keys.keys.first, .esc)
        // Edits round-trip through the storage format.
        XCTAssertEqual(TerminalKeyPages(rawValue: keys.rawValue)?.keys, keys.keys)
    }

    func testMalformedOrUnknownSlotsDoNotBecomeCommands() {
        for value in ["", "ctrl,esc,tab,alt", "ctrl,rm,tab", "ctrl,esc,tab|"] {
            XCTAssertNil(TerminalKeyPages(rawValue: value))
        }
    }

    func testFunctionKeysAndInsertSendTheirWireNames() {
        for number in 1...12 {
            let key = TerminalKey.allCases.first { $0.rawValue == "f\(number)" }
            XCTAssertEqual(key?.action, .key("F\(number)", 0), "F\(number)")
            XCTAssertEqual(key?.keycap, "F\(number)")
        }
        XCTAssertEqual(TerminalKey.insert.action, .key("Insert", 0))
    }

    func testEveryCatalogKeyMapsToAKeyTheControllerAccepts() {
        // The wire names each toolbar key sends must stay inside the Rust
        // controller's key_code match: named keys, F1-F12, or one character.
        let named = Set(["Backspace", "Enter", "Left", "Right", "Up", "Down",
                         "Home", "End", "PageUp", "PageDown", "Tab", "BackTab",
                         "Delete", "Insert", "Esc"] + (1...12).map { "F\($0)" })
        for key in TerminalKey.allCases {
            guard case let .key(name, _) = key.action else { continue }
            XCTAssertTrue(named.contains(name), "\(key.rawValue) sends \(name)")
        }
    }

    func testStandardRoundTripsThroughItsOwnParser() {
        // A default the parser rejects would silently drop a user's edits on
        // relaunch: AppStorage falls back to the default when parsing fails.
        XCTAssertEqual(TerminalKeyPages(rawValue: TerminalKeyPages.standard.rawValue)?.pages,
                       TerminalKeyPages.standard.pages)
    }

    func testRaggedPagesParseAndStayRagged() throws {
        let ragged = try XCTUnwrap(TerminalKeyPages(rawValue: "ctrl,esc,tab|right,enter"))
        XCTAssertEqual(ragged.pages, [[.ctrl, .esc, .tab], [.right, .enter]])
        XCTAssertEqual(ragged.rawValue, "ctrl,esc,tab|right,enter")
    }

    @MainActor
    func testTerminalSelectionFollowsVisibleCellsAndIncludesWideGlyphs() {
        func cell(_ text: String, skipped: Bool = false, hidden: Bool = false) -> MobileCell {
            MobileCell(symbol: text, fg: 0, bg: 0, modifier: hidden ? 128 : 0, skip: skipped)
        }
        let surface = MobileTerminal(width: 8, height: 1,
                                     cells: [cell("a"), cell("猫"), cell("", skipped: true), cell("b"),
                                             cell(" "), cell("x", hidden: true), cell("!"), cell(" ")],
                                     cursorX: nil, cursorY: nil)
        let display = TerminalDisplay(terminal: surface, metrics: TerminalMetrics(textSize: 13))
        let size = CGSize(width: 64, height: 17)
        let wide = display.word(at: CGPoint(x: 17, y: 8), in: size)
        XCTAssertEqual(wide?.text, "a猫b")
        XCTAssertEqual(wide?.rect, CGRect(x: 0, y: 0, width: 32, height: 17))
        XCTAssertNil(display.word(at: CGPoint(x: 41, y: 8), in: size))
        XCTAssertEqual(display.word(at: CGPoint(x: 49, y: 8), in: size)?.text, "!")
        XCTAssertNil(display.word(at: CGPoint(x: 65, y: 8), in: size))
    }

    func testTextSizeChangesReportedGridAndFittedCellTogether() {
        let size = CGSize(width: 320, height: 340)
        let regular = TerminalMetrics(textSize: 13)
        let large = TerminalMetrics(textSize: 20)
        let regularGrid = regular.viewport(size: size, scale: 2)
        let largeGrid = large.viewport(size: size, scale: 2)
        XCTAssertEqual(regularGrid.columns, 40)
        XCTAssertEqual(regularGrid.rows, 20)
        XCTAssertLessThan(largeGrid.columns, regularGrid.columns)
        XCTAssertLessThan(largeGrid.rows, regularGrid.rows)
        XCTAssertEqual(large.cell.width * 2, CGFloat(largeGrid.cellWidth))
        XCTAssertEqual(large.cell.height * 2, CGFloat(largeGrid.cellHeight))
        XCTAssertEqual(large.fittedCell(in: size, columns: 80, rows: 40), CGSize(width: 4, height: 8.5))
        XCTAssertEqual(TerminalMetrics(textSize: -100).pointSize, CGFloat(TerminalPreferences.textRange.lowerBound))
    }
}

extension TerminalPreferencesTests {
    @MainActor
    func testTerminalStudyDockFitsOneRowAndKeepsBothDirectionsOfHistory() {
        for width: CGFloat in [320, 370, 390, 669, 1280] {
            let dock = TerminalDock(header: TerminalHeader(view: nil, width: width, location: "main",
                address: SSHAddress(hostname: "atlas.local", port: 22, username: "demo"),
                folded: width < 620, composing: false, navigate: {}, select: { _ in }, find: {}, home: {},
                newTerminal: {}, compose: {}), keyboard: false, hardware: false, showKeys: .constant(false),
                page: .constant(0), toggleKeyboard: {}, back: {}, forward: {})
            let host = UIHostingController(rootView: dock)
            let size = host.sizeThatFits(in: CGSize(width: width, height: 200))
            XCTAssertLessThanOrEqual(size.width, width)
            XCTAssertEqual(size.height, 54)
        }
    }
}

extension TerminalPreferencesTests {
    @MainActor
    func testDockedToolbarFitsPhoneAndDuoWithAnArmedModifier() {
        for width: CGFloat in [320, 370, 390, 669, 1280] {
            let toolbar = SessionToolbar(width: width, keyboard: true, modifiers: .constant(2),
                                         sendKey: { _, _ in }, toggleKeyboard: {}, dockPage: .constant(1))
            let host = UIHostingController(rootView: toolbar)
            let size = host.sizeThatFits(in: CGSize(width: width, height: 200))
            XCTAssertLessThanOrEqual(size.width, width)
            XCTAssertEqual(size.height, SessionToolbar.rowHeight)
        }
    }
}
