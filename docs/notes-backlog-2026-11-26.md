# Spaceport Sequenced Backlog — 2026-11-26, refreshed 2026-12-02

The original sequence came from the crew board and the extraction plan.
Status was checked against main at `a59d0f14d1` on 2026-11-26, refreshed
against `83a591cea5` on 2026-11-30, against `7a76b5e420`
(v20261202.1) on 2026-12-01, and again against `7467e338f6`
(v20261204.1) on 2026-12-02. PR references below track the work and
its evidence. The acceptance criteria live in the fork spec.

> **2026-12-02 refresh.** R2 of the 2026-12-01 plan shipped as
> `v20261204.1`: #395 (S-cluster, localized Windows font names, upstream
> #1533), #396 (A9 slice 6, the indicators page + the shared PREVIEW table
> in `spaceport-settings`), #397 (#300, headless tests no longer rewrite the
> user's real config — isolation is explicit after its first design tripped
> feature unification and was caught by the native smoke in CI), #398 (S,
> Windows job objects, upstream #1324; #1266 verified VOID — its target
> crates were deleted upstream), and #399 (R5 step 2, core tab/pane menus
> with rename via `Method::TerminalLabel`). Remaining snatch work: #369
> steps 3–4 and the unfiled chat lifecycle cluster (design pass first).
> Icebox re-verified 2026-12-02: still nothing extractable (see the
> icebox table).

## Track A — Finish the extraction programs (the split plan)

| # | Ticket | Size | Depends on | Status |
|---|--------|------|------------|--------|
| A1 | **i18n stage 4** — move each cross-crate error mapping to its owner. | S | None | Done in #254. |
| A2 | **Menu S6c** — workspace popover. | S | None | Done in #303. The app prepares actions and values. |
| A3 | **Settings stage 5** — appearance service and theme browser. | M | A4 supplies the search field | Done: the service in #304, the theme browser in #315. |
| A4 | **Text-field stage 2** — dialog and multiline inputs. | M | Stage 1 (#252) | Done in #305. |
| A5 | **Menu S6d** — Keybinds page. | M | Search field | Done in #308 (after the 2026-11-28 stale-tree incident; the keybinds page landed in the recovery). |
| A6 | **Menu S6e part 1** — workspace, tab and pane dialog bodies. | M | Draft field | Done in #309. The app owns draft fields and handles the buttons. |
| A7 | **Menu S6e part 2** — Add Device and WSL pages. | L | Prepared host data | Done in #332. |
| A8 | **Menu S6e part 3** — device picker, sessions, host forms, theme picker and shortcut editor. | L | A7’s prepared host data and actions | In progress (#318): the device picker’s model landed in #343, its session list in #356, and the host menu's forms (rename, tags, theme pickers, forward parsing) in #362. Remaining: the theme picker's app half, the shortcut editor. |
| A9 | **Settings stage 6** — settings pages and controls. | XL | A3 and A4 | In progress (#317): the status bar page landed in #342, Language and Window in #358, General in #363, Configuration in #390, Fonts in #394, Indicators in #396 (which also added the shared PREVIEW table in `spaceport-settings`). Remaining app-side pages: notifications, sidebar, tabs, theme, plus `controls/`. |
| A10 | **Chat stage 4** (wx65): attach over `spaceport-live` values — the last chat stage. | M | none | **closed** — #234 landed the slice (owner decision); what is left of the stage is app-side paint, not a ticket |
| A11 | **Endpoint residual**: drain split deferred at wx75 — revisit if the mailbox routing changes. **Revisited: the routing did not change, and the desktop drain is already split — see [`notes-a11-endpoint-drain.md`](notes-a11-endpoint-drain.md); closed as still deferred.** | S | none | closed |

## Track B — Release & qualification (the "Complete ..." backlog rows)

| # | Ticket | Size | Depends on | Status |
|---|--------|------|------------|--------|
| B1 | **wx44** — measure each native sidebar frame at its painted width. | S | Active desktop for the native probe | Done: #306 fixed the resize probe; the release-mode performance budget re-verified 2026-11-29 (warm-scroll p95 17 ms, terminal-full-window p95 14 ms, under the 30 ms budget). |
| B2 | **wx52** — align the crate table and split plan with landed work. | S | A1, A2 | Done in #310. |
| B3 | **wx53**: release-mode performance budget re-verify after the extraction waves (menu + i18n + textfield + about). | S | next release cycle | **Done 2026-11-29** — budget passes on a quiet machine (`just test-perf 30`). |
| B4 | **wx16**: post-rename QA pass on user-visible strings (was gated on the rename; the rename has shipped — un-icebox it). | M | none | **Done in #344** — the audit note landed; its catalog-wording follow-ups are tracked in #346. |
| B5 | **wx17**: Core 0.1.20 schema re-audit when it ships. | S | external (Core release) | gated |
| B6 | **wx18**: machine-gated run-sheet session scheduling (M/W/L/P2). | M | wx17 | gated |
| B7 | Native macOS application acceptance (6q5m): the T12 evidence route exists; finish the qualification matrix. | L | r69x signing | soon |
| B8 | Native Windows application acceptance (h8g5). | L | none | backlog |
| B9 | Native Linux application acceptance (r844). | L | none | backlog |
| B10 | **05m4** — binary upload and download qualification. | M | A supported download route | #314 recorded [upload safety coverage and the missing download route](spaceport/evidence/b10-binary-transfer-matrix.md); tracked in #348. |
| B11 | **yt4a** — authoritative usage and automation-status feeds. | M | An authoritative feed | #298 removed the views that lacked a feed. |
| B12 | Accessibility, resource and adversarial qualification complete (a5ks). | XL | staged internally | backlog |

## Track C — Release pipeline & identity

| # | Ticket | Size | Depends on | Status |
|---|--------|------|------------|--------|
| C1 | **r69x**: finish signing + native verification of the nebula Mac preview. | M | owner credentials | soon |
| C2 | **zafp** — replacement updates after D60. | L | Release authorization | Landed: Sparkle serves both channels (#307, #311). Production publishing still waits on its own D60/D65 authorization gate, which is an owner decision, not code. |
| C3 | **megk** — Spaceport release channels and download metadata. | M | C2 | #311 named the stable feed and artifact names; end-to-end channel qualification tracked in #349. |
| C4 | **d4z8** — Windows and Linux package identities and signing. | L | Signing credentials for signed artifacts | #312 landed package identities; the [package evidence](spaceport/evidence/d4z8-package-identity.md) records signing requirements; tracked in #350. |
| C5 | **007r** — verify installation and upstream-state isolation. | M | Native install environments | #313 tracks the procedure; a procedure alone does not qualify an install — tracked in #351. |

## Track S — Snatch queue (upstream ports, ungated)

Filed 2026-11-30 as issues #364–#374 from the census + council pass
(`docs/investigations/upstream-snatch-triage-2026-11-30.md` and its
mechanisms note). Cluster index #364 carries the shared decisions; the
house icebox is not this queue — every item here is verified-absent and
ungated.

| # | Ticket | Size | Depends on | Status |
|---|--------|------|------------|--------|
| S1 | **#368** R4 — `HC_TERMINAL_ID` caller identity (upstream #1208). | S | none | Done in #378. |
| S2 | **#370** — core terminals start in the workspace's folder (upstream #1182). | S | none | Done in #379. |
| S3 | **#365** R1 — one enumeration of every core pane (upstream #1369, #1181). | M | none | Done in #385 (with S4). |
| S4 | **#366** R2 — a closed core tab ends its terminals (upstream #1185, #1195). | M | S3 | Done in #385. |
| S5 | **#373** — hide agents' own ports (upstream #1314); widen `AgentKind` first. | S–M | none | Done in #381. |
| S6 | **#369** R5 — pane/tab edit vocabulary, smallest first (upstream #1209, #1214, #1215, #1243). | M–L | S3 | Step 1 (swap/equalize) done in #388; step 2 (core tab/pane menus with rename, `Method::TerminalLabel`) done in #399; steps 3–4 open. |
| S7 | **#367** R3 — `TerminalInfo` carries the core's pid (upstream #1207, #1186). | M | none | Done in #389. |
| S8 | **#371** — chats survive very long lines (upstream #1621). | M | none | Done in #387. |
| S9 | **#372** — keep-awake vs offline host (upstream #1471). | S–M | none | Done in #380. |
| S10 | **#374** — verify-or-port held frames across sync close (upstream #1394, likely HAVE). | S | none | Done in #383. |

Ported and merged 2026-11-30: upstream #1382 (#361), #1448 (#360), #1568
(#359). Already in-tree (HAVE, do not re-file): upstream #1376, #1371,
#1262, #1374. Void: #1178 and its four convert-path siblings.

## Track D — Big rocks (need owner sequencing)

| # | Ticket | Size | Depends on | Status |
|---|--------|------|------------|--------|
| D1 | **ync5**: manager agent — needs a spec + owner scoping session before any ticket splits. | XL | owner | gated |
| D2 | **rnbn**: graduate Herdr Core from experiment to default. | XL | Core stability, wx17 | gated |
| D3 | **6nht**: implement the Spaceport fork against the spec task graph — the meta-item; most of it is now done via the extraction programs; re-scope what remains. | XL | a re-audit pass | soon |
| D4 | **t6vb**: figure out sheprd-acp's fate (the fork's ACP client story). | L | owner decision | gated |
| D5 | **eg9b**: Core machine actions target the selected permanent identity. | M | D2 | gated; tracked in #352 |
| D6 | **dgw9 / f48r**: Core-mediated loopback forwarding; a supported Core route for remote native chat. | L | D2 | gated; tracked in #353 |

## True icebox (external-gated, do not plan)

Re-triaged 2026-11-29: every row here is frozen on a gate that has not opened, and none carries unmerged work.

- **wx45** publish generic crates to crates.io (owner decision). All 41 production crates carry `publish = false`; nothing has drifted toward publishing.
- **wx46** obsolete by progress — close it. No issue exists to close; it stays here as a record.
- **wx5d** chat stage 4 residual (superseded by A10, which is closed).
- **wx17/wx18** carry their gates inline (also in B5/B6); wx17's issue is #322.

The one icebox item ever extracted was **wx16** (un-iceboxed when the rename shipped, done in #344, follow-ups in #346). Nothing else in the icebox is currently extractable.

## Dependencies for remaining work

- Follow #342 for the settings status-bar boundary. Stage 6's remaining pages use it.
- Follow #343 for the device picker. A8's remaining slices use the same values-driven boundary for host state and actions.
- Qualify release and install behavior on each target named in the spec. Record the observed results in its evidence note.

When a slice lands, update the board row, the split-plan stage table and the crate table in `AGENTS.md`.
