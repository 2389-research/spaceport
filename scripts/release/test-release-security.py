#!/usr/bin/env python3
# ABOUTME: Checks CI trust gates and shipped dependency targets offline.
# ABOUTME: Keeps platform build, test, and signing contracts explicit.
"""Offline CI workflow and dependency-target contract tests."""

from pathlib import Path
import re
import sys
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.dont_write_bytecode = True

# Workflows use fixed Blacksmith labels and GitHub's Windows ARM64 and Xcode
# images. A new runner is a reviewed edit here, never a label an event supplies.
FIXED_RUNNERS = frozenset({
    "blacksmith-4vcpu-ubuntu-2404",
    "blacksmith-4vcpu-ubuntu-2404-arm",
    "blacksmith-4vcpu-ubuntu-2604",
    "blacksmith-4vcpu-windows-2025",
    "blacksmith-6vcpu-macos-15",
    "windows-11-arm",
    "xcode-27",
})
# The only indirection allowed: a fixed matrix entry, never a workflow input.
MATRIX_RUNNERS = frozenset({"${{ matrix.platform.runner }}", "${{ matrix.runner }}"})


class ReleaseTargets(unittest.TestCase):
    def test_ci_platform_checks_keep_required_gate(self):
        workflow = (ROOT / ".github/workflows/ci.yml").read_text()
        sections = re.split(r"^  ([a-z-]+):\n", workflow.split("\njobs:\n", 1)[1], flags=re.M)
        jobs = dict(zip(sections[1::2], sections[2::2]))
        for name, job in jobs.items():
            self.assertIn("github.repository == '2389-research/spaceport'", job)
            self.assertNotIn("sheprd-labs/sheprd", job, name)
            self.assertNotIn("github.actor", job, name)
            if name != "build-macos":
                condition = " ".join(re.search(r"^    if: >-\n((?:      .*\n)+)", job, re.M)[1].split())
                self.assertIn("github.ref == 'refs/heads/main'", condition, name)
            self.assertNotIn("secrets.", job, name)
        # Keeps every main cache inside the repository's 10 GB cache budget.
        self.assertIn("\nenv:\n  CARGO_PROFILE_DEV_DEBUG: '0'\n\njobs:\n", workflow)
        self.assertIn("    needs: [checks, windows, windows-native, windows-package, build-macos, commits]\n",
                      jobs["checks-passed"])
        self.assertIn('test "$COMMITS" = success || exit 1', jobs["checks-passed"])
        self.assertIn('test "$RESULT" = success || exit 1', jobs["checks-passed"])
        self.assertIn('test "$CODE" = false && test "$RESULT" = skipped || exit 1', jobs["checks-passed"])
        for name in ("checks", "windows", "build", "build-macos"):
            self.assertIn("needs.commits.outputs.code == 'true'", jobs[name])
            self.assertIn("needs: [zizmor, commits]", jobs[name])
        self.assertIn("WINDOWS: ${{ needs.windows.result }}", jobs["checks-passed"])
        self.assertIn("          fetch-depth: 0\n", jobs["commits"])
        self.assertIn("python3 scripts/release/check-commit-messages.py range", jobs["commits"])
        # Each platform keeps the name the release gate requires and runs it on
        # a fixed provider label; the mapping itself is test_ci_policy's.
        for name in ("macos-15", "ubuntu-24.04", "ubuntu-24.04-arm"):
            self.assertIn(f"          - name: {name}\n", jobs["checks"])
        self.assertIn("    runs-on: ${{ matrix.platform.runner }}\n", jobs["checks"])
        self.assertIn("    name: Format, lint, and test\n", jobs["checks-passed"])
        self.assertIn("always()", jobs["checks-passed"])
        self.assertIn('test "$RESULT" = success', jobs["checks-passed"])
        self.assertIn("github.ref == 'refs/heads/main'", jobs["build"])
        self.assertNotIn("github.event_name == 'pull_request'", jobs["build"])
        self.assertNotIn("apple-darwin", jobs["build"])
        # The macOS release builds hold no runner on main. Pull requests that
        # change their inputs keep the release-mode CLI suite, and the gate
        # requires it then, and its absence otherwise. The scheduled cache
        # warmer runs the same suite on main for every other change.
        macos = jobs["build-macos"]
        self.assertIn("github.event_name == 'pull_request'", macos)
        self.assertIn("needs.commits.outputs.macos_release == 'true'", macos)
        self.assertIn("macos_release: ${{ steps.changes.outputs.macos_release }}", jobs["commits"])
        self.assertIn("MACOS_RELEASE_INPUTS: ${{ needs.commits.outputs.macos_release }}",
                      jobs["checks-passed"])
        self.assertIn('test "$MACOS_RELEASE_INPUTS" = false && test "$MACOS_RELEASE" = skipped',
                      jobs["checks-passed"])
        warmer = (ROOT / ".github/workflows/cache-macos.yml").read_text()
        self.assertRegex(warmer, r"\n  schedule:\n    - cron: '\d+ \d+ \* \* \*'\n")
        # A collaborator's push, a dispatch and the nightly cron share the one
        # condition: this repository, from the default branch.
        main_only = ("    if: >-\n"
                     "      github.repository == '2389-research/spaceport' && github.ref == 'refs/heads/main'\n")
        self.assertEqual(warmer.count(main_only), 2)
        self.assertNotIn("github.actor", warmer)
        for command in ('cargo build --locked --release -p spaceport-gpui --target "$TARGET"',
                        'cargo test --locked --release -p spaceport-gpui --test cli --target "$TARGET"\n'):
            self.assertIn(command, warmer)
        self.assertNotIn("refs/heads/main", macos)
        self.assertIn("target: [aarch64-apple-darwin, x86_64-apple-darwin]\n", macos)
        for command in ('cargo build --locked --release -p spaceport-gpui --target "$TARGET"',
                        'cargo test --locked --release -p spaceport-gpui --test cli --target "$TARGET"'):
            self.assertIn(command, macos)
            self.assertIn(command, jobs["build"])
        self.assertIn("MACOS_RELEASE: ${{ needs.build-macos.result }}", jobs["checks-passed"])
        self.assertIn('test "$MACOS_RELEASE" = success', jobs["checks-passed"])
        for name in ("checks", "build"):
            self.assertIn("bash scripts/install-linux-deps.sh", jobs[name])
        self.assertNotIn("nfpm", workflow)
        # The required gate includes retained packaging and removed-feature
        # absence checks.
        self.assertIn("python3 -m unittest discover -s scripts/release/tests -v", jobs["checks"])
        windows = jobs["windows"]
        for name in ("windows-2025", "windows-11-arm"):
            self.assertIn(f"          - name: {name}\n", windows)
        self.assertIn("    runs-on: ${{ matrix.platform.runner }}\n", windows)
        # Each platform splits into a default-features and an all-features
        # leg that run side by side; every check runs in exactly one of them.
        legs = {"cargo fmt --all -- --check": "default",
                "cargo clippy --locked --workspace --all-targets --all-features -- -D warnings": "all",
                "cargo clippy --locked --workspace --all-targets --no-default-features -- -D warnings": "default",
                "cargo test --locked --workspace --no-fail-fast": "default",
                "cargo test --locked --workspace --all-features --no-fail-fast": "all"}
        for name in ("checks", "windows"):
            self.assertIn("        features: [default, all]\n", jobs[name])
            self.assertIn("${{ matrix.features }})\n", re.search(r"^    name: .+\n", jobs[name], re.M)[0])
            self.assertIn("${{ matrix.features }}\n          save-if:", jobs[name])
            for command, leg in legs.items():
                self.assertIn(f"        if: matrix.features == '{leg}'\n        run: {command}\n", jobs[name])
        for command in ("python3 -m unittest discover -s scripts/release/tests -v",
                        "bash scripts/check-file-size.sh", "python3 scripts/check-sorted.py",
                        "python3 scripts/release/test-release-security.py"):
            self.assertEqual(jobs["checks"].count(command), 1, command)
        self.assertNotIn("--release", windows)
        self.assertNotIn("cargo build", windows)
        # The installer check runs only for its inputs, and the gate requires
        # it then, and its absence otherwise.
        package = jobs["windows-package"]
        self.assertIn("needs.commits.outputs.windows_package == 'true'", package)
        self.assertIn("needs: [zizmor, commits]", package)
        self.assertNotIn("secrets.", package)
        # Bash, so "$TARGET" and friends expand on the Windows runner.
        self.assertIn("    defaults:\n      run:\n        shell: bash\n", package)
        for command in ('cargo build --locked --release -p spaceport-gpui -p spaceport-launcher -p spaceport-acp --target "$TARGET"',
                        'python scripts/release/package-windows.py "$VERSION" "$TARGET"',
                        'python scripts/release/windows-installer.py install-iscc',
                        'python scripts/release/windows-installer.py build "$VERSION" "$TARGET"',
                        'python scripts/release/windows-installer.py smoke'):
            self.assertIn(command, package)
        self.assertIn("windows_package: ${{ steps.changes.outputs.windows_package }}", jobs["commits"])
        # Native Windows GUI tests run whenever code changes, against the
        # pinned daemon only, and the gate requires them as it does windows.
        native = jobs["windows-native"]
        self.assertIn("needs.commits.outputs.code == 'true'", native)
        self.assertIn("needs: [zizmor, commits]", native)
        for name in ("windows-2025", "windows-11-arm"):
            self.assertIn(f"          - name: {name}\n", native)
        self.assertIn("    runs-on: ${{ matrix.platform.runner }}\n", native)
        self.assertNotIn("secrets.", native)
        for command in ('python scripts/install-herdr-windows.py "$RUNNER_TEMP/herdr"',
                        "cargo test --locked -p spaceport-gpui --features integration-test --test live_gui -- --ignored",
                        "cargo test --locked --release -p spaceport-gpui --features integration-test --test performance_gui dense_terminal_sidebar_performance -- --ignored --nocapture --exact"):
            self.assertIn(command, native)
        self.assertIn("          HERDR_PERF_P95_MS: '100'\n", native)
        self.assertIn("NATIVE: ${{ needs.windows-native.result }}", jobs["checks-passed"])
        self.assertIn('test "$WINDOWS" = success && test "$NATIVE" = success', jobs["checks-passed"])
        self.assertIn('test "$WINDOWS" = skipped && test "$NATIVE" = skipped', jobs["checks-passed"])
        self.assertIn("PACKAGE: ${{ needs.windows-package.result }}", jobs["checks-passed"])
        self.assertIn('test "$PACKAGE" = success', jobs["checks-passed"])
        self.assertIn('test "$PACKAGE_INPUTS" = false && test "$PACKAGE" = skipped', jobs["checks-passed"])

    def test_every_workflow_names_a_fixed_runner(self):
        # A provider swap that changes which platform a job runs on is a
        # reviewable edit to FIXED_RUNNERS, not a silent label change.
        for workflow in sorted((ROOT / ".github/workflows").glob("*.yml")):
            for declared in re.findall(r"^\s+(?:- )?(?:runs-on|runner): (.+)$",
                                       workflow.read_text(), re.M):
                if declared in MATRIX_RUNNERS:
                    continue
                for label in declared.strip("[]").split(","):
                    with self.subTest(workflow=workflow.name, label=label):
                        self.assertIn(label.strip(), FIXED_RUNNERS)

    def test_ios_lanes_keep_the_xcode_runner(self):
        # Only the GitHub release upload can run on Linux. The other jobs
        # need the Xcode tools on macOS.
        for workflow, linux_jobs in (("ios-pr-tests.yml", ()),
                                     ("ios-testflight.yml", ("publish",))):
            text = (ROOT / ".github" / "workflows" / workflow).read_text()
            sections = re.split(r"^  ([a-z-]+):\n", text.split("\njobs:\n", 1)[1], flags=re.M)
            jobs = dict(zip(sections[1::2], sections[2::2]))
            self.assertTrue(jobs, workflow)
            for name, job in jobs.items():
                runner = re.search(r"^    runs-on: (.+)$", job, re.M)[1]
                expected = "blacksmith-4vcpu-ubuntu-2404" if name in linux_jobs else "xcode-27"
                with self.subTest(workflow=workflow, job=name):
                    self.assertEqual(runner, expected)
            if workflow == "ios-pr-tests.yml":
                # The Xcode test job excludes fork pull requests.
                self.assertIn("github.event.pull_request.head.repo.full_name == github.repository",
                              text)

    def test_dependency_checks_cover_every_shipped_target(self):
        targets = {"aarch64-apple-darwin", "x86_64-apple-darwin",
                   "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu",
                   "x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc"}
        self.assertEqual(set(tomllib.loads((ROOT / "deny.toml").read_text())["graph"]["targets"]), targets)
        self.assertEqual(set(tomllib.loads((ROOT / "scripts/release/about.toml").read_text())["targets"]), targets)

    def test_no_workflow_reaches_azure_signing(self):
        for workflow in (ROOT / ".github/workflows").glob("*.yml"):
            self.assertNotIn("azure/", workflow.read_text(), workflow.name)


if __name__ == "__main__":
    unittest.main()
