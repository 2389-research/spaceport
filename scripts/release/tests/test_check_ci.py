"""ABOUTME: Check release CI eligibility, repository selection, and complete job success.
ABOUTME: Keep skipped workflows and untrusted runs from qualifying a release.
"""
import contextlib
import importlib.util
import io
from pathlib import Path
import re
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("check_ci", ROOT / "scripts/release/check-ci.py")
CI = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CI)
SHA = "a" * 40


def run():
    return dict(id=123, head_sha=SHA, head_branch="main", event="push",
                actor={"login": "harperreed"}, triggering_actor={"login": "harperreed"},
                status="completed", conclusion="success")


def jobs():
    return [{"name": name, "status": "completed", "conclusion": "success"}
            for name in sorted(CI.REQUIRED_JOBS)]


class CheckCi(unittest.TestCase):
    def setUp(self):
        self.enterContext(contextlib.redirect_stdout(io.StringIO()))
        self.enterContext(contextlib.redirect_stderr(io.StringIO()))

    def check(self, runs, job_pages):
        with mock.patch.object(CI, "api", side_effect=[{"workflow_runs": runs}, job_pages]) as api:
            CI.require_ci(SHA)
            self.assertEqual(api.call_args, mock.call(
                "actions/runs/123/jobs?filter=latest&per_page=100", repo=CI.REPO, paginate=True))

    def test_explicit_actor_pin_requires_both_ci_actors_and_exact_main_commit(self):
        candidate = {**run(), "actor": {"login": "harperreed"},
                     "triggering_actor": {"login": "harperreed"}}
        for changes, accepted in (({}, True), ({"actor": {"login": "penso"}}, False),
                                  ({"triggering_actor": {"login": "other"}}, False),
                                  ({"head_sha": "b" * 40}, False),
                                  ({"head_branch": "topic"}, False),
                                  ({"event": "pull_request"}, False)):
            with self.subTest(changes=changes):
                self.assertEqual(CI.eligible({**candidate, **changes}, SHA, "harperreed"), accepted)

    def test_any_collaborator_qualifies_without_an_actor_pin(self):
        # The default accepts whoever a collaborator's run reports, including
        # an owner rerun, which changes the triggering actor only.
        for actor, triggering_actor in (("harperreed", "harperreed"), ("penso", "penso"),
                                        ("larry0x", "harperreed"), ("some-newcomer", "ci-bot")):
            candidate = {**run(), "actor": {"login": actor},
                         "triggering_actor": {"login": triggering_actor}}
            with self.subTest(actor=actor, triggering_actor=triggering_actor):
                self.assertTrue(CI.eligible(candidate, SHA))
                self.check([candidate], [{"jobs": jobs()}])

    def test_spaceport_selection_survives_wait_and_job_recheck(self):
        candidate = {**run(), "actor": {"login": "harperreed"},
                     "triggering_actor": {"login": "harperreed"},
                     "status": "in_progress", "conclusion": None}
        responses = [{"workflow_runs": [candidate]},
                     [{"jobs": jobs()[:-1]}],
                     {"workflow_runs": [candidate]},
                     [{"jobs": jobs()}]]
        with mock.patch.object(CI, "api", side_effect=responses) as api, \
                mock.patch.object(CI.time, "sleep"):
            CI.require_ci(SHA, wait=True, repo="2389-research/spaceport", actor="harperreed")
            self.assertTrue(all(call.kwargs["repo"] == "2389-research/spaceport"
                                for call in api.call_args_list))

    def test_api_uses_explicit_repository(self):
        with mock.patch.object(CI, "gh", return_value=mock.Mock(stdout='{}')) as gh:
            self.assertEqual(CI.api("actions/workflows/ci.yml/runs", repo="2389-research/spaceport"), {})
            self.assertEqual(gh.call_args.args[:2],
                             ("api", "repos/2389-research/spaceport/actions/workflows/ci.yml/runs"))

    def test_cli_selects_repository_and_actor(self):
        with mock.patch("sys.argv", ["check-ci.py", SHA, "--wait", "--repo",
                                     "2389-research/spaceport", "--actor", "harperreed"]), \
                mock.patch.object(CI, "require_ci") as check:
            self.assertEqual(CI.main(), 0)
            check.assert_called_once_with(SHA, True, repo="2389-research/spaceport", actor="harperreed")

    def test_cli_accepts_any_login_by_default(self):
        # No --actor is the normal release path: any collaborator's main run
        # counts, so the argument may not reach the login check as None.
        with mock.patch("sys.argv", ["check-ci.py", SHA]), \
                mock.patch.object(CI, "require_ci") as check:
            self.assertEqual(CI.main(), 0)
            check.assert_called_once_with(SHA, False, repo="2389-research/spaceport", actor=None)

    def test_cli_rejects_malformed_repository_and_actor_before_api(self):
        for option, value in (("--repo", "a/b/../c"), ("--repo", "a/b?x=y"),
                              ("--repo", "a/.."), ("--repo", "-a/repo"),
                              ("--actor", "user/other"), ("--actor", "user?x=y"),
                              ("--actor", "")):
            with self.subTest(option=option, value=value), \
                    mock.patch("sys.argv", ["check-ci.py", SHA, option, value]), \
                    mock.patch.object(CI, "require_ci") as check:
                with self.assertRaises(SystemExit) as error:
                    CI.main()
                self.assertEqual(error.exception.code, 2)
                check.assert_not_called()

    def test_full_push_and_manual_runs_pass_with_paginated_jobs(self):
        for event in ("push", "workflow_dispatch"):
            candidate = run()
            candidate["event"] = event
            with self.subTest(event=event):
                self.check([candidate], [{"jobs": jobs()[:3]}, {"jobs": jobs()[3:]}])

    def test_green_documentation_run_after_cancelled_code_run_is_rejected(self):
        cancelled = {**run(), "id": 122, "head_sha": "b" * 40, "conclusion": "cancelled"}
        skipped = [{**job, "conclusion": "skipped"} if "(" in job["name"] else job
                   for job in jobs()]
        with self.assertRaises(CI.CiError):
            self.check([run(), cancelled], [{"jobs": skipped}])

    def test_each_required_job_must_be_present_and_successful(self):
        for job in jobs():
            others = [other for other in jobs() if other["name"] != job["name"]]
            for conclusion in (None, "skipped", "failure", "cancelled"):
                with self.subTest(job=job["name"], conclusion=conclusion), self.assertRaises(CI.CiError):
                    self.check([run()], [{"jobs": others + [{**job, "conclusion": conclusion}]}])
            with self.subTest(missing=job["name"]), self.assertRaises(CI.CiError):
                self.check([run()], [{"jobs": others}])

    def test_other_commits_branches_and_events_do_not_qualify(self):
        for changes in ({"head_sha": "b" * 40}, {"head_branch": "topic"},
                        {"event": "pull_request"}):
            with self.subTest(changes=changes), mock.patch.object(
                    CI, "api", return_value={"workflow_runs": [{**run(), **changes}]}) as api:
                with self.assertRaises(CI.CiError):
                    CI.require_ci(SHA)
                api.assert_called_once()

    def test_failed_windows_job_does_not_block_a_release_when_required_jobs_pass(self):
        # Windows is parked (#1504, #1508): the run conclusion and the PR
        # aggregate may fail on the Windows leg while every release-required
        # Linux/macOS job passed.
        failed_run = {**run(), "conclusion": "failure"}
        windows = {"name": "Windows check (windows-2025, all)",
                   "status": "completed", "conclusion": "failure"}
        self.check([failed_run], [{"jobs": jobs() + [windows]}])

    def test_pending_windows_job_does_not_delay_a_release(self):
        # Required jobs are green; the parked Windows leg is still running.
        pending_run = {**run(), "status": "in_progress", "conclusion": None}
        windows = {"name": "Windows check (windows-2025, all)",
                   "status": "in_progress", "conclusion": None}
        with mock.patch.object(CI.time, "sleep") as sleep:
            self.check([pending_run], [{"jobs": jobs() + [windows]}])
            sleep.assert_not_called()

    def test_failed_required_platform_job_still_blocks_a_release(self):
        required = jobs()[0]
        failed = {**required, "conclusion": "failure"}
        others = [job for job in jobs() if job["name"] != required["name"]]
        for completed in (True, False):
            candidate = {**run(), **({"conclusion": "failure"} if completed
                                     else {"status": "in_progress", "conclusion": None})}
            with self.subTest(completed=completed), self.assertRaises(CI.CiError):
                self.check([candidate], [{"jobs": others + [failed]}])

    def test_wait_polls_required_jobs_while_the_run_is_in_progress(self):
        pending = {**run(), "status": "in_progress", "conclusion": None}
        responses = [{"workflow_runs": [pending]}, [{"jobs": jobs()[:-1]}],
                     {"workflow_runs": [pending]}, [{"jobs": jobs()}]]
        with mock.patch.object(CI, "api", side_effect=responses), \
                mock.patch.object(CI.time, "sleep") as sleep:
            CI.require_ci(SHA, wait=True)
            sleep.assert_called_once_with(CI.POLL_SECONDS)

    def test_wait_fails_a_required_job_that_concluded_without_success(self):
        pending = {**run(), "status": "in_progress", "conclusion": None}
        final = [{**job, "conclusion": "skipped"} for job in jobs()]
        responses = [{"workflow_runs": [pending]}, [{"jobs": final}]]
        with mock.patch.object(CI, "api", side_effect=responses), \
                mock.patch.object(CI.time, "sleep") as sleep:
            with self.assertRaises(CI.CiError):
                CI.require_ci(SHA, wait=True)
            sleep.assert_not_called()

    def test_api_errors_fail_closed(self):
        with mock.patch.object(CI, "api", side_effect=OSError("network unavailable")):
            with self.assertRaises(OSError):
                CI.require_ci(SHA)

    def test_successful_jobs_from_different_runs_are_not_combined(self):
        responses = [{"workflow_runs": [run(), {**run(), "id": 124}]},
                     [{"jobs": jobs()[:3]}], [{"jobs": jobs()[3:]}]]
        with mock.patch.object(CI, "api", side_effect=responses), self.assertRaises(CI.CiError):
            CI.require_ci(SHA)

    def test_no_runs_reports_how_to_start_full_ci(self):
        with mock.patch.object(CI, "api", return_value={"workflow_runs": []}), \
                self.assertRaisesRegex(CI.CiError, "gh workflow run ci.yml"):
            CI.require_ci(SHA, wait=True)

    def test_required_job_names_match_main_ci_matrix(self):
        workflow = (ROOT / ".github/workflows/ci.yml").read_text()
        sections = re.split(r"^  ([a-z-]+):\n", workflow.split("\njobs:\n", 1)[1], flags=re.M)
        definitions = dict(zip(sections[1::2], sections[2::2]))
        expected = set()
        # build-macos runs on pull requests only, so main's runs never have it.
        # The parked Windows compile leg runs for code changes, not releases.
        # The PR aggregate (checks-passed) includes the parked Windows leg and
        # is not a release requirement; releases read the platform jobs directly.
        for key in ("zizmor", "commits", "checks", "linux-arm", "build"):
            definition = definitions[key]
            names = [re.search(r"^    name: (.+)$", definition, re.M)[1]]
            # Job names carry the logical platform and never the machine, so a
            # provider swap leaves the release gate's job list unchanged.
            if "${{ matrix.platform.name }}" in names[0]:
                platforms = re.findall(r"^          - name: (\S+)$", definition, re.M)
                names = [name.replace("${{ matrix.platform.name }}", platform)
                         for name in names for platform in platforms]
            if "${{ matrix.features }}" in names[0]:
                values = re.search(r"^        features: \[(.+)\]$", definition, re.M)[1].split(", ")
                names = [name.replace("${{ matrix.features }}", value)
                         for name in names for value in values]
            if "${{ matrix.target }}" in names[0]:
                names = [names[0].replace("${{ matrix.target }}", target)
                         for target in re.findall(r"^            target: (.+)$", definition, re.M)]
            expected.update(names)
        self.assertEqual(CI.REQUIRED_JOBS, expected)

    def test_parked_windows_leg_does_not_gate_releases(self):
        # Windows is parked (#1504, #1508): CI still compiles and tests it,
        # but a release must not wait for a Windows job or the PR aggregate
        # that requires that leg.
        self.assertFalse([name for name in CI.REQUIRED_JOBS if "Windows" in name])
        self.assertNotIn("Format, lint, and test", CI.REQUIRED_JOBS)

    def test_main_runs_no_macos_release_build(self):
        # The macOS preview builds share the account's macOS runners; CI on
        # main must not hold them, nor may the gate wait for it.
        self.assertFalse(any("apple-darwin" in name for name in CI.REQUIRED_JOBS))
