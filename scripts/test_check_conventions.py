"""Tests for scripts/check-conventions.py."""

import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
SPEC = importlib.util.spec_from_file_location(
    "check_conventions", Path(__file__).with_name("check-conventions.py")
)
assert SPEC and SPEC.loader
check = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check)

MANIFEST = """[package]
name = "spaceport-thing"
description = "Does one thing"

[dependencies]
serde = { workspace = true }
spaceport-protocol = { path = "../spaceport-protocol" }
"""


class Repo:
    """A throwaway workspace laid out like this one."""

    def __init__(self) -> None:
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)

    def write(self, path: str, text: str) -> "Repo":
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
        return self

    def findings(self, baseline: str = "") -> list[str]:
        files = sorted(p.relative_to(self.root).as_posix() for p in self.root.rglob("*") if p.is_file())
        return check.findings(self.root, files, check.parse_baseline(baseline))

    def __enter__(self) -> "Repo":
        return self

    def __exit__(self, *_: object) -> None:
        self.dir.cleanup()


class ManifestTests(unittest.TestCase):
    def test_a_conforming_crate_has_no_findings(self) -> None:
        with Repo() as repo:
            repo.write("crates/spaceport-thing/Cargo.toml", MANIFEST)
            repo.write("crates/spaceport-thing/src/lib.rs", "mod error;\npub use error::{Error, Result};\n")
            repo.write("crates/spaceport-thing/src/error.rs", "")
            self.assertEqual(repo.findings(), [])

    def test_a_crate_needs_a_description(self) -> None:
        with Repo() as repo:
            repo.write("crates/spaceport-thing/Cargo.toml", MANIFEST.replace('description = "Does one thing"\n', ""))
            self.assertEqual(repo.findings(), ["description\tcrates/spaceport-thing/Cargo.toml"])

    def test_a_dependency_version_belongs_to_the_workspace(self) -> None:
        with Repo() as repo:
            repo.write(
                "crates/spaceport-thing/Cargo.toml",
                MANIFEST + '\n[target.\'cfg(windows)\'.dev-dependencies]\nwindows-sys = { version = "0.59" }\n',
            )
            self.assertEqual(
                repo.findings(), ["workspace-dependency\tcrates/spaceport-thing/Cargo.toml windows-sys"]
            )

    def test_only_listed_crates_may_depend_on_gpui(self) -> None:
        with Repo() as repo:
            repo.write("crates/spaceport-thing/Cargo.toml", MANIFEST + "gpui = { workspace = true }\n")
            repo.write("crates/spaceport-sidebar/Cargo.toml", MANIFEST.replace("thing", "sidebar") + "gpui = { workspace = true }\n")
            self.assertEqual(repo.findings(), ["gpui-dependency\tcrates/spaceport-thing/Cargo.toml"])

    def test_a_crate_with_an_error_module_exports_error_and_result(self) -> None:
        with Repo() as repo:
            repo.write("crates/spaceport-thing/Cargo.toml", MANIFEST)
            repo.write("crates/spaceport-thing/src/lib.rs", "mod error;\npub use error::Error;\n")
            repo.write("crates/spaceport-thing/src/error.rs", "")
            self.assertEqual(repo.findings(), ["error-export\tcrates/spaceport-thing/src/lib.rs"])

    def test_an_export_may_carry_more_names_and_a_binary_exports_to_its_crate(self) -> None:
        with Repo() as repo:
            repo.write("crates/spaceport-thing/Cargo.toml", MANIFEST)
            repo.write("crates/spaceport-thing/src/lib.rs", "pub use error::{Error, Hint, Result, Violation};\n")
            repo.write("crates/spaceport-thing/src/error.rs", "")
            repo.write("crates/spaceport-tool/Cargo.toml", MANIFEST.replace("thing", "tool"))
            repo.write("crates/spaceport-tool/src/main.rs", "pub(crate) use error::{Error, Result};\n")
            repo.write("crates/spaceport-tool/src/error.rs", "")
            self.assertEqual(repo.findings(), [])


class SourceTests(unittest.TestCase):
    def test_test_bodies_stay_out_of_production_files(self) -> None:
        with Repo() as repo:
            repo.write("crates/a/src/queue.rs", "fn f() {}\n#[cfg(test)]\nmod tests {\n    use super::*;\n}\n")
            repo.write("crates/a/src/ok.rs", "#[cfg(test)]\nmod tests;\n")
            repo.write("crates/a/src/ok/tests.rs", "mod tests {\n}\n")
            self.assertEqual(repo.findings(), ["inline-tests\tcrates/a/src/queue.rs"])

    def test_strings_are_not_error_types_in_production(self) -> None:
        with Repo() as repo:
            repo.write("crates/a/src/one.rs", "fn f() -> Result<(), String> { Ok(()) }\n")
            repo.write("crates/a/src/two.rs", "fn f() -> Result<u8, &'static str> { Ok(1) }\n")
            repo.write("crates/a/src/fine.rs", "fn f() -> Result<String, Error> { todo!() }\n")
            repo.write("crates/a/src/tests.rs", "fn f() -> Result<(), String> { Ok(()) }\n")
            self.assertEqual(
                repo.findings(), ["string-error\tcrates/a/src/one.rs", "string-error\tcrates/a/src/two.rs"]
            )

    def test_tests_do_not_sleep(self) -> None:
        with Repo() as repo:
            repo.write("crates/a/src/x/tests/wait.rs", "fn t() { std::thread::sleep(D); }\n")
            repo.write("crates/a/src/script_tests/wait.rs", "fn t() { std::thread::sleep(D); }\n")
            repo.write("crates/a/tests/live.rs", "fn t() { thread::sleep(D); }\n")
            repo.write("crates/a/src/worker.rs", "fn backoff() { thread::sleep(D); }\n")
            self.assertEqual(
                repo.findings(),
                [
                    "test-sleep\tcrates/a/src/script_tests/wait.rs",
                    "test-sleep\tcrates/a/src/x/tests/wait.rs",
                    "test-sleep\tcrates/a/tests/live.rs",
                ],
            )


class BaselineTests(unittest.TestCase):
    def test_a_baselined_finding_passes(self) -> None:
        with Repo() as repo:
            repo.write("crates/a/src/one.rs", "fn f() -> Result<(), String> { Ok(()) }\n")
            self.assertEqual(repo.findings("string-error\tcrates/a/src/one.rs\n"), [])

    def test_a_fixed_finding_must_leave_the_baseline(self) -> None:
        with Repo() as repo:
            repo.write("crates/a/src/one.rs", "fn f() {}\n")
            self.assertEqual(
                repo.findings("string-error\tcrates/a/src/one.rs\n"),
                ["stale-baseline\tstring-error\tcrates/a/src/one.rs"],
            )

    def test_comments_and_blank_lines_in_the_baseline_are_ignored(self) -> None:
        self.assertEqual(check.parse_baseline("# why\n\ntest-sleep\tcrates/a/tests/x.rs\n"), {"test-sleep\tcrates/a/tests/x.rs"})


if __name__ == "__main__":
    unittest.main()
