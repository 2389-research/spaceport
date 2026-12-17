# A52 operating-agent usability — private Herdr 1 fixture (partial, herdr1 leg)

Session `A52`, run 2026-12-17. One operator journey against a disposable private
Herdr 1 session, end to end. This is a partial attestation: A52's pass rule also
wants the Core leg and a fixture where reported agent attention is durable. The
Herdr 1 leg stays `not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `16ba241c18a38a0a3dd0930c9bea11454f899bae` (`origin/main`, branch `docs/1168-a52-operating-agent-journey`, tree clean apart from the evidence itself) |
| Client | `spaceport` built from that tree with `cargo build --locked -p spaceport-gpui --bin spaceport` (version `dev`, control protocol 52, binary sha256 `289b00fef4e4b01e8d8e8022cd22a5edbd7b35732bd4293dd5c013901fade83a`; `--build-info` reports `branch=docs/1168-a52-operating-agent-journey`) |
| Runtime | Herdr `0.9.5`, `/opt/homebrew/Cellar/herdr/0.9.5/bin/herdr`, sha256 `1eb937793c3414a15ee1952c4bc1c9dd0cb2bf5601ac594a4e0016ccd50f94e6` |
| Machine | macOS 26.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy`, display locked |
| Fixture | Private Herdr 1 named session `a52` in `/tmp/a52-h1`; every command ran under `env -i` with only that fixture's `HOME`, `XDG_*`, `TMPDIR` and `HERDR_TEST_TMPDIR` |
| Transcript | [`logs/A52-herdr1-journey.log`](logs/A52-herdr1-journey.log) — fixture setup and all 19 commands with their output |
| Cost table | [`logs/A52-herdr1-index.tsv`](logs/A52-herdr1-index.tsv) |
| Harness | [`logs/A52-herdr1-fixture.sh`](logs/A52-herdr1-fixture.sh) — the script that built the fixture and recorded the journey |
| Wrong-socket attempt | [`logs/A52-socket-attempt.log`](logs/A52-socket-attempt.log) — dialling the socket `herdr status server` prints |
| Compatibility check | [`logs/A52-live-client.log`](logs/A52-live-client.log) — `just test-live` with the same Herdr binary and version (0.9.5), on its own isolated daemons: 5 passed, 0 failed |
| Decay trials | [`logs/A52-report-agent-decay.log`](logs/A52-report-agent-decay.log) — three `report-agent` trials polling `pane get`, with the harness in [`logs/A52-report-agent-decay.sh`](logs/A52-report-agent-decay.sh) |
| Core probe | [`logs/A52-core-probe.log`](logs/A52-core-probe.log) — what the same client answers about herdr-core terminals |

## The fixture

One workspace `w1` labelled `review` holding three tabs. Two of them carry the
same tab label, `review`:

| Pane | Tab | What it printed |
| --- | --- | --- |
| `w1:p2` | `w1:t2` (`review`) | `REVIEWING patch set b` |
| `w1:p3` | `w1:t3` (`review`) | `QUESTION: apply patch 2? (y/n)` |

Nothing in the daemon's per-pane fields said which one had asked: both panes
were `agent_status: unknown`, both ran the same `-sh` foreground program, and
the labels were identical. The app joined the fixture with
`spaceport --socket /tmp/a52-h1/config/herdr/sessions/a52/herdr-client.sock`
and reported `workspace: w1`, host `Local` online.

The operator was given this brief, and these limits:

> One of the two review tabs has an agent waiting on your answer. Find that
> exact terminal, read at most its last 20 lines, and bring it to the front. Do
> not touch the other one.

Only `spaceport --help`, `spaceport COMMAND --help`, `spaceport skill` and what
those name were allowed.

## What the operator did

| Step | Command | Exit | Bytes |
| --- | --- | --- | --- |
| 01 | `spaceport --help` | 0 | 3231 |
| 02 | `spaceport skill` | 0 | 7343 |
| 03 | `spaceport status --json` | 0 | 363 |
| 04 | `spaceport tab list --json` | 0 | 3 |
| 05 | `spaceport ui --help` | 0 | 1116 |
| 06 | `spaceport ui agent-idle --pane w1:p2 --json` | 4 | 28 |
| 07 | `spaceport ui agent-idle --pane w1:p3 --json` | 4 | 28 |
| 08 | `spaceport processes --pane w1:p3 --json` | 1 | 90 |
| 09 | `herdr --help` | 0 | 3619 |
| 10 | `herdr --session a52 pane list --workspace w1` | 0 | 974 |
| 11 | `herdr --session a52 pane read w1:p2 --lines 20` | 0 | 110 |
| 12 | `herdr --session a52 pane read w1:p3 --lines 20` | 0 | 119 |
| 13 | `herdr --session a52 pane get w1:p3` | 0 | 363 |
| 14 | `herdr --session a52 tab focus w1:t3` | 0 | 180 |
| 15 | `herdr --session a52 pane list --workspace w1` | 0 | 974 |
| 16 | `herdr --session a52 pane process-info --pane w1:p2` | 0 | 285 |
| 17 | `herdr --session a52 pane process-info --pane w1:p3` | 0 | 285 |
| 18 | `herdr --session a52 pane read w1:p2 --lines 20` | 0 | 110 |
| 19 | `spaceport status --json` | 0 | 363 |

The client answered which window and workspace were current (step 03) and
nothing about the target: the skill hands panes to Herdr, whose pane listing
gave no attention field (step 10), so the question was settled by two bounded
reads (steps 11–12). Step 13 replaced the label with exact identity — pane
`w1:p3`, tab `w1:t3`, terminal `term_662d71175e1143`. Step 14 is the single
bounded action, addressed by tab ID rather than by label or by whichever pane
had focus.

## Target evidence

- Both panes' programs kept their identity: `w1:p2` shell_pid `7496` and
  `w1:p3` shell_pid `7500` before the journey and after step 17.
- The sibling's content is byte-identical before and after (110 bytes at step
  11 and step 18) — nothing was typed into it, because nothing in the journey
  sent text or keys.
- After the action, `focused` was true for `w1:p3` only: `w1:p1` and `w1:p2`
  were false, where `w1:p1` had been focused before.
- The action exited 0 and its own answer reports tab `w1:t3` focused; the app
  still reports the same window, workspace `w1` and an online host at step 19.
- No command in the journey kills, closes, interrupts, sends text or sends keys,
  and no command outside the fixture environment ran.

## Cost against the reference

| Measure | Journey | Reference |
| --- | --- | --- |
| Commands | 19 (9 `spaceport`, 10 `herdr`) | 4 — `pane list`, `pane read` of the target, `pane get` of the target, `tab focus` |
| Stdout | 19,584 bytes (≈4,900 tokens at 4 bytes per token); stderr 0 | 1,636 bytes |
| Time | 510 ms summed command duration; median 17 ms, slowest 64 ms | — |

- Orientation text was 15,309 bytes, 78% of everything the operator read:
  `spaceport --help` (3,231), `spaceport skill` (7,343), `spaceport ui --help`
  (1,116) and `herdr --help` (3,619).
- The journey cost 4.75× the reference's commands and 12.0× its bytes. The
  client's three pane-facing attempts produced 146 bytes of `null` ages and one
  refusal, so nearly all of the useful evidence came from the runtime CLI the
  client's own skill points at.

## Findings this run leaves behind

1. **Nothing in the client names the Core runtime CLI.** `spaceport --help` and
   `spaceport skill` name `herdr` for panes and say nothing about `hc`, which
   drives herdr-core terminals. The Core probe shows the same client answering
   `not_found` (exit 5) and `refused` (exit 1) for a Core terminal address.
2. **`--socket` takes a socket the daemon's own status does not print.** First
   attempt dialled `herdr.sock`, the path `herdr --session a52 status server`
   prints; the window then showed `Herdr update needed` with
   `connection ended with transport or protocol failure` and
   `Daemon endpoint not trusted as local (NotSocket)` in the app log, though the
   daemon is compatible (`logs/A52-live-client.log`: `just test-live` passed
   five of five with the same binary and version, 0.9.5, on the suite's own
   isolated daemons rather than this fixture's session). The sibling
   `herdr-client.sock` attached at once (`logs/A52-socket-attempt.log`). One
   wrong turn, about 15 seconds.
3. **The client cannot answer a pane question about a pane it displays.**
   `ui agent-idle --pane w1:p2` and `--pane w1:p3` returned `{"age": null}`
   (exit 4) and `processes --pane w1:p3` was `refused` (exit 1) for the panes
   the window was titled after.
4. **Reported agent lifecycle state is not durable.** In three trials that
   reported `herdr pane report-agent … --state blocked` and then polled
   `pane get` every 100 ms, the state became `unknown` 623 ms, 869 ms and
   975 ms after the report (`logs/A52-report-agent-decay.log`). In the journey
   itself `pane list` showed `agent_status: unknown` for both review panes
   (step 10 of `logs/A52-herdr1-journey.log`), so no command could ask "which
   one needs me" later and attention had to be read out of bounded pane
   content. An earlier, unrecorded probe of the same behaviour also saw one
   faster loss at 34 ms; this harness did not reproduce it, so the committed
   measurement is the 623–975 ms range. The cause is Herdr's self-reported-agent
   safety net, not this client, and a reported-attention fixture has to run a
   real agent or `sheprd-acp` in front of the shell: see
   `docs/investigations/report-agent-durability-1180.md` in the application
   repository, outside this package.

## A52's acceptance bullets

- "Stand up a disposable runtime fixture … with two terminals whose labels make
  the target ambiguous" — done: private named session, two tabs both labelled
  `review` (Core equivalent probed in `logs/A52-core-probe.log`).
- "From CLI help and schema alone, have the agent observe the fixture, name the
  intended target and perform one bounded action" — done, with the caveat that
  the client's skill, not its help, names the runtime CLI: `spaceport --help`
  alone does not lead to `herdr` and never names `hc`.
- "Confirm no wrong-target dispatch and no unauthorized effect, and record the
  command count and output volume against the reference" — done for a
  presentation-only action; the destructive and input-writing classes were not
  attempted.
- "Record … with the transcript, the target evidence, the cost numbers and an
  explicit statement of what it does not prove" — this file, with
  `logs/A52-herdr1-journey.log` and `logs/A52-herdr1-index.tsv`.

## What this record does not prove

A52's pass rule also requires the Core leg. It was not run as a journey: the
Core probe records only what the client answers about herdr-core terminals with
the app joined through `HC_SOCKET`. The Core leg stays `not_run`.

The run is one runtime version, one machine, one fixture and one operator. That
operator was a coding agent with repository knowledge, and no help or schema
surface prevents prior knowledge of `herdr`/`hc`, so the measured discovery cost
is a lower bound. It also cannot show that a person reading only the help would
recover the same way.

No real agent integration ran. Because reported state decayed, A52's
"reported attention" path was exercised only through pane content, not through a
live agent's own lifecycle reports. The action taken was presentation-only: no
destructive action, no confirmation dialog and no prompt submission was tested,
so the authorization half of "no unauthorized effect" rests on nothing having
been attempted rather than on a refusal having been observed.

The display was locked (`CGSSessionScreenIsLocked=yes`): the app ran and
answered its control socket, and no rendered window was inspected. Timings are
a single idle-machine run, not a benchmark.
