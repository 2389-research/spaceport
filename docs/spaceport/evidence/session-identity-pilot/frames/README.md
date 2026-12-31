# Recognition pilot — destination frames (g1855)

`manifest.json` here lists the recognition pilot's (#1384) 4 × 54 = 216
destination frames, keyed `<condition>:<color|monochrome>:<trial>` with each
value the PNG's file name beside the manifest. The 216 PNGs (about 29 MB, 2×
DPR, 2200 × 1440 each) are hosted on the artifact page
[spaceport-1855-pilot-frames](https://artifacts.folk-fujita.ts.net/p/spaceport-1855-pilot-frames/)
as one archive, `pilot-frames-20261231.zip` (all 216 PNGs + `manifest.json`);
the host caps one artifact at 200 attachments, so the set is an archive plus
five sample frames. The manifest is committed here because it is text and the
images are not.

## Assembling a participant-ready page

1. Write the schedule (`plan`), one plan directory per cohort:

   ```sh
   python3 scripts/session-identity-pilot.py plan --participants 8 --seed 20261231 --out /tmp/pilot
   ```

2. Put the captures beside the plan: download `pilot-frames-20261231.zip`
   from `spaceport-1855-pilot-frames` (`@files/pilot-frames-20261231.zip`) and
   extract it into `/tmp/pilot/frames/` (216 PNGs, same names as the manifest
   values).

3. Render the runner page — it reports `216 captured frames` when the
   manifest and images are present, and shows each trial its own frame:

   ```sh
   python3 scripts/session-identity-pilot.py render --plan /tmp/pilot --out /tmp/pilot/run.html
   ```

   Open `run.html` from `/tmp/pilot` (the page refers to the frames by
   relative path).

## What a frame shows

One frame per trial and condition (the item pool is shared per seed; the
condition rotates across the four participants). Every frame is 1100 × 720
logical pixels captured at 2× DPR (2200 × 1440): a 220 px sidebar listing the
trial's four candidate rows in the condition's own rendering, the destination
(`trial.target`) focused, and a terminal pane with the same invented, harmless
transcript and geometry in every frame (`TRANSCRIPT` in
`crates/spaceport-gpui/src/identity/tests/pilot.rs`). Only the destination
row's highlight and the condition's identity form change:

| Condition | Sidebar rows and destination plate |
| --- | --- |
| `sidebar` | rows read `host  label  #tab` with no study code; no badge at all (the focused row is the destination) |
| `expanded` | rows read `label  host #tab · code`; expanded Callsign plate at the pane's upper right |
| `compact` | rows read `initials  host  #tab · code`; Callsign folded tab (PRD §26) at the pane's upper right |
| `challenger` | rows read `label  host #tab · code`; the plan's challenger at the expanded size — Orrery (treatment 03) unless the plan names another |

The study's two-character code (`option.suffix`, the stand-in for ID-02's
suffix) is drawn only in the three candidate conditions and only where the
trial gives the options a suffix (all four in `same-name-hosts` and
`identical-splits`, none in `same-host-tabs`); the baseline never shows it.
Every frame of a monochrome trial is drawn in Monochrome, the rest in Full.

**Row order is not the button order.** The frame's four candidate rows are
drawn in a fixed shuffle derived from the trial's id alone (`row_order` in
`pilot.rs`: a permutation of the option indices, the same every run, never the
options order); the runner's four answer buttons stay in `trial.options` order.
A row's position on screen therefore never tells a participant which button it
is — the trial is answered by reading host, label, tab, code and the plate, not
by counting rows. `the_candidate_rows_are_drawn_off_the_option_order` (a normal
test in `pilot.rs`, not ignored) pins that: a permutation, deterministic, never
identity, and the focused row keeps the option index on fewer than half of the
216 (trial, target) pairs.

## Re-capturing

The frames come from the real badge painter (`paint::badge`) in a headless
GPUI window (`HeadlessAppContext`, GPUI's Linux `WgpuHeadlessRenderer`, the
real `CosmicTextSystem`) through the ignored test
`identity::tests::pilot::the_pilot_frames_render_every_trial_in_every_condition`:

```sh
HERDR_TEST_IDENTITY_PILOT_PLAN=/tmp/pilot HERDR_TEST_IDENTITY_PILOT_DIR=/tmp/frames \
  cargo test --locked -p spaceport-gpui --bin spaceport \
    --features "integration-test spaceport-keymap/test-support" \
    -- identity::tests::pilot::the_pilot --ignored
```

It writes `/tmp/frames/frames/*.png` and `/tmp/frames/frames/manifest.json`.
Ran on 2026-12-31 on chonkboi (headless Linux, Vulkan lavapipe, seed
20261231, Orrery challenger, `main` `ba1233170a` + the pilot commit): 1 passed
in 148 s, 216 PNGs, `render` reported `216 captured frames`, and
`python3 scripts/test_session_identity_pilot.py` stayed green (45 tests, OK).
Fixtures' dye and sign come from the §12 table row `(ordinal * 4 + correct) %
20`; they are not a variable this study measures.
