# Channel qualification: the preview channel against `v20261211.2`, 2026-12-12

Recorded for [megk](https://github.com/2389-research/spaceport/issues/349) (C3,
row `megk` in `docs/notes-backlog-2026-11-26.md`). This note qualifies
the preview channel half of the issue: the channel table validates, the newest
preview release resolves through the table to a real asset whose bytes match
`SHA256SUMS`, and the appcast GitHub actually serves names the same artifact.
The stable-channel half stays deferred; [its gate](#stable-channel) is #325 and
G-RELEASE. Every command below ran on 2026-12-12 against release
[`v20261211.2`](https://github.com/2389-research/spaceport/releases/tag/v20261211.2)
(published 2026-12-11T22:50:08Z), the newest preview at recording time.

## What ran

From a clean checkout at `0b7bed3d8` (`main`):

1. `python3 scripts/release/channels.py` — imported and loaded both channels
   without error (the module is a library; loading is its check).
2. `python3 scripts/release/tests/test_channels.py` — 13 tests, all pass:
   `Ran 13 tests in 0.014s — OK`.
3. `gh release list --limit 30` filtered to prereleases, newest first —
   `v20261211.2`.
4. `channels.load()` → `channel('macos-preview')`, then derived the release
   URL, download page and per-artifact download URL from the table and checked
   each against the live release.
5. Downloaded `SHA256SUMS` and the artifact from the release, then
   `shasum -a 256 --check SHA256SUMS` on the artifact.
6. Fetched the served appcast
   (`https://github.com/2389-research/spaceport/releases/download/macos-preview-feed/appcast.xml`)
   and compared it with the table, then re-downloaded the enclosure URL from
   the appcast itself and compared size and SHA-256 against the release's
   `SHA256SUMS` line.

## Artifact → URL → present → checksum

The table names one download for the preview channel:
`Spaceport-{version}-arm64-apple-darwin.dmg`, kind `signed-macos-preview`,
macos / arm64 / dmg, minimum system version 14.2.

| What | Value |
| --- | --- |
| Release URL | `https://github.com/2389-research/spaceport/releases/tag/v20261211.2` |
| Download URL | `https://github.com/2389-research/spaceport/releases/download/v20261211.2/Spaceport-20261211.2-arm64-apple-darwin.dmg` |
| Asset present on the release | yes |
| `shasum -a 256 --check SHA256SUMS` | `Spaceport-20261211.2-arm64-apple-darwin.dmg: OK` |

## Served appcast against the table

The served appcast carries exactly one item:

| Appcast field | Served value | Table's value |
| --- | --- | --- |
| Channel title | `Spaceport macOS previews` | `appcast_title` — match |
| Item title | `Spaceport 20261211.2 (macOS arm64 preview)` | `appcast_item` template with `version=20261211.2` — match |
| Enclosure file name | `Spaceport-20261211.2-arm64-apple-darwin.dmg` | the download entry's name — match |
| Enclosure length | `36078975` | actual downloaded size `36078975` — match |
| Ed25519 signature | present (`edSignature="qKifHyc6…T6TkHLBg=="`) | signed feed required — match |

Unchanged since signing: the enclosure URL is the same release asset the table
resolves, and its bytes re-verify against `SHA256SUMS` (`OK` above). One
release is listed; the feed names only the newest preview, as designed.

## Release-gate behaviour on the record

The README's "One release a day" rule (no other `v*` tag on the release's own
UTC day) holds on the observed tag list: the tag before `v20261211.2` is
`v20261210.1` (2026-12-10), and the remote carries exactly one `v20261211*`
tag. The accumulate-and-feel thresholds for this release were checked by the
`validate` job of the release workflow itself (16 user-visible commits, 2
`feat`/`perf`, 0 breaking, against the ≥8 / ≥2 floor).

## Stable channel (deferred)

Not observed; no acceptance item closes by prose. `gh release view
macos-stable-feed` still answers *release not found* and no non-prerelease
release exists. The gate is unchanged: creating `macos-stable-feed` and
publishing one production release are #325's work under G-RELEASE
([D74]/[D75]). When it lands, the same two checks run there — the table's
derived URLs resolve, and the served `macos-stable-feed` appcast names the
production artifact — plus the app's `SUFeedURL` equaling the production URL
in `sparkle.json`. Both feed addresses are already configured and checked by
`channels.py`; nothing in this note needs revisiting for them.

## Open owner decisions (unchanged by this note)

- G-RELEASE authorization for the stable feed and a production publication —
  held by #325.
- Windows/Linux download metadata in `channels.json` belongs to #350 (C4);
  the table stays macOS-only here by design (D75).
