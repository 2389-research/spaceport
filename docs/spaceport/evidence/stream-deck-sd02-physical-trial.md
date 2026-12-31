# SD02 physical trial — Stream Deck+ on indigo, 2026-12-30

**Operator-assisted hardware trial of the proposed Mission Control layout on the
attached Stream Deck+: all six synthetic states read at a glance, and the
operator approved the interaction map as designed.** This is the SD02 study
(#1863) result. The design itself is unchanged; the addendum on the
[interactive design](https://artifacts.folk-fujita.ts.net/p/spaceport-stream-deck/)
carries the same result above the reviewed mockup.

## What was shown on the device

The deck was driven through **Decker** (the sole HID owner; the running
`decker run --web` build on indigo), with a temporary config and the mockup's
own native rasters exported from `docs/spaceport/stream-deck/mockup.html`
(Chrome headless, the same canvases the review page draws):

- keys: eight 120×120 PNG rasters, one per key position (`icon`), the template
  text at 24px label / 20px status;
- strip: four 200×100 segment rasters (the 20/28/22px template) shown through
  Decker's `stream` LCD content as 6 s / 2 fps mp4 loops served from a private
  `127.0.0.1` HTTP server.

States shown, in order (privacy aliases by default; the long-name state uses
the explicit fictional opt-in):

| # | State | Content on the deck | Operator verdict at desk distance, room light, preferred brightness |
| --- | --- | --- | --- |
| 1 | dark · fresh | keys Waffles BLOCKED / Goblin WORKING / Noodle DONE / Mothman IDLE; row 2 Waiting 2 AGENTS / Alerts OFF / Briefing OFF / Privacy PRIVATE; strip SELECTED Waffles host-a · STATE BLOCKED · OBSERVED 2s · PROJECT project-a HERDR 1 | all readable at a glance (keys and strip) |
| 2 | light · fresh | same content in the inherited light palette | all readable at a glance |
| 3 | stale | keys keep the last observation; strip amber, OBSERVED 12s · STALE | stale reads at a glance |
| 4 | long names (opt-in) | keys Waffle… / Sir Go… / Noodle… / Mothm…; strip Waffles Mc… · toaster · spaceport | long names read at a glance |
| 5 | unsupported | keys No data / NO TAR…; strip NO TARGET · UNKNOWN · NO COVE… · UNSUPPO… | unsupported reads at a glance, not as zero agents |
| 6 | disconnected | strip OFFLINE · NO SAMPLE | disconnected reads at a glance and is distinguishable from stale |

## Interaction trial

Harmless actions only (echo to a log file). The operator was asked to: turn O1
one detent, press O1, turn O2 one detent, press O2, press K1. The echo log
recorded `O1-turn-right` ×14 and `O1-turn-left` ×6, `O1-press` ×2,
`O2-turn-left` ×6 and `O2-turn-right` ×3, `K1-press` ×1, plus earlier K7/K8
presses; it recorded **no `O2-press`** (either the press was not made or it did
not register — the log cannot say which), and O1 press registered twice. Nothing
changed on the deck screen for a knob turn because config-only Decker cannot
repaint a live `SELECTED` border — the D1 transient-frame gap of the D1–D3
interface, not a wiring fault.

**Mapping decision (operator, 2026-12-30): right as designed** — turn O1 =
select, press O1 = open the selected target, turn O2 = page, press O2 =
refresh, keys open the exact target, O3/O4 visibly reserved (`—`). The touch
strip is display-only; no touch, swipe or hold gesture was used or assumed.

## Findings for SD03 / upstream Decker

1. **No still-image strip segment in Decker.** `LcdContent` has no image
   variant. `stream` decodes video via ffmpeg with `-vf scale=200:100,fps=2`;
   a single PNG over HTTP yields **zero frames** (the fps filter drops the one
   input frame). The trial therefore served a 6 s / 2 fps mp4 per segment. A
   transient-frame interface (decker#1 / D1) needs a still-frame path.
2. **Decker's LCD loop dies on a page switch away from a page with `stream`
   segments.** `LiveStreamReader::drop` cancels the shared engine shutdown
   token (`decker/src/video.rs`), which the LCD loop also watches; after that
   the loop stops until Decker restarts. Worked around in the trial by
   restarting Decker per state. Worth reporting to the Decker maintainers
   (decker#1) before pilot use.
3. **Truncation ties** (`NO TARGET` → `NO TAR…` on a 120px key; `NO COVERAGE`
   → `NO COVE…`, `UNSUPPORTED` → `UNSUPPO…` on a 200px strip at the 28px value
   size): the operator still read the states at a glance, so this is a
   template option, not a blocker. If exact words matter, shorten to e.g.
   `N/A`, `NO COV`, `UNSUPP` (SD26 tokens).
4. **Baseline.** The trial started from the default Decker starter config (K1
   "Hello", O1 "Volume", no strip content). The original config was restored
   byte-for-byte (sha256 `721c82c4…`) and Decker restarted; the operator
   confirmed the prior display was back.

## Method notes

- Backup taken before the trial: `config.toml` sha256 `721c82c4…`; restored
  and verified equal after the trial.
- The trial's temporary config and rasters live only under `/tmp/sd02-trial/`
  (not committed); the bitmaps are the mockup's own exported canvases.
- Browser review-page checks (320–1440px, reduced motion, aliases default,
  contrast) remain the earlier `docs/spaceport/stream-deck/REVIEW.md` record;
  they are not hardware evidence and were not re-run for this trial.
- No live sessions, prompts, credentials or personal data were shown; every
  value on the deck was the mockup's fictional fixture data.
