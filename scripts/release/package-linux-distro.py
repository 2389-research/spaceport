#!/usr/bin/env python3
# ABOUTME: Repackages one validated Linux archive into the supported distro formats.
# ABOUTME: Keeps installed files and dependency metadata consistent across formats.
"""Repackage the manual Linux archive as .deb, .rpm, and Arch packages.

The packages install the files of Spaceport-VERSION-TARGET.tar.gz under /usr,
with one app command in each package.
Every Linux format ships the same bytes. nfpm (pinned by
install-nfpm.sh) writes each format from one generated configuration.
"""
import argparse
from datetime import datetime, timezone
import importlib.util
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys
import tarfile
import tempfile

MAINTAINER = "2389 Research, Inc. <spaceport@2389.ai>"
ARCHES = {"x86_64-unknown-linux-gnu": "amd64", "aarch64-unknown-linux-gnu": "arm64"}
# (nfpm packager, published extension)
FORMATS = (("deb", "deb"), ("rpm", "rpm"), ("archlinux", "pkg.tar.zst"))
# The desktop entry is installed under the app ID the packaged executable
# reports, so `release_app_id` names it and this set holds everything else.
DESKTOP_DIRECTORY = "share/applications/"
TREE = {
    "bin/spaceport", "bin/sheprd-acp",
    "share/icons/hicolor/scalable/apps/spaceport.svg",
    *(f"share/licenses/spaceport/{name}" for name in (
        "LICENSE", "NOTICE", "LICENSE-octicons", "LICENSE-APACHE", "NOTICE.md",
        "SOUND-NOTICE.md", "THIRD-PARTY-NOTICES.txt")),
}
# The release binary is built on Ubuntu 24.04 and requires GLIBC_2.39. It links
# ALSA, FreeType, Fontconfig, xcb and xkbcommon, and dlopens the Vulkan loader and
# libwayland-client, so those are hard requirements too. A Vulkan driver is
# hardware-specific and therefore only recommended. Clipboard acquisition runs
# wl-paste or xclip in the background rather than blocking the UI event loop.
DEPENDS = {
    "deb": ["libc6 (>= 2.39)", "libgcc-s1", "libasound2t64 | libasound2", "libfreetype6", "libfontconfig1",
            "libxcb1", "libxkbcommon0", "libxkbcommon-x11-0", "libwayland-client0", "libvulkan1",
            "wl-clipboard", "xclip"],
    # Soname requirements resolve on any RPM distribution, not only Fedora.
    "rpm": ["libc.so.6(GLIBC_2.39)(64bit)", *(f"{soname}()(64bit)" for soname in (
        "libgcc_s.so.1", "libasound.so.2", "libfreetype.so.6", "libfontconfig.so.1", "libxcb.so.1",
        "libxkbcommon.so.0", "libxkbcommon-x11.so.0", "libwayland-client.so.0",
        "libvulkan.so.1")), "wl-clipboard", "xclip"],
    "archlinux": ["glibc>=2.39", "gcc-libs", "alsa-lib", "freetype2", "fontconfig", "libxcb", "libxkbcommon",
                  "libxkbcommon-x11", "wayland", "vulkan-icd-loader", "wl-clipboard", "xclip"],
}
RECOMMENDS = {
    "deb": ["mesa-vulkan-drivers | vulkan-icd", "fonts-dejavu-core"],
    "rpm": ["mesa-vulkan-drivers"],
    # Arch splits Mesa's Vulkan drivers by vendor; nfpm writes these as optdepends.
    "archlinux": ["vulkan-radeon", "vulkan-intel"],
}


def check_version(version):
    if not re.fullmatch(r"[1-9][0-9]{7}\.[1-9][0-9]*", version):
        raise ValueError("Version must be YYYYMMDD.COUNTER (no v prefix, counter from 1, no leading zeros)")
    # Stamp entries with the release date so rebuilding one release is repeatable.
    return datetime.strptime(version[:8], "%Y%m%d").replace(tzinfo=timezone.utc)


def release_app_id(binary):
    """The app ID the packaged executable reports, loaded from the packager."""
    spec = importlib.util.spec_from_file_location(
        "release_app_id", Path(__file__).with_name("release-app-id.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.release_app_id(binary)


def extract(archive, prefix, destination):
    """Extract the package's regular files after validating its tree."""
    with tarfile.open(archive) as source:
        members = source.getmembers()
        files = {}
        seen = set()
        for member in members:
            path = PurePosixPath(member.name)
            if path.parts[:1] != (prefix,) or ".." in path.parts or path.is_absolute():
                raise ValueError(f"Unexpected archive entry: {member.name}")
            relative = str(path.relative_to(prefix))
            if relative in seen:
                raise ValueError(f"Duplicate archive entry: {member.name}")
            seen.add(relative)
            if member.isfile():
                files[relative] = member
            elif not member.isdir():
                raise ValueError(f"Archive entry is not a regular file or directory: {member.name}")
        if set(files) != TREE | desktop_entries(files):
            raise ValueError("Archive does not contain the expected Linux tree")
        source.extractall(destination, members=files.values(), filter="data")
    root = destination / prefix
    entry = f"{DESKTOP_DIRECTORY}{release_app_id(root / 'bin/spaceport')}.desktop"
    if entry not in files:
        raise ValueError(f"Archive does not install {entry}")
    return root, TREE | {entry}


def desktop_entries(files):
    """The desktop entries the archive installs, which is exactly one."""
    entries = {name for name in files if name.startswith(DESKTOP_DIRECTORY)}
    if len(entries) != 1:
        raise ValueError(f"Archive installs {len(entries)} desktop entries, not one")
    return entries


def config(version, target, root, tree, mtime):
    contents = [{
        "src": str(root / relative),
        "dst": f"/usr/{relative}",
        "type": "file",
        "file_info": {"mode": 0o755 if relative.startswith("bin/") else 0o644,
                      "mtime": mtime, "owner": "root", "group": "root"},
    } for relative in sorted(tree)]
    return {
        "name": "spaceport",
        "arch": ARCHES[target],
        "platform": "linux",
        "version": version,
        "version_schema": "none",
        "release": "1",
        "mtime": mtime,
        "section": "devel",
        "priority": "optional",
        "maintainer": MAINTAINER,
        "vendor": "Spaceport",
        "homepage": "https://github.com/2389-research/spaceport",
        "license": "Apache-2.0",
        "description": "Native GPUI client for an existing local Herdr daemon.\n"
                       "Herdr itself is not included and must be installed separately.",
        "contents": contents,
        # Keep the build machine's hostname out of the published RPM header.
        "rpm": {"buildhost": "spaceport-release"},
        "archlinux": {"packager": MAINTAINER},
        "overrides": {packager: {"depends": DEPENDS[packager], "recommends": RECOMMENDS[packager]}
                      for packager, _ in FORMATS},
    }


def package(version, target, archive, output_dir, nfpm):
    mtime = check_version(version).isoformat().replace("+00:00", "Z")
    if target not in ARCHES:
        raise ValueError("Unsupported Linux target")
    name = f"Spaceport-{version}-{target}"
    if archive.name != f"{name}.tar.gz" or not archive.is_file():
        raise ValueError(f"Expected the manual archive {name}.tar.gz")
    if not output_dir.is_dir():
        raise ValueError("Existing output directory required")
    outputs = [output_dir.resolve() / f"{name}.{extension}" for _, extension in FORMATS]
    for output in outputs:
        if output.exists() or output.is_symlink():
            raise ValueError(f"Output already exists: {output}")
    with tempfile.TemporaryDirectory(dir=output_dir, prefix=".spaceport-distro.") as temp:
        temp = Path(temp)
        root, tree = extract(archive, name, temp / "tree")
        (temp / "nfpm.json").write_text(
            json.dumps(config(version, target, root, tree, mtime), indent=2))
        # Build every format before publishing any, so a failure leaves no partial set.
        built = []
        for (packager, extension), output in zip(FORMATS, outputs):
            partial = temp / f"package.{extension}"
            subprocess.run([str(nfpm), "package", "--config", str(temp / "nfpm.json"),
                            "--packager", packager, "--target", str(partial)],
                           check=True, stdout=subprocess.DEVNULL)
            built.append((partial, output))
        for partial, output in built:
            if output.exists() or output.is_symlink():
                raise ValueError(f"Output already exists: {output}")
            partial.replace(output)
    return outputs


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    parser.add_argument("target")
    parser.add_argument("archive", type=Path)
    parser.add_argument("output_dir", type=Path)
    parser.add_argument("--nfpm", type=Path, default=Path("nfpm"))
    args = parser.parse_args()
    for output in package(args.version, args.target, args.archive, args.output_dir, args.nfpm):
        print(output)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)
