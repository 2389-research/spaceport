"""Tests for scripts/upstream-census.py."""

import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

# Loading the hyphenated script as a module would leave a __pycache__ beside it.
sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location(
    "upstream_census", Path(__file__).with_name("upstream-census.py")
)
assert SPEC and SPEC.loader
upstream_census = importlib.util.module_from_spec(SPEC)
# Dataclasses look their module up by name.
sys.modules["upstream_census"] = upstream_census
SPEC.loader.exec_module(upstream_census)


# Each fixture tree lives until the interpreter ends, so a test needs no cleanup.
TREES: list[tempfile.TemporaryDirectory] = []


def tree(*paths: str) -> Path:
    """A checkout holding these files, for the existence check alone."""
    directory = tempfile.TemporaryDirectory()
    TREES.append(directory)
    root = Path(directory.name)
    for path in paths:
        (root / path).parent.mkdir(parents=True, exist_ok=True)
        (root / path).write_text("")
    return root


def commit(sha: str, subject: str, *paths: str, merged: bool = False):
    return upstream_census.Commit(sha, subject, tuple(paths), merged)


class MappingTests(unittest.TestCase):
    def test_an_upstream_crate_takes_our_name(self) -> None:
        self.assertEqual(
            upstream_census.map_path("crates/sheprd-live/src/state.rs"),
            "crates/spaceport-live/src/state.rs",
        )

    def test_a_bare_crate_name_takes_our_name(self) -> None:
        self.assertEqual(upstream_census.map_path("sheprd-client"), "spaceport-client")

    def test_untouched_directories_keep_their_paths(self) -> None:
        for path in (
            "docs/notes-upstream.md",
            "mobile/ios/ContentView.swift",
            "scripts/release/sheprd-notarize.sh",
            ".github/workflows/ci.yml",
        ):
            with self.subTest(path=path):
                self.assertEqual(upstream_census.map_path(path), path)

    def test_a_path_outside_the_untouched_directories_takes_our_name(self) -> None:
        self.assertEqual(
            upstream_census.map_path("assets/branding/sheprd-repository.png"),
            "assets/branding/spaceport-repository.png",
        )


class ScopeTests(unittest.TestCase):
    def test_a_file_we_have_is_a_port_path(self) -> None:
        root = tree("crates/spaceport-client/src/ssh.rs")
        self.assertEqual(
            upstream_census.port_paths(("crates/sheprd-client/src/ssh.rs",), root),
            ("crates/spaceport-client/src/ssh.rs",),
        )

    def test_a_new_file_in_a_crate_we_have_is_a_port_path(self) -> None:
        root = tree("crates/spaceport-client/Cargo.toml")
        self.assertEqual(
            upstream_census.port_paths(("crates/sheprd-client/src/added.rs",), root),
            ("crates/spaceport-client/src/added.rs",),
        )

    def test_an_absent_crate_is_out_of_scope(self) -> None:
        root = tree("crates/spaceport-client/src/ssh.rs")
        self.assertEqual(
            upstream_census.port_paths(("crates/sheprd-orchestrator/src/lib.rs",), root), ()
        )

    def test_a_commit_keeps_only_the_paths_we_have(self) -> None:
        root = tree("crates/spaceport-live/src/state.rs")
        self.assertEqual(
            upstream_census.port_paths(
                (
                    "crates/sheprd-live/src/state.rs",
                    "crates/sheprd-orchestrator/src/lib.rs",
                    "docs/plans/orchestration.md",
                ),
                root,
            ),
            ("crates/spaceport-live/src/state.rs",),
        )


class KindTests(unittest.TestCase):
    def test_a_fix_or_a_perf_is_bug_shaped(self) -> None:
        for subject in (
            "fix: import Endpoint in the fixture",
            "fix(chat): keep line breaks",
            "perf(chat): show a chat at once",
            "fix(windows)!: stop hanging",
        ):
            with self.subTest(subject=subject):
                self.assertEqual(upstream_census.kind_of(subject), "bug")

    def test_a_feat_is_a_feature(self) -> None:
        for subject in ("feat: share the picker", "feat(acp)!: report resume"):
            with self.subTest(subject=subject):
                self.assertEqual(upstream_census.kind_of(subject), "feature")

    def test_every_other_prefix_is_skipped(self) -> None:
        for subject in (
            "chore: bump deps",
            "docs: explain the roster",
            "ci: trim the matrix",
            "test(chat): compare paths",
            "refactor: share the move",
            "style: reflow",
            "build: pin the toolchain",
            "Merge pull request #2062 from sheprd-labs/feat/x",
            "Show backend names in terminal tabs",
            "fixup a typo",
        ):
            with self.subTest(subject=subject):
                self.assertEqual(upstream_census.kind_of(subject), "skipped")

    def test_a_skipped_commit_is_grouped_by_its_prefix(self) -> None:
        self.assertEqual(upstream_census.why_skipped("chore: bump deps"), "chore")
        self.assertEqual(
            upstream_census.why_skipped("Merge pull request #1 from x"),
            "no conventional prefix",
        )
        self.assertEqual(
            upstream_census.why_skipped("Show backend names"), "no conventional prefix"
        )


class ImpactTests(unittest.TestCase):
    def test_a_crash_or_a_loss_scores_worst(self) -> None:
        for subject in (
            "fix(chat): stop the panic when a pane closes",
            "fix: don't crash on an empty roster",
            "fix(machine): reclaim the leaked framebuffer",
            "fix(client): keep a long log from being truncated",
            "fix(live): recover a lost drag payload",
            "fix(control): stop a deadlock on shutdown",
        ):
            with self.subTest(subject=subject):
                self.assertEqual(upstream_census.impact(subject), 3)

    def test_a_wrong_missing_or_slow_thing_scores_two(self) -> None:
        for subject in (
            "fix(sidebar): keep a dropped badge",
            "fix(chat): show the missing label",
            "fix(window): never reuse a stale frame",
            "perf(ssh): start ssh by absolute path so it spawns without forking",
            "fix(overview): stop a slow refresh",
        ):
            with self.subTest(subject=subject):
                self.assertEqual(upstream_census.impact(subject), 2)

    def test_any_other_fix_scores_one(self) -> None:
        for subject in (
            "fix: import Endpoint in the fixture",
            "fix(window): gate test-only next_window re-export behind cfg(test)",
            # `trace` is not a race, `change` is not a hang.
            "fix(chat): print the stack trace of a failed spawn",
            "fix(chat): change the tab order",
        ):
            with self.subTest(subject=subject):
                self.assertEqual(upstream_census.impact(subject), 1)


class RankingTests(unittest.TestCase):
    def test_a_tie_takes_fewest_port_paths_first_then_sha(self) -> None:
        root = tree(
            "crates/spaceport-live/src/one.rs",
            "crates/spaceport-live/src/two.rs",
            "crates/spaceport-client/src/three.rs",
        )
        items = upstream_census.survey(
            [
                commit("bbb", "fix: two files", "crates/sheprd-live/src/one.rs", "crates/sheprd-live/src/two.rs"),
                commit("ccc", "fix: one file, later sha", "crates/sheprd-live/src/one.rs"),
                commit("aaa", "fix: one file", "crates/sheprd-live/src/one.rs"),
                commit("ddd", "feat: two files", "crates/sheprd-client/src/three.rs"),
            ],
            root,
        )
        self.assertEqual(
            [item.commit.sha for item in upstream_census.in_scope(items, "bug")],
            ["aaa", "ccc", "bbb"],
        )

    def test_a_four_file_crash_outranks_a_one_file_fix(self) -> None:
        root = tree(
            "crates/spaceport-live/src/one.rs",
            "crates/spaceport-live/src/two.rs",
            "crates/spaceport-live/src/three.rs",
            "crates/spaceport-client/src/four.rs",
            "crates/spaceport-gpui/src/trivia.rs",
        )
        items = upstream_census.survey(
            [
                commit("a" * 40, "fix: gate a test-only helper", "crates/sheprd-gpui/src/trivia.rs"),
                commit(
                    "b" * 40,
                    "fix(live): stop the panic that drops every frame",
                    "crates/sheprd-live/src/one.rs",
                    "crates/sheprd-live/src/two.rs",
                    "crates/sheprd-live/src/three.rs",
                    "crates/sheprd-client/src/four.rs",
                ),
            ],
            root,
        )
        self.assertEqual(
            [item.commit.sha for item in upstream_census.in_scope(items, "bug")],
            ["b" * 40, "a" * 40],
        )

    def test_a_commit_out_of_scope_is_listed_apart(self) -> None:
        root = tree("crates/spaceport-live/src/one.rs")
        items = upstream_census.survey(
            [
                commit("aaa", "fix(orchestrator): gone", "crates/sheprd-orchestrator/src/lib.rs"),
                commit("bbb", "chore: bump deps", "crates/sheprd-live/src/one.rs"),
            ],
            root,
        )
        self.assertEqual([item.commit.sha for item in upstream_census.out_of_scope(items)], ["aaa"])
        self.assertEqual([item.commit.sha for item in upstream_census.skipped(items)], ["bbb"])
        self.assertEqual(upstream_census.in_scope(items, "bug"), [])


class RenderTests(unittest.TestCase):
    def items(self):
        root = tree(
            "crates/spaceport-live/src/one.rs",
            "crates/spaceport-live/src/two.rs",
            "crates/spaceport-client/src/three.rs",
        )
        return upstream_census.survey(
            [
                commit("a" * 40, "fix: two files", "crates/sheprd-live/src/one.rs", "crates/sheprd-live/src/two.rs"),
                commit("b" * 40, "fix: one file", "crates/spaceport-client/src/three.rs"),
                commit("c" * 40, "fix(orchestrator): gone", "crates/sheprd-orchestrator/src/lib.rs"),
                commit("d" * 40, "chore: bump deps", "crates/sheprd-live/src/one.rs"),
            ],
            root,
        )

    def worktrees(self):
        """Three commits on one path, one on a second, one on a third."""
        root = tree(
            "crates/spaceport-gpui/src/work/worktrees.rs",
            "crates/spaceport-client/src/socket.rs",
            "docs/cli.md",
        )
        return upstream_census.survey(
            [
                commit(
                    "a" * 40,
                    "fix(control): gate unix-only Creating test helpers on unix",
                    "crates/sheprd-gpui/src/work/worktrees.rs",
                ),
                commit(
                    "b" * 40,
                    "fix(ci): gate unix-only Creating test helpers in worktrees.rs",
                    "crates/sheprd-gpui/src/work/worktrees.rs",
                ),
                commit(
                    "c" * 40,
                    "fix(windows): gate Unix-only Creating test helpers under cfg(all(test, unix))",
                    "crates/sheprd-gpui/src/work/worktrees.rs",
                ),
                commit(
                    "d" * 40,
                    "fix(client): keep the socket open when a write fills",
                    "crates/spaceport-client/src/socket.rs",
                ),
                commit("e" * 40, "fix(docs): say how to read the census", "docs/cli.md"),
            ],
            root,
        )

    def test_a_section_names_the_sha_the_subject_and_our_paths(self) -> None:
        text = "\n".join(
            upstream_census.render_section(
                "In-scope bug fixes", upstream_census.in_scope(self.items(), "bug"), 40
            )
        )
        self.assertIn("## In-scope bug fixes (2)", text)
        self.assertIn(f"- `{'b' * 40}` fix: one file — `crates/spaceport-client/src/three.rs`", text)
        self.assertIn("`crates/spaceport-live/src/one.rs`", text)
        # One file ranks above two, and nothing is withheld under the cap.
        self.assertLess(text.index(f"`{'b' * 40}`"), text.index(f"`{'a' * 40}`"))
        self.assertNotIn("withheld", text)

    def test_a_capped_section_says_how_many_it_withheld(self) -> None:
        text = "\n".join(
            upstream_census.render_section(
                "In-scope bug fixes", upstream_census.in_scope(self.items(), "bug"), 1
            )
        )
        self.assertIn("1 of 2 withheld (`--max 1`)", text)
        self.assertNotIn(f"`{'a' * 40}`", text)

    def test_items_sharing_a_first_path_render_once_with_their_count(self) -> None:
        text = "\n".join(
            upstream_census.render_section(
                "In-scope bug fixes", upstream_census.in_scope(self.worktrees(), "bug"), 40
            )
        )
        self.assertEqual(text.count("- `crates/spaceport-gpui/src/work/worktrees.rs` ×3"), 1)
        for sha in ("a" * 40, "b" * 40, "c" * 40):
            self.assertIn(f"`{sha}`", text)
        # The other two paths each keep their own row, so nothing is hidden.
        self.assertIn(f"- `{'d' * 40}` fix(client): keep the socket open", text)
        self.assertIn(f"- `{'e' * 40}` fix(docs): say how to read the census", text)
        self.assertNotIn("withheld", text)

    def test_a_long_collapsed_line_names_three_shas_then_counts_the_rest(self) -> None:
        root = tree("crates/spaceport-live/src/one.rs")
        items = upstream_census.survey(
            [
                commit(f"{index:040x}", f"fix: gate helper {index}", "crates/sheprd-live/src/one.rs")
                for index in range(1, 6)
            ],
            root,
        )
        text = "\n".join(
            upstream_census.render_section(
                "In-scope bug fixes", upstream_census.in_scope(items, "bug"), 40
            )
        )
        self.assertIn("`crates/spaceport-live/src/one.rs` ×5", text)
        self.assertIn("; +2 more", text)
        self.assertNotIn(f"`{5:040x}`", text)

    def test_a_cap_counts_collapsed_groups_not_commits(self) -> None:
        text = "\n".join(
            upstream_census.render_section(
                "In-scope bug fixes", upstream_census.in_scope(self.worktrees(), "bug"), 1
            )
        )
        self.assertIn("×3", text)
        self.assertIn("2 of 3 withheld (`--max 1`)", text)
        self.assertNotIn(f"- `{'d' * 40}`", text)

    def test_the_counts_table_separates_in_scope_from_out(self) -> None:
        text = "\n".join(upstream_census.render_counts(self.items()))
        self.assertIn("| bug-shaped (`fix`/`perf`) | 3 |", text)
        self.assertIn("| bug-shaped in our tree | 2 |", text)
        self.assertIn("| out of scope (no path in our tree) | 1 |", text)
        self.assertIn("| skipped (not a fix) | 1 |", text)

    def test_merges_are_counted_apart_from_their_subject(self) -> None:
        items = upstream_census.survey(
            [
                commit("a" * 40, "feat(linux): add browser tabs", merged=True),
                commit("b" * 40, "chore: merge main into a branch", merged=True),
            ],
            tree(),
        )
        counts = "\n".join(upstream_census.render_counts(items))
        self.assertIn("| merges | 2 |", counts)
        # A merge is classified by its subject like any other commit.
        self.assertIn("| features (`feat`) | 1 |", counts)
        self.assertIn("| skipped (not a fix) | 1 |", counts)

    def test_the_report_header_names_both_shas_and_the_date(self) -> None:
        text = upstream_census.render(self.items(), "a" * 40, "b" * 40, "2026-12-09", 40)
        self.assertTrue(text.startswith("# Upstream census — 2026-12-09"))
        self.assertIn(f"Range: `{'a' * 40}` to `{'b' * 40}`", text)
        self.assertIn("<details>", text)

    def test_the_clusters_tally_in_scope_fixes_per_area(self) -> None:
        root = tree(
            "crates/spaceport-gpui/src/a.rs",
            "crates/spaceport-gpui/src/b.rs",
            "docs/cli.md",
            "scripts/release/sheprd-notarize.sh",
        )
        items = upstream_census.survey(
            [
                # Two paths of one area in one commit are one fix.
                commit(
                    "a" * 40,
                    "fix(chat): keep a line break",
                    "crates/sheprd-gpui/src/a.rs",
                    "crates/sheprd-gpui/src/b.rs",
                ),
                commit("b" * 40, "fix(window): gate a helper", "crates/sheprd-gpui/src/a.rs"),
                commit("c" * 40, "fix(docs): say how to read the census", "docs/cli.md"),
                commit("d" * 40, "fix(ci): trim the notarize wait", "scripts/release/sheprd-notarize.sh"),
                commit("e" * 40, "feat(chat): share the picker", "crates/sheprd-gpui/src/b.rs"),
            ],
            root,
        )
        self.assertEqual(
            upstream_census.cluster_tally(items),
            [("crates/spaceport-gpui", 2, 2), ("docs", 1, 1), ("scripts", 1, 1)],
        )

    def test_the_clusters_table_is_capped_and_says_how_many_areas_it_withheld(self) -> None:
        ours = [f"crates/spaceport-c{index:02d}/src/lib.rs" for index in range(13)]
        items = upstream_census.survey(
            [
                commit(f"{index:040x}", "fix: keep a value", f"crates/sheprd-c{index:02d}/src/lib.rs")
                for index in range(13)
            ],
            tree(*ours),
        )
        text = "\n".join(upstream_census.render_clusters(items))
        self.assertIn("| `crates/spaceport-c00` | 1 | 1 |", text)
        self.assertIn("1 of 13 areas withheld", text)
        self.assertNotIn("spaceport-c12", text)


class StateTests(unittest.TestCase):
    def test_the_state_round_trips(self) -> None:
        path = tree() / "state.json"
        upstream_census.write_state(path, "a" * 40, "2026-12-09")
        self.assertEqual(
            upstream_census.read_state(path),
            {"last_seen": "a" * 40, "reviewed_at": "2026-12-09"},
        )


if __name__ == "__main__":
    unittest.main()
