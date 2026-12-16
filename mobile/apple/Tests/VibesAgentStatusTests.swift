// ABOUTME: Pins what a phone has to say about each recorded agent-status fixture case.
// ABOUTME: Draws each case's row, column and mark offline; hears no VoiceOver.
import SwiftUI
import XCTest
@testable import SpaceportMobile

@MainActor
final class VibesAgentStatusTests: XCTestCase {
    // The fixture's long right-to-left name, spelled once for every check below.
    private static let rightToLeftName = "مراجعة واجهة المستخدم للتحقق من حالات الوكلاء الطويلة جدًا في القائمة"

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

    func testTheIdleBandsEitherSideOfTheRecordedObservation() {
        // The bands are the shared idle-age rule: under an hour, one to five hours,
        // five hours or more, and Quiet once the span reaches a day. Each title is
        // read from the case's own first-idle and observation times.
        let first = Self.observedAtMs - 400_000
        func title(afterMs elapsed: UInt64, onset: Bool = true) -> String {
            HomeAgentSection(status: "idle", firstIdleMs: first, onsetObserved: onset,
                             confirmedAtMs: first + elapsed).title
        }
        XCTAssertEqual(title(afterMs: 0), "Idle · under 1 hour")
        XCTAssertEqual(title(afterMs: 3_599_000), "Idle · under 1 hour")
        XCTAssertEqual(title(afterMs: 3_600_000), "Idle · 1–5 hours")
        XCTAssertEqual(title(afterMs: 17_999_000), "Idle · 1–5 hours")
        XCTAssertEqual(title(afterMs: 18_000_000), "Idle · 5+ hours")
        XCTAssertEqual(title(afterMs: 86_399_000), "Idle · 5+ hours")
        XCTAssertEqual(title(afterMs: 86_400_000), "Quiet")
        // An onset the client never watched change only withholds the under-an-hour
        // band: below it the row says only that the agent is idle, and from an hour
        // up the shared age rule bands the span exactly as it bands a witnessed one.
        XCTAssertEqual(title(afterMs: 0, onset: false), "Idle")
        XCTAssertEqual(title(afterMs: 3_599_000, onset: false), "Idle")
        XCTAssertEqual(title(afterMs: 3_600_000, onset: false), "Idle · 1–5 hours")
        XCTAssertEqual(title(afterMs: 18_000_000, onset: false), "Idle · 5+ hours")
        XCTAssertEqual(HomeAgentSection(status: "idle", firstIdleMs: nil, onsetObserved: false,
                                         confirmedAtMs: Self.observedAtMs).title, "Idle")
    }

    func testTheIdleAgeReadsAsASpanAndMarksAWiderBoundWithAPlus() {
        // Home writes the age beside an idle row: a short span, and a trailing plus
        // when the change itself was not witnessed.
        XCTAssertEqual(HomeAgent.idleLabel(elapsedMs: 59_000, observedOnset: true), "<1m")
        XCTAssertEqual(HomeAgent.idleLabel(elapsedMs: 60_000, observedOnset: true), "1m")
        XCTAssertEqual(HomeAgent.idleLabel(elapsedMs: 400_000, observedOnset: true), "6m")
        XCTAssertEqual(HomeAgent.idleLabel(elapsedMs: 3_600_000, observedOnset: true), "1h")
        XCTAssertEqual(HomeAgent.idleLabel(elapsedMs: 400_000, observedOnset: false), "6m+")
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

    func testTheAgeTheSidebarDrawsForEachRecordedCase() throws {
        // The app hands every row an age built from the roster's observation time, and
        // the sidebar column draws it beside the row. A working row reads "live" and a
        // blocked one "now" whatever their observation time; only the idle case states
        // a span, and a finished turn or an unnamed state draws no age at all.
        XCTAssertEqual(sidebarAge(try Self.fixture("blocked")), "now")
        XCTAssertEqual(sidebarAge(try Self.fixture("working")), "live")
        // The stale case was confirmed long before it was read, and still reads live:
        // freshness dates the word, it never renames the state.
        XCTAssertEqual(sidebarAge(try Self.fixture("stale")), "live")
        // 400 seconds after the witnessed onset, as the fixture records it.
        XCTAssertEqual(sidebarAge(try Self.fixture("idle")), "6m")
        // A finished turn and an unnamed state have no age word.
        XCTAssertNil(sidebarAge(try Self.fixture("done")))
        XCTAssertNil(sidebarAge(try Self.fixture("unknown")))
    }

    func testALongRightToLeftNameStaysOnePartOfTheWorkingRow() {
        let name = Self.rightToLeftName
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

    // MARK: - Drawn rows

    // The values agent-status.json records for each case with an agent, declared once so
    // every check below names the case the same way the fixture does.
    private struct StatusFixture {
        let id: String
        let status: String
        let name: String
        let identity: String
        let stateChangeSeq: UInt64
        var idleFirstObservedMs: UInt64?
        var idleOnsetObserved = false
        // Each case records its own roster observation; only the stale case is read
        // long after the daemon last confirmed it.
        var rosterObservedAtMs: UInt64 = 1_750_000_000_000
    }

    private static let fixtures: [StatusFixture] = [
        .init(id: "working", status: "working", name: "Fixture Builder", identity: "claude", stateChangeSeq: 7),
        .init(id: "blocked", status: "blocked", name: "Fixture Reviewer", identity: "claude", stateChangeSeq: 11),
        .init(id: "done", status: "done", name: "Fixture Packager", identity: "codex", stateChangeSeq: 19),
        .init(id: "idle", status: "idle", name: "Fixture Scribe", identity: "claude", stateChangeSeq: 23,
              idleFirstObservedMs: 1_749_999_600_000, idleOnsetObserved: true),
        .init(id: "unknown", status: "unknown", name: "Fixture Muse", identity: "claude", stateChangeSeq: 2),
        .init(id: "stale", status: "working", name: "Fixture Builder", identity: "claude", stateChangeSeq: 7,
              rosterObservedAtMs: 1_749_990_000_000),
        .init(id: "unbranded", status: "working", name: "Fixture Handbuilt", identity: "fixture-custom",
              stateChangeSeq: 31),
        .init(id: "long-right-to-left-name", status: "working", name: rightToLeftName,
              identity: "claude", stateChangeSeq: 41)
    ]

    // The `apple_group` column each case records: the section the case is filed under.
    private static let documentedSections: [String: HomeAgentSection] = [
        "working": .working,
        "blocked": .waiting,
        "done": .finished,
        "idle": .recentIdle,
        "unknown": .other,
        "stale": .working,
        "unbranded": .working,
        "long-right-to-left-name": .working
    ]

    // One projection carries one roster observation, so the mixed roster below reads
    // every case at this time; the per-case checks read each case's own record.
    private static let observedAtMs: UInt64 = 1_750_000_000_000
    // A compact phone portrait width, and the same phone turned sideways.
    private static let phoneWidth: CGFloat = 320
    private static let turnedWidth: CGFloat = 568

    private static func fixture(_ id: String) throws -> StatusFixture {
        try XCTUnwrap(fixtures.first { $0.id == id }, "no fixture named \(id)")
    }

    // The age text the app draws beside a sidebar row, built the way `GoToSheet`
    // builds it: from the case's own recorded roster observation.
    private func sidebarAge(_ fixture: StatusFixture) -> String? {
        row(fixture).sidebarAge(confirmedAtMs: fixture.rosterObservedAtMs)
    }

    private func row(_ fixture: StatusFixture, workspace: String = "Fixture Workspace") -> GoToPane {
        var pane = MobilePane(stateChangeSeq: fixture.stateChangeSeq, agentName: fixture.name,
                              id: "fixture-pane-\(fixture.id)", tabId: "fixture-tab-1",
                              label: fixture.name, status: fixture.status)
        pane.agentIdentity = fixture.identity
        pane.idleFirstObservedMs = fixture.idleFirstObservedMs
        pane.idleOnsetObserved = fixture.idleOnsetObserved
        return GoToPane(
            workspace: MobileWorkspace(id: "fixture-workspace-1", label: workspace, status: fixture.status),
            tab: MobileTab(id: "fixture-tab-1", workspaceId: "fixture-workspace-1", label: "main",
                           status: fixture.status),
            pane: pane)
    }

    // Draws the real row at a width and returns its laid-out size in points plus the
    // pixels, so a check can state a size without a screen or a window.
    private func drawRow(_ row: GoToPane, width: CGFloat, sidebar: Bool, age: String? = nil, dark: Bool = false,
                         typeSize: DynamicTypeSize = .large,
                         direction: LayoutDirection = .leftToRight) throws -> (size: CGSize, png: Data) {
        let drawn = GoToPaneRow(row: row,
                                address: SSHAddress(hostname: "fixture-host", port: 22, username: "fixture"),
                                here: false, sidebar: sidebar, searching: false, age: age)
            .frame(width: width)
            .environment(\.colorScheme, dark ? .dark : .light)
            .environment(\.dynamicTypeSize, typeSize)
            .environment(\.layoutDirection, direction)
        let renderer = ImageRenderer(content: drawn)
        renderer.scale = 1
        let image = try XCTUnwrap(renderer.uiImage, "\(row.id) drew nothing at \(width) points")
        return (image.size, try XCTUnwrap(image.pngData()))
    }

    private func drawMark(identity: String?, name: String?) throws -> Data {
        let badge = AgentBadge(identity: identity, fallbackName: name).frame(width: 21, height: 21)
        return try XCTUnwrap(ImageRenderer(content: badge).uiImage?.pngData())
    }

    func testEveryAgentCaseDrawsARowOnThePhoneSheetAndTheIPadSidebar() throws {
        // A phone has no sidebar column, so its rows come from the sheet; the rail is
        // the iPad's typing-time collapse. Those two facts decide which surface each
        // case is captured on, so they are pinned before the rows are drawn.
        XCTAssertNil(SessionLayout.sidebarWidth(in: Self.phoneWidth, regular: false))
        XCTAssertEqual(SessionLayout.sidebar(width: 820, regular: true, keyboard: true,
                                             composing: false, userCollapsed: false), .rail)
        let column = try XCTUnwrap(SessionLayout.sidebarWidth(in: 820, regular: true))
        for fixture in Self.fixtures {
            let target = row(fixture)
            for width in [Self.phoneWidth, Self.turnedWidth] {
                let sheet = try drawRow(target, width: width, sidebar: false, age: sidebarAge(fixture))
                XCTAssertEqual(sheet.size.width, width, accuracy: 0.5, fixture.id)
                XCTAssertGreaterThanOrEqual(sheet.size.height, 44, "\(fixture.id) sheet row at \(width)")
            }
            let sidebar = try drawRow(target, width: column, sidebar: true, age: sidebarAge(fixture))
            XCTAssertGreaterThanOrEqual(sidebar.size.height, 44, "\(fixture.id) sidebar row")
        }
    }

    func testAWorkingRowAndAnUnbrandedRowDrawInBothAppearances() throws {
        for id in ["working", "unbranded"] {
            let target = row(try Self.fixture(id))
            let light = try drawRow(target, width: Self.phoneWidth, sidebar: false)
            let dark = try drawRow(target, width: Self.phoneWidth, sidebar: false, dark: true)
            XCTAssertGreaterThanOrEqual(dark.size.height, 44, "\(id) in dark")
            XCTAssertEqual(dark.size.height, light.size.height, accuracy: 0.5, "\(id) changes height with appearance")
            XCTAssertNotEqual(dark.png, light.png, "\(id) drew the same pixels in both appearances")
        }
    }

    func testTheRightToLeftCaseKeepsItsWholeNameAtTheLargestTextSize() throws {
        let last = try Self.fixture("long-right-to-left-name")
        let label = AgentSelectorLabel(name: last.name, terminalTitle: nil, workspace: "مساحة العمل",
                                       tab: "main", font: .body.weight(.medium))
        let heading = String(label.heading.characters)
        // The name is one whole part of the heading, said once, in the order the daemon
        // sent it, and the place leads.
        XCTAssertEqual(heading.components(separatedBy: last.name).count - 1, 1, heading)
        XCTAssertTrue(heading.hasPrefix("main"), heading)
        XCTAssertTrue(heading.hasSuffix(last.name), heading)
        XCTAssertTrue(String(label.subtitle(includingName: true).characters).hasPrefix("مساحة العمل"))
        let target = row(last, workspace: "مساحة العمل")
        XCTAssertEqual(target.location, "مساحة العمل › main")
        let large = try drawRow(target, width: Self.phoneWidth, sidebar: false, typeSize: .accessibility5)
        let small = try drawRow(target, width: Self.phoneWidth, sidebar: false)
        XCTAssertGreaterThanOrEqual(small.size.height, 44, "default text size")
        XCTAssertGreaterThan(large.size.height, small.size.height, "the largest text size did not grow the row")
    }

    func testAnUnbundledFixtureIdentityStillDrawsTheNamesLetter() throws {
        let unbranded = try Self.fixture("unbranded")
        let generic = try drawMark(identity: nil, name: nil)
        let letter = try drawMark(identity: unbranded.identity, name: unbranded.name)
        XCTAssertNotEqual(letter, generic, "an unbranded identity drew the generic mark instead of the name's letter")
        XCTAssertEqual(letter, try drawMark(identity: nil, name: unbranded.name))
        let last = try Self.fixture("long-right-to-left-name")
        XCTAssertNotEqual(try drawMark(identity: nil, name: last.name), generic,
                          "the right-to-left name fell back to the generic mark")
    }

    func testTheRailFilesEveryFixtureCaseUnderItsRecordedSectionInOrder() throws {
        let rows = Self.fixtures.map { row($0) }
        let sections = AgentRail.groups(rows, confirmedAtMs: Self.observedAtMs)
        // The order the rail reads out: waiting, working, finished, idle, other. Every
        // group a case lands in is in use here, so the list is the whole vocabulary.
        XCTAssertEqual(sections.map(\.kind), [.waiting, .working, .finished, .recentIdle, .other])
        var placed: [String: HomeAgentSection] = [:]
        for section in sections {
            for placedRow in section.rows { placed[placedRow.pane.id] = section.kind }
        }
        for fixture in Self.fixtures {
            XCTAssertEqual(placed["fixture-pane-\(fixture.id)"], Self.documentedSections[fixture.id], fixture.id)
        }
        XCTAssertEqual(sections.flatMap(\.rows).count, Self.fixtures.count, "every case with an agent draws one row")
    }

    func testOnlyThePaneWhoseWorkspaceTabAndPaneAllMatchIsTheSelectedOne() throws {
        // A row says "Here" and carries the selected trait only when all three ids agree,
        // so a same-named pane in another place never claims the person's focus.
        let blocked = try Self.fixture("blocked")
        let workspace = MobileWorkspace(id: "fixture-workspace-1", label: "Fixture Workspace", status: "blocked")
        let tab = MobileTab(id: "fixture-tab-1", workspaceId: workspace.id, label: "main", status: "blocked")
        var view = MobileView(version: 1, bootId: "fixture-boot-1", workspaces: [workspace], tabs: [tab],
                              panes: [], paneMap: nil,
                              focusedWorkspace: workspace.id, focusedTab: tab.id,
                              focusedPane: "fixture-pane-blocked",
                              terminal: nil, inputTarget: nil, error: nil, disconnected: false,
                              hostChallenge: nil, goToPending: false, goToArrival: nil)
        let target = row(blocked)
        XCTAssertTrue(target.isFocused(in: view))
        view.focusedPane = "fixture-pane-working"
        XCTAssertFalse(target.isFocused(in: view), "a pane id alone must not match")
        view.focusedPane = "fixture-pane-blocked"
        view.focusedTab = "fixture-tab-2"
        XCTAssertFalse(target.isFocused(in: view), "a tab id alone must not match")
        view.focusedTab = "fixture-tab-1"
        view.focusedWorkspace = "fixture-workspace-2"
        XCTAssertFalse(target.isFocused(in: view), "a workspace id alone must not match")
    }
}
