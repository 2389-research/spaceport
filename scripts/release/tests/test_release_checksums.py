"""ABOUTME: The release checksum manifest keeps every platform's assets.
ABOUTME: Exercise the merge helper and the publish-job wiring without a release.
"""
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[3]
MERGE = ROOT / 'scripts/release/merge-checksums.sh'
A = 'a' * 64
B = 'b' * 64
C = 'c' * 64


class MergeChecksums(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='spaceport-checksums-')
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.output = self.root / 'SHA256SUMS'

    def manifest(self, name, text):
        path = self.root / name
        path.write_text(text)
        return path

    def merge(self, *manifests):
        return subprocess.run(
            ['/bin/bash', str(MERGE), str(self.output), *map(str, manifests)],
            capture_output=True, text=True, timeout=10)

    def test_disjoint_manifests_are_sorted_by_asset(self):
        mac = self.manifest('mac', f'{A}  Spaceport-1-arm64.dmg\n')
        linux = self.manifest('linux', f'{B}  Spaceport-1-x86_64.deb\n{C}  Spaceport-1-aarch64.deb\n')
        result = self.merge(mac, linux)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.output.read_text(),
                         f'{C}  Spaceport-1-aarch64.deb\n'
                         f'{A}  Spaceport-1-arm64.dmg\n'
                         f'{B}  Spaceport-1-x86_64.deb\n')

    def test_the_first_manifest_wins_a_duplicate_asset(self):
        own = self.manifest('own', f'{A}  Spaceport-1.dmg\n')
        old = self.manifest('old', f'{B}  Spaceport-1.dmg\n{C}  Spaceport-1-x86_64.deb\n')
        result = self.merge(own, old)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.output.read_text(),
                         f'{C}  Spaceport-1-x86_64.deb\n{A}  Spaceport-1.dmg\n')

    def test_a_missing_manifest_is_skipped(self):
        own = self.manifest('own', f'{A}  Spaceport-1.dmg\n')
        result = self.merge(own, self.root / 'absent')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.output.read_text(), f'{A}  Spaceport-1.dmg\n')

    def test_a_duplicate_inside_one_manifest_keeps_the_first(self):
        own = self.manifest('own', f'{A}  Spaceport-1.dmg\n{B}  Spaceport-1.dmg\n')
        result = self.merge(own)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.output.read_text(), f'{A}  Spaceport-1.dmg\n')

    def test_a_malformed_line_is_refused_without_touching_the_output(self):
        self.output.write_text('keep me\n')
        bad = self.manifest('bad', 'not a checksum line\n')
        result = self.merge(bad)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('malformed line', result.stderr)
        self.assertEqual(self.output.read_text(), 'keep me\n')

    def test_no_manifests_is_refused_without_touching_the_output(self):
        self.output.write_text('keep me\n')
        result = self.merge(self.root / 'absent')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('no checksum lines', result.stderr)
        self.assertEqual(self.output.read_text(), 'keep me\n')


class PublishWorkflows(unittest.TestCase):
    def test_both_routes_serialize_their_manifest_merge(self):
        for name in ('macos-preview.yml', 'linux-preview.yml'):
            workflow = (ROOT / '.github/workflows' / name).read_text()
            self.assertIn('group: release-publish-${{ github.ref }}', workflow)
            self.assertIn('merge-checksums.sh', workflow)
            self.assertIn('--json assets', workflow)
            self.assertIn("grep -Fxq 'SHA256SUMS'", workflow)
            self.assertNotIn('--jq -e', workflow)

    def test_linux_does_not_clobber_the_shared_manifest_per_architecture(self):
        workflow = (ROOT / '.github/workflows/linux-preview.yml').read_text()
        self.assertNotIn('SHA256SUMS --repo 2389-research/spaceport --clobber', workflow)


if __name__ == '__main__':
    unittest.main()
