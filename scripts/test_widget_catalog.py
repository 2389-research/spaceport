"""Check the actual inventory and guard against broken or ambiguous entries.

Every path is resolved from the repository root, so nothing here needs a
particular working directory or the network.
"""

import atexit
import json
import re
import runpy
import tempfile
import unittest
from html import escape
from pathlib import Path

catalog = runpy.run_path(str(Path(__file__).with_name("widget-catalog.py")))
render = catalog["render"]
index = catalog["INDEX"].read_text(encoding="utf-8")
charter = catalog["CHARTER"].read_text(encoding="utf-8")
EXCLUSIONS = catalog["EXCLUSIONS"]
TABLE = "\n| Module | Reason |\n|---|---|"
RULES = catalog["checker"]()
# Written documents live here for the length of the run, never beside the repo.
TEMP = tempfile.TemporaryDirectory(prefix="widget-catalog-")
atexit.register(TEMP.cleanup)


def recorded():
    """The recorded evidence document, ready for a test to break."""
    return json.loads(catalog["EVIDENCE"].read_text(encoding="utf-8"))


def read_pilot(written):
    """The pilot a written document records, through the catalog's own reader."""
    path = Path(TEMP.name) / "evidence.json"
    path.write_text(json.dumps(written), encoding="utf-8")
    return catalog["Pilot"].read(catalog["FIXTURES"], path)


def page(written):
    """The rendered page, with `written` in place of the recorded document."""
    return render(index, "main", charter, read_pilot(written))


def row(control):
    """The inventory line for one control."""
    return next(line for line in index.splitlines() if line.startswith(f"| {control} |"))


def replace_row(control, text):
    """The README with `control`'s row swapped for `text`."""
    return index.replace(row(control), text)


def without(control, text=index):
    """`text` with `control`'s row removed."""
    return "\n".join(
        line for line in text.splitlines() if not line.startswith(f"| {control} |")
    )


def excluding(*lines, text=index):
    """`text` with `| Module | Reason |` rows added to the exclusion table."""
    return text.replace(TABLE, TABLE + "".join(f"\n{line}" for line in lines))


class CatalogTests(unittest.TestCase):
    def test_markdown_only_changes_still_check_the_inventory(self):
        workflow = Path(__file__).resolve().parents[1] / ".github/workflows/ci.yml"
        jobs = workflow.read_text(encoding="utf-8").split("\n  commits:\n", 1)[1]
        commits = jobs.split("\n  checks:\n", 1)[0]
        self.assertIn("python3 scripts/widget-catalog.py --check", commits)
        self.assertNotIn("needs.commits.outputs.code", commits)

    def test_source_links(self):
        page = render(index, "main")
        rows = list(catalog["entries"](catalog["inventory"](index)))
        self.assertEqual(page.count("<article "), len(rows))
        for name, _, _, path, line, _, _ in rows:
            with self.subTest(name=name):
                self.assertIn(f'/blob/main/{path}#L{line}"', page)
        for link in re.findall(r"\]\(([^):#]+)\)", catalog["inventory"](index)):
            self.assertTrue((catalog["INDEX"].parent / link).is_file(), link)

    def test_native_inventory_and_roles(self):
        roles, native = catalog["native_content"](charter)
        page = render(index, "main", charter)
        self.assertIn(roles, page)
        self.assertIn("agent.attention", roles)
        rows = list(catalog["entries"](native, mobile=True))
        self.assertEqual({r[2] for r in rows}, set(catalog["MOBILE"]))
        for _, _, owner, path, line, declaration, _ in rows:
            self.assertEqual(
                declaration.count("("), declaration.count(")"), declaration
            )
            self.assertIn(f'/blob/main/{path}#L{line}"', page)
            self.assertIn(f'data-platform="{catalog["MOBILE"][owner][2]}"', page)
        for link in re.findall(r"\]\(([^):#]+)\)", charter):
            self.assertTrue((catalog["CHARTER"].parent / link).is_file(), link)
        for bad in [
            charter.replace("Apple |", "Missing |"),
            charter.replace("PhoneUi.kt", "../PhoneUi.kt"),
            charter.replace("agent.attention |", "agent.attention | extra |"),
        ]:
            with self.assertRaises(ValueError):
                render(index, "main", bad)

    def test_every_toolkit_source_has_a_row_or_a_reason(self):
        rows = list(catalog["entries"](catalog["inventory"](index)))
        self.assertEqual(
            catalog["coverage"](rows, catalog["exclusions"](index), catalog["sources"]()),
            [],
        )

    def test_missing_row_names_the_module_and_the_section(self):
        with self.assertRaises(ValueError) as caught:
            render(without("Entrance motion"), "main")
        message = str(caught.exception)
        self.assertIn("crates/spaceport-widgets/src/motion.rs", message)
        self.assertIn(EXCLUSIONS, message)

    def test_an_exclusion_is_the_only_way_to_leave_a_module_out(self):
        """A reason under the heading stands in for the row it replaces."""
        page = without(
            "Entrance motion", excluding("| motion.rs | Nothing draws here yet. |")
        )
        self.assertIn(catalog["TOOLKIT"] / "motion.rs", catalog["exclusions"](page))
        render(page, "main")

    def test_a_row_and_an_exclusion_conflict(self):
        page = excluding("| motion.rs | Nothing draws here yet. |")
        with self.assertRaises(ValueError) as caught:
            render(page, "main")
        self.assertIn("has a row and an exclusion", str(caught.exception))

    def test_an_exclusion_needs_a_tracked_file_and_a_reason(self):
        for bad, expected in [
            ("| gone.rs | Nothing here. |", "not one of the toolkit's source files"),
            ("| motion.rs |  |", "motion.rs: an exclusion needs a reason"),
        ]:
            with self.subTest(bad=bad), self.assertRaises(ValueError) as caught:
                render(excluding(bad), "main")
            self.assertIn(expected, str(caught.exception))
        with self.assertRaises(ValueError) as caught:
            render(index.split(EXCLUSIONS, 1)[0], "main")
        self.assertIn(EXCLUSIONS, str(caught.exception))

    def test_stale_path_duplicate_and_renamed_symbol_fail(self):
        motion = row("Entrance motion")
        for bad, expected in [
            (
                replace_row("Entrance motion", motion.replace("motion.rs", "motion2.rs")),
                "crates/spaceport-widgets/src/motion2.rs: no such file",
            ),
            (
                replace_row("Checkbox", row("Checkbox") + "\n" + row("Checkbox")),
                "two rows name checkbox",
            ),
            (
                replace_row("Entrance motion", motion.replace("| pop_in |", "| pop_in_moved |")),
                "expected one declaration of pop_in_moved, found 0",
            ),
        ]:
            with self.subTest(expected=expected), self.assertRaises(ValueError) as caught:
                render(bad, "main")
            self.assertIn(expected, str(caught.exception))

    def test_invalid_rows(self):
        checkbox = row("Checkbox")
        for bad, expected in [
            (
                replace_row("Checkbox", checkbox.replace("| Shared |", "| Unknown |")),
                "Scope must be Shared, Specialized or Local",
            ),
            (
                replace_row("Checkbox", checkbox.replace("toggles.rs", "../lib.rs")),
                "Source must stay inside crates/spaceport-widgets/src",
            ),
            (
                replace_row("Checkbox", checkbox.replace("toggles.rs", "toggles.kt")),
                "Source must be a .rs file",
            ),
            (
                replace_row("Checkbox", checkbox.replace("| checkbox |", "| check box |")),
                "Symbol must be one identifier",
            ),
            (
                replace_row(
                    "Checkbox",
                    checkbox + "\n| Spare | Shared | widgets | controls.rs | button | Nothing. |",
                ),
                "two rows name button",
            ),
            (
                replace_row("Checkbox", "| Checkbox | Shared | widgets |"),
                "Expected | Control | Scope | Owner | Source | Symbol |",
            ),
        ]:
            with self.subTest(expected=expected), self.assertRaises(ValueError) as caught:
                render(bad, "main")
            self.assertIn(expected, str(caught.exception))
        with self.assertRaises(ValueError):
            render("", "main")

    def test_escapes_text_and_rejects_invalid_revision(self):
        self.assertIn(
            "&lt;label&gt;", render(index.replace("Checkbox", "<label>"), "main")
        )
        with self.assertRaises(ValueError):
            render(index, "../main")

    def test_the_evidence_shortcut_requires_a_modifier(self):
        """WCAG 2.1 SC 2.1.4: one printable key alone may not move focus."""
        template = Path(__file__).with_name("widget-catalog.html").read_text(
            encoding="utf-8"
        )
        slashes = [
            line for line in template.splitlines() if "event.key === '/'" in line
        ]
        self.assertEqual(len(slashes), 1)
        self.assertIn("event.metaKey", slashes[0])
        self.assertIn("event.ctrlKey", slashes[0])
        field = re.search(r'<input id="evidence-search"[^>]*>', page(recorded())).group(0)
        self.assertIn('aria-keyshortcuts="Control+/ Meta+/"', field)
        for hint in ("Ctrl", "\u2318"):
            self.assertIn(hint, field)


class EvidencePilotTests(unittest.TestCase):
    def test_the_pilot_covers_every_case_on_every_platform(self):
        pilot = catalog["Pilot"].read()
        self.assertEqual(pilot.cases, catalog["case_ids"]())
        self.assertEqual(
            set(pilot.cells),
            {
                (case, platform)
                for case in pilot.cases
                for platform in catalog["PLATFORM_LABEL"]
            },
        )

    def test_the_recorded_pilot_claims_no_native_run(self):
        """No capture exists, so no cell may say a run happened."""
        written = recorded()
        self.assertEqual(written["limits"]["capture_chars"], 0)
        self.assertEqual(
            [r for r in written["records"] if r["outcome"] in RULES.NATIVE], []
        )

    def test_a_cell_that_was_read_says_what_it_read(self):
        pilot = catalog["Pilot"].read()
        for (case, platform), record in pilot.cells.items():
            observed = record["outcome"] != RULES.NOT_RUN
            with self.subTest(case=case, platform=platform):
                self.assertEqual(bool(record.get("note")), observed)

    def test_the_page_draws_one_cell_per_record(self):
        pilot = catalog["Pilot"].read()
        drawn = render(index, "main", charter, pilot)
        self.assertEqual(drawn.count('<th scope="row">'), len(pilot.cases))
        for outcome in catalog["OUTCOME_LABEL"]:
            with self.subTest(outcome=outcome):
                self.assertEqual(
                    drawn.count(f'data-outcome="{outcome}"'), pilot.counts[outcome]
                )
        for (case, platform), record in pilot.cells.items():
            if record.get("note"):
                with self.subTest(case=case, platform=platform):
                    self.assertIn(escape(record["note"]), drawn)

    def test_iphone_and_ipad_are_separate_columns(self):
        labels = catalog["PLATFORM_LABEL"]
        self.assertEqual(set(labels), set(RULES.PLATFORMS))
        self.assertEqual(len(set(labels.values())), len(labels))
        drawn = render(index, "main", charter)
        boxes = re.findall(r'<input type="checkbox" data-platform="([^"]+)"', drawn)
        columns = re.findall(r'<th scope="col" data-platform="([^"]+)"', drawn)
        self.assertEqual(boxes, list(labels))
        self.assertEqual(columns, list(labels))
        row = re.findall(r'<tr><th scope="row">[^<]+</th>(.*?)</tr>', drawn)[0]
        self.assertEqual(re.findall(r'<td data-platform="([^"]+)"', row), list(labels))

    def test_the_evidence_matrix_stays_outside_the_inventory_grid(self):
        drawn = page(recorded())
        self.assertIn('.inventory {display:grid;', drawn)
        self.assertNotIn('section {display:grid;', drawn)
        self.assertIn('<section class="inventory" aria-label="Control inventory">', drawn)
        self.assertIn('<section aria-labelledby="evidence-title">', drawn)

    def test_the_inventory_filters_stay_as_they_were(self):
        drawn = render(index, "main", charter)
        self.assertIn('<nav aria-label="Filter controls">', drawn)
        self.assertIn("<option>iPhone + iPad</option>", drawn)
        for scope in ("All", "Shared", "Specialized", "Local"):
            self.assertIn(f">{scope}</button>", drawn)

    def test_missing_stale_and_unproven_cells_are_refused(self):
        written = recorded()
        del written["records"][0]
        with self.assertRaises(ValueError) as caught:
            read_pilot(written)
        self.assertIn("missing-coverage", str(caught.exception))
        self.assertIn("working on iphone", str(caught.exception))

        written = recorded()
        written["records"][0].update(
            outcome=RULES.VERIFIED,
            build_revision="0" * 40,
            capture="https://example.test/run.png",
            device="invented",
            input="invented",
            os="invented",
        )
        # A document that records a run has to allow a capture first.
        written["limits"]["capture_chars"] = RULES.CAPS["capture_chars"]
        with self.assertRaises(ValueError) as caught:
            read_pilot(written)
        self.assertIn("stale-revision", str(caught.exception))

        written = recorded()
        written["records"][0].update(
            outcome=RULES.VERIFIED, build_revision=written["revision"]
        )
        written["limits"]["capture_chars"] = RULES.CAPS["capture_chars"]
        with self.assertRaises(ValueError) as caught:
            read_pilot(written)
        self.assertIn("missing-proof", str(caught.exception))

    def test_the_recorded_document_refuses_a_capture(self):
        written = recorded()
        written["records"][0]["capture"] = "https://example.test/run.png"
        with self.assertRaises(ValueError) as caught:
            read_pilot(written)
        self.assertIn("over-limit", str(caught.exception))
        self.assertIn("capture", str(caught.exception))

    def test_source_and_blocked_cells_must_explain_the_outcome(self):
        for outcome in (RULES.SOURCE_ONLY, RULES.BLOCKED):
            with self.subTest(outcome=outcome):
                written = recorded()
                record = written["records"][0]
                record["outcome"] = outcome
                record.pop("note", None)
                with self.assertRaisesRegex(ValueError, "missing-note"):
                    read_pilot(written)
                record["note"] = "   "
                with self.assertRaisesRegex(ValueError, "missing-note"):
                    read_pilot(written)

    def test_a_blocked_cell_is_drawn_and_counted(self):
        written = recorded()
        records = written["records"]
        records[0].update(outcome=RULES.BLOCKED, note="No test device available")
        drawn = page(written)
        self.assertIn('data-outcome="blocked"', drawn)
        self.assertIn("No test device available", drawn)
        for outcome in (RULES.BLOCKED, RULES.SOURCE_ONLY):
            count = sum(record["outcome"] == outcome for record in records)
            self.assertIn(f"{count} {outcome}", drawn)

    def test_a_note_cannot_bring_markup_into_the_page(self):
        written = recorded()
        written["records"][0]["note"] = "<script>alert(1)</script>"
        drawn = page(written)
        self.assertNotIn("<script>alert", drawn)
        self.assertIn("&lt;script&gt;alert(1)&lt;/script&gt;", drawn)

    def test_the_long_name_cells_mark_rendering_and_speech_unverified(self):
        """A note is drawn as written, so an unchecked clip or announcement is
        described as source configuration, never as seen or heard."""
        records = [
            record
            for record in recorded()["records"]
            if record["case"] == "long-right-to-left-name"
        ]
        self.assertEqual(len(records), len(catalog["PLATFORM_LABEL"]))
        unobserved = ("clipped", "whole and once", "spoken once", "announced once")
        hedges = ("not checked", "not observed", "unverified")
        for record in records:
            with self.subTest(platform=record["platform"]):
                self.assertIn(record["outcome"], (RULES.SOURCE_ONLY, RULES.NOT_RUN))
                note = record.get("note", "")
                for claim in unobserved:
                    self.assertNotIn(claim, note)
                if record["outcome"] == RULES.SOURCE_ONLY:
                    self.assertTrue(any(hedge in note for hedge in hedges), note)

    def test_verified_outcome_is_on_the_cell_counted_by_the_filter(self):
        written = recorded()
        written["limits"]["capture_chars"] = RULES.CAPS["capture_chars"]
        record = written["records"][0]
        record.update(
            outcome=RULES.VERIFIED,
            build_revision=written["revision"],
            capture="https://example.test/run.png",
            device="invented",
            input="invented",
            os="invented",
        )
        cells = re.findall(r'<td data-platform="([^"]+)" data-outcome="verified">', page(written))
        self.assertEqual(cells, [record["platform"]])

    def test_source_revision_and_catalog_document_links_are_distinct(self):
        pilot = catalog["Pilot"].read()
        revision = "a" * 40
        drawn = render(index, revision, charter, pilot)
        self.assertIn(pilot.revision[:10], drawn)
        for path in catalog["EVIDENCE_SOURCES"]:
            with self.subTest(path=path):
                self.assertTrue((catalog["ROOT"] / path).is_file(), path)
                self.assertIn(f"/blob/{revision}/{path}", drawn)


if __name__ == "__main__":
    unittest.main()
