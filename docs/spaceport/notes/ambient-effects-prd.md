# Spaceport ambient sidebar effects — PRD

**Status:** draft v2 — 2026-12-18 (D-5 corrected: the dynamic gap can be the Workspaces section's tail, as the app renders it with the hosts collapsed). Owner: Clint Ecker. Carried by Gary B. Wexler (gary-b-wexler).
**What it covers:** the optional animated scene behind the Spaceport sidebar rows — the existing Alien Instruments / Exo Array families and fleet scenes, the three new handoff families (Duty Cycle, Far Reach, Night Shift), the ornaments preference, the locked ambient lane, and the rules for where the effect may draw.

---

## 1. What this is

An **opt-in ambient scene** painted behind the sidebar's rows. A *study* is a small deterministic drawing that lives in the space the sidebar's rows leave and is drawn in the sidebar's own inks (`[sidebar] ambient = "off" | <style>`). Some studies are **fleet-reactive**: they read only the fleet's status census (counts of agents by status from the connected-host snapshot) and answer a question at a glance — is anything blocked, how busy is the fleet — without showing who is who.

## 2. Goals and non-goals

**Goals**
- A live instrument for the fleet: status counts and activity readable from across the room.
- Faithful ports: each handoff's `core.js` is the source of truth; geometry parity with its fixtures.
- Quiet by nature: rows always win the space; low contrast; deterministic; no I/O.
- Owner control: pick a scene (with previews), cycle it, choose inks, hide the frames and dressing, or lock the effect's own height.

**Non-goals**
- No pointer interaction that a user needs: the scene may answer a press, a drag or the fleet garden's row-select, and may be thrown for its own sake (Flashover, Xenotype and the garden), but it holds no control, score or goal. No games, cartridges or frameworks (separate shaped track).
- No names, titles, pane addresses, terminal text or per-agent identity in any scene; status marks count categories, never a pane.
- No network, clock, random stream, storage or accessibility nodes in the layer.
- No sound.

## 3. Users and stories

- **Owner / reviewer**: "Show me the family; let me flip through scenes with keyboard or pointer; let me hide the ruler-and-frame dressing so the effect inhabits the sidebar; let me lock its height or let the rows push it out."
- **Agent / operator**: "One glance tells me whether anything is blocked and how much work is live."
- **Agent tooling**: switch scenes from the palette, a shortcut, `spaceport run ambient_style` / `cycle_ambient_style`, or `spaceport config set sidebar.ambient <style>`.

## 4. Shipped today (main, 2026-12-18)

- **77 styles**: `Off`, the fleet's `Beacon`, `Garden` and `Weather`, **Alien Instruments** (10), **Exo Array** (16), **Duty Cycle** (7), **Far Reach** (20), **Night Shift** (10) and **Nearfield** (10). The three classic scenes (Starfield, Warp, Orbit) were removed in #1234 / v20261218.3.
- **Settings picker** with search, sections, live previews (#1217, #1232); **in-place popover** in the main window behind the `ambient_style` command (#1266 / #1242); **`cycle_ambient_style`** (#1270); **`config get/set sidebar.ambient`** (#1293); picker cursor exposed to assistive tech, with the first-key drop fixed (#1297 / #1233).
- **`[sidebar] ambient_colours = "theme" | "own"`** (#1263) with a 3:1 contrast rescue on panels far from both reference sides (#1269).
- **Per-study colours** (#1253): `[sidebar] ambient_colour_studies` lists the studies that always draw their own pair, toggled from a colour disc on each study's gallery tile. A style draws its own pair when it is listed or `ambient_colours` is `"own"`; the list is additive, an empty list removes the key, and a study the list does not name draws the theme's pair. Mockup: `/p/spaceport-ambient-per-study-colour/`.
- **Fleet inputs**: `Fleet` over the connected-host snapshot; five status inks mapped to the same colours the rows draw; blocked beacon (#1261); fleet garden (#1268).
- **Ambient layer rules already in code**: `stage()` picks the free run the rows leave; 12 px row clearance; scale `sx = w/232`, `sy = min(w/232, room/span)`; strength ramp 56–169 px; 1.13 gain, 0.6 alpha clamp, 0.2212 polygon cap, 0.42 px hairline; 12 s loops quantized from seconds; floor quad at 0.05.

## 5. The three new handoff families — 37 studies, 77 styles total today

| Family | Studies | Character | Handoff artifacts |
|---|---:|---|---|
| **Duty Cycle** | 7 | Decorative (branchia, detent, caduceus, sounding, selvage, umbra, assay). Its three fleet-watch designs (dunnage, muster, brood) are **superseded by Night Shift**. | review `/p/spaceport-duty-cycle/` · contract `/p/spaceport-duty-cycle-contract/` |
| **Far Reach** | 20 | Fleet-reactive, four departments: Habitats, Workshop, Commons, Exterior. | `/p/spaceport-far-reach/` · `/p/spaceport-far-reach-contract/` |
| **Night Shift** | 10 | Fleet-reactive (rainfall, nightline, shoal, dunnage, landfall, muster, brood, dispatch, orchard, galley); supersedes Duty Cycle's dunnage/muster/brood, **config keys kept**, dunnage span 248 → 238. | `/p/spaceport-night-shift/` · `/p/spaceport-night-shift-contract/` |

Total: 29 + 7 + 20 + 10 = 66 styles for that slice (Off + Beacon + Garden + Alien 10 + Exo 16 + Duty Cycle 7 + Far Reach 20 + Night Shift 10); with Weather and the Nearfield's ten, **77 styles** ship today (Off + 4 fleet scenes + 73 studies).
Combined review with all 37 on one page, deep links and the sidebar/lane/ornaments controls: **`/p/spaceport-fleet-effects/`** (v7).

**Port contract (both the handoff README and the port tests):** `core.js` is authoritative; ordered draw list in panel pixels; source-over, clip at paint; deterministic 12 s loop; floor quad first; census: priority `blocked, working, idle, done, unknown`, first 40 slots in that order, invariant under record permutation, empty fleet → floor only; Far Reach/Night Shift load `0.74·n_working/N + 0.26·min(1, n_working/12)`, `glow = 0.54 + 0.46·√load`, `sway` crossfade; `U` shallow-gap reclaim; strength 56–169; hairline 0.42; goldens: Duty Cycle 1,536, Far Reach 5,760, Night Shift 2,880 frames; peaks from `counts.json`.

## 6. Product requirements

### R1 — Fleet reaction (Duty Cycle, Far Reach, Night Shift)
The 37 new studies port from their `core.js` into `spaceport-sidebar`; the 30 fleet scenes read only the fleet census and load; status marks are category counts (blocked bars, working chevron, idle dash, done diamond, unknown square) in the theme's row inks; no identity, names, titles or terminal content. Empty fleet draws the floor only. (#1273, #1274–#1281, #1286–#1288, #1289, #1284, #1285)

### R2 — Sidebar layout: the gap is the largest free run the rows leave
The real Spaceport sidebar is two flex sections sharing the height by the split (`sidebar_split`, default 0.5, dragged 0.1–0.9): the **Workspaces** section (heading, host headers, rows, `new / menu` footer pinned at its bottom) → 6 px split edge → **Agents** section (heading, rows top-aligned, scrollable inside) → `All Devices` device footer at the foot.

- **Dynamic (default)**: the non-effect sections have priority — rows grow and push the visualisation out; the effect takes the **largest free run the rows leave** (`stage::chosen_gap`: the roomiest run between the occupied bands, each side 12 px clear). With a short or collapsed Workspaces list (e.g. the three hosts collapsed) or a large split that run is the Workspaces section's tail above the `new / menu` footer — the effect renders there, between the Workspaces rows and the Agents heading, as the app does today. With a full tree it lands below the Agents rows, above the device footer. Rows filling the panel → floor only. It never overlaps a row. (#1313 withdrawn — the app's largest-free-run rule stands)
- **Locked** (R3): the lane is a dedicated band at the panel's foot.

### R3 — Locked ambient lane (a dedicated height for the effect)
- A draggable handle (grip on the **lane's upper edge**, between the Agents section and the lane; 6 px band, visible splitter bar, `ns-resize`, keyboard ↑↓ ±8 px / PageUp-Down ±48 px, `role="separator"` with min/max/now) sets a **fixed lane height**: default 160 px, 56–400 px, clamped to the panel (≥ 56 = the quiet threshold; the panel keeps a heading in each section).
- **Locked layout**: `Workspaces — split edge — Agents — lane(H) — All Devices`. The two sections share `h − 40 − H` by the split and **scroll / clip** inside their share when the workspace list or agent rows are longer; the lane keeps its height across fleet and row changes. Double-click or the **Lane: Dynamic / Locked** chip returns to dynamic.
- Persisted as `sidebar_ambient_lane: Option<f32>` beside `sidebar_split` (window preferences, saved on drag; `None` = dynamic).
- Mockups: the Lane chip + Lane height slider + grip on the combined page and three single pages (v7/v8).

### R4 — Ornaments: studies name their frames and dressing; the user decides
- **Vocabulary** (the Rust `Part` enum): `floor` and `figure` are **never** dropped; ornamental names: `edge-cues`, `backlight`, `edge-rows`, `bus`, `channels` (the shared Alien/Exo preamble in `ambient/readouts.rs`), `margins` (Duty Cycle), `atmosphere` (Far Reach `dust`, Night Shift `stars`), and each study's own dressing — rulers, tick strips, glyph runs, seals, plates, brackets, hatch, dot fields, tape.
- **Every study declares its parts** (per-study manifest); a missing part fails the check. With ornaments **on** the frame is byte-identical to today (parity fixtures unchanged — part is additive metadata). With ornaments **off** only `floor` + `figure` + status marks remain.
- **Preference**: `[sidebar] ambient_ornaments = "all"` (default) | `"none"`; `AmbientOrnaments` + `Preference::SidebarAmbientOrnaments`; Settings > Sidebar **"Frames and readouts"** control; `config get/set sidebar.ambient_ornaments`; picker previews follow it.
- Mockup: the **Ornaments** toggle on all six review pages (Alien/Exo drop the preamble; Duty Cycle `margins`; Far Reach `dust`; Night Shift `stars`; plus each new study's own dressing — e.g. Night Shift `dispatch` drops its side rules, tick bars, tally ruler runs and seal: 429 → 137 draws; Duty Cycle `branchia` 350 → 189). Per-study table in `/tmp/handoffs/orn/REPORT.md`.
- Issues: #1306 (parent), #1302 (parts + filter + pref), #1303 (Alien/Exo), #1304 (DC/FR/NS + handoff `core.js` contract), #1305 (docs).

### R5 — Picker, variants and names
Sections in the picker: Off · Fleet (Beacon, Garden, Weather) · Alien Instruments (10) · Exo Array (16) · Duty Cycle (7) · Far Reach (20) · Night Shift (10) · Nearfield (10) — 77 styles; `Ambient::ALL` order matches the handoffs' picker order; i18n names (`settings-sidebar-ambient-<config>`), section titles, 30 new palettes (40/80/40 authored values), previews (fleet scenes use a small synthetic mixed fleet in the picker only); config spellings round-trip; unknown refused. (#1276, #1281, #1288)

### R6 — Parity harness and cost
A Rust dump adapter + the handoff `compare.cjs` comparator (exact command order, primitives, inks, fill flags, vertex counts; 0.001 px / 0.00001 alpha); all ported fixtures pass (Duty Cycle 672 — the seven decorative studies; the three superseded watch slots are empty — Far Reach 5,760, Night Shift 2,880); in-tree peak tests against `counts.json`; `ambient_cost` rows for all 37; the ~2 ms per-frame budget (cache fixed geometry first for Far Reach's pelagia, tempest, hotwork, grist, resonance, bunting, stillwater, regatta, buoyancy and Night Shift's shoal, muster, brood, galley). (#1282)

### R7 — Configuration and command line
`[sidebar] ambient`, `ambient_colours`, `ambient_ornaments` in the managed defaults; `config get/set` generic path; `cycle_ambient_style` unbound command; `ambient_style` in-place popover; lane in window preferences. Docs in `docs/cli.md` and `docs/ambient-styles.md`. (shipped: #1249/#1250/#1252; new: #1302, #1305)

### R8 — Documentation
`docs/ambient-styles.md`: the eight sections / 77 styles, the fleet-reactive rules, the ornament parts and `ambient_ornaments`, the lane and the gap rule, the mockup/contract links; the PRD links from the issues. (#1283, #1305)

### R9 — Safety and quality bars
Determinism (same inputs → same frame, 12 s loops, quantized phase); no names/titles/pane identity/terminal content in the fleet input; no network, clock, random, storage; no accessibility nodes in the layer; reduced-motion held frame keeps the count marks; contrast — own colours rescue ≥ 3:1 on odd panels, status inks from the rows; rows keep legibility (alpha ceilings); no unwrap/expect, no unsafe, no sleeping tests.

## 7. UX details (as reviewed)

- **Sidebar mock geometry** (all six review pages, matching `sidebar/render/frame.rs`): Workspaces heading (chevron) + 3 hosts + 17–18 rows clipped in a flex-1 list + `new / menu` footer pinned to the section's foot; 6 px split edge; Agents heading (`grouped`) + one row per sample-fleet record (2 lines: pi glyph + name + folder; `#tab · folder · host`; status mark; idle-age moon) clipped/scrolling inside its share; `All Devices` footer at the panel foot.
- **Dynamic vs Locked** chip in the header (after the ink-mode cluster) + `Lane height` slider (56–400, default 160, enabled when locked); the grip sits on the lane's upper edge in the detail view (visible splitter band + lime bar; drag, arrows, double-click reset); hints in the footer explain how to get the handle.
- **Ornaments** chip (on by default) next to the lane controls; **Sidebar rows** chip toggles the sidebar mock (off = art fills the panel).
- **Deep links** (combined page): `#pelagia` (any config) opens the inspector; `#duty-cycle`, `#far-reach`, `#night-shift`, `#all` filter; `#far-reach/habitats` (etc.) filter departments; Copy link button; Back-safe `hashchange`.
- **Controls**: play/pause, scrub, Hold at 0, Sample fleet 0–40, status presets (mixed, no blocks, rush hour, backlog, uniform, live demo), Working slider, Run shift, modes Full colour / Mono / Tint, Light panel, Slim layout (112×782), Width/Height, presets, Mirror RTL, own-palette inks, split slider (10–90 %), inspector (role, ship, task, note, legend counts, size/gap/meter, draws).
- **Mock sample fleet defaults**: combined page 6 at 232×782 (free run 80 px, Dimmed); single pages 4 at 232×640 (89 px, Dimmed); fleet 23/40 → packed → floor only with a footer note.

## 8. Decisions log (owner feedback, 2026-12-18)

| # | Decision | Why |
|---|---|---|
| D-1 | Classic scenes (Starfield, Warp, Orbit) removed; Off + 26 studies remain. | Owner: "the classic effects suck and should go away." |
| D-2 | Ambient studies stretch across the panel's width; room caps only the vertical scale. | Owner on a 332 px sidebar with ~50 % whitespace. |
| D-3 | Night Shift supersedes Duty Cycle's dunnage/muster/brood (config keys kept; dunnage span 238). | Handoff edition: "supersedes the three fleet designs from Duty Cycle". |
| D-4 | Mockups must show the real Spaceport sidebar (hosts, workspaces, agents, footers; flex split; scrolling). | Owner: previews need to look like the app. |
| D-5 | Dynamic: rows have priority and the effect takes the largest free run they leave — which can be the Workspaces section's tail above the `new / menu` footer (between the sections, when the workspace list is short or the hosts are collapsed) or the area below the agents rows; locked gives it a dedicated lane at the panel's foot. | The owner first read the app as never rendering between the sections; after seeing it render there with the hosts collapsed he corrected it (2026-12-18). The mock and #1313 were reverted to the app's actual rule. |
| D-6 | The lane is a locked fixed height at the foot; sections scroll/clip inside their share; handle at the lane's upper edge; drag up grows the lane; double-click → dynamic. | Owner: "lock the size … then if the other sections are too long ya gotta scroll". |
| D-7 | Ornaments: each study names its ornamentals and frames; user preference drops them (`all` / `none`). | Owner: boss wants the effect inhabiting the sidebar, not framed in; per-study dressing (rulers, seals, glyph runs) must be included. |
| D-8 | No Release-Gate-Override: hold the batch, ship one gate-clean release on the next UTC day. | Owner: "why did you make another release so soon?" |

## 9. Release and rollout

- **Gate D80**: ≥ 8 user-visible changes, ≥ 2 new/faster or one breaking, **one release per UTC day**; an override is an explicit, recorded exception and is not used for feedback rounds.
- **Order**: engine (#1273) → scene families (#1274–#1281, #1286–#1288) → picker sections (#1276, #1281, #1288) → parity harness (#1282) → docs (#1283); ornaments (#1302–#1305) and the locked lane (#1307; the gap-rule slice #1313 was withdrawn) follow as their own PRs.
- **Status (2026-12-18)**: the mockups (six artifacts) are the reviewed design; the backlog slices above are filed; the next preview ships when the gate passes on a clean UTC day (v20261219.1 candidate: 20 user-visible, 11 new/faster at 2026-12-18 19:00Z).

## 10. Backlog map

| Issue | State | What |
|---|---|---|
| #1289 | Open | Night Shift — ten fleet-reactive scenes (parent) |
| #1284 / #1285 | Open | Duty Cycle (7) / Far Reach (20) parents |
| #1273 | Closed | Fleet census, load, shallow-gap scale (engine) |
| #1274–#1276 | Open | Duty Cycle: 7 studies · picker section |
| #1277–#1281 | Open | Far Reach: 4 departments · picker section |
| #1286–#1288 | Open | Night Shift: 7 new · 3 superseded · picker section |
| #1282 | Open | Golden parity harness and cost |
| #1283 | Open | Docs: the three families in the ambient guide |
| #1306 | Open | Ornaments parent (design) |
| #1302–#1305 | Open | Parts + `ambient_ornaments` engine · Alien/Exo · DC/FR/NS · docs |
| #1307 / #1308 | Open | The locked ambient lane (slice / parent) |
| #1313 | Closed | Withdrawn — the app's largest-free-run rule stands (owner correction) |
| #1275 | Closed | Superseded by Night Shift |
| #1249, #1250, #1252 | Closed | cycle command, config bookkeeping, contrast rescue (merged) |
| #1253 | Shipped (branch `feat/1253-per-study-colour`) | Per-study ambient colours from the gallery tile |
| #1246, #1247, #1248, #1251, #1254 | Open | Earlier fleet/switching/colour/garden slices |

## 11. Open questions

1. **Ornaments granularity** — is `all | none` enough, or should a user keep selected names (e.g. `ambient_ornaments = ["backlight"]`)? Suggested: ship `all | none`, add a list only on request.
2. **Handoff contract** — should `core.js` emit the part names (designer-side) or should the Rust port own the manifests? Suggested: `core.js` names them (source of truth), the port mirrors; fixtures carry the names. **Decided 2026-12-18:** the Rust port owns the per-study manifests for the Duty Cycle, Far Reach and Night Shift (#1304) — `crates/spaceport-sidebar/src/ambient/{duty_cycle,far_reach,night_shift}/tests/ornaments.rs`. The handoff `core.js` part contract is not a prerequisite for that slice, no handoff-side change is made in it, and the designer-side contract stays a follow-up note.
3. **Lane storage** — view preference (`sidebar_ambient_lane` beside `sidebar_split`, per window) and/or a `config set` spelling? Suggested: view preference first; config spelling only if asked.
4. **Lane default height and clamp** — 160 px default, 56–400 px, clamped to the panel. Confirm.
5. **Mock defaults** — sample fleet 6 (combined) / 4 (singles) so effects show at load; fleet 23/40 shows the packed floor-only case.

## 12. Acceptance measures

- All 37 new scenes selectable; 77 styles; parity fixtures pass (Duty Cycle 672 of 1,536 ported · Far Reach 5,760 · Night Shift 2,880); `counts.json` peaks hold; `ambient_cost` within the ~2 ms budget.
- Ornaments: every study has a manifest; `none` drops every ornamental part and leaves a non-empty figure; `all` is byte-identical to today.
- Dynamic: the gap is the largest free run the rows leave — the Workspaces tail when the list is short or collapsed (as in the app), the area below the agents rows when the tree fills its section; never overlapping a row; floor only when the rows fill the panel.
- Lane: locked lane keeps its height across fleet changes and row scrolling; handle visible, draggable both ways, keyboard-operable, double-click resets; persisted.
- No names/titles/pane identity/terminal content in any scene; no network/clock/random/storage/a11y in the layer; reduced-motion frame keeps the count marks.
