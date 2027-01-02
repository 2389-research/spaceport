# ABOUTME: Checks CI scheduling and aggregation against the real workflow.
# ABOUTME: Keeps actor and credential boundaries separate from performance gates.
"""CI eligibility and credential boundaries; GitHub enforces fork approval online."""

import ast
import itertools
import os
from pathlib import Path
import re
import subprocess
import unittest


ROOT = Path(__file__).resolve().parents[3]
WORKFLOW = (ROOT / ".github/workflows/ci.yml").read_text()
SECTIONS = re.split(r"^  ([a-z-]+):\n", WORKFLOW.split("\njobs:\n", 1)[1], flags=re.M)
JOBS = dict(zip(SECTIONS[1::2], SECTIONS[2::2]))
PR_JOBS = tuple(job for job in JOBS if job not in ("build", "linux-arm"))
MAIN_ONLY_JOBS = ("linux-arm", "build")
REPOSITORY = "2389-research/spaceport"
OWNER = "harperreed"
# The repositories this was forked from, and one stranger's fork: none may run a job.
OTHER_REPOSITORIES = ("sheprd-labs/sheprd", "penso/herdr-gpui", "larry0x/spaceport")
WINDOWS_JOBS = ("windows",)
# Jobs that never run on main, where they would hold the macOS runners.
PR_ONLY_JOBS = ("build-macos",)


def condition_matches(job, context, jobs=JOBS):
    expression = re.search(r"^    if: >-\n((?:      .+\n)+)", jobs[job], re.M)[1]
    return expression_value(expression, context)


def expression_value(expression, context):
    # Interpret only the boolean/equality subset used by these job conditions.
    # Unsupported syntax fails rather than executing workflow text as Python.
    expression = expression.strip().removeprefix("${{").removesuffix("}}").strip()
    if expression in context:
        return context[expression]
    expression = " ".join(expression.split()).replace("&&", "and").replace("||", "or")

    def evaluate(node):
        if isinstance(node, ast.Constant) and isinstance(node.value, str):
            return node.value
        if isinstance(node, ast.Attribute):
            return context[ast.unparse(node)]
        if isinstance(node, ast.BoolOp):
            values = [evaluate(value) for value in node.values]
            if isinstance(node.op, ast.And):
                return all(values)
            if isinstance(node.op, ast.Or):
                return any(values)
        if isinstance(node, ast.Compare) and len(node.ops) == 1:
            if isinstance(node.ops[0], ast.Eq):
                return evaluate(node.left) == evaluate(node.comparators[0])
            if isinstance(node.ops[0], ast.NotEq):
                return evaluate(node.left) != evaluate(node.comparators[0])
        if (isinstance(node, ast.Call) and isinstance(node.func, ast.Name)
                and node.func.id == "always" and not node.args and not node.keywords):
            return True
        raise AssertionError(f"Unsupported CI expression: {ast.dump(node)}")

    return evaluate(ast.parse(expression, mode="eval").body)


def platform_runners(job):
    """Map each logical platform name in a job's matrix to its fixed runner label."""
    matrix = re.search(r"^        platform:\n((?:          [^\n]*\n)+)", job, re.M)[1]
    return dict(re.findall(r"          - name: (\S+)\n            runner: (\S+)\n", matrix))


def aggregate_succeeds(context):
    bindings = JOBS["checks-passed"].split("        env:\n", 1)[1].split("        run:", 1)[0]
    environment = {}
    for name, expression in re.findall(r"^          (\w+): (.+)$", bindings, re.M):
        value = expression_value(expression, context)
        environment[name] = str(value).lower() if isinstance(value, bool) else value
    script = JOBS["checks-passed"].split("        run: |\n", 1)[1]
    script = "\n".join(line[10:] for line in script.splitlines() if line.startswith("          "))
    return subprocess.run(
        ["bash", "-e", "-c", script], capture_output=True,
        env={**os.environ, **environment},
    ).returncode == 0


class CiPolicy(unittest.TestCase):
    def context(self, **overrides):
        return {
            "github.repository": REPOSITORY,
            "github.event_name": "pull_request",
            "github.ref": "refs/pull/456/merge",
            "github.actor": "larry0x",
            "github.triggering_actor": "larry0x",
            "github.event.pull_request.user.login": "larry0x",
            "github.event.pull_request.head.repo.full_name": "larry0x/spaceport",
            "needs.commits.outputs.code": "true",
            "needs.commits.outputs.macos_release": "true",
            **overrides,
        }

    def runs(self, job, context):
        return condition_matches(job, context)

    def test_every_job_names_only_this_repository(self):
        # A guard naming another repository is skipped here and reports green.
        for name, job in JOBS.items():
            self.assertIn(f"github.repository == '{REPOSITORY}'", job, name)
            for other in OTHER_REPOSITORIES[:2]:
                self.assertNotIn(other, job, name)

    def test_fork_pr_can_run_after_github_approval_or_owner_rerun(self):
        # Approval does not rewrite actor/author/source repo. An owner rerun
        # changes triggering_actor only; neither case may skip the PR checks.
        for actor in ("larry0x", OWNER):
            context = self.context(**{"github.triggering_actor": actor})
            for job in PR_JOBS:
                with self.subTest(actor=actor, job=job):
                    self.assertTrue(self.runs(job, context))
            for job in MAIN_ONLY_JOBS:
                self.assertFalse(self.runs(job, context), job)

    def test_owner_pr_still_runs_checks_but_not_release_build(self):
        context = self.context(**{
            "github.actor": OWNER, "github.triggering_actor": OWNER,
            "github.event.pull_request.user.login": OWNER,
            "github.event.pull_request.head.repo.full_name": REPOSITORY,
        })
        for job in PR_JOBS:
            self.assertTrue(self.runs(job, context), job)
        for job in MAIN_ONLY_JOBS:
            self.assertFalse(self.runs(job, context), job)

    def test_parked_windows_job_is_one_compile_and_test_leg(self):
        # Windows is parked (#1504, #1508): the compile-and-test leg runs for
        # code changes on the x64 runner, and the native GUI and packaging jobs
        # are gone.
        self.assertTrue(set(WINDOWS_JOBS) <= set(JOBS))
        self.assertTrue(self.runs("windows", self.context()))
        self.assertEqual(platform_runners(JOBS["windows"]),
                         {"windows-2025": "blacksmith-4vcpu-windows-2025"})
        for dropped in ("windows-native", "windows-package"):
            self.assertNotIn(dropped, JOBS)

    def test_no_job_gates_on_the_windows_enable_variable(self):
        # The release-mode performance budget that WINDOWS_ENABLED gated was
        # dropped with the windows-native job (#1508).
        self.assertNotIn("WINDOWS_ENABLED", WORKFLOW)

    def test_non_pr_events_require_main_and_expected_event(self):
        # Every collaborator's push or dispatch of main runs CI; no login gates it.
        for event, ref, actor, triggering_actor in itertools.product(
                ("push", "workflow_dispatch", "pull_request_target", "workflow_run"),
                ("refs/heads/main", "refs/heads/topic", "refs/tags/v1"),
                ("penso", OWNER, "larry0x"), ("penso", OWNER, "larry0x")):
            context = self.context(**{
                "github.event_name": event, "github.ref": ref,
                "github.actor": actor, "github.triggering_actor": triggering_actor,
            })
            allowed = event in ("push", "workflow_dispatch") and ref == "refs/heads/main"
            for job in JOBS:
                with self.subTest(job=job, context=context):
                    self.assertEqual(self.runs(job, context),
                                     allowed and job not in PR_ONLY_JOBS)

    def test_no_job_gates_on_a_trusted_login(self):
        # Signing authority is the protected environment's, not a login's.
        for workflow in sorted((ROOT / ".github/workflows").glob("*.yml")):
            with self.subTest(workflow=workflow.name):
                text = workflow.read_text()
                self.assertNotIn("github.actor", text)
                self.assertNotIn("github.triggering_actor", text)

    def test_other_repositories_cannot_run_jobs(self):
        for repository, event, actor in itertools.product(
                OTHER_REPOSITORIES, ("pull_request", "push", "workflow_dispatch"), ("penso", OWNER)):
            context = self.context(**{
                "github.repository": repository, "github.event_name": event,
                "github.ref": "refs/heads/main", "github.actor": actor,
                "github.triggering_actor": actor,
            })
            for job in JOBS:
                self.assertFalse(self.runs(job, context), (repository, job, event))

    def test_supply_chain_runs_for_spaceport_and_no_other_repository(self):
        # A skipped job reports green, so a guard naming another repository
        # turns cargo-deny and the advisory scan off without any signal.
        text = (ROOT / ".github/workflows/supply-chain.yml").read_text()
        sections = re.split(r"^  ([a-z-]+):\n", text.split("\njobs:\n", 1)[1], flags=re.M)
        jobs = dict(zip(sections[1::2], sections[2::2]))
        self.assertEqual(set(jobs), {"zizmor", "cargo-deny"})
        spaceport = REPOSITORY
        for repository, event, ref, actor in itertools.product(
                (REPOSITORY, *OTHER_REPOSITORIES),
                ("pull_request", "push", "workflow_dispatch", "schedule", "pull_request_target"),
                ("refs/heads/main", "refs/heads/topic"),
                ("harperreed", "penso", "larry0x")):
            context = self.context(**{
                "github.repository": repository, "github.event_name": event,
                "github.ref": ref, "github.actor": actor, "github.triggering_actor": actor,
            })
            # The scheduled scan has no meaningful actor: GitHub reports
            # whoever last edited the cron line, and any collaborator may
            # push or dispatch as well.
            expected = repository == spaceport and (
                event == "pull_request"
                or (event == "schedule" and ref == "refs/heads/main")
                or (event in ("push", "workflow_dispatch") and ref == "refs/heads/main"))
            for job in jobs:
                with self.subTest(job=job, context=context):
                    self.assertEqual(condition_matches(job, context, jobs), expected)

    def test_path_selection_only_skips_platform_jobs(self):
        for code in ("false", ""):
            context = self.context(**{"needs.commits.outputs.code": code})
            for job in PR_JOBS:
                self.assertEqual(condition_matches(job, context),
                                 job not in ("checks", "linux-arm", "build-macos", "windows"),
                                 (job, code))
            main_context = self.context(**{
                "github.event_name": "push", "github.ref": "refs/heads/main",
                "needs.commits.outputs.code": code,
            })
            self.assertFalse(condition_matches("linux-arm", main_context), code)

    def test_macos_release_builds_run_only_for_their_inputs(self):
        for inputs, expected in (("true", True), ("false", False), ("", False)):
            context = self.context(**{"needs.commits.outputs.macos_release": inputs})
            for job in PR_JOBS:
                self.assertEqual(self.runs(job, context),
                                 expected or job != "build-macos",
                                 (job, inputs))

    def test_required_gate_rejects_failures_skips_and_missing_detection(self):
        # Run the actual shell gate, including the docs-only exception.
        def gate(code, checks, windows, commits, event="push", macos=None,
                 macos_inputs="true", linux_arm=None):
            if macos is None:
                macos = "success" if code == "true" and event == "pull_request" else "skipped"
            if linux_arm is None:
                linux_arm = "success" if code == "true" and event != "pull_request" else "skipped"
            context = self.context(**{
                "github.event_name": event,
                "needs.checks.result": checks,
                "needs.linux-arm.result": linux_arm,
                "needs.windows.result": windows,
                "needs.build-macos.result": macos,
                "needs.commits.result": commits,
                "needs.commits.outputs.code": code,
                "needs.commits.outputs.macos_release": macos_inputs,
            })
            return aggregate_succeeds(context)

        for code, checks, windows, commits in itertools.product(
                ("true", "false", ""), ("success", "failure", "cancelled", "skipped"),
                ("success", "failure", "cancelled", "skipped"), ("success", "failure", "skipped")):
            expected = commits == "success" and (
                (code == "true" and checks == windows == "success")
                or (code == "false" and checks == windows == "skipped"))
            self.assertEqual(gate(code, checks, windows, commits), expected,
                             (code, checks, windows, commits))
        # Linux ARM64 runs, and must pass, on main code runs; on pull requests
        # and docs-only runs it must have been skipped.
        for code, event, linux_arm in itertools.product(
                ("true", "false"), ("pull_request", "push", "workflow_dispatch"),
                ("success", "failure", "cancelled", "skipped")):
            platform = "success" if code == "true" else "skipped"
            expected = ((code == "true" and event != "pull_request" and linux_arm == "success")
                        or ((code == "false" or event == "pull_request") and linux_arm == "skipped"))
            self.assertEqual(gate(code, platform, platform, "success", event=event,
                                  linux_arm=linux_arm),
                             expected, (code, event, linux_arm))
        # The macOS release builds run, and must pass, on pull requests that
        # change their inputs; anywhere else they must have been skipped.
        # Missing detection on a pull request fails rather than skipping.
        for code, event, inputs, macos in itertools.product(
                ("true", "false"), ("pull_request", "push", "workflow_dispatch"),
                ("true", "false", ""), ("success", "failure", "cancelled", "skipped")):
            platform = "success" if code == "true" else "skipped"
            if code == "true" and event == "pull_request":
                expected = ((inputs == "true" and macos == "success")
                            or (inputs == "false" and macos == "skipped"))
            else:
                expected = macos == "skipped"
            self.assertEqual(gate(code, platform, platform, "success", event=event,
                                  macos=macos, macos_inputs=inputs),
                             expected, (code, event, inputs, macos))

    def test_ci_has_no_privileged_trigger_or_credentials(self):
        triggers = WORKFLOW.split("\npermissions:", 1)[0]
        self.assertEqual(re.findall(r"^  (\w+):", triggers, re.M),
                         ["push", "pull_request", "workflow_dispatch"])
        self.assertIn("\npermissions: {}\n", WORKFLOW)
        for name, job in JOBS.items():
            with self.subTest(job=name):
                permissions = re.search(r"^    permissions:([^\n]*\n(?:      [^\n]*\n)*)", job, re.M)[1]
                self.assertIn(permissions.strip(), ("{}", "contents: read"))
                for forbidden in ("secrets.", "secrets[", "secrets:", "environment:", "id-token:"):
                    self.assertNotIn(forbidden, job)
                if "actions/checkout@" in job:
                    self.assertIn("persist-credentials: false", job)
                if "Swatinem/rust-cache@" in job:
                    self.assertIn("save-if: ${{ github.ref == 'refs/heads/main' }}", job)
        # Keep runners a fixed hosted set; never accept a PR-controlled label.
        self.assertEqual(re.findall(r"^    runs-on: (.+)$", WORKFLOW, re.M), [
            "blacksmith-4vcpu-ubuntu-2604", "blacksmith-4vcpu-ubuntu-2404",
            "${{ matrix.platform.runner }}", "${{ matrix.platform.runner }}",
            "${{ matrix.platform.runner }}",
            "blacksmith-4vcpu-ubuntu-2404", "${{ matrix.runner }}",
            "blacksmith-6vcpu-macos-15",
        ])
        self.assertEqual(re.findall(r"^          - runner: (.+)$", WORKFLOW, re.M),
                         ["blacksmith-4vcpu-ubuntu-2404", "blacksmith-4vcpu-ubuntu-2404-arm"])

    def test_parked_windows_leg_runs_on_the_fixed_x64_machine(self):
        # The parked Windows leg uses the logical platform name in its job name
        # and the fixed Blacksmith x64 label as its machine.
        self.assertIn("    runs-on: ${{ matrix.platform.runner }}\n", JOBS["windows"])

    def test_checks_name_their_logical_platforms(self):
        self.assertEqual(platform_runners(JOBS["checks"]), {
            "macos-15": "blacksmith-6vcpu-macos-15",
            "ubuntu-24.04": "blacksmith-4vcpu-ubuntu-2404",
        })
        self.assertEqual(platform_runners(JOBS["linux-arm"]), {
            "ubuntu-24.04-arm": "blacksmith-4vcpu-ubuntu-2404-arm",
        })

    def test_macos_native_release_step_covers_every_test_that_needs_a_mac(self):
        # Cross-platform release tests run once on Ubuntu; macOS must run every
        # suite that gates on Darwin tools or the pinned Sparkle SDK, and every
        # suite for a script releases run there: macOS has bash 3.2 and BSD
        # tools, so a pass on Ubuntu says little about them.
        mac_scripts = ("build-macos.sh", "generate-changelog.sh", "package-macos.sh",
                       "sign-ios.sh", "sign-macos.sh", "verify-ios-app.sh",
                       "verify-macos-preview.sh")
        for script in mac_scripts:
            self.assertTrue((ROOT / "scripts/release" / script).is_file(), script)
        step = JOBS["checks"].split(
            "      - name: Test macOS-native release contracts without credentials\n", 1
        )[1].split("      - name:", 1)[0]
        listed = set(re.findall(r"\b(test_[a-z0-9_]+)\b", step))
        expected = set()
        for path in sorted((ROOT / "scripts/release/tests").glob("test_*.py")):
            if path.resolve() == Path(__file__).resolve():
                continue
            text = path.read_text()
            if ("sys.platform == 'darwin'" in text
                    or 'sys.platform == "darwin"' in text
                    or "SPARKLE_TEST_SDK" in text
                    or any(script in text for script in mac_scripts)):
                expected.add(path.stem)
        self.assertEqual(listed, expected)

    def test_pull_requests_compile_the_shipped_binaries_without_test_features(self):
        # Every workspace pass builds dev-dependencies, which turn on
        # `test-support`, so shipped code calling a test-only function compiles
        # there and breaks only the release build (#1421, #1422).
        self.assertIn(
            "        if: matrix.platform.name == 'ubuntu-24.04' && matrix.features == 'default'\n"
            "        run: cargo check --locked -p spaceport-gpui -p spaceport-acp\n",
            JOBS["checks"])

    def test_linux_package_check_runs_for_every_file_the_archive_copies(self):
        workflow = (ROOT / ".github/workflows/linux-preview.yml").read_text()
        paths = workflow.split("\n  pull_request:\n", 1)[1].split("\n\n", 1)[0]
        filters = [re.compile(re.escape(path).replace(r"\*\*", ".*").replace(r"\*", "[^/]*"))
                   for path in re.findall(r"^      - '(.+)'$", paths, re.M)]
        script = (ROOT / "scripts/release/package-linux.sh").read_text()
        copied = set(re.findall(r'"\$release_root/([^"$]+)"', script))
        self.assertIn("LICENSE", copied)
        for path in sorted(copied):
            with self.subTest(path=path):
                self.assertTrue(any(pattern.fullmatch(path) for pattern in filters))

    def test_ios_dependency_cache_is_saved_on_main_for_every_pull_request(self):
        # GitHub shares main's caches with pull requests, never one pull
        # request's cache with another.
        workflow = (ROOT / ".github/workflows/ios-pr-tests.yml").read_text()
        self.assertIn("  push:\n    branches: [main]\n", workflow)
        self.assertIn("save-if: ${{ github.ref == 'refs/heads/main' }}", workflow)
        steps = workflow.split("\n    steps:\n", 1)[1].split("      - name: ")[1:]
        pull_request_only = {step.split("\n", 1)[0] for step in steps
                             if "        if: github.event_name == 'pull_request'\n" in step}
        self.assertEqual(pull_request_only, {
            "Run the hermetic tests on a simulator",
            "Export the synthetic fixture images",
            "Retain the fixture images",
        })

    def test_native_linux_qualification_selects_the_logical_platform(self):
        # A predicate comparing a physical runner label stops matching the moment
        # the label moves, and skips the qualification unnoticed.
        checks = JOBS["checks"]
        selector = "matrix.platform.name == 'ubuntu-24.04' && matrix.features == 'all'"
        self.assertEqual(checks.count(selector), 4, "two step conditions and two variables")
        for step in ("Qualify saved-state recovery on a private Linux desktop",
                     "Qualify intentional Herdr shutdown on a private Linux desktop"):
            section = checks.split(f"      - name: {step}\n", 1)[1].split("        run:", 1)[0]
            self.assertIn(f"        if: {selector}\n", section)

    def test_parked_windows_leg_keeps_the_all_features_pass(self):
        windows = JOBS["windows"]
        self.assertIn("        features: [all]\n", windows)
        self.assertNotIn("matrix.features == 'default'", windows)
        for command in ("cargo clippy --locked --workspace --all-targets --all-features -- -D warnings",
                        "cargo test --locked --workspace --all-features --no-fail-fast"):
            self.assertIn(f"        run: {command}\n", windows)

    def test_linux_package_check_runs_only_on_pull_requests(self):
        text = (ROOT / ".github/workflows/linux-preview.yml").read_text()
        sections = re.split(r"^  ([a-z-]+):\n", text.split("\njobs:\n", 1)[1], flags=re.M)
        jobs = dict(zip(sections[1::2], sections[2::2]))
        self.assertTrue(condition_matches("package-check", self.context(), jobs))
        for event, ref in (("push", "refs/tags/v20261220.1"), ("workflow_dispatch", "refs/heads/main")):
            with self.subTest(event=event, ref=ref):
                self.assertFalse(condition_matches(
                    "package-check",
                    self.context(**{"github.event_name": event, "github.ref": ref}),
                    jobs,
                ))

    def test_release_ci_gates_run_cargo_deny(self):
        for name in ("macos-preview.yml", "linux-preview.yml"):
            text = (ROOT / ".github/workflows" / name).read_text()
            sections = re.split(r"^  ([a-z-]+):\n", text.split("\njobs:\n", 1)[1], flags=re.M)
            jobs = dict(zip(sections[1::2], sections[2::2]))
            with self.subTest(workflow=name):
                self.assertIn("EmbarkStudios/cargo-deny-action@", jobs["ci-gate"])

    def test_mobile_pr_workflow_runs_only_for_spaceport(self):
        text = (ROOT / ".github/workflows/mobile-pr.yml").read_text()
        sections = re.split(r"^  ([a-z-]+):\n", text.split("\njobs:\n", 1)[1], flags=re.M)
        jobs = dict(zip(sections[1::2], sections[2::2]))
        self.assertEqual(set(jobs), {"rust", "android"})
        for repository, event, ref in itertools.product(
                (REPOSITORY, *OTHER_REPOSITORIES),
                ("pull_request", "push", "workflow_dispatch"),
                ("refs/heads/main", "refs/heads/topic")):
            context = self.context(**{
                "github.repository": repository, "github.event_name": event, "github.ref": ref,
            })
            expected = repository == REPOSITORY and (
                event == "pull_request" or (event == "push" and ref == "refs/heads/main")
            )
            for job in jobs:
                with self.subTest(job=job, repository=repository, event=event, ref=ref):
                    self.assertEqual(condition_matches(job, context, jobs), expected)
