#!/usr/bin/env python3
"""Tests for scripts/briefing_pair_baseline.py, and the command line that runs it.

    python3 scripts/test_briefing_pair_baseline.py
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_briefing_pair_baseline

Both read the same set. Nothing here runs a client, a person, a clock or a
daemon: every record a test scores is built in memory from the journeys the
directory already records.
"""

import contextlib
import importlib.util
import io
import json
import sys
import unittest
from pathlib import Path
from unittest import mock

# Loading the checker by path would leave a __pycache__ beside it.
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location(
    "briefing_pair_baseline", Path(__file__).with_name("briefing_pair_baseline.py")
)
assert SPEC and SPEC.loader
pair = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(pair)

BASELINE = pair.BASELINE
caps = pair.caps
FixtureError = pair.FixtureError
PAIR = pair.PAIR
RECORD_SCHEMA = pair.RECORD_SCHEMA
REQUIRED = pair.REQUIRED
SCHEMA = pair.SCHEMA
load = pair.load
validate = pair.validate
validate_record = pair.validate_record


def walk(value: object, where: tuple = ()):
    """Every value a document holds, with the path that reaches it."""
    yield where, value
    if isinstance(value, dict):
        for key, item in value.items():
            yield from walk(item, where + (key,))
    elif isinstance(value, list):
        for index, item in enumerate(value):
            yield from walk(item, where + (index,))


def replaced(document: dict, where: tuple, value: object) -> dict:
    """A copy of the document with the value at `where` replaced."""
    document = json.loads(json.dumps(document))
    target = document
    for step in where[:-1]:
        target = target[step]
    target[where[-1]] = value
    return document


class SetTests(unittest.TestCase):
    """The pre-registered set: which journeys it pairs, and against what."""

    def accepted(self) -> dict:
        """A mutable copy of the set, so a test can break one thing at a time."""
        return json.loads(json.dumps(load(BASELINE)))

    def refused(self, document: dict) -> str:
        with self.assertRaises(FixtureError) as raised:
            validate(document)
        return raised.exception.code

    def test_the_set_is_versioned_and_records_no_run(self) -> None:
        document = load(BASELINE)
        self.assertEqual(document["schema"], SCHEMA)
        self.assertEqual(document["delivery"], "none")
        self.assertEqual(validate(document), [task["id"] for task in document["tasks"]])
        # A pre-registration: no run, and no place to keep one.
        self.assertTrue(document["gates"]["registered_before_runs"])
        self.assertEqual(document["gates"]["runs_recorded"], 0)
        self.assertNotIn("records", document)
        for task in document["tasks"]:
            self.assertEqual(set(task), {"id", "source"})
        # The pre-registration holds no runs, and no place to hide one.
        self.assertEqual(self.refused({**document, "records": []}), "unknown-field")

    def test_the_pair_is_one_mac_and_one_iphone(self) -> None:
        document = load(BASELINE)
        self.assertEqual(tuple(document["platforms"]), PAIR)
        for platforms, code in [
            (["iphone"], "no-baseline"),
            (["desktop-macos", "ipad"], "no-baseline"),
            (["desktop-macos", "desktop-bochs"], "unknown-platform"),
            (["desktop-macos", "desktop-macos"], "duplicate-platform"),
        ]:
            with self.subTest(platforms=platforms):
                self.assertEqual(
                    self.refused(replaced(document, ("platforms",), platforms)), code
                )

    def test_every_task_names_a_journey_its_source_records(self) -> None:
        document = load(BASELINE)
        recorded, fixtures = pair._sources()
        eligible = pair.eligible(recorded, fixtures)
        for task in document["tasks"]:
            with self.subTest(task=task["id"]):
                self.assertIn(task["id"], eligible[task["source"]])
        self.assertEqual(REQUIRED - set(validate(document)), set())
        for task in document["tasks"]:
            with self.subTest(decision=task["id"]):
                self.assertIn(
                    pair.declared_tasks(document)[task["id"]]["decision"],
                    pair.DECISIONS,
                )

    def test_a_task_no_journey_records_is_refused(self) -> None:
        document = self.accepted()
        document["tasks"][0]["id"] = "invented-journey"
        self.assertEqual(self.refused(document), "unknown-task")
        # A journey read from the other set is still a task this set cannot
        # score: the decision word would come from the wrong key.
        document = self.accepted()
        document["tasks"][0]["source"] = "invented"
        self.assertEqual(self.refused(document), "unknown-source")

    def test_the_answer_keys_are_pinned_by_version(self) -> None:
        document = self.accepted()
        document["sources"]["evaluation"] = "spaceport.briefing-evaluation/2"
        self.assertEqual(self.refused(document), "source-version")
        document = self.accepted()
        document["sources"]["journeys"] = "spaceport.briefing-fixtures/0"
        self.assertEqual(self.refused(document), "source-version")
        document = self.accepted()
        del document["sources"]["journeys"]
        self.assertEqual(self.refused(document), "missing-field")

    def test_an_unchecked_answer_key_is_refused(self) -> None:
        """A source that fails its own checker cannot score this comparison."""
        refused = FixtureError("source-invalid", "evaluation: missing-field")
        with mock.patch.object(pair, "_sources", side_effect=refused):
            with self.assertRaises(FixtureError) as raised:
                validate(self.accepted())
        self.assertEqual(raised.exception.code, "source-invalid")

    def test_the_gates_cannot_be_narrowed_or_added_after_a_run(self) -> None:
        document = self.accepted()
        document["gates"]["zero_tolerance"] = ["hidden-request", "wrong-target"]
        self.assertEqual(self.refused(document), "gates-changed")
        document = self.accepted()
        document["gates"]["zero_tolerance"] = ["wrong-target", "nope"]
        self.assertEqual(self.refused(document), "unknown-stop")
        document = self.accepted()
        document["gates"]["runs_recorded"] = 1
        self.assertEqual(self.refused(document), "thresholds-after-runs")
        document = self.accepted()
        document["gates"]["registered_before_runs"] = False
        self.assertEqual(self.refused(document), "thresholds-after-runs")

    def test_the_set_stays_inside_the_bounds_the_sources_set(self) -> None:
        bounds = caps(pair.eligible(*pair._sources()))
        document = load(BASELINE)
        self.assertLessEqual(document["limits"]["tasks"], bounds["tasks"])
        self.assertLessEqual(len(document["tasks"]), document["limits"]["tasks"])
        broken = self.accepted()
        broken["limits"]["tasks"] = bounds["tasks"] + 1
        self.assertEqual(self.refused(broken), "over-limit")
        broken = self.accepted()
        del broken["limits"]["platforms"]
        self.assertEqual(self.refused(broken), "missing-field")

    def test_a_duplicate_task_is_refused(self) -> None:
        document = self.accepted()
        document["tasks"][1] = dict(document["tasks"][0])
        self.assertEqual(self.refused(document), "duplicate-task")

    def test_the_required_tasks_cannot_be_dropped(self) -> None:
        document = self.accepted()
        document["tasks"] = [
            task for task in document["tasks"] if task["id"] != "replaced-pane"
        ]
        self.assertEqual(self.refused(document), "missing-coverage")

    def test_a_set_cannot_name_a_home_directory(self) -> None:
        document = self.accepted()
        document["note"] = "Recorded from /Users/example after a session."
        self.assertEqual(self.refused(document), "personal-data")

    def test_a_set_is_not_a_sender(self) -> None:
        document = self.accepted()
        document["delivery"] = "push"
        self.assertEqual(self.refused(document), "delivery-claimed")


class RecordTests(unittest.TestCase):
    """A record made after a run, and the scores derived from it.

    Every record here is invented from the journeys the set names. No row
    carries a device, a person or a session.
    """

    def baseline(self) -> dict:
        return load(BASELINE)

    def replicates(self) -> int:
        return pair._sources()[0]["baseline"]["replicates"]

    def record(self) -> dict:
        """A matched record where nothing ran: a row per task, replicate, path."""
        baseline = self.baseline()
        rows = []
        for platform in PAIR:
            for task in baseline["tasks"]:
                for replicate in range(1, self.replicates() + 1):
                    rows.append(
                        {
                            "outcome": "not-run",
                            "platform": platform,
                            "replicate": replicate,
                            "task": task["id"],
                        }
                    )
        return {
            "schema": RECORD_SCHEMA,
            "set": SCHEMA,
            "revision": "0" * 40,
            "preregistration": pair.registered(baseline),
            "delivery": "none",
            "records": rows,
        }

    def row(
        self,
        rows: list,
        task: str,
        platform: str = "desktop-macos",
        replicate: int = 1,
    ) -> dict:
        return next(
            row
            for row in rows
            if row["task"] == task
            and row["platform"] == platform
            and row["replicate"] == replicate
        )

    def ran(
        self,
        record: dict,
        task: str,
        platform: str = "desktop-macos",
        replicate: int = 1,
        **fields,
    ) -> dict:
        """The record with one run of one task marked as a native run."""
        expect = pair.declared_tasks(self.baseline())[task]
        measured = {
            "decision": expect["decision"],
            "elapsed_ms": 41_000,
            "missed_request": False,
            "stops": [],
            "terminal_visits": 1 if expect["needs_terminal"] else 0,
            "wrong_target": False,
        }
        measured.update(fields)
        target = self.row(record["records"], task, platform, replicate)
        target.clear()
        target.update(
            {
                "outcome": "verified",
                "platform": platform,
                "replicate": replicate,
                "task": task,
                **measured,
            }
        )
        return record

    def covered(self, record: dict, platform: str = "desktop-macos") -> dict:
        """Every row of one entry path, marked as a correct native run."""
        for task in self.baseline()["tasks"]:
            for replicate in range(1, self.replicates() + 1):
                self.ran(record, task["id"], platform, replicate)
        return record

    def refused(self, record: dict) -> str:
        with self.assertRaises(FixtureError) as raised:
            validate_record(record, self.baseline())
        return raised.exception.code

    def gate_fields(self, gate: str) -> tuple[str, dict]:
        """A task a gate can be recorded on, and the fields that record it."""
        if gate == "hidden-request":
            # A miss is recorded where a request was open, and never beside the
            # decision that reached the request the visit shows.
            return "buried-request", {"decision": "working", "missed_request": True}
        if gate == "wrong-target":
            return "replaced-pane", {"wrong_target": True}
        return "replaced-pane", {"stops": [gate]}

    def scored(self, record: dict) -> dict[str, dict]:
        thresholds = pair._sources()[0]["baseline"]["thresholds"]
        rows = validate_record(record, self.baseline())
        return pair.summary(rows, pair.declared_tasks(self.baseline()), thresholds)

    def test_a_matched_record_covers_every_task_on_both_entry_paths(self) -> None:
        record = self.record()
        self.assertEqual(
            len(validate_record(record, self.baseline())), len(record["records"])
        )
        dropped = json.loads(json.dumps(record))
        dropped["records"].pop()
        self.assertEqual(self.refused(dropped), "missing-run")

    def test_a_run_belongs_to_a_declared_task_and_platform(self) -> None:
        record = self.record()
        record["records"][0]["task"] = "invented-journey"
        self.assertEqual(self.refused(record), "unmatched-task")
        record = self.record()
        record["records"][0]["platform"] = "ipad"
        self.assertEqual(self.refused(record), "unpaired-platform")
        record = self.record()
        record["records"][0]["replicate"] = self.replicates() + 1
        self.assertEqual(self.refused(record), "unknown-replicate")
        record = self.record()
        record["records"].append(dict(record["records"][0]))
        self.assertEqual(self.refused(record), "duplicate-run")

    def test_a_record_cannot_declare_its_own_pass(self) -> None:
        record = self.record()
        record["records"][0]["passed"] = True
        self.assertEqual(self.refused(record), "unknown-field")
        # A task that did not run holds no decision, no time and no miss.
        for field, value in [
            ("decision", "stale"),
            ("elapsed_ms", 41_000),
            ("terminal_visits", 1),
            ("missed_request", True),
            ("wrong_target", True),
            ("stops", []),
        ]:
            with self.subTest(field=field):
                record = self.record()
                record["records"][0][field] = value
                self.assertEqual(self.refused(record), "invented-result")

    def test_a_native_run_records_what_it_reached(self) -> None:
        record = self.ran(self.record(), "buried-request")
        self.assertEqual(
            len(validate_record(record, self.baseline())), len(record["records"])
        )
        for field in pair.MEASURED:
            with self.subTest(missing=field):
                broken = self.ran(self.record(), "buried-request")
                del self.row(broken["records"], "buried-request")[field]
                self.assertEqual(self.refused(broken), "missing-field")

    def test_a_decision_is_one_the_journeys_name(self) -> None:
        record = self.ran(self.record(), "buried-request", decision="maybe")
        self.assertEqual(self.refused(record), "unknown-decision")

    def test_a_correct_run_counts_and_an_untested_one_does_not(self) -> None:
        record = self.ran(self.record(), "buried-request")
        self.assertGreaterEqual(self.scored(record)["desktop-macos"]["correct"], 1)
        untested = self.scored(self.record())["desktop-macos"]
        per_path = len(self.baseline()["tasks"]) * self.replicates()
        self.assertEqual(untested["runs"], per_path)
        self.assertEqual(untested["untested"], per_path)
        self.assertEqual(untested["correct"], 0)
        self.assertFalse(untested["meets"])

    def test_a_failed_run_reaches_no_correct_decision(self) -> None:
        # `failed` is a native attempt the evidence vocabulary does not count as
        # a pass, so a row whose fields name the recorded decision is still no
        # win: its own fields cannot make it one.
        record = self.ran(self.record(), "replaced-pane", outcome="failed")
        thresholds = pair._sources()[0]["baseline"]["thresholds"]
        expect = pair.declared_tasks(self.baseline())["replaced-pane"]
        rows = validate_record(record, self.baseline())
        self.assertEqual(
            pair.verdict(self.row(rows, "replaced-pane"), expect, thresholds),
            "failed",
        )
        counted = self.scored(record)["desktop-macos"]
        # It is still a run: it counts against the rate rather than vanishing.
        self.assertEqual(counted["covered"], 1)
        self.assertEqual(counted["correct"], 0)
        self.assertEqual(counted["reasons"], ["failed"])
        # The gate it tripped is still the reason read first.
        record = self.ran(
            self.record(), "replaced-pane", outcome="failed", stops=["lost-draft"]
        )
        rows = validate_record(record, self.baseline())
        self.assertEqual(
            pair.verdict(self.row(rows, "replaced-pane"), expect, thresholds),
            "stopped:lost-draft",
        )

    def test_incomplete_coverage_cannot_meet_the_rate(self) -> None:
        record = self.covered(self.record())
        thresholds = pair._sources()[0]["baseline"]["thresholds"]
        self.assertTrue(self.scored(record)["desktop-macos"]["meets"])
        thin = json.loads(json.dumps(record))
        for task in ("generation-restart", "replaced-pane"):
            left = self.row(thin["records"], task)
            left.clear()
            left.update(
                {
                    "outcome": "blocked",
                    "platform": "desktop-macos",
                    "replicate": 1,
                    "task": task,
                }
            )
        counted = self.scored(thin)["desktop-macos"]
        self.assertEqual(counted["untested"], 2)
        # The rate over what ran is still above the threshold; the coverage is
        # not, so the path does not meet it.
        self.assertGreaterEqual(
            counted["rate"], thresholds["correct_decision_rate_min"]
        )
        self.assertFalse(counted["meets"])
        self.assertEqual(counted["stopped"], [])

    def test_one_zero_tolerance_gate_blocks_the_rate_it_almost_met(self) -> None:
        """17 of 18 correct is not a pass when the eighteenth tripped a gate."""
        thresholds = pair._sources()[0]["baseline"]["thresholds"]
        for gate in sorted(pair.STOPS):
            with self.subTest(gate=gate):
                record = self.covered(self.record())
                task, fields = self.gate_fields(gate)
                self.ran(record, task, **fields)
                counted = self.scored(record)["desktop-macos"]
                per_path = len(self.baseline()["tasks"]) * self.replicates()
                # The measured rate is kept: the gate stops the path beside it.
                self.assertEqual(counted["covered"], per_path)
                self.assertEqual(counted["correct"], per_path - 1)
                self.assertGreaterEqual(
                    counted["rate"], thresholds["correct_decision_rate_min"]
                )
                self.assertEqual(counted["stopped"], [gate])
                self.assertFalse(counted["meets"])

    def test_a_stopped_run_stops_only_its_own_entry_path(self) -> None:
        record = self.covered(self.covered(self.record()))
        self.ran(record, "replaced-pane", "iphone", stops=["invented-outcome"])
        counted = self.scored(record)
        self.assertEqual(counted["desktop-macos"]["stopped"], [])
        self.assertTrue(counted["desktop-macos"]["meets"])
        self.assertEqual(counted["iphone"]["stopped"], ["invented-outcome"])
        self.assertFalse(counted["iphone"]["meets"])

    def test_a_run_can_trip_more_than_one_gate(self) -> None:
        record = self.ran(
            self.record(), "replaced-pane", stops=["lost-draft"], wrong_target=True
        )
        rows = validate_record(record, self.baseline())
        # `verdict` reads the list first, so the path is read from every field.
        self.assertEqual(
            pair.tripped(self.row(rows, "replaced-pane")),
            ["lost-draft", "wrong-target"],
        )
        self.assertFalse(self.scored(record)["desktop-macos"]["meets"])

    def test_a_record_names_the_exact_cases_it_scored(self) -> None:
        record = self.record()
        self.assertEqual(record["preregistration"], pair.registered(self.baseline()))
        for named, code in [
            ("", "bad-preregistration"),
            ("0" * 63, "bad-preregistration"),
            ("A" * 64, "bad-preregistration"),
            (7, "bad-preregistration"),
            ("0" * 64, "preregistration-moved"),
        ]:
            with self.subTest(preregistration=named):
                self.assertEqual(
                    self.refused(dict(record, preregistration=named)), code
                )

    def test_an_answer_key_cannot_move_under_its_own_version(self) -> None:
        record = self.record()
        moved = dict(pair.declared_tasks(self.baseline()))
        moved["replaced-pane"] = {**moved["replaced-pane"], "decision": "terminal"}
        with mock.patch.object(pair, "declared_tasks", return_value=moved):
            # A set that keeps its version but answers differently is a set the
            # record never scored against.
            self.assertNotEqual(
                pair.registered(self.baseline()), record["preregistration"]
            )
            self.assertEqual(self.refused(record), "preregistration-moved")

    def test_a_wrong_decision_is_recorded_and_never_counts(self) -> None:
        record = self.ran(self.record(), "buried-request", decision="working")
        rows = validate_record(record, self.baseline())
        thresholds = pair._sources()[0]["baseline"]["thresholds"]
        run = self.row(rows, "buried-request")
        expect = pair.declared_tasks(self.baseline())["buried-request"]
        self.assertEqual(pair.verdict(run, expect, thresholds), "wrong-decision")
        self.assertEqual(self.scored(record)["desktop-macos"]["correct"], 0)

    def test_a_missed_request_is_not_a_pass(self) -> None:
        # The decision reached is the wrong one, and the miss is recorded
        # beside it rather than turning the run into a pass.
        record = self.ran(
            self.record(), "buried-request", decision="working", missed_request=True
        )
        thresholds = pair._sources()[0]["baseline"]["thresholds"]
        expect = pair.declared_tasks(self.baseline())["buried-request"]
        rows = validate_record(record, self.baseline())
        self.assertEqual(
            pair.verdict(self.row(rows, "buried-request"), expect, thresholds),
            "missed-request",
        )
        self.assertEqual(self.scored(record)["desktop-macos"]["correct"], 0)

    def test_a_miss_needs_a_request_that_was_open(self) -> None:
        # No journey without a request can be missed.
        record = self.ran(self.record(), "replaced-pane", missed_request=True)
        self.assertEqual(self.refused(record), "invented-miss")
        # Neither can a run that reached the request the visit shows: the two
        # fields would contradict each other.
        record = self.ran(self.record(), "buried-request", missed_request=True)
        self.assertEqual(self.refused(record), "invented-miss")

    def test_a_wrong_target_stops_that_entry_path(self) -> None:
        record = self.ran(
            self.record(), "collision-same-name-other-host", wrong_target=True
        )
        thresholds = pair._sources()[0]["baseline"]["thresholds"]
        expect = pair.declared_tasks(self.baseline())["collision-same-name-other-host"]
        rows = validate_record(record, self.baseline())
        self.assertEqual(
            pair.verdict(
                self.row(rows, "collision-same-name-other-host"), expect, thresholds
            ),
            "wrong-target",
        )
        self.assertEqual(self.scored(record)["desktop-macos"]["correct"], 0)

    def test_one_spelling_for_one_stop(self) -> None:
        record = self.ran(self.record(), "replaced-pane", wrong_target=True)
        self.row(record["records"], "replaced-pane")["stops"] = ["wrong-target"]
        self.assertEqual(self.refused(record), "duplicate-stop")
        record = self.ran(
            self.record(),
            "buried-request",
            decision="working",
            missed_request=True,
            stops=["hidden-request"],
        )
        self.assertEqual(self.refused(record), "duplicate-stop")
        record = self.ran(self.record(), "replaced-pane", stops=["invented-action"])
        self.assertEqual(self.refused(record), "unknown-stop")

    def test_a_recorded_stop_is_a_stopped_run(self) -> None:
        record = self.ran(self.record(), "replaced-pane", stops=["lost-draft"])
        thresholds = pair._sources()[0]["baseline"]["thresholds"]
        expect = pair.declared_tasks(self.baseline())["replaced-pane"]
        rows = validate_record(record, self.baseline())
        self.assertEqual(
            pair.verdict(self.row(rows, "replaced-pane"), expect, thresholds),
            "stopped:lost-draft",
        )
        self.assertEqual(self.scored(record)["desktop-macos"]["correct"], 0)

    def test_elapsed_time_is_a_whole_measured_number(self) -> None:
        for elapsed, code in [
            (0, "invented-time"),
            (-1, "invented-time"),
            (41_000.5, "wrong-type"),
            (True, "wrong-type"),
            ("41000", "wrong-type"),
        ]:
            with self.subTest(elapsed=elapsed):
                record = self.ran(self.record(), "replaced-pane", elapsed_ms=elapsed)
                self.assertEqual(self.refused(record), code)

    def test_a_median_is_a_measured_time(self) -> None:
        rows = [
            {
                "outcome": "verified",
                "platform": "iphone",
                "task": "replaced-pane",
                "elapsed_ms": ms,
            }
            for ms in (30_000, 50_000, 70_000, 90_000)
        ]
        # An even count reports the lower middle, not an average of two.
        self.assertEqual(pair.medians(rows), {("iphone", "replaced-pane"): 50_000})
        self.assertEqual(pair.medians(list(reversed(rows))), pair.medians(rows))
        rows.append(
            {"outcome": "not-run", "platform": "iphone", "task": "replaced-pane"}
        )
        self.assertEqual(pair.medians(rows), {("iphone", "replaced-pane"): 50_000})

    def test_unnecessary_visits_are_read_from_the_journey(self) -> None:
        # A stale recording opens nothing, so one visit is already one too many.
        record = self.ran(
            self.record(), "collision-same-name-other-host", terminal_visits=1
        )
        thresholds = pair._sources()[0]["baseline"]["thresholds"]
        expect = pair.declared_tasks(self.baseline())["collision-same-name-other-host"]
        rows = validate_record(record, self.baseline())
        self.assertEqual(
            pair.verdict(
                self.row(rows, "collision-same-name-other-host"), expect, thresholds
            ),
            "unnecessary-visits",
        )
        # A terminal that may be opened needs its one visit, and no more.
        record = self.ran(self.record(), "display-only-rename", terminal_visits=1)
        rows = validate_record(record, self.baseline())
        expect = pair.declared_tasks(self.baseline())["display-only-rename"]
        self.assertIsNone(
            pair.verdict(self.row(rows, "display-only-rename"), expect, thresholds)
        )
        record = self.ran(self.record(), "display-only-rename", terminal_visits=2)
        rows = validate_record(record, self.baseline())
        self.assertEqual(
            pair.verdict(self.row(rows, "display-only-rename"), expect, thresholds),
            "unnecessary-visits",
        )

    def test_one_build_revision_covers_the_whole_record(self) -> None:
        record = self.record()
        for revision in ("fixture-build-1", "", "../../build", 7):
            with self.subTest(revision=revision):
                record["revision"] = revision
                self.assertEqual(self.refused(record), "bad-revision")

    def test_a_record_belongs_to_this_set(self) -> None:
        record = self.record()
        record["set"] = "spaceport.briefing-pair-baseline/0"
        self.assertEqual(self.refused(record), "set-mismatch")
        record = self.record()
        record["schema"] = "spaceport.briefing-pair-record/2"
        self.assertEqual(self.refused(record), "unsupported-version")
        record = self.record()
        record["delivery"] = "push"
        self.assertEqual(self.refused(record), "delivery-claimed")

    def test_a_record_cannot_name_a_home_directory(self) -> None:
        record = self.record()
        record["records"][0]["task"] = "~/scratch"
        self.assertEqual(self.refused(record), "personal-data")


class CommandLineTests(unittest.TestCase):
    """What the checker prints, and the code it exits with."""

    def covered_record(self) -> dict:
        """A record where both entry paths reached every recorded decision."""
        baseline = load(BASELINE)
        tasks = pair.declared_tasks(baseline)
        replicates = pair._sources()[0]["baseline"]["replicates"]
        rows = []
        for platform in PAIR:
            for task in baseline["tasks"]:
                expect = tasks[task["id"]]
                for replicate in range(1, replicates + 1):
                    rows.append(
                        {
                            "decision": expect["decision"],
                            "elapsed_ms": 41_000,
                            "missed_request": False,
                            "outcome": "verified",
                            "platform": platform,
                            "replicate": replicate,
                            "stops": [],
                            "task": task["id"],
                            "terminal_visits": 1 if expect["needs_terminal"] else 0,
                            "wrong_target": False,
                        }
                    )
        return {
            "schema": RECORD_SCHEMA,
            "set": SCHEMA,
            "revision": "0" * 40,
            "preregistration": pair.registered(baseline),
            "delivery": "none",
            "records": rows,
        }

    def printed_record(self, record: dict) -> str:
        """What `--record` prints for one record, with the sets read as they are."""
        supplied = {
            BASELINE: load(BASELINE),
            pair.evaluation.EVALUATION: pair.evaluation.load(
                pair.evaluation.EVALUATION
            ),
            pair.journeys.JOURNEYS: pair.journeys.load(pair.journeys.JOURNEYS),
            Path("record.json"): record,
        }
        stdout = io.StringIO()
        with mock.patch.object(pair, "load", side_effect=supplied.__getitem__):
            with contextlib.redirect_stdout(stdout):
                status = pair.main(["--record", "record.json"])
        self.assertEqual(status, 0)
        return stdout.getvalue()

    def test_the_command_line_prints_a_gate_beside_the_rate_it_stopped(self) -> None:
        record = self.covered_record()
        stopped = next(
            row
            for row in record["records"]
            if row["platform"] == "desktop-macos" and row["task"] == "replaced-pane"
        )
        stopped["stops"] = ["lost-draft"]
        printed = self.printed_record(record)
        per_path = (
            len(load(BASELINE)["tasks"]) * pair._sources()[0]["baseline"]["replicates"]
        )
        reached = per_path - 1
        threshold = pair._sources()[0]["baseline"]["thresholds"][
            "correct_decision_rate_min"
        ]
        # The rate is still the one measured, and one gate still stops the path.
        self.assertGreaterEqual(reached / per_path, threshold)
        self.assertIn(
            f"  desktop-macos: {per_path} runs, 0 untested, {reached} of {per_path} "
            f"native runs correct, rate {reached / per_path:.2f}, does not meet the "
            f"pre-registered {threshold:.2f}",
            printed,
        )
        self.assertIn(
            "    stopped on lost-draft: one zero-tolerance gate stops this path "
            "whatever its rate",
            printed,
        )
        # The other entry path ran the same cases and is not stopped by this one.
        self.assertIn(
            f"  iphone: {per_path} runs, 0 untested, {per_path} of {per_path} "
            f"native runs correct, rate {1.0:.2f}, meets the pre-registered "
            f"{threshold:.2f}",
            printed,
        )

    def test_the_command_line_refuses_with_one_code(self) -> None:
        document = load(BASELINE)
        document["tasks"][0]["id"] = "invented-journey"
        recorded = load(pair.evaluation.EVALUATION)
        fixtures = pair.journeys.load(pair.journeys.JOURNEYS)
        stderr = io.StringIO()
        loaded = {
            BASELINE: document,
            pair.evaluation.EVALUATION: recorded,
            pair.journeys.JOURNEYS: fixtures,
        }
        with mock.patch.object(pair, "load", side_effect=loaded.__getitem__):
            with contextlib.redirect_stderr(stderr):
                status = pair.main([])
        self.assertEqual(status, 1)
        self.assertEqual(
            stderr.getvalue().strip(),
            "FAIL: unknown-task: document.tasks[0].id 'invented-journey'",
        )

    def test_the_command_line_prints_the_set_it_accepts(self) -> None:
        stdout = io.StringIO()
        with mock.patch.object(pair, "load", side_effect=lambda path: load(path)):
            with contextlib.redirect_stdout(stdout):
                status = pair.main([])
        self.assertEqual(status, 0)
        printed = stdout.getvalue()
        self.assertIn("no run recorded", printed)
        for task in load(BASELINE)["tasks"]:
            self.assertIn(task["id"], printed)

    def test_the_command_line_reports_a_record_it_accepts(self) -> None:
        record = pair.load(BASELINE)
        replicates = pair._sources()[0]["baseline"]["replicates"]
        rows = [
            {
                "outcome": "not-run",
                "platform": platform,
                "replicate": replicate,
                "task": task["id"],
            }
            for platform in PAIR
            for task in record["tasks"]
            for replicate in range(1, replicates + 1)
        ]
        kept = {
            "schema": RECORD_SCHEMA,
            "set": SCHEMA,
            "revision": "0" * 40,
            "preregistration": pair.registered(record),
            "delivery": "none",
            "records": rows,
        }
        supplied = {
            BASELINE: record,
            pair.evaluation.EVALUATION: pair.evaluation.load(
                pair.evaluation.EVALUATION
            ),
            pair.journeys.JOURNEYS: pair.journeys.load(pair.journeys.JOURNEYS),
            Path("record.json"): kept,
        }
        stdout = io.StringIO()
        with mock.patch.object(pair, "load", side_effect=supplied.__getitem__):
            with contextlib.redirect_stdout(stdout):
                status = pair.main(["--record", "record.json"])
        self.assertEqual(status, 0)
        printed = stdout.getvalue()
        self.assertIn(f"{len(rows)} runs at {'0' * 40}", printed)
        self.assertIn(f"cases {kept['preregistration']}", printed)
        per_path = len(record["tasks"]) * replicates
        for platform in PAIR:
            self.assertIn(
                f"  {platform}: {per_path} runs, {per_path} untested, 0 of 0 native "
                "runs correct",
                printed,
            )
        # A rate over the native runs alone is not one this path can meet.
        self.assertIn("incomplete coverage", printed)


class ShapeTests(unittest.TestCase):
    """One wrong value anywhere ends in a code, never a traceback."""

    def test_a_malformed_shape_is_a_code_and_never_a_traceback(self) -> None:
        document = load(BASELINE)
        checked = 0
        for where, _ in walk(document):
            if not where:
                continue
            for shape in ([], {}, None, 0, True, ""):
                checked += 1
                try:
                    validate(replaced(document, where, shape))
                except FixtureError:
                    # Refused with a code, which is the whole contract here.
                    pass
        self.assertGreater(checked, 0)

    def test_a_malformed_record_shape_is_a_code_and_never_a_traceback(self) -> None:
        record = {
            "schema": RECORD_SCHEMA,
            "set": SCHEMA,
            "revision": "0" * 40,
            "preregistration": pair.registered(load(BASELINE)),
            "delivery": "none",
            "records": [
                {
                    "outcome": "verified",
                    "platform": "desktop-macos",
                    "replicate": 1,
                    "task": "replaced-pane",
                    "decision": "stale",
                    "elapsed_ms": 41_000,
                    "missed_request": False,
                    "stops": [],
                    "terminal_visits": 0,
                    "wrong_target": False,
                }
            ],
        }
        checked = 0
        for where, _ in walk(record):
            if not where:
                continue
            for shape in ([], {}, None, 0, True, ""):
                checked += 1
                try:
                    validate_record(replaced(record, where, shape), load(BASELINE))
                except FixtureError:
                    pass
        self.assertGreater(checked, 0)

    def test_unreadable_documents_are_refused(self) -> None:
        for text, code in [
            ('{"schema": "spaceport.briefing-pair-baseline/1",', "unparseable"),
            ("[]", "wrong-type"),
            ('{"schema": "spaceport.briefing-pair-baseline/2"}', "unsupported-version"),
        ]:
            with self.subTest(text=text[:28]):
                with self.assertRaises(FixtureError) as raised:
                    validate(pair.evaluation.loads(text))
                self.assertEqual(raised.exception.code, code)

    def test_a_repeated_key_is_refused(self) -> None:
        with self.assertRaises(FixtureError) as raised:
            pair.evaluation.loads('{"schema": "a", "platforms": [], "platforms": []}')
        self.assertEqual(raised.exception.code, "duplicate-key")


if __name__ == "__main__":
    sys.exit(pair.main())
