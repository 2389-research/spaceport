# Session identity MT-02 — Linux process-cost trace

Generated 2026-12-30T19:58:30Z by `scripts/session-identity-traces.py`.

**What this is:** a Linux whole-process cost trace for issue #1384. The repository's native
`--performance-test` harness refuses Linux and `Window::render_to_image()` is unimplemented
there, so this measures the `spaceport` GUI process's CPU time (`utime+stime` from
`/proc/<pid>/stat`), VmRSS and thread count at 1 Hz. It is **not** a per-frame, GPU, or
input-latency measurement and it does not observe the MT-02 governor's `Level`.

## Metadata

- Commit: `73e1862c062d0dde8e65945ff526ac0b77494014` (branch `feat/1384-traces`), built at release
- Started: `2026-12-30T18:59:36Z`; report generated: `2026-12-30T19:58:30Z`
- Binary: `target-1384/release/spaceport` (sha256 `715b81e8f4ab52fab61523bb2ff252d32c91590389b2153b1dab8bf9083eb5e9`)
- Build info: `worktree=1; branch=feat/1384-traces; pr=`
- Features: `integration-test spaceport-keymap/test-support`
- CPU: 11th Gen Intel(R) Core(TM) i7-1160G7 @ 1.20GHz (8 logical threads); memory 15.3 GiB
- Kernel/OS: 7.3.7-200.fc44.x86_64; Fedora Linux 44 (Workstation Edition)
- GPU: 00:02.0 VGA compatible controller [0300]: Intel Corporation Tiger Lake-UP4 GT2 [Iris Xe Graphics] [8086:9a40] (rev 01); monospace font: NotoSansMono[wght].ttf: "Noto Sans Mono" "Regular"
- Load average at trace start: 4.55 6.07 6.10 4/1394 1549982
- Host desktop (niri, not the trace display): Output "California Institute of Technology 0x1303 Unknown" (eDP-1) | Current mode: 2160x1350 @ 59.744 Hz (preferred) | Variable refresh rate: not supported | Physical size: 280x170 mm | Logical position: 0, 0 | Logical size: 1440x900 | Scale: 1.5 | Transform: normal
- Trace display: Xvfb 1600x1000x24 24-bit, scale 1.0, refresh none (Xvfb virtual, no vsync)
- Vulkan driver: `/usr/share/vulkan/icd.d/lvp_icd.x86_64.json` (lavapipe, software)
- Matrix: conditions ['off', 'callsign', 'orrery', 'sprite']; effects ['off', 'on'] (on style `garden`); repeats 3; warm-up 10 s; sample 60 s
- Condition choice: Sprite (04), chosen as the fourth condition — Silk (05) is also implemented and was not traced in this run
- Runs recorded: 24; ok: 24
- Verification: window focused 24/24; moving transcript 24/24; agent Working at sample end 24/24

## Method

Each run used a fresh throwaway root under `/tmp/1384-trace-*` for `HOME`, `XDG_*`, the
disposable Herdr config/socket, and a stub `pi` executable.

```sh
# 1. Disposable Herdr daemon
HOME=$ROOT/home XDG_CONFIG_HOME=$ROOT/config HERDR_CONFIG_PATH=$ROOT/config.toml \
  HERDR_SOCKET_PATH=$ROOT/a.sock HERDR_CLIENT_SOCKET_PATH=$ROOT/a-client.sock \
  PATH=$ROOT/bin:/usr/bin:/bin herdr server
herdr pane run w1:p1 $ROOT/bin/pi   # prints Working... + test lines every 0.2 s

# 2. Xvfb + Spaceport GUI
Xvfb -displayfd 1 -screen 0 1600x1000x24 -dpi 96 -nolisten tcp -noreset -ac
DISPLAY=:N VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json \
  HOME=$ROOT/home XDG_CONFIG_HOME=$ROOT/config ... \
  target-1384/release/spaceport --socket $ROOT/a-client.sock
```

`config.local.toml` under the throwaway root set `[session_identity]`
`enabled`/`treatment`/`motion = "system"` and `[sidebar] ambient`.
After the window appeared and was focused with `xdotool windowfocus`, two root screenshots
0.5 s apart had to differ (moving busy transcript) before warm-up. Each run then recorded
`/proc/<pid>/stat` and `/proc/<pid>/status` once a second, captured a 420x140 corner crop
and (first repeat) an 800 px full-window frame, and terminated only its own children.

## Results

CPU is percent of one core (100% = 1000 ms/s; the GUI is multi-threaded, so it can exceed
100%). Each row aggregates the 1 Hz samples of every completed repeat in that group.

### Sidebar ambient effects: off

| Condition | Runs | Samples | Mean CPU % | Median CPU % | Δ mean vs off (pp) | Δ median vs off (pp) | Mean CPU ms/s | RSS median MiB | Threads median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| off | 3 | 180 | 224.83 | 226.41 | — | — | 2248.33 | 220.79 | 75.0 |
| callsign | 3 | 180 | 235.39 | 235.99 | 10.56 | 9.58 | 2353.94 | 221.00 | 75.0 |
| orrery | 3 | 180 | 247.10 | 259.99 | 22.26 | 33.58 | 2470.94 | 228.03 | 75.0 |
| sprite | 3 | 180 | 249.18 | 251.16 | 24.35 | 24.75 | 2491.89 | 223.17 | 75.0 |

### Sidebar ambient effects: on

| Condition | Runs | Samples | Mean CPU % | Median CPU % | Δ mean vs off (pp) | Δ median vs off (pp) | Mean CPU ms/s | RSS median MiB | Threads median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| off | 3 | 180 | 301.42 | 304.40 | — | — | 3014.22 | 228.45 | 75.0 |
| callsign | 3 | 180 | 284.99 | 285.00 | -16.43 | -19.40 | 2849.89 | 229.42 | 75.0 |
| orrery | 3 | 180 | 308.45 | 305.42 | 7.03 | 1.02 | 3084.56 | 234.93 | 75.0 |
| sprite | 3 | 180 | 334.42 | 337.12 | 33.00 | 32.71 | 3344.17 | 231.49 | 75.0 |

### Per-run summary

| Condition | Effects | Repeat | Status | Mean CPU % | Median CPU % | RSS median MiB | Threads median |
| --- | --- | ---: | --- | ---: | ---: | ---: | ---: |
| off | off | 1 | ok | 225.42 | 228.01 | 220.79 | 75.0 |
| off | off | 2 | ok | 225.30 | 226.17 | 221.75 | 76.0 |
| off | off | 3 | ok | 223.78 | 225.65 | 220.07 | 75.0 |
| callsign | off | 1 | ok | 236.18 | 236.00 | 220.54 | 75.0 |
| callsign | off | 2 | ok | 234.45 | 235.00 | 222.61 | 75.0 |
| callsign | off | 3 | ok | 235.54 | 235.99 | 221.00 | 75.0 |
| orrery | off | 1 | ok | 228.62 | 235.95 | 228.03 | 75.0 |
| orrery | off | 2 | ok | 248.59 | 267.49 | 228.26 | 80.0 |
| orrery | off | 3 | ok | 264.08 | 263.41 | 226.67 | 74.0 |
| sprite | off | 1 | ok | 249.97 | 251.07 | 223.56 | 75.0 |
| sprite | off | 2 | ok | 249.88 | 252.80 | 223.17 | 75.0 |
| sprite | off | 3 | ok | 247.70 | 250.69 | 221.79 | 75.0 |
| off | on | 1 | ok | 289.19 | 291.44 | 229.02 | 75.0 |
| off | on | 2 | ok | 312.35 | 316.47 | 228.46 | 75.0 |
| off | on | 3 | ok | 302.73 | 302.50 | 226.99 | 75.0 |
| callsign | on | 1 | ok | 270.58 | 269.06 | 229.19 | 76.0 |
| callsign | on | 2 | ok | 302.93 | 306.29 | 230.19 | 75.0 |
| callsign | on | 3 | ok | 281.45 | 288.42 | 229.42 | 75.0 |
| orrery | on | 1 | ok | 297.43 | 297.11 | 236.34 | 75.0 |
| orrery | on | 2 | ok | 307.67 | 307.93 | 232.43 | 75.0 |
| orrery | on | 3 | ok | 320.26 | 322.78 | 234.93 | 75.0 |
| sprite | on | 1 | ok | 336.88 | 338.98 | 232.36 | 75.0 |
| sprite | on | 2 | ok | 333.30 | 334.84 | 229.93 | 75.0 |
| sprite | on | 3 | ok | 333.07 | 337.72 | 231.49 | 75.0 |

## Evidence images

Every run's 420x140 corner crop is `screenshots/<condition>-<effects>-r<repeat>-corner.png`;
the first repeat of each condition/effects pair also has an 800 px full-window frame named
`screenshots/<condition>-<effects>-full.png`. Paths are in `traces.json`.
`verification/animation-check.md`, when present, records a one-off focused Working
check that Orrery and Sprite art moved between two crops 0.5 s apart while Callsign did not.

## What was NOT measured, and why

- **Frame paint p50/p95, per-frame budgets, GPU cost and input-to-present latency:** the native
  `--performance-test` driver refuses Linux (`UnsupportedPerformancePlatform` in
  `crates/spaceport-gpui/src/cli.rs`), `tests/performance_gui.rs` is macOS/Windows-only, and
  `Window::render_to_image()` is unimplemented on Linux. `magick import` captures pixels but
  gives no frame timing. Process CPU is not a per-frame budget and must not be read as one.
- **Governor `Level` telemetry:** the MT-02 rungs (`Full`, `NoTrail`, `SlowCadence`, `Frozen`,
  `Opaque`) are not emitted by the live binary. `identity_level()` is `#[cfg(test)]` only and
  `Governor::observe` writes no log/counter. Unit and window governor tests are the only Level
  evidence; this trace cannot say which rung was active.
- **Hardware GPU / real display:** this trace ran under Xvfb at scale 1.0 with lavapipe
  software Vulkan and no compositor vsync, not on the host's Intel Iris Xe / niri
  2160x1350@59.744 Hz logical 1440x900 scale 1.5 desktop. The host desktop was queried for
  metadata only and not used for the runs.
- **Real agent session:** the Working focused agent is a stub `pi` script in a disposable
  daemon printing `Working...` plus synthetic test lines every 0.2 s. It makes the focused
  pane animate and keeps the transcript busy, but it is not a real coding-agent session or
  its tool workload.
- **Attribution inside the process:** whole-process CPU includes terminal painting, sidebar
  rows, ambient effects, identity art, daemon-event handling and diagnostics. Deltas against
  the same-effects `off` row are whole-process deltas, not the badge's isolated cost.
- **Statistical strength and shared-machine noise:** three 60 s repeats per cell on one
  busy developer machine is a rough comparison, not a confidence interval or a cross-machine
  guarantee. The host carried other desktop and agent workloads (load average at start is
  recorded above), and repeat-to-repeat spread reached tens of percentage points of one
  core (Orrery/off run means: 228.62 → 248.59 → 264.08%). The run order was fixed (effects → conditions →
  repeats), not interleaved or randomised, so per-cell drift is possible. A single negative delta
  (Callsign with effects on) is noise, not a saving; trust only large, repeatable differences.
- **Screenshots as evidence:** the corner and full frames show the window, badge and moving
  transcript existed per condition; they are not automated pixel diffs or a treatment
  recognition test.

## What a native macOS/Windows or GPU runner still needs

For the PRD §24 MT-02 rows this trace cannot produce:

- A native perf fixture that drives the real identity treatments and sidebar ambient effects
  through the existing AppKit/Win32 event adapters and reports CPU paint p50/p95 per frame
  next to GPU/present cost.
- A Linux-capable frame-timing or `render_to_image()` path (or a macOS/Windows runner with
  the real GPU and display) for frame, GPU and input-to-present latency rows.
- Live governor `Level` observability (a debug-only log or counter around `Governor::observe`)
  so the degradation order can be observed under real load, not only in unit/window tests.
- A real display/scale/refresh and hardware GPU run (on tinyboi's niri session or another
  desk) so scale 1.5, 59.744 Hz and the Intel GPU are represented in the evidence.

