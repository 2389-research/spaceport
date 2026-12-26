#!/usr/bin/env python3
"""Tests that the failure diagnostic prints test lines and nothing else.

Every case stages an `xcodebuild test` log the iOS PR test run could keep, and
checks what `scripts/ios-failure-lines.py` prints for it: a repo-relative
`path:line` for a failing test under `mobile/apple/`, the run's own verdict when
no test line names the failure, and never the assertion text, a location from
another tree, or anything the log merely mentions.
"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("ios-failure-lines.py")
RUNNER = "/Users/runner/work/spaceport/spaceport"
ROW = RUNNER + "/mobile/apple/Tests/SyntheticDraftFixtureTests.swift:152"
ROW_LINE = "mobile/apple/Tests/SyntheticDraftFixtureTests.swift:152"
ALERT = RUNNER + "/mobile/apple/UITests/AlertCaptureTests.swift:88"
ALERT_LINE = "mobile/apple/UITests/AlertCaptureTests.swift:88"
CARD = RUNNER + "/mobile/apple/UITests/HostRemovalCardCaptureTests.swift:41"
CARD_LINE = "mobile/apple/UITests/HostRemovalCardCaptureTests.swift:41"
# The row failure that a unit-test class reports, which the old grep named nothing for.
ROW_FAILURE = (
    f"{ROW}: error: -[SpaceportMobileTests.SyntheticDraftFixtureTests "
    "testHomeRowRendersForPhoneAndIPadWithoutAHost] : XCTAssertEqual failed: "
    '("Optional(320.0)") is not equal to ("Optional(375.0)")'
)
# A scheme-level failure with no test line, which is how a run that never
# reached a test reports.
NO_LINE_LOG = (
    "Testing failed:\n"
    "\tThe operation couldn't be completed. Unable to boot device iPhone 17.\n"
    "** TEST FAILED **\n"
)


class FailureLineTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.log = Path(self.directory.name) / "ios-unit-tests.log"

    def run_script(self):
        return subprocess.run(
            [sys.executable, str(SCRIPT), str(self.log)],
            capture_output=True, text=True, check=False,
        )

    def printed(self, *lines):
        """The script's output for a log holding `lines`, checked to be clean."""
        self.log.write_text("\n".join(lines) + "\n", encoding="utf-8")
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stderr, "")
        return result.stdout

    def test_prints_the_unit_test_line_that_failed(self):
        # The #932 run failed here and the failure branch named no file.
        self.assertEqual(self.printed(ROW_FAILURE), ROW_LINE + "\n")

    def test_prints_a_line_from_each_class_that_failed(self):
        output = self.printed(
            ROW_FAILURE,
            f"{ALERT}: error: -[SpaceportMobileUITests.AlertCaptureTests "
            "testEachHomeAlertPresentsOverTheSyntheticRow] : failed",
            f"{CARD}: error: -[SpaceportMobileUITests.HostRemovalCardCaptureTests "
            "testTheHostRemovalCardListsBothSyntheticDraftsAndCancelKeepsThem] : failed",
        )

        self.assertEqual(output, "\n".join([ROW_LINE, ALERT_LINE, CARD_LINE]) + "\n")

    def test_prints_a_compiler_error_without_its_column(self):
        output = self.printed(
            f"{RUNNER}/mobile/apple/Sources/Home/HomeRow.swift:64:17: error: "
            "value of type 'HomeRow' has no member 'badge'",
        )

        self.assertEqual(output, "mobile/apple/Sources/Home/HomeRow.swift:64\n")

    def test_prints_only_the_location_of_a_long_assertion(self):
        message = "XCTAssertTrue failed - " + "captured view hierarchy " * 400
        output = self.printed(f"    {ROW}: error: -[SpaceportMobileTests.Case testIt] : {message}")

        self.assertEqual(output, ROW_LINE + "\n")

    def test_publishes_no_assertion_text_of_its_own(self):
        output = self.printed(ROW_FAILURE, "Test Case '-[SpaceportMobileTests.Case testIt]' failed")

        for withheld in ("XCTAssert", "Optional", "SpaceportMobileTests", "iPhone"):
            self.assertNotIn(withheld, output)

    def test_prints_each_location_once_in_the_log_order(self):
        output = self.printed(ROW_FAILURE, f"{ALERT}: error: -[A b] : failed", ROW_FAILURE)

        self.assertEqual(output, "\n".join([ROW_LINE, ALERT_LINE]) + "\n")

    def test_ignores_a_location_outside_the_mobile_apple_tree(self):
        output = self.printed(
            "/Users/runner/Library/Developer/Xcode/DerivedData/Build/Tests/GeneratedTests.swift:12:"
            " error: expected member",
            "/Users/runner/work/spaceport/vendor/SDKTests.swift:3: error: expected member",
            f"{RUNNER}/mobile/apple/../../private/TokenTests.swift:1: error: expected member",
            f"{RUNNER}/mobile/apple/Tests/My Tests.swift:1: error: expected member",
            "Tests/HostTests.swift:7: error: expected member",
            f"{RUNNER}/notmobile/apple/Tests/HostTests.swift:7: error: expected member",
            NO_LINE_LOG,
        )

        self.assertEqual(output, "TEST FAILED\n")

    def test_ignores_a_location_that_is_not_a_failure(self):
        output = self.printed(
            f"{ROW}: warning: unused variable",
            "Test Case '-[SpaceportMobileTests.Case testIt]' passed (0.021 seconds)",
            NO_LINE_LOG,
        )

        self.assertEqual(output, "TEST FAILED\n")

    def test_names_the_verdict_when_no_test_line_failed(self):
        self.assertEqual(self.printed(NO_LINE_LOG), "TEST FAILED\n")
        self.assertEqual(self.printed("** TEST SUCCEEDED **"), "TEST SUCCEEDED\n")

    def test_says_so_when_the_log_holds_nothing(self):
        self.assertEqual(self.printed(""), "no failing test line in the log\n")

    def test_stops_after_the_first_twenty_lines(self):
        paths = [f"{RUNNER}/mobile/apple/Tests/Case{index}Tests.swift:10: error: failed"
                 for index in range(25)]
        output = self.printed(*paths).splitlines()

        self.assertEqual(len(output), 21)
        self.assertEqual(output[:2], ["mobile/apple/Tests/Case0Tests.swift:10",
                                     "mobile/apple/Tests/Case1Tests.swift:10"])
        self.assertEqual(output[-1], "and 5 more failure lines")

    def test_refuses_a_log_it_cannot_read(self):
        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertEqual(result.stdout, "")
        self.assertIn("cannot read", result.stderr)

    def test_keeps_a_stray_byte_out_of_the_way(self):
        self.log.write_bytes(ROW_FAILURE.encode() + b"\xff\n")

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, ROW_LINE + "\n")


class SimulatorVerdictTests(unittest.TestCase):
    def finish_run(self, status, log):
        # Replay the workflow after its simulator retry loop with the final
        # xcodebuild status and log. Keep the real diagnostic in the path.
        root = SCRIPT.resolve().parents[1]
        workflow = (root / ".github/workflows/ios-pr-tests.yml").read_text()
        finish = workflow.split("\n          done\n", 1)[1].split("\n      - name:", 1)[0]
        with tempfile.TemporaryDirectory() as directory:
            work = Path(directory)
            (work / "scripts").symlink_to(root / "scripts", target_is_directory=True)
            (work / "target").mkdir()
            (work / "target/ios-unit-tests.log").write_text(log)
            return subprocess.run(
                ["bash", "-euo", "pipefail", "-c",
                 'status=$1; udid=fixture; GITHUB_STEP_SUMMARY=summary\n' + finish,
                 "verdict", str(status)],
                cwd=work, capture_output=True, text=True, check=False,
            )

    def test_passing_ui_suite_cannot_hide_a_failed_unit_suite(self):
        result = self.finish_run(
            65, ROW_FAILURE + "\nTest Suite 'Selected tests' failed at 2026-12-25 21:29:30.158.\n"
            "Test Suite 'Selected tests' passed at 2026-12-25 21:31:06.498.\n** TEST FAILED **\n",
        )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(ROW_LINE, result.stdout)
        self.assertNotIn("XCTAssert", result.stdout)

    def test_successful_xcodebuild_passes(self):
        result = self.finish_run(0, "** TEST SUCCEEDED **\n")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)


if __name__ == "__main__":
    unittest.main()
