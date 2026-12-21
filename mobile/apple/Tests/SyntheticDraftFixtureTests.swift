// ABOUTME: Stages a retained session whose unsent draft every ending would discard, without a host.
// ABOUTME: Renders the Home row that draft's eviction covers, so its evidence needs no SSH run.
import SwiftUI
import UIKit
import XCTest
@testable import SpaceportMobile

/// A real scene's retained pair with an unsent draft in the session eviction would end. Both saved
/// sessions name `draft-fixture.invalid`, so staging them opens no connection: `connection(for:)`
/// reaches no host, Keychain item, saved default, roster observer or socket, and `open(_:)` — the
/// call that starts an attach, resumes observers and performs the eviction — is never called.
///
/// Home now asks the capacity question before it opens a third session (`DraftLossQuestion`), but a
/// system alert is drawn by UIKit outside the render tree, so this fixture still captures the
/// `HomeSessionRow` that question covers rather than a prompt. `AlertCaptureTests` screenshots the
/// prompt itself in a simulator, over this same row. The one existing component that shows a
/// draft, `DraftComposer`, cannot be captured faithfully here: it reads
/// `MobileConnection.view`, which only a completed attach sets, and draws its text through a UIKit
/// text view that `ImageRenderer` does not rasterize.
@MainActor
struct SyntheticDraftFixture {
    static let draftText = "review the eviction prompt"

    /// The saved session whose retained connection holds the draft.
    let saved: SavedSession
    /// The pane the staged draft is addressed to.
    let pane: InputTarget
    /// The retained connection holding the draft, and the draft's only store.
    let connection: MobileConnection

    private let host: SavedHost
    private let companion: SavedSession
    private let opening: SavedSession
    private let sessions: SceneSessions

    init() {
        let host = SavedHost(id: UUID(), address: SSHAddress(hostname: "draft-fixture.invalid", port: 22,
                                                            username: "test"),
                             login: .password, name: "Draft fixture")
        let observed = Date(timeIntervalSince1970: 700)
        let saved = SavedSession(id: UUID(), hostID: host.id, name: "api", lastOpened: observed,
                                 lastStatus: SessionStatusSnapshot(seenAt: observed, blocked: 0, working: 1,
                                                                   hasIdle: true, location: []))
        let companion = SavedSession(id: UUID(), hostID: host.id, name: "web")
        let opening = SavedSession(id: UUID(), hostID: host.id, name: "docs")
        self.host = host
        self.saved = saved
        self.companion = companion
        self.opening = opening

        let sessions = SceneSessions()
        self.sessions = sessions
        let retained = sessions.connection(for: host.profile(session: saved))
        _ = sessions.connection(for: host.profile(session: companion))
        connection = retained

        // One workspace, tab and pane name the draft's recipient without a roster from a host.
        let workspace = MobileWorkspace(id: "api", label: "api", status: "idle")
        let tab = MobileTab(id: "api-1", workspaceId: workspace.id, label: "1", status: "idle")
        let pane = MobilePane(stateChangeSeq: nil, agentName: nil, id: "api-1", tabId: tab.id,
                              label: "shell", status: "idle")
        let target = InputTarget(connection: 1, bootId: "fixture-boot", paneId: pane.id, popupId: nil)
        self.pane = target
        retained.draft.open(at: DraftDestination(target: target, workspaces: [workspace], tabs: [tab],
                                                 panes: [pane]))
        retained.draft.text = Self.draftText
    }

    var savedProfile: HostProfile { host.profile(session: saved) }
    var companionProfile: HostProfile { host.profile(session: companion) }
    var openingProfile: HostProfile { host.profile(session: opening) }

    /// The connection opening `opening` would end for capacity, or `nil` when it ends nothing.
    var evicted: MobileConnection? { sessions.evicted(for: openingProfile) }
    /// The answer opening the third session gets at the decision layer; asking discards nothing.
    /// `DraftLossQuestion` wraps it with the copy Home shows.
    var eviction: DraftLossOnOpen? { sessions.eviction(opening: openingProfile) }
    /// The question the session screen's Disconnect would ask; `leave()` still discards without one.
    var leave: DraftLoss? { connection.draftLoss(on: .leave) }
    /// The drafts a reload that no longer holds `saved` would discard.
    var reload: DraftLossOnReconcile? { sessions.retirements(applying: [companionProfile]) }

    func stillEvicts(_ approval: DraftLossOnOpen) -> Bool {
        sessions.stillEvicts(approval, opening: openingProfile)
    }

    func stillRetires(_ approval: DraftLossOnReconcile) -> Bool {
        sessions.stillRetires(approval, applying: [companionProfile])
    }

    /// Home's row for the staged session, marked live because its connection is retained, on the
    /// grouped background the browser draws it on. The color scheme is pinned so the render does
    /// not depend on the simulator's appearance.
    func rowImage(width: CGFloat) -> UIImage? {
        let row = HomeSessionRow(session: saved, live: true)
            .padding(.horizontal, 16).padding(.vertical, 6)
            .frame(width: width, alignment: .leading)
            .background(Color(uiColor: .systemGroupedBackground))
            .environment(\.colorScheme, .dark)
        return ImageRenderer(content: row).uiImage
    }
}

@MainActor
final class SyntheticDraftFixtureTests: XCTestCase {
    func testEveryEndingNamesTheSameUnsentDraft() throws {
        let fixture = SyntheticDraftFixture()
        XCTAssertEqual(fixture.connection.draft.text, SyntheticDraftFixture.draftText)
        XCTAssertEqual(fixture.connection.profile, fixture.savedProfile,
                       "The rendered row and the draft name one saved session")
        XCTAssertEqual(fixture.connection.draft.destination?.name, "shell")
        XCTAssertTrue(fixture.evicted === fixture.connection,
                      "The staged draft lives in the session the guard would evict")

        let leave = try XCTUnwrap(fixture.leave)
        XCTAssertEqual(leave.ending, .leave)
        XCTAssertEqual(leave.session, fixture.saved.id)
        XCTAssertEqual(leave.pane?.paneId, fixture.pane.paneId)
        XCTAssertTrue(leave.stillApplies(to: fixture.connection))

        let eviction = try XCTUnwrap(fixture.eviction)
        XCTAssertEqual(eviction.opening, fixture.openingProfile)
        XCTAssertEqual(eviction.loss.text, leave.text)
        XCTAssertEqual(eviction.loss.ending, .eviction)
        XCTAssertTrue(fixture.stillEvicts(eviction), "Asking about the eviction discards nothing")

        let reload = try XCTUnwrap(fixture.reload)
        XCTAssertEqual(reload.losses.map(\.text), [leave.text])
        XCTAssertEqual(reload.losses.map(\.ending), [.removal])
        XCTAssertTrue(fixture.stillRetires(reload))
        XCTAssertTrue(fixture.stillEvicts(eviction), "A reload preview leaves the retained pair alone")
    }

    /// Each capture is named `synthetic-draft-home-row-<device>`, ASCII and free
    /// of spaces: that name is the whole handover, since
    /// `.github/workflows/ios-pr-tests.yml` exports these two names, and only the
    /// other fixture image names, from the result bundle through
    /// `scripts/ios-fixture-images.py`, which carries no other attachment, no log
    /// and no bundle out of the run.
    func testHomeRowRendersForPhoneAndIPadWithoutAHost() throws {
        let fixture = SyntheticDraftFixture()
        let widths: [(slug: String, width: CGFloat)] = [("phone", 393), ("ipad", 820)]
        for (slug, width) in widths {
            let image = try XCTUnwrap(fixture.rowImage(width: width))
            XCTAssertEqual(image.size.width, width)
            XCTAssertGreaterThan(image.size.height, 0)
            let capture = XCTAttachment(data: try XCTUnwrap(image.pngData()), uniformTypeIdentifier: "public.png")
            capture.name = "synthetic-draft-home-row-\(slug)"
            capture.lifetime = .keepAlways
            add(capture)
        }
    }
}
