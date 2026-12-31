# Spaceport Stream Deck+ integration — Mission Control PRD

**Status:** Draft v1 — 2026-12-30, updated 2026-12-31 for the operator promotion. **SD01 and SD02 studies are complete and closed; SD03, SD04 and SD07 are Ready** (product-owner promotion 2026-12-31); the other 23 children stay **Icebox**, and the epic is a **Backlog container**. Approval on record: user requested the PRD and Icebox decomposition on 2026-12-30, approved promoting SD01/SD02 to Ready for studies on 2026-12-30, then promoted SD03/SD04/SD07 to Ready on 2026-12-31. Physical checks are an operator-assisted hardware trial on Clint's Mac indigo (connected Stream Deck+ verified 2026-12-30); no permission to drive live sessions or change the persistent device/profile.

**Epic:** [#1860 — Control Spaceport attention from a Stream Deck+](https://github.com/2389-research/spaceport/issues/1860). **28 children — SD03/SD04/SD07 Ready, SD01/SD02 done, 23 Icebox: 7 S, 18 M, 3 L**, with native sub-issue and blocked-by links. SD07 still needs SD05, which is Icebox. Revisit 2027-01-13; further promotion remains explicit.

**Artifacts:** [PRD review copy](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck-prd/) · [Interactive design](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/) (source `mockup.html`, authored separately). The published design is schematic, not native proof; no screenshots or measurements are claimed here.

## Physical-screen clarification — 2026-12-30

The operator means **the literal Stream Deck+ screens**, not browser magnification. Webpage layout is not the acceptance criterion.

For SD02, the operator-assisted trial may temporarily display synthetic fixtures through Decker, then restore the prior display/profile. Use privacy aliases only: no real host/session/project names or transcripts. Do not control live sessions or persist profile changes.

- Verified source dimensions: each key is **120 × 120 device pixels**; the LCD strip is **800 × 100**, divided into four **200 × 100** segments. Decker's renderer and the connected model's driver describe these dimensions.
- Proposed native key template: **24px bold primary label, 20px bold status, 40px status symbol**, at least 6px horizontal safe margin. Optional ring artwork uses a 30px symbol inside a 40px circle. Use short labels and status words; move full identity/detail to the selected strip or app. Never auto-shrink text to fit.
- Proposed native strip template: **20px heading, 28px bold primary value, optional 22px second line**, 12px left/right margins. Long values are abbreviated or split; never condensed into a microtext ticker. A Briefing boundary may use a readable short label bound to the exact stored opaque boundary; sending still uses the original boundary verbatim.
- Meaningful strokes are at least **2 native pixels**. Avoid thin ornamental fonts, faint labels and detailed backgrounds. Typeface/style inheritance may use a readable bundled fallback; color/style fidelity never overrides native legibility.
- One logical pixel layout renders to two outputs: a sharp browser preview drawn at the current display resolution, and independent **120×120 key / 200×100 segment native raster exports**. Native samples are in a separate inspection section; the main preview does not upscale their bitmaps. Both use the same font sizes and geometry in device coordinates. The sharp preview is not evidence of physical screen sharpness, and neither output proves artwork was sent to the device.
- SD02 and SD11 must show the native bitmaps on the real deck at the operator's normal desk distance, normal room light and preferred brightness, with both light/dark themes and long-name/disabled/stale states. Record whether the operator can identify the target and state at a glance. A failure blocks the pilot; revise the pixel template rather than enlarge a browser screenshot.
- Theme inheritance and native raster/contrast acceptance belong to SD26. No physical display readability is claimed until the device trial passes. The current task changes the design/PRD, not the running device profile.

## Readability and app-appearance addendum — 2026-12-30

Operator direction: the review buttons and graphics must be larger, and the deck must carry Spaceport's configured theme and styles **without sacrificing readability**.

- The review page now gives the deck the full content width. Key labels are 22–26 CSS px, key status words 15–17 px, strip headings 13–14 px, and knob arrows have at least 44 px hit areas. Narrow screens scroll the full-size deck rather than shrinking it. These are review-page sizes, not a claim about the hardware's pixel density; physical legibility remains a qualification gate.
- The shipped deck must follow the **resolved appearance of its explicitly selected Spaceport window/target**, including the active light/dark side, effective supported per-device override, accent, contrast preference and already-enabled identity treatment/color mode/tint/motion. Use the same resolver as the app, not guessed colors from a theme name or an independent theme-file parser.
- Adapt style to the physical surface: preserve palette and identity cues, but simplify decorative detail and choose legible type sizes/weights. Never put texture or moving art behind labels. An unsupported treatment falls back to a clearly labeled plain presentation, not a different identity treatment silently.
- Readability overrides exact color matching: normal text at least 4.5:1 against its actual rendered surface; large text and meaningful non-text indicators at least 3:1. Check selected, inactive, disabled, blocked and stale states. Preserve hue where possible; otherwise substitute a safe foreground/background pair and expose the accessibility adjustment in the appearance status. State still has a word and shape, not color alone.
- Follow appearance changes atomically on the next bounded sample; do not reset selection or redirect a pending action. Appearance unavailable means a safe neutral presentation with a visible status, not guessed inheritance. Honor reduced motion and privacy independently of theme.
- The mockup's three palettes and optional orbital accents are **illustrative app-setting snapshots**, not live synchronization or exported Orrery artwork. They change no actual app setting.
- SD25 adds a read-only resolved-appearance snapshot; SD26 maps it to contrast-safe deck frames. Both remain Icebox and gate the first live-display pilot. Production Orrery still needs SD22/SD23 and existing explicit identity opt-in.

## 1. What this is

An optional, local-only Stream Deck+ surface for Spaceport's **Mission Control**: see which sessions need a person, select one, and focus exactly that session. The desk becomes a calm attention console — four tiles hold the live working set, four strip segments narrate the selected identity, and four knobs select, page and control without hunting through windows. Later, separately gated views add **Briefing**, an opt-in **Rex inbox**, **chat transport**, **host gauges**, **focus controls**, and an optional **Orrery** research treatment.

The MVP uses bounded Spaceport read and navigation commands only; later phases add the explicitly listed, separately gated mutations. **Decker remains the sole HID owner and scheduler**; Spaceport never opens the hardware, installs a service, types into terminals, approves permissions, spawns or kills sessions, or deploys anything. The default integration is a bounded, on-demand CLI/adapter invocation; an optional persistent companion is only a proposal requiring a recorded maintainer decision.

**Goals:** glanceable attention; exact target navigation; honest runtime coverage; privacy aliases by default; zero session-lifecycle impact; local-only integration traffic (loopback/Unix socket) and no new remote network or cloud dependency.

**Non-goals:** a universal agent roster; approval/autotype/auto-deploy; terminal content or prompt display; a new daemon, plugin engine, login item or process manager; cloud/network dependencies; hold/release gestures; new history services; Orrery by default.

## 2. Observed baseline (evidence and constraints)

The Decker findings below are **prior scout findings**, not re-measured by this PRD; SD03 re-verifies them against a pinned Decker build. Spaceport commands are current repository contracts.

| Baseline | Consequence for this design | Source |
| --- | --- | --- |
| Decker prior scout: hotkey stub; `Display` parsed but not implemented; no live LCD API; shell awaits command; no hold/release actions. | Live tiles and strip need an external Decker transient-frame/event interface (D1–D3). Every deck gesture is press or turn; no hold/release assumption. MVP fails closed without that interface. | Decker scout (re-verify in SD03) |
| Spaceport `events` covers windows, tabs, notes and host connection status only; it excludes agent status. | Not an attention feed. Use roster/Briefing/Rex reads instead. | [cli · events](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#events) |
| `rex watch` follows only Rex rows; Rex is off by default. | Rex is opt-in and never a universal roster. Keep gaps, offline history and missing targets explicit. | [cli · rex](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#rex) |
| `observe sessions` is Herdr 1 coverage: each host reports `disabled`, `no_snapshot` or `no_host`; a Core-only window yields `no_host`; pages hold at most 64 rows; an opaque target binds run, window, host, daemon boot and pane. | Never promise universal Core/agent coverage. A short page is not "nothing running." Unsupported, empty, disabled, unknown and stale are distinct. | [cli · observed sessions](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#observed-sessions) |
| Briefing `status` carries label, unread, age and gaps; `open` focuses only that pane; `mark` requires the exact displayed `through` boundary; no send; Briefing is off by default. | Briefing is display only until a separate Reviewed action sends the displayed boundary verbatim. Focus never marks. | [cli · briefing](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#briefing) |
| `host load` uses the sample the app already takes; a host that has not reported says nothing rather than zero; macOS reports memory pressure, not a percentage. | Host gauges show sampled values, correct memory semantics and explicit `NO SAMPLE`/`DISCONNECTED`. | [cli · hosts](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#hosts) |
| `chat` has list/show/hide/stop/resume/clear-queue; `chat new` opens a new chat; no command sends free text. | Chat transport uses explicit, target-bound presentation and stop/resume; `chat new`, prompt sending and approvals are excluded; clear-queue is not offered by default. | [cli · worktrees and agents](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#worktrees-and-agents) |
| Spaceport control socket is local (`$XDG_STATE_HOME/spaceport/control.sock`, default `~/.local/state/spaceport/`), answers are bounded to 256 KiB, and exit codes separate not-running, not-found, busy, timeout and unsupported. | One bounded request or typed timeout; local only; no network/cloud; no blind retry. | [cli · options](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#options-and-output) |

## 3. Architecture

**Default (approved for planning):** Decker owns the USB device, scheduling, ticks and HID. A Decker-managed adapter invokes an optional Spaceport CLI helper or existing `spaceport ... --json` command with an explicit executable path and argv. Each invocation is bounded, returns one document or typed failure, and exits. Every window-scoped call explicitly passes the observed `--window ID`; CLI options follow the command word. Never inherit the frontmost-window default. **SD06 adds a new exact-observed-target focus command** (proposed spelling `spaceport observe open TARGET`, not available today). It must validate the target against the app's current reading before focus; `observe show` remains read-only. Other actions use documented existing verbs. There is **no Spaceport daemon, autostart, login item, process manager, plugin engine or HID access**. Static single-command bootstrap may use existing Decker encoder actions; dynamic/selection-bound controls require the qualified upstream Decker interface.

**Persistent companion (proposal only):** an earlier optional local companion is **not approved and not the default**. Any persistent process would require a recorded maintainer exception/architecture decision against the no-new-service rule before implementation; no Icebox ticket assumes it.

**External prerequisite (not a Spaceport ticket):** Decker's live transient rendering/event interface is required for live tiles and strip frames: D1 transient frames without config writes and with expiry/generation acknowledgment; D2 bounded knob/button events tagged with frame/connection generation; D3 ownership, reconnect and cleanup on a real Stream Deck+. These remain Decker-owned proposals, not silently bundled Spaceport work.

```mermaid
flowchart LR
  HW["Stream Deck+<br/>8 keys · 4 strip segments · 4 knobs"] --> DECK["Decker (external)<br/>sole HID owner + scheduler"]
  DECK -->|"managed adapter: explicit path + argv"| ADAPT["Optional Spaceport CLI helper<br/>one-shot, bounded, exits"]
  ADAPT -->|"spaceport ... --json"| SOCK["Local control.sock<br/>256 KiB bound · no remote listener"]
  SOCK --> APP["Spaceport app<br/>prepared reads + validated focus"]
  APP --> H1["Herdr 1<br/>observe · briefing · host load · chat"]
  APP --> RX["Rex (opt-in)<br/>watch · attention · focus"]
  APP --> CORE["Core adapters<br/>coverage explicit; no universal roster"]
  APP --> LOC["Local aliases + bounded telemetry<br/>no cloud"]
  EXT["External Decker D1/D2/D3<br/>transient frames + bounded events"] -.->|"prerequisite; Decker-owned"| DECK
  COMP["Optional persistent companion<br/>PROPOSAL ONLY; needs architecture decision"] -.->|"not approved"| SOCK
```

**Local-only boundary:** no cloud, remote telemetry, automatic discovery, or remotely reachable listener. Existing Decker loopback HTTP is local integration traffic; Spaceport continues to own its existing runtime connections. Aliases and optional local counters stay on the machine; diagnostics are bounded and redacted. The UI thread never blocks; Decker schedules reads and Spaceport renders prepared state.

## 4. User journeys

- **UJ1 — Desk glance:** four visible slots show aliases, state words/symbols and age; the strip shows selected identity, state, freshness and coverage. No host names, session labels, prompts or terminal cells by default.
- **UJ2 — Select and open:** turning a knob changes selection only; pressing is the explicit open action. The displayed target and frame generation freeze through the press; new arrivals do not reshuffle a key under the user's finger.
- **UJ3 — Stale or ambiguous:** when the app is gone, the deck is unplugged, coverage is missing, or the observation exceeds the stale threshold, actions disable. Pressing a stale card sends no focus request; refresh confirms or refuses.
- **UJ4 — Briefing review:** a Briefing page shows unread count, age and gaps for a supported session. Opening focuses the pane; only a separate deliberate Reviewed action advances the exact boundary shown in that frame.
- **UJ5 — Rex inbox (opt-in):** only when Rex is enabled and the user opts in, blocked/error/done events appear with exact device/session/block targets. Open, Acknowledge and Snooze are separate; gaps are shown but never acknowledged; Rex off means unavailable.
- **UJ6 — Chat, hosts and focus controls:** chat transport shows target and held count before confirmation; host gauges show CPU and pressure/percent honestly; text size, notification volume and a reversible focus preset require explicit, owned changes.
- **UJ7 — Unplug or roll back:** losing USB, sleep, app exit or removing the profile disables actions. Removing the profile restores only the configuration it installed; terminals, agents and runtime sessions keep running.

## 5. Physical visual design spec

The physical geometry is fixed: **8 keys arranged in 4 columns × 2 rows, a 4-segment touch strip, and 4 knobs aligned under the columns**. The strip is display-only in this design; no touch, swipe or hold gesture is assumed.

```text
+--------+--------+--------+--------+
|  K1    |  K2    |  K3    |  K4    |  row 1: visible slots / page items
+--------+--------+--------+--------+
|  K5    |  K6    |  K7    |  K8    |  row 2: context controls
+========+========+========+========+
|  S1    |  S2    |  S3    |  S4    |  touch strip: 4 display segments
+--------+--------+--------+--------+
|  O1    |  O2    |  O3    |  O4    |  4 knobs: turn / press
+--------+--------+--------+--------+
```

**Mission Control (Phase 1 default):**
- **K1–K4:** four visible agent slots, fixed order per page. Each shows alias, state word + glyph and age; the selected slot carries a visible `SELECTED` border. Press opens the exact validated target only.
- **K5–K8:** `NEEDS YOU` (Herdr 1 blocked count; error events belong to the later Rex inbox), `LATEST ALERT` (`UNAVAILABLE` in Phase 1: no alert-reading feed is assumed; the later opt-in inbox defines its source), `BRIEFING` (`OFF` until enabled), `PRIVACY` (toggle alias/count detail). Each label names the state in words, not only color.
- **S1–S4:** selected alias/machine; reported state (`BLOCKED`, `WORKING`, `DONE`, `IDLE`, `UNKNOWN`, `NO REPORT`); observation age (`3s`, `STALE 12s`, `NO SAMPLE`); coverage (`COVERED`, `GAPS`, `DISABLED`, `NO HOST`, `OFFLINE`).
- **O1:** turn selects among the roster (selection only); press opens the selected target. **O2:** turn pages slots; press requests a bounded refresh. **O3/O4:** visibly reserved (`—`) in Phase 1; Phase 3 assigns O3 to selected-window text size and O4 to Spaceport notification volume. Focus preset uses an explicit preview/start/end control, never a hold.

| Context view | Keys | Strip/knobs |
| --- | --- | --- |
| **Briefing (Phase 2)** | Slots show unread/age; `REVIEWED` is a separate deliberate key, never an agent Open. | Strip shows unread, age, exact `RECORD:POSITION` boundary, gaps. Knob turns page and selects; Reviewed sends only the cached displayed boundary. |
| **Rex inbox (Phase 2, opt-in)** | Slots show events; Open is separate from `ACKNOWLEDGE` and `SNOOZE`. | Strip shows unread, target, gap, settle state. Snooze turns through `5m/15m/1h/1d` then press commits; gaps have no action. |
| **Host page (Phase 3)** | Host tiles; press navigates only to the named host. | S1 connection; S2 CPU; S3 memory percentage or macOS pressure word; S4 freshness. Missing data reads `NO SAMPLE`/`DISCONNECTED`, never zero. |
| **Chat transport (Phase 3)** | Explicit `SHOW/HIDE`, `STOP`, `RESUME`; no `NEW`, prompt send, `CLEAR`, approval or kill. | Strip shows alias/machine/window, held count and pending/success/unknown outcome; Confirm/Cancel is explicit. |
| **Orrery (Phase 4 R&D)** | Same slots and labels after a positive SD22 decision. | Identity art may join slots/strip; text labels remain; reduced motion and stale freezes are labeled. |

**Accessible states and labels:** every state has a word plus shape/glyph and positional order; color is secondary. `STALE`, `UNAVAILABLE`, `GAPS`, `NO SAMPLE`, `DISABLED`, `OFFLINE` and `UNKNOWN` are never communicated by color alone. Long identities ellipsize on a key while strip/selected area shows the full alias; labels are untrusted bounded text, never shell-interpolated. Reduced motion is respected; no blinking is required to convey state. Contrast and desk-distance readability are design targets validated in SD02 and native proof, not claims here.

**Privacy by default:** aliases are the default on keys, strip, status/error text and buffered frames. Real labels require explicit opt-in; `PRIVACY` hides to generic aliases and aggregate counts. No prompts, terminal cells, paths, drafts, secrets or credentials appear; diagnostics redact labels. This is local redaction, not access control for a shared OS account or cloud sync. The mockup's fictional named hosts and projects (for example `toaster` and `spaceport`) illustrate the explicit opt-in display only; they are not production defaults. The default uses privacy aliases and exposes no real host, session or project labels; explicit opt-in is required to show real names.

## 6. Requirements

- **SD-R01 — Capability truth.** Every view declares runtime, source, scope, coverage and freshness. Distinguish `supported`, `disabled`, `no_snapshot`, `no_host`, `unknown`, `stale` and `empty`; unsupported is never an empty successful roster; never promise a universal agent roster.
- **SD-R02 — Exact target binding.** Bind window, runtime, host, daemon boot and pane (or exact Rex device/session/block). Every window-scoped CLI call passes the observed `--window ID`, with options after the command word; never rely on frontmost focus. Reject disappeared, reincarnated, duplicate or ambiguous targets; a frontmost-window change or duplicate label cannot redirect navigation.
- **SD-R03 — Freshness and freeze.** Proposed sampling target is 2 s; observations older than 10 s are stale. Freeze displayed target/frame generation through a press; disable actions on disconnect or generation change; recover only from a fresh read.
- **SD-R04 — Focus only, no lifecycle action.** Observed-target focus requires the new bounded SD06 command; other navigation uses verified existing commands. Never attach a new runtime, type, approve, spawn, kill or deploy; never blindly retry a mutation. Focus is separate from Briefing Reviewed, Rex Acknowledge/Snooze and chat transport confirmations.
- **SD-R05 — Briefing boundary only.** Cache the exact `through` boundary with its frame; send it verbatim; never fetch a newer boundary before mark; new changes stay unread; repeat marks are harmless; refuse target/window/boot mismatch or invalid boundary.
- **SD-R06 — Rex inbox opt-in.** Rex surfaces stay hidden/unavailable until Rex is enabled and opted in. Use `rex attention/watch` only for Rex; preserve gaps, offline history and missing targets; label historical events separately from live state; gaps are never acknowledged or snoozed.
- **SD-R07 — Chat transport.** Offer show/hide and an explicitly selected chat's stop (Confirm/Cancel; verify turn stops while terminal survives and queued prompts stay held) and resume oldest held prompt once (show held count; distinguish busy/empty/unsupported; no new text). Exclude `chat new`, `clear-queue`, free-text send, approvals and shell signals; no duplicate press or replay after timeout/reconnect. A command reply confirms only the request: confirm the resulting state with fresh `chat status`, otherwise show pending/unknown.
- **SD-R08 — Host gauges and focus controls.** Use the existing sampled host load; macOS pressure is a word, not a percent; missing/stale/disconnected are explicit. Text size uses native +/-/reset for the explicitly selected window's session, coalesces detents, respects limits, shows unsupported/busy and rejects stale generation. SD19 qualifies the real session/window scope before claiming isolation. Notification volume clamps 0–100, serializes read-modify-write, uses Spaceport `sound.volume` (not system volume), saves prior value for mute/restore, plays no setup sounds, and requires explicit restore when ownership is uncertain. Focus preset previews affected hosts/duration, requires explicit start/end, qualifies `status --json` for the observed `windows[].hosts[].muted` schema before Ready (not documented in `docs/cli.md`; absent/ambiguous fields refuse start), reads prior mute state by exact identity, keeps a bounded restoration record, restores only still-owned values (native revision/CAS or explicit confirmation for ABA/concurrency), never blind-unmutes, and specifies restart/expiry without a new service (Decker ticks plus a visible restore-on-next-run path); no agent scheduling.
- **SD-R09 — Local-only architecture.** Default to bounded argv CLI/adapter calls scheduled by Decker; each invocation exits. Proposed read-call deadline is 750 ms (shorter than the 2 s sampling cadence); allow at most one read in flight and skip/coalesce ticks. Mutation dispatch is bounded separately and never retried on timeout; status reconciliation is a later read. Use explicit observed `--window ID` for all window-scoped calls; SD06 is a new command, not an existing capability. No HID, autostart, login item, process manager, plugin engine or new Spaceport service. Any persistent companion requires a recorded maintainer architecture decision; external D1–D3 are Decker prerequisites, not Spaceport tickets.
- **SD-R10 — Disconnect and rollback.** Known disconnect disables actions immediately; elapsed staleness invalidates generations; unplug, sleep, app exit or runtime restart never replays queued clicks and never kills sessions. Install/remove is opt-in, dry-run first, checks Spaceport/Decker versions and physical device access, explains Elgato app conflicts, preserves existing Decker config byte-for-byte in a recoverable backup, and restores only a profile still matching what was installed; user edits produce a conflict report, not overwrite. No login startup or services.
- **SD-R11 — Local telemetry only.** Optional local counters/logs are bounded, redacted and contain no labels, prompts, terminal content or secrets. No cloud, remote analytics, discovery or network listener; no offline queue.
- **SD-R12 — Native-screen legibility.** Render at 120×120 key / 800×100 strip pixels. Start with 24px key labels, 20px statuses and 40px symbols; strip 20px headings, 28px values and optional 22px second lines. Never shrink to fit: shorten, split or move detail. Use word + shape + positional order, reduced motion and theme-safe contrast. Qualification is on the actual deck at normal desk distance/lighting/brightness; CSS size or magnified screenshots are not acceptance evidence.
- **SD-R13 — Orrery separate gate.** No production Orrery renderer before SD22's feasibility decision and explicit opt-in; animate only observed working state; stale/offline freezes and is labeled, never shown as idle/done; preserve Settings-only identity enablement and reduced motion; text remains available.

- **SD-R14 — Inherit appearance, preserve readability.** Follow the selected target's resolved app appearance via the new read-only SD25 snapshot. SD26 applies scoped palettes, enabled style/color/tint/motion and live appearance changes without changing target identity. Use app-derived tokens with 4.5:1 normal-text and 3:1 large-text/non-text contrast floors, legible physical sizing, shape/text status cues and a safe neutral fallback. Readability and existing feature/identity opt-in take precedence over literal theme matching. Do not export arbitrary custom token text or sensitive theme-file paths.

## 7. State model

Per key or strip readout. A press on any non-`Live` state dispatches nothing. Separate Reviewed/Acknowledge/Snooze controls enter `AckArmed` only with a displayed exact boundary or event ID; an agent Open key never does.

```mermaid
stateDiagram-v2
  [*] --> Unbound
  Unbound --> Live: exact target confirmed
  Live --> Stale: age > 10 s or generation/boot changed
  Stale --> Live: fresh read confirms same target
  Live --> Refused: press while ambiguous or stale
  Stale --> Refused: press, no focus request
  Refused --> Live: refresh confirms
  Live --> Unavailable: disabled / no coverage / no roster
  Unavailable --> Live: capability and sample return
  Live --> Disconnected: socket, app or Decker lost
  Disconnected --> Live: fresh snapshot after reconnect
  Disconnected --> [*]: rollback or profile removal
  Live --> AckArmed: separate control + displayed ID/boundary
  AckArmed --> Live: cancel, timeout or confirmed
  AckArmed --> Refused: ID/boundary changed
```

## 8. Quantitative targets (proposed, not measured)

| Target | Proposed value | How it is evidenced |
| --- | --- | --- |
| Sampling / observation | **2 s** sampling target; display shows age | SD09, SD11; maintained by Decker ticks, no persistent Spaceport service |
| Stale threshold | **>10 s** disables actions; generation change invalidates immediately | SD09, SD11; injected monotonic clocks |
| Selection feedback | p95 **≤100 ms** from detent to visible selection | SD11 measures on the approved Mac + Stream Deck+; not claimed here |
| Local open dispatch | p95 **≤500 ms** from valid press to Spaceport focus request | SD11; stale/ambiguous/error cases recorded |
| Observation-to-frame | **≤3 s** target | SD11; distinguishes sampling from render latency |
| Confirmation safety | Explicit Confirm/Cancel; change cancels; snooze detents `5m/15m/1h/1d` | SD15, SD16, SD17, SD21 |
| Contrast / readability | **≥4.5:1** text/status target; readable at desk distance | SD02 review and native proof; no fake screenshots |
| Protocol bounds | ≤256 KiB answers; ≤64-row observe pages; local socket only | Existing CLI contract; enforce in adapter |

All values are **TARGETS or constraints**, not observations. SD11 records environment and failures; the current mockup is schematic and no native measurements exist yet.

## 9. Release phases and gates

- **Phase 0 — Decide (SD01–SD03; capability gate):** capability matrix, physical layout review and Decker contract. SD01 and SD02 studies are done; SD03 is Ready (SD01 satisfied); SD04 and SD07 are Ready too (SD02 satisfied). G0 requires a reviewed capability/coverage matrix, approved key/strip map, and external D1–D3 contract; no runtime/service claims.
- **Phase 1 — Navigate (SD04–SD11, SD24–SD27):** opt-in profile, honest roster, exact open, stable browsing, live tiles, stale recovery, privacy, pilot. SD04 plus SD06 CLI proof can proceed without the new upstream interface; SD08/SD11/SD24 cannot promote until Decker D1–D3 are accepted with pinned issue/version links. SD25 (resolved app appearance), SD26 (themes onto deck graphics) and SD27 (shared sample-state fixture set) sit in this phase too, and SD11 also depends on SD26. SD03 records acceptance or a no-go; a no-go blocks live-display work without blocking static controls. G1 is the go/no-go pilot report; SD24 packages only the qualified MVP.
- **Phase 2 — Catch up (SD12–SD15, SD28):** Briefing browse/review and opt-in Rex inbox/acknowledge-or-snooze; SD28 supplies the approved post-pilot view mockups before those visible views are built. Each is separately promoted; focus never acknowledges.
- **Phase 3 — Control deliberately (SD16–SD21):** chat stop/resume, host gauges/navigation, text size, notification volume, reversible focus preset. Each needs separate promotion; focus preset must settle restore ownership before Ready.
- **Phase 4 — Explore (SD22–SD23):** Orrery feasibility study gates any production renderer. A no-go ends Orrery work without blocking the useful deck.
- **Epic policy:** SD01 and SD02 studies are done; SD03, SD04 and SD07 are Ready (promoted 2026-12-31); the other 23 children remain Icebox. Revisit **2027-01-13**, or earlier on a named dependency/design decision. Further promotion is explicit by the product owner/delegate.

## 10. Orrery R&D (separate gate)

Orrery is Spaceport's expressive session-identity treatment; exporting it to the deck is R&D, not a roadmap commitment. SD22 first studies synthetic identities at physical strip scale, compares static/reduced-motion variants, measures rendering budget on approved hardware, and documents that no existing Spaceport image export exists. It settles a shared pure renderer, a deck-specific adaptation, or a no-go; Settings-only identity enablement stays preserved. Only a positive SD22 decision and explicit opt-in permit SD23, and even then animation is limited to observed working state, with text labels and reduced-motion fallback retained. No Orrery default, no unverified animation claim, no pilot treatment changes.

## 11. Sized, sequenced children under the epic

**Epic:** Stream Deck Mission Control — Backlog container; SD01 and SD02 studies are done, SD03/SD04/SD07 are Ready, the other 23 children are Icebox. Revisit **2027-01-13** or a named dependency/design decision. Companion planning files `SEQUENCE.md` and `tasks.json` mirror this table and carry the same status.

**S/M/L definition:** **S** = one bounded known change or evidence result, one review pass. **M** = one thin workflow slice with focused tests and an integration check. **L** = one settled end-to-end outcome, one PR, approach settled before Ready; an unproven approach is a study first, never an optimistic L. S/M/L are scope, not elapsed-time promises; newly discovered outcomes become new tickets.

| ID | Phase | Size | Outcome | Depends on |
| --- | --- | --- | --- | --- |
| SD01 | 0 | S | Verify which Spaceport runtimes a deck can safely observe | — |
| SD02 | 0 | S | Review the physical deck layout with realistic edge states | — |
| SD03 | 0 | M | Specify the Decker capabilities needed for a live attention desk | SD01 |
| SD04 | 1 | M | Open Spaceport from a simple opt-in deck profile | SD01, SD02 |
| SD05 | 1 | M | Read an honest agent roster for the deck | SD01 |
| SD06 | 1 | L | Open the exact observed agent without following accidental focus | SD05 |
| SD07 | 1 | M | Browse agents without the deck moving targets under your fingers | SD05, SD02 |
| SD08 | 1 | M | See live agent tiles and the selected identity on the deck | SD03, SD07 |
| SD09 | 1 | M | See when the deck is stale and recover without replaying actions | SD08, SD06 |
| SD10 | 1 | M | Hide agent details on a shared desk | SD08 |
| SD11 | 1 | S | Qualify the first navigation-only deck pilot | SD04, SD06, SD09, SD10, SD26 |
| SD12 | 2 | M | Browse unread Briefing changes from the deck | SD11 |
| SD13 | 2 | M | Mark only the Briefing changes actually displayed as reviewed | SD12 |
| SD14 | 2 | M | Browse the opt-in Rex attention inbox from the deck | SD11 |
| SD15 | 2 | M | Acknowledge or snooze one selected Rex notification | SD14 |
| SD16 | 3 | M | Stop one explicitly selected chat turn from the deck | SD11 |
| SD17 | 3 | M | Resume one held chat prompt deliberately | SD16 |
| SD18 | 3 | M | Read host health and navigate to the chosen machine | SD11 |
| SD19 | 3 | S | Adjust Spaceport text size with a physical knob | SD04 |
| SD20 | 3 | S | Adjust Spaceport notification volume with a physical knob | SD04 |
| SD21 | 3 | L | Enter and leave a reversible focus preset | SD11, SD18 |
| SD22 | 4 | M | Decide whether Orrery can work on the physical LCD strip | SD11 |
| SD23 | 4 | L | Show an optional session-identity Orrery on the deck | SD22, SD09, SD26 |
| SD24 | 1 | M | Install and remove the qualified deck integration without disturbing sessions | SD11 |
| [SD25 / #1890](https://github.com/2389-research/spaceport/issues/1890) | 1 | M | Read the selected target's resolved app appearance | SD01 |
| [SD26 / #1891](https://github.com/2389-research/spaceport/issues/1891) | 1 | M | Carry app themes and styles onto readable deck graphics | SD08, SD25 |
| [SD27 / #1898](https://github.com/2389-research/spaceport/issues/1898) | 1 | S | Reuse one privacy-safe sample-state fixture set across deck studies and tests | SD01 |
| [SD28 / #1899](https://github.com/2389-research/spaceport/issues/1899) | 2 | S | Approve interactive design mockups for the Briefing, Rex, host, chat and comfort-control deck views | SD02 |

**Telemetry scope:** custom counters and a new logging/analytics subsystem are not MVP deliverables and have no implementation ticket. SD10 covers redaction of ordinary bounded adapter diagnostics; SD11 records local test measurements only.

**External Decker breakdown (not Spaceport implementation tickets; filed 2026-12-30 as [decker#1](https://github.com/2389-research/decker/issues/1), [decker#2](https://github.com/2389-research/decker/issues/2), [decker#3](https://github.com/2389-research/decker/issues/3)):** D1/M transient button/strip frames without config writes, with expiry and displayed-generation acknowledgment; D2/M bounded knob/button events tagged with frame/connection generation; D3/M ownership, reconnect and cleanup qualification on a real Stream Deck+. Upstream maintainer acceptance and issue/version links are required before SD08 promotion; no Decker repository changes are authorized.

## 12. Open risks and decisions

- **External Decker gap:** D1–D3 are filed as decker#1–#3 and unassigned; SD08 and later live surfaces remain blocked until a compatible build is pinned and accepted.
- **Persistent companion:** not approved; only revisit if bounded argv calls prove insufficient, and only through a recorded maintainer architecture decision.
- **Coverage:** Core has no universal agent roster; SD01's capability matrix decides what each runtime may show. Unsupported must never become a blank success.
- **Restore ownership:** focus preset restore faces concurrent/ABA changes; without a native revision/CAS contract it requires explicit user-confirmed restore and may refuse.
- **Orrery feasibility:** readability, frame budget and export gap are unresolved; a no-go is acceptable and does not block the deck.
- **Evidence freshness:** no native captures or measured latencies exist yet; SD02/SD11 produce them. Physical checks are an operator-assisted hardware trial on Clint's Mac indigo (connected Stream Deck+ verified 2026-12-30) and cannot run remotely; the published mockup is schematic only.

## 13. Sources and artifacts

- Commit base: `31df26442c24f352cfa07fa3c74cee6e3c084c11` — [repository tree](https://github.com/2389-research/spaceport/tree/31df26442c24f352cfa07fa3c74cee6e3c084c11).
- [CLI: events](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#events) · [observed sessions](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#observed-sessions) · [Briefing](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#briefing) · [hosts](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#hosts) · [chat](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#worktrees-and-agents) · [Rex](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/cli.md#rex).
- [Spaceport agent rules](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/spaceport/AGENTS.md) · [product specification](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/spaceport/SPEC.md) · [session-identity pilot protocol](https://github.com/2389-research/spaceport/blob/31df26442c24f352cfa07fa3c74cee6e3c084c11/docs/spaceport/evidence/session-identity-pilot-protocol.md).
- Published artifacts: [interactive mockup](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/) (`mockup.html` authored separately) · [PRD review copy](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck-prd/). No screenshots, native captures or measurements are embedded or claimed.
