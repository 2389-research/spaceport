// ABOUTME: Verifies the displayed navigation path and Herdr's status vocabulary.
// ABOUTME: Includes an unfocused workspace and a dangling pane reference.
import XCTest
@testable import SpaceportMobile

final class GoToTests: XCTestCase {
    func testAgentRosterResolvesAcrossWorkspacesAndRanksReportedStatus() {
        let workspaces = [
            MobileWorkspace(id: "a", label: "Agents", status: "blocked"),
            MobileWorkspace(id: "i", label: "Infra", status: "blocked")
        ]
        let tabs = [
            MobileTab(id: "build", workspaceId: "a", label: "Build", status: "working"),
            MobileTab(id: "dep", workspaceId: "i", label: "Deploy", status: "blocked")
        ]
        let panes = [
            MobilePane(stateChangeSeq: nil, agentName: "Codex", id: "unknown", tabId: "dep", label: "Investigate", status: "unknown"),
            MobilePane(stateChangeSeq: nil, agentName: "Codex", id: "working", tabId: "build", label: "Builder", status: "working"),
            MobilePane(stateChangeSeq: nil, agentName: nil, id: "shell", tabId: "dep", label: "Shell", status: "blocked"),
            MobilePane(stateChangeSeq: 4, agentName: "Codex", id: "done", tabId: "build", label: "Writer", status: "done"),
            MobilePane(stateChangeSeq: 17, agentName: "Scout", id: "recent-idle", tabId: "dep", label: "Scout", status: "idle"),
            MobilePane(stateChangeSeq: nil, agentName: "Codex", id: "waiting", tabId: "dep", label: "Review", status: "blocked"),
            MobilePane(stateChangeSeq: nil, agentName: "Codex", id: "orphan", tabId: "gone", label: "Detached", status: "blocked")
        ]
        let rows = GoToPane.agents(workspaces: workspaces, tabs: tabs, panes: panes)
        XCTAssertEqual(rows.map(\.id), ["working", "waiting", "recent-idle", "done", "unknown"])
        XCTAssertEqual(rows.first?.location, "Agents › Build")
        XCTAssertEqual(rows.first?.tab.id, "build")
        XCTAssertEqual(rows.first?.pane.agentName, "Codex")
        let groups = AgentRail.groups(rows)
        XCTAssertEqual(groups.flatMap(\.rows).map(\.id), ["waiting", "working", "done", "recent-idle", "unknown"])
        XCTAssertEqual(TerminalHeader.nextWaiting(rows, focused: "working")?.id, "waiting")
        XCTAssertNil(TerminalHeader.nextWaiting(rows, focused: "waiting"))
    }

    @MainActor
    func testSessionGroupsUseTheLastConfirmedObservationForIdleBands() {
        let hour: UInt64 = 3_600_000
        let confirmed = 30 * hour
        func idle(_ id: String, elapsed: UInt64, witnessed: Bool) -> MobilePane {
            var pane = MobilePane(stateChangeSeq: nil, agentName: id, id: id, tabId: "t", label: id, status: "idle")
            pane.idleFirstObservedMs = confirmed - elapsed
            pane.idleOnsetObserved = witnessed
            return pane
        }
        var view = MobileView(version: 1, bootId: "b", workspaces: [.init(id: "w", label: "Flight", status: "")],
                              tabs: [.init(id: "t", workspaceId: "w", label: "Launch", status: "")],
                              panes: [idle("Quiet", elapsed: 24 * hour, witnessed: false),
                                      idle("New", elapsed: hour - 1, witnessed: true),
                                      idle("Minimum", elapsed: 2_208_000, witnessed: false),
                                      idle("Hour", elapsed: hour, witnessed: false),
                                      idle("Five", elapsed: 5 * hour, witnessed: true)],
                              paneMap: nil, focusedWorkspace: nil, focusedTab: nil, focusedPane: nil,
                              terminal: nil, inputTarget: nil, error: nil, disconnected: false,
                              hostChallenge: nil, goToPending: false, goToArrival: nil)
        view.rosterObservedAtMs = confirmed
        let sections = AgentRail.groups(in: view)
        XCTAssertEqual(sections.map(\.kind), [.recentIdle, .idleHours, .oldIdle, .quiet])
        XCTAssertEqual(sections.flatMap(\.rows).map(\.id), ["New", "Minimum", "Hour", "Five", "Quiet"])
        XCTAssertEqual(sections.first?.rows.last?.sidebarAge(confirmedAtMs: confirmed), "36m+")
        view.rosterObservedAtMs = nil
        XCTAssertEqual(AgentRail.groups(in: view).map(\.kind), [.idle])
    }

    func testNextWaitingCyclesThroughEveryWaitingAgentInDisplayOrder() {
        let workspace = MobileWorkspace(id: "w", label: "Mission", status: "")
        let tab = MobileTab(id: "t", workspaceId: workspace.id, label: "Crew", status: "")
        let rows = [("a", "blocked"), ("working", "working"), ("b", "blocked"), ("c", "blocked")].map { id, status in
            let pane = MobilePane(stateChangeSeq: nil, agentName: id, id: id, tabId: tab.id, label: id, status: status)
            return GoToPane(workspace: workspace, tab: tab, pane: pane)
        }
        XCTAssertEqual(TerminalHeader.nextWaiting(rows, focused: "a")?.id, "b")
        XCTAssertEqual(TerminalHeader.nextWaiting(rows, focused: "b")?.id, "c")
        XCTAssertEqual(TerminalHeader.nextWaiting(rows, focused: "c")?.id, "a")
        XCTAssertEqual(TerminalHeader.nextWaiting(rows, focused: "working")?.id, "a")
        XCTAssertEqual(TerminalHeader.nextWaiting(rows, focused: nil)?.id, "a")
        XCTAssertNil(TerminalHeader.nextWaiting([rows[0]], focused: "a"))
        XCTAssertNil(TerminalHeader.nextWaiting([rows[1]], focused: nil))
    }

    func testGoToConfirmationRequiresThePaneToOwnInput() {
        var view = MobileView(version: 8, bootId: "boot", workspaces: [], tabs: [], panes: [],
                              paneMap: nil, focusedWorkspace: "w", focusedTab: "t", focusedPane: "p",
                              terminal: nil, inputTarget: InputTarget(connection: 1, bootId: "boot", paneId: "p", popupId: nil),
                              error: nil, disconnected: false, hostChallenge: nil, goToPending: false, goToArrival: 7)
        XCTAssertTrue(view.confirmsInput(to: "p", revision: 7))
        XCTAssertFalse(view.confirmsInput(to: "p", revision: 6))
        view.inputTarget?.popupId = "overlay"
        XCTAssertFalse(view.confirmsInput(to: "p", revision: 7))
    }

    func testStatusUsesReportedActivityOnly() {
        XCTAssertEqual(PaneActivity("blocked")?.title, "Needs you")
        XCTAssertEqual(PaneActivity("done"), .idle)
        XCTAssertEqual(PaneActivity("idle"), .idle)
        XCTAssertEqual(PaneActivity("working"), .working)
        XCTAssertNil(PaneActivity("unknown"))
        XCTAssertNil(PaneActivity(""))
    }
}
