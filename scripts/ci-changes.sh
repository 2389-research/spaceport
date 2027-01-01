#!/usr/bin/env bash
# Keep the required PR gate running while skipping native jobs for non-code edits.
# Documentation-only images are excluded by name so any new asset is treated
# as a build input until proven otherwise.
# `.github/workflows/pages.yml` only tests and publishes `landing/`, which no
# build or test here reads, so a landing-only change skips the native jobs; the
# zizmor job still audits it on every run.
#
# Prints `code=` for the native jobs, and `macos_release=` for the macOS
# release builds on pull requests. Those builds
# share one account-wide macOS runner limit with every other macOS job, so they
# run only for what a release build or its CLI suite reads beyond the sources
# the debug checks already compile. The scheduled run of cache-macos.yml covers
# every other change on main. Each path here must also be a `code` path.
set -euo pipefail

if [[ "$EVENT" == workflow_dispatch ]] ||
   [[ ! "$BASE" =~ ^[0-9a-f]{40}$ ]] ||
   ! git cat-file -e "$BASE^{commit}" 2>/dev/null; then
  printf 'code=true\nmacos_release=true\n'
  exit 0
fi

# PRs use their merge base; pushes compare the complete pushed range.
if [[ "$EVENT" == pull_request ]]; then
  BASE="$(git merge-base "$BASE" "$HEAD_SHA")"
fi

# Prints true when any of the pathspecs changed in the range.
changed() {
  if git diff --quiet "$BASE" "$HEAD_SHA" -- "$@"; then
    printf 'false'
  else
    local status=$?
    # A Git error must fail detection, never silently skip required checks.
    [[ "$status" == 1 ]] || exit "$status"
    printf 'true'
  fi
}

code=$(changed \
  crates assets .cargo scripts .github/workflows .github/actions \
  Cargo.toml Cargo.lock NOTICE rust-toolchain.toml rustfmt.toml .rustfmt.toml \
  clippy.toml .clippy.toml justfile mise.toml cliff.toml \
  docs/vibes-fixtures/agent-status.json \
  docs/spaceport/plan/acceptance.json \
  docs/spaceport/evidence/rex-revision-31.json \
  docs/spaceport/evidence/rex-qualification-matrix.json \
  docs/spaceport/evidence/rex-failure-scenarios.json \
  ':(exclude)**/*.md' \
  ':(exclude)assets/social-preview-*' \
  ':(exclude)assets/icons/spaceport-icon-badge.*' \
  ':(exclude).github/workflows/pages.yml')
# The app embeds its skill, compiles crate READMEs into rustdoc, and checks
# documented CLI and Rex harness contracts in native tests.
if [[ "$code" == false ]]; then
  code=$(changed \
    skills/spaceport/SKILL.md \
    docs/cli.md \
    docs/spaceport/evidence/rex-failure-harness.md \
    crates/spaceport-backend/README.md \
    crates/spaceport-chat-protocol/README.md \
    crates/spaceport-client/README.md \
    crates/spaceport-core-client/README.md \
    crates/spaceport-protocol/README.md \
    crates/spaceport-terminal/README.md)
fi

macos_release=$(changed \
  Cargo.toml Cargo.lock .cargo rust-toolchain.toml \
  ':(glob)crates/*/Cargo.toml' ':(glob)crates/*/build.rs' \
  ':(glob)crates/spaceport-gpui/*.rs' \
  crates/spaceport-gpui/src/main.rs crates/spaceport-gpui/src/cli.rs crates/spaceport-gpui/src/cli \
  crates/spaceport-gpui/tests/cli.rs crates/spaceport-gpui/tests/cli crates/spaceport-gpui/tests/support \
  .github/workflows/ci.yml .github/actions)
printf 'code=%s\nmacos_release=%s\n' "$code" "$macos_release"
