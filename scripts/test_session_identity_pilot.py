#!/usr/bin/env python3
"""Tests for scripts/session-identity-pilot.py.

    python3 scripts/test_session_identity_pilot.py
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_session_identity_pilot

Nothing here waits on a wall clock, starts a client or reaches the network: the
schedule invariants come from the planner, and the analysis is measured on a
synthetic cohort built from a plan.
"""

import contextlib
import csv
import importlib.util
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

# Loading the hyphenated script as a module would leave a __pycache__ beside it.
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location(
    "session_identity_pilot", Path(__file__).with_name("session-identity-pilot.py")
)
assert SPEC and SPEC.loader
pilot = importlib.util.module_from_spec(SPEC)
sys.modules["session_identity_pilot"] = pilot
SPEC.loader.exec_module(pilot)


def run(argv: list[str]) -> None:
    """The script's own entry point, with its progress lines kept quiet."""
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
        pilot.main(argv)


def condition_times(times=None):
    """A `choose` that answers correctly in `times[condition]` ms."""
    times = times or {"sidebar": 1200, "expanded": 900, "compact": 880, "challenger": 950}

    def choose(participant, trial):
        if trial["block"] == 0:
            # Practice rows are recorded and dropped; their times are irrelevant.
            return trial["target"]["code"], 9999, False
        return trial["target"]["code"], times[trial["condition"]], False

    return choose


def wrong_answer(trial):
    """The first candidate that is not the target: a committed wrong answer."""
    for option in trial["options"]:
        if option["code"] != trial["target"]["code"]:
            return option["code"]
    raise AssertionError("a trial has no option besides its target")


def fill(plan_dir: Path, out_dir: Path, choose) -> Path:
    """One filled response CSV per participant, from the plan and `choose`."""
    out_dir.mkdir(parents=True, exist_ok=True)
    for path in sorted(plan_dir.glob("P*.json")):
        plan = json.loads(path.read_text())
        rows = []
        for trial in plan["trials"]:
            response, elapsed, timeout = choose(plan["participant"], trial)
            rows.append(
                {
                    "participant": plan["participant"],
                    "block": trial["block"],
                    "trial": trial["trial"],
                    "condition": trial["condition"],
                    "subset": trial["subset"],
                    "monochrome": pilot.flag(trial["monochrome"]),
                    "target_code": trial["target"]["code"],
                    "response_code": response,
                    "elapsed_ms": elapsed,
                    "timeout": pilot.flag(timeout),
                    "error": pilot.flag(not timeout and response != trial["target"]["code"]),
                }
            )
        with (out_dir / f"responses-{plan['participant']}.csv").open("w", newline="", encoding="utf-8") as handle:
            writer = csv.DictWriter(handle, fieldnames=pilot.SHEET_COLUMNS)
            writer.writeheader()
            writer.writerows(rows)
    return out_dir


def records_from(plan_dir: Path, choose) -> list[dict]:
    with tempfile.TemporaryDirectory(prefix="pilot-responses-") as name:
        out = fill(plan_dir, Path(name), choose)
        return pilot.scored(sorted(out.glob("*.csv")))


class ScheduleTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schedules = pilot.plans(1, 8)

    def scored(self, plan):
        return [trial for trial in plan["trials"] if trial["block"] != 0]

    def practice(self, plan):
        return [trial for trial in plan["trials"] if trial["block"] == 0]

    def test_every_participant_runs_six_practice_and_forty_eight_scored_trials(self):
        codes = [plan["participant"] for plan in self.schedules]
        self.assertEqual(codes, [f"P{index:02d}" for index in range(1, 9)])
        for plan in self.schedules:
            self.assertEqual(len(self.practice(plan)), pilot.PRACTICE_TRIALS)
            self.assertEqual(len(self.scored(plan)), pilot.BLOCKS * pilot.BLOCK_TRIALS)
            self.assertEqual(len(plan["trials"]), 54)
            self.assertTrue(all(trial["block"] == 0 for trial in plan["trials"][: pilot.PRACTICE_TRIALS]))

    def test_every_block_holds_four_of_each_subset_and_half_monochrome(self):
        for plan in self.schedules:
            for block in range(1, pilot.BLOCKS + 1):
                group = [trial for trial in self.scored(plan) if trial["block"] == block]
                self.assertEqual(len(group), pilot.BLOCK_TRIALS)
                for subset in pilot.SUBSETS:
                    cells = [trial for trial in group if trial["subset"] == subset]
                    self.assertEqual(len(cells), 4, subset)
                    self.assertEqual(sum(1 for trial in cells if trial["monochrome"]), 2, subset)
                self.assertEqual(sum(1 for trial in group if trial["monochrome"]), 6)
                self.assertEqual(len({trial["condition"] for trial in group}), 1)

    def test_every_block_places_each_correct_position_three_times(self):
        for plan in self.schedules:
            for block in range(1, pilot.BLOCKS + 1):
                group = [trial for trial in self.scored(plan) if trial["block"] == block]
                self.assertEqual(sorted(trial["correct"] for trial in group), [0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3])

    def test_condition_order_rotates_and_balances_across_the_cohort(self):
        for index, plan in enumerate(self.schedules):
            shift = index % len(pilot.CONDITIONS)
            expected = list(pilot.CONDITIONS[shift:]) + list(pilot.CONDITIONS[:shift])
            self.assertEqual(plan["condition_order"], expected)
            for block, condition in enumerate(expected, start=1):
                group = [trial for trial in self.scored(plan) if trial["block"] == block]
                self.assertTrue(all(trial["condition"] == condition for trial in group))
        for position in range(len(pilot.CONDITIONS)):
            seen = [plan["condition_order"][position] for plan in self.schedules]
            for condition in pilot.CONDITIONS:
                self.assertEqual(seen.count(condition), 2, (position, condition))

    def test_each_condition_meets_each_item_group_once_across_four_participants(self):
        def group_of(trial_id: str) -> int:
            return (int(trial_id[1:]) - 1) // pilot.BLOCK_TRIALS + 1

        for block in range(1, pilot.BLOCKS + 1):
            conditions = []
            for plan in self.schedules[:4]:
                group = [trial for trial in self.scored(plan) if trial["block"] == block]
                self.assertEqual({group_of(trial["trial"]) for trial in group}, {block})
                conditions.append(group[0]["condition"])
            self.assertEqual(sorted(conditions), sorted(pilot.CONDITIONS))

    def test_practice_covers_every_condition_and_three_monochrome_trials(self):
        for plan in self.schedules:
            practice = self.practice(plan)
            self.assertEqual({trial["condition"] for trial in practice}, set(pilot.CONDITIONS))
            self.assertEqual(sum(1 for trial in practice if trial["monochrome"]), 3)
            self.assertEqual(sorted(trial["subset"] for trial in practice), sorted(pilot.SUBSETS * 2))

    def test_schedule_is_deterministic_from_the_seed(self):
        self.assertEqual(pilot.plans(1, 8), self.schedules)
        self.assertNotEqual(pilot.plans(2, 8), self.schedules)

    def test_target_is_the_correct_option_and_codes_are_distinct(self):
        for plan in self.schedules:
            for trial in plan["trials"]:
                self.assertEqual(len(trial["options"]), pilot.OPTIONS)
                self.assertEqual(trial["target"], trial["options"][trial["correct"]])
                codes = [option["code"] for option in trial["options"]]
                self.assertEqual(len(set(codes)), pilot.OPTIONS)
                for code in codes:
                    self.assertEqual(len(code), 2)
                    self.assertTrue(set(code) <= set(pilot.CODE_ALPHABET))

    def test_every_subset_has_its_look_alike_shape(self):
        for plan in self.schedules:
            for trial in plan["trials"]:
                options = trial["options"]
                labels = {option["label"] for option in options}
                hosts = {option["host"] for option in options}
                tabs = sorted(option["tab"] for option in options)
                if trial["subset"] == "same-name-hosts":
                    self.assertEqual(len(labels), 1)
                    self.assertEqual(len(hosts), 1)
                    self.assertEqual(tabs, [1, 1, 2, 2])
                elif trial["subset"] == "same-host-tabs":
                    self.assertEqual(len(labels), 1)
                    self.assertEqual(len(hosts), 1)
                    self.assertEqual(tabs, [1, 2, 3, 4])
                else:
                    self.assertEqual(len(labels), 1)
                    self.assertEqual(len(hosts), 1)
                    self.assertEqual(tabs, [tabs[0]] * 4)

    def test_collision_suffix_is_shown_only_where_rows_collide(self):
        for plan in self.schedules:
            for trial in plan["trials"]:
                suffixes = [option["suffix"] for option in trial["options"]]
                if trial["subset"] == "same-host-tabs":
                    self.assertEqual(suffixes, [None] * pilot.OPTIONS)
                else:
                    self.assertEqual(suffixes, [option["code"] for option in trial["options"]])

    def test_a_cohort_that_is_not_a_multiple_of_four_is_refused(self):
        for participants in (0, 5, 6, 7, 10):
            with self.assertRaises(SystemExit) as caught:
                pilot.plans(1, participants)
            self.assertIn("multiple of 4", str(caught.exception))
        self.assertEqual([plan["participant"] for plan in pilot.plans(1, 4)], ["P01", "P02", "P03", "P04"])


class SheetTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory(prefix="pilot-sheet-")
        self.addCleanup(self.directory.cleanup)
        self.plan = Path(self.directory.name)
        run(["plan", "--participants", "4", "--seed", "2", "--out", str(self.plan)])

    def rows(self, path: Path) -> list[dict]:
        with path.open(newline="", encoding="utf-8") as handle:
            return list(csv.DictReader(handle))

    def test_the_sheet_prefills_the_design_and_leaves_the_response_columns_empty(self):
        sheet = self.plan / "sheet.csv"
        run(["sheet", "--plan", str(self.plan), "--out", str(sheet)])
        with sheet.open(newline="", encoding="utf-8") as handle:
            reader = csv.DictReader(handle)
            self.assertEqual(tuple(reader.fieldnames), pilot.SHEET_COLUMNS)
            rows = list(reader)
        self.assertEqual(len(rows), 4 * 54)
        plans = {path.stem: json.loads(path.read_text()) for path in self.plan.glob("P*.json")}
        for row in rows:
            plan = plans[row["participant"]]
            trial = next(trial for trial in plan["trials"] if trial["trial"] == row["trial"])
            self.assertEqual(row["condition"], trial["condition"])
            self.assertEqual(row["target_code"], trial["target"]["code"])
            self.assertEqual(row["subset"], trial["subset"])
            for column in pilot.RESPONSE_COLUMNS:
                self.assertEqual(row[column], "")

    def test_one_participant_can_be_sheeted_alone(self):
        sheet = self.plan / "one.csv"
        run(["sheet", "--plan", str(self.plan), "--out", str(sheet), "--participant", "P02"])
        rows = self.rows(sheet)
        self.assertEqual(len(rows), 54)
        self.assertEqual({row["participant"] for row in rows}, {"P02"})

    def test_an_unknown_participant_is_refused(self):
        with self.assertRaises(SystemExit) as caught:
            run(["sheet", "--plan", str(self.plan), "--out", str(self.plan / "x.csv"), "--participant", "P99"])
        self.assertIn("P99", str(caught.exception))


class AnalysisTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        directory = tempfile.TemporaryDirectory(prefix="pilot-plan-")
        cls.plan = Path(directory.name)
        run(["plan", "--participants", "4", "--seed", "3", "--out", str(cls.plan)])
        # The temporary directory outlives the class's own lifetime via the plans on disk.
        cls.directory = directory

    @classmethod
    def tearDownClass(cls):
        cls.directory.cleanup()

    def summary(self, records):
        cells = pilot.tally(records)
        counts = {condition: pilot.condition_counts(cells, condition) for condition in pilot.CONDITIONS}
        return cells, counts, pilot.evaluate_gates(records, cells, counts)

    def test_practice_trials_are_dropped_and_counts_come_from_scored_rows(self):
        records = records_from(self.plan, condition_times())
        self.assertEqual(len(records), 4 * 48)
        self.assertTrue(all(record["block"] != 0 for record in records))
        _, counts, _ = self.summary(records)
        for condition in pilot.CONDITIONS:
            self.assertEqual(counts[condition]["trials"], 48)
            self.assertEqual(counts[condition]["correct"], 48)
            self.assertEqual(counts[condition]["errors"], 0)
            self.assertEqual(counts[condition]["timeouts"], 0)
            self.assertEqual(counts[condition]["accuracy"], 1.0)

    def test_within_person_medians_aggregate_to_the_median_of_them(self):
        records = [
            {"participant": "A", "condition": "sidebar", "subset": "same-name-hosts",
             "target_code": "K7", "response_code": "K7", "elapsed_ms": 1000, "timeout": False,
             "error": False, "block": 1, "trial": "S01", "monochrome": False},
            {"participant": "A", "condition": "sidebar", "subset": "same-host-tabs",
             "target_code": "K7", "response_code": "K7", "elapsed_ms": 2000, "timeout": False,
             "error": False, "block": 1, "trial": "S02", "monochrome": False},
            {"participant": "B", "condition": "sidebar", "subset": "same-name-hosts",
             "target_code": "K7", "response_code": "K7", "elapsed_ms": 3000, "timeout": False,
             "error": False, "block": 1, "trial": "S01", "monochrome": False},
            {"participant": "B", "condition": "sidebar", "subset": "same-host-tabs",
             "target_code": "K7", "response_code": "K7", "elapsed_ms": 4000, "timeout": False,
             "error": False, "block": 1, "trial": "S02", "monochrome": False},
            {"participant": "B", "condition": "sidebar", "subset": "identical-splits",
             "target_code": "K7", "response_code": "K7", "elapsed_ms": 5000, "timeout": False,
             "error": False, "block": 1, "trial": "S03", "monochrome": False},
            {"participant": "C", "condition": "sidebar", "subset": "same-name-hosts",
             "target_code": "K7", "response_code": "K7", "elapsed_ms": 500, "timeout": False,
             "error": False, "block": 1, "trial": "S01", "monochrome": False},
        ]
        cells = pilot.tally(records)
        medians = pilot.participant_medians(cells)
        self.assertEqual(medians["A"]["sidebar"], 1500)
        self.assertEqual(medians["B"]["sidebar"], 4000)
        self.assertEqual(medians["C"]["sidebar"], 500)
        self.assertEqual(pilot.condition_counts(cells, "sidebar")["median"], 1500)
        self.assertEqual(pilot.condition_counts(cells, "sidebar")["participants"], 3)
        self.assertEqual(pilot.condition_counts(cells, "expanded")["participants"], 0)

    def test_errors_and_timeouts_are_counted_apart_from_correct_trials(self):
        def choose(participant, trial):
            if trial["block"] == 0:
                return trial["target"]["code"], 9999, False
            ordinal = (int(trial["trial"][1:]) - 1) % pilot.BLOCK_TRIALS
            if trial["condition"] == "expanded" and ordinal == 0:
                return wrong_answer(trial), 700, False
            if trial["condition"] == "expanded" and ordinal == 1:
                return "", 5000, True
            if trial["condition"] == "expanded" and ordinal == 2:
                # A timeout is a timeout even if a code was recorded beside it.
                return trial["target"]["code"], 5000, True
            return trial["target"]["code"], 900, False

        records = records_from(self.plan, choose)
        _, counts, _ = self.summary(records)
        expanded = counts["expanded"]
        self.assertEqual(expanded["trials"], 48)
        self.assertEqual(expanded["correct"], 36)
        self.assertEqual(expanded["errors"], 4)
        self.assertEqual(expanded["timeouts"], 8)
        self.assertEqual(expanded["median"], 900)
        self.assertAlmostEqual(expanded["accuracy"], 36 / 48)
        timeouts = [record for record in records if record["timeout"]]
        self.assertEqual(len(timeouts), 8)
        self.assertTrue(all(pilot.outcome(record) == "timeout" for record in timeouts))

    def test_individual_deltas_are_against_each_participants_own_baseline(self):
        records = records_from(self.plan, condition_times())
        cells = pilot.tally(records)
        medians = pilot.participant_medians(cells)
        for participant, row in medians.items():
            self.assertEqual(row["sidebar"], 1200, participant)
            self.assertEqual(row["expanded"], 900, participant)
            self.assertEqual((row["expanded"] - row["sidebar"]) / row["sidebar"], -0.25)
        text = pilot.report(records, 10)
        self.assertIn("-25.0%", text)
        self.assertIn("| P01 | 1200 | 900 | 880 | 950 |", text)

    def test_the_gates_pass_when_the_cohort_clears_them(self):
        records = records_from(self.plan, condition_times())
        _, counts, gates = self.summary(records)
        self.assertEqual(counts["sidebar"]["median"], 1200)
        self.assertEqual(counts["expanded"]["median"], 900)
        self.assertEqual(gates["recognition"]["verdict"], "pass")
        self.assertIn("reduction 25.0%", gates["recognition"]["measured"])
        self.assertIn("aim ≤1000 ms met", gates["recognition"]["measured"])
        self.assertIn("1200 ms", gates["recognition"]["measured"])
        self.assertEqual(gates["correctness"]["verdict"], "pass")
        self.assertEqual(gates["compact"]["verdict"], "pass")
        self.assertEqual(gates["reading"]["verdict"], "insufficient-data")

    def test_the_gates_fail_below_their_floor(self):
        times = {"sidebar": 1200, "expanded": 1100, "compact": 1150, "challenger": 1090}

        def choose(participant, trial):
            if trial["block"] == 0:
                return trial["target"]["code"], 9999, False
            ordinal = (int(trial["trial"][1:]) - 1) % pilot.BLOCK_TRIALS
            if trial["condition"] == "expanded" and ordinal < 3:
                return wrong_answer(trial), times["expanded"], False
            if trial["condition"] == "compact" and trial["subset"] == "same-name-hosts" and ordinal < 3:
                return wrong_answer(trial), times["compact"], False
            return trial["target"]["code"], times[trial["condition"]], False

        records = records_from(self.plan, choose)
        _, _, gates = self.summary(records)
        self.assertEqual(gates["recognition"]["verdict"], "fail")
        self.assertIn("aim ≤1000 ms not met", gates["recognition"]["measured"])
        self.assertEqual(gates["correctness"]["verdict"], "fail")
        self.assertIn("below the 98% floor or the baseline", gates["correctness"]["measured"])
        self.assertEqual(gates["compact"]["verdict"], "fail")
        self.assertEqual(gates["reading"]["verdict"], "insufficient-data")

    def test_a_cohort_without_scored_trials_reports_insufficient_data(self):
        with tempfile.TemporaryDirectory(prefix="pilot-practice-") as name:
            directory = Path(name)
            for plan_path in sorted(self.plan.glob("P*.json")):
                plan = json.loads(plan_path.read_text())
                rows = [
                    {
                        "participant": plan["participant"],
                        "block": 0,
                        "trial": trial["trial"],
                        "condition": trial["condition"],
                        "subset": trial["subset"],
                        "monochrome": pilot.flag(trial["monochrome"]),
                        "target_code": trial["target"]["code"],
                        "response_code": trial["target"]["code"],
                        "elapsed_ms": 900,
                        "timeout": "false",
                        "error": "false",
                    }
                    for trial in plan["trials"]
                    if trial["block"] == 0
                ]
                with (directory / f"responses-{plan['participant']}.csv").open(
                    "w", newline="", encoding="utf-8"
                ) as handle:
                    writer = csv.DictWriter(handle, fieldnames=pilot.SHEET_COLUMNS)
                    writer.writeheader()
                    writer.writerows(rows)
            records = pilot.scored(sorted(directory.glob("*.csv")))
        self.assertEqual(records, [])
        _, counts, gates = self.summary(records)
        self.assertTrue(all(counts[condition]["trials"] == 0 for condition in pilot.CONDITIONS))
        for name in ("recognition", "correctness", "compact", "reading"):
            self.assertEqual(gates[name]["verdict"], "insufficient-data", name)
        text = pilot.report(records, 10)
        self.assertIn("No correct trials with a recorded time.", text)
        self.assertIn("No wrong answers were recorded.", text)
        self.assertIn(pilot.CAVEAT, text)

    def test_only_the_baseline_scored_leaves_the_candidate_gates_insufficient(self):
        plan = json.loads((self.plan / "P01.json").read_text())
        records = [
            {
                "participant": plan["participant"],
                "block": trial["block"],
                "trial": trial["trial"],
                "condition": trial["condition"],
                "subset": trial["subset"],
                "monochrome": trial["monochrome"],
                "target_code": trial["target"]["code"],
                "response_code": trial["target"]["code"],
                "elapsed_ms": 1200,
                "timeout": False,
                "error": False,
            }
            for trial in plan["trials"]
            if trial["block"] != 0 and trial["condition"] == pilot.BASELINE
        ]
        _, _, gates = self.summary(records)
        for name in ("recognition", "correctness", "compact", "reading"):
            self.assertEqual(gates[name]["verdict"], "insufficient-data", name)

    def test_correctness_fails_when_a_candidate_drops_below_the_floor(self):
        records = records_from(self.plan, condition_times())
        dropped = []
        for record in records:
            if record["condition"] == "expanded" and record["trial"] in ("S01", "S02"):
                # Two timeouts in the one participant whose expanded block holds them.
                record = {**record, "response_code": "", "elapsed_ms": 5000, "timeout": True, "error": False}
            dropped.append(record)
        _, _, gates = self.summary(dropped)
        self.assertEqual(gates["correctness"]["verdict"], "fail")
        self.assertIn("Expanded Callsign", gates["correctness"]["measured"])
        self.assertEqual(gates["compact"]["verdict"], "pass")

    def test_an_unanswered_row_is_refused_not_counted_as_an_error(self):
        with tempfile.TemporaryDirectory(prefix="pilot-bad-") as name:
            path = Path(name) / "P1.csv"
            with path.open("w", newline="", encoding="utf-8") as handle:
                writer = csv.DictWriter(handle, fieldnames=list(pilot.SHEET_COLUMNS))
                writer.writeheader()
                row = {column: "" for column in pilot.SHEET_COLUMNS}
                row.update({"participant": "P1", "block": "1", "trial": "S01",
                            "condition": "sidebar", "subset": "same-name-hosts",
                            "monochrome": "false", "target_code": "K7"})
                writer.writerow(row)
            with self.assertRaises(SystemExit) as raised:
                pilot.scored([path])
            self.assertIn("no response, timeout or error", str(raised.exception))

    def test_a_duplicate_trial_response_is_refused(self):
        with tempfile.TemporaryDirectory(prefix="pilot-dup-") as name:
            path = Path(name) / "P2.csv"
            with path.open("w", newline="", encoding="utf-8") as handle:
                writer = csv.DictWriter(handle, fieldnames=list(pilot.SHEET_COLUMNS))
                writer.writeheader()
                row = {"participant": "P2", "block": "1", "trial": "S01", "condition": "sidebar",
                       "subset": "same-name-hosts", "monochrome": "false", "target_code": "K7",
                       "response_code": "K7", "elapsed_ms": "900", "timeout": "false",
                       "error": "false"}
                writer.writerow(row)
                writer.writerow(row)
            with self.assertRaises(SystemExit) as raised:
                pilot.scored([path])
            self.assertIn("duplicate response", str(raised.exception))

    def test_a_hand_marked_error_is_never_counted_correct(self):
        records = [dict(record) for record in records_from(self.plan, condition_times())]
        marked = next(record for record in records if record["condition"] == "expanded")
        marked["error"] = True
        self.assertEqual(marked["response_code"], marked["target_code"])
        self.assertEqual(pilot.outcome(marked), "error")
        _, counts, _ = self.summary(records)
        self.assertEqual(counts["expanded"]["errors"], 1)
        self.assertEqual(counts["expanded"]["correct"], 47)
        self.assertEqual(counts["expanded"]["median"], 900)

    def test_trials_with_zero_correct_are_fail_not_insufficient_data(self):
        def choose(participant, trial):
            if trial["block"] == 0:
                return trial["target"]["code"], 9999, False
            return wrong_answer(trial), 900, False

        records = records_from(self.plan, choose)
        _, counts, gates = self.summary(records)
        self.assertEqual(counts["sidebar"]["trials"], 48)
        self.assertEqual(counts["sidebar"]["correct"], 0)
        self.assertEqual(gates["recognition"]["verdict"], "fail")
        self.assertIn("no median correct time to compare", gates["recognition"]["measured"])
        self.assertEqual(gates["correctness"]["verdict"], "fail")
        self.assertEqual(gates["compact"]["verdict"], "fail")
        self.assertEqual(gates["reading"]["verdict"], "insufficient-data")

    def test_analyse_prints_the_challenger_the_run_used(self):
        records = records_from(self.plan, condition_times())
        self.assertIn("Expressive challenger condition ran **Orrery**", pilot.report(records, 10))
        self.assertIn(
            "Expressive challenger condition ran **Waybill**",
            pilot.report(records, 10, challenger="Waybill"),
        )
        responses = fill(self.plan, self.plan / "responses", condition_times())
        report = self.plan / "report.md"
        run(["analyse", "--responses", str(responses), "--out", str(report), "--challenger", "Silk"])
        self.assertIn("Expressive challenger condition ran **Silk**", report.read_text(encoding="utf-8"))

    def test_slowest_cases_are_sorted_and_capped(self):
        records = records_from(self.plan, condition_times())
        slowest = pilot.slowest(records, 3)
        self.assertEqual(len(slowest), 3)
        self.assertEqual(len(pilot.slowest(records, 0)), 0)
        self.assertTrue(all(record["elapsed_ms"] == 1200 for record in slowest))
        times = sorted((record["elapsed_ms"] for record in pilot.slowest(records, 10)), reverse=True)
        self.assertEqual(times, sorted(times, reverse=True))
        self.assertEqual(len(pilot.slowest(records, 10)), 10)

    def test_wrong_answers_group_into_confused_pairs_and_skip_correct_and_timeout_rows(self):
        base = records_from(self.plan, condition_times())[0]
        pairs = pilot.confused_pairs(
            [
                {**base, "condition": "compact", "subset": "identical-splits", "target_code": "K7", "response_code": "M4", "timeout": False},
                {**base, "condition": "compact", "subset": "identical-splits", "target_code": "K7", "response_code": "M4", "timeout": False},
                {**base, "condition": "expanded", "subset": "same-name-hosts", "target_code": "K7", "response_code": "M4", "timeout": False},
                {**base, "condition": "expanded", "subset": "same-name-hosts", "target_code": "K7", "response_code": "K7", "timeout": False},
                {**base, "condition": "expanded", "subset": "same-name-hosts", "target_code": "K7", "response_code": "", "timeout": True},
            ]
        )
        self.assertEqual(pairs[0][0], ("compact", "identical-splits", "K7", "M4"))
        self.assertEqual(pairs[0][1], 2)
        self.assertEqual(sum(count for _, count in pairs), 3)
        text = pilot.report(
            [{**base, "condition": "compact", "subset": "identical-splits", "target_code": "K7", "response_code": "M4", "timeout": False}] * 2,
            10,
        )
        self.assertIn("repeated — investigate", text)

    def test_the_report_repeats_the_caveat_and_claims_no_certainty(self):
        records = records_from(self.plan, condition_times())
        text = pilot.report(records, 10)
        self.assertIn(f"> {pilot.CAVEAT}", text)
        self.assertIn("keep the feature opt-in", text)
        for banned in ("p-value", "confidence interval", "significant", "proves"):
            self.assertNotIn(banned, text.lower())

    def test_the_report_states_the_gate_rules_as_given(self):
        records = records_from(self.plan, condition_times())
        text = pilot.report(records, 10)
        for name, rule in pilot.GATE_RULES.items():
            self.assertIn(f"| {name} | {rule} |", text)
        self.assertIn("reduces median correct response time by at least 20%", text)
        self.assertIn("At least 98% correct overall for each candidate and no lower accuracy than baseline", text)
        self.assertIn("At least 95% correct on the duplicate-host subset in tab mode", text)
        self.assertIn("Any lost input, stale binding or broken selection blocks release", text)

    def test_a_response_file_missing_a_column_is_refused(self):
        with tempfile.TemporaryDirectory(prefix="pilot-bad-") as name:
            path = Path(name) / "responses-P01.csv"
            path.write_text("participant,block,trial,condition\nP01,1,S01,sidebar\n", encoding="utf-8")
            with self.assertRaises(SystemExit) as caught:
                pilot.scored([path])
            self.assertIn("missing columns", str(caught.exception))

    def test_an_unknown_condition_or_subset_and_a_bad_time_are_refused(self):
        good = {
            "participant": "P01", "block": "1", "trial": "S01", "condition": "sidebar",
            "subset": "same-name-hosts", "monochrome": "false", "target_code": "K7",
            "response_code": "K7", "elapsed_ms": "900", "timeout": "false", "error": "false",
        }
        with tempfile.TemporaryDirectory(prefix="pilot-bad-") as name:
            directory = Path(name)
            for field, value, message in (
                ("condition", "badge", "unknown condition"),
                ("subset", "looks-same", "unknown subset"),
            ):
                path = directory / "responses-P01.csv"
                with path.open("w", newline="", encoding="utf-8") as handle:
                    writer = csv.DictWriter(handle, fieldnames=pilot.SHEET_COLUMNS)
                    writer.writeheader()
                    writer.writerow({**good, field: value})
                with self.assertRaises(SystemExit) as caught:
                    pilot.scored([path])
                self.assertIn(message, str(caught.exception))
            path = directory / "responses-P01.csv"
            with path.open("w", newline="", encoding="utf-8") as handle:
                writer = csv.DictWriter(handle, fieldnames=pilot.SHEET_COLUMNS)
                writer.writeheader()
                writer.writerow({**good, "elapsed_ms": "soon"})
            with self.assertRaises(SystemExit) as caught:
                pilot.scored([path])
            self.assertIn("elapsed_ms is not a number", str(caught.exception))


class RenderTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory(prefix="pilot-render-")
        self.addCleanup(self.directory.cleanup)
        self.plan = Path(self.directory.name)
        run(["plan", "--participants", "4", "--seed", "4", "--out", str(self.plan)])

    def write_manifest(self, frames: dict) -> Path:
        directory = self.plan / "frames"
        directory.mkdir(exist_ok=True)
        (directory / "manifest.json").write_text(json.dumps({"frames": frames}), encoding="utf-8")
        return directory

    def page(self, html: str) -> str:
        self.assertIn("Which session would receive your input?", html)
        self.assertIn("PLACEHOLDER FRAME — not for participant runs", html)
        self.assertNotIn("http://", html)
        self.assertNotIn("https://", html)
        return html

    def test_the_page_template_sits_beside_the_script_with_its_marker(self):
        self.assertTrue(pilot.RUNNER_PAGE.is_file())
        self.assertIn(pilot.RUNNER_MARKER, pilot.read_runner_page())

    def test_the_runner_is_self_contained_with_placeholder_frames(self):
        out = self.plan / "run.html"
        run(["render", "--plan", str(self.plan), "--out", str(out)])
        html = self.page(out.read_text(encoding="utf-8"))
        self.assertIn('["participant", "block", "trial", "condition", "subset", "monochrome", "target_code", "response_code", "elapsed_ms", "timeout", "error"]', html)
        self.assertIn("performance.now()", html)
        for code in ("P01", "P02", "P03", "P04"):
            self.assertIn(f'"{code}"', html)

    def test_the_runner_arms_after_a_settle_and_keeps_each_button_alive(self):
        template = pilot.read_runner_page()
        self.assertNotIn("{once: true}", template)
        self.assertNotIn("{ once: true }", template)
        self.assertIn("const SETTLE_MS = DATA.settle_ms;", template)
        self.assertIn("settleTimer = setTimeout", template)
        self.assertIn('document.addEventListener("keydown"', template)
        self.assertIn('DATA.frames[current.condition + ":" + mode + ":" + current.trial]', template)
        self.assertIn("DATA.blocks", template)
        self.assertNotIn("Object.keys(plan.condition_order).length", template)

    def test_a_frame_manifest_drops_captures_in_by_relative_path(self):
        frames = self.plan / "frames"
        frames.mkdir()
        (frames / "expanded-color.png").write_bytes(b"\x89PNG\r\n\x1a\n")
        (frames / "manifest.json").write_text(
            json.dumps({"frames": {"expanded:color": "expanded-color.png"}}), encoding="utf-8"
        )
        out = self.plan / "run.html"
        run(["render", "--plan", str(self.plan), "--out", str(out)])
        html = self.page(out.read_text(encoding="utf-8"))
        self.assertIn('"expanded:color": "frames/expanded-color.png"', html)
        self.assertNotIn('"expanded:monochrome"', html)

    def test_a_per_trial_capture_sits_beside_the_condition_backdrop(self):
        frames = self.write_manifest(
            {"expanded:color": "expanded-color.png", "expanded:color:S01": "expanded-color-S01.png"}
        )
        for name in ("expanded-color.png", "expanded-color-S01.png"):
            (frames / name).write_bytes(b"\x89PNG\r\n\x1a\n")
        out = self.plan / "run.html"
        run(["render", "--plan", str(self.plan), "--out", str(out)])
        html = self.page(out.read_text(encoding="utf-8"))
        self.assertIn('"expanded:color": "frames/expanded-color.png"', html)
        self.assertIn('"expanded:color:S01": "frames/expanded-color-S01.png"', html)
        resolved = pilot.read_frames(
            self.plan, out.parent, pilot.plan_trials(pilot.read_plans(self.plan))
        )
        self.assertIn("expanded:color", resolved)
        self.assertIn("expanded:color:S01", resolved)

    def test_a_per_trial_key_naming_no_plan_trial_is_refused(self):
        frames = self.write_manifest({"expanded:color:ZZ99": "expanded-color.png"})
        (frames / "expanded-color.png").write_bytes(b"\x89PNG\r\n\x1a\n")
        with self.assertRaises(SystemExit) as caught:
            pilot.read_frames(self.plan, self.plan, {"S01", "PR01"})
        self.assertIn("names no trial in the plan", str(caught.exception))
        with self.assertRaises(SystemExit) as caught:
            run(["render", "--plan", str(self.plan), "--out", str(self.plan / "run.html")])
        self.assertIn("names no trial in the plan", str(caught.exception))

    def test_a_missing_per_trial_capture_leaves_the_backdrop_to_fall_back_to(self):
        frames = self.write_manifest(
            {"expanded:color": "expanded-color.png", "expanded:color:S01": "absent.png"}
        )
        (frames / "expanded-color.png").write_bytes(b"\x89PNG\r\n\x1a\n")
        with contextlib.redirect_stderr(io.StringIO()):
            resolved = pilot.read_frames(self.plan, self.plan, {"S01"})
        self.assertEqual(resolved, {"expanded:color": "frames/expanded-color.png"})
        out = self.plan / "run.html"
        run(["render", "--plan", str(self.plan), "--out", str(out)])
        html = self.page(out.read_text(encoding="utf-8"))
        self.assertIn('"expanded:color": "frames/expanded-color.png"', html)
        self.assertNotIn("expanded:color:S01", html)
        self.assertNotIn("absent.png", html)

    def test_a_missing_frame_falls_back_to_the_placeholder(self):
        frames = self.plan / "frames"
        frames.mkdir()
        (frames / "manifest.json").write_text(
            json.dumps({"frames": {"compact:monochrome": "absent.png"}}), encoding="utf-8"
        )
        out = self.plan / "run.html"
        run(["render", "--plan", str(self.plan), "--out", str(out)])
        html = self.page(out.read_text(encoding="utf-8"))
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(pilot.read_frames(self.plan, out.parent), {})
        self.assertNotIn("absent.png", html)

    def test_a_manifest_key_outside_condition_and_colour_mode_is_refused(self):
        frames = self.plan / "frames"
        frames.mkdir()
        (frames / "manifest.json").write_text(
            json.dumps({"frames": {"sidebar:sepia": "x.png"}}), encoding="utf-8"
        )
        with self.assertRaises(SystemExit) as caught:
            pilot.read_frames(self.plan, self.plan)
        self.assertIn("sidebar:sepia", str(caught.exception))

    def test_a_manifest_without_a_frames_object_is_refused(self):
        frames = self.plan / "frames"
        frames.mkdir()
        (frames / "manifest.json").write_text(json.dumps({"images": {}}), encoding="utf-8")
        with self.assertRaises(SystemExit) as caught:
            pilot.read_frames(self.plan, self.plan)
        self.assertIn("frames", str(caught.exception))

    def test_the_round_trip_writes_a_report_from_the_rendered_page_columns(self):
        responses = fill(self.plan, self.plan / "responses", condition_times())
        report = self.plan / "report.md"
        run(["analyse", "--responses", str(responses), "--out", str(report)])
        text = report.read_text(encoding="utf-8")
        self.assertIn("# Session identity C5 — recognition pilot report", text)
        self.assertIn("| recognition |", text)
        self.assertIn("| pass |", text)


if __name__ == "__main__":
    unittest.main()
