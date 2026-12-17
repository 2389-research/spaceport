"""ABOUTME: Keep the release identity a Linux package carries out of the development one.
ABOUTME: Read real compiled build records and the workflow that builds the packages.
"""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[3]
RECORD = ROOT / "crates/spaceport-gpui/src/cli/build_info.rs"
CHECK = ROOT / "scripts/release/release-app-id.py"
VERSION = "20261217.1"


def build(root, channel, app_id, version=VERSION):
    """Compile the real build record with the identity a build script emits."""
    source = root / f"fixture-{channel}.rs"
    source.write_text(f'#[path = r#"{RECORD}"#] mod record;\n'
                      'fn main() { print!("{}", record::build_info()); }\n')
    binary = root / f"{channel}.exe"
    env = {**os.environ, "SPACEPORT_APP_ID": app_id, "SPACEPORT_APP_VERSION": version,
           "SPACEPORT_BUILD_PROFILE": "release", "SPACEPORT_BUILD_CHANNEL": channel,
           "HERDR_BUILD_WORKTREE": "0", "HERDR_BUILD_BRANCH": "", "HERDR_BUILD_PR": ""}
    subprocess.run(["rustc", "-O", source, "-o", binary], env=env, check=True)
    return binary


class LinuxPackageIdentity(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.release_id = (ROOT / "crates/spaceport-gpui/macos-preview-app-id").read_text().strip()
        cls.development_id = (ROOT / "crates/spaceport-gpui/development-app-id").read_text().strip()

    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="spaceport-app-id-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def check(self, binary):
        return subprocess.run([sys.executable, CHECK, binary], capture_output=True, text=True)

    def test_a_release_build_names_its_package_and_a_development_build_is_refused(self):
        self.assertEqual(self.check(build(self.root, "production", self.release_id)).stdout,
                         f"{self.release_id}\n")
        refused = self.check(build(self.root, "development", self.development_id, "dev"))
        self.assertNotEqual(refused.returncode, 0)
        self.assertIn("development app identity", refused.stderr)
        self.assertEqual(refused.stdout, "")

    def test_an_executable_without_one_complete_identity_is_refused(self):
        missing = self.root / "missing"
        missing.write_bytes(b"not an executable with a record")
        self.assertIn("0 build identities", self.check(missing).stderr)
        unterminated = self.root / "unterminated"
        unterminated.write_bytes(b"\0SPACEPORT_PREVIEW_V1\nid=" + b"x" * 600)
        self.assertIn("no complete build identity record", self.check(unterminated).stderr)
        conflicting = self.root / "conflicting"
        conflicting.write_bytes(build(self.root, "production", self.release_id).read_bytes()
                                + build(self.root, "development", self.development_id, "dev").read_bytes())
        self.assertIn("2 build identities", self.check(conflicting).stderr)


    def test_an_identity_that_cannot_name_a_package_is_refused(self):
        for app_id, refusal in (
            ("spaceport", "invalid app identity"),
            ("Spaceport.release", "invalid app identity"),
            ("spaceport..release", "invalid app identity"),
            ("spaceport|release", "invalid app identity"),
            # A newline cannot become a second field of the record.
            ("spaceport.release\nchannel=x", "malformed build identity record"),
        ):
            with self.subTest(app_id=app_id):
                refused = self.check(build(self.root, "production", app_id))
                self.assertNotEqual(refused.returncode, 0, refused.stdout)
                self.assertIn(refusal, refused.stderr)

    def test_the_linux_packages_workflow_builds_release_identities(self):
        # The app ID a package carries comes from the compiled build, so both
        # build jobs - the pull-request check and the tagged release - have to
        # ask for the release version rather than fall back to development.
        workflow = (ROOT / ".github/workflows/linux-preview.yml").read_text()
        steps = workflow.split("cargo build --locked --release")
        self.assertEqual(len(steps), 3)
        for step in steps[:2]:
            self.assertIn('SPACEPORT_PRODUCTION_VERSION="$VERSION"', step.rsplit("- name:", 1)[-1])
        self.assertNotIn("SPACEPORT_MACOS_PREVIEW_VERSION", workflow)


if __name__ == "__main__":
    unittest.main()
