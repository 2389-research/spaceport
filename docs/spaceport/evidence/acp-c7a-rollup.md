# ACP C7a — per-adapter chat journey roll-up

Roll-up for [#564](https://github.com/2389-research/spaceport/issues/564), slice C7a of
[#556](https://github.com/2389-research/spaceport/issues/556). It gathers the three
per-adapter journey records — Pi ([#1166](https://github.com/2389-research/spaceport/issues/1166)),
Claude ([#1164](https://github.com/2389-research/spaceport/issues/1164)), Codex
([#1165](https://github.com/2389-research/spaceport/issues/1165)) — into the
`adapter_journeys` cells of [`plan/acceptance.json`](../plan/acceptance.json), and states
what is qualified and what is not.

The journeys are chat-program runs: `sheprd-acp` in a plain terminal, one real adapter
per run, an isolated `HOME`/fixture, no Herdr daemon and no Spaceport window. They do
not replace the `herdr1`/`core` legs of A14–A18/A25: those remain the runtime dimension
under D58/D71 and stay `not_run`, and no scenario leg moved because of this roll-up.

## The cells

| Cell | Adapter | Version | Runtime | Platform | Qualified | Record |
| --- | --- | --- | --- | --- | --- | --- |
| `claude-linux` | claude | 2.1.337 | `sheprd-acp claude`: native `claude` stream-json (no ACP adapter) | linux-x86_64 | no | [acp-journey-claude.md](acp-journey-claude.md) Run 1 |
| `claude-macos` | claude | 2.1.333 | `sheprd-acp claude`: native `claude` stream-json | macos-15.7.1-arm64 | no | [acp-journey-claude.md](acp-journey-claude.md) Run 2 |
| `codex-linux` | codex | 0.174.0 | `sheprd-acp codex`: native `codex app-server` (no ACP adapter) | linux-x86_64 | no | [acp-journey-codex.md](acp-journey-codex.md) Run 1 |
| `codex-macos` | codex | 0.76.0 | `sheprd-acp codex`: native `codex app-server` | macos-15.7.1-arm64 | no | [acp-journey-codex.md](acp-journey-codex.md) Run 2 (codex cannot start on the host) |
| `pi-macos` | pi | 1.10.0 | `sheprd-acp pi`: native `pi --mode rpc` with the restricted trim-pictures extension | macos-15.7.1-arm64 | no | [acp-journey-pi.md](acp-journey-pi.md) |

Never run: **pi on linux-x86_64** (the record is macOS only; listed `unqualified`). The
matrix has no Windows cell: Windows is not named out of scope, and the validator does
not enforce never-run entries, so this line is the record of the gap.

Each cell records its commit, fixture path, driver command, evidence file and capture
directory in `plan/acceptance.json`. The evidence files carry the pinned inputs (OS,
toolchain, adapter version, adapter arguments, fixture sizes), the commands per step and
the screen/raw captures per step.

## The journey matrix

Statuses as recorded in the cells (`unsupported` is the contract's claim in
[`10-acp-chat-contract.md`](../docs/10-acp-chat-contract.md) §11, never a run):

| Step | claude-linux | claude-macos | codex-linux | codex-macos | pi-macos |
| --- | --- | --- | --- | --- | --- |
| launch | passed | passed | passed | blocked | passed |
| resume | blocked | passed | blocked | blocked | blocked |
| send_attachment | passed | passed | passed | passed | passed |
| stream | blocked | blocked | blocked | blocked | blocked |
| question | blocked | blocked | blocked | blocked | blocked |
| approval | blocked | blocked | blocked | blocked | unsupported |
| tool_output | blocked | blocked | blocked | blocked | blocked |
| queue_follow_up | passed | passed | passed | passed | passed |
| stop_resume | blocked | blocked | blocked | blocked | blocked |
| disconnect_reconnect | blocked | blocked | blocked | blocked | blocked |
| recover_refusal | passed | passed | passed | blocked | passed |
| recover_unknown | not_run | not_run | not_run | not_run | not_run |
| complete | blocked | blocked | blocked | blocked | blocked |
| close_ui | not_run | not_run | not_run | not_run | not_run |

What the passing steps show: the program launches a real adapter and draws its ready
line with the adapter's own model/mode line; a prompt with one attached file is sent as
one turn, or queued when the adapter never started (`codex-macos`); a signed-out
refusal is shown in the adapter's own words (Claude: `Not logged
in · Please run /login`; Codex: `401 Unauthorized` from `api.openai.com`; Pi: its
`/login` message) and the refusal holds the queue; a queued follow-up waits behind it
and Esc cancels it; Claude on macOS resumes its own session from Claude's log.

## Why no cell is qualified

Every step that needs a model reply is `blocked` on a disposable credential: the only
sign-in on either host is the operator's own home, which the issues exclude. On
`codex-macos`, codex 0.76.0 cannot start at all (launcher ENOENT), so launch and
refusal are `blocked` there. Two steps are blocked by other prerequisites before the
credential even matters: `stop_resume` needs a running turn and the Spaceport desktop
window (`spaceport chat stop|resume`), and `disconnect_reconnect` needs a running turn
and a second connected client. `close_ui` is `not_run` everywhere because no Spaceport
window was opened; `recover_unknown` is `not_run` everywhere because nothing produced a
lost delivery.

To qualify a cell: (1) give the fixture a disposable credential for that adapter on
that platform, then re-run its driver; (2) open the Spaceport desktop window to cover
`close_ui` and `spaceport chat stop|resume`; (3) produce a lost delivery to cover
`recover_unknown`; (4) connect a second client to cover `disconnect_reconnect`. The
evidence files list the exact command for each.

## What this does not claim

No cell is for remote Core ([#353](https://github.com/2389-research/spaceport/issues/353)),
Rex ([#546](https://github.com/2389-research/spaceport/issues/546),
[#553](https://github.com/2389-research/spaceport/issues/553)) or mobile. The native
platform acceptance matrices [#319](https://github.com/2389-research/spaceport/issues/319)
(macOS), [#320](https://github.com/2389-research/spaceport/issues/320) (Windows) and
[#321](https://github.com/2389-research/spaceport/issues/321) (Linux) own the
desktop-window scenarios; no adapter journey opened a Spaceport window. The adapter
capability claims themselves are the contract's source-observed matrix in §11. These
results feed [#574](https://github.com/2389-research/spaceport/issues/574) (C7d) alongside
the C7b fault matrix and C7c performance record.
