# About 1.0 · review slice (issue #1408)

Slice 6 as delivered. This file began as the **headless half** (PR #1460: the
layout matrix, the NFO comparison, the switch and fallback audit, the first
reduced-motion fix-up). The **GUI-measured half** is folded in below: the M1 Max
measurements on a real 2× window, the compact-stage supersampling reduction, the
render-failure fallback to the plain document, and the fix-ups the measurements
found. §1–§3 are the headless half's record (kept, with the fallback section
updated now that the path exists); §4 holds the measured numbers; §5–§7 the
fix-ups and what is still open.

Kit: the Dev Kit's PRD (`/tmp/about-kit/PRD.md`, §01, §04 "Migration", §06) and
its viewport set. Branch base: `origin/main` at `d2172aa33`, where slices 1a–5b
are merged and the ordinary route is already the 1.0 document.

Everything below ran on a macOS machine with **no GUI session and no audio
device** (`screencapture -x` fails, so there are no native captures and no
release-window timings). The layout numbers come from the GPUI test executor at
1× device scale, which is a real layout and not a mock, but not a Retina window.

Commands run for this file:

```sh
cargo test --locked -p spaceport-gpui --bin spaceport -- about::
```

371 tests pass, 19 of them added here.

## 1 · Comparison: the 1.0 route read against the existing NFO

The row set is the same on both routes, because both build it from the same
functions in `crates/spaceport-gpui/src/about/nfo.rs`. "In the document?" is
therefore a statement about which builder each route calls, and the test column
is what holds it.

| NFO row (debug selector) | In the 1.0 document? | Where it is built | Test |
|---|---|---|---|
| wordmark `about-icon` | **No — by design** | `nfo.rs:125` only; the PRD replaces the old marquee margin with the framed stage and asks for the name once, so the 1.0 route draws no second oversized wordmark (§04 "Change map") | `tests/classic.rs::every_row_the_classic_nfo_draws_is_in_the_document` |
| name `about-name` | Yes | `nfo.rs:115`, in the reading area at `document.rs:175` | same; `tests/document.rs::the_document_lays_the_stage_above_the_reading_area` |
| version `about-version` | Yes, and it is now a press: copying the version is a control, its result said in the row's own line | `nfo.rs:199` | `tests/copy.rs`, `tests/classic.rs` |
| publisher `about-publisher` | Yes | `nfo.rs:155` | `tests/classic.rs`, `tests/attribution.rs` |
| repository `about-repository` | Yes, same target `https://github.com/2389-research/spaceport` | `nfo.rs:161` | `tests/classic.rs::the_links_open_the_same_addresses_on_both_routes`, `tests/links.rs` |
| summary `about-summary` | Yes | `nfo.rs:166` | `tests/classic.rs` |
| upstream credits `about-upstream-credits` | Yes | `nfo.rs:170` | `tests/classic.rs`, `tests/en_xa.rs` |
| independence `about-unaffiliated` | Yes | `nfo.rs:175` | `tests/classic.rs` |
| development build `about-build`, `about-branch`, `about-pr` | Yes, `render_about_build` is called by both routes (`document.rs:176`) | `nfo.rs:233` | `tests/document.rs::a_worktree_build_says_its_branch_in_the_reading_area` |
| site `about-website` | Yes, `https://herdr.dev/` | `nfo.rs:261` | `tests/classic.rs::the_links_open_the_same_addresses_on_both_routes` |
| site `about-upstream-repository` | Yes, `https://github.com/sheprd-labs/sheprd` | `nfo.rs:270` | same |
| fine print `about-copyright` | Yes, as the wrapper both routes put the three credit rows in | `nfo.rs:284` | `tests/classic.rs` |
| modifications `about-modifications` | Yes | `nfo.rs:291` | `tests/attribution.rs` |
| upstream copyright `about-original-copyright` | Yes | `nfo.rs:298` | `tests/attribution.rs` |
| license `about-license` | Yes, `https://www.apache.org/licenses/LICENSE-2.0` | `nfo.rs:306` | `tests/classic.rs`, `tests/links.rs` |
| notices `about-notices` | Yes, `…/blob/main/NOTICE` | `nfo.rs:311` | same |
| greetz `about-greets` | Yes | `nfo.rs:323`, in the reading area at `document.rs:180` | `tests/classic.rs` |
| marquee band `about-marquee` | **No — by design** | the classic overlay's band (`scene.rs`) rides the demo; the 1.0 route says the same `about-marquee` message once, still, as the footer's greeting `about-greeting` (`document.rs:191-226`) | `tests/classic.rs::the_marquees_message_is_the_footers_greeting` |
| overlay canvas `about-scene` | **No — by design** | the classic overlay only; the 1.0 route has the framed `about-stage` and `about-frame` | `tests/stage.rs` |
| OK `about-close` | Yes, the same localized `about-ok`, drawn by the same builder (`nfo.rs:343`) from the footer at `document.rs:225` | `nfo.rs:343` | `tests/classic.rs`, `tests/transport.rs::closing_the_box_gives_the_keyboard_back` |

**Nothing lost.** Every credit row the NFO has ever said is drawn by the 1.0
route, from the same builder, with the same link targets, and the localized OK
still closes the box from the footer. `tests/classic.rs` pins the row set on both
routes by debug selector: a row that went missing from either side fails.

**Nothing duplicated.** The document draws one column: each of its rows stands
clear of the one before it (`tests/classic.rs::the_documents_rows_stand_once_each_in_order`),
and the three pieces the classic route has and the document does not —
`about-icon`, `about-marquee`, `about-scene` — are named in the test and are
exactly the ones the PRD's change map replaces. "Said once" is a property of the
builders (each row is built by one function called once from one place), held by
that row-set comparison rather than by counting text: the accessibility tree does
not carry the non-interactive rows, so a counting test would have proved nothing.

**Still actionable.** All five links open their own address on both routes, and
the box stays open behind the browser; the version row copies on both routes
(`tests/copy.rs`).

## 2 · Layouts: the PRD's viewport set, at both text sizes

`tests/layout.rs` reads every claim at 320 × 580, 360 × 600, 375 × 800,
505 × 627, 800 × 600, 1024 × 768 and 1728 × 1117 (the large Retina window), at the
window's own 12 px text size — the reading area sets 12.5 — and at an enlarged
20 px, which the reading area clamps to 16.

| PRD claim | Test | Result |
|---|---|---|
| "Preserve aspect ratio at every width" (§01 stage) | `the_stage_keeps_the_surfaces_aspect_and_never_enters_the_reading_area` | holds: 16∶9 within 1 % at all 14 combinations; the stage is never wider than the reading area and never reaches into it |
| "Start from a 34 px button height … Never shrink text to fit an artwork preference" (§01 transport) | `the_transport_keeps_the_references_floor_and_no_control_leaves_the_row` | holds: the row is ≥ 34 px everywhere and every control is inside it; it grows (42 px at 320 × 580, 53.5 px at 320 × 580 with enlarged type) where it must wrap |
| Drop BPM first, then the scene's name, keeping the accessible name (§01 transport) | `tests/transport.rs::the_picker_drops_the_tempo_before_the_name`, `a_shortened_picker_keeps_its_accessible_name` | holds (pre-existing) |
| "13 px mono with a 1.35–1.45 line height" (§01 reading area) | `the_reading_area_keeps_the_references_line_height_and_never_shrinks` | holds: 1.35 at every size; the row size is clamped to 11–16 px, so enlarged type stops growing rather than shrinking |
| "At 505 × 627 the standard English release should fit without scrolling" (§01 footer) | `the_standard_release_fits_the_references_viewport_without_scrolling` | holds: all 14 rows and the OK fit, the document is 553 px in 575 px of room, nothing scrolls |
| "For narrower or shorter windows … allow vertical scrolling" (§01 footer) | `a_viewport_that_cannot_hold_the_release_scrolls_the_reading_area_whole` | holds: at 320 × 580, 360 × 600, 375 × 800 and at 505 × 627 with enlarged type the rows are laid out whole and the scroller reaches the greeting |
| "Anchor over the artwork. On a short stage use a scrollable settings pane in place of the art" (§01 options) | `the_display_options_cover_the_artwork_at_every_viewport`, `tests/options.rs::the_options_replace_the_artwork_on_a_short_stage` | holds: the surface is the stage's own box at all 14 combinations, and every offer is laid out inside it |
| "Choose any of ten scenes" (§A2) — the picker lists ten rows | `the_scene_menu_keeps_its_ten_rows_at_every_viewport` | holds: ten rows, in display order, at every viewport and text size; a short stage scrolls the menu |
| "Reduced motion starts at a composed still" (§01 state transitions) | `the_stage_holds_a_composed_still_under_reduced_motion_at_every_viewport` | holds — after the fix-up in §5: the box opens on a still and the still lays out exactly as the moving one does |
| Enlarged type (§06 "the enlarged-type wrap or labelled overflow menu") | `the_reading_area_keeps_the_references_line_height_and_never_shrinks`, `tests/transport.rs::enlarged_type_shortens_the_label_and_not_the_type` | holds: the transport wraps and grows, the picker drops to its slot, the type is never shrunk |

Measured layout, normal text (reading area at 12.5 px), 1× scale, logical pixels:

| Viewport | Stage | Transport | Reading area | Document | Panel room | Reading scrolls | Panel scrolls |
|---|---|---|---|---|---|---|---|
| 320 × 580 | 213.5 × 120.0 | 42.0 | 354.5 | 554.0 | 528.0 | yes | yes, 26.0 |
| 360 × 600 | 220.0 × 123.5 | 42.0 | 354.5 | 557.5 | 548.0 | yes | yes, 9.5 |
| 375 × 800 | 337.0 × 189.5 | 42.0 | 354.5 | 623.5 | 748.0 | yes | no |
| 505 × 627 | 268.0 × 150.5 | 34.0 | 331.0 | 553.0 | 575.0 | no | no |
| 800 × 600 | 220.0 × 123.5 | 34.0 | 331.0 | 526.0 | 548.0 | no | no |
| 1024 × 768 | 466.0 × 262.0 | 34.0 | 331.0 | 664.5 | 716.0 | no | no |
| 1728 × 1117 | 466.0 × 262.0 | 34.0 | 331.0 | 664.5 | 1065.0 | no | no |

Measured layout, enlarged text (reading area at its 16 px clamp):

| Viewport | Stage | Transport | Reading area | Document | Panel room | Reading scrolls | Panel scrolls |
|---|---|---|---|---|---|---|---|
| 320 × 580 | 213.5 × 120.0 | 53.5 | 453.5 | 672.5 | 528.0 | yes | yes, 144.5 |
| 360 × 600 | 213.5 × 120.0 | 53.5 | 453.5 | 672.5 | 548.0 | yes | yes, 124.5 |
| 375 × 800 | 337.0 × 189.5 | 48.0 | 453.5 | 736.5 | 748.0 | yes | no |
| 505 × 627 | 213.5 × 120.0 | 34.0 | 453.5 | 653.0 | 575.0 | yes | yes, 78.0 |
| 800 × 600 | 213.5 × 120.0 | 34.0 | 453.5 | 653.0 | 548.0 | yes | yes, 105.0 |
| 1024 × 768 | 342.0 × 192.5 | 34.0 | 453.5 | 725.5 | 716.0 | yes | yes, 9.5 |
| 1728 × 1117 | 466.0 × 262.0 | 34.0 | 453.5 | 795.0 | 1065.0 | yes | no |

"Panel scrolls" is the box chrome carrying a document taller than the panel's
content box; the reading area is still the surface that folds the rows, and the OK
stays reachable by Tab and by Escape in every case.

### Exceptions to the PRD, with the measurement that produced them

1. **The stage at 505 × 627 is 268 × 151, not the reference's "about 480 × 270"**
   (§01 "What lives in the window"). The panel's content box at that viewport is
   466 wide and 575 tall; the transport (34), the footer (32), the 4 px gap and
   the 354 px the reading area reserves for the 21 lines the standard English
   release sets leave 150.6 px of height, so the 16∶9 stage is 268 wide. The
   reference's frame gives the art more of the box and the words less.
   **Not fixed here:** matching 480 × 270 means retuning the document's own
   proportions, and "retuning the design to hit a number without an addendum to
   #1363" is an explicit non-goal of #1408. Recorded for that addendum.
2. **A compact window scrolls the panel chrome, not only the reading area.** At
   320 × 580 the document is 554 px in 528 px of room (26 px), and with enlarged
   type 672.5 in 528 (144.5 px). The PRD allows vertical scrolling for narrower
   or shorter windows and larger text, so this is within it — but it means the
   reading area is not the only scroller at the very smallest size.
3. **The stage has a 120 px floor.** Below it the document scrolls instead of
   shrinking the picture further, so at 320 × 580 with enlarged type the stage
   holds its 213.5 × 120 (the smallest picture the box draws) while the document
   scrolls. The PRD does not set a floor; this is the document's own rule.
4. **A tall but narrow window (375 × 800) still scrolls the reading area**,
   because 337 px of width wraps more rows than the 21 the room reserves. The PRD
   expects that ("narrower … windows … allow vertical scrolling"); noted because
   375 × 800 reads like a roomy viewport.

## 3 · The switch, and the fallback

| What must hold | Where it holds | Test |
|---|---|---|
| The ordinary open is the 1.0 route | `AboutSession::open` (`session.rs`), `about.rs::open_about` | `tests/classic.rs::the_development_switch_still_asks_for_the_classic_overlay`, `tests/session.rs::the_development_switch_picks_the_legacy_route` |
| `SPACEPORT_ABOUT_CLASSIC` still asks for the classic overlay, in a development build only | `scene.rs::classic_for` | `tests/classic.rs::the_development_switch_still_asks_for_the_classic_overlay`, `tests/scene.rs::the_plain_panel_is_asked_for_by_a_variable_in_a_development_build` |
| The legacy five still paint their own stage and say the whole NFO over it | `scene.rs`, `demos.rs` | `tests/classic.rs::the_five_legacy_demos_still_draw_and_close`, `tests/scene.rs::the_scene_covers_the_credits_and_the_marquee_rides_its_top`, `the_mark_stands_in_the_room_the_credits_leave_it` |
| The legacy overlay still closes in one step | `keys.rs` | `tests/scene.rs::the_legacy_overlay_closes_in_one_step` |
| The legacy route's links, rows and build identity still work | `nfo.rs` | `tests/attribution.rs::ownership_rows_and_project_links_fit_the_about_box`, `tests.rs::about_box_shows_build_identity_and_opens_links` |
| The plain credits are a working fallback box: every row, the links, and both ways out, with no stage and no transport | `Route::Plain` → `scene::panel(..., plain)` | `tests/classic.rs::the_plain_route_is_the_credits_alone_and_still_works` |

**The fallback is now a path.** It was a seam only in the headless half (nothing
selected `Route::Plain`); the measured half built the route to it:

- `handoff::draw::frame` returns a typed `Result<_, Error>` (`handoff/error.rs`:
  `Error::Picture` when the picture is not the box it was drawn for, and
  `Error::Panicked`), and the worker wrapper `draw::rendered` runs the draw in
  `catch_unwind`, so a scene that panics becomes the same typed failure instead
  of unwinding through the executor.
- a failed frame stops the handoff (`Handoff::fail`: job slot and waiting request
  cleared, the stage picture retired), and the window's next display frame calls
  `fall_back_to_plain`: the song goes, the handoff shuts, `Route::Plain` shows
  the credits with every row, OK and Escape still work, and nothing is asked of
  the renderer again until the box opens anew.
- tests: `tests/fallback.rs` (the typed failure and a panicking draw through a
  `FrameView` injection both reach the plain document with all rows, OK closes
  it, Escape closes it, and a reopen tries the renderer again) and
  `handoff/tests/failure.rs` (the panic seam and the stopped handoff).

**The migration switch does not flip in this change.** The ordinary route was
already the 1.0 one before this branch, and per the PRD it is only *complete* once
the targets in §4 have been measured on a GUI machine. Nothing here removes
classic, and no default changed.

## 4 · Measurements: the M1 Max half

Every cell below that carries a number was measured on this machine by the
harness committed beside this file; a cell this run did not measure says
`not_run` and §4.4 says why.

### 4.1 Verified inputs

| Input | Value |
|---|---|
| Code measured | the merge commit this evidence is committed in — main's headless half with the measured half, harness and raw logs folded into the same change |
| Date | 2026-12-19 |
| Machine | Apple MacBookPro18,4, Apple M1 Max (10 CPU cores, 24-core GPU), 32 GiB |
| OS | macOS 26.7.1 (25G313), arm64, Darwin 25.6.0 |
| Display | BenQ RD320UA, 5120 × 2880, "looks like 2560 × 1440" @ 60 Hz, the only display, device scale 2× |
| Toolchain | rustc 1.100.0 (0ef1bc386 2026-11-09), cargo 1.100.0 |
| Build | `cargo test --release --locked -p spaceport-gpui --features integration-test`, release profile, development channel |
| Graphics backend | macOS Metal (GPUI's `gpui_platform_macos` Metal renderer; the only backend GPUI builds on macOS) |
| Session | The display was locked and asleep (`CGSSessionScreenIsLocked` true); the run held it awake with `caffeinate -u -t 3300` so the window's `CADisplayLink` paced frames. The window reported active (`is_window_active` true). |
| Raw logs | [`about-review-native-2x.log`](about-review-native-2x.log), [`about-review-headless.log`](about-review-headless.log) |

### 4.2 Method

**Native window (the real About box).** `crates/spaceport-gpui/src/smoke_about_measure.rs`,
launched by `tests/about_review.rs` in a private sandbox. It opens the box
through its own `open_about`; the stage asks for every picture through the
window's own `advance_about` on the window's `CADisplayLink` frames. The
`--sidebar-test` window skips the app's general `poll_on_frame` loop (which
reconnects daemons and polls terminals), so the fixture installs the same About
callback on each display frame — the production request/presentation path at the
platform's 60 Hz cadence with the box's own 30 fps throttle on top (a 33.3 ms
interval over 16.7 ms frames, so a 60 s leg asks for about 1,364–1,429 pictures).

```sh
export CARGO_TARGET_DIR=…/target
cargo test --release --locked -p spaceport-gpui --features integration-test --test about_review --no-run
caffeinate -u -t 3300 &
HERDR_ABOUT_MEASURE_SECONDS=60 cargo test --release --locked -p spaceport-gpui \
  --features integration-test --test about_review about_review_measurements -- --ignored --nocapture
```

Counters (`about::measure`, compiled only with `--features integration-test`,
idle until a run begins):

- **Asked / presented.** `asked` is a request `Handoff::want` took for a picture
  the stage did not already have; `presented` is a frame `Handoff::accept`
  installed on the stage. One job in flight, the newest request replaces the
  oldest waiting one.
- **Missed 33.3 ms deadline.** A request never presented before a newer one
  replaced it: `asked − presented` over the leg; a picture still in flight at the
  end is drained for up to 200 ms first.
- **Worker.** Wall time around `draw::rendered` on GPUI's background executor:
  scene pass (Vector or Pixel raster), edge/score chrome, resample and BGRA pass
  into the stage box; excludes the window's texture upload.
- **UI presentation.** Four `Instant` scopes on the UI thread — `advance`
  (`advance_about`), `finish` (filing a finished frame), `render` (stage view
  element build), `paint` (`paint_image`, including the upload for a new
  picture). The reported `ui_p95` is the sum of the four p95s, a conservative
  upper bound.
- **First art.** Wall time from `open_about` to the first stage paint carrying a
  picture (`measure::art_painted`, after `paint_image`). The NFO is checked on
  the first draw after the open (painted publisher text probe, stage picture
  absent) and the open is checked silent (`music_off` true, no song heard).
- **Resident memory.** `sysinfo` resident set for this process on a dedicated
  thread; incremental is the peak during the visible session minus the baseline
  with the same window open and About closed. Process-wide RSS — shared
  libraries and the Metal driver's allocations sit in both numbers.
- **Inactive.** Counters cleared; `asked`, `presented`, `worker` draws and view
  `notifies` must all be 0. `host_renders` is recorded, not a target: the
  fixture's 40-agent sidebar snapshot animates its working marks and redraws the
  host window (60 renders in the 2 s paused stretch), which is pre-existing host
  animation, not About work.

**Headless legs (1× device boxes and the raster comparison).** This Mac has one
display, at 2×, so a native 1× window was not available; the 1× legs run the same
worker and stage view in the release unit-test binary
(`crates/spaceport-gpui/src/about/handoff/tests/review.rs`):

```sh
cargo test --release --locked -p spaceport-gpui --bin spaceport \
  -- about::handoff::tests::review -- --ignored --nocapture --test-threads=1
```

- `worker_legs`: `draw::frame` at the exact 1× and 2× device box of 505 × 627
  (268 × 151 at 1×, 536 × 301 at 2×), 1,800 frames (60 s at 30 fps) per scene and
  treatment, scratch reused as the handoff reuses it.
- `cold_first_frames`: 30 fresh scratches at each scale.
- `viewport_sweep`: the seven viewports at 1× and 2×, device box, which raster
  the compact rule picks, 180 frames of the heaviest scene per treatment.
- `presentation_legs`: GPUI's headless test window at scale 1.0 and 2.0:
  `finish` and `window.draw` (stage element build + `paint_image`, no GPU upload).
- `raster_cost`: the same scene and instant on the full 1600 × 900 Vector raster
  and on the reduced 800 × 450 one, both resampled to the reference 2× stage box
  (536 × 301), 180 frames each — the supersampling reduction isolated from
  everything else.

### 4.3 Targets against the measurements

| Target (§06) | How measured | M1 Max 2× (native) | M1 Max 1× (headless worker; no native 1× window) | Lower-powered machine |
|---|---|---|---|---|
| First art ≤ 150 ms p95 over 30 opens, NFO shown without awaiting art | release build, 30 opens at 505 × 627 | **p95 83.81 ms**, p50 70.55, max 84.70; NFO without art 30/30; silent opens 30/30 — **meets** | not_run natively (no 1× display); worker cold first frame p95 4.702 ms at the 1× box (see §4.4) | not_run |
| p95 worker ≤ 22 ms | 60 s per style and scene | **worst 20.78 ms** at the reference box (536 × 301), **worst 19.55 ms** at the large box (932 × 524); all 40 legs under 22 — **meets** | worst p95 across the 20 1× legs 9.178 ms at 268 × 151, n = 1,800 each — **meets** | not_run |
| UI presentation ≤ 4 ms | same run, per frame, sum of four p95 scopes | worst 1.31 ms (reference), worst 2.48 ms (large) — **meets** | headless `finish` p95 ≤ 0.007 ms, `draw` p95 ≤ 0.034 ms at both scales (no GPU upload) | not_run |
| < 2 % missed 33.3 ms deadlines | same run, asked − presented | **0.0%** on all 40 legs (0 missed) — **meets** | not applicable (no display link; worker-only) | not_run |
| ≤ 48 MiB incremental CPU per visible session | peak RSS − baseline with About closed, large 2× stage | **13,136 KiB** (baseline 118,848, peak 131,984) — **meets** | not measured separately | not_run |
| No steady climb over 100 switches and 50 open/close cycles | RSS after each batch | 100 switches 132,752 KiB; 25 cycles 134,400 KiB = 50 cycles 134,400 KiB; final 132,208 KiB (13,360 over baseline); 346 textures dropped — **meets** | not measured | not_run |
| No recurring paint while paused, hidden, reduced or closed | asked / presented / worker / notifies, 2 s per state (1.5 s closed) | all four counters 0 in every state — **meets** (2 s stretches, not the PRD's 60 s; host window still draws for its own animated sidebar) | covered by headless tests (`tests/still.rs`, `tests/session.rs`) | not_run |
| No sound while hidden or closed | song state (`heard()`, consent) at zero volume | closed: silent; hidden: song stopped, consent kept, resumed at the frozen phase on show (`true`, scene 0.083 → 0.117 s) — **meets** (song state, not a device-active-stream counter) | covered by `tests/music.rs::hiding_the_window_stops_the_song_and_showing_resumes_it` | not_run |
| Terminal input still responsive while About is open | typing latency in a pane behind the box | **not_run** — the fixture opened no terminal and installed no input probe | not_run | not_run |
| Each supported graphics backend | repeat every row | Metal only (macOS); Linux/Windows backends **not_run** | not_run | not_run |

### 4.4 Numbers behind the table

**First art** (native 2×, 505 × 627, 30 opens):

| n | p50 | p95 | max | NFO shown without art | Silent opens |
|---:|---:|---:|---:|---:|---:|
| 30 | 70.55 ms | 83.81 ms | 84.70 ms | 30/30 | 30/30 |

**Motion, reference viewport 505 × 627** (stage 268x151 logical, 536x301 device at 2×; Vector draws the compact 800 × 450 raster, Pixel 480 × 270; 60 s per leg):

| Style | Scene | Asked | Missed | Worker p50 | Worker p95 | Worker max | Advance p95 | Finish p95 | Render p95 | Paint p95 | UI p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Vector | OuterTrack | 1,369 | 0.00% | 8.37 | 17.02 | 35.11 | 0.03 | 0.01 | 0.01 | 0.57 | 0.61 |
| Vector | LastExit | 1,375 | 0.00% | 8.50 | 18.37 | 34.21 | 0.03 | 0.01 | 0.01 | 0.58 | 0.62 |
| Vector | ChromeRelay | 1,365 | 0.00% | 9.16 | 18.19 | 30.02 | 0.03 | 0.01 | 0.01 | 0.67 | 0.72 |
| Vector | BadSector | 1,378 | 0.00% | 6.39 | 16.13 | 29.40 | 0.04 | 0.01 | 0.01 | 0.80 | 0.85 |
| Vector | SeaOfRam | 1,377 | 0.00% | 8.76 | 18.63 | 33.67 | 0.04 | 0.01 | 0.01 | 0.80 | 0.86 |
| Vector | BurnRate | 1,375 | 0.00% | 6.59 | 16.94 | 30.22 | 0.04 | 0.01 | 0.01 | 0.97 | 1.03 |
| Vector | LiquidSignal | 1,371 | 0.00% | 11.03 | 20.75 | 35.70 | 0.03 | 0.01 | 0.01 | 0.61 | 0.65 |
| Vector | SpriteRider | 1,386 | 0.00% | 8.37 | 18.50 | 35.30 | 0.03 | 0.01 | 0.01 | 0.95 | 1.00 |
| Vector | DeepPacket | 1,375 | 0.00% | 10.25 | 19.99 | 33.72 | 0.03 | 0.01 | 0.01 | 0.80 | 0.85 |
| Vector | BounceTest | 1,386 | 0.00% | 8.64 | 19.74 | 36.41 | 0.03 | 0.01 | 0.01 | 0.68 | 0.73 |
| Pixel | OuterTrack | 1,381 | 0.00% | 5.09 | 15.53 | 34.23 | 0.04 | 0.01 | 0.01 | 1.00 | 1.05 |
| Pixel | LastExit | 1,386 | 0.00% | 4.30 | 15.09 | 27.21 | 0.04 | 0.01 | 0.01 | 1.25 | 1.31 |
| Pixel | ChromeRelay | 1,373 | 0.00% | 11.41 | 20.78 | 51.52 | 0.03 | 0.01 | 0.01 | 0.31 | 0.35 |
| Pixel | BadSector | 1,387 | 0.00% | 3.86 | 13.45 | 32.59 | 0.04 | 0.01 | 0.01 | 1.05 | 1.11 |
| Pixel | SeaOfRam | 1,368 | 0.00% | 6.05 | 15.79 | 29.95 | 0.04 | 0.01 | 0.01 | 0.80 | 0.86 |
| Pixel | BurnRate | 1,374 | 0.00% | 5.42 | 16.47 | 35.33 | 0.06 | 0.01 | 0.01 | 0.83 | 0.91 |
| Pixel | LiquidSignal | 1,380 | 0.00% | 4.69 | 14.57 | 29.58 | 0.04 | 0.01 | 0.01 | 0.89 | 0.95 |
| Pixel | SpriteRider | 1,367 | 0.00% | 3.30 | 12.64 | 29.98 | 0.03 | 0.01 | 0.01 | 0.86 | 0.91 |
| Pixel | DeepPacket | 1,378 | 0.00% | 9.17 | 18.64 | 35.84 | 0.04 | 0.01 | 0.01 | 0.68 | 0.74 |
| Pixel | BounceTest | 1,386 | 0.00% | 5.15 | 13.38 | 22.01 | 0.04 | 0.01 | 0.01 | 1.01 | 1.08 |

**Motion, large viewport 1600 × 1000** (stage 466x262 logical, 932x524 device at 2×; Vector draws the full 1600 × 900 raster, Pixel 480 × 270; 60 s per leg):

| Style | Scene | Asked | Missed | Worker p50 | Worker p95 | Worker max | Advance p95 | Finish p95 | Render p95 | Paint p95 | UI p95 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Vector | OuterTrack | 1,409 | 0.00% | 12.93 | 16.51 | 29.35 | 0.02 | 0.01 | 0.01 | 0.53 | 0.56 |
| Vector | LastExit | 1,397 | 0.00% | 13.28 | 15.83 | 20.98 | 0.02 | 0.01 | 0.01 | 0.50 | 0.53 |
| Vector | ChromeRelay | 1,402 | 0.00% | 12.33 | 17.28 | 30.69 | 0.02 | 0.01 | 0.01 | 0.54 | 0.57 |
| Vector | BadSector | 1,374 | 0.00% | 12.27 | 19.55 | 36.06 | 0.03 | 0.01 | 0.01 | 0.65 | 0.68 |
| Vector | SeaOfRam | 1,391 | 0.00% | 12.63 | 17.79 | 36.78 | 0.02 | 0.01 | 0.01 | 0.57 | 0.60 |
| Vector | BurnRate | 1,373 | 0.00% | 11.66 | 19.28 | 60.85 | 0.03 | 0.01 | 0.01 | 0.61 | 0.65 |
| Vector | LiquidSignal | 1,410 | 0.00% | 13.31 | 15.26 | 55.21 | 0.02 | 0.01 | 0.01 | 0.45 | 0.47 |
| Vector | SpriteRider | 1,389 | 0.00% | 12.37 | 17.24 | 28.76 | 0.02 | 0.01 | 0.01 | 0.55 | 0.58 |
| Vector | DeepPacket | 1,405 | 0.00% | 12.97 | 15.81 | 51.41 | 0.02 | 0.01 | 0.01 | 0.49 | 0.52 |
| Vector | BounceTest | 1,407 | 0.00% | 12.94 | 15.90 | 26.44 | 0.02 | 0.01 | 0.01 | 0.51 | 0.54 |
| Pixel | OuterTrack | 1,375 | 0.00% | 8.56 | 17.41 | 38.65 | 0.04 | 0.01 | 0.01 | 1.96 | 2.01 |
| Pixel | LastExit | 1,379 | 0.00% | 6.71 | 15.52 | 31.42 | 0.04 | 0.01 | 0.01 | 2.20 | 2.26 |
| Pixel | ChromeRelay | 1,390 | 0.00% | 12.15 | 17.45 | 29.00 | 0.02 | 0.01 | 0.01 | 0.52 | 0.56 |
| Pixel | BadSector | 1,382 | 0.00% | 6.71 | 14.58 | 29.40 | 0.04 | 0.01 | 0.01 | 1.99 | 2.04 |
| Pixel | SeaOfRam | 1,383 | 0.00% | 9.05 | 17.65 | 31.87 | 0.04 | 0.01 | 0.01 | 1.74 | 1.79 |
| Pixel | BurnRate | 1,383 | 0.00% | 8.46 | 17.86 | 31.35 | 0.04 | 0.01 | 0.01 | 1.61 | 1.66 |
| Pixel | LiquidSignal | 1,378 | 0.00% | 7.88 | 17.70 | 29.01 | 0.04 | 0.01 | 0.01 | 2.08 | 2.14 |
| Pixel | SpriteRider | 1,371 | 0.00% | 4.58 | 13.62 | 25.33 | 0.03 | 0.01 | 0.01 | 2.01 | 2.05 |
| Pixel | DeepPacket | 1,364 | 0.00% | 10.56 | 17.36 | 32.59 | 0.03 | 0.01 | 0.01 | 0.83 | 0.87 |
| Pixel | BounceTest | 1,374 | 0.00% | 6.74 | 14.21 | 37.01 | 0.04 | 0.01 | 0.01 | 2.42 | 2.48 |

**Isolated raster cost** (Vector, same 536 × 301 destination, 180 frames each):

| Scene | Full 1600 × 900 p50 | Full p95 | Reduced 800 × 450 p50 | Reduced p95 |
|---|---:|---:|---:|---:|
| OuterTrack | 7.452 | 7.768 | 3.709 | 3.891 |
| LastExit | 9.365 | 9.776 | 4.145 | 4.290 |
| ChromeRelay | 6.024 | 8.571 | 3.509 | 3.620 |
| BadSector | 4.449 | 4.627 | 2.317 | 2.451 |
| SeaOfRam | 5.946 | 6.159 | 3.403 | 3.514 |
| BurnRate | 4.576 | 4.837 | 2.443 | 3.611 |
| LiquidSignal | 9.970 | 11.005 | 4.889 | 4.990 |
| SpriteRider | 6.059 | 6.332 | 2.921 | 2.971 |
| DeepPacket | 8.604 | 8.839 | 4.073 | 4.291 |
| BounceTest | 7.772 | 9.478 | 4.018 | 4.185 |

The reduced raster costs about half the full one at the same box (p50 3.5–4.1 ms
against 6.0–9.4 ms across the ten scenes; p95 ratios similar).

**Memory** (native 2×, large stage 932 × 524):

| Reading | KiB |
|---|---:|
| Baseline (window open, About closed) | 118,848 |
| Visible session peak | 131,984 |
| **Incremental (peak − baseline)** | **13,136** |
| After 100 switches | 132,752 |
| After 25 open/close cycles | 134,400 |
| After 50 open/close cycles | 134,400 |
| Final (0.5 s after the cycles) | 132,208 |
| Final incremental over baseline | 13,360 |
| Textures dropped by the window | 346 |

**Inactive states** (native 2×, counters cleared per stretch):

| State | Asked | Presented | Worker draws | Root notifies | Host renders | Sound / state |
|---|---:|---:|---:|---:|---:|---|
| Paused (2 s) | 0 | 0 | 0 | 0 | 60 | not asked |
| Reduced motion (2 s) | 0 | 0 | 0 | 0 | 0 | not asked |
| Closed (1.5 s) | 0 | 0 | 0 | 0 | 0 | silent `true` |
| Hidden (2 s) | 0 | 0 | 0 | 0 | 0 | stopped `true`, consent kept `true`, hidden `true`, active `false` |

A still repaints on a direct change: while paused a treatment change and a
resize each drew one picture; under reduced motion a treatment change drew one.
On show the hidden box resumed its song (`resumed=true`, frozen
scene 0.083 s → shown 0.117 s).

**Headless 1× worker legs** (505 × 627 → 268 × 151 device, compact 800 × 450
Vector raster, 1,800 frames per scene and style):

| Scene | Style | Raster | n | p50 | p95 | max |
|---|---|---|---:|---:|---:|---:|
| OuterTrack | Vector | 800x450 | 1800 | 2.580 | 2.800 | 18.271 |
| LastExit | Vector | 800x450 | 1800 | 3.011 | 3.461 | 28.975 |
| ChromeRelay | Vector | 800x450 | 1800 | 2.507 | 4.835 | 131.533 |
| BadSector | Vector | 800x450 | 1800 | 1.255 | 2.512 | 5.929 |
| SeaOfRam | Vector | 800x450 | 1800 | 2.286 | 2.566 | 112.712 |
| BurnRate | Vector | 800x450 | 1800 | 1.406 | 1.520 | 5.599 |
| LiquidSignal | Vector | 800x450 | 1800 | 3.964 | 5.548 | 77.753 |
| SpriteRider | Vector | 800x450 | 1800 | 1.891 | 3.027 | 139.757 |
| DeepPacket | Vector | 800x450 | 1800 | 3.003 | 9.178 | 91.960 |
| BounceTest | Vector | 800x450 | 1800 | 2.932 | 4.345 | 28.011 |
| OuterTrack | Pixel | 480x270 | 1800 | 1.489 | 2.492 | 21.794 |
| LastExit | Pixel | 480x270 | 1800 | 0.897 | 1.079 | 4.264 |
| ChromeRelay | Pixel | 480x270 | 1800 | 6.505 | 8.946 | 55.912 |
| BadSector | Pixel | 480x270 | 1800 | 0.768 | 0.961 | 3.392 |
| SeaOfRam | Pixel | 480x270 | 1800 | 1.949 | 2.302 | 9.349 |
| BurnRate | Pixel | 480x270 | 1800 | 1.818 | 2.449 | 29.920 |
| LiquidSignal | Pixel | 480x270 | 1800 | 1.195 | 1.293 | 4.327 |
| SpriteRider | Pixel | 480x270 | 1800 | 0.891 | 1.007 | 3.336 |
| DeepPacket | Pixel | 480x270 | 1800 | 3.580 | 4.802 | 42.696 |
| BounceTest | Pixel | 480x270 | 1800 | 0.923 | 1.082 | 5.795 |

**Cold first frames** (30 opens, fresh scratch, worker only):

| Scale | Viewport | Device | Raster | n | p50 | p95 | max |
|---|---|---|---|---:|---:|---:|---:|
| 1x | 505x627 | 268x151 | 800x450 | 30 | 3.136 | 4.702 | 7.452 |
| 2x | 505x627 | 536x301 | 800x450 | 30 | 3.782 | 5.180 | 13.369 |

**Headless presentation** (GPUI test window, no GPU upload):

| Scale | Device | n | Finish p50 | Finish p95 | Draw p50 | Draw p95 |
|---|---|---:|---:|---:|---:|---:|
| 1x | 268x151 | 120 | 0.002 | 0.007 | 0.011 | 0.031 |
| 2x | 536x301 | 120 | 0.002 | 0.007 | 0.013 | 0.034 |

**Viewport sweep** (180 frames, heaviest scene per treatment):

| Scale | Viewport | Device | Raster | Style | Scene | p50 | p95 |
|---|---|---|---|---|---|---:|---:|
| 1x | 320x580 | 213x120 | 800x450 | Vector | LiquidSignal | 3.716 | 3.877 |
| 1x | 320x580 | 213x120 | 480x270 | Pixel | OuterTrack | 1.404 | 1.494 |
| 2x | 320x580 | 427x240 | 800x450 | Vector | LiquidSignal | 4.291 | 4.494 |
| 2x | 320x580 | 427x240 | 480x270 | Pixel | OuterTrack | 1.710 | 1.857 |
| 1x | 360x600 | 220x124 | 800x450 | Vector | LiquidSignal | 3.717 | 3.892 |
| 1x | 360x600 | 220x124 | 480x270 | Pixel | OuterTrack | 1.380 | 1.423 |
| 2x | 360x600 | 440x247 | 800x450 | Vector | LiquidSignal | 4.349 | 4.526 |
| 2x | 360x600 | 440x247 | 480x270 | Pixel | OuterTrack | 1.736 | 1.928 |
| 1x | 375x800 | 337x190 | 800x450 | Vector | LiquidSignal | 4.035 | 5.249 |
| 1x | 375x800 | 337x190 | 480x270 | Pixel | OuterTrack | 1.598 | 2.215 |
| 2x | 375x800 | 674x379 | 800x450 | Vector | LiquidSignal | 5.543 | 5.813 |
| 2x | 375x800 | 674x379 | 480x270 | Pixel | OuterTrack | 2.346 | 2.440 |
| 1x | 505x627 | 268x151 | 800x450 | Vector | LiquidSignal | 3.788 | 3.936 |
| 1x | 505x627 | 268x151 | 480x270 | Pixel | OuterTrack | 1.446 | 1.500 |
| 2x | 505x627 | 536x301 | 800x450 | Vector | LiquidSignal | 4.649 | 4.808 |
| 2x | 505x627 | 536x301 | 480x270 | Pixel | OuterTrack | 1.966 | 2.012 |
| 1x | 800x600 | 220x124 | 800x450 | Vector | LiquidSignal | 3.790 | 3.927 |
| 1x | 800x600 | 220x124 | 480x270 | Pixel | OuterTrack | 1.416 | 1.547 |
| 2x | 800x600 | 440x247 | 800x450 | Vector | LiquidSignal | 4.436 | 4.607 |
| 2x | 800x600 | 440x247 | 480x270 | Pixel | OuterTrack | 1.793 | 1.918 |
| 1x | 1024x768 | 466x262 | 800x450 | Vector | LiquidSignal | 4.563 | 4.840 |
| 1x | 1024x768 | 466x262 | 480x270 | Pixel | OuterTrack | 1.827 | 1.930 |
| 2x | 1024x768 | 932x524 | 1600x900 | Vector | LiquidSignal | 12.356 | 15.157 |
| 2x | 1024x768 | 932x524 | 480x270 | Pixel | OuterTrack | 3.404 | 3.491 |
| 1x | 1600x1000 | 466x262 | 800x450 | Vector | LiquidSignal | 4.513 | 4.622 |
| 1x | 1600x1000 | 466x262 | 480x270 | Pixel | OuterTrack | 1.851 | 1.952 |
| 2x | 1600x1000 | 932x524 | 1600x900 | Vector | LiquidSignal | 12.393 | 12.996 |
| 2x | 1600x1000 | 932x524 | 480x270 | Pixel | OuterTrack | 3.412 | 3.457 |

### 4.5 Exceptions and measurements not taken

| Item | Status | Reason and what was measured instead |
|---|---|---|
| Lower-powered supported machine | **not_run** | No second machine was available; only the M1 Max above. Still to take. |
| Second graphics backend | **not_run** | macOS builds GPUI with Metal only; Linux/Windows backends not run. |
| Native 1× window | **not_run** | One 2× display; changing the operator's display scaling is not acceptable. 1× legs measured through the same worker at exact 1× boxes and GPUI's headless window (no GPU upload) — labelled above, not dressed as native. |
| Native GPU texture upload at 1× | **not_run** | Same reason; upload is inside the native 2× `paint` scope only. |
| Terminal input latency while About is open | **not_run** | No terminal in the fixture, no input probe; still to take. |
| Native captures of the seven viewports | **not_run** | The session was locked; the layout matrix stays headless (§2). |
| Display-link pacing of the real `poll_on_frame` | **partly** | `--sidebar-test` windows skip `poll_on_frame`; the fixture installed the identical `advance_about` callback on the platform's 60 Hz frames. Panel vsync latency is not isolated. |
| Inactive stretches | 2 s (1.5 s closed), not 60 s | The same counters over a shorter run; host window still draws for its animated sidebar, no About work. |
| Sound hidden/closed | song state, zero volume | Device opened at volume 0 so the machine stayed quiet; device-active-stream counter not instrumented. |
| UI presentation | sum of per-scope p95s | Conservative upper bound; all well under 4 ms. |

## 5 · Fix-ups this review produced

1. **Reduced motion is a composed still on the 1.0 route.** The PRD says "Reduced
   motion starts at a composed still" and "If reduced motion turns on during
   playback, freeze the image … leave music at the user's chosen state" (§01
   state transitions); the ordinary route honoured QA slow animations but not the
   host's reduced-motion setting — `advance_about` advanced the scene clock from
   `motion::now()` whatever the setting said. Now `AboutSession` carries the
   host's `reduced` flag (`still()` = the reader's pause or the host's setting),
   `open` reads it once an open, `advance_about` reads it every frame (so turning
   it on mid-playback needs no second path), the scene clock holds while it is
   set, and `asks_for_picture` is the one rule that decides whether the stage asks
   for a frame — a still asks only when its look or its box moved, so a score
   playing under a still no longer repaints it once a frame. Resuming after the
   setting goes off continues from the frame it held, with no jump, and a song
   keeps running at the reader's level throughout. Tests:
   `tests/session.rs::reduced_motion_opens_on_a_composed_still_and_leaves_the_song_alone`,
   `reduced_motion_freezes_mid_playback_and_resumes_from_the_frame_it_held`,
   `a_still_asks_for_a_picture_only_when_its_look_or_box_moves`, and
   `tests/layout.rs::the_stage_holds_a_composed_still_under_reduced_motion_at_every_viewport`.
   The still is a state of its own (`reduced`) rather than the reader's `paused`
   flag, so the transport's Pause control keeps saying what the reader set and
   turning the host's setting off resumes the picture; a box under reduced motion
   therefore reports `paused == false` while it is a still.
   The window's per-frame read is one line in `window.rs::advance_about`. The
   fixture window does not install `poll_on_frame` (`window/construct.rs`), so
   `about/tests/still.rs` drives `advance_about` directly with a posed
   `about_since`: reduced motion holds the picture and notifies nothing, a
   treatment or size change still draws one picture, and a paused box with its
   song playing paints nothing. The native `reduced` and `paused` legs of §4.4
   repeat the same check in the real window.

2. **The stage never started on its own.** `advance_about` fell back to
   `since = now` when `about_since` was `None` and returned before setting it, so
   the first display frame of an open left `about_since` unset and no picture was
   ever asked for. The first frame now only starts the interval
   (`about_since = Some(now)` and return), and the next frame a whole interval
   later asks for first art. Regression test:
   `tests/still.rs::the_stage_starts_on_the_first_display_frames_after_an_open`;
   the native first-art leg (§4.4) proves it in the real window.
3. **A hidden window kept playing About's music.** `about_visibility` hid the box
   and froze its clocks but the stream kept sounding, and `follow_about_music`
   kept asking while hidden. Hiding now stops the song (keeping the reader's
   consent), `follow_about_music` does nothing while hidden, and showing asks for
   it again at the frozen phase. Tests:
   `tests/music.rs::hiding_the_window_stops_the_song_and_showing_resumes_it` and
   the native `hidden` leg (§4.4: stopped, consent kept, resumed).
4. **A paused box with its song playing repainted every frame** (the window's
   notify ran on every tick). Covered by main's `asks_for_picture` rule above,
   and now also by the native `paused` leg: 0 asked, 0 presented, 0 notifies over
   2 s while the song's clock runs.
5. **The compact-stage supersampling reduction and the failure fallback** (§6):
   see that section.

## 6 · Degradation order: supersampling reduced, failure caught, thinning open

The PRD's degradation rule (§06): "First reduce supersampling on compact
displays, then reduce interior strokes symmetrically", keeping outline, identity,
controls, score timing and content; "If rendering fails, use the plain document."

**Supersampling reduction — implemented.** The Vector raster is 1600 × 900 (two
samples a logical unit) and the reduced raster is 800 × 450 (one sample a unit).
`render/vector.rs` now reads the scale from the surface width
(`surface.width() / 800`), so the ten scenes draw on either surface, and
`handoff/draw.rs::raster(style, destination)` keeps the full raster on a stage
whose device box is at least 800 px wide and drops to the reduced raster below
(`COMPACT_WIDTH = 800`). Pixel is 480 × 270 whole pixels and is unchanged.

- Rule at each viewport: every 1× stage is compact (the panel caps the stage at
  466 units, so 1× boxes are 213–466 px wide); at 2× the reference box
  (536 × 301) is compact and 1024 × 768 (932 × 524) and the large Retina window
  keep the full raster. Pinned in
  `handoff/tests/degrade.rs::the_compact_rule_follows_the_device_box` and
  `a_large_retina_stage_keeps_the_full_supersampled_raster`.
- The full raster is byte-pinned: all ten Vector scenes at t = 1.25 s have a
  digest in `the_full_raster_draws_today_bytes`; any change to the full path
  fails it.
- The reduced drawing is the same scene: against the full raster at one
  400 × 225 box it differs by a mean of 2.6–9.3 levels a channel (2.6 Bad Sector
  … 9.3 Liquid Signal), its ink coverage is 0.98–1.15× the full drawing's, it
  keeps the edge-scale marks and the score strips, moves the strips with the
  beat, keeps the lettering, and all ten scenes draw distinct reduced pictures
  (`a_compact_stage_keeps_the_drawing_its_chrome_and_its_identity`). The
  reduced raster's primitives are pinned at 800 × 450 in `render/tests/reduced.rs`.
- What it yields at the reference 2× box: the same scene at the same 536 × 301
  destination costs about half the worker time on the reduced raster — p50
  3.5–4.1 ms against 6.0–9.4 ms on the full one, p95 3.6–4.4 against 7.8–9.8 ms
  across the ten scenes (`raster_cost`, §4.4) — and the 40 native legs stay
  under the 22 ms worker target on both rasters.

**Render failure — implemented.** `handoff::draw::frame` returns a typed
`Result` (`handoff/error.rs`), the worker wrapper catches a scene's panic into
the same failure, a failed frame stops the handoff, and the window falls back to
`Route::Plain` with every row and OK/Escape still working until a reopen
(§3 tests).

**Symmetric interior thinning — still an exception, by ruling.** Not implemented.
The PRD gives the step one sentence and the Dev Kit has no reference for it;
choosing which strokes of each of ten scenes are "interior" and how pairs thin
is a visual-design decision that needs an addendum to #1363 rather than a review
slice. Recorded for that addendum with what the first step alone yielded above.

## 7 · What is left for slice 6

- A supported lower-powered machine, a second graphics backend (Linux/Windows)
  and a native 1× window with the GPU upload path (§4.5).
- Terminal input latency while About is open, and the native captures of the
  seven viewports (§4.5).
- The stage's size at 505 × 627 (§2 exception 1), which needs an addendum to
  #1363 before the design is retuned.
- Symmetric interior thinning (§6), which needs the same addendum.
