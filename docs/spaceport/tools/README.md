# Specification tools

These local tools validate and navigate **this specification package**. They do not clone a repository, execute product code, contact Herdr, authenticate to a service, or verify desktop behavior.

Use Python 3.10 or newer in an isolated environment:

```sh
python -m venv .venv
# Activate the environment using the command for your shell.
python -m pip install -r tools/requirements.txt
python tools/spec.py render
python tools/spec.py check --write-report
python tools/test_spec.py
python tools/spec.py ready
python tools/spec.py context T00
python tools/spec.py scenarios --next
```

The context command emits a task-specific packet with the applicable requirements, source revisions, open gaps, planned acceptance scenarios and hashes of all authored inputs. Its default ceiling is 65,536 UTF-8 bytes. It refuses overflow rather than silently dropping instructions. This is a byte limit, not a token estimate. A deliberately reviewed larger budget can be passed with `--max-bytes`.

`check --skip-schema` explicitly leaves JSON Schema validation **not run**; it is not an equivalent full check. The validator checks local link targets, not external URLs or Markdown anchor validity. Hashes detect changes, not approval or correctness. Local `.venv`, Git metadata, build output and dependency trees are pruned; authored-input symlinks are refused. Keep the package separate from the application source tree as described in `START_HERE.md`.

## Repository gate

The application repository runs `just check-spec` in `just ci`, and CI runs the same `scripts/check-spec.sh` on every pull request. That gate runs the tool tests and `check --skip-schema` in a virtual environment holding the pinned `requirements.txt`, so cross-file references, evidence paths and generated views cannot drift unnoticed. It does not run JSON Schema validation and it does not rewrite `evidence/validation.json`, which stays a dated record of the full check someone actually ran.

## Task status and gates

`plan/tasks.json` is the sole task-status registry. `gaps` identifies issues the task must read/investigate. `must_close_gaps` identifies issues that must be resolved before that task can be marked `done`. An investigation can finish with an evidenced finding that a capability is still missing. A parity/release task cannot declare success while its required gate remains unresolved.

In `plan/acceptance.json` version 2, Herdr scenarios require both `herdr1` and `core` legs (D58/D71).
RX scenarios declare `platforms` as `desktop` (macos, linux, windows), `mobile` (ios, android) or `all` (D81).
Require exactly one `rex.<platform>` leg for each applicable client. Omit other platforms.
Record the server OS and endpoint mode in the evidence.
Every leg has `status` and `evidence`. Begin at `not_run`. Use `blocked` for an unresolved prerequisite.
`adapter_journeys` is the adapter dimension beside those runtime legs: one cell per adapter, version and platform, with one status per journey step (`passed`, `failed`, `blocked`, `not_run` or `unsupported` where the contract gives the adapter no such capability). A cell is `qualified` only when every step is passed or unsupported, and every cell that is not qualified, plus any adapter/platform pair never run, is listed in `unqualified` with its blocked and not_run steps. [acp-c7a-rollup.md](../evidence/acp-c7a-rollup.md) rolls up the three adapter journeys.
Both `passed` and `failed` require a file. Never count an unsupported action as successful.
Record the resolution and evidence in `plan/gaps.json` before marking a gap resolved.

These tools check structural consistency and that each evidence reference names a file in the package, **not the authenticity or sufficiency of a human's or agent's evidence**. Reviewers must inspect commands, exact code revisions, output and native runtime behavior independently. A forged evidence path or manually edited status is not verification.

## Acceptance scenarios

`plan/acceptance.json` records what was run, so its outcome counts are what an agent should drive up. `python tools/spec.py scenarios` prints those counts and then every scenario under the task whose `acceptance` list names it, with its requirement references. A scenario claimed by several tasks is listed once under the first owner and marked `also` the rest.

- `--status STATUS` keeps one or more statuses; repeat the flag or comma-separate them. `--next` keeps only `not_run` scenarios whose owning task is not `blocked` and whose prerequisites are all `done` or `in_progress`, and names the first one to pick up. A scenario several tasks claim is listed under the first owner that can run it, so a blocked first owner does not hide it.
- Evidence references that are not files in the package are counted at the top, listed with their owning task, and marked on the scenario line.
- `--strict` exits nonzero while any scenario the report lists is `not_run`. It is opt-in; the repository gate above does not pass it. With no `--status` or `--next`, that is the whole register.

Like `check`, this is navigation and presence checking only: it repeats recorded statuses and paths, and never shows that a cited command ran.

## Reproducibility

The pinned requirement records the JSON Schema validator version used to check the package. It is not an application dependency. The standard-library tests include negative fixtures for cycles, duplicate IDs/keys, non-finite JSON, path escape, missing evidence, unresolved completion gates and unsafe outcome claims.

Generated views are `docs/DECISIONS.md` and `docs/IMPLEMENTATION_TASKS.md`; `spec.py render` also writes the combined reading copy `READING_COPY.md`, which is for human review, is not tracked, and should not be edited — a coding agent should generally use the smaller task context. Edit the source documents/registries, not any representation.
