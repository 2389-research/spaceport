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

The application repository runs `just check-spec` in `just ci`, and CI runs the same `scripts/check-spec.sh` on every pull request. That gate runs the tool tests and `check` — with JSON Schema validation — in a virtual environment holding the pinned `requirements.txt`, so cross-file references, evidence paths, generated views and the control schema cannot drift unnoticed. It does not rewrite `evidence/validation.json`, which stays a dated record of the full check someone actually ran.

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

## Qualification probes

The shell scripts in this directory are not part of the specification gate and
run no check above. Each one drives a real Rex endpoint from an isolated Spaceport
sandbox and leaves its private directory behind for review:
[`probe-rex-macos.sh`](probe-rex-macos.sh) a disposable local server,
[`probe-rex-ssh.sh`](probe-rex-ssh.sh) an authorized Linux fixture, and
[`probe-rex-direct.sh`](probe-rex-direct.sh) one built-in Tailscale HTTPS origin.

`probe-rex-direct.sh` is the direct-transport journey, and it is the vehicle for
the `direct-https-interactive` scenario in the
[failure harness index](../evidence/rex-failure-scenarios.json). It takes an
explicit Spaceport binary and one endpoint:

```sh
bash docs/spaceport/tools/probe-rex-direct.sh /absolute/path/to/spaceport https://<node>.<tailnet>.ts.net
```

The endpoint must be a Rex built-in HTTPS origin: the node's complete MagicDNS
name, port 443, no path and no user part, lowercase after the app's own
normalization. The script then checks the client's identity rules on both
channels, and drives Add Device, the saved catalog, the roster, first paint and a
reconnect through the native window in a private root, with its own `HOME`,
`XDG_*`, `TMPDIR` and Herdr socket paths so no user configuration, daemon or
Herdr client is read. It records the transport, the server version, the api
revision and the abilities this client negotiated in that root's `doctor.json`,
which quotes no address, account or terminal text. The binary must be built on
macOS with `--features integration-test`, because the window fixture exists only
in that build.

`--gate` runs the refusals alone and dials nothing. Each refusal and each
unfinished step has its own exit code, so a report states which happened rather
than quoting a message: 2 usage, 3 endpoint, 4 binary, 5 platform, 6 a saved
device in the sandbox that is not this endpoint, 7 identity, 8 the window
fixture, and 9 a journey step this build cannot run against a direct endpoint.
Paste, large output, shared input and create have no such vehicle yet; they are
named in the run's step table and the run exits 9 instead of reporting them as
run. Keep the private root private: it holds the saved device, the window logs
and the qualification record of whatever this run did.

## Reproducibility

The pinned requirement records the JSON Schema validator version used to check the package. It is not an application dependency. The standard-library tests include negative fixtures for cycles, duplicate IDs/keys, non-finite JSON, path escape, missing evidence, unresolved completion gates and unsafe outcome claims.

Generated views are `docs/DECISIONS.md` and `docs/IMPLEMENTATION_TASKS.md`; `spec.py render` also writes the combined reading copy `READING_COPY.md`, which is for human review, is not tracked, and should not be edited — a coding agent should generally use the smaller task context. Edit the source documents/registries, not any representation.
