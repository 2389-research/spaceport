#!/usr/bin/env python3
# ABOUTME: Validate a manual or tag-triggered macOS preview against current Git refs.
# ABOUTME: Emit trusted version and commit outputs before building or exposing credentials.
import importlib.util
import os
from pathlib import Path
import re
import subprocess
import sys

SPEC = importlib.util.spec_from_file_location('release_common', Path(__file__).with_name('_release_common.py'))
common = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(common)

GATE = importlib.util.spec_from_file_location('release_gate', Path(__file__).with_name('release-gate.py'))
gate = importlib.util.module_from_spec(GATE)
GATE.loader.exec_module(gate)


def validate(env, repo):
    if env.get('GITHUB_RUN_ATTEMPT') != '1':
        raise ValueError('Workflow rerun refused; inspect receipts and select a new preview version')
    event, ref, sha = (env.get(key, '') for key in ('GITHUB_EVENT_NAME', 'GITHUB_REF', 'GITHUB_SHA'))
    tag = ''
    if event == 'push' and re.fullmatch(rf'refs/tags/v{common.VERSION}', ref):
        tag = ref.removeprefix('refs/tags/')
        version = tag[1:]
    elif event == 'workflow_dispatch' and ref == 'refs/heads/main':
        version = env.get('INPUT_VERSION', '')
        if env.get('INPUT_SHA') != sha:
            raise ValueError('Manual preview SHA must match the selected main commit')
    else:
        raise ValueError('Expected a version tag push or manual main preview')
    if not common.is_version(version) or not common.is_commit(sha):
        raise ValueError('Invalid preview version or commit')

    def git(*args):
        return subprocess.check_output(['git', '-C', str(repo), *args], text=True, timeout=60).strip()

    if git('rev-parse', 'HEAD') != sha:
        raise ValueError('Checkout differs from the requested commit')
    refs = ['+refs/heads/main:refs/remotes/origin/main']
    if tag:
        refs.append(f'+refs/tags/{tag}:refs/tags/{tag}')
    git('fetch', '--no-tags', 'origin', *refs)
    # The gate reads every release tag to know what shipped and when, so fetch
    # them by pattern rather than trusting the checkout's tag set.
    git('fetch', '--no-tags', 'origin', '+refs/tags/v*:refs/tags/v*')
    if tag and git('rev-parse', f'refs/tags/{tag}^{{commit}}') != sha:
        raise ValueError('Current tag differs from the requested commit')
    ancestry = subprocess.run(['git', '-C', str(repo), 'merge-base', '--is-ancestor', sha,
                               'refs/remotes/origin/main'], timeout=60, check=False)
    if ancestry.returncode:
        raise ValueError('Preview commit must belong to origin/main')
    # A release is what users are asked to update to, so it waits until main
    # holds enough of their work, and a day carries one release. The gate reads
    # conventional subjects and existing tags only; an annotated tag's
    # `Release-Gate-Override: <reason>` is the one deliberate way past it.
    decision = gate.check(repo, version, sha)
    # A manual run has no tag annotation to carry the reason, so its dispatch
    # input says the same thing in the same way.
    typed = os.environ.get('INPUT_GATE_OVERRIDE', '').strip()
    if typed and not decision['override']:
        decision['override'] = typed
        decision['ok'] = True
    gate_text = gate.report(version, decision, decision['override'])
    print(gate_text)
    notes = Path(os.environ.get('GITHUB_STEP_SUMMARY', os.devnull))
    if str(notes) != os.devnull:
        with notes.open('a') as summary:
            summary.write(f'### Release gate\n\n```\n{gate_text}\n```\n')
    if not decision['ok']:
        raise ValueError('Release gate refused: ' + '; '.join(decision['reasons']))
    return dict(version=version, sha=sha, tag=tag)


if __name__ == '__main__':
    try:
        outputs = validate(os.environ, Path.cwd())
        with open(os.environ['GITHUB_OUTPUT'], 'a') as output:
            for key, value in outputs.items():
                output.write(f'{key}={value}\n')
    except (ValueError, KeyError, OSError, subprocess.SubprocessError) as error:
        sys.exit(f'Preview request refused: {error}')
