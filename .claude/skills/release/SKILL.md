---
name: release
description: Publish a Spaceport v* preview release. Use when the user asks to cut, push, ship, or publish a release or preview, or to check one that is already running. Covers the tagged fan-out: macOS signed preview, Linux packages preview, and the iOS TestFlight and Android builds chained by workflow_run after the macOS preview succeeds. No other release route exists in this fork.
---

# Releasing Spaceport

A `vYYYYMMDD.COUNTER` tag fans out to the preview release routes. The full
reference is `scripts/release/README.md`; read its macOS previews, Linux
packages, Android APK and iOS TestFlight sections before a release.

| Workflow | Trigger | Result |
| --- | --- | --- |
| `macos-preview.yml` ("macOS signed preview", D61, D64, D65) | push of a `v*` tag, or `workflow_dispatch` on `main` | Signs and notarizes a macOS arm64 preview, publishes the tag's GitHub prerelease with the DMG and `SHA256SUMS`, then publishes the signed Sparkle feed to the fixed `macos-preview-feed` release |
| `linux-preview.yml` ("Linux packages preview", D77) | push of a `v*` tag, `workflow_dispatch` on `main`, or a pull request touching packaging paths | Builds and qualifies x86_64 and aarch64 `.tar.gz`, `.deb`, `.rpm` and Arch `pkg.tar.zst` packages, and adds them and `SHA256SUMS` to the same prerelease; refuses a version already reserved by a Linux-packages run |
| `ios-testflight.yml` ("iOS TestFlight") | `workflow_run` on a completed successful push run of `macOS signed preview`; also `workflow_dispatch` on `main` (inputs `version` and optional `tag`) | Signs the mobile app and uploads it to TestFlight; on a tag run, attaches the `.ipa`, its checksum and upload receipt to the tag's release |
| `android-release.yml` ("Android release APK") | `workflow_run` on a completed successful push run of `macOS signed preview` | Builds a signed APK when the Android sources changed since the last APK release, uploads the Play bundle to the internal track, and attaches the APK to the tag's release |

The `workflow_run` jobs check the repository, push event and success
conclusion, and run with ref `main` rather than the tag; the `ios-testflight`,
`android-release` and `play-internal` environments must allow `main`. Manual
runs on `main` of the macOS and Linux workflows (`workflow_dispatch` with an
exact commit SHA and version) upload workflow artifacts and publish nothing.
The iOS manual `workflow_dispatch` on `main` is not a dry run: it takes
`version` and an optional `tag`, and the sign job uploads the build to
TestFlight even without a tag; with a tag it also attaches the `.ipa`,
checksum and receipt to that release. Android has no manual dispatch. A pull
request runs only the Linux `package-check` job, which reserves and publishes
nothing. Do not invent a route or input the workflows do not implement.

The inherited upstream production route is gone: `just release`,
`just release-beta`, `just release-promote`, the upstream release and
promotion workflows, Homebrew, winget, and the release verification and GPG
signing recipes were deleted. Restore them from git history only when the
general release gate opens (`docs/spaceport/plan/gaps.json`). Do not improvise
a replacement.

A preview goes out to real users: installed previews update through Sparkle.
Never push a release tag that the owner did not ask for.

## Preconditions

| Precondition | How to check |
| --- | --- |
| The commit belongs to `main` | `git merge-base --is-ancestor <sha> origin/main` |
| Main CI completed successfully on that exact commit | `gh run list --repo 2389-research/spaceport --workflow ci.yml --commit <sha>` |
| The version is unused, even by a failed run | `gh run list --repo 2389-research/spaceport --workflow macos-preview.yml` and `--workflow linux-preview.yml` |
| The release gate allows the version | `just release-gate VERSION` (see "The release gate" in `scripts/release/README.md` for what counts and the stated override) |
| You can push to the repository: any collaborator may cut a preview | `gh api repos/2389-research/spaceport --jq .permissions.push` |

The workflows enforce every check they can see and refuse otherwise; GitHub
enforces write access. A failed check is a stop, not something to work around.

## Show what will ship

Commit subjects are the release notes. Show them to the owner first:

```sh
just changelog-unreleased   # the commits since the last tag
just changelog              # the whole generated changelog
```

Both need `git-cliff` locally (`cargo install --locked --version 2.12.0 git-cliff`).
The workflows generate the published notes themselves from conventional commits
(the macOS route uses `scripts/release/generate-changelog.sh --macos-preview`).
Do not hand-write notes or edit a published body: fix the commit subjects
instead.

## Tag and push

Versions are `YYYYMMDD.COUNTER`: the UTC date and a same-day counter that
starts at 1. Pick the next unused one, then push one annotated tag:

```sh
git tag -a v20261110.6 FULL_MAIN_COMMIT_SHA -m 'Spaceport macOS preview 20261110.6'
git push origin refs/tags/v20261110.6
```

The push runs the macOS signed preview and the Linux packages preview against
one tag and one release: macOS publishes the DMG and `SHA256SUMS` to a GitHub
prerelease and replaces `appcast.xml` on the fixed `macos-preview-feed`
release, while Linux adds its packages to that same prerelease. When the macOS
run succeeds, iOS TestFlight and Android chain off it by `workflow_run`. The
artifact name, release title and appcast text the preview publishes are the
`macos-preview` entries in `scripts/release/channels.json`; the feed address is
in `scripts/release/sparkle.json`. Only the preview channel is published: the
`production` entries describe a release no route builds or signs yet.

## Watch the run

```sh
gh run list --repo 2389-research/spaceport --workflow macos-preview.yml --limit 5
gh run list --repo 2389-research/spaceport --workflow linux-preview.yml --limit 5
gh run view <run-id> --repo 2389-research/spaceport --json status,conclusion,jobs
```

iOS and Android appear as separate runs after the macOS preview succeeds:
`--workflow ios-testflight.yml` and `--workflow android-release.yml`.

The signing job uses the protected `macos-preview` environment. A job in
`waiting` may be waiting for a runner or for that environment; read the run
before telling the owner which.

A local `gh run watch` that dies on a network error says nothing about the run.
Re-check with `gh run view`.

## After a failure

Never rerun the workflow, and never move or delete a used tag to force another
submission. A used version stays used on both preview routes, even when the run
failed before signing. Inspect the retained notarization receipts, fix the
cause, and release a new version.

## Before touching release machinery itself

```sh
just release-check    # bash -n, mocked release tests, CI contract tests, actionlint, zizmor
```

It dispatches and publishes nothing. `just dmg VERSION` builds a local signed
and notarized preview DMG with the installed identity, and also publishes
nothing.

## Never

- Push a release tag the owner did not ask for.
- Reuse, move, or delete a version tag.
- Report success from a queue state, or failure from a dead watcher.
- Run an inherited upstream publish or install route.
- Edit the vendored protocol crate, the workflow pins, or `NOTICE.md` as
  incidental release cleanup.
