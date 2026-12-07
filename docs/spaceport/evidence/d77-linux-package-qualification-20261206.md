# Package qualification: the D77 Linux route on a real distro, 2026-12-06

Host `tinyboi`, Fedora 44 (Forty Four), kernel 7.3.7-200.fc44.x86_64, x86_64.
Spaceport source at `e348bd123b` (maintainer fix applied before packaging).
Runtime: Herdr `0.9.5` `herdr-linux-x86_64` via `HERDR_TEST_BINARY`,
digest-verified by the fixture. This record covers the package route
([D77](../plan/decisions.json)): build → archive → nfpm packages → install by
the distro's own tooling → native fixture against the installed binary.

## What ran

All steps executed on the target distro itself, not a container:

1. `cargo build --locked --release -p spaceport-gpui -p spaceport-acp`
2. `python3 scripts/release/generate-notices.py /tmp/notices.txt`
   (cargo-about 0.9.2, freshly installed)
3. `bash scripts/release/package-linux.sh 20261206.1 x86_64-unknown-linux-gnu
   target/release/spaceport /tmp/dist /tmp/notices.txt`
4. `install-nfpm.sh` (nfpm 2.48.0, pinned digest verified)
5. `package-linux-distro.py` → `.deb` (35M), `.rpm` (36M), `.pkg.tar.zst` (32M)
6. `sudo dnf install` — **Fedora 44's resolver accepted every declared
   dependency**; no soname or package-name complaints.

## Verification of the installed package

`rpm -qi spaceport`:

| Field | Value |
| --- | --- |
| Name / Version / Release | `spaceport` / `20261206.1` / `1` |
| Architecture | `x86_64` |
| License | `Apache-2.0` |
| Packager | `2389 Research, Inc. <spaceport@2389.ai>` |
| Vendor | `Spaceport` |
| URL | `https://github.com/2389-research/spaceport` |

`rpm -ql spaceport` — exact tree, no legacy paths:
`/usr/bin/spaceport`, `/usr/bin/sheprd-acp`,
`/usr/share/applications/spaceport.development.desktop`,
`/usr/share/icons/hicolor/scalable/apps/spaceport.svg`,
`/usr/share/licenses/spaceport/{LICENSE,LICENSE-APACHE,LICENSE-octicons,NOTICE,NOTICE.md,SOUND-NOTICE.md,THIRD-PARTY-NOTICES.txt}`.

`spaceport --help` exits clean ("CLI ok"). `spaceport --version` correctly
refuses: the CLI is command-based and has no version flag.

## The native qualification against the installed binary

```
SPACEPORT_TEST_GUI=/usr/bin/spaceport SPACEPORT_SAVED_STATE_EVIDENCE=/tmp/pkg-evidence/native \
HERDR_TEST_BINARY=~/qualification/herdr HERDR_TEST_TMPDIR=/tmp \
cargo test --locked -p spaceport-gpui --all-features --test live_gui \
  saved_state::recovery::native_saved_state_recovery -- --ignored --exact --nocapture --test-threads=1

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 24 filtered out; finished in 8.89s
```

`SPACEPORT_TEST_GUI` (landed in `69379c4ede`) made both the fixture's GUI and
its control CLI drive `/usr/bin/spaceport` — the package's own bytes — rather
than the source build. The installed package passed the same state-recovery
journey the CI qualify job runs. Same expected Mesa DRI3 software-render notes
as every Xvfb run.

## What this record does not prove

- The `.deb` and `.pkg.tar.zst` built identically but were not installed on a
  Debian/Ubuntu or Arch host; the container smoke in CI covers them.
- The workflow itself has not run on a real tag yet; its first run is the
  end-to-end gate.
- The aarch64 packages are unexercised on hardware.
