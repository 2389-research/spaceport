"""ABOUTME: Run the version reservation against a workflow that pull requests also start.
ABOUTME: A stand-in gh command answers the paged run history; nothing calls GitHub.
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / 'preview-history.py'
SHA = 'a' * 40
VERSION = '20261229.1'
CURRENT = 5000
# Answers one page of runs.json the way GitHub does, filtered by event when asked.
GH = f'''#!{sys.executable}
import json, pathlib, sys, urllib.parse
query = dict(urllib.parse.parse_qsl(urllib.parse.urlsplit(sys.argv[2]).query))
runs = json.loads(pathlib.Path(__file__).with_name('runs.json').read_text())
if 'event' in query:
    runs = [run for run in runs if run['event'] == query['event']]
size, page = int(query['per_page']), int(query['page'])
print(json.dumps(dict(total_count=len(runs), workflow_runs=runs[(page - 1) * size:page * size])))
'''


def run(identity, event, name):
    return dict(id=identity, event=event, head_branch=name, head_sha=SHA,
                display_title=f'Linux packages {name} at {SHA}')


def releases(count):
    return [run(4000 + n, 'push', f'v20261101.{n + 1}') for n in range(count)]


def pull_requests(count):
    return [run(n + 1, 'pull_request', f'{n + 1}/merge') for n in range(count)]


class PreviewHistoryEventTests(unittest.TestCase):
    def reserve(self, *earlier):
        with tempfile.TemporaryDirectory(prefix='spaceport-history-events-') as temp:
            gh = Path(temp) / 'gh'
            gh.write_text(GH)
            gh.chmod(0o755)
            runs = [run(CURRENT, 'push', f'v{VERSION}'), *earlier]
            (Path(temp) / 'runs.json').write_text(json.dumps(runs))
            env = dict(PATH=f"{temp}{os.pathsep}{os.environ['PATH']}", VERSION=VERSION,
                       EXPECTED_SHA=SHA, GITHUB_RUN_ID=str(CURRENT), GITHUB_RUN_ATTEMPT='1')
            return subprocess.run([sys.executable, str(SCRIPT), '--workflow', 'linux-preview.yml'],
                                  env=env, capture_output=True, text=True, check=False)

    def test_pull_request_runs_do_not_use_up_the_bound(self):
        # The history that refused 20261229.1: 976 pull request runs and 31 releases.
        result = self.reserve(*pull_requests(976), *releases(30))
        self.assertEqual((result.returncode, result.stderr), (0, ''))

    def test_a_used_version_is_refused_among_pull_request_runs(self):
        for event, name in (('push', f'v{VERSION}'), ('workflow_dispatch', VERSION)):
            with self.subTest(event=event):
                used = run(3999, event, name)
                result = self.reserve(*pull_requests(976), *releases(30), used)
                self.assertEqual(result.returncode, 1)
                self.assertIn('already reserved by workflow run 3999', result.stderr)

    def test_too_many_releases_are_still_refused(self):
        result = self.reserve(*releases(1000))
        self.assertEqual(result.returncode, 1)
        self.assertIn('exceeds the 1000-run bound', result.stderr)


if __name__ == '__main__':
    unittest.main()
