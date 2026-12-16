// ABOUTME: Pins the stale date the Lock Screen agent-count payload sends, paused or running.
// ABOUTME: Drives the production feed through pause and resume with no live ActivityKit activity.
import XCTest
@testable import SpaceportMobile

final class AgentStatusFreshnessTests: XCTestCase {
    private let start = Date(timeIntervalSince1970: 1_750_000_000)
    private let counts = AgentCounts(waiting: 2, working: 1, idle: 4)

    private func observedFeed() -> (AgentActivityFeed, UUID) {
        var feed = AgentActivityFeed()
        let id = UUID()
        feed.select(id)
        feed.observe(counts, at: start, from: id)
        return (feed, id)
    }

    func testPausingSendsTheObservationTimeAsItsStaleDate() throws {
        var (feed, id) = observedFeed()
        XCTAssertEqual(try XCTUnwrap(feed.content).staleDate, start.addingTimeInterval(120))

        feed.pause(id)

        let paused = try XCTUnwrap(feed.content)
        XCTAssertTrue(paused.paused)
        XCTAssertEqual(paused.counts, counts)
        // The payload keeps the time of the last real observation, not the time of the pause.
        XCTAssertEqual(paused.observedAt, start)
        // A pause offers no grace period: the counts are stale from the observation itself.
        XCTAssertEqual(paused.staleDate, start)
    }

    func testAnUnpausedObservationSendsATwoMinuteStaleDate() throws {
        let (feed, _) = observedFeed()
        let observed = try XCTUnwrap(feed.content)
        XCTAssertFalse(observed.paused)
        XCTAssertEqual(observed.observedAt, start)
        XCTAssertEqual(observed.staleDate, start.addingTimeInterval(120))
    }

    func testOnlyAnObservationFromTheSelectedPresentationRestoresFreshness() throws {
        var (feed, id) = observedFeed()
        feed.pause(id)
        let paused = try XCTUnwrap(feed.content)
        // Another presentation's observation and pause, and a second pause, change nothing.
        let other = UUID()
        feed.observe(counts, at: start.addingTimeInterval(90), from: other)
        feed.pause(other)
        feed.pause(id)
        XCTAssertEqual(feed.content, paused)

        // A resume carries a new observation time even though the counts did not change, so the
        // stale date from before the pause no longer applies.
        let resumedAt = start.addingTimeInterval(120)
        feed.observe(counts, at: resumedAt, from: id)
        let resumed = try XCTUnwrap(feed.content)
        XCTAssertFalse(resumed.paused)
        XCTAssertEqual(resumed.observedAt, resumedAt)
        XCTAssertEqual(resumed.counts, counts)
        XCTAssertEqual(resumed.staleDate, resumedAt.addingTimeInterval(120))
    }

    func testACoalescedRepeatInsideAMinuteOnlyShowsUpInTheNextPause() throws {
        var (feed, id) = observedFeed()
        let repeatAt = start.addingTimeInterval(59.999)
        feed.observe(counts, at: repeatAt, from: id)
        // The repeat is inside the coalescing window, so nothing new is published: the counts
        // still age from the first observation.
        let coalesced = try XCTUnwrap(feed.content)
        XCTAssertEqual(coalesced.observedAt, start)
        XCTAssertEqual(coalesced.staleDate, start.addingTimeInterval(120))

        // A pause publishes the last observation the feed actually saw, coalesced or not.
        feed.pause(id)
        let paused = try XCTUnwrap(feed.content)
        XCTAssertEqual(paused.observedAt, repeatAt)
        XCTAssertEqual(paused.staleDate, repeatAt)
    }

    func testARepeatObservationExactlyAMinuteLaterMovesTheStaleDate() throws {
        var (feed, id) = observedFeed()
        feed.observe(counts, at: start.addingTimeInterval(60), from: id)
        let second = try XCTUnwrap(feed.content)
        XCTAssertEqual(second.observedAt, start.addingTimeInterval(60))
        XCTAssertEqual(second.staleDate, start.addingTimeInterval(180))

        // A change in the counts is news at any interval.
        let changed = AgentCounts(waiting: 0, working: 2, idle: 5)
        feed.observe(changed, at: start.addingTimeInterval(60.5), from: id)
        let third = try XCTUnwrap(feed.content)
        XCTAssertEqual(third.counts, changed)
        XCTAssertEqual(third.staleDate, start.addingTimeInterval(180.5))
    }

    func testThePayloadCarriesOnlyTheCountsTheObservationTimeAndThePause() throws {
        let view = MobileView(version: 1, bootId: "fixture-boot",
            workspaces: [.init(id: "w", label: "Synthetic private workspace", status: "")],
            tabs: [.init(id: "t", workspaceId: "w", label: "secret tab", status: "")],
            panes: [.init(stateChangeSeq: nil, agentName: "Scout Review", id: "p", tabId: "t",
                          label: "private pane", status: "blocked", terminalTitle: "secret title")],
            paneMap: nil, focusedWorkspace: "w", focusedTab: "t", focusedPane: "p", terminal: nil,
            inputTarget: nil, error: nil, disconnected: false, hostChallenge: nil,
            goToPending: false, goToArrival: nil)
        var feed = AgentActivityFeed()
        let id = UUID()
        feed.select(id)
        feed.observe(AgentCounts(view: view), at: start, from: id)
        feed.pause(id)
        let state = try XCTUnwrap(feed.content)

        let data = try JSONEncoder().encode(state)
        let payload = try XCTUnwrap(JSONSerialization.jsonObject(with: data) as? [String: Any])
        XCTAssertEqual(Set(payload.keys), ["counts", "observedAt", "paused"])
        // The stale date is derived by the reader, so it never travels with the payload.
        XCTAssertEqual(try JSONDecoder().decode(AgentStatusAttributes.ContentState.self, from: data), state)
        XCTAssertEqual(payload["paused"] as? Bool, true)
        XCTAssertEqual(try XCTUnwrap(payload["counts"] as? [String: Int]),
                       ["waiting": 1, "working": 0, "idle": 0])
        let text = try XCTUnwrap(String(data: data, encoding: .utf8))
        for detail in ["fixture-boot", "Synthetic", "private", "secret", "Scout", "pane", "tab", "workspace"] {
            XCTAssertFalse(text.contains(detail), "Payload mentions \(detail): \(text)")
        }
        // The fixed attributes stay empty, so a presentation carries no session details either.
        let attributes = try JSONEncoder().encode(AgentStatusAttributes())
        XCTAssertEqual(String(decoding: attributes, as: UTF8.self), "{}")
    }
}
