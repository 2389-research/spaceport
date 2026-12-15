// ABOUTME: Pins what a phone has to say about each recorded agent-status fixture case.
// ABOUTME: Reads the rail's vocabulary, grouping and badge fallback offline; hears no VoiceOver.
import SwiftUI
import XCTest
@testable import SpaceportMobile

@MainActor
final class VibesAgentStatusTests: XCTestCase {
    // One agent in one pane of one workspace, named the way docs/vibes-fixtures/agent-status.json
    // names it. The pane label repeats the agent name for every case with an agent.
    private func pane(_ status: String, name: String?) -> MobilePane {
        MobilePane(stateChangeSeq: 7, agentName: name, id: "fixture-pane-1",
                   tabId: "fixture-tab-1", label: name ?? "fixture-pane-2", status: status)
    }

    private func railRows(_ status: String, name: String?) -> [GoToPane] {
        GoToPane.agents(
            workspaces: [MobileWorkspace(id: "fixture-workspace-1", label: "Fixture Workspace", status: status)],
            tabs: [MobileTab(id: "fixture-tab-1", workspaceId: "fixture-workspace-1", label: "main", status: status)],
            panes: [pane(status, name: name)])
    }

    func testTheRailWordComesFromTheActivityNotFromTheFixturesStateWord() {
        // The blocked case records the agent's own words, "Waiting on a review answer".
        // The rail is a smaller place and says "Needs you".
        XCTAssertEqual(PaneActivity("blocked")?.title, "Needs you")
        XCTAssertEqual(PaneActivity("working")?.title, "Working")
        XCTAssertEqual(PaneActivity("idle")?.title, "Idle")
        // A finished turn draws the idle word here; only Home's section says "Finished for review".
        XCTAssertEqual(PaneActivity("done")?.title, "Idle")
        // The unknown case reaches no word at all, so the rail names the agent alone.
        XCTAssertNil(PaneActivity("unknown"))
    }

    func testHomeGroupsEachFixtureStatusUnderItsRecordedSection() {
        func title(_ status: String) -> String {
            HomeAgentSection(status: status, firstIdleMs: nil, onsetObserved: false, confirmedAtMs: nil).title
        }
        XCTAssertEqual(title("working"), "Working")
        XCTAssertEqual(title("blocked"), "Waiting for you")
        XCTAssertEqual(title("done"), "Finished for review")
        // The fixture records "Other agents" for the unknown case and no section at all
        // for the two cases without an agent.
        XCTAssertEqual(title("unknown"), "Other agents")
    }

    func testTheIdleCaseSitsInTheUnderOneHourBandAtItsRecordedObservation() {
        // agent-status.json, the idle case: idle_first_observed_ms 1749999600000, a
        // witnessed change, and roster_observed_at_ms 1750000000000.
        let section = HomeAgentSection(status: "idle", firstIdleMs: 1_749_999_600_000,
                                       onsetObserved: true, confirmedAtMs: 1_750_000_000_000)
        XCTAssertEqual(section.title, "Idle · under 1 hour")
    }

    func testWorkingGroupTitleAtBothFixtureTimes() {
        // Only idle grouping uses the timestamp. This checks the title, not freshness.
        let fresh = HomeAgentSection(status: "working", firstIdleMs: nil, onsetObserved: false,
                                     confirmedAtMs: 1_750_000_000_000)
        let stale = HomeAgentSection(status: "working", firstIdleMs: nil, onsetObserved: false,
                                     confirmedAtMs: 1_749_990_000_000)
        XCTAssertEqual(stale.title, fresh.title)
        XCTAssertEqual(stale.title, "Working")
    }

    func testAPaneWithoutAnAgentDrawsNoRowAndTheRailSaysSo() {
        // missing-state: a plain shell with no agent projection.
        XCTAssertTrue(railRows("", name: nil).isEmpty)
        // offline: no roster reaches the rail at all.
        XCTAssertTrue(GoToPane.agents(workspaces: [], tabs: [], panes: []).isEmpty)
        XCTAssertEqual(AgentRail.summary([]), "No agents")
    }

    func testTheRailSummaryCountsEachFixtureCaseOnce() {
        XCTAssertEqual(AgentRail.summary(AgentRail.groups(railRows("blocked", name: "Fixture Reviewer"))), "1 waiting")
        XCTAssertEqual(AgentRail.summary(AgentRail.groups(railRows("working", name: "Fixture Builder"))), "1 working")
        XCTAssertEqual(AgentRail.summary(AgentRail.groups(railRows("done", name: "Fixture Packager"))), "1 finished")
        XCTAssertEqual(AgentRail.summary(AgentRail.groups(railRows("idle", name: "Fixture Scribe"))), "1 idle")
        XCTAssertEqual(AgentRail.summary(AgentRail.groups(railRows("unknown", name: "Fixture Muse"))), "1 other")
    }

    func testALongRightToLeftNameStaysOnePartOfTheWorkingRow() {
        let name = "مراجعة واجهة المستخدم للتحقق من حالات الوكلاء الطويلة جدًا في القائمة"
        let rows = railRows("working", name: name)
        // The row keeps the name as the daemon sent it; the state word is a separate part.
        XCTAssertEqual(rows.first?.pane.agentName, name)
        XCTAssertEqual(PaneActivity(rows.first?.pane.status ?? "")?.title, "Working")
        XCTAssertEqual(AgentRail.groups(rows).map(\.kind), [.working])
    }

    func testTheSavedPathSplitsARightToLeftWorkspaceByBytes() {
        let workspace = "مساحة › العمل"
        let agent = SeenAgent(bootId: "fixture-boot-1", workspaceId: "fixture-workspace-1",
                              tabId: "fixture-tab-1", paneId: "fixture-pane-1", name: "Fixture Handbuilt",
                              status: "working", location: workspace + " › main", stateChangeSeq: 7,
                              workspaceLabelBytes: workspace.utf8.count)
        XCTAssertEqual(agent.locationLabels.workspace, workspace)
        XCTAssertEqual(agent.locationLabels.tab, "main")
    }

    func testTheRowHeadingLeadsWithThePlaceAndNamesTheAgentOnce() {
        let label = AgentSelectorLabel(name: "Fixture Builder", terminalTitle: nil,
                                       workspace: "Fixture Workspace", tab: "main", font: .headline)
        let heading = String(label.heading.characters)
        XCTAssertTrue(heading.hasPrefix("main"), heading)
        XCTAssertTrue(heading.hasSuffix("Fixture Builder"), heading)
        // A title that only repeats its pane is not said twice.
        XCTAssertEqual(String(AgentSelectorLabel.heading(pane: "main", title: "main").characters), "main")
        let withoutName = String(label.subtitle(includingName: false).characters)
        let withName = String(label.subtitle(includingName: true).characters)
        XCTAssertTrue(withoutName.hasPrefix("Fixture Workspace"), withoutName)
        XCTAssertFalse(withoutName.contains("Fixture Builder"), withoutName)
        XCTAssertTrue(withName.hasSuffix("Fixture Builder"), withName)
    }

    func testTheUnbrandedIdentityDrawsNoArtworkSoTheNameCarriesTheRow() {
        // "fixture-custom" is a well-formed identity that no bundled mark answers, so
        // the badge falls back to a letter and stays decorative.
        XCTAssertNil(AgentBadge.artwork(for: "fixture-custom"))
        XCTAssertNil(AgentBadge.artwork(for: "مراجعة"))
    }
}
