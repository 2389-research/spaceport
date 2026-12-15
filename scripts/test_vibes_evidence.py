"""Tests for scripts/vibes_evidence.py, all invented and read offline."""

import contextlib
import importlib.util
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

# Loading the checker by path would leave a __pycache__ beside it.
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location(
    "vibes_evidence", Path(__file__).with_name("vibes_evidence.py")
)
assert SPEC and SPEC.loader
vibes_evidence = importlib.util.module_from_spec(SPEC)
# Dataclasses look their module up by name.
sys.modules["vibes_evidence"] = vibes_evidence
SPEC.loader.exec_module(vibes_evidence)

REVISION = "033e1e30af83111dc8ff1b8b3619b68ccc8963dc"
CASES = ("blocked", "working")
PLATFORMS = vibes_evidence.PLATFORMS


def record(case: str, platform: str) -> dict:
    """One invented native run, complete until a test breaks it."""
    return {
        "build_revision": REVISION,
        "capture": f"https://artifacts.example.test/{case}-{platform}.png",
        "case": case,
        "device": "invented device",
        "input": "VoiceOver",
        "note": "invented, offline",
        "os": "invented os",
        "outcome": vibes_evidence.VERIFIED,
        "platform": platform,
    }


def runs() -> list[dict]:
    return [record(case, platform) for case in CASES for platform in PLATFORMS]


def document(records: list[dict] | None = None, **changes: object) -> dict:
    written = {
        "limits": {},
        "records": runs() if records is None else records,
        "revision": REVISION,
        "schema": vibes_evidence.SCHEMA,
    }
    written.update(changes)
    return written


class EvidenceTests(unittest.TestCase):
    def refused(self, written: dict, cases: tuple[str, ...] = CASES) -> str:
        with self.assertRaises(vibes_evidence.EvidenceError) as raised:
            vibes_evidence.validate(written, list(cases))
        return raised.exception.code

    def one(self, **changes: object) -> dict:
        """A document whose first record carries the change under test."""
        records = runs()
        first = records[0]
        records[0] = record(first["case"], first["platform"])
        records[0].update(changes)
        return document(records)


class NativeResultTests(EvidenceTests):
    def test_a_complete_run_is_a_native_result(self) -> None:
        rows = vibes_evidence.validate(document(), list(CASES))
        self.assertEqual(len(rows), len(CASES) * len(PLATFORMS))
        self.assertTrue(all(row.is_native_pass for row in rows))
        counts = vibes_evidence.summary(rows)
        self.assertEqual(counts[vibes_evidence.VERIFIED], len(rows))
        self.assertEqual(sum(counts.values()), len(rows))

    def test_only_a_verified_record_is_a_native_pass(self) -> None:
        honest = (
            vibes_evidence.SOURCE_ONLY,
            vibes_evidence.NOT_RUN,
            vibes_evidence.BLOCKED,
        )
        # Each of these keeps every proof field a run would carry, and still is
        # not a run: only the recorded outcome decides.
        records = runs()
        for written, outcome in zip(records, honest):
            written["outcome"] = outcome
        rows = vibes_evidence.validate(document(records), list(CASES))
        counts = vibes_evidence.summary(rows)
        self.assertEqual(len(rows) - len(honest), counts[vibes_evidence.VERIFIED])
        for outcome in honest:
            self.assertEqual(counts[outcome], 1)
        self.assertEqual(
            [row.is_native_pass for row in rows].count(True), len(rows) - len(honest)
        )

    def test_source_and_blocked_results_need_an_explanation(self) -> None:
        for outcome in (vibes_evidence.SOURCE_ONLY, vibes_evidence.BLOCKED):
            with self.subTest(outcome=outcome):
                written = self.one(outcome=outcome)
                del written["records"][0]["note"]
                self.assertEqual(self.refused(written), "missing-note")
                self.assertEqual(self.refused(self.one(outcome=outcome, note="  ")), "missing-note")

    def test_a_native_failure_needs_proof_but_is_not_a_pass(self) -> None:
        records = runs()
        records[0]["outcome"] = vibes_evidence.FAILED
        rows = vibes_evidence.validate(document(records), list(CASES))
        self.assertFalse(rows[0].is_native_pass)
        self.assertEqual(vibes_evidence.summary(rows)[vibes_evidence.FAILED], 1)
        del records[0]["capture"]
        self.assertEqual(self.refused(document(records)), "missing-proof")

    def test_an_outcome_that_only_sounds_like_a_run_is_refused(self) -> None:
        for word in ("pass", "passed", "installed", "available", "parity", "yes", ""):
            with self.subTest(outcome=word):
                self.assertEqual(
                    self.refused(self.one(outcome=word)), "unknown-outcome"
                )

    def test_a_platform_this_checker_does_not_name_is_refused(self) -> None:
        self.assertEqual(self.refused(self.one(platform="watchos")), "unknown-platform")

    def test_a_case_the_caller_did_not_supply_is_refused(self) -> None:
        self.assertEqual(self.refused(self.one(case="imagine-a-run")), "unknown-case")
        self.assertEqual(self.refused(document(), ("working",)), "unknown-case")

    def test_a_result_from_another_revision_is_stale(self) -> None:
        other = "f" * 40
        self.assertEqual(self.refused(self.one(build_revision=other)), "stale-revision")
        self.assertEqual(self.refused(document(revision=other)), "stale-revision")

    def test_a_build_revision_that_is_not_a_revision_is_refused(self) -> None:
        for word in (
            "033e1e3",
            "HEAD",
            "033E1E30AF83111DC8FF1B8B3619B68CCC8963DC",
        ):
            with self.subTest(revision=word):
                self.assertEqual(
                    self.refused(self.one(build_revision=word)), "bad-revision"
                )
        self.assertEqual(self.refused(document(revision="main")), "bad-revision")


class ProofTests(EvidenceTests):
    def test_a_verified_record_without_proof_is_refused(self) -> None:
        for field in vibes_evidence.PROOF:
            with self.subTest(field=field):
                records = runs()
                del records[0][field]
                self.assertEqual(self.refused(document(records)), "missing-proof")

    def test_a_blank_proof_field_is_not_proof(self) -> None:
        for field in vibes_evidence.PROOF:
            with self.subTest(field=field):
                self.assertEqual(
                    self.refused(self.one(**{field: "  "})), "missing-proof"
                )

    def test_a_proof_field_of_the_wrong_type_is_refused(self) -> None:
        self.assertEqual(self.refused(self.one(device=7)), "wrong-type")

    def test_a_capture_must_be_an_https_link(self) -> None:
        for link in (
            "http://artifacts.example.test/run.png",
            "artifacts.example.test/run.png",
            "//artifacts.example.test/run.png",
            "javascript:alert(1)",
            "data:image/png;base64,AAAA",
            "https://artifacts/run.png",
        ):
            with self.subTest(capture=link):
                self.assertEqual(self.refused(self.one(capture=link)), "unsafe-link")

    def test_a_capture_that_names_a_local_path_is_refused(self) -> None:
        for link in (
            "file:///Users/someone/run.png",
            "https://example.org/$HOME/run.png",
            "/Users/someone/run.png",
            "~/run.png",
            "C:\\Users\\someone\\run.png",
            "\\\\host\\share\\run.png",
        ):
            with self.subTest(capture=link):
                self.assertEqual(self.refused(self.one(capture=link)), "local-path")

    def test_a_capture_link_is_checked_even_when_it_is_not_a_result(self) -> None:
        self.assertEqual(
            self.refused(
                self.one(outcome=vibes_evidence.SOURCE_ONLY, capture="/tmp/run.png")
            ),
            "local-path",
        )

    def test_one_capture_cannot_prove_two_results(self) -> None:
        records = runs()
        records[1]["capture"] = records[0]["capture"]
        self.assertEqual(self.refused(document(records)), "duplicate-capture")

    def test_a_repeated_result_is_refused(self) -> None:
        records = runs()
        records.append(record(records[0]["case"], records[0]["platform"]))
        self.assertEqual(self.refused(document(records)), "duplicate-result")

    def test_a_control_character_in_a_device_name_is_refused(self) -> None:
        for mark in ("\u202e", "\u061c", "\u200e", "\u200f", "\ufeff"):
            with self.subTest(mark=repr(mark)):
                self.assertEqual(
                    self.refused(self.one(device=f"invented{mark}device")), "control-char"
                )


class DocumentTests(EvidenceTests):
    def test_the_document_is_versioned(self) -> None:
        self.assertEqual(
            self.refused(document(schema="spaceport.vibes-evidence/2")),
            "unsupported-version",
        )

    def test_a_field_past_the_declared_limit_is_refused(self) -> None:
        for field, limit in (("device", "field_chars"), ("note", "note_chars")):
            records = runs()
            records[0][field] = "x" * 40
            with self.subTest(field=field):
                self.assertEqual(
                    self.refused(document(records, limits={limit: 10})), "over-limit"
                )

    def test_a_limit_wider_than_the_cap_is_refused(self) -> None:
        for key, cap in sorted(vibes_evidence.CAPS.items()):
            with self.subTest(limit=key):
                self.assertEqual(
                    self.refused(document(limits={key: cap + 1})), "over-limit"
                )

    def test_a_limit_this_checker_does_not_know_is_refused(self) -> None:
        self.assertEqual(
            self.refused(document(limits={"verdicts": 2})), "unknown-field"
        )
        self.assertEqual(self.refused(document(limits={"records": "2"})), "wrong-type")
        self.assertEqual(self.refused(document(limits={"records": True})), "wrong-type")

    def test_more_records_than_the_tightened_limit_are_refused(self) -> None:
        self.assertEqual(self.refused(document(limits={"records": 1})), "over-limit")

    def test_every_supplied_case_needs_every_platform(self) -> None:
        for platform in PLATFORMS:
            records = [
                written
                for written in runs()
                if not (
                    written["case"] == "working" and written["platform"] == platform
                )
            ]
            with self.subTest(platform=platform):
                self.assertEqual(self.refused(document(records)), "missing-coverage")

    def test_a_case_id_is_needed(self) -> None:
        self.assertEqual(self.refused(document(), ()), "missing-cases")

    def test_a_repeated_case_id_is_refused(self) -> None:
        self.assertEqual(
            self.refused(document(), ("working", "working")), "duplicate-case"
        )

    def test_an_unknown_field_is_refused(self) -> None:
        records = runs()
        records[0]["verdict"] = "pass"
        self.assertEqual(self.refused(document(records)), "unknown-field")
        self.assertEqual(self.refused(document(extra={})), "unknown-field")

    def test_a_missing_field_is_refused(self) -> None:
        records = runs()
        del records[0]["outcome"]
        self.assertEqual(self.refused(document(records)), "missing-field")
        bare = document()
        del bare["revision"]
        self.assertEqual(self.refused(bare), "missing-field")

    def test_excessive_nesting_is_refused_without_a_traceback(self) -> None:
        with self.assertRaises(vibes_evidence.EvidenceError) as raised:
            vibes_evidence.loads("[" * 20_000 + "]" * 20_000)
        self.assertEqual(raised.exception.code, "unparseable")

    def test_unreadable_documents_are_refused(self) -> None:
        with self.assertRaises(vibes_evidence.EvidenceError) as raised:
            vibes_evidence.loads("{")
        self.assertEqual(raised.exception.code, "unparseable")
        with self.assertRaises(vibes_evidence.EvidenceError) as raised:
            vibes_evidence.loads('{"records": 1, "records": 2}')
        self.assertEqual(raised.exception.code, "duplicate-key")
        with self.assertRaises(vibes_evidence.EvidenceError) as raised:
            vibes_evidence.validate(vibes_evidence.loads("[]"), list(CASES))
        self.assertEqual(raised.exception.code, "wrong-type")


class ReportTests(EvidenceTests):
    def test_the_summary_counts_each_outcome_apart_from_a_pass(self) -> None:
        records = runs()
        records[0]["outcome"] = vibes_evidence.SOURCE_ONLY
        records[1]["outcome"] = vibes_evidence.NOT_RUN
        records[2]["outcome"] = vibes_evidence.BLOCKED
        counts = vibes_evidence.summary(
            vibes_evidence.validate(document(records), list(CASES))
        )
        self.assertEqual(
            counts,
            {
                vibes_evidence.VERIFIED: len(records) - 3,
                vibes_evidence.FAILED: 0,
                vibes_evidence.BLOCKED: 1,
                vibes_evidence.NOT_RUN: 1,
                vibes_evidence.SOURCE_ONLY: 1,
            },
        )

    def test_the_script_reports_a_document_and_refuses_a_stale_one(self) -> None:
        argv = ["--evidence", ""]
        for case in CASES:
            argv += ["--case", case]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "evidence.json"
            argv[1] = str(path)
            path.write_text(json.dumps(document()), encoding="utf-8")
            printed = io.StringIO()
            with contextlib.redirect_stdout(printed):
                self.assertEqual(vibes_evidence.main(argv), 0)
            self.assertIn(f"{len(runs())} native results", printed.getvalue())
            stale = runs()
            stale[0]["build_revision"] = "e" * 40
            path.write_text(json.dumps(document(stale)), encoding="utf-8")
            refused = io.StringIO()
            with contextlib.redirect_stderr(refused):
                self.assertEqual(vibes_evidence.main(argv), 1)
            self.assertIn("stale-revision", refused.getvalue())

    def test_a_missing_document_is_reported_not_raised(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            missing = str(Path(directory) / "absent.json")
            refused = io.StringIO()
            with contextlib.redirect_stderr(refused):
                self.assertEqual(
                    vibes_evidence.main(["--evidence", missing, "--case", "working"]),
                    1,
                )
            self.assertIn("FAIL:", refused.getvalue())


if __name__ == "__main__":
    unittest.main()
