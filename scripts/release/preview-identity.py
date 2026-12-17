#!/usr/bin/env python3
# ABOUTME: Validate signed build identity records without executing a packaged program.
# ABOUTME: Keep bundle metadata consistent with the build's app ID, version, profile and channel.
import mmap
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PREFIX = b'\0SPACEPORT_PREVIEW_V1\n'
# The channel a build carries unless the caller names another; packaging, signing
# and verification pass the channel they were given.
DEFAULT_CHANNEL = 'macos-preview'


# Universal Mach-O headers, with 32-bit or 64-bit offsets in either byte order.
FAT_HEADERS = {bytes.fromhex(value) for value in ('cafebabe', 'bebafeca', 'cafebabf', 'bfbafeca')}


def check(binary, version, profile, channel=DEFAULT_CHANNEL):
    with open(binary, 'rb') as stream:
        universal = stream.read(4) in FAT_HEADERS
    if universal:
        archs = subprocess.check_output(['lipo', '-archs', binary], text=True).split()
        if not archs:
            raise ValueError(f'Universal preview executable has no architecture: {binary}')
        with tempfile.TemporaryDirectory() as directory:
            thin = Path(directory) / 'slice'
            for arch in archs:
                subprocess.run(['lipo', binary, '-thin', arch, '-output', thin], check=True)
                check_slice(thin, version, profile, channel)
    else:
        check_slice(binary, version, profile, channel)


def check_slice(binary, version, profile, channel):
    app_id = (ROOT / 'crates/spaceport-gpui/macos-preview-app-id').read_text().strip()
    expected = f'id={app_id}\nversion={version}\nprofile={profile}\nchannel={channel}\n'.encode()
    with open(binary, 'rb') as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        records = []
        offset = data.find(PREFIX)
        while offset != -1:
            start = offset + len(PREFIX)
            end = data.find(b'\0', start, start + 512)
            records.append(data[start:end] if end != -1 else None)
            offset = data.find(PREFIX, start)
        if not records or any(record != expected for record in records):
            raise ValueError(f'Signed binary identity, version, profile or channel mismatch: {binary}')


if __name__ == '__main__':
    try:
        if len(sys.argv) not in (4, 5) or sys.argv[2] not in ('debug', 'release'):
            raise ValueError('Usage: preview-identity.py VERSION debug|release BINARY [CHANNEL]')
        check(sys.argv[3], sys.argv[1], sys.argv[2],
              sys.argv[4] if len(sys.argv) == 5 else DEFAULT_CHANNEL)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
