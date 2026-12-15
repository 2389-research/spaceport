"""Check the actual inventory and guard against broken or ambiguous entries.

Every path is resolved from the repository root, so nothing here needs a
particular working directory or the network.
"""

import re
import runpy
import unittest
from pathlib import Path

catalog = runpy.run_path(str(Path(__file__).with_name("widget-catalog.py")))
render = catalog["render"]
index = catalog["INDEX"].read_text(encoding="utf-8")
charter = catalog["CHARTER"].read_text(encoding="utf-8")
EXCLUSIONS = catalog["EXCLUSIONS"]
TABLE = "\n| Module | Reason |\n|---|---|"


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


if __name__ == "__main__":
    unittest.main()
