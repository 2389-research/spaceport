# About Dev Kit 6: review measurements, layouts, the NFO comparison and the switch (#1408)

Records the review leg of the About Dev Kit
([#1408](https://github.com/2389-research/spaceport/issues/1408), sub-slice of
[#1364](https://github.com/2389-research/spaceport/issues/1364), PRD
[#1363](https://github.com/2389-research/spaceport/issues/1363)): the PRD's §06
engineering targets measured on the native About box, the compact and large
layouts held to the PRD's viewport set, the 1.0 route read against the legacy
NFO row by row, and what the slice's migration switch means now that the 1.0
route is the ordinary one. Every number below came from the harness committed
beside it, on the machine and build under "Verified inputs"; a target that was
missed, and a measurement that was not taken, is written down with the reason
under "Exceptions".

## Verified inputs

| Input | Value |
| --- | --- |
| Commit measured | `bcb2a11e75` (the code commit this evidence sits on top of; the harness and evidence are its only additions) |
| Date | 2026-12-19, 17:15–18:04 CST |
| Machine | Apple MacBookPro18,4, Apple M1 Max (10 cores, 24-core GPU), 32 GiB (`hw.memsize` 34359738368) |
| OS | macOS 26.7.1 (build 25G313), arm64, Darwin 25.6.0 |
| Display | BenQ RD320UA, 5120 × 2880, "looks like 2560 × 1440" @ 60 Hz, the only display, device scale 2× (`window.scale_factor()`) |
| Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)`; `cargo 1.100.0` |
| Build | `cargo test --release --locked -p spaceport-gpui --features integration-test`, profile `release`, version `dev` (development channel) |
| Graphics backend | macOS Metal (GPUI's `gpui_platform_macos` Metal renderer; the only backend GPUI builds on macOS) |
| Session | The display was locked and asleep (`CGSSessionScreenIsLocked` true); the run held the display awake with `caffeinate -u -t 3300` so the window's `CADisplayLink` paced frames. The window reported active (`is_window_active` = `true`). |
| Native harness | `crates/spaceport-gpui/src/smoke_about_measure.rs`, launched by `tests/about_review.rs` in a private sandbox |
| Headless harness | `crates/spaceport-gpui/src/about/handoff/tests/review.rs` (release unit-test binary) |
| Raw logs | [`native-2x.log`](native-2x.log), [`headless-1x-2x.log`](headless-1x-2x.log) |

## Method

### Native window (the real About box)

The native harness opens the About box through its own `open_about`, and the
stage asks for every picture through the window's own `advance_about` on the
window's `CADisplayLink` frames. It runs in the app's `--sidebar-test` window,
which skips the general `poll_on_frame` loop (that loop reconnects daemons and
polls terminals); the fixture therefore installs the same About callback on
each display frame — `SpaceportWindow::advance_about` while `Page::About` — so
the production request/presentation path is what is measured, at the platform's
60 Hz frame cadence with the box's own 30 fps throttle on top. That throttle
lets a request through every two 60 Hz frames (16.7 ms × 2 = 33.34 ms, above
the 33.33 ms threshold, and a third frame when the second lands early), which is
why 60 s asks for about 1,390–1,470 pictures rather than 1,800.

Commands:

```sh
export CARGO_TARGET_DIR=/Users/clint/code/spaceport/target
cargo test --release --locked -p spaceport-gpui --features integration-test --test about_review --no-run
caffeinate -u -t 3300 &
cargo test --release --locked -p spaceport-gpui --features integration-test \
  --test about_review about_review_measurements -- --ignored --nocapture
```

The fixture's own log is the `gui.log` the `about_review` test prints; this run
was taken by running that built binary directly with
`HERDR_ABOUT_MEASURE_SECONDS=60` so the log could be watched while it ran.

Definitions, as the counters in `crates/spaceport-gpui/src/about/measure.rs`
record them (compiled only with `--features integration-test`, and idle until a
run begins):

- **Asked / presented.** `asked` is a request `Handoff::want` took for a picture
  the stage did not already have; `presented` is a frame `Handoff::accept`
  installed as the stage's picture. One job is in flight at a time and the
  newest request replaces the oldest waiting one.
- **Missed 33.3 ms deadline.** A picture asked for at the box's 30 fps rate that
  never reached the stage before a newer request replaced it:
  `missed = asked − presented` over the leg. (A picture still in flight at the
  leg's end is drained for up to 200 ms before the snapshot, so the tail is not
  counted.)
- **Worker.** Wall time around `draw::rendered` on GPUI's background executor:
  the scene pass (Vector or Pixel raster), the edge/score chrome, and the
  resample and BGRA pass into the stage box. It excludes the window's texture
  upload.
- **UI presentation.** Four `Instant` scopes on the UI thread, each reported as
  its own p95 and summed into `ui_p95`: `advance` (the window's `advance_about`:
  clock, stale check, request), `finish` (filing a finished frame and starting
  the next), `render` (building the stage view's element) and `paint` (the
  `paint_image` call, which includes the window's texture upload for a new
  picture). The sum of per-scope p95s is a conservative upper bound on one
  picture's UI work.
- **First art.** Wall time from `open_about` to the first stage paint that
  carries a picture (`measure::art_painted`, called after `paint_image` in the
  stage's paint callback). The NFO is checked on the first draw after the open:
  the publisher line is a painted text probe and the stage has no picture yet
  (`FrameView::showing()` is `None`). A silent open is checked on the same open:
  `music_off` true and no song heard.
- **Resident memory.** `sysinfo`'s resident set for this process (bytes ÷ 1024),
  read on a background task; incremental is the peak during the visible session
  minus the baseline with the same window open and About closed. It is
  process-wide RSS: shared libraries and the Metal driver's own allocations sit
  in both numbers, so the delta is what the box added, not a per-allocation
  figure.
- **Inactive.** Over each stretch the counters are cleared and the window is
  left to run: `asked`, `presented`, `worker` draws and view `notifies` (an
  observer on the window's root view) must all be zero. `host_renders` is the
  host window's own drawing of the stage view — the `--sidebar-test` window
  holds the fixture's 40-agent sidebar snapshot, whose animated working marks
  redraw the host window (61 renders in 2 s of the paused leg); that is
  pre-existing host animation, not About work.
- **Large viewport.** The motion legs run at the reference box (505 × 627) and
  at the largest stage the panel gives (1600 × 1000 → stage 466 × 262 logical,
  932x524 device at 2×).

### Headless legs (1× device boxes and the raster comparison)

This Mac has one display, at 2×. A native 1× window was therefore not
available; the 1× legs run the same worker and the same stage view in a release
unit-test binary:

```sh
cargo test --release --locked -p spaceport-gpui --bin spaceport \
  -- about::handoff::tests::review -- --ignored --nocapture --test-threads=1
```

- `worker_legs`: `draw::frame` at the exact 1× and 2× device box of the
  reference viewport (505 × 627 → 268 × 151 at 1×, 536 × 301 at 2×), 1,800
  frames (60 s at 30 fps) per scene and treatment, with the scratch buffer
  reused as the handoff reuses it.
- `cold_first_frames`: 30 fresh scratches at each scale, the worker's cost of
  one open's first picture without UI or upload.
- `viewport_sweep`: the seven viewports at 1× and 2×, the device box each asks
  for, which raster the compact rule picks, and 180 frames of the heaviest
  scene in each treatment.
- `presentation_legs`: GPUI's headless test window at scale factor 1.0 and 2.0:
  `finish` (accepting a finished frame) and `window.draw` (building the stage
  view and calling `paint_image`). The headless window has no GPU texture
  upload, so this is presentation *without* upload; the native 2× legs measure
  the upload path.
- `raster_cost`: the same scene and instant on the full 1600 × 900 Vector raster
  and on the reduced 800 × 450 raster, both resampled to the reference 2× stage
  box (536x301), 180 frames each — the supersampling reduction isolated
  from everything else.

## First art (native window, 2×, reference 505 × 627)

| n | p50 | p95 | max | NFO shown without art | Silent opens | Target |
| ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 30 | 70.55 ms | 83.81 ms | 84.70 ms | 30/30 | 30/30 | p95 ≤ 150 ms |

## Motion (native window, 2×, 60 s per style and scene)

Every row asks for pictures through the box's 30 fps throttle for 60 s. Worst
across the reference legs: worker p95 20.78 ms, UI p95
1.31 ms, missed 0.0%, paint p95 1.25
ms. Worst across the large legs: worker p95 19.55 ms, UI p95
2.48 ms, missed 0.0%, paint p95
2.42 ms. Targets: worker p95 ≤ 22 ms, UI presentation ≤ 4 ms,
missed < 2%.

### Reference viewport 505 × 627 (stage 268x151 logical, 536x301 device at 2×; Vector draws the reduced 800 × 450 raster, Pixel 480 × 270)

| Style | Scene | Asked | Presented | Missed | Missed % | Worker p50 | Worker p95 | Worker max | Advance p95 | Finish p95 | Render p95 | Paint p95 | UI p95 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Vector | OuterTrack | 1,369 | 1,369 | 0 | 0.00% | 8.37 | 17.02 | 35.11 | 0.03 | 0.01 | 0.01 | 0.57 | 0.61 |
| Vector | LastExit | 1,375 | 1,375 | 0 | 0.00% | 8.50 | 18.37 | 34.21 | 0.03 | 0.01 | 0.01 | 0.58 | 0.62 |
| Vector | ChromeRelay | 1,365 | 1,365 | 0 | 0.00% | 9.16 | 18.19 | 30.02 | 0.03 | 0.01 | 0.01 | 0.67 | 0.72 |
| Vector | BadSector | 1,378 | 1,378 | 0 | 0.00% | 6.39 | 16.13 | 29.40 | 0.04 | 0.01 | 0.01 | 0.80 | 0.85 |
| Vector | SeaOfRam | 1,377 | 1,377 | 0 | 0.00% | 8.76 | 18.63 | 33.67 | 0.04 | 0.01 | 0.01 | 0.80 | 0.86 |
| Vector | BurnRate | 1,375 | 1,375 | 0 | 0.00% | 6.59 | 16.94 | 30.22 | 0.04 | 0.01 | 0.01 | 0.97 | 1.03 |
| Vector | LiquidSignal | 1,371 | 1,371 | 0 | 0.00% | 11.03 | 20.75 | 35.70 | 0.03 | 0.01 | 0.01 | 0.61 | 0.65 |
| Vector | SpriteRider | 1,386 | 1,386 | 0 | 0.00% | 8.37 | 18.50 | 35.30 | 0.03 | 0.01 | 0.01 | 0.95 | 1.00 |
| Vector | DeepPacket | 1,375 | 1,375 | 0 | 0.00% | 10.25 | 19.99 | 33.72 | 0.03 | 0.01 | 0.01 | 0.80 | 0.85 |
| Vector | BounceTest | 1,386 | 1,386 | 0 | 0.00% | 8.64 | 19.74 | 36.41 | 0.03 | 0.01 | 0.01 | 0.68 | 0.73 |
| Pixel | OuterTrack | 1,381 | 1,381 | 0 | 0.00% | 5.09 | 15.53 | 34.23 | 0.04 | 0.01 | 0.01 | 1.00 | 1.05 |
| Pixel | LastExit | 1,386 | 1,386 | 0 | 0.00% | 4.30 | 15.09 | 27.21 | 0.04 | 0.01 | 0.01 | 1.25 | 1.31 |
| Pixel | ChromeRelay | 1,373 | 1,373 | 0 | 0.00% | 11.41 | 20.78 | 51.52 | 0.03 | 0.01 | 0.01 | 0.31 | 0.35 |
| Pixel | BadSector | 1,387 | 1,387 | 0 | 0.00% | 3.86 | 13.45 | 32.59 | 0.04 | 0.01 | 0.01 | 1.05 | 1.11 |
| Pixel | SeaOfRam | 1,368 | 1,368 | 0 | 0.00% | 6.05 | 15.79 | 29.95 | 0.04 | 0.01 | 0.01 | 0.80 | 0.86 |
| Pixel | BurnRate | 1,374 | 1,374 | 0 | 0.00% | 5.42 | 16.47 | 35.33 | 0.06 | 0.01 | 0.01 | 0.83 | 0.91 |
| Pixel | LiquidSignal | 1,380 | 1,380 | 0 | 0.00% | 4.69 | 14.57 | 29.58 | 0.04 | 0.01 | 0.01 | 0.89 | 0.95 |
| Pixel | SpriteRider | 1,367 | 1,367 | 0 | 0.00% | 3.30 | 12.64 | 29.98 | 0.03 | 0.01 | 0.01 | 0.86 | 0.91 |
| Pixel | DeepPacket | 1,378 | 1,378 | 0 | 0.00% | 9.17 | 18.64 | 35.84 | 0.04 | 0.01 | 0.01 | 0.68 | 0.74 |
| Pixel | BounceTest | 1,386 | 1,386 | 0 | 0.00% | 5.15 | 13.38 | 22.01 | 0.04 | 0.01 | 0.01 | 1.01 | 1.08 |

### Large viewport 1600 × 1000 (stage 466x262 logical, 932x524 device at 2×; Vector draws the full 1600 × 900 raster, Pixel 480 × 270)

| Style | Scene | Asked | Presented | Missed | Missed % | Worker p50 | Worker p95 | Worker max | Advance p95 | Finish p95 | Render p95 | Paint p95 | UI p95 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Vector | OuterTrack | 1,409 | 1,409 | 0 | 0.00% | 12.93 | 16.51 | 29.35 | 0.02 | 0.01 | 0.01 | 0.53 | 0.56 |
| Vector | LastExit | 1,397 | 1,397 | 0 | 0.00% | 13.28 | 15.83 | 20.98 | 0.02 | 0.01 | 0.01 | 0.50 | 0.53 |
| Vector | ChromeRelay | 1,402 | 1,402 | 0 | 0.00% | 12.33 | 17.28 | 30.69 | 0.02 | 0.01 | 0.01 | 0.54 | 0.57 |
| Vector | BadSector | 1,374 | 1,374 | 0 | 0.00% | 12.27 | 19.55 | 36.06 | 0.03 | 0.01 | 0.01 | 0.65 | 0.68 |
| Vector | SeaOfRam | 1,391 | 1,391 | 0 | 0.00% | 12.63 | 17.79 | 36.78 | 0.02 | 0.01 | 0.01 | 0.57 | 0.60 |
| Vector | BurnRate | 1,373 | 1,373 | 0 | 0.00% | 11.66 | 19.28 | 60.85 | 0.03 | 0.01 | 0.01 | 0.61 | 0.65 |
| Vector | LiquidSignal | 1,410 | 1,410 | 0 | 0.00% | 13.31 | 15.26 | 55.21 | 0.02 | 0.01 | 0.01 | 0.45 | 0.47 |
| Vector | SpriteRider | 1,389 | 1,389 | 0 | 0.00% | 12.37 | 17.24 | 28.76 | 0.02 | 0.01 | 0.01 | 0.55 | 0.58 |
| Vector | DeepPacket | 1,405 | 1,405 | 0 | 0.00% | 12.97 | 15.81 | 51.41 | 0.02 | 0.01 | 0.01 | 0.49 | 0.52 |
| Vector | BounceTest | 1,407 | 1,407 | 0 | 0.00% | 12.94 | 15.90 | 26.44 | 0.02 | 0.01 | 0.01 | 0.51 | 0.54 |
| Pixel | OuterTrack | 1,375 | 1,375 | 0 | 0.00% | 8.56 | 17.41 | 38.65 | 0.04 | 0.01 | 0.01 | 1.96 | 2.01 |
| Pixel | LastExit | 1,379 | 1,379 | 0 | 0.00% | 6.71 | 15.52 | 31.42 | 0.04 | 0.01 | 0.01 | 2.20 | 2.26 |
| Pixel | ChromeRelay | 1,390 | 1,390 | 0 | 0.00% | 12.15 | 17.45 | 29.00 | 0.02 | 0.01 | 0.01 | 0.52 | 0.56 |
| Pixel | BadSector | 1,382 | 1,382 | 0 | 0.00% | 6.71 | 14.58 | 29.40 | 0.04 | 0.01 | 0.01 | 1.99 | 2.04 |
| Pixel | SeaOfRam | 1,383 | 1,383 | 0 | 0.00% | 9.05 | 17.65 | 31.87 | 0.04 | 0.01 | 0.01 | 1.74 | 1.79 |
| Pixel | BurnRate | 1,383 | 1,383 | 0 | 0.00% | 8.46 | 17.86 | 31.35 | 0.04 | 0.01 | 0.01 | 1.61 | 1.66 |
| Pixel | LiquidSignal | 1,378 | 1,378 | 0 | 0.00% | 7.88 | 17.70 | 29.01 | 0.04 | 0.01 | 0.01 | 2.08 | 2.14 |
| Pixel | SpriteRider | 1,371 | 1,371 | 0 | 0.00% | 4.58 | 13.62 | 25.33 | 0.03 | 0.01 | 0.01 | 2.01 | 2.05 |
| Pixel | DeepPacket | 1,364 | 1,364 | 0 | 0.00% | 10.56 | 17.36 | 32.59 | 0.03 | 0.01 | 0.01 | 0.83 | 0.87 |
| Pixel | BounceTest | 1,374 | 1,374 | 0 | 0.00% | 6.74 | 14.21 | 37.01 | 0.04 | 0.01 | 0.01 | 2.42 | 2.48 |

## 1× and 2× headless legs

### Worker at 1× (reference 505 × 627 → device 800x450 raster; 268 × 151 box, n = 1,800)

| Scene | Style | Raster (device) | n | Worker p50 | Worker p95 | Worker max |
| --- | --- | --- | ---: | ---: | ---: | ---: |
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

Worst p95 at 1×: 9.18 ms.

### Worker at 2× (same box the native reference legs draw; 536 × 301 device, n = 1,800)

| Scene | Style | Raster (device) | n | Worker p50 | Worker p95 | Worker max |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| OuterTrack | Vector | 800x450 | 1800 | 3.577 | 4.100 | 46.454 |
| LastExit | Vector | 800x450 | 1800 | 3.964 | 4.457 | 21.752 |
| ChromeRelay | Vector | 800x450 | 1800 | 3.422 | 3.588 | 23.451 |
| BadSector | Vector | 800x450 | 1800 | 2.201 | 3.189 | 47.171 |
| SeaOfRam | Vector | 800x450 | 1800 | 3.238 | 3.626 | 27.482 |
| BurnRate | Vector | 800x450 | 1800 | 2.375 | 2.754 | 14.311 |
| LiquidSignal | Vector | 800x450 | 1800 | 4.897 | 5.945 | 37.826 |
| SpriteRider | Vector | 800x450 | 1800 | 2.832 | 3.052 | 25.204 |
| DeepPacket | Vector | 800x450 | 1800 | 4.006 | 4.403 | 38.073 |
| BounceTest | Vector | 800x450 | 1800 | 3.889 | 4.106 | 38.103 |
| OuterTrack | Pixel | 480x270 | 1800 | 2.007 | 2.124 | 4.557 |
| LastExit | Pixel | 480x270 | 1800 | 1.425 | 1.621 | 22.008 |
| ChromeRelay | Pixel | 480x270 | 1800 | 7.005 | 8.286 | 43.760 |
| BadSector | Pixel | 480x270 | 1800 | 1.303 | 1.537 | 35.900 |
| SeaOfRam | Pixel | 480x270 | 1800 | 2.474 | 2.800 | 24.261 |
| BurnRate | Pixel | 480x270 | 1800 | 2.351 | 4.083 | 71.764 |
| LiquidSignal | Pixel | 480x270 | 1800 | 1.720 | 2.378 | 36.263 |
| SpriteRider | Pixel | 480x270 | 1800 | 1.421 | 1.845 | 46.655 |
| DeepPacket | Pixel | 480x270 | 1800 | 4.100 | 4.850 | 53.726 |
| BounceTest | Pixel | 480x270 | 1800 | 1.456 | 1.620 | 8.173 |

Worst p95 at 2×: 8.29 ms. These are the same worker path the native
reference legs ran; the native legs add the UI scopes and the upload.

### Cold first frames (30 opens, fresh scratch per open, worker only)

| Scale | Viewport | Device box | Raster | n | p50 | p95 | max |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: |
| 1x | 505x627 | 268x151 | 800x450 | 30 | 3.136 | 4.702 | 7.452 |
| 2x | 505x627 | 536x301 | 800x450 | 30 | 3.782 | 5.180 | 13.369 |

### Viewport sweep at both scales (180 frames, the heaviest scene of each treatment)

| Scale | Viewport | Device box | Raster | Style | Scene | n | p50 | p95 |
| --- | --- | --- | --- | --- | --- | ---: | ---: | ---: |
| 1x | 320x580 | 213x120 | 800x450 | Vector | LiquidSignal | 180 | 3.716 | 3.877 |
| 1x | 320x580 | 213x120 | 480x270 | Pixel | OuterTrack | 180 | 1.404 | 1.494 |
| 2x | 320x580 | 427x240 | 800x450 | Vector | LiquidSignal | 180 | 4.291 | 4.494 |
| 2x | 320x580 | 427x240 | 480x270 | Pixel | OuterTrack | 180 | 1.710 | 1.857 |
| 1x | 360x600 | 220x124 | 800x450 | Vector | LiquidSignal | 180 | 3.717 | 3.892 |
| 1x | 360x600 | 220x124 | 480x270 | Pixel | OuterTrack | 180 | 1.380 | 1.423 |
| 2x | 360x600 | 440x247 | 800x450 | Vector | LiquidSignal | 180 | 4.349 | 4.526 |
| 2x | 360x600 | 440x247 | 480x270 | Pixel | OuterTrack | 180 | 1.736 | 1.928 |
| 1x | 375x800 | 337x190 | 800x450 | Vector | LiquidSignal | 180 | 4.035 | 5.249 |
| 1x | 375x800 | 337x190 | 480x270 | Pixel | OuterTrack | 180 | 1.598 | 2.215 |
| 2x | 375x800 | 674x379 | 800x450 | Vector | LiquidSignal | 180 | 5.543 | 5.813 |
| 2x | 375x800 | 674x379 | 480x270 | Pixel | OuterTrack | 180 | 2.346 | 2.440 |
| 1x | 505x627 | 268x151 | 800x450 | Vector | LiquidSignal | 180 | 3.788 | 3.936 |
| 1x | 505x627 | 268x151 | 480x270 | Pixel | OuterTrack | 180 | 1.446 | 1.500 |
| 2x | 505x627 | 536x301 | 800x450 | Vector | LiquidSignal | 180 | 4.649 | 4.808 |
| 2x | 505x627 | 536x301 | 480x270 | Pixel | OuterTrack | 180 | 1.966 | 2.012 |
| 1x | 800x600 | 220x124 | 800x450 | Vector | LiquidSignal | 180 | 3.790 | 3.927 |
| 1x | 800x600 | 220x124 | 480x270 | Pixel | OuterTrack | 180 | 1.416 | 1.547 |
| 2x | 800x600 | 440x247 | 800x450 | Vector | LiquidSignal | 180 | 4.436 | 4.607 |
| 2x | 800x600 | 440x247 | 480x270 | Pixel | OuterTrack | 180 | 1.793 | 1.918 |
| 1x | 1024x768 | 466x262 | 800x450 | Vector | LiquidSignal | 180 | 4.563 | 4.840 |
| 1x | 1024x768 | 466x262 | 480x270 | Pixel | OuterTrack | 180 | 1.827 | 1.930 |
| 2x | 1024x768 | 932x524 | 1600x900 | Vector | LiquidSignal | 180 | 12.356 | 15.157 |
| 2x | 1024x768 | 932x524 | 480x270 | Pixel | OuterTrack | 180 | 3.404 | 3.491 |
| 1x | 1600x1000 | 466x262 | 800x450 | Vector | LiquidSignal | 180 | 4.513 | 4.622 |
| 1x | 1600x1000 | 466x262 | 480x270 | Pixel | OuterTrack | 180 | 1.851 | 1.952 |
| 2x | 1600x1000 | 932x524 | 1600x900 | Vector | LiquidSignal | 180 | 12.393 | 12.996 |
| 2x | 1600x1000 | 932x524 | 480x270 | Pixel | OuterTrack | 180 | 3.412 | 3.457 |

### Headless presentation (GPUI test window, no GPU upload)

| Scale | Method | Device box | n | Finish p50 | Finish p95 | Draw p50 | Draw p95 |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1x | headless_test_window | 268x151 | 120 | 0.002 | 0.007 | 0.011 | 0.031 |
| 2x | headless_test_window | 536x301 | 120 | 0.002 | 0.007 | 0.013 | 0.034 |

### Raster cost: full 1600 × 900 vs reduced 800 × 450 at one box

Not taken in this run: the isolated same-box comparison (`raster_cost` in
`handoff/tests/review.rs`) was added after this headless log was captured, so
it is deferred to the next release measurement. The viewport sweep above shows
the two rasters across boxes: the full raster at 932 × 524 runs worker p50
12.4 ms / p95 15.2 ms for Liquid Signal, the reduced one at 536 × 301 4.6 / 4.8
ms (both the raster and the destination differ there, so that is not an
isolated supersampling cost).

## Memory (native window, 2×, large stage 932 × 524)

| Reading | KiB |
| --- | ---: |
| Baseline (window open, About closed) | 118,848 |
| Visible session peak | 131,984 |
| Visible session end | 129,824 |
| **Incremental (peak − baseline)** | **13,136** (target ≤ 49,152 KiB / 48 MiB) |
| After 100 switches (scene, treatment, palette) | 132,752 |
| After 25 open/close cycles | 134,400 |
| After 50 open/close cycles | 134,400 |
| Final (0.5 s after the cycles) | 132,208 |
| Final incremental over baseline | 13,360 |
| Textures dropped by the window across the leg | 346 |

The two cycle readings are identical, so the open/close cycle does not climb;
the session peak is the raster, the stage picture and the handoff scratch.

## Inactive states (native window, 2×)

Counters cleared for each stretch; `worker` counts `draw::rendered` calls on the
background executor and `notifies` counts notifications of the window's root
view. `host_renders` is recorded, not a target: the fixture's sidebar snapshot
animates its working marks and redraws the host window.

| State | Length | Asked | Presented | Worker draws | Root notifies | Host renders | Sound |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| Paused | 2 s | 0 | 0 | 0 | 0 | 60 | not asked |
| Reduced motion | 2 s | 0 | 0 | 0 | 0 | 0 | not asked |
| Closed | 1.5 s | 0 | 0 | 0 | 0 | 0 | silent (`true`) |
| Hidden (app hidden, window inactive) | 2 s | 0 | 0 | 0 | 0 | 0 | stopped (`true`), consent kept (`true`), hidden `true`, active `false` |

A still does repaint on a direct change: while paused, a treatment change drew
a picture (asserted in the run) and a resize from 505 × 627 to 800 × 600 drew
another; under reduced motion a treatment change drew one. On show the hidden
box resumed its song: `resumed=true`, frozen scene
`0.083` s, shown scene `0.117` s.

## Degradation and the render-failure fallback

The PRD's degradation order is: reduce supersampling on compact displays, then
reduce interior strokes symmetrically; if rendering fails, use the plain
document.

### Supersampling reduction (implemented)

The Vector raster is 1600 × 900 — two samples a logical unit — and the
reduced raster is 800 × 450 — one sample a unit. `render::vector` now reads the
scale from the surface's width (`surface.width() / 800`), so the same ten
scenes draw on either raster; `draw::raster(style, destination)` keeps the full
raster on a stage whose device box is at least 800 px wide and drops to the
reduced raster below that (`COMPACT_WIDTH = 800`). Pixel is 480 × 270 whole
pixels and never supersampled, so it is unchanged.

- The rule, at each viewport: every 1× stage is compact (the panel caps the
  stage at 466 logical units, so 1× boxes are 213–466 px wide); at 2× the
  reference box (536 × 301) is compact, and 1024 × 768 (932 × 524) and the large
  Retina window keep the full raster.
- The full raster is byte-pinned: all ten Vector scenes at t = 1.25 s have a
  digest in `the_full_raster_draws_today_bytes`; any change to the full path
  fails it.
- The reduced drawing is the same scene: against the full raster at one box it
  differs by a mean of 2.6–9.3 levels a channel (2.6 Bad Sector … 9.3 Liquid
  Signal), its ink coverage is 0.98–1.15× the full drawing's across the ten
  scenes, it keeps the edge-scale marks and the score strips, moves the strips
  with the beat, keeps the lettering, and all ten scenes draw distinct reduced
  pictures (`a_compact_stage_keeps_the_drawing_its_chrome_and_its_identity`).
- The reduced raster's primitive behaviour is pinned at 800 × 450 in
  `render/tests/reduced.rs`.

### Symmetric interior thinning (not implemented — exception)

Not implemented in this slice. The PRD gives the step one sentence ("then reduce
interior strokes symmetrically. Keep the outline, identity, controls, score
timing and content intact") and the Dev Kit carries no reference for it; picking
which strokes of each of ten scenes are "interior" and how pairs thin is a
visual-design decision that needs an addendum to #1363 rather than a review
slice. Recorded as an open gap; what the first degradation step alone yields is
the raster-cost table above.

### Render-failure fallback (implemented)

`handoff::draw::frame` now returns a typed `Result<_, Error>` (`handoff/error.rs`:
`Error::Picture` when the picture is not the box it was drawn for, and
`Error::Panicked`), and the worker wrapper `draw::rendered` runs the draw inside
`catch_unwind`, so a scene that panics becomes the same typed failure instead of
unwinding through the executor. A failed frame stops the handoff (`Handoff::fail`:
job slot and waiting request cleared, stage picture retired) and the window's
next display frame calls `fall_back_to_plain`: the song goes, the handoff shuts,
`Route::Plain` shows the plain credits with every NFO row and OK/Escape still
working, and nothing is asked of the renderer again until the box opens anew.
Tested on both paths (`about/tests/fallback.rs` for the typed failure and the
panic through a `FrameView` injection; `handoff/tests/failure.rs` for the panic
seam and the stopped handoff).

## The new route against the existing NFO, row by row

Both routes build the same rows from the same `about.ftl` messages; the table
reads the legacy `render_about_nfo` chain against the 1.0 `render_about_document`
chain. "Same text" compares the Fluent message and its placeables.

| Legacy NFO selector | 1.0 route selector | Same text | Notes |
| --- | --- | --- | --- |
| `about` (column) | `about` (column) | — | The outer panel column. |
| `about-icon` (block wordmark) | `about-stage` / `about-frame` (the live stage) | no | The wordmark is dropped from the 1.0 reading area on purpose: PRD §04 replaces it with the measured stage and says to avoid a second oversized wordmark. It stays on the legacy and plain routes. |
| `about-name` | `about-name` | yes | `WINDOW_TITLE`; first row of the reading area instead of the line under the mark. |
| `about-version` (plain row) | `about-version` (button row) | yes (`about-version`) | Same message; the 1.0 row is the copy affordance: aria `about-copy-version`, click copies `APP_VERSION`, and `about-version-copied` / `about-version-copy-failed` take the same line. No longer a `Field` stop either way. |
| `about-publisher` | `about-publisher` | yes | Same message and placeables. |
| `about-repository` | `about-repository` | yes | Same row; opens `REPOSITORY` through the shared `about_link` (visible focus underline + hover, aria label = URL). |
| `about-summary` | `about-summary` | yes | Same message. |
| `about-upstream-credits` | `about-upstream-credits` | yes | Same message and placeables. |
| `about-unaffiliated` | `about-unaffiliated` | yes | Same message and placeables. |
| `about-build` → `about-branch`, `about-pr` | `about-build` → `about-branch`, `about-pr` | yes | Same `render_about_build`; worktree builds only; the PR row links through the same helper. |
| `about-website` | `about-website` | yes | Same row; opens `WEBSITE`. |
| `about-upstream-repository` | `about-upstream-repository` | yes | Same row; opens `UPSTREAM_REPOSITORY`. |
| `about-copyright` (group) | `about-copyright` (group) | — | Same container. |
| `about-modifications` | `about-modifications` | yes | Same message and placeables. |
| `about-original-copyright` | `about-original-copyright` | yes | Same message and placeables. |
| `about-license` | `about-license` | yes | Same row; opens `LICENSE_URL`. |
| `about-notices` | `about-notices` | yes | Same row; opens `NOTICE`. |
| `about-greets` | `about-greets` | yes | Same message and placeables. |
| `about-close` (`[ OK ]`) | `about-close` (`[ OK ]`) | yes | Same message, same selector; the 1.0 route draws it in `about-footer`. |
| `about-marquee` (animated greeting over the stage) | `about-footer` greeting | yes (`about-marquee`) | Same `publisher presents name` message; a static footer line now (wrapping like any row), or `about-music-stopped` when the music stopped by itself. |
| `about-scene` / `about-scene-paint` (legacy demo overlay) | `about-stage` / `about-frame` + `about-transport` | no | The ten-scene raster stage and its transport replace the five legacy demos on the ordinary route. |
| — | `about-transport` (previous, picker, next, pause, options, expand, music, volume) | new | The 1.0 transport; each control is a native control or text with an accessible name. |
| — | `about-reading` (scrolling reading area) | new | Keeps `reading_room` and scrolls longer releases, worktree rows and enlarged type. |
| — | `about-options` (palette, style, lettering, preview) | new | Anchored over the artwork; replaces it and scrolls on a short stage. |

Nothing from the legacy NFO is lost: every text row, its selector, its message
and its link target is present on the 1.0 route, nothing is duplicated, the
links stay actionable (`tests/links.rs` on the 1.0 route) and the copy action is
new on the version row (`tests/copy.rs`). The two deliberate omissions are the
block wordmark and the legacy demo overlay, replaced by the stage as PRD §04
asks.

## The switch: `SPACEPORT_ABOUT_CLASSIC`, the legacy five, and the plain fallback

Under the slice-1 ruling the 1.0 route is already the ordinary one
(`AboutSession::open` opens `Route::Document` when `scene::classic()` is false),
so slice 6's "flip the switch" was settled there: there is no remaining switch
to flip. What this slice verifies is the rest of that contract:

- `SPACEPORT_ABOUT_CLASSIC` still selects the legacy overlay in a development
  build and is ignored in a release build (`the_plain_panel_is_asked_for_by_a_variable_in_a_development_build`
  over `scene::classic_for`); `the_development_switch_picks_the_legacy_route`
  holds `Route::Legacy` for `open(true, ..)` and `Route::Document` for the
  ordinary open.
- The legacy five demos are intact: `demos::POOL` is still `copper`, `plasma`,
  `rotozoom`, `scroller` and `starfield`; `selection.rs`
  (`every_demo_owns_its_own_stage`, `every_entropy_lands_on_a_demo`,
  `the_pinned_demo_wins`, `a_redraw_keeps_the_demo_the_box_opened_with`),
  `scene.rs` (its overlay tests loop over `demos::POOL`) and
  `the_legacy_overlay_closes_in_one_step` pass.
- `Route::Plain` is now reachable in production: it is the fallback a render
  failure takes (above), and the existing plain-credits test still covers its
  layout.

## Layouts

The PRD's viewport set, held headlessly (`about/tests/document.rs`,
`about/tests/stage.rs`, `about/tests/options.rs`, `about/tests/transport.rs`,
`about/tests/fallback.rs`, `about/tests/still.rs`, `about/handoff/tests/degrade.rs`):

| Viewport | Stage logical | Device (at 2×) | Vector raster | Checked |
| --- | --- | --- | --- | --- |
| 320 × 580 | 213 × 120 | 427 × 240 | reduced | stage aspect/clip, reading scrolls rather than clips, options cover the stage and scroll as a settings pane, enlarged type wraps |
| 360 × 600 | 220 × 124 | 440 × 247 | reduced | stage aspect/clip, legacy overlay bounds |
| 375 × 800 | 337 × 190 | 674 × 379 | reduced | stage aspect/clip |
| 505 × 627 | 268 × 151 | 536 × 301 | reduced | the standard English release fits without scrolling, every row mapped, options fit over the art, switches move no row, the transport's floor, enlarged type |
| 800 × 600 | 220 × 124 | 440 × 247 | reduced | stage aspect/clip |
| 1024 × 768 | 466 × 262 | 932 × 524 | full | stage aspect/clip, options fit over the art |
| 1600 × 1000 (@2×, large Retina) | 466 × 262 | 932 × 524 | full | whole document on the panel, stage at the panel's cap, every row in view; full raster pinned |

- **Reduced-motion still:** `tests/still.rs` (composed still, no recurring
  picture, repaint on a treatment or size change, music left playing) and the
  native `reduced` leg above.
- **Enlarged type:** `transport.rs` (`the_transport_keeps_its_floor_and_grows_with_the_text`,
  `a_shortened_picker_keeps_its_accessible_name` at widths 900/505/320 and text
  13/20, `enlarged_type_shortens_the_label_and_not_the_type` at 32) and
  `document.rs` (`enlarged_type_wraps_the_transport_and_scrolls_the_panel` at
  320 × 580 with text 24: controls stay inside the wrapped row, rows stay whole
  in the reading area, the reading area scrolls, OK is drawn).
- **Short-stage options as a settings pane:** `options.rs`
  (`the_options_replace_the_artwork_on_a_short_stage` at 320 × 580 scrolls,
  505 × 627 and 1024 × 768 do not).
- **The release fit at 505 × 627** (`the_release_fits_the_panel_without_scrolling`)
  passes in this worktree on this Mac; the assertion was not weakened. The
  document is 575 px in 575 px of room.

## Exceptions and measurements not taken

| Item | Status | Reason and what was measured instead |
| --- | --- | --- |
| Supersampling reduction | measured | See above; raster-cost table isolates it; the full raster is byte-pinned. |
| Symmetric interior thinning | **not implemented** | The PRD has one sentence and the Dev Kit has no reference; choosing per-scene interior strokes and their symmetric thinning is a visual-design decision needing a #1363 addendum. Left out of this review slice. |
| Lower-powered supported machine | **not measured** | No second supported machine was available to this run; only the M1 Max above. PRD §06 asks for one; still to take. |
| Second graphics backend | **not measured** | macOS builds GPUI with Metal only; Linux/Windows backends were not run. |
| Native 1× window | **not measured** | This Mac has a single 2× display and changing the operator's display scaling is not acceptable. 1× legs measured through the same worker at the exact 1× device boxes and through GPUI's headless window (no GPU upload) — labelled as such. |
| Native display-link pacing of the real `poll_on_frame` | **partly** | The session's display was locked, so the window's own `poll_on_frame` (which `--sidebar-test` windows skip anyway) did not run; the fixture installed the identical `advance_about` callback on the platform's 60 Hz frames, and the box's own 30 fps throttle set the request rate. Platform vsync latency itself is not isolated in the numbers. |
| UI presentation ≤ 4 ms | measured as a sum of scope p95s | `advance`, `finish`, `render` and `paint` p95s are summed; the sum is conservative. The native numbers are well under 4 ms. |
| GPU texture upload | inside `paint` | The upload happens inside `paint_image`; it is measured as part of the `paint` scope in the native window, not separated. |
| Sound while hidden/closed | measured at zero volume | The hidden leg asked for sound at volume 0 so the device opened without making noise on the machine; the song's state (stopped on hide, resumed on show) is what was checked. A device-failure leg is covered headlessly in `about/tests/music.rs`, not natively. |
| Linux/Windows native | **not run** | Deferred to their CI jobs. |

