"""Run: python3 -m unittest discover -s scripts/release/tests -v"""
import importlib.util
import os
import re
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[3]
CHECKER = ROOT / "scripts/release/check-commit-messages.py"
SPEC = importlib.util.spec_from_file_location("check_commit_messages", CHECKER)
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)


class RuleTests(unittest.TestCase):
    def assertAccepted(self, message):
        self.assertEqual(CHECK.problems(message), [], message)

    def assertRejected(self, message, expected):
        found = " ".join(CHECK.problems(message))
        self.assertNotEqual(found, "", message)
        self.assertIn(expected, found)

    def test_every_published_and_hidden_type_is_accepted(self):
        for name in list(CHECK.PUBLISHED_TYPES) + list(CHECK.HIDDEN_TYPES):
            with self.subTest(type=name):
                self.assertAccepted(f"{name}: change something worth a sentence")
                self.assertAccepted(f"{name}(sidebar): change something worth a sentence")
                self.assertAccepted(f"{name}!: change something worth a sentence")

    def test_a_subject_that_would_land_in_the_wrong_section_is_refused(self):
        for subject in ("Added a pinned sidebar section", "wip", "feature: add a pinned section",
                        "Feat: add a pinned section", "feat add a pinned section", "feat:no space"):
            with self.subTest(subject=subject):
                self.assertRejected(subject, "`type: description`")

    def test_entry_text_rules_match_what_the_release_page_prints(self):
        self.assertRejected("feat: add a pinned sidebar section.", "Drop the full stop")
        self.assertRejected("fix: typo", "at least")
        self.assertRejected("feat: " + "a" * CHECK.MAX_SUBJECT, "keep it within")
        self.assertAccepted("feat: " + "a" * (CHECK.MAX_SUBJECT - len("feat: ")))

    def test_the_squash_merge_pull_request_number_is_not_counted(self):
        subject = "feat: " + "a" * (CHECK.MAX_SUBJECT - len("feat: "))
        self.assertAccepted(subject + " (#1013)")
        self.assertRejected(subject + "a (#1013)", "is 81 characters")
        self.assertRejected(subject + " (#1013) more", "keep it within")

    def test_the_body_must_stay_below_a_blank_line(self):
        self.assertRejected("feat: add a pinned sidebar section\nRationale follows", "line 2 blank")
        self.assertAccepted("feat: add a pinned sidebar section\n\nRationale follows.")

    def test_a_misspelled_breaking_footer_would_publish_as_an_ordinary_entry(self):
        for footer in ("Breaking change: the key is gone.", "breaking-change: the key is gone."):
            with self.subTest(footer=footer):
                self.assertRejected(f"chore: retire the old config key\n\n{footer}", "BREAKING CHANGE:")
        for footer in ("BREAKING CHANGE: the key is gone.", "BREAKING-CHANGE: the key is gone."):
            with self.subTest(footer=footer):
                self.assertAccepted(f"chore: retire the old config key\n\n{footer}")

    def test_prose_may_begin_with_the_words_of_a_footer(self):
        self.assertAccepted("ci: check the commit subjects\n\nA misspelled footer publishes a\n"
                            "breaking change as an ordinary entry.")

    def test_ai_attribution_lines_are_refused(self):
        for line in ("Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>",
                     "co-authored-by: Codex <codex@openai.com>",
                     "Claude-Session: https://claude.ai/code/session_123",
                     "🤖 Generated with [Claude Code](https://claude.com/claude-code)",
                     "Generated with Cursor"):
            with self.subTest(line=line):
                self.assertRejected(f"fix: keep the chat open on long lines\n\nWhy.\n\n{line}",
                                    "AI attribution")

    def test_human_co_authors_and_prose_about_generation_are_accepted(self):
        self.assertAccepted("fix: keep the chat open on long lines\n\n"
                            "Co-Authored-By: Clint Ecker <me@clintecker.com>")
        self.assertAccepted("feat: show generated changelogs\n\n"
                            "The notes are generated with git-cliff from history.")

    def test_attribution_published_before_the_rule_was_enforced_is_left_alone(self):
        message = "fix: keep the chat open on long lines\n\nCo-Authored-By: Claude <noreply@anthropic.com>"
        self.assertEqual(CHECK.problems(message, committed="2026-11-02T10:00:00-07:00"), [])
        self.assertNotEqual(CHECK.problems(message, committed="2026-12-04T10:00:00-07:00"), [])

    def test_git_writes_some_subjects_itself_and_they_are_left_alone(self):
        for subject in ("Merge pull request #59 from penso/worktree/green-harbor-a063",
                        "Merge branch 'main' into feature", 'Revert "feat: add a pinned section"',
                        "fixup! feat: add a pinned section", "squash! feat: add a pinned section"):
            with self.subTest(subject=subject):
                self.assertAccepted(subject)

    def test_comments_and_the_verbose_diff_are_not_part_of_the_message(self):
        self.assertAccepted("feat: add a pinned sidebar section\n"
                            "# Please enter the commit message for your changes.\n"
                            "# On branch main\n")
        self.assertAccepted(f"feat: add a pinned sidebar section\n\n{CHECK.SCISSORS}\n"
                            "diff --git a/x b/x\n+Added a line.\n")
        self.assertRejected("# everything was a comment\n", "empty")

    # Published commits that break a rule. History is not rewritten, so these
    # are listed once here; any other violation still fails.
    KNOWN_VIOLATIONS = {
        # A 94-character subject, merged after the rule and shipped in v20261005.1.
        "2f0347d1b3f078d3e190f4f124ef0c530713753c",
        # Merged in October 2026 while push CI runs were cancelled as superseded.
        "0476469fd1e0d622fb02798f614b22bb30d8ff80",
        "22111c5fbeceb3ec00443f46c9255fac86057279",
        "484315182790701ccb688f380670e3bac0c1feae",
        "864800f5f7eb45a627c34b6399303e43cdc53e61",
        # An 81-character subject inherited from the upstream history with the
        # fork; published before the fork cut its first release.
        "8d8424beacbf42e8c4114083cc4eafd93baceff6",
        # An 83-character subject from a GitHub squash merge, which runs no
        # commit-msg hook; merged 2026-12-06.
        "306784dd04763e8c10fdd382d4fbf5b6a661c9b8",
        # Two long subjects (#516, #534) and a missing type (#538) from 2026-12-11.
        "90815ab7ecefc4e9780bbc9da3ada2a5a79a0232",
        "6e8add1760ef5f6fe8885d3f2beba039fdbc26b2",
        "e4afbb261795d5c6e30370d36627b94db58d228e",
        # Four long merge subjects on 2026-12-14 (#602, #636, #606, #662).
        "a3bc10fc063da3ec3e18e51b2d91b3d4bb44cb20",
        "e295ae1645315bc82f860ee6698bccb3aaf66fcb",
        "1c7208e0203a22cf5df7913377b33002bc4b53ce",
        "a056bde913a1ac966271778005d747fa9102ef36",
        # Three long subjects from the GitHub squash merges of 2026-12-14
        # (#680, #689, #690): the squash title is the PR title with both numbers,
        # and a squash merge runs no commit-msg hook.
        "ef842db5a6a71661fcfc82f41ffc533f48cbd5bb",
        "5646f0d4ae3fcb6f9d4d27a9a9ec68cab914c222",
        "e555380465a42a2839524654f7127ad7ba62fc09",
    }

    def test_this_repository_already_obeys_every_rule(self):
        first = subprocess.run(["git", "-C", str(ROOT), "rev-list", "--max-parents=0", "HEAD"],
                               capture_output=True, text=True, check=True).stdout.split()[0]
        result = subprocess.run(["python3", str(CHECKER), "range", f"{first}..HEAD"],
                                cwd=ROOT, capture_output=True, text=True, timeout=120)
        flagged = set(re.findall(r"^[0-9a-f]{40}$", result.stderr, re.MULTILINE))
        self.assertLessEqual(flagged, self.KNOWN_VIOLATIONS, result.stderr)
        self.assertEqual(result.returncode != 0, bool(flagged), result.stderr)


class HookTests(unittest.TestCase):
    """The hook must refuse a commit, not report one after it exists."""

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="herdr-hook-test-")
        self.addCleanup(self.temp.cleanup)
        self.work = Path(self.temp.name)
        subprocess.run(["git", "init", "--quiet", "--initial-branch=main", str(self.work)], check=True)
        for key, value in (("user.name", "Test"), ("user.email", "test@example.com"),
                           ("commit.gpgsign", "false"), ("core.hooksPath", ".githooks")):
            subprocess.run(["git", "-C", str(self.work), "config", key, value], check=True)
        shutil.copytree(ROOT / ".githooks", self.work / ".githooks")
        # The pre-commit hook runs the Cargo.lock rebuild script.
        shutil.copytree(ROOT / "scripts/git", self.work / "scripts/git")
        (self.work / "scripts/release").mkdir(parents=True)
        shutil.copyfile(CHECKER, self.work / "scripts/release/check-commit-messages.py")

    def commit(self, message):
        return subprocess.run(["git", "-C", str(self.work), "commit", "--allow-empty", "-m", message],
                              capture_output=True, text=True, timeout=60)

    def subjects(self):
        log = subprocess.run(["git", "-C", str(self.work), "log", "--format=%s"],
                             capture_output=True, text=True)
        return log.stdout.split("\n") if log.returncode == 0 else []

    def test_a_bad_subject_never_becomes_a_commit(self):
        result = self.commit("Added a pinned sidebar section")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("`type: description`", result.stderr)
        self.assertEqual(self.subjects(), [])

    def test_a_good_subject_commits_normally(self):
        result = self.commit("feat: add a pinned sidebar section")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("feat: add a pinned sidebar section", self.subjects())


if __name__ == "__main__":
    unittest.main()
