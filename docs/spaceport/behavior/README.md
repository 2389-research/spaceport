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

Test depth, decided by Doctor Biz on 2026-12-01 after the coverage audit: re-map only.
Map each row's claims to tests that already exist, and record each claim no test asserts.
Write new tests only for the rows that had no test at all.
A row whose claims are not all asserted stays `Spec'd`, with its untested claims listed in `evidence`.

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

## How strong a pass is

`Tested-Pass` does not always mean the same thing. Read the `evidence` tag to see which kind of pass a row has:

| Evidence tag | What it proves |
| --- | --- |
| `[<run>] suite: N/N matched tests passed` | The tests the cataloging agent named all passed. Nobody has checked that they assert the row's behavior. Treat it as probably fine, not proven. |
| `[audit-…] COVERED` | A reviewer read the named tests and confirmed they assert the row's core behavior. |
| `[test-…]` | A test written or found for this row in the test step passed. |
| `[e2e-…]` | The behavior was driven through the running app. |

A row reaches `Verified` only with one of the last three tags.
A row whose re-map lists untested claims stays `Spec'd`, even when a later pass is green.
A row with a fixed defect is `Verified` when the defect's regression test passed on the merged branch and no re-map lists other untested claims.

## Running the suite

The all-features build links Sparkle, so it needs the pinned SDK.
Fetch it once with CI's script, then point the build at it:

```sh
bash scripts/release/prepare-sparkle-sdk.sh "$SDK_DIR"
SPARKLE_FRAMEWORK_PATH="$SDK_DIR" DYLD_FRAMEWORK_PATH="$SDK_DIR" \
  cargo nextest run --locked --workspace --all-features --profile ci --no-fail-fast
cp target/nextest/ci/junit.xml "$RUN_DIR/suite.xml"
python3 docs/spaceport/behavior/suite_results.py <label> "$RUN_DIR"/*.xml
```

`suite_results.py` only promotes `Spec'd` rows.
A row with a suspected defect, or a test the run did not contain, stays `Spec'd`.
Ignored live tests and other platforms' tests never appear in a macOS run.

Run the live suites against installed runtimes in isolated sandboxes:

```sh
HERDR_TEST_TMPDIR=/tmp HERDR_TEST_BINARY=~/.local/bin/herdr \
HERDR_CORE_TEST_BINARY=~/.local/bin/herdr-core \
HERDR_TEST_SSH=<host> HERDR_MUX_TEST_SSH=<host> \
  cargo nextest run --locked -p spaceport-client -p spaceport-core-client \
  --run-ignored only --profile ci -j1 --no-fail-fast
cp target/nextest/ci/junit.xml "$RUN_DIR/live.xml"
```

The SSH tests need a host that accepts noninteractive SSH; they only run `echo`.

Credit Linux and Windows tests from a green CI run at the same commit:

```sh
gh run view <run-id> --log > "$RUN_DIR/run.log"
python3 docs/spaceport/behavior/ci_log_junit.py "$RUN_DIR/run.log" "$RUN_DIR/ci.xml"
```

## Re-mapping claims to tests

`remap_results.py` takes per-row claim maps and the JUnit reports of the runs.
A claim counts as asserted when one of its tests passed in a run.
Tests are matched by function name, so two same-named tests in different modules can match each other.
A row becomes `Verified` only when every claim counts; the rest list their untested claims in `evidence`.

## Open questions

Product decisions on `open_questions` are collected at https://artifacts.folk-fujita.ts.net/p/spaceport-behavior-decisions/.
That page holds a recommendation per question and a Decision field for Doctor Biz.
Doctor Biz decided all 90 open questions on 2026-12-02; `decisions.tsv` is the Git copy of that page.
Notes marked "answered from code" were settled by reading the code, not asked.
`decided-changes.md` groups the decided work into branches; `decided-targets.jsonl` holds each row's target behavior.
After updating either file, run `python3 apply_decisions.py 2026-12-02` to write them into the CSV.
Reconcile accepted decisions back into this CSV and the code; the CSV stays canonical.
