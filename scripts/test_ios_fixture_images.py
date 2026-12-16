#!/usr/bin/env python3
"""Tests that the fixture image export copies only the allowlisted PNGs.

The manifest shape comes from `xcrun xcresulttool export attachments --schema`;
every case here is a manifest or a file the real export could hand over, and the
ones that must fail are the ways an untrusted export could reach past the names
the fixtures set.
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("ios-fixture-images.py")
DRAFT_TEST = "SyntheticDraftFixtureTests/testHomeRowRendersForPhoneAndIPadWithoutAHost()"
ROSTER_TEST = ("SyntheticBriefingRosterFixtureTests/"
               "testRosterRendersEachStateForPhoneAndIPadWithoutAHost()")
ALERT_TEST = "AlertCaptureTests/testEachHomeAlertPresentsOverTheSyntheticRow()"
CARD_TEST = ("HostRemovalCardCaptureTests/"
             "testTheHostRemovalCardListsBothSyntheticDraftsAndCancelKeepsThem()")
PHONE = "synthetic-draft-home-row-phone"
IPAD = "synthetic-draft-home-row-ipad"
ROSTER_DUPLICATE_PHONE = "synthetic-briefing-roster-duplicate-names-phone"
ROSTER_DUPLICATE_IPAD = "synthetic-briefing-roster-duplicate-names-ipad"
ROSTER_OFFLINE_PHONE = "synthetic-briefing-roster-offline-phone"
ROSTER_OFFLINE_IPAD = "synthetic-briefing-roster-offline-ipad"
ALERT_SLUGS = ("removal", "eviction", "disconnect", "replacement", "rename")
ALERT_STATES = ("before", "shown", "cancelled")
CARD_STATES = ("before", "shown", "cancelled")
ALERT_NAMES = tuple(f"synthetic-alert-{slug}-{state}"
                    for slug in ALERT_SLUGS for state in ALERT_STATES)
CARD_NAMES = tuple(f"synthetic-draft-host-removal-{state}" for state in CARD_STATES)
DRAFT_NAMES = (PHONE, IPAD)
ROSTER_NAMES = (ROSTER_DUPLICATE_PHONE, ROSTER_DUPLICATE_IPAD,
                ROSTER_OFFLINE_PHONE, ROSTER_OFFLINE_IPAD)
NAMES = DRAFT_NAMES + ROSTER_NAMES + ALERT_NAMES + CARD_NAMES
# The test that renders and attaches each allowlisted image.
FIXTURES = {
    **{name: DRAFT_TEST for name in DRAFT_NAMES},
    **{name: ROSTER_TEST for name in ROSTER_NAMES},
    **{name: ALERT_TEST for name in ALERT_NAMES},
    **{name: CARD_TEST for name in CARD_NAMES},
}
# The signature plus one IHDR chunk, which is all the export checks for.
PNG = (b"\x89PNG\r\n\x1a\n" + b"\x00\x00\x00\rIHDR"
       + b"\x00\x00\x01\x89\x00\x00\x00<" + b"\x08\x06\x00\x00\x00" + b"\x00\x00\x00\x00")


def record(name, file_name):
    """One attachment as the manifest lists it."""
    return {
        "exportedFileName": file_name,
        "suggestedHumanReadableName": name,
        "isAssociatedWithFailure": False,
        "configurationName": "Test Scheme Action",
        "deviceName": "iPhone 17",
        "deviceId": "fixture",
    }


class FixtureImageExportTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.work = Path(self.directory.name)
        self.export = self.work / "attachments"
        self.export.mkdir()
        self.output = self.work / "images"

    def complete(self):
        """A record for every allowlisted name, attached by the fixture that renders it."""
        return [(FIXTURES[name], record(name, f"{index}_{name}.png"))
                for index, name in enumerate(NAMES)]

    def replaced(self, name, **changes):
        """The complete export, with one record's fields replaced.

        Renaming `suggestedHumanReadableName` is what a fixture that renames a
        capture does; changing `exportedFileName` moves the file it is copied
        from.
        """
        return [(test, {**one, **changes} if one["suggestedHumanReadableName"] == name else one)
                for test, one in self.complete()]

    def without(self, name, extra=()):
        """The complete export, less one attachment, plus any `extra` pairs."""
        return [(test, one) for test, one in self.complete()
                if one["suggestedHumanReadableName"] != name] + list(extra)

    def file_of(self, name):
        """The exported file name the complete export stages for one attachment."""
        return next(one["exportedFileName"] for _, one in self.complete()
                    if one["suggestedHumanReadableName"] == name)

    def write_export(self, records, files=None):
        """Stage a manifest and the files its records name.

        `records` is a list of `(test identifier, attachment record)` pairs.
        `files` maps an exported file name to the bytes to stage for it; a
        record's file holds `PNG` unless its name is in `files`.
        """
        files = dict(files or {})
        tests = {}
        for test, one in records:
            tests.setdefault(test, []).append(one)
            path = self.export / one["exportedFileName"]
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(files.pop(one["exportedFileName"], PNG))
        for name, data in files.items():
            path = self.export / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
        manifest = [{"testIdentifier": test, "attachments": entries}
                    for test, entries in tests.items()]
        (self.export / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")

    def run_script(self):
        return subprocess.run(
            [sys.executable, str(SCRIPT), str(self.export), str(self.output)],
            capture_output=True, text=True, check=False,
        )

    def written(self):
        """The output directory's files, or an empty set when it was not made."""
        if not self.output.is_dir():
            return set()
        return {path.name for path in self.output.iterdir()}

    def test_copies_every_named_image_and_nothing_else(self):
        expected = {name + ".png": PNG for name in NAMES}
        expected[IPAD + ".png"] = PNG + b"ipad"
        self.write_export(
            self.complete() + [("SessionWorkflowTests/testAConsole",
                                record("console", "console.txt"))],
            {self.file_of(IPAD): PNG + b"ipad", "console.txt": b"another test's log\n"},
        )

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), set(expected))
        for name, data in expected.items():
            self.assertEqual((self.output / name).read_bytes(), data, name)

    def test_copies_every_alert_capture_by_its_fixed_name(self):
        self.write_export(self.complete())

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        for name in ALERT_NAMES:
            self.assertEqual((self.output / (name + ".png")).read_bytes(), PNG, name)

    def test_copies_every_host_card_capture_by_its_fixed_name(self):
        self.write_export(self.complete())

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        for name in CARD_NAMES:
            self.assertEqual((self.output / (name + ".png")).read_bytes(), PNG, name)

    def test_accepts_generated_names_only_with_an_index_uuid_and_png_extension(self):
        suffix = '_0_12345678-1234-ABCD-9876-abcdeffedcba.png'
        for invalid in ('_0_not-a-uuid.png', suffix + '.txt', '_other' + suffix, '.png'):
            self.write_export(self.replaced(PHONE, suggestedHumanReadableName=PHONE + invalid))
            self.assertEqual(self.run_script().returncode, 1, invalid)
            self.assertEqual(self.written(), set())
        self.write_export(self.replaced(PHONE, suggestedHumanReadableName=PHONE + suffix))
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), {name + '.png' for name in NAMES})

    def test_accepts_a_generated_name_on_an_alert_capture(self):
        capture = ALERT_NAMES[0]
        suffix = '_2_12345678-1234-ABCD-9876-abcdeffedcba.png'
        self.write_export(self.replaced(capture, suggestedHumanReadableName=capture + suffix))

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), {name + '.png' for name in NAMES})

    def test_accepts_a_generated_name_on_a_host_card_capture(self):
        capture = CARD_NAMES[1]
        suffix = '_3_12345678-1234-ABCD-9876-abcdeffedcba.png'
        self.write_export(self.replaced(capture, suggestedHumanReadableName=capture + suffix))

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), {name + '.png' for name in NAMES})

    def test_rejects_duplicate_after_normalizing_generated_name(self):
        name = PHONE + '_12_12345678-1234-ABCD-9876-abcdeffedcba.png'
        self.write_export(self.complete() + [(DRAFT_TEST, record(name, "9_phone.png"))])
        self.assertIn('two attachments', self.run_script().stderr)
        self.assertEqual(self.written(), set())

    def test_reads_an_exported_name_in_a_subdirectory(self):
        nested = "SyntheticDraftFixtureTests/home-row/0_phone.png"
        self.write_export(self.replaced(PHONE, exportedFileName=nested))

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), {name + '.png' for name in NAMES})

    def test_refuses_an_exported_name_outside_the_export(self):
        self.write_export(self.replaced(PHONE, exportedFileName="../escape.png"),
                          {"../escape.png": PNG})

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("points outside", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_an_absolute_exported_name(self):
        elsewhere = self.work / "elsewhere.png"
        self.write_export(self.replaced(PHONE, exportedFileName=str(elsewhere)))

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("points outside", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_an_exported_name_that_is_not_a_png(self):
        self.write_export(self.replaced(PHONE, exportedFileName="0_phone.jpg"))

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("is not a PNG file name", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_bytes_that_are_not_a_png(self):
        self.write_export(self.complete(),
                          {self.file_of(PHONE): b"PK\x03\x04 a zip, not an image"})

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("not a PNG", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_an_oversized_image(self):
        self.write_export(self.complete(), {self.file_of(PHONE): PNG + b"\x00" * (8 * 1024 * 1024)})

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("is larger than", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_matching_names_from_another_class(self):
        self.write_export([("OtherTests/" + test.split("/")[-1], one)
                           for test, one in self.complete()])

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertEqual(self.written(), set())

    def test_refuses_a_missing_host_card_capture(self):
        missing = CARD_NAMES[-1]
        self.write_export(self.without(missing))

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn(f"no attachment named {missing}", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_a_roster_name_from_another_method_of_the_same_class(self):
        moved = ("SyntheticBriefingRosterFixtureTests/testAnotherStateDrawsAnotherReading()",
                 record(ROSTER_OFFLINE_PHONE, "11_offline_phone.png"))
        self.write_export(self.without(ROSTER_OFFLINE_PHONE, [moved]))

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn(f"no attachment named {ROSTER_OFFLINE_PHONE}", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_a_missing_image(self):
        self.write_export(self.without(ROSTER_OFFLINE_IPAD))

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn(f"no attachment named {ROSTER_OFFLINE_IPAD}", result.stderr)
        self.assertNotIn(ROSTER_DUPLICATE_PHONE, result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_a_repeated_name(self):
        self.write_export(self.complete() + [(DRAFT_TEST, record(PHONE, "9_phone.png"))])

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn(f"two attachments are named {PHONE}", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_a_manifest_without_tests(self):
        (self.export / "manifest.json").write_text("{}", encoding="utf-8")

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("expected a list of tests", result.stderr)
        self.assertEqual(self.written(), set())


if __name__ == "__main__":
    unittest.main()
