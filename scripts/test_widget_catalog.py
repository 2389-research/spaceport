"""Check the actual inventory and guard against broken or ambiguous entries."""

import re
import runpy
import unittest
from pathlib import Path

catalog = runpy.run_path(str(Path(__file__).with_name("widget-catalog.py")))
render = catalog["render"]
index = catalog["INDEX"].read_text(encoding="utf-8")


class CatalogTests(unittest.TestCase):
    def test_source_links(self):
        page = render(index, "main")
        rows = list(catalog["entries"](index))
        self.assertEqual(page.count("<article "), len(rows))
        for name, _, _, path, line, _, _ in rows:
            with self.subTest(name=name):
                self.assertIn(f'/blob/main/{path}#L{line}"', page)
        for link in re.findall(r"\]\(([^):]+)\)", index):
            self.assertTrue((catalog["INDEX"].parent / link).is_file(), link)

    def test_native_inventory_and_roles(self):
        charter = catalog["CHARTER"].read_text(encoding="utf-8")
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
        for link in re.findall(r"\]\(([^):]+)\)", charter):
            self.assertTrue((catalog["CHARTER"].parent / link).is_file(), link)
        for bad in [
            charter.replace("Apple |", "Missing |"),
            charter.replace("PhoneUi.kt", "../PhoneUi.kt"),
            charter.replace("agent.attention |", "agent.attention | extra |"),
        ]:
            with self.assertRaises(ValueError):
                render(index, "main", bad)

    def test_missing_duplicate_and_invalid_rows(self):
        row = next(
            line for line in index.splitlines() if line.startswith("| Checkbox |")
        )
        for bad in [
            "",
            row + "\n" + row,
            row.replace("checkbox", "missing_symbol"),
            row.replace("Shared", "Unknown"),
            row.replace("toggles.rs", "../lib.rs"),
        ]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                render(bad, "main")

    def test_escapes_text_and_rejects_invalid_revision(self):
        self.assertIn(
            "&lt;label&gt;", render(index.replace("Checkbox", "<label>"), "main")
        )
        with self.assertRaises(ValueError):
            render(index, "../main")
