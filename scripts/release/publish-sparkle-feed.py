#!/usr/bin/env python3
"""ABOUTME: Publish one signed channel's feed only after its immutable release is verified.
ABOUTME: Keep the marker tag fixed and reject missing, unsigned or regressing feeds.
"""

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile

COMMON = importlib.util.spec_from_file_location("release_common", Path(__file__).with_name("_release_common.py"))
common = importlib.util.module_from_spec(COMMON)
COMMON.loader.exec_module(common)
SPEC = importlib.util.spec_from_file_location("sparkle_feed", Path(__file__).with_name("sparkle-feed.py"))
feed = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(feed)
CHANNELS = importlib.util.spec_from_file_location("channels", Path(__file__).with_name("channels.py"))
channels = importlib.util.module_from_spec(CHANNELS)
CHANNELS.loader.exec_module(channels)
REPO = "2389-research/spaceport"
DEFAULT_CHANNEL = "macos-preview"
# Each channel's fixed marker release carries that channel's own words. The
# preview strings are the ones its published marker already carries.
FEED_MARKERS = {
    "macos-preview": {
        "title": "macOS preview update feed",
        "notes": "Signed update metadata for Spaceport macOS previews. "
                 "Install the current version from its dated release.\n",
    },
    "production": {
        "title": "macOS release update feed",
        "notes": "Signed update metadata for Spaceport macOS releases. "
                 "Install the current version from its dated release.\n",
    },
}


def publish(source, expected_sha, name=DEFAULT_CHANNEL):
    if not common.is_commit(expected_sha):
        raise ValueError("Full expected source SHA required")
    channel = channels.channel(name)
    marker_tag = channel.feed_release
    config = json.loads(feed.CONFIG.read_text())
    data = feed.read_feed(source)
    item = feed.parse(data, config, name)
    if source.name != "appcast.xml":
        raise ValueError("Feed must be named appcast.xml")
    history = common.gh("api", "--paginate", "--slurp", f"repos/{REPO}/releases?per_page=100")
    if len(history) > 8 * 1024 * 1024:
        raise ValueError("Published release history exceeds size bound")
    pages = json.loads(history)
    if not isinstance(pages, list) or any(not isinstance(page, list) for page in pages):
        raise ValueError("Malformed release history")
    releases = [release for page in pages for release in page if not release["draft"]]
    marker = next((release for release in releases if release["tag_name"] == marker_tag), None)
    version_release = next((release for release in releases
                            if release["tag_name"] == "v" + item["version"]), None)
    if version_release is None:
        raise ValueError(f"Referenced {channel.name} release is not published")
    if version_release["prerelease"] != channel.prerelease:
        expected = "a prerelease" if channel.prerelease else "a published release"
        raise ValueError(f"Referenced {channel.name} release must be {expected}")
    # A moved version tag cannot redirect a pre-signed feed to different source.
    tag_sha = common.gh("api", f"repos/{REPO}/commits/v{item['version']}", "--jq", ".sha").decode().strip()
    if tag_sha != expected_sha:
        raise ValueError("Published version tag does not match expected source")
    with tempfile.TemporaryDirectory(prefix="spaceport-publish-feed-") as temporary:
        root = Path(temporary)
        previous = None
        if marker is not None:
            feeds = [asset for asset in marker["assets"] if asset["name"] == "appcast.xml"]
            if len(feeds) != 1 or not 0 < feeds[0]["size"] <= feed.MAX_FEED:
                raise ValueError(f"Missing or oversized existing {channel.name} feed asset")
            # An existing marker with a lost asset is an incident, not bootstrap.
            common.gh("release", "download", marker_tag, "--repo", REPO, "--pattern", "appcast.xml",
                      "--dir", str(root))
            previous = feed.read_feed(root / "appcast.xml")
        feed.publication_version(data, previous, config,
                                 [release["tag_name"] for release in releases], name)
        archive = root / item["url"].rsplit("/", 1)[-1]
        assets = [asset for asset in version_release["assets"] if asset["name"] == archive.name]
        if (len(assets) != 1 or assets[0]["browser_download_url"] != item["url"]
                or assets[0]["size"] != item["length"]):
            raise ValueError("Published archive asset mismatch")
        common.gh("release", "download", "v" + item["version"], "--repo", REPO,
                  "--pattern", archive.name, "--dir", str(root))
        feed.verify_archive(item, archive, config["public_key"])
        with archive.open("rb") as opened:
            digest = hashlib.file_digest(opened, "sha256").hexdigest()
        if assets[0].get("digest") != "sha256:" + digest:
            raise ValueError("Published asset digest mismatch")
        if marker is None:
            marker_text = FEED_MARKERS[channel.name]
            notes = root / "feed-notes.txt"
            notes.write_text(marker_text["notes"])
            # The fixed tag is created once. It is never moved or overwritten.
            # The marker is a prerelease in both channels, so it never becomes
            # GitHub's latest release or takes a download link from the release
            # it describes.
            common.gh("release", "create", marker_tag, str(source.resolve()), "--repo", REPO,
                      "--target", expected_sha, "--prerelease", "--title", marker_text["title"],
                      "--notes-file", str(notes))
        else:
            # GitHub replaces assets using delete/upload, so a brief unavailable
            # feed is possible. Signature verification makes that fail closed.
            common.gh("release", "upload", marker_tag, str(source.resolve()), "--repo", REPO, "--clobber")
        verified = root / "published"
        verified.mkdir()
        common.gh("release", "download", marker_tag, "--repo", REPO, "--pattern", "appcast.xml",
                  "--dir", str(verified))
        if feed.read_feed(verified / "appcast.xml") != data:
            raise ValueError("Published feed bytes do not match the signed artifact")
    print(f"Published signed {channel.name} feed for {item['version']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("feed", type=Path)
    parser.add_argument("expected_sha")
    parser.add_argument("--channel", default=DEFAULT_CHANNEL,
                        help=f"release channel whose fixed feed is published; default {DEFAULT_CHANNEL}")
    args = parser.parse_args()
    try:
        publish(args.feed, args.expected_sha, args.channel)
    except (ValueError, OSError, KeyError, subprocess.SubprocessError) as error:
        parser.exit(1, f"Cannot publish Sparkle feed: {error}\n")


if __name__ == "__main__":
    main()
