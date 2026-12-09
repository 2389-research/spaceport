// ABOUTME: Checks when a session opened from Home can present its workspace browser.
// ABOUTME: Uses the terminal's actual column layout for fold and Split View transitions.
import XCTest
@testable import SpaceportMobile

final class HomeBrowserPlacementTests: XCTestCase {
    func testWaitsForUsableGeometryAndTheSelectedSession() {
        let browser = GoToBrowserState(page: .workspaces)
        XCTAssertNil(SessionLayout.homeBrowser(width: 0, regular: true, ready: true, browser: browser))
        XCTAssertNil(SessionLayout.homeBrowser(width: 840, regular: true, ready: false, browser: browser))
        XCTAssertEqual(SessionLayout.homeBrowser(width: 840, regular: true, ready: true, browser: browser), .sidebar)
    }

    func testResizingAcrossTheSidebarThresholdMovesTheBrowser() {
        let widths: [CGFloat] = [840, 619, 620, 390]
        let browser = GoToBrowserState(page: .workspaces)
        XCTAssertEqual(widths.map { SessionLayout.homeBrowser(width: $0, regular: true, ready: true, browser: browser) },
                       [.sidebar, .compact, .sidebar, .compact])
        XCTAssertEqual(SessionLayout.homeBrowser(width: 840, regular: false, ready: true, browser: browser), .compact)
    }

    func testWaitsForTheOwningPickerToFinishTheJumpAndShowAnyFailure() {
        let pane = GoToPane(workspace: MobileWorkspace(id: "w", label: "Mission", status: ""),
                            tab: MobileTab(id: "t", workspaceId: "w", label: "Shell", status: ""),
                            pane: MobilePane(stateChangeSeq: nil, agentName: nil, id: "p", tabId: "t", label: "Shell", status: ""))
        let jump = GoToSheet.Jump(started: .now, pane: pane, expectedAgent: nil, boot: "boot",
                                  generation: UUID(), revision: 3, keyboard: .closed)
        var state = GoToBrowserState(page: .workspaces)
        state.sheetRequest = jump
        XCTAssertNil(SessionLayout.homeBrowser(width: 840, regular: true, ready: true, browser: state))
        state.sheetRequest = nil
        state.sheetIssue = "Pane unavailable"
        XCTAssertNil(SessionLayout.homeBrowser(width: 840, regular: true, ready: true, browser: state))
        state.sheetIssue = nil
        XCTAssertEqual(SessionLayout.homeBrowser(width: 840, regular: true, ready: true, browser: state), .sidebar)
        XCTAssertNil(SessionLayout.homeBrowser(width: 390, regular: false, ready: true, browser: state, sidebarRequest: jump))
        XCTAssertEqual(SessionLayout.homeBrowser(width: 390, regular: false, ready: true, browser: state), .compact)
    }
}
