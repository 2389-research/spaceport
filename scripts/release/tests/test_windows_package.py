"""Run: python3 -m unittest discover -s scripts/release/tests -v"""
import importlib.util
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest
from unittest import mock
import zipfile

SCRIPT = Path(__file__).resolve().parents[1] / "package-windows.py"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


PACKAGE = load("package_windows", SCRIPT)
INSTALLER_SCRIPT = SCRIPT.parent / "windows-installer.py"
INSTALLER = load("windows_installer", INSTALLER_SCRIPT)
ROOT = SCRIPT.parents[2]
VERSION = "20260920.3"
TARGET = "x86_64-pc-windows-msvc"
# The record build_info embeds in every executable.
IDENTITY = b"\0SPACEPORT_PREVIEW_V1\nid=spaceport.development\nversion=dev\nprofile=release\nchannel=development\n\0"
# Stands in for ISCC.exe: checks it was given the zip's tree and writes the
# installer where the defines say.
MOCK_ISCC = """#!/usr/bin/env python3
import pathlib, sys
defines = dict(arg[2:].split("=", 1) for arg in sys.argv[1:] if arg.startswith("/D"))
source = pathlib.Path(defines["SourceDir"])
assert all((source / name).is_file() for name in ("spaceport.exe", "spaceport-launcher.exe", "sheprd-acp.exe"))
assert sys.argv[-1].endswith("spaceport.iss")
name = f"Spaceport-{defines['Version']}-{defines['Target']}-setup.exe"
(pathlib.Path(defines["OutputDir"]) / name).write_bytes(b"setup " + defines["Architecture"].encode())
"""


class InstallerTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="herdr-installer-test-")
        self.addCleanup(temp.cleanup)
        self.work = Path(temp.name)
        self.iscc = self.work / "iscc"
        self.iscc.write_text(MOCK_ISCC)
        self.iscc.chmod(0o755)

    def release_zip(self, entries):
        path = self.work / f"Spaceport-{VERSION}-{TARGET}.zip"
        with zipfile.ZipFile(path, "w") as archive:
            for name in entries:
                archive.writestr(name, b"data")
        return path

    def build(self, archive, success=True):
        result = subprocess.run([sys.executable, str(INSTALLER_SCRIPT), "build", VERSION, TARGET,
                                 str(archive), str(self.work), str(self.iscc)],
                                capture_output=True, text=True, timeout=60,
                                env={"PATH": os.environ["PATH"]})
        self.assertEqual(result.returncode == 0, success, result.stderr)
        return result

    def test_builds_from_the_zip_tree(self):
        root = f"Spaceport-{VERSION}-{TARGET}/"
        archive = self.release_zip([*(root + name for name in PACKAGE.EXECUTABLES), root + "licenses/LICENSE"])
        output = Path(self.build(archive).stdout.strip())
        self.assertEqual(output, self.work.resolve() / f"Spaceport-{VERSION}-{TARGET}-setup.exe")
        self.assertEqual(output.read_bytes(), b"setup x64compatible")
        result = self.build(archive, success=False)
        self.assertIn("Output already exists", result.stderr)

    def test_rejects_a_zip_without_the_layout(self):
        root = f"Spaceport-{VERSION}-{TARGET}/"
        executables = [root + name for name in PACKAGE.EXECUTABLES]
        cases = {
            "no launcher": [e for e in executables if not e.endswith("launcher.exe")],
            "no sheprd-acp": [e for e in executables if not e.endswith("sheprd-acp.exe")],
            "outside the root": [*executables, "other/x"],
            "escaping the root": [*executables, root + "../x"],
        }
        for name, entries in cases.items():
            with self.subTest(name):
                self.build(self.release_zip(entries), success=False)
        self.assertEqual(list(self.work.glob("*-setup.exe")), [])

    def test_smoke_refuses_to_touch_an_existing_desktop_shortcut(self):
        shortcut = self.work / "Spaceport.lnk"
        shortcut.write_bytes(b"someone else's shortcut")
        with self.assertRaises(FileExistsError):
            with INSTALLER.unowned_shortcut(shortcut):
                self.fail("an existing desktop shortcut must stop the smoke before Setup")
        self.assertEqual(shortcut.read_bytes(), b"someone else's shortcut")

    def test_smoke_detects_a_deleted_or_replaced_shortcut(self):
        shortcut = self.work / "Spaceport.lnk"
        with INSTALLER.unowned_shortcut(shortcut):
            self.assertTrue(shortcut.is_file())
        self.assertFalse(shortcut.exists())
        with self.assertRaisesRegex(ValueError, "desktop shortcut"):
            with INSTALLER.unowned_shortcut(shortcut):
                shortcut.unlink()
        with self.assertRaisesRegex(ValueError, "desktop shortcut"):
            with INSTALLER.unowned_shortcut(shortcut):
                shortcut.write_bytes(b"replacement")
        self.assertEqual(shortcut.read_bytes(), b"replacement")

    def test_compiler_arguments(self):
        arguments = INSTALLER.iscc_arguments(VERSION, "aarch64-pc-windows-msvc", "src", "out")
        self.assertIn("/DArchitecture=arm64", arguments)
        self.assertIn("/DSourceDir=src", arguments)
        self.assertEqual(Path(arguments[-1]), INSTALLER.SCRIPT)
        self.assertTrue(INSTALLER.SCRIPT.is_file())
        for version, target in [("20260920.03", TARGET), ("v20260920.3", TARGET),
                                (VERSION, "x86_64-pc-windows-gnu")]:
            with self.subTest(version=version, target=target), self.assertRaises(ValueError):
                INSTALLER.iscc_arguments(version, target, "src", "out")

    def test_uninstall_entry_check(self):
        self.assertEqual(INSTALLER.app_id(), "{62B8722B-1FA2-48E0-9609-46AA5D431983}")
        app = Path("C:/Users/runner/Spaceport")
        listed = {"DisplayName": "Spaceport", "UninstallString": f'"{app / "unins000.exe"}"'}
        with mock.patch.object(INSTALLER, "uninstall_entry", return_value=listed):
            INSTALLER.check_uninstall_entry(app)
        hidden = [None, {**listed, "DisplayName": "Sheprd"}, {**listed, "SystemComponent": 1},
                  {**listed, "ParentKeyName": "Other"}, {**listed, "UninstallString": '"C:/x/unins000.exe"'}]
        for entry in hidden:
            with self.subTest(entry=entry), mock.patch.object(INSTALLER, "uninstall_entry", return_value=entry), \
                    self.assertRaises(ValueError):
                INSTALLER.check_uninstall_entry(app)

    def test_every_language_defines_the_installers_messages(self):
        script = INSTALLER.SCRIPT.read_text()
        used = set(re.findall(r"\{cm:(\w+)", script)) | set(re.findall(r"CustomMessage\('(\w+)'\)", script))
        # Inno Setup's own messages, which compiler:Default.isl and its translations define.
        used -= {"AdditionalIcons", "CreateDesktopIcon", "LaunchProgram"}
        self.assertIn("AddToPath", used)
        listed = re.findall(r'^Name: "\w+"; MessagesFile: "compiler:[^,"]+,(installer\\[^"]+\.isl)"$',
                            script, re.MULTILINE)
        files = sorted(INSTALLER.SCRIPT.parent.glob("installer/*.isl"))
        self.assertEqual(sorted(name.replace("\\", "/") for name in listed),
                         [f"installer/{path.name}" for path in files])
        for path in files:
            with self.subTest(path.name):
                defined = set(re.findall(r"^(\w+)=", path.read_text(), re.MULTILINE))
                self.assertEqual(defined, used)

    def test_windows_reinstall_closes_files_without_restarting_the_app(self):
        directives = INSTALLER.SCRIPT.read_text().splitlines()
        self.assertIn("CloseApplications=yes", directives)
        self.assertIn("RestartApplications=no", directives)

    def test_the_executable_and_installer_share_one_product_name(self):
        # Explorer and Task Manager show the executable's FileDescription, and
        # Settings shows the installer's AppName; both are Spaceport.
        resource = (ROOT / "crates/spaceport-gpui/windows_resource.rs").read_text()
        described = re.search(r'^const APP_NAME: &str = "([^"]+)";$', resource, re.MULTILINE)[1]
        self.assertEqual(described, INSTALLER.app_name())
        setup = INSTALLER.SCRIPT.read_text()
        self.assertIn("AppName={#AppName}", setup)
        self.assertIn("UninstallDisplayName={#AppName}", setup)

    def test_the_shortcut_carries_the_app_id_the_executable_embeds(self):
        # Notifications and the taskbar group by the app ID in the executable's
        # own build record, so the installer's shortcuts must name that one. A
        # released Windows identity replaces both together.
        development = (ROOT / "crates/spaceport-gpui/development-app-id").read_text().strip()
        self.assertEqual(INSTALLER.app_user_model_id(), development)

    def test_embedded_app_id(self):
        binary = self.work / "spaceport.exe"
        binary.write_bytes(b"MZ" + bytes(8) + IDENTITY + bytes(8))
        self.assertEqual(INSTALLER.embedded_app_id(binary), "spaceport.development")
        binary.write_bytes(b"MZ" + IDENTITY + IDENTITY.replace(b"development", b"other"))
        with self.assertRaisesRegex(ValueError, "2 build identities"):
            INSTALLER.embedded_app_id(binary)
        binary.write_bytes(b"MZ" + bytes(8))
        with self.assertRaisesRegex(ValueError, "0 build identities"):
            INSTALLER.embedded_app_id(binary)
        binary.write_bytes(b"MZ\0SPACEPORT_PREVIEW_V1\nid=spaceport.development")
        with self.assertRaisesRegex(ValueError, "no complete build identity record"):
            INSTALLER.embedded_app_id(binary)

    def test_the_inno_setup_pin_is_one_exact_release(self):
        self.assertRegex(INSTALLER.INNO_SHA256, r"^[0-9a-f]{64}$")
        self.assertIn(f"/is-{INSTALLER.INNO_VERSION.replace('.', '_')}/", INSTALLER.INNO_URL)
        self.assertTrue(INSTALLER.INNO_URL.startswith("https://github.com/jrsoftware/issrc/releases/download/"))


if __name__ == "__main__":
    unittest.main()
