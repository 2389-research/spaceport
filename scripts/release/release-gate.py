#!/usr/bin/env python3
# ABOUTME: Refuse a release until enough user-visible work has accumulated, and at most one per day.
# ABOUTME: Pure decision functions here; git access stays in the thin CLI at the bottom.
"""The release gate: what a release must contain before it may be cut.

A release is a thing users are asked to update to, so it must carry enough
work to be worth an update, and it must not be cut twice on one day. Both rules
are mechanical: they read conventional commit messages and the existing release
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
BREAKING_SUBJECT = re.compile(r'^[a-z]+(?:\([^)]*\))?!:')
# The conventional-commit footer, as cliff.toml reads it for the release page.
BREAKING_FOOTER = re.compile(r'^BREAKING[ -]CHANGE:', re.MULTILINE)
# An annotated tag may carry this trailer to release ahead of the gate, with a
# reason a reader can weigh later. It is the only way past the gate. The reason
# must sit on the trailer's own line, so an empty one never borrows the next.
OVERRIDE_TRAILER = re.compile(r'^Release-Gate-Override:[ \t]*(?P<reason>\S[^\n]*)$', re.MULTILINE)


def parse_tag(name):
    """`v20261209.11` (or `20261209.11`) as (day, counter), None for any other tag."""
    matched = RELEASE_TAG.fullmatch(name.removeprefix('v') if name else '')
    return (matched.group(1), int(matched.group(2))) if matched else None


def classify(message):
    """The user-visible conventional type a commit message's subject names, or None."""
    matched = SUBJECT.match(message)
    if not matched:
        return None
    kind = matched.group('type')
    return kind if kind in VISIBLE_TYPES else None


def is_breaking(message):
    """Whether a commit is breaking: `type!:` of any type, or a footer in its body."""
    return bool(BREAKING_SUBJECT.match(message) or BREAKING_FOOTER.search(message))


def summarize(messages):
    """Count user-visible, new and breaking commits in a release's messages.

    Each entry is one commit, so two commits with the same subject count twice.
    A breaking change publishes under Changed whatever its type, so it is
    user-visible even when its type is not.
    """
    breaking = [message for message in messages if is_breaking(message)]
    visible = [message for message in messages if classify(message) or is_breaking(message)]
    new = [message for message in messages if classify(message) in NEW_TYPES]
    return dict(visible=len(visible), new=len(new), breaking=len(breaking))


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

def decide(version, messages, tags):
    """Whether `version` may be cut, and every reason it may not.

    `messages` are the full commit messages since the previous release tag;
    `tags` are every release tag that exists, the target included when it is
    pushed.
    """
    counts = summarize(messages)
    reasons = []
    if counts['visible'] < MIN_VISIBLE:
        reasons.append(
            f'{counts["visible"]} user-visible change(s) since the last release; '
            f'a release needs {MIN_VISIBLE} (feat, fix, perf, revert or breaking)'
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


def messages_since(repo, base, sha):
    """Full commit messages from `base` (exclusive) to `sha`, one per commit."""
    span = f'{base}..{sha}' if base else sha
    # A record separator keeps multi-line bodies apart without guessing at blank lines.
    log = git(repo, 'log', '--no-merges', '--format=%B%x1e', span)
    return [message.strip() for message in log.split('\x1e') if message.strip()]


def tag_override(repo, version):
    """The override reason on the release's annotated tag, None for any other tag.

    A lightweight tag's `%(contents)` is its commit's message, so only an
    annotated tag object may carry the override.
    """
    name = f'v{version}'
    if git(repo, 'tag', '-l', '--format=%(objecttype)', name) != 'tag':
        return None
    return override_reason(git(repo, 'tag', '-l', '--format=%(contents)', name))


def check(repo, version, sha):
    """Evaluate the gate for `version` at `sha` in `repo`, honoring an override."""
    base = previous_release(repo, sha, version)
    decision = decide(version, messages_since(repo, base, sha), release_tags(repo))
    override = tag_override(repo, version)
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
