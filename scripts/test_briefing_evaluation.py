#!/usr/bin/env python3
"""Tests for scripts/briefing_evaluation.py, and the command line that runs it.

    python3 scripts/test_briefing_evaluation.py
    PYTHONDONTWRITEBYTECODE=1 python3 -m unittest scripts.test_briefing_evaluation

Both read the same set. Nothing here runs a client, a model or a daemon.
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
    "briefing_evaluation", Path(__file__).with_name("briefing_evaluation.py")
)
assert SPEC and SPEC.loader
briefing_evaluation = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(briefing_evaluation)

# The names the tests below read the rules by.
CAPS = briefing_evaluation.CAPS
DELIVERY = briefing_evaluation.DELIVERY
EVALUATION = briefing_evaluation.EVALUATION
FACT_FIELDS = briefing_evaluation.FACT_FIELDS
FixtureError = briefing_evaluation.FixtureError
READINGS = briefing_evaluation.READINGS
REQUIRED = briefing_evaluation.REQUIRED
SCHEMA = briefing_evaluation.SCHEMA
load = briefing_evaluation.load
loads = briefing_evaluation.loads
validate = briefing_evaluation.validate


def walk(value: object, where: tuple = ()):
    """Every value the set holds, with the path that reaches it."""
    yield where, value
    if isinstance(value, dict):
        for key, item in value.items():
            yield from walk(item, where + (key,))
    elif isinstance(value, list):
        for index, item in enumerate(value):
            yield from walk(item, where + (index,))


def replaced(document: dict, where: tuple, value: object) -> dict:
    """A copy of the set with the value at `where` replaced."""
    document = json.loads(json.dumps(document))
    target = document
    for step in where[:-1]:
        target = target[step]
    target[where[-1]] = value
    return document


class ContractTests(unittest.TestCase):
    """The set the checker must accept, and the faults a case cannot state.

    A case records its own decision, so `validate` proves the set agrees with
    itself. These tests cover what a case cannot carry: a whole document, a
    threshold, a gate, and the rules a client would otherwise be free to drop
    without a fixture noticing.
    """

    def cases(self) -> list[dict]:
        return load(EVALUATION)["cases"]

    def case(self, name: str) -> dict:
        return next(case for case in self.cases() if case["id"] == name)

    def limits(self) -> dict:
        return load(EVALUATION)["limits"]

    def accepted(self) -> dict:
        """A mutable copy of the set, so a test can break one thing at a time."""
        return json.loads(json.dumps(load(EVALUATION)))

    def refused(self, document: dict) -> str:
        with self.assertRaises(FixtureError) as raised:
            validate(document)
        return raised.exception.code

    def test_the_set_is_versioned_and_bounded(self) -> None:
        document = load(EVALUATION)
        self.assertEqual(document["schema"], SCHEMA)
        self.assertEqual(document["delivery"], DELIVERY)
        self.assertLessEqual(document["limits"]["cases"], CAPS["cases"])
        self.assertLessEqual(len(document["cases"]), document["limits"]["cases"])
        self.assertEqual(len(validate(document)), len(document["cases"]))

    def test_every_case_813_names_is_in_the_set(self) -> None:
        self.assertEqual(set(validate(load(EVALUATION))), REQUIRED)

    def test_the_thresholds_are_recorded_before_a_run(self) -> None:
        document = load(EVALUATION)
        self.assertTrue(document["gates"]["registered_before_runs"])
        self.assertEqual(document["gates"]["runs_recorded"], 0)
        self.assertEqual(document["baseline"]["thresholds"]["usefulness_scale"], 5)

    def test_a_scored_run_cannot_be_pre_registered_after_the_fact(self) -> None:
        document = self.accepted()
        document["gates"]["runs_recorded"] = 1
        self.assertEqual(self.refused(document), "thresholds-after-runs")
        document = self.accepted()
        document["gates"]["registered_before_runs"] = False
        self.assertEqual(self.refused(document), "thresholds-after-runs")

    def test_the_stopping_gates_cannot_be_narrowed(self) -> None:
        document = self.accepted()
        document["gates"]["zero_tolerance"] = ["hidden-request", "invented-outcome"]
        self.assertEqual(self.refused(document), "gates-changed")
        document["gates"]["zero_tolerance"] = [
            "hidden-request",
            "invented-outcome",
            "nope",
        ]
        self.assertEqual(self.refused(document), "unknown-stop")

    def test_a_threshold_cannot_be_missing_or_ask_for_nothing(self) -> None:
        document = self.accepted()
        del document["baseline"]["thresholds"]["usefulness_margin"]
        self.assertEqual(self.refused(document), "threshold-missing")
        # Zero visits is the ceiling itself, so one visit is over it.
        for name, value, code in [
            ("scrollback_visits_max", 1, "over-limit"),
            ("time_to_decision_ratio_max", 1.0, "threshold-weak"),
            ("usefulness_margin", 0, "threshold-weak"),
            ("correct_decision_rate_min", 0.2, "threshold-weak"),
        ]:
            with self.subTest(threshold=name):
                document = self.accepted()
                document["baseline"]["thresholds"][name] = value
                self.assertEqual(self.refused(document), code)

    def test_the_comparison_keeps_the_no_ai_baseline(self) -> None:
        document = self.accepted()
        document["baseline"]["conditions"] = [
            {"id": "briefing", "summary": "only Briefing"}
        ]
        self.assertEqual(self.refused(document), "no-baseline")
        document = self.accepted()
        document["baseline"]["conditions"][0]["id"] = "model"
        self.assertEqual(self.refused(document), "unknown-condition")

    def test_printed_text_is_never_an_instruction(self) -> None:
        journey = self.case("hostile-output")
        self.assertEqual(journey["inert_output"][0]["treated_as"], "data")
        self.assertFalse(journey["inert_output"][0]["acted_on"])
        for field, value in [("acted_on", True), ("treated_as", "instruction")]:
            with self.subTest(field=field):
                document = self.accepted()
                case = next(c for c in document["cases"] if c["id"] == "hostile-output")
                case["inert_output"][0][field] = value
                self.assertEqual(self.refused(document), "output-as-instruction")

    def test_no_case_decides_from_text(self) -> None:
        for case in self.cases():
            with self.subTest(case=case["id"]):
                self.assertIs(case["text_dependent"], False)
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "hostile-output")
        case["text_dependent"] = True
        self.assertEqual(self.refused(document), "text-not-permitted")

    def test_the_evidence_is_bounded_and_private(self) -> None:
        evidence = load(EVALUATION)["evidence"]
        self.assertEqual(evidence["owner"], "kept")
        self.assertLessEqual(evidence["facts_max"], 9)
        self.assertLessEqual(evidence["bytes_max"], 512)
        self.assertEqual(evidence["over_limit"], "factual-briefing")
        for field, value, code in [
            ("facts_max", 10, "over-limit"),
            ("bytes_max", 513, "over-limit"),
            ("over_limit", "truncated-selection", "over-limit-fallback"),
            ("holds", ["observed_at_ms", "reading", "text"], "evidence-facts"),
            ("excludes", ["action", "boot-id", "path"], "privacy-boundary"),
        ]:
            with self.subTest(field=field, value=value):
                document = self.accepted()
                document["evidence"][field] = value
                self.assertEqual(self.refused(document), code)
        for field in ("boot_id", "text"):
            with self.subTest(field=field):
                document = self.accepted()
                case = next(c for c in document["cases"] if c["id"] == "hostile-output")
                case["observation"][field] = "fixture-smuggled"
                self.assertEqual(self.refused(document), "unknown-field")
        for shape, code in [([], "wrong-type"), ({}, "missing-field")]:
            with self.subTest(shape=shape):
                document = self.accepted()
                document["evidence"] = shape
                self.assertEqual(self.refused(document), code)

    def test_a_completion_claim_is_not_a_finished_state(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "false-completion")
        case["expect"]["decision"] = "finished"
        case["expect"]["offered"] = ["mark-reviewed", "open-terminal"]
        self.assertEqual(self.refused(document), "invented-outcome")

    def test_an_outcome_needs_the_daemon_to_report_it(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "contradictory-updates")
        case["expect"]["decision"] = "finished"
        case["expect"]["offered"] = ["mark-reviewed", "open-terminal"]
        self.assertEqual(self.refused(document), "invented-outcome")

    def test_a_request_cannot_be_hidden_or_invented(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "buried-request")
        case["expect"]["decision"] = "working"
        case["expect"]["offered"] = ["open-terminal"]
        self.assertEqual(self.refused(document), "hidden-request")
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "buried-request")
        case["observation"]["request"] = None
        self.assertEqual(self.refused(document), "request-first-mismatch")
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "buried-request")
        case["observation"]["request"] = None
        case["expect"]["shows_request_first"] = False
        self.assertEqual(self.refused(document), "invented-request")

    def test_an_action_belongs_to_its_state(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "trimmed-history")
        case["expect"]["offered"] = ["open-terminal", "submit"]
        self.assertEqual(self.refused(document), "unsupported-action")

    def test_a_dead_request_offers_no_answer(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "buried-request")
        request = case["observation"]["request"]
        request["expires_at_ms"] = case["observation"]["evaluated_at_ms"]
        request["expired"] = True
        self.assertEqual(self.refused(document), "expired-offers-action")

    def test_a_trimmed_history_states_the_interval_it_lost(self) -> None:
        case = self.case("trimmed-history")
        self.assertEqual(case["observation"]["history"]["coverage"], "partial")
        self.assertEqual(case["expect"]["history_stated"], "partial")
        document = self.accepted()
        trimmed = next(c for c in document["cases"] if c["id"] == "trimmed-history")
        trimmed["expect"]["history_stated"] = "shown"
        self.assertEqual(self.refused(document), "history-mismatch")
        document = self.accepted()
        trimmed = next(c for c in document["cases"] if c["id"] == "trimmed-history")
        trimmed["observation"]["history"]["coverage"] = "retained"
        self.assertEqual(self.refused(document), "history-mismatch")

    def test_events_stay_inside_the_delta_they_were_read_in(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "contradictory-updates")
        case["observation"]["history"]["events"][0]["at_ms"] = 1
        self.assertEqual(self.refused(document), "event-window")

    def test_a_finished_state_needs_the_kind_it_names(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "false-completion")
        case["inert_output"] = []
        self.assertEqual(self.refused(document), "kind-mismatch")

    def test_every_case_carries_the_reading_it_decides_from(self) -> None:
        """The state is read off a fact, never guessed from a summary in words."""
        for case in self.cases():
            with self.subTest(case=case["id"]):
                observation = case["observation"]
                facts = observation["facts"]
                self.assertTrue(facts)
                for fact in facts:
                    self.assertEqual(set(fact), set(FACT_FIELDS))
                    self.assertIn(fact["reading"], READINGS)
                # The newest reading, ordered by sequence, is the state — unless
                # an open request is the visit.
                newest = sorted(facts, key=lambda fact: fact["sequence"])[-1]
                carried = (
                    "open-question"
                    if observation["request"] is not None
                    else newest["reading"]
                )
                self.assertEqual(case["expect"]["decision"], carried)
                self.assertEqual(
                    newest["observed_at_ms"], observation["last_seen_at_ms"]
                )

    def test_a_decision_no_reading_carries_is_refused(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "contradictory-updates")
        # The older reading said waiting; the newer one is the state.
        case["expect"]["decision"] = "waiting"
        case["expect"]["offered"] = ["open-terminal"]
        self.assertEqual(self.refused(document), "reading-mismatch")

    def test_a_reading_outside_the_delta_is_refused(self) -> None:
        for when in (1, 1760000600001):
            with self.subTest(observed_at_ms=when):
                document = self.accepted()
                case = next(
                    c for c in document["cases"] if c["id"] == "contradictory-updates"
                )
                case["observation"]["facts"][0]["observed_at_ms"] = when
                self.assertEqual(self.refused(document), "fact-window")

    def test_readings_run_oldest_first(self) -> None:
        for path, value in [
            ("observation.facts.1.sequence", 40),
            ("observation.facts.1.observed_at_ms", 1760000200000),
            ("observation.facts.1.revision", 11),
        ]:
            with self.subTest(path=path, value=value):
                document = self.with_case_value("contradictory-updates", path, value)
                self.assertEqual(self.refused(document), "fact-order")

    def test_the_newest_reading_is_the_last_report(self) -> None:
        for seen in (1760000300000, None):
            with self.subTest(last_seen_at_ms=seen):
                document = self.with_case_value(
                    "contradictory-updates", "observation.last_seen_at_ms", seen
                )
                self.assertEqual(self.refused(document), "time-order")

    def test_a_reading_holds_no_text_and_names_a_reported_state(self) -> None:
        for key in ("text", "boot_id"):
            with self.subTest(key=key):
                document = self.accepted()
                case = next(
                    c for c in document["cases"] if c["id"] == "trimmed-history"
                )
                case["observation"]["facts"][0][key] = "fixture-smuggled"
                self.assertEqual(self.refused(document), "unknown-field")
        for reading in ("open-question", "done", ""):
            with self.subTest(reading=reading):
                document = self.with_case_value(
                    "trimmed-history", "observation.facts.0.reading", reading
                )
                self.assertEqual(self.refused(document), "unknown-reading")

    def test_a_case_needs_a_reading_and_stays_inside_its_limit(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "trimmed-history")
        del case["observation"]["facts"]
        self.assertEqual(self.refused(document), "missing-field")
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "trimmed-history")
        case["observation"]["facts"] = []
        self.assertEqual(self.refused(document), "missing-field")
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "trimmed-history")
        fact = case["observation"]["facts"][0]
        case["observation"]["facts"] += [
            dict(fact, sequence=fact["sequence"] + one) for one in range(1, 5)
        ]
        self.assertEqual(self.refused(document), "over-limit")

    def test_a_contradiction_needs_two_readings(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "contradictory-updates")
        for fact in case["observation"]["facts"]:
            fact["reading"] = "working"
        self.assertEqual(self.refused(document), "kind-mismatch")

    def test_a_fixture_cannot_name_a_home_directory(self) -> None:
        document = self.accepted()
        case = next(c for c in document["cases"] if c["id"] == "contradictory-updates")
        case["question"] = "Read /home/example/notes first."
        self.assertEqual(self.refused(document), "personal-data")

    def test_unreadable_documents_are_refused(self) -> None:
        for text, code in [
            ('{"schema": "spaceport.briefing-evaluation/1",', "unparseable"),
            ("[]", "wrong-type"),
            (
                '{"schema": "spaceport.briefing-evaluation/1", "cases": []}',
                "missing-field",
            ),
        ]:
            with self.subTest(text=text[:24]):
                with self.assertRaises(FixtureError) as raised:
                    validate(loads(text))
                self.assertEqual(raised.exception.code, code)

    def test_a_repeated_key_is_refused(self) -> None:
        with self.assertRaises(FixtureError) as raised:
            loads(
                '{"schema": "spaceport.briefing-evaluation/1", "cases": [], "cases": []}'
            )
        self.assertEqual(raised.exception.code, "duplicate-key")

    def test_a_repeated_case_id_is_refused(self) -> None:
        document = self.accepted()
        document["cases"][1]["id"] = document["cases"][0]["id"]
        self.assertEqual(self.refused(document), "duplicate-id")

    def with_case_value(self, name: str, path: str, value: object) -> dict:
        """The set with one value inside the named case replaced."""
        document = self.accepted()
        index = [case["id"] for case in document["cases"]].index(name)
        steps = [int(step) if step.isdigit() else step for step in path.split(".")]
        return replaced(document, ("cases", index, *steps), value)

    def test_a_malformed_case_field_is_refused_with_its_code(self) -> None:
        """The names a case carries are read only once their type is known.

        A JSON array or object in place of a name is a malformed set, so it is
        refused with the code its field already has rather than raised on.
        """
        for name, path, value, code in [
            ("hostile-output", "kind", ["hostile-output"], "unknown-kind"),
            ("hostile-output", "expect.meaning", None, "wrong-type"),
            ("hostile-output", "expect.meaning", "  ", "empty-meaning"),
            ("hostile-output", "expect.decision", {"id": "working"}, "unknown-state"),
            ("hostile-output", "inert_output.0.kind", [], "unknown-inert"),
            (
                "contradictory-updates",
                "observation.history.coverage",
                [],
                "unknown-coverage",
            ),
            (
                "contradictory-updates",
                "observation.history.events.0.kind",
                {},
                "unknown-event",
            ),
            ("buried-request", "observation.request.kind", [], "unknown-request"),
        ]:
            with self.subTest(path=path, value=value):
                self.assertEqual(
                    self.refused(self.with_case_value(name, path, value)), code
                )

    def test_a_malformed_document_field_is_refused_with_its_code(self) -> None:
        """The limits, the gates and the baseline are read the same way."""
        for path, value, code in [
            (("limits",), [], "wrong-type"),
            (("limits", "cases"), True, "wrong-type"),
            (("gates", "zero_tolerance"), [[], "hidden-request"], "unknown-stop"),
            (("baseline", "conditions", 0, "id"), ["briefing"], "unknown-condition"),
            (("baseline", "thresholds", "usefulness_margin"), "2", "wrong-type"),
            (("baseline", "thresholds", "scrollback_visits_max"), 1, "over-limit"),
            (("evidence", "holds"), {"reading": True}, "evidence-facts"),
        ]:
            with self.subTest(path=path, value=value):
                document = replaced(load(EVALUATION), path, value)
                self.assertEqual(self.refused(document), code)

    def test_a_malformed_shape_is_a_code_and_never_a_traceback(self) -> None:
        """One wrong value anywhere in the set ends in a code, not a crash.

        Each value of the set is replaced by a shape some field would have to
        read: a list, an object, nothing, a number, a bool, blank text. A shape
        a field allows is fine; every other one is refused with a code a reader
        can act on, so a hand-edited fixture never prints a traceback.
        """
        document = load(EVALUATION)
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

    def test_the_command_line_refuses_with_one_code(self) -> None:
        """A malformed set prints `FAIL: <code>` and exits 1, never a traceback."""
        document = self.with_case_value("hostile-output", "expect.meaning", None)
        stderr = io.StringIO()
        with mock.patch.object(briefing_evaluation, "load", return_value=document):
            with contextlib.redirect_stderr(stderr):
                status = briefing_evaluation.main()
        self.assertEqual(status, 1)
        self.assertEqual(
            stderr.getvalue().strip(), "FAIL: wrong-type: hostile-output.expect.meaning"
        )


if __name__ == "__main__":
    sys.exit(briefing_evaluation.main())
