# Stream Deck capability matrix — SD01 (#1862)

**Version 1 · 2026-12-30 · study for epic #1860 · no new API, daemon, autostart or
integration implementation.** What a Stream Deck+ deck (through Decker, as the
sole HID owner) can safely observe from Spaceport's existing read surfaces, for
Herdr 1, Herdr Core and opt-in Rex. Machine-readable copy:
[`stream-deck-capability-matrix.json`](stream-deck-capability-matrix.json).

The rule this matrix exists to keep (SD-R01): **unsupported is never an empty
successful roster.** Every runtime below either has a read that says what it
saw, or says plainly that it has no such read, is off, is stale or is unknown.

## Identities, recorded without starting a daemon

| Surface | Identity (observed 2026-12-30) | How it is read, no daemon started |
| --- | --- | --- |
| Spaceport app | version `20261229.1`, control protocol `56` as observed from the running installed build (indigo, 2026-12-30); `main` at this writing already declares protocol 57 | `spaceport status --json` → `version`, `protocol` |
| Herdr 1 | `herdr --version` → `herdr 0.9.5` (disposable lab-rex guest, `/usr/local/bin/herdr`, observed 2026-12-30 for this study) | executable version; a connected host's rows carry the daemon `boot` id and snapshot `revision` (one live reading: `boot` like `1098-…`, `revision` 7984) |
| Herdr Core | `core_catalog` in `status --json`: `{"state":"not_started","epoch":null,"machine_count":null,"error":null}` when Core is not started | `status --json`; states are `not_started`, `synchronizing`, `current` (with `machine_count` and `epoch`), `disconnected` (stale, `epoch` moves), `unavailable` (refused) |
| Rex (opt-in) | `rex version` → `rex 1.0.1`, commit `fd6318a2…`, api revision `31` (supports 0 to 31), sha256 `302dffb0…` (lab-rex) | `/bin/rex version`; a roster carries `rex_version`, `api_revision`, `host_id`, `instance_id`, `endpoint`, `account`, `principal` |

## Capability matrix

| Runtime | Roster read (existing commands) | States exposed | Freshness | Coverage words |
| --- | --- | --- | --- | --- |
| **Herdr 1** | `observe sessions --json` (page ≤ 64, `total`/`next`/`coverage`; `observe agents --json` reads each window's Agents panel order) — **supported** | daemon words: `idle`, `working`, `blocked`, `done`, `unknown` | each row carries `boot`, snapshot `revision`, `observed_ms`; the read is the app's last observation | per host row `unread`: absent (read) / `disabled` (host turned off) / `no_snapshot` (not read yet) / `no_host` (window with no Herdr 1 host, e.g. Core-only) |
| **Herdr Core** | no per-agent roster; `status --json` `core_catalog` only — **unsupported** for deck agent tiles | catalog state: `not_started`, `synchronizing`, `current` (`machine_count`), `disconnected`, `unavailable` | `epoch`; counts are null while unknown | Core off: Core-only commands exit 8 `unsupported`; catalog `state` is explicit; a missing catalog never reads as zero machines |
| **Rex (opt-in)** | `rex list --json` (one device's roster), `rex agents --json` (`rex.fleet.v2`, one request for the fleet), `rex attention --json` (`rex.attention.v1`, inbox + `gaps`), `rex doctor --json` (device health) — **supported when enabled** | report-derived: `blocked`, `error`, `working`, `done`, `idle`, `unknown`, `no-report`; connection `disconnected`, `connecting`, `live`, `stale`, `denied`, `error` | `observed_at`, `overloaded` flag, per-report `updated_at`; inbox `gaps` for unreadable spans | Rex off → exit 8 `unsupported` (`"Rex observation is disabled"`); Rex on with nothing connected → empty fleet; a disabled device is listed `disabled` |

## The seven coverage words on a deck

| Word | Herdr 1 | Core | Rex (opt-in) |
| --- | --- | --- | --- |
| `supported` | row in `observe sessions`, `unread` absent | — (no roster surface) | device `live`, agents/roster rows present |
| `disabled` | host turned off → `unread: disabled`; window showing no Herdr 1 host → `no_host` | Core off → `unsupported` (exit 8) and `core_catalog.state: not_started` | Rex off → exit 8 `unsupported`; a device switched off is listed `disabled` |
| `unknown` | agent status `unknown`; host `reconnecting` | catalog `disconnected` / `unavailable` (no count) | agent `unknown` or `no-report`; device `denied`/`error` |
| `stale` | last observation age from `observed_ms`; a target from before a daemon restart names no row | catalog `disconnected` with an advancing `epoch`; `window list` marks stale Core group data | connection `stale` with `observed_at`; a changed identity is refused |
| `empty` | a page with `total` 0 is a real answer and still carries a coverage row | catalog `current` with `machine_count: 0` | Rex on with nothing connected: empty fleet, not unsupported |
| `no_snapshot` | host not read yet → `unread: no_snapshot` | `not_started` / `synchronizing` (null counts) | device `connecting`/`disconnected` (no roster yet) |
| `no_host` | window with no Herdr 1 host | — | — |

## What the deck may read (and must not)

- Read only Spaceport's own observation answers (`spaceport … --json`); never
  open a runtime connection, device socket or HID.
- Never paint a runtime as "no agents" when the word is `disabled`,
  `no_snapshot`, `no_host`, `unsupported`, `unknown` or `stale`; show the word.
- Read per-host `coverage` alongside the rows — a short page is not "nothing
  running".
- No mutation: every surface above is read-only; the deck's open action needs
  the not-yet-built exact-target command (SD06, `observe open`).
- No live personal sessions in evidence; all names in a deck frame stay the
  privacy aliases and counts.

## No-new-service architecture (settled for this study)

**Bounded CLI adapter is the default and is settled.** Decker remains the sole
HID owner and scheduler: each tick (proposed target 2 s; proposed read deadline
750 ms; at most one read in flight; skip/coalesce ticks) invokes one bounded
`spaceport … --json` command with an explicit executable path and argv; the
invocation exits. No Spaceport daemon, autostart, login item, process manager,
listener, plugin engine or HID access. Sampling stops when the Decker profile is
disabled.

**No exception is requested.** A persistent companion is not needed for
anything in this matrix; a maintainer architecture decision would be required
before one were proposed.

## Evidence

What ran on 2026-12-30 (all read-only; no daemon started; labels redacted):

1. **`spaceport status --json`** on the running app at indigo → `version`
   `20261229.1`, `protocol` 56, and `core_catalog` with `state: not_started`
   and null `epoch`/`machine_count`/`error`: Core reads as not started, not as
   zero machines.
2. **`spaceport observe sessions --json`** → 19 rows from 6 host rows of one
   window; one host row carried `unread: no_snapshot` with 0 sessions beside
   five rows with sessions. Row keys: `target`, `window`, `host`, `host_label`,
   `boot`, `revision`, `pane`, `workspace`, `tab`, `agent`, `status`,
   `observed_ms`; coverage keys: `window`, `host`, `sessions`, `unread`.
3. **`spaceport rex list --json`** with Rex off → exit 8,
   `{"error":{"code":"unsupported","message":"Rex observation is disabled"}}`:
   an unsupported runtime is an error, not an empty roster.
4. **Disposable guest lab-rex** (Ubuntu 24.04, rex 1.0.1 at `/bin/rex`, herdr
   0.9.5): `herdr --version` → `herdr 0.9.5`; `/bin/rex version` → rex 1.0.1,
   api rev 31; the isolated `rex_fixture` tests (5/5, including the restore
   scenario) ran against the guest's own fixture servers — no personal daemon
   or config — see [lab-rex gate](lab-rex-gate-20261230.md) and
   [lab-rex restore](lab-rex-restore-20261230.md) for the rex fixture runs
   (those notes do not record `herdr --version`; that reading is recorded here).
5. **Deterministic proofs that pin the vocabulary**:
   - `crates/spaceport-gpui/src/control/server/observe/tests.rs`:
     `a_host_this_app_could_not_read_says_why` (`Disabled`, `NoSnapshot`),
     `a_window_showing_no_herdr_host_says_so` (`NoHost`),
     `a_target_from_before_a_daemon_restart_names_no_row` (stale target).
   - `crates/spaceport-gpui/src/control/server/app/tests/core_catalog.rs`:
     `status_distinguishes_missing_stale_empty_and_refused_core_catalog`
     (`not_started`, `synchronizing`, `current` + count, `disconnected` + epoch,
     `unavailable`).
   - `crates/spaceport-gpui/src/control/client/tests/rex_lines.rs`:
     `rex_reports_connection_state_without_a_roster`.
   - `crates/spaceport-rex-client`: `tests::watch::*` (identity change and
     revision refusal), `rex_fixture` live tests.

## Limits recorded (all remain `unsupported` or blocked, none hidden)

- Core has no per-agent roster surface in Spaceport today: a deck shows Core as
  unavailable / not started, never as zero agents.
- Herdr 1's read is the app's last observation; the deck displays its age and
  treats a stale/restarted daemon as unknown, never refreshes it silently.
- Rex is opt-in and off by default; the inbox is its own read with `gaps`.
- `observe open` (SD06) does not exist; the deck's open action is blocked until
  it does. No implementation is authorized by this study.

## References

- [PRD](../stream-deck/PRD.md) SD-R01 (capability truth) · SD-R09 (local-only
  architecture) · [SEQUENCE](../stream-deck/SEQUENCE.md) SD01
- CLI contract (`docs/cli.md` at the repository root): `status`, `observe
  sessions`/`show`/`agents`, `rex list`/`agents`/`attention`/`doctor`
- Issue #1862 (SD01) · epic #1860 · PRD SD-R14 (appearance belongs to SD25/SD26)
