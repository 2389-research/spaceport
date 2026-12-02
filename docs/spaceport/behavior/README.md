<!-- ABOUTME: Explains the behavior spec CSV, its columns, and its status flow. -->
<!-- ABOUTME: Records the approved scope of the behavior-spec task. -->
# Behavior spec

`behavior-spec.csv` maps each desktop feature to its behavior as the code implements it.
It is the single source of truth for the spec → test → fix → verify loop.
It does not replace `../plan/acceptance.json`, which holds the fork's requirements.
Rows cite related acceptance scenario IDs in `acceptance_refs` instead of copying them.

## Scope

Approved by Doctor Biz on 2026-12-01: the desktop app only.
That means every `crates/spaceport-*` crate and the `spaceport` control CLI.
`mobile/`, `website/`, `landing/`, and release tooling are out of scope.

## Columns

| Column | Meaning |
| --- | --- |
| `id` | Stable row ID, `<AREA>-<NNN>` |
| `area` | Feature area |
| `feature` | Short feature name |
| `user_story` | As a …, I want …, so that … |
| `expected_behavior` | Behavior as the code implements it |
| `source` | `path:function` citations, separated by `; ` |
| `test_method` | `e2e-cli`, `live`, `gpui-headless`, `unit`, `native-gui`, or `static` |
| `status` | `Spec'd`, `Tested-Pass`, `Tested-Fail`, `Fixed`, `Verified`, or `Blocked` |
| `defects` | Defect IDs and one-line summaries |
| `defect_type` | `functional` or `ux` |
| `open_questions` | Ambiguous or undefined behavior; never guessed |
| `evidence` | Test names, commands, and result summaries |
| `acceptance_refs` | Related `acceptance.json` scenario IDs |

`Blocked` means no available method can run the test, such as a native window while the screen is locked.

## Running the suite

The all-features build links Sparkle, so it needs the pinned SDK.
Fetch it once with CI's script, then point the build at it:

```sh
bash scripts/release/prepare-sparkle-sdk.sh "$SDK_DIR"
SPARKLE_FRAMEWORK_PATH="$SDK_DIR" DYLD_FRAMEWORK_PATH="$SDK_DIR" \
  cargo nextest run --locked --workspace --all-features --profile ci --no-fail-fast
python3 docs/spaceport/behavior/suite_results.py target/nextest/ci/junit.xml <label>
```

`suite_results.py` only promotes `Spec'd` rows.
A row with a suspected defect, or a test the run did not contain, stays `Spec'd`.
Ignored live tests and other platforms' tests never appear in a macOS run.

Run the live suites against installed runtimes in isolated sandboxes:

```sh
HERDR_TEST_TMPDIR=/tmp just test-live ~/.local/bin/herdr
HERDR_TEST_TMPDIR=/tmp just test-core ~/.local/bin/herdr-core
```
