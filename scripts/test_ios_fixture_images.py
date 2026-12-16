#!/usr/bin/env python3
"""Tests that the fixture image export copies only the named PNGs.

The manifest shape comes from `xcrun xcresulttool export attachments --schema`;
every case here is a manifest or a file the real export could hand over, and the
ones that must fail are the ways an untrusted export could reach past the images
the two fixtures name.
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("ios-fixture-images.py")
PHONE = "synthetic-draft-home-row-phone"
IPAD = "synthetic-draft-home-row-ipad"
PHONE_FILE = "0_phone.png"
IPAD_FILE = "1_ipad.png"
ALERT_SLUGS = ("removal", "eviction", "disconnect", "replacement")
ALERT_STATES = ("before", "shown", "cancelled")
ALERTS = [f"synthetic-alert-{slug}-{state}" for slug in ALERT_SLUGS for state in ALERT_STATES]
CARD_STATES = ("before", "shown", "cancelled")
CARD = [f"synthetic-draft-host-removal-{state}" for state in CARD_STATES]
ALL_NAMES = [PHONE, IPAD, *ALERTS, *CARD]
ALL_FILES = {name + ".png" for name in ALL_NAMES}
ROW_TEST = "SyntheticDraftFixtureTests/testHomeRowRendersForPhoneAndIPadWithoutAHost()"
ALERT_TEST = "AlertCaptureTests/testEachHomeAlertPresentsOverTheSyntheticRow()"
CARD_TEST = ("HostRemovalCardCaptureTests/"
             "testTheHostRemovalCardListsBothSyntheticDraftsAndCancelKeepsThem()")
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

    def write_files(self, files):
        """Stage the files the manifest's records name."""
        for name, data in files.items():
            path = self.export / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)

    def write_manifest(self, tests):
        (self.export / "manifest.json").write_text(json.dumps(tests), encoding="utf-8")

    def alert_records(self):
        """The capture test's twelve attachments, each under its fixed file name."""
        return [record(name, name + ".png") for name in ALERTS]

    def card_records(self):
        """The host card test's three attachments, each under its fixed file name."""
        return [record(name, name + ".png") for name in CARD]

    def write_export(self, records, files, *, alerts=True):
        """Stage the row test's records and, unless a case replaces them, the two captures."""
        staged = dict(files)
        alert_records = []
        if alerts:
            alert_records = self.alert_records()
            staged.update({name + ".png": PNG for name in ALERTS})
        staged.update({name + ".png": PNG for name in CARD})
        self.write_files(staged)
        self.write_manifest([
            {"testIdentifier": ROW_TEST, "attachments": records},
            {"testIdentifier": ALERT_TEST, "attachments": alert_records},
            {"testIdentifier": CARD_TEST, "attachments": self.card_records()},
        ])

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

    def test_copies_the_named_images_and_nothing_else(self):
        self.write_export([record(PHONE, PHONE_FILE), record(IPAD, IPAD_FILE),
                           record("console", "console.txt")],
                          {PHONE_FILE: PNG, IPAD_FILE: PNG + b"ipad",
                           "console.txt": b"other attachment\n"})

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), ALL_FILES)
        self.assertEqual((self.output / (PHONE + ".png")).read_bytes(), PNG)
        self.assertEqual((self.output / (IPAD + ".png")).read_bytes(), PNG + b"ipad")

    def test_copies_every_alert_capture_by_its_fixed_name(self):
        self.write_export([record(PHONE, PHONE_FILE), record(IPAD, IPAD_FILE)],
                          {PHONE_FILE: PNG, IPAD_FILE: PNG + b"row"})

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        for name in ALERTS:
            self.assertEqual((self.output / (name + ".png")).read_bytes(), PNG, name)

    def test_copies_every_host_card_capture_by_its_fixed_name(self):
        self.write_export([record(PHONE, PHONE_FILE), record(IPAD, IPAD_FILE)],
                          {PHONE_FILE: PNG, IPAD_FILE: PNG + b"row"})

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        for name in CARD:
            self.assertEqual((self.output / (name + ".png")).read_bytes(), PNG, name)

    def test_accepts_generated_names_only_with_an_index_uuid_and_png_extension(self):
        suffix = '_0_12345678-1234-ABCD-9876-abcdeffedcba.png'
        files = {PHONE_FILE: PNG, IPAD_FILE: PNG}
        for invalid in ('_0_not-a-uuid.png', suffix + '.txt', '_other' + suffix, '.png'):
            self.write_export([record(PHONE + invalid, PHONE_FILE), record(IPAD, IPAD_FILE)], files)
            self.assertEqual(self.run_script().returncode, 1, invalid)
            self.assertEqual(self.written(), set())
        self.write_export([record(PHONE + suffix, PHONE_FILE), record(IPAD + suffix, IPAD_FILE)], files)
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), ALL_FILES)

    def test_accepts_a_generated_name_on_an_alert_capture(self):
        capture = ALERTS[0]
        suffix = '_2_12345678-1234-ABCD-9876-abcdeffedcba.png'
        files = {capture + ".png": PNG}
        files.update({name + ".png": PNG for name in ALERTS if name != capture})
        files.update({name + ".png": PNG for name in CARD})
        self.write_files({**files, PHONE_FILE: PNG, IPAD_FILE: PNG})
        self.write_manifest([
            {"testIdentifier": ROW_TEST,
             "attachments": [record(PHONE, PHONE_FILE), record(IPAD, IPAD_FILE)]},
            {"testIdentifier": ALERT_TEST,
             "attachments": [record(capture + suffix, capture + ".png")]
             + [record(name, name + ".png") for name in ALERTS if name != capture]},
            {"testIdentifier": CARD_TEST, "attachments": self.card_records()},
        ])

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), ALL_FILES)

    def test_accepts_a_generated_name_on_a_host_card_capture(self):
        capture = CARD[1]
        suffix = '_3_12345678-1234-ABCD-9876-abcdeffedcba.png'
        files = {name + ".png": PNG for name in [*CARD, *ALERTS]}
        self.write_files({**files, PHONE_FILE: PNG, IPAD_FILE: PNG})
        staged = [record(name, name + ".png") for name in CARD if name != capture]
        self.write_manifest([
            {"testIdentifier": ROW_TEST,
             "attachments": [record(PHONE, PHONE_FILE), record(IPAD, IPAD_FILE)]},
            {"testIdentifier": ALERT_TEST, "attachments": self.alert_records()},
            {"testIdentifier": CARD_TEST,
             "attachments": [record(capture + suffix, capture + ".png")] + staged},
        ])

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), ALL_FILES)

    def test_rejects_duplicate_after_normalizing_generated_name(self):
        name = PHONE + '_12_12345678-1234-ABCD-9876-abcdeffedcba.png'
        self.write_export([record(PHONE, PHONE_FILE), record(name, PHONE_FILE), record(IPAD, IPAD_FILE)],
                          {PHONE_FILE: PNG, IPAD_FILE: PNG})
        self.assertIn('two attachments', self.run_script().stderr)
        self.assertEqual(self.written(), set())

    def test_reads_an_exported_name_in_a_subdirectory(self):
        nested = "SyntheticDraftFixtureTests/home-row/0_phone.png"
        self.write_export([record(PHONE, nested), record(IPAD, IPAD_FILE)],
                          {nested: PNG, IPAD_FILE: PNG})

        result = self.run_script()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.written(), ALL_FILES)

    def test_refuses_an_exported_name_outside_the_export(self):
        self.write_export([record(PHONE, "../escape.png"), record(IPAD, IPAD_FILE)],
                          {IPAD_FILE: PNG})
        (self.work / "escape.png").write_bytes(PNG)

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("points outside", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_an_absolute_exported_name(self):
        elsewhere = self.work / "elsewhere.png"
        self.write_export([record(PHONE, str(elsewhere)), record(IPAD, IPAD_FILE)],
                          {IPAD_FILE: PNG})
        elsewhere.write_bytes(PNG)

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("points outside", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_an_exported_name_that_is_not_a_png(self):
        self.write_export([record(PHONE, "0_phone.jpg"), record(IPAD, IPAD_FILE)],
                          {"0_phone.jpg": PNG, IPAD_FILE: PNG})

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("is not a PNG file name", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_bytes_that_are_not_a_png(self):
        self.write_export([record(PHONE, PHONE_FILE), record(IPAD, IPAD_FILE)],
                          {PHONE_FILE: b"PK\x03\x04 a zip, not an image", IPAD_FILE: PNG})

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("not a PNG", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_an_oversized_image(self):
        self.write_export([record(PHONE, PHONE_FILE), record(IPAD, IPAD_FILE)],
                          {PHONE_FILE: PNG + b"\x00" * (8 * 1024 * 1024), IPAD_FILE: PNG})

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn("is larger than", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_matching_names_from_another_test(self):
        self.write_export([record(PHONE, PHONE_FILE), record(IPAD, IPAD_FILE)],
                          {PHONE_FILE: PNG, IPAD_FILE: PNG})
        manifest = self.export / 'manifest.json'
        staged = manifest.read_text()
        for identifier in ('SyntheticDraftFixtureTests', 'AlertCaptureTests',
                           'HostRemovalCardCaptureTests'):
            manifest.write_text(staged.replace(identifier, 'OtherTests'))
            self.assertEqual(self.run_script().returncode, 1, identifier)
            self.assertEqual(self.written(), set())

    def test_refuses_a_missing_host_card_capture(self):
        missing = CARD[-1]
        staged = {name + ".png": PNG for name in [*CARD, *ALERTS] if name != missing}
        self.write_files({**staged, PHONE_FILE: PNG, IPAD_FILE: PNG})
        self.write_manifest([
            {"testIdentifier": ROW_TEST,
             "attachments": [record(PHONE, PHONE_FILE), record(IPAD, IPAD_FILE)]},
            {"testIdentifier": ALERT_TEST, "attachments": self.alert_records()},
            {"testIdentifier": CARD_TEST,
             "attachments": [record(name, name + ".png") for name in CARD if name != missing]},
        ])

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn(f"no attachment named {missing}", result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_a_missing_image(self):
        self.write_export([record(PHONE, PHONE_FILE)], {PHONE_FILE: PNG})

        result = self.run_script()

        self.assertEqual(result.returncode, 1)
        self.assertIn(f"no attachment named {IPAD}", result.stderr)
        self.assertNotIn(PHONE, result.stderr)
        self.assertEqual(self.written(), set())

    def test_refuses_a_repeated_name(self):
        self.write_export([record(PHONE, PHONE_FILE), record(PHONE, IPAD_FILE),
                           record(IPAD, IPAD_FILE)],
                          {PHONE_FILE: PNG, IPAD_FILE: PNG})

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
