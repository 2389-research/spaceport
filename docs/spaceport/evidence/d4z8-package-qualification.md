# Package qualification without credentials: Windows and Linux, 2026-12-10

Issue #350 asks which parts of the Windows and Linux packages can be qualified
with no signing credential, and what signing would add. This note records the
first half from the artifacts, CI runs and releases that exist, on base
`aff8f06ac4`. It claims nothing it did not read: every value below comes from a
GitHub run, a release asset, or a file in this tree, and each states its source.
Anything the second half needs is marked "not run".

The evidence is not a fresh build. No package was rebuilt here, and no machine
was given a real install: the container smoke and the Xvfb fixture are CI's
result, read from its logs. A real install on the owner's hardware stays #351's
lane.

## The two runs this record rests on

| Run | Job | When (UTC) | Source | Result |
| --- | --- | --- | --- | --- |
| [48385816948](https://github.com/2389-research/spaceport/actions/runs/48385816948) | [Windows package and installer](https://github.com/2389-research/spaceport/actions/runs/48385816948/job/148596275022) | 2026-12-09 19:26:36 → 19:40:07 | `656ad84c5`, the same commit `v20261209.11` was cut from | success |
| [48387423912](https://github.com/2389-research/spaceport/actions/runs/48387423912) | [qualify (x86_64)](https://github.com/2389-research/spaceport/actions/runs/48387423912/job/148619172941), [qualify (aarch64)](https://github.com/2389-research/spaceport/actions/runs/48387423912/job/148619172831), [publish](https://github.com/2389-research/spaceport/actions/runs/48387423912/job/148622169755) | 2026-12-09 19:59:10 → 20:03:53 | tag `v20261209.11` at `656ad84c5` | success |

One commit therefore covers both platforms: what CI built for Windows and what
[the prerelease](https://github.com/2389-research/spaceport/releases/tag/v20261209.11)
published for Linux come from the same source.

## Windows: what the unsigned route proves

`windows-package` (`.github/workflows/ci.yml:388`) built and smoked the
artifacts with `VERSION=20000101.1` and `TARGET=x86_64-pc-windows-msvc`, and
every step succeeded:

| Step | Observed in the job log |
| --- | --- |
| Test the install script's Start menu shortcut | `Ran 4 tests in 8.704s` / `OK` |
| Build optimized Windows executables | `cargo build --locked --release -p spaceport-gpui -p spaceport-launcher -p spaceport-acp` |
| Smoke-test the optimized executable as the release does | `CLI smoke test passed: target\x86_64-pc-windows-msvc\release\spaceport.exe` |
| Package the Windows zip | `D:\a\spaceport\spaceport\dist\Spaceport-20000101.1-x86_64-pc-windows-msvc.zip` |
| Build the Windows installer | `D:\a\spaceport\spaceport\dist\Spaceport-20000101.1-x86_64-pc-windows-msvc-setup.exe` |
| Install and uninstall the Windows installer | silence: `smoke` prints only on failure |

The same job succeeded on 2026-11-28
([46106485785](https://github.com/2389-research/spaceport/actions/runs/46106485785/job/140860433588),
`5358a691c`) with the identical step list; `git diff 5358a691c..HEAD --
.github/workflows/ci.yml` shows the job block unchanged since, so the older link
is not a stale recipe. Two runs two weeks apart, one recipe.

What `windows-installer.py smoke` (with no `--signed`) enforces, read from
`check_installation`, `check_reinstall` and `uninstall`:

- Install to a scratch `/DIR=`, then every packaged executable and
  `licenses\THIRD-PARTY-NOTICES.txt` present.
- `spaceport.exe` is a console subsystem (3) and `spaceport-launcher.exe` a GUI
  one (2), and the installed `spaceport.exe --build-info` prints a `worktree=`
  record through a pipe.
- The installed exe's `FileDescription`, the Start menu shortcut's
  `System.AppUserModel.ID` and the shortcut's target are exactly
  `Spaceport`, the `AppUserModelID` define, and the launcher's path.
- The app ID the executable carries in its build record equals that define —
  `embedded_app_id() != app_user_model_id()` fails the run.
- The app directory is on the user `PATH`, the Uninstall entry is listed by
  Settings and points at `unins000.exe`, and the installer registered no
  startup entry of its own.
- A reinstall keeps the startup entry `launch_at_login.rs` writes, with its
  disabled state intact, and does not create the inherited `Herdr UI` value.
- Install and uninstall change no URL handler the installation does not own.

Read-only conformance checks against the identity table, for the same tree:

| Claim | Where verified |
| --- | --- |
| AppId `{62B8722B-1FA2-48E0-9609-46AA5D431983}` | `scripts/release/spaceport.iss:52`, pinned by `tests/test_windows_package.py:124` and `tests/test_rebrand_compatibility.py:32` |
| Publisher `2389 Research, Inc.` | `spaceport.iss:57`, `windows_resource.rs:22` (`CompanyName`) |
| Product/FileDescription `Spaceport` | `windows_resource.rs:19`, `spaceport.iss:34` |
| `%LOCALAPPDATA%\Programs\Spaceport` | `spaceport.iss:62` (`DefaultDirName`) |
| AppUserModelID `spaceport.development` | `spaceport.iss:45`; the build record carries `crates/spaceport-gpui/development-app-id`, whose only value is `spaceport.development`, for any build that asked for no preview or production identity (`preview_identity::select`) |

Nothing sets `ARTIFACT_SIGNING_ENDPOINT`, `ARTIFACT_SIGNING_ACCOUNT`,
`ARTIFACT_SIGNING_PROFILE`, an Azure OIDC login, `--sign` or `--signed` in
`.github/workflows/`: `grep -rn "azure\|oidc\|--sign\|--signed"
.github/workflows/` returns nothing. `test-release-security.py` (3 tests) passed
here on 2026-12-10 and keeps signing credentials out of every job.

### The Windows gap this record cannot close

The job uploads no artifact — its `windows-package` step list has no
`upload-artifact` — so the zip and Setup.exe it smokes are discarded with the
runner. No release carries a Windows asset either: `gh api
repos/2389-research/spaceport/releases?per_page=100 --paginate` over all 43
releases returns no asset name matching `windows`. Windows packages therefore
exist only as a CI event, at the synthetic version `20000101.1`. "Installs and
removes from a published release" is true for Linux and **not run** for Windows,
because nothing publishes one. Whether Windows packages join the release route
is an open owner decision in #350, so this note does not invent one.

## Linux: what the unsigned route proves

`linux-preview.yml` matched tag `v20261209.11` to `656ad84c5`, passed
`ci-gate` on that commit's full CI, and published these assets. Sizes and
digests are GitHub's own record for each asset (`gh release view
v20261209.11 --repo 2389-research/spaceport --json assets`).

| Asset | Bytes | SHA-256 |
| --- | --- | --- |
| `Spaceport-20261209.11-x86_64-unknown-linux-gnu.tar.gz` | 33,365,464 | `49d31c03a0a3a0866dd478b78fb3064352e983045eb299606f325e5a7032d276` |
| `Spaceport-20261209.11-x86_64-unknown-linux-gnu.deb` | 33,836,392 | `35008bba3be554236dfdd9330c543b03e3beea30542f2eedf6f350cbf3881aa3` |
| `Spaceport-20261209.11-x86_64-unknown-linux-gnu.rpm` | 34,744,593 | `d5d4fb12fb9a418d3e5821300aa6b4923afe85571e76d5611220e708a574b3e0` |
| `Spaceport-20261209.11-x86_64-unknown-linux-gnu.pkg.tar.zst` | 32,156,439 | `2f375460005b84e3d4cc8fa6f789fdf4cef75c23812ca8c14f8635c3cc3c11d5` |
| `Spaceport-20261209.11-aarch64-unknown-linux-gnu.tar.gz` | 34,059,308 | `75edf718ae986ee4190a4d934ec3e2ccda205e8d7b1782fc8be840e10c64ec3f` |
| `Spaceport-20261209.11-aarch64-unknown-linux-gnu.deb` | 34,842,296 | `6f585bddc47d6144ed8c18f8d5c7297164c265fdaeacc38d6e5c4828c6d6e530` |
| `Spaceport-20261209.11-aarch64-unknown-linux-gnu.rpm` | 35,612,744 | `8299188071048a165fba37bd85e901dc231fcd91613c6fb82e6a651ecebf4a57` |
| `Spaceport-20261209.11-aarch64-unknown-linux-gnu.pkg.tar.zst` | 31,680,055 | `ea705d8f5fd8f20a2e450dfcfbb650101b777b4ae3db6621853fdff097db38bf` |
| `Spaceport-20261209.11-arm64-apple-darwin.dmg` | 34,379,728 | `8a0c60ab815704b1bf1c05241ce2004e24eb3e72b53eee7c9e7cd3c4a7cc2124` |
| `SHA256SUMS` | 483 | `65f95a0d03ad3ae918f87f95258cb3952133dd77f2e360fbdb99640d7412559b` |

The `qualify` job installs each format by its own distro's tooling inside a
digest-pinned container and runs `smoke-linux-packages.sh`, which for every
container runs `/usr/bin/spaceport --help` and `/usr/bin/sheprd-acp --help`,
requires both to be root-owned regular files (no symlinks), requires no
`/usr/bin/herdr-gpui` and no `/usr/bin/sheprd`, fails on any `ldd` line saying
"not found", requires `libvulkan.so.1` and `libwayland-client.so.0` in
`ldconfig -p`, and requires the desktop entry, the hicolor icon and
`THIRD-PARTY-NOTICES.txt` installed. Then it removes the package and requires
both binaries gone. Observed, from the two job logs:

| Target | Formats installed, with the pinned image digest | Result |
| --- | --- | --- |
| x86_64 | `.deb` on `ubuntu:24.04` `008173c2…`, `.deb` on `debian:trixie` `9cc08002…`, `.rpm` on `fedora:42` `99e203b8…`, `.pkg.tar.zst` on `archlinux:latest` `f3691b4d…` | 4 runs, job success |
| aarch64 | `.deb` on `ubuntu:24.04`, `.deb` on `debian:trixie`, `.rpm` on `fedora:42` | 3 runs, job success |

The distro queries in the same script also matched: `dpkg-query -W spaceport` =
`20261209.11-1` and `dpkg-query -S /usr/bin/spaceport` = `spaceport:
/usr/bin/spaceport`; `rpm -q --qf '%{VERSION}-%{RELEASE}'` = `20261209.11-1` and
`rpm -qf /usr/bin/spaceport` = `spaceport`; `pacman -Q spaceport` = `spaceport
20261209.11-1`. Arch was skipped on aarch64 by the script's own rule, since
official Arch images are x86_64-only.

The x86_64 `qualify` job additionally ran the native saved-state fixture
against `/usr/bin/spaceport` through `SPACEPORT_TEST_GUI`, and it passed:

```
test saved_state::recovery::native_saved_state_recovery ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 24 filtered out; finished in 12.17s
```

The packaging path also runs before a tag exists: `package-check` built,
packaged and checksummed the same four formats for x86_64 as `VERSION
20261210.1` on branch `fix/478` (PR #488)
([48478552007](https://github.com/2389-research/spaceport/actions/runs/48478552007/job/148920061159)),
every step success, 2026-12-10 05:18:39 → 05:29:37. That is the belt #479
added (`package-check:` arrives with `ce211de55`) so a packaging defect costs a
PR rather than a version tag.

The installed tree is pinned once, in `scripts/release/package-linux-distro.py`
(`TREE`, `DEPENDS`, `RECOMMENDS`): `/usr/bin/spaceport`, `/usr/bin/sheprd-acp`,
`share/applications/spaceport.development.desktop`,
`share/icons/hicolor/scalable/apps/spaceport.svg` and seven license files — no
legacy aliases — with the GLIBC 2.39 floor and the ALSA/FreeType/Fontconfig/xcb/
xkbcommon/wayland/Vulkan dependencies declared per format. The desktop entry's
`StartupWMClass=spaceport.development` is pinned by
`crates/spaceport-gpui/src/constants/tests.rs:89`; the Nix route installs the
same `scripts/release/spaceport.desktop` and runs `desktop-file-validate` on it
(`flake.nix:111`).

### Defect found while collecting this: the published checksum list covers one architecture

Each `build` leg writes its own four-line `SHA256SUMS`, and `publish` calls
`upload_assets` twice with `--clobber`, so the aarch64 file replaces the x86_64
one as the single release asset. Read from the publish job log: the x86_64 leg
verified its own four files `OK`, the aarch64 leg verified its own four files
`OK`, and both uploaded `SHA256SUMS`. The result is that the published file
names only aarch64 assets, on this tag and the one before it:

```
$ curl -sSL https://github.com/2389-research/spaceport/releases/download/v20261209.11/SHA256SUMS | awk '{print $2}'
Spaceport-20261209.11-aarch64-unknown-linux-gnu.tar.gz
Spaceport-20261209.11-aarch64-unknown-linux-gnu.deb
Spaceport-20261209.11-aarch64-unknown-linux-gnu.rpm
Spaceport-20261209.11-aarch64-unknown-linux-gnu.pkg.tar.zst
```

`v20261209.10` prints the same four aarch64 names. So the acceptance step
"`sha256sum -c SHA256SUMS`" verifies aarch64 downloads and cannot verify an
x86_64 one; the x86_64 digests exist only in the GitHub asset metadata above.
No test guards this: `test_macos_preview.py:285` asserts the macOS route's
publish mentions `SHA256SUMS`, and nothing asserts the Linux file covers both
architectures. The bytes themselves were verified at publish time and match
GitHub's recorded digests — this is a release-metadata defect, not a corrupt
download, and it must be fixed before a detached signature would be worth
anything, since signing that file signs half a release. It is recorded here
rather than fixed because #350 carries no ruling on the release route's shape.

## What none of this proves

- No real machine install for either platform. Container smoke and Xvfb are not
  an install; the side-by-side run on hardware is #351.
- Windows never ran from a published artifact (see the Windows gap above), never
  installed to its default `%LOCALAPPDATA%\Programs\Spaceport` (the smoke forces
  `/DIR=`), never met an actual inherited Sheprd installation, and never had
  Launch at login switched from the app's own Settings. The smoke simulates that
  entry in the registry and requires it to survive an upgrade. No Windows run
  captured bytes or a screenshot of Settings or Programs and Features.
- No Windows artifact was retained, so nothing here can be re-verified from the
  downloaded zip or Setup.exe, and the log shows the smoke step's exit status
  only: `smoke` prints nothing when it passes.
- The Linux archives (`*.tar.gz`) are published but installed by nothing: the
  smoke covers the three distro formats only. aarch64 has no native fixture run
  (the step is gated to x86_64), and the aarch64 packages were never installed
  on a real Arm host.
- `desktop-file-validate` ran only in the Nix derivation, on the same source
  file, not on the nfpm packages' installed copy.
- No signature, checksum signature, timestamp or key exists for any of these
  artifacts on either platform. That is by decision: D77 publishes the Linux
  packages unsigned, and D61 defers Windows signing.

## Once credentials exist: the exact steps, all not run

Windows needs an Azure Artifact Signing endpoint, account and certificate
profile, plus an Azure CLI login from OIDC, in a protected job. The scripts that
consume them already exist and are tested; no workflow calls them.

1. A protected `windows-signing` job sets `ARTIFACT_SIGNING_ENDPOINT`,
   `ARTIFACT_SIGNING_ACCOUNT` and `ARTIFACT_SIGNING_PROFILE` and logs in through
   Azure OIDC. `windows-sign-file.ps1` refuses to run unless all three are set
   and allows only the Azure CLI credential.
2. `python scripts/release/windows-signing.py unpack
   dist/Spaceport-$VERSION-x86_64-pc-windows-msvc.zip "$RUNNER_TEMP/sign"` — it
   prints the tree root holding `spaceport.exe`, `spaceport-launcher.exe` and
   `sheprd-acp.exe`.
3. Sign each of those three through `windows-sign-file.ps1` (SHA-256 digest,
   RFC 3161 timestamp from `http://timestamp.acs.microsoft.com`); it re-reads
   each file with `Get-AuthenticodeSignature` and throws unless the status is
   `Valid` and a timestamp signer certificate is present.
4. `python scripts/release/windows-signing.py repack
   dist/Spaceport-$VERSION-x86_64-pc-windows-msvc.zip "$RUNNER_TEMP/sign/<root>"
   dist-signed` — it refuses any change beyond an appended or replaced
   certificate table, so signing cannot alter what was built and smoked.
5. `python scripts/release/windows-installer.py build --sign VERSION TARGET
   dist-signed/Spaceport-$VERSION-x86_64-pc-windows-msvc.zip dist-signed ISCC` —
   `--sign` points ISCC at `windows-sign-file.ps1`, which signs Setup.exe and
   the uninstaller it embeds.
6. `python scripts/release/windows-signing.py verify --subject "<expected
   subject>" dist-signed/<zip> dist-signed/<setup.exe>` — requires a valid,
   RFC 3161-timestamped signature from exactly one signer, optionally that
   subject, on the zip's executables and on the installer.
7. `python scripts/release/windows-installer.py smoke --signed
   dist-signed/<setup.exe>` — the unsigned smoke plus the same signature checks
   over the installer, the installed executables and `unins000.exe`.
8. Record `signtool verify /pa /all` output per file. Nothing in this repository
   runs `signtool`: both scripts verify through PowerShell
   `Get-AuthenticodeSignature`, and `signtool` would be an added record, not an
   existing step.

Windows signing adds a verifiable publisher on Setup.exe, the uninstaller and
the zip tree, so SmartScreen and enterprise policy can attribute the download
to 2389 Research, Inc. It is gated by D61, which defers Windows signing; the
mechanism and the credential holder stay an open owner decision in #350.

Linux needs a signing key and a published public key, which do not exist. There
is no `gpg`, `minisign` or `signify` step in `scripts/` or `.github/` for
release artifacts, so this is the one place a script has to be written rather
than called:

1. Fix the `SHA256SUMS` clobber above so one file names all eight assets.
2. In the `publish` job, after `sha256sum -c SHA256SUMS` and before
   `gh release upload`, write `SHA256SUMS.asc` (or `.minisig`) over
   `SHA256SUMS` with a key held in a protected environment, and upload the
   signature beside the assets.
3. Publish the public key in the repository and the release notes, then verify
   by downloading a release asset on a machine that never saw the key's origin:
   `sha256sum -c SHA256SUMS` and the signature check must both pass before the
   install steps in this note are trusted.
4. Keep package and repository metadata signing out of #350: D77 leaves them to
   the Linux update route under G-RELEASE.

Linux signing adds proof that a download came from this project's publisher
rather than from whoever controls a mirror. It is gated by D77 (unsigned
preview packages are the published form) and G-RELEASE (package and repository
signing arrive with the update route).

## Validation of this note

| Command | Result |
| --- | --- |
| `python3 scripts/release/test-release-security.py` | passed, 3 tests |
| `python3 -m unittest discover -s scripts/release/tests -p 'test_windows*'` | passed, 28 tests |
| `python3 -m unittest discover -s scripts/release/tests -p 'test_linux*'` | passed, 21 tests, 1 skip (`test_real_nfpm_writes_each_format`, needs `HERDR_TEST_NFPM`) |
| `just check-conventions`, `just check-file-size`, `just check-sorted`, `just format-check` | passed |

No Cargo build ran: this change is one Markdown file and builds nothing.
