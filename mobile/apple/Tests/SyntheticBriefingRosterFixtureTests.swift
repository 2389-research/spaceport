// ABOUTME: Draws a prepared Briefing roster from invented readings, without a host.
// ABOUTME: Captures duplicate names and a retained report at phone and iPad widths.
import SwiftUI
import UIKit
import XCTest
@testable import SpaceportMobile

/// One Briefing roster prepared from invented readings only. It holds a
/// `MobileView` and the clock its rows were prepared against, so drawing it
/// reads no connection, saved default, Keychain item, roster observer or
/// socket, and `open(_:)` is never called: no app is launched and no host is
/// contacted. Every host, boot, pane, status and time here is invented.
///
/// The two states are the two the roster's own words decide: a caller whose
/// names repeat, which is what two panes titled the same read as, and a
/// retained report, which states the connection ended rather than the status
/// the report kept.
@MainActor
struct SyntheticBriefingRosterFixture {
    /// The clock the roster prepares its rows against, one hour after the
    /// reading, so every age these captures draw is a number this file
    /// chooses rather than one the machine's clock supplies.
    static let now: UInt64 = 1_766_019_600_000

    /// The duplicate-names roster: two sessions the caller names the same, and
    /// a third it names differently.
    let duplicateNames: BriefingRosterRows
    /// The retained-report roster: every session's connection has ended, and
    /// each row kept a status that is no longer claimed.
    let offline: BriefingRosterRows

    init() {
        duplicateNames = Self.rows(disconnected: false, [
            Self.observation(pane: "fixture-pane-1", status: "blocked", sequence: 9,
                             lastSeenMs: Self.now - 120_000),
            Self.observation(pane: "fixture-pane-2", status: "working", sequence: 4,
                             lastSeenMs: Self.now - 300_000),
            Self.observation(pane: "fixture-pane-3", status: "done", sequence: 2,
                             lastSeenMs: Self.now - 3_600_000)
        ])
        offline = Self.rows(disconnected: true, [
            Self.observation(pane: "fixture-pane-4", status: "blocked", sequence: 6,
                             reading: .offline, lastSeenMs: Self.now - 900_000),
            Self.observation(pane: "fixture-pane-5", status: "working", sequence: 1,
                             reading: .offline, lastSeenMs: Self.now - 7_200_000)
        ])
    }

    /// The caller's own name for an invented session, from the facts a caller
    /// holds and this view does not. Two panes titled the same share one name,
    /// so the duplicate state is the caller's naming rather than a row this
    /// fixture invents for the view.
    static func name(_ key: BriefingRosterKey) -> String {
        switch key.paneId {
        case "fixture-pane-1", "fixture-pane-2", "fixture-pane-4": "Mira"
        default: "Ellis"
        }
    }

    /// The roster drawn at `width` on the grouped background the browser gives
    /// it. The color scheme is pinned so the render does not depend on the
    /// simulator's appearance, and `select` records nothing, so a capture
    /// chooses no row and opens no Briefing.
    func image(_ rows: BriefingRosterRows, width: CGFloat) -> UIImage? {
        let roster = BriefingRosterView(rows: rows, name: Self.name, select: { _ in })
            .padding(.horizontal, 16).padding(.vertical, 6)
            .frame(width: width, alignment: .leading)
            .background(Color(uiColor: .systemGroupedBackground))
            .environment(\.colorScheme, .dark)
        return ImageRenderer(content: roster).uiImage
    }

    /// One projection publishing only these readings, over one invented saved
    /// connection and one invented daemon boot.
    private static func rows(disconnected: Bool,
                             _ observations: [MobileAgentObservation]) -> BriefingRosterRows {
        let view = MobileView(version: 8, bootId: "fixture-boot-a", workspaces: [], tabs: [], panes: [],
                              paneMap: nil, focusedWorkspace: nil, focusedTab: nil, focusedPane: nil,
                              terminal: nil, inputTarget: nil, error: nil, disconnected: disconnected,
                              hostChallenge: nil, goToPending: false, goToArrival: nil,
                              rosterObservedAtMs: now, observations: observations)
        return BriefingRosterRows(view, at: now)
    }

    /// One invented reading of one invented session.
    private static func observation(pane: String, status: String, sequence: UInt64,
                                    reading: MobileReading = .reported,
                                    lastSeenMs: UInt64) -> MobileAgentObservation {
        MobileAgentObservation(host: "fixture-connection-laptop", bootId: "fixture-boot-a",
                               paneId: pane, stateChangeSeq: sequence, revision: 7, status: status,
                               reading: reading, coverage: .none, observedAtMs: now,
                               lastSeenMs: lastSeenMs)
    }
}

@MainActor
final class SyntheticBriefingRosterFixtureTests: XCTestCase {
    /// The rows each capture draws, so the image states a duplicate name twice
    /// without merging the sessions and a retained report as unreachable
    /// whatever status it kept.
    func testEachStateDrawsTheRowsItsCaptureClaims() {
        let fixture = SyntheticBriefingRosterFixture()

        let duplicate = BriefingRosterView.items(in: drawnRows(of: fixture.duplicateNames),
                                                 name: SyntheticBriefingRosterFixture.name)
        XCTAssertEqual(duplicate.map(\.name), ["Mira", "Mira", "Ellis"])
        XCTAssertEqual(duplicate.map(\.status), [.waiting, .working, .finished])
        XCTAssertEqual(duplicate.map(\.age), ["2m", "5m", "1h"])
        // One repeated name, three sessions: the name duplicates and the rows do not.
        XCTAssertEqual(Set(duplicate.map(\.id)).count, 3)

        let offline = BriefingRosterView.items(in: drawnRows(of: fixture.offline),
                                               name: SyntheticBriefingRosterFixture.name)
        XCTAssertEqual(offline.map(\.name), ["Mira", "Ellis"])
        XCTAssertEqual(offline.map(\.status), [.offline, .offline])
        XCTAssertEqual(offline.map(\.age), ["15m", "2h"])
        for row in offline {
            XCTAssertEqual(row.status.title, "Not reachable", row.name)
            XCTAssertNil(row.status.activity, row.name)
        }
    }

    /// Each capture is named `synthetic-briefing-roster-<state>-<device>`, ASCII
    /// and free of spaces: that name is the whole handover, since
    /// `.github/workflows/ios-pr-tests.yml` exports exactly these four names from
    /// the result bundle through `scripts/ios-fixture-images.py`, which carries
    /// no other attachment, no log and no bundle out of the run.
    func testRosterRendersEachStateForPhoneAndIPadWithoutAHost() throws {
        let fixture = SyntheticBriefingRosterFixture()
        let states: [(slug: String, rows: BriefingRosterRows)] = [
            ("duplicate-names", fixture.duplicateNames),
            ("offline", fixture.offline)
        ]
        let widths: [(slug: String, width: CGFloat)] = [("phone", 393), ("ipad", 820)]
        for state in states {
            for (slug, width) in widths {
                let image = try XCTUnwrap(fixture.image(state.rows, width: width))
                XCTAssertEqual(image.size.width, width)
                XCTAssertGreaterThan(image.size.height, 0)
                let capture = XCTAttachment(data: try XCTUnwrap(image.pngData()),
                                            uniformTypeIdentifier: "public.png")
                capture.name = "synthetic-briefing-roster-\(state.slug)-\(slug)"
                capture.lifetime = .keepAlways
                add(capture)
            }
        }
    }

    /// The drawn rows of one prepared reading, or a failure naming the state
    /// that prepared none.
    private func drawnRows(of rows: BriefingRosterRows, file: StaticString = #filePath,
                           line: UInt = #line) -> [BriefingRosterRow] {
        guard case let .prepared(prepared, _, _) = rows else {
            XCTFail("the invented projection prepared no reading", file: file, line: line)
            return []
        }
        return prepared
    }
}
