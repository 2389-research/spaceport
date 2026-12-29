#!/usr/bin/env python3
# ABOUTME: Refuse hosted preview versions already present in this workflow's history.
# ABOUTME: Read bounded complete GitHub history before build or signing credentials exist.
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys

SPEC = importlib.util.spec_from_file_location('release_common', Path(__file__).with_name('_release_common.py'))
common = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(common)

TITLE = re.compile(rf'macOS preview v?(\S+) at ({common.COMMIT})')
# Each preview route reserves its versions against its own workflow's history.
# The run-name template in each workflow file decides the display-title shape
# here; queued runs fall back to their tag through the generic path in check.
WORKFLOWS = {
    'macos-preview.yml': TITLE,
    'linux-preview.yml': re.compile(rf'Linux packages v?(\S+) at ({common.COMMIT})'),
}
DEFAULT_WORKFLOW = 'macos-preview.yml'
# The events that can release a version. Pull requests also run the Linux
# workflow, but only to check packaging, and far more often than releases do.
EVENTS = ('push', 'workflow_dispatch')
MAX_RUNS = 1000
PER_PAGE = 100


def check(version, sha, run_id, attempt, read_page, title=TITLE):
    if attempt != '1':
        raise ValueError('Workflow rerun refused; inspect receipts and select a new preview version')
    if not common.is_version(version) or not common.is_commit(sha) or not run_id.isdecimal():
        raise ValueError('Invalid preview version, commit or run ID')
    current = int(run_id)
    seen = set()
    for event in EVENTS:
        for run in history(event, read_page):
            identity = run.get('id')
            match = title.fullmatch(run.get('display_title', ''))
            if type(identity) is not int or identity in seen:
                raise ValueError('Workflow history has a duplicate or unrecognized record')
            if match is None:
                # Queued runs can retain the commit subject before run-name is
                # evaluated. Their push tag still reserves the version.
                tag, source = run.get('head_branch', ''), run.get('head_sha', '')
                if (run.get('event') != 'push' or not isinstance(tag, str)
                        or not re.fullmatch(rf'v{common.VERSION}', tag)
                        or not isinstance(source, str)
                        or not common.is_commit(source)):
                    raise ValueError('Workflow history has an unrecognized record')
                requested = (tag[1:], source)
            else:
                requested = match.groups()
            seen.add(identity)
            # Invalid version tags can trigger a run, but neither request validation
            # nor the signer accepts them. They cannot reserve a valid version.
            if not common.is_version(requested[0]):
                if identity == current:
                    raise ValueError('Current workflow title does not match the selected preview')
                continue
            if identity == current:
                if requested != (version, sha):
                    raise ValueError('Current workflow title does not match the selected preview')
            elif requested[0] == version:
                raise ValueError(f'Preview version already reserved by workflow run {identity}')
    if current not in seen:
        raise ValueError('Current workflow missing from history')


def history(event, read_page):
    """Every run `event` started, or a refusal when the pages do not prove that."""
    found = []
    total = None
    for page_number in range(1, MAX_RUNS // PER_PAGE + 1):
        page = read_page(event, page_number)
        count = page.get('total_count')
        runs = page.get('workflow_runs')
        if type(count) is not int or not 0 <= count <= MAX_RUNS or not isinstance(runs, list):
            raise ValueError('Workflow history coverage uncertain or exceeds the 1000-run bound')
        if total is not None and count != total:
            raise ValueError('Workflow history changed during verification')
        total = count
        if len(runs) != min(PER_PAGE, total - len(found)):
            raise ValueError('Workflow history is truncated')
        if not all(isinstance(run, dict) for run in runs):
            raise ValueError('Workflow history has a malformed record')
        found += runs
        if len(found) == total:
            return found
    raise ValueError('Workflow history coverage uncertain')


def read_page(event, page, workflow=DEFAULT_WORKFLOW):
    # GitHub documents id, display_title, total_count and this paged endpoint:
    # https://docs.github.com/en/rest/actions/workflow-runs#list-workflow-runs-for-a-workflow
    endpoint = f'repos/2389-research/spaceport/actions/workflows/{workflow}/runs?event={event}&per_page={PER_PAGE}&page={page}'
    try:
        result = subprocess.run(['gh', 'api', endpoint], capture_output=True, timeout=30, check=False)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise ValueError('GitHub workflow history unavailable') from error
    if result.returncode or len(result.stdout) > 8 * 1024 * 1024:
        raise ValueError('GitHub workflow history unavailable or oversized')
    try:
        page = json.loads(result.stdout)
    except (ValueError, UnicodeError) as error:
        raise ValueError('GitHub returned malformed workflow history') from error
    if not isinstance(page, dict):
        raise ValueError('GitHub returned malformed workflow history')
    return page


if __name__ == '__main__':
    workflow = DEFAULT_WORKFLOW
    if len(sys.argv) == 3 and sys.argv[1] == '--workflow':
        workflow = sys.argv[2]
    elif len(sys.argv) != 1:
        sys.exit('Usage: preview-history.py [--workflow WORKFLOW_FILE]')
    if workflow not in WORKFLOWS:
        sys.exit(f'Unknown preview workflow: {workflow}')
    try:
        check(os.environ.get('VERSION', ''), os.environ.get('EXPECTED_SHA', ''),
              os.environ.get('GITHUB_RUN_ID', ''), os.environ.get('GITHUB_RUN_ATTEMPT', ''),
              lambda event, page: read_page(event, page, workflow), WORKFLOWS[workflow])
    except ValueError as error:
        sys.exit(str(error))
