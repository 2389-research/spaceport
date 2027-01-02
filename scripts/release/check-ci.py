#!/usr/bin/env python3
"""ABOUTME: Require the release-required main-branch CI jobs for a release commit.
ABOUTME: Select the repository explicitly, and a CI actor only to pin one login.
"""
import argparse
import json
import os
import re
import subprocess
import sys
import time

REPO = "2389-research/spaceport"
ACTOR = None  # any collaborator may run CI; --actor narrows it to one login
LOGIN = r"[A-Za-z0-9](?:[A-Za-z0-9-]{0,37}[A-Za-z0-9])?"
# Job names are the API contract with ci.yml. Missing/renamed jobs fail closed.
# Windows is parked (#1504, #1508): CI keeps one compile-and-test leg so the
# code keeps building, but no Windows job gates a release. The PR aggregate
# ("Format, lint, and test") includes that parked Windows leg, so releases
# read the release-required platform jobs directly instead. The macOS release
# builds run on pull requests only, so main CI does not hold the account's
# macOS runners. Windows performance remains a separate qualification gap
# under h8g5.
REQUIRED_JOBS = frozenset({
    "Workflow Security", "Commit messages",
    *(f"Format, lint, and test ({runner}, {features})" for runner in
      ("macos-15", "ubuntu-24.04") for features in ("default", "all")),
    "Format, lint, and test (ubuntu-24.04-arm, all)",
    *(f"Release ({target})" for target in
      ("x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu")),
})
# How long a waiting release gate pauses between job checks.
POLL_SECONDS = 30


class CiError(Exception):
    pass


def gh(*args, **kwargs):
    return subprocess.run(["gh", *args], env={**os.environ, "GH_HOST": "github.com"},
                          text=True, **kwargs)


def api(path, *, repo=REPO, paginate=False):
    options = ["--paginate", "--slurp"] if paginate else []
    return json.loads(gh("api", f"repos/{repo}/{path}", *options,
                         check=True, stdout=subprocess.PIPE).stdout)


def eligible(run, sha, actor=None):
    actors = (run["actor"]["login"], run["triggering_actor"]["login"])
    return (run["head_sha"] == sha and run["head_branch"] == "main"
            and run["event"] in ("push", "workflow_dispatch")
            and (actor is None or all(a == actor for a in actors)))


def missing_jobs(jobs):
    successful = {job["name"] for job in jobs
                  if job["status"] == "completed" and job["conclusion"] == "success"}
    return REQUIRED_JOBS - successful


def failed_required_jobs(jobs):
    """Release-required jobs that finished without success, or were skipped."""
    return {job["name"] for job in jobs
            if job["name"] in REQUIRED_JOBS and job["status"] == "completed"
            and job["conclusion"] != "success"}


def jobs_for(run_id, *, repo):
    pages = api(f"actions/runs/{run_id}/jobs?filter=latest&per_page=100", repo=repo, paginate=True)
    return [job for page in pages for job in page["jobs"]]


def require_ci(sha, wait=False, *, repo=REPO, actor=ACTOR):
    while True:
        runs = api(f"actions/workflows/ci.yml/runs?head_sha={sha}&branch=main&per_page=20", repo=repo)
        candidates = [run for run in runs["workflow_runs"] if eligible(run, sha, actor)]
        if not candidates:
            raise CiError(f"No CI run for {sha}. Run "
                          f"`gh workflow run ci.yml --repo {repo} --ref main`, "
                          "wait for it, then retry the release.")
        waiting = None
        for run in candidates:
            jobs = jobs_for(run["id"], repo=repo)
            missing = missing_jobs(jobs)
            if not missing:
                print(f"Release-required CI passed: https://github.com/{repo}/actions/runs/{run['id']}")
                return
            failed = failed_required_jobs(jobs)
            print(f"CI run {run['id']} lacks successful required jobs: {', '.join(sorted(missing))}",
                  file=sys.stderr)
            if failed or run["status"] == "completed":
                continue
            waiting = waiting or run
        if wait and waiting:
            print(f"Waiting for release-required CI: https://github.com/{repo}/actions/runs/{waiting['id']}",
                  flush=True)
            # The release's ci-gate job can watch for over an hour on the
            # workflow token's hourly API budget; poll every 30s, not 3s.
            # Only release-required jobs decide: a parked Windows leg may still
            # be running or fail without holding the release.
            time.sleep(POLL_SECONDS)
            continue
        raise CiError(f"No successful release-required CI jobs for {sha}. Run "
                      f"`gh workflow run ci.yml --repo {repo} --ref main`, "
                      "wait for it, then retry the release.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sha")
    parser.add_argument("--wait", action="store_true")
    parser.add_argument("--repo", default=REPO, help="GitHub owner/repository whose CI must pass")
    parser.add_argument("--actor", default=ACTOR,
                        help="GitHub login required for both CI actors; unset accepts any collaborator")
    args = parser.parse_args()
    if not re.fullmatch(r"[0-9a-f]{40}", args.sha):
        parser.error("sha must be a full lowercase commit SHA")
    if (not re.fullmatch(rf"{LOGIN}/[A-Za-z0-9_.-]+", args.repo)
            or args.repo.split("/")[-1] in (".", "..")):
        parser.error("repo must be a GitHub owner/repository")
    if args.actor is not None and not re.fullmatch(LOGIN, args.actor):
        parser.error("actor must be a GitHub login")
    try:
        require_ci(args.sha, args.wait, repo=args.repo, actor=args.actor)
    except (CiError, OSError, subprocess.CalledProcessError, ValueError, KeyError) as error:
        print(f"CI release gate failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
