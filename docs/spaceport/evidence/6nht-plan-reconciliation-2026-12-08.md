# Plan reconciliation pass — #328 (6nht), 2026-12-08

The second pass of the reconciliation demanded by issue #328, read at `3c734405bc` (main,
2026-12-08). The [2026-12-06 pass](6nht-plan-reconciliation-2026-12-06.md) holds for
everything it recorded; this pass re-checks every task status against landings since
`af365b6c02` and closes four plan-record gaps it found.

`python3 tools/spec.py check` passes after these edits (schema validation passed, 394 local
file links checked, strict JSON files 10). `tools/spec.py ready` returns `[]` — not a defect:
the only `not_started` task is now `in_progress`, and everything else depends on T10/T11's
evidence work, which the graph treats as unmet.

## Registry corrections made in this pass

| Item | Was | Now | Why |
| --- | --- | --- | --- |
| T01 status | `in_progress` | `blocked` | Its only remaining work is production identity ownership, which waits on the owner's ASC credentials (#325). `plan/tasks.json`'s own vocabulary reserves `blocked` for exactly that, and the 2026-12-06 pass said so in prose while leaving the status at `in_progress`. |
| T02 evidence | 15 files | + `wx17-core-schema-reaudit-20261207.md`, `wx17-core-live-20261207.md` | The gate the 2026-12-06 pass cited for T02 ("the wx17 Core 0.1.20 schema re-audit gates the boundary re-proof") closed on 2026-12-07: no breaking delta against `spaceport-core-client`, and the live suite ran 14 passed / 0 failed against official Core 0.1.23. Status stays `in_progress`: what remains is recording A02–A05 and A53, not a gate. |
| T11 status | `not_started` | `in_progress` | The 2026-12-06 pass described T11's work list as "the acceptance registry's 55 `not_run` rows". It gained 15 tng8 records, the macOS matrix record, and the Linux native runs since. A task with records is not `not_started`. `must_close_gaps` (G-OBS, G-PLATFORM) is unchanged — both still `open`. |
| T11 evidence | 9 files | + `t13-macos-acceptance.md`, `tng8/README.md` | The macOS matrix record was cited by no file under `plan/` (grep: zero hits) even though it carries the live suite, the native fixtures and two filed defects. The tng8 README is cited as the index for the 15 per-scenario records rather than listing a set that grows with every session. |
| T12 evidence | 24 files | + `d77-linux-package-qualification-20261206.md` | D77's Linux package route is landed: all three formats build, the `.rpm` was installed on Fedora 44 by `dnf`, and `.github/workflows/linux-preview.yml` ships them. The `.deb` and `.pkg.tar.zst` built but were not installed on a distro. The task's placeholder-evidence list omitted the record. Status stays `blocked`: no workflow builds or signs a *production* release, and `macos-stable-feed` is still unpublished. |
| G-RELEASE issue text | — | + D77 package sentence | The gap narrative still read as if no non-macOS package route existed. The added sentence names what D77 qualified and keeps the open part open: Windows package/update routes, the authorized production release, and the stable feed. |
| A21, A22, A24, A49 `herdr1` evidence | — | + `t13-macos-acceptance.md` | Same omission as T11, on the four legs whose subject the macOS matrix record actually covers: notifications, last-window lifecycle, offline behaviour, native macOS acceptance. Every one stays `not_run` per the tng8 convention below. |

## The 14 tasks, re-verified

One `done` (T00). Eight `in_progress` (T02, T03, T05, T06, T07, T09, T10, T11). Five
`blocked` (T01, T04, T08, T12, T13). The blocked ones, re-verified one by one:

- **T01** — G-RELEASE, owner ASC credentials (#325).
- **T04** — G-LINK's status rule: "open only until acceptance scenarios A30/A33 are
  recorded". Both are still `not_run` with no tng8 record.
- **T08** — G-OBS; D73 deleted the unfed usage/automation views rather than faking feeds.
- **T12** — G-RELEASE/G-PLATFORM; see the D77 row above.
- **T13** — G-PUSH-TRANSPORT/CRYPTO/ACTIVITY, all `open`; the three evidence files their
  `required_evidence` names exist nowhere in the repo.
- **T06** — G-CHAT, on the Core graduation track; the flip is untaken (the settings default
  is still `false` in `crates/spaceport-settings/src/config.rs`).
- **T07** — G-PORT and G-FILE, both Core routes rather than fork work (D71).

The rest (T03, T05, T09, T10) have no open gap; what remains is scenario evidence.

## Two legs the first pass left ambiguous — resolved, both stay `not_run`

- **A09 herdr1.** Its own record, `tng8/A09-herdr1.md`, says "The leg stays `not_run` until
  the sheet's remaining halves have run", and it names the Wayland half as owed. That
  Wayland request belongs to A51's fixture column, not A09's, so the record is right to be
  conservative; promoting the leg would need a Wayland run first, which is T11's work.
- **A53 herdr1.** A53's rule is written in Core language ("the restarted hub reports
  `missed`"). The record maps Linux saved-state receipts onto it and declares itself partial.
  It stays `not_run`; when the Core half runs, A53's `core` leg is the one its rule is written
  for. Both follow `tng8/README.md`: "Every record here is a partial attestation. None of
  them moves a leg to `passed`."

## Landed work the plan did not record (now cited, or recorded here)

1. **wx17 (#322) closure** — cited on T02 as above; the 2026-12-06 record keeps its own
   wording, because it was accurate on its date.
2. **macOS acceptance matrix (#319)** — cited on T11 and four legs as above.
3. **D77 Linux packages** — cited on T12; G-RELEASE narrative extended.
4. **Linux native runs** (Xvfb and niri) — already cited on the A03/A21/A22/A24/A53 legs;
   listed here so a reader sees they are recorded, not lost.
5. **Mobile input sprint (epic #435: #436–#443)** — six merged lanes, no `docs/spaceport/`
   record. Legitimate under D20/D76 as a separate out-of-spec-scope workstream; the six
   commits touch `mobile/` plus the mobile CI plumbing in
   `.github/workflows/ios-testflight.yml` and `scripts/release/tests/`, and nothing the
   desktop release pipeline builds. Recorded; no task status moves for it.
6. **`v20261209.1`** — release tags are not register items; it is recorded in
   `notes/CURRENT.md`.

One correction owed, not a record gap: `t13-macos-acceptance.md` filed #422 (`native_window_close`
SIGSEGV) and #423 (remote-clipboard leg never ready), and #422 has since been fixed in main.
No evidence file records the fix or a re-run of the fixture, so A22's native half has no
post-fix receipt yet. That re-run is the cheapest way to close the loop, and it needs a
macOS desktop session, not a build lane.

## What remains (unchanged in shape from the first pass)

1. **T11's qualification matrices** — still the gate for T12 and the bulk of the acceptance
   registry: 113 `not_run` legs, 4 `passed`, 1 `blocked` (A04 core).
2. **G-RELEASE credentials** (#325) and the authorized production release (T12).
3. **Core default flip** (#327) — wx17's gate is closed, so the two conditions it names
   (installed-Core lifecycle proof, a missing/too-old-Core fallback answer) are the live
   work, plus the owner's sequencing call.
4. **G-OBS / G-PUSH-\*** — deferred by design until supported feeds and transport exist.

## Method note

Same method as the first pass: read each status, then read the thing the status rests on —
the deciding sentence in `plan/decisions.json`, the closing record under `evidence/`, or the
code the gap says is missing — rather than trusting the prose of the previous pass. Read-only
until the edits above; no code changed; no leg promoted.
