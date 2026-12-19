#!/usr/bin/env python3
"""Tests for scripts/check-board-sync.py (g1414). No network, no gh: fixtures only."""

import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path

# Loading the hyphenated script as a module would leave a __pycache__ beside it.
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location(
    "check_board_sync", Path(__file__).with_name("check-board-sync.py")
)
assert SPEC and SPEC.loader
sync = importlib.util.module_from_spec(SPEC)
# The script's dataclasses resolve their own module by name.
sys.modules[SPEC.name] = sync
SPEC.loader.exec_module(sync)


def issue(number: int, state: str = "OPEN", title: str = "an issue") -> dict:
    return {"number": number, "title": title, "state": state}


def task(number: int, status: str = "backlog") -> tuple[str, dict]:
    return (f"g{number}", {"title": f"issue {number}", "status": status})


class CheckBoardSyncTests(unittest.TestCase):
    def test_every_open_issue_carded_is_clean(self) -> None:
        issues = [issue(1), issue(2, "CLOSED")]
        tasks = dict([task(1, "ready"), task(2, "done")])
        finding = sync.drift(issues, tasks)
        self.assertFalse(finding.failures())
        self.assertEqual(finding.lines(), [])

    def test_uncarded_open_issues_fail_and_are_listed(self) -> None:
        issues = [issue(number) for number in range(1, 31)]
        tasks = dict(task(number) for number in range(1, 5))
        finding = sync.drift(issues, tasks)
        self.assertTrue(finding.failures())
        self.assertEqual(finding.uncarded, list(range(5, 31)))
        self.assertIn("uncarded: 26 open issue(s)", finding.lines()[0])
        self.assertIn("  g5", finding.lines()[1])

    def test_a_closed_issue_with_no_card_is_not_a_finding(self) -> None:
        finding = sync.drift([issue(7, "CLOSED")], {})
        self.assertFalse(finding.failures())
        self.assertEqual(finding.lines(), [])

    def test_a_done_card_on_an_open_issue_is_reported_as_a_failure(self) -> None:
        finding = sync.drift([issue(1180)], dict([task(1180, "done")]))
        self.assertTrue(finding.failures())
        self.assertEqual(finding.done_open, [1180])
        self.assertEqual(finding.uncarded, [])

    def test_an_open_card_on_a_closed_issue_is_reported_and_not_closed(self) -> None:
        tasks = dict([task(1331, "review")])
        finding = sync.drift([issue(1331, "CLOSED")], tasks)
        self.assertFalse(finding.failures())
        self.assertEqual(finding.open_closed, [1331])
        self.assertEqual(tasks["g1331"]["status"], "review")
        self.assertIn("reported only", finding.lines()[-1])

    def test_the_three_findings_keep_their_own_group_and_order(self) -> None:
        issues = [issue(3), issue(1, "CLOSED"), issue(2)]
        tasks = dict([task(2, "done"), task(3, "backlog"), task(1, "doing")])
        finding = sync.drift(issues, tasks)
        self.assertEqual(finding.uncarded, [])
        self.assertEqual(finding.done_open, [2])
        self.assertEqual(finding.open_closed, [1])
        lines = [line for line in finding.lines() if not line.startswith("  ")]
        self.assertIn("done-open", lines[0])
        self.assertIn("open-closed", lines[1])

    def test_an_issue_carded_under_an_older_key_is_not_uncarded(self) -> None:
        # The three rows that predate g<number> keys: jst1 (#968), q9dd (#974),
        # zfkr (#981) all link their issue in the body.
        issues = [issue(968), issue(974), issue(981), issue(1000)]
        tasks = {
            "jst1": {"title": "t", "status": "backlog", "body": f"GitHub: https://github.com/{sync.REPO}/issues/968\n\nx"},
            "q9dd": {"title": "t", "status": "backlog", "body": f"GitHub: https://github.com/{sync.REPO}/issues/974\n\nx"},
            "zfkr": {"title": "t", "status": "backlog", "body": f"see https://github.com/{sync.REPO}/issues/981 for the run"},
            "g1000": task(1000)[1],
        }
        finding = sync.drift(issues, tasks)
        self.assertEqual(finding.uncarded, [])
        self.assertEqual(sync.drift(issues, tasks).done_open, [])

    def test_a_body_link_to_a_longer_number_does_not_count(self) -> None:
        issues = [issue(968), issue(9681)]
        tasks = {
            "jst1": {"title": "t", "status": "backlog", "body": f"GitHub: https://github.com/{sync.REPO}/issues/9681\n\nx"},
            "g9681": {"title": "t", "status": "backlog", "body": ""},
        }
        finding = sync.drift(issues, tasks)
        self.assertEqual(finding.uncarded, [968], "968 is carded only by the 9681 link")

    def test_a_body_carded_card_still_reports_done_open_drift(self) -> None:
        issues = [issue(974)]
        tasks = {"q9dd": {"title": "t", "status": "done", "body": f"GitHub: https://github.com/{sync.REPO}/issues/974\n\nx"}}
        finding = sync.drift(issues, tasks)
        self.assertEqual(finding.done_open, [974])
        self.assertEqual(finding.uncarded, [])

    def test_a_card_key_that_names_no_issue_is_ignored(self) -> None:
        tasks = {"d7x9": {"status": "done"}, "r844": {"status": "review"}}
        finding = sync.drift([issue(1)], tasks)
        self.assertEqual(finding.uncarded, [1])
        self.assertEqual(finding.done_open, [])

    def test_new_cards_are_bare_records_in_backlog(self) -> None:
        issues = [issue(5, title="a title"), issue(6, title="another")]
        records = sync.new_cards(issues, [5, 6])
        self.assertEqual(sorted(records), ["g5", "g6"])
        record = records["g5"]
        self.assertEqual(record["status"], "backlog")
        self.assertEqual(record["title"], "a title")
        self.assertIn(f"https://github.com/{sync.REPO}/issues/5", record["body"])
        self.assertEqual(sync.ENVELOPE & set(record), set())
        self.assertEqual(record["owner"], "")

    def test_an_issue_with_no_title_still_makes_a_card(self) -> None:
        records = sync.new_cards([{"number": 9, "state": "OPEN"}], [9])
        self.assertEqual(records["g9"]["title"], "issue 9")

    def test_main_reads_both_files_and_exits_clean(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            issues = Path(folder) / "issues.json"
            board = Path(folder) / "tasks.json"
            issues.write_text(json.dumps([issue(1)]), encoding="utf-8")
            board.write_text(json.dumps({"items": [{"key": "g1", "value": {"status": "ready"}}]}), encoding="utf-8")
            self.assertEqual(sync.main(["--issues", str(issues), "--board", str(board)]), 0)

    def test_main_exits_one_with_the_uncarded_list(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            issues = Path(folder) / "issues.json"
            board = Path(folder) / "tasks.json"
            issues.write_text(json.dumps([issue(1), issue(2)]), encoding="utf-8")
            board.write_text(json.dumps({"items": [{"key": "g1", "value": {"status": "ready"}}]}), encoding="utf-8")
            self.assertEqual(sync.main(["--issues", str(issues), "--board", str(board)]), 1)

    def test_create_puts_bare_records_to_the_board(self) -> None:
        posted: list[dict] = []

        class Answer:
            def read(self) -> bytes:
                return b"{}"

            def __enter__(self) -> "Answer":
                return self

            def __exit__(self, *_exc: object) -> bool:
                return False

        def fake_urlopen(request: object, timeout: int = 0) -> Answer:
            posted.append({"url": request.full_url, "method": request.get_method(),
                           "body": json.loads(request.data), "timeout": timeout})
            return Answer()

        records = sync.new_cards([issue(5, title="a title")], [5])
        previous = sync.urllib.request.urlopen
        previous_host = sync.os.environ.get("ARTIFACT_HOST_URL")
        sync.urllib.request.urlopen = fake_urlopen
        sync.os.environ["ARTIFACT_HOST_URL"] = "https://host.example"
        try:
            made = sync.create(records)
        finally:
            sync.urllib.request.urlopen = previous
            if previous_host is None:
                sync.os.environ.pop("ARTIFACT_HOST_URL", None)
            else:
                sync.os.environ["ARTIFACT_HOST_URL"] = previous_host

        self.assertEqual(made, ["g5"])
        self.assertEqual(len(posted), 1)
        self.assertEqual(posted[0]["method"], "PUT")
        self.assertEqual(posted[0]["url"], f"https://host.example/api/v1/artifacts/{sync.SLUG}/data/tasks/g5")
        self.assertEqual(sync.ENVELOPE & set(posted[0]["body"]), set())
        self.assertEqual(posted[0]["body"]["status"], "backlog")

    def test_main_exits_two_on_a_malformed_issue_record(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            issues = Path(folder) / "issues.json"
            board = Path(folder) / "tasks.json"
            issues.write_text(json.dumps([{"number": "abc", "state": "OPEN"}]), encoding="utf-8")
            board.write_text(json.dumps({"items": []}), encoding="utf-8")
            self.assertEqual(sync.main(["--issues", str(issues), "--board", str(board)]), 2)

    def test_main_exits_two_on_an_unreadable_board(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            issues = Path(folder) / "issues.json"
            board = Path(folder) / "tasks.json"
            issues.write_text(json.dumps([issue(1)]), encoding="utf-8")
            board.write_text(json.dumps({"nope": []}), encoding="utf-8")
            self.assertEqual(sync.main(["--issues", str(issues), "--board", str(board)]), 2)


if __name__ == "__main__":
    unittest.main()
