#!/usr/bin/env python3
# ABOUTME: Refuse a release until enough user-visible work has accumulated, and at most one per day.
# ABOUTME: Pure decision functions here; git access stays in the thin CLI at the bottom.
"""The release gate: what a release must contain before it may be cut.

A release is a thing users are asked to update to, so it must carry enough
work to be worth an update, and it must not be cut twice on one day. Both rules
are mechanical: they read conventional commit subjects and the existing release
tags, never judgment.

Refusals name every rule that failed and what would satisfy it, so the answer
to "why can't I release" is always in the output.
"""
import re
import subprocess
import sys

# User-visible changes a release must accumulate. One-commit releases asked
# users to update for a single fix, which is what this gate exists to stop.
MIN_VISIBLE = 8
# Of those, changes users can feel as new or faster. Fixes alone make a patch.
MIN_NEW = 2

# Conventional commit types that change what the product does. Everything else
# (chore, ci, docs, test, refactor, style, build) is invisible to users.
VISIBLE_TYPES = ('feat', 'fix', 'perf', 'revert')
# Types users feel as something new or quicker, counted against MIN_NEW.
NEW_TYPES = ('feat', 'perf')

RELEASE_TAG = re.compile(r'([1-9][0-9]{7})\.([1-9][0-9]*)')
SUBJECT = re.compile(r'^(?P<type>[a-z]+)(?:!|\([^)]*\)!?)?:\s')
# An annotated tag may carry this trailer to release ahead of the gate, with a
# reason a reader can weigh later. It is the only way past the gate.
OVERRIDE_TRAILER = re.compile(r'^Release-Gate-Override:\s*(?P<reason>\S.*)$', re.MULTILINE)


def parse_tag(name):
    """`v20261209.11` (or `20261209.11`) as (day, counter), None for any other tag."""
    matched = RELEASE_TAG.fullmatch(name.removeprefix('v') if name else '')
    return (matched.group(1), int(matched.group(2))) if matched else None


def classify(subject):
    """What one commit changes: its type, and whether it is breaking.

    Only the subject line counts. A merge commit repeats its pull request's
    subject, so callers pass every commit and duplicates cancel out below.
    """
    matched = SUBJECT.match(subject)
    if not matched:
        return None
    kind = matched.group('type')
    return kind if kind in VISIBLE_TYPES else None


def is_breaking(subject):
    """Whether the subject marks a breaking change (`feat!:` or a footer)."""
    return bool(re.match(r'^[a-z]+(?:\([^)]*\))?!:', subject))


def summarize(subjects):
    """Count user-visible and new commits in a release's subjects."""
    visible = [subject for subject in subjects if classify(subject)]
    new = [subject for subject in visible if classify(subject) in NEW_TYPES]
    breaking = [subject for subject in visible if is_breaking(subject)]
    return dict(visible=len(set(visible)), new=len(set(new)), breaking=len(set(breaking)))


def ordinal(n):
    """1 as `1st`, 2 as `2nd`, 11 as `11th`."""
    if 11 <= n % 100 <= 13:
        suffix = 'th'
    else:
        suffix = {1: 'st', 2: 'nd', 3: 'rd'}.get(n % 10, 'th')
    return f'{n}{suffix}'


def same_day_release(version, tags):
    """The other release tags cut on the target version's own day."""
    day = parse_tag(version)
    if day is None:
        return []
    wanted = f'v{version}'
    return sorted(
        tag for tag in tags
        if tag != wanted and parse_tag(tag) and parse_tag(tag)[0] == day[0]
    )

def decide(version, subjects, tags):
    """Whether `version` may be cut, and every reason it may not.

    `subjects` are the commit subjects since the previous release tag; `tags`
    are every release tag that exists, the target included when it is pushed.
    """
    counts = summarize(subjects)
    reasons = []
    if counts['visible'] < MIN_VISIBLE:
        reasons.append(
            f'{counts["visible"]} user-visible change(s) since the last release; '
            f'a release needs {MIN_VISIBLE} (feat, fix, perf or revert)'
        )
    if counts['new'] < MIN_NEW and not counts['breaking']:
        reasons.append(
            f'{counts["new"]} new or faster change(s) (feat, perf); '
            f'a release needs {MIN_NEW}, or one breaking change'
        )
    earlier = same_day_release(version, tags)
    if earlier:
        shown = ', '.join(earlier[:3])
        rest = f' and {len(earlier) - 3} more' if len(earlier) > 3 else ''
        reasons.append(
            f'{version} would be the {ordinal(len(earlier) + 1)} release of its day '
            f'({shown}{rest} already shipped); a release day carries one release'
        )
    return dict(ok=not reasons, counts=counts, reasons=reasons)


def override_reason(tag_message):
    """The reason an annotated tag gives for releasing ahead of the gate."""
    matched = OVERRIDE_TRAILER.search(tag_message or '')
    return matched.group('reason').strip() if matched else None


def report(version, decision, override=None):
    """The gate's answer as text a person reads in a failed job."""
    counts = decision['counts']
    lines = [
        f'Release {version}: {counts["visible"]} user-visible, '
        f'{counts["new"]} new/faster, {counts["breaking"]} breaking.',
        f'Gate: {MIN_VISIBLE} user-visible, {MIN_NEW} new/faster or one breaking, one release per day.',
    ]
    if override:
        lines.append(f'Override accepted: {override}')
    elif decision['ok']:
        lines.append('Gate passed.')
    else:
        lines.append('Gate refused:')
        lines.extend(f'  - {reason}' for reason in decision['reasons'])
        lines.append('Release again once main holds the work, or annotate the tag with')
        lines.append('`Release-Gate-Override: <reason>` for an urgent fix.')
    return '\n'.join(lines)


def git(repo, *args):
    """One git command's trimmed output, or empty when git refuses."""
    try:
        return subprocess.check_output(['git', '-C', str(repo), *args],
                                       text=True, stderr=subprocess.DEVNULL, timeout=120).strip()
    except subprocess.SubprocessError:
        return ''


def release_tags(repo):
    """Every release tag in the repository, names only."""
    return [tag for tag in git(repo, 'tag', '-l', 'v*').splitlines() if parse_tag(tag)]


def previous_release(repo, sha, version):
    """The newest release tag reachable from `sha` other than `version` itself."""
    reachable = []
    for tag in release_tags(repo):
        if tag == f'v{version}':
            continue
        # merge-base --is-ancestor says yes or no through its exit status.
        ancestry = subprocess.run(
            ['git', '-C', str(repo), 'merge-base', '--is-ancestor', tag, sha],
            timeout=60, check=False, stderr=subprocess.DEVNULL,
        )
        if ancestry.returncode == 0:
            day, counter = parse_tag(tag)
            reachable.append((day, counter, tag))
    return max(reachable)[2] if reachable else None


def subjects_since(repo, base, sha):
    """Commit subjects from `base` (exclusive) to `sha`, newest last."""
    span = f'{base}..{sha}' if base else sha
    return git(repo, 'log', '--no-merges', '--format=%s', span).splitlines()


def check(repo, version, sha):
    """Evaluate the gate for `version` at `sha` in `repo`, honoring an override."""
    base = previous_release(repo, sha, version)
    decision = decide(version, subjects_since(repo, base, sha), release_tags(repo))
    override = override_reason(git(repo, 'tag', '-l', '--format=%(contents)', f'v{version}'))
    decision['base'] = base
    decision['override'] = override
    decision['ok'] = decision['ok'] or bool(override)
    return decision


def main(argv):
    """`release-gate.py VERSION SHA [REPO]`, refusing with a non-zero exit."""
    if len(argv) not in (3, 4):
        return 'usage: release-gate.py VERSION SHA [REPO]', 2
    version, sha = argv[1], argv[2]
    repo = argv[3] if len(argv) == 4 else '.'
    if parse_tag(version) is None:
        return f'Release gate: {version} is not a release version (YYYYMMDD.COUNTER)', 2
    decision = check(repo, version, sha)
    sys.stdout.write(report(version, decision, decision['override']) + '\n')
    return '', 0 if decision['ok'] else 1


if __name__ == '__main__':
    message, status = main(sys.argv)
    if message:
        sys.stdout.write(message + '\n')
    sys.exit(status)
