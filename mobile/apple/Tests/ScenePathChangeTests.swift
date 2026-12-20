// ABOUTME: Checks when a network path report is a change the scene tells its links about.
// ABOUTME: The first report only records the path; a repeat of the known path is not a change.
import Network
import XCTest
@testable import SpaceportMobile

final class ScenePathChangeTests: XCTestCase {
    private typealias Path = SceneSessions.PathSignature

    func testTheFirstReportOnlyRecordsThePath() {
        let first: Path = (.satisfied, [1])
        XCTAssertFalse(SceneSessions.pathIsNew(was: nil, now: first),
                       "The first report names where the scene started, not a change")
    }

    func testARepeatedPathIsNotAChange() {
        let path: Path = (.satisfied, [1])
        XCTAssertFalse(SceneSessions.pathIsNew(was: path, now: path))
    }

    func testANewNetworkOrInterfaceIsAChange() {
        let wifi: Path = (.satisfied, [1])
        XCTAssertTrue(SceneSessions.pathIsNew(was: wifi, now: (.satisfied, [1, 2])),
                      "A second interface joining is a different path")
        XCTAssertTrue(SceneSessions.pathIsNew(was: wifi, now: (.satisfied, [3])),
                      "A move between two Wi-Fi networks is a different path")
        XCTAssertTrue(SceneSessions.pathIsNew(was: wifi, now: (.unsatisfied, [])),
                      "Losing the path is a change")
    }
}
