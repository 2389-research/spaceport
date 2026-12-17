"""ABOUTME: Share the pinned preview formats and the gh invocation between release scripts.
ABOUTME: Load by file path like the sibling scripts, since dashed names are not modules.
"""
from pathlib import Path
import re
import subprocess

# Calendar preview version YYYYMMDD.COUNTER: eight-digit UTC date, same-day
# counter from 1, without `v`, suffixes, or leading zeros.
VERSION = r'[1-9][0-9]{7}\.[1-9][0-9]*'
# Full lowercase commit SHA, as Git and the GitHub API report it.
COMMIT = r'[0-9a-f]{40}'
# The build record crates/spaceport-gpui/src/cli/build_info.rs embeds in every
# executable, whatever its channel: the app ID, version, profile and channel the
# binary was built with.
IDENTITY_PREFIX = b'\0SPACEPORT_PREVIEW_V1\n'
# The record's fields, in the order build_info.rs writes them. A record with any
# other line is refused rather than read past.
IDENTITY_FIELDS = ('id', 'version', 'profile', 'channel')


def is_version(value):
    """Accept only a calendar preview version without its `v` tag prefix."""
    return re.fullmatch(VERSION, value) is not None


def is_commit(value):
    """Accept only a full lowercase 40-character commit SHA."""
    return re.fullmatch(COMMIT, value) is not None


def gh(*args, timeout=120):
    """Return gh's stdout bytes, capturing stderr and failing on a nonzero exit."""
    return subprocess.check_output(['gh', *args], stderr=subprocess.PIPE, timeout=timeout)


def embedded_identity(path):
    """The build identity record `path` carries, as its field values.

    Packaging reads the record without executing a possibly foreign-architecture
    program, as scripts/release/preview-identity.py and build-icon.py do. Exactly
    one complete record must be present.
    """
    name = Path(path).name
    data = Path(path).read_bytes()
    found = {}
    offset = data.find(IDENTITY_PREFIX)
    while offset != -1:
        start = offset + len(IDENTITY_PREFIX)
        end = data.find(b'\0', start, start + 512)
        if end == -1:
            raise ValueError(f'{name} has no complete build identity record')
        fields = {}
        for line in data[start:end].decode('utf-8', 'replace').splitlines():
            key, _, value = line.partition('=')
            fields[key] = value
        if tuple(fields) != IDENTITY_FIELDS or not all(fields.values()):
            raise ValueError(f'{name} carries a malformed build identity record')
        found[fields['id']] = fields
        offset = data.find(IDENTITY_PREFIX, start)
    if len(found) != 1:
        raise ValueError(f'{name} carries {len(found)} build identities: {sorted(found)}')
    return next(iter(found.values()))
