# Widget gallery before frames: the local-controls fixture

Issue #624 (2389 Vibes K12) asks for a developer-only native gallery host. There
is no gallery to capture an "after" from yet, so the reviewed mockup
(<https://artifacts.folk-fujita.ts.net/p/spaceport-vibes-624/>) asked for a
before set from the nearest existing surface that already draws these controls:
the local-controls fixture at 800, 360 and 1280 px, in dark and light. This is
g624 slice 1: the six frames.

## Frames

| Appearance | Width | Frame |
| --- | --- | --- |
| Dark (Default) | 800 | ![before dark 800](widget-gallery/before-dark-800.png) |
| Dark (Default) | 360 | ![before dark 360](widget-gallery/before-dark-360.png) |
| Dark (Default) | 1280 | ![before dark 1280](widget-gallery/before-dark-1280.png) |
| Light (Catppuccin Latte) | 800 | ![before light 800](widget-gallery/before-light-800.png) |
| Light (Catppuccin Latte) | 360 | ![before light 360](widget-gallery/before-light-360.png) |
| Light (Catppuccin Latte) | 1280 | ![before light 1280](widget-gallery/before-light-1280.png) |

Each frame is the daemon-free `--sidebar-test` local-controls window, 600 px
tall: the synthetic roster, the sidebar, the tabs strip, the Connecting footer
and the app's own dev strip at the bottom naming the build. No personal host,
session, path, daemon or shell output appears in any frame.

## How they were captured

- Host: chonkboi (headless Linux), 2026-12-30. Device: private Xvfb display
  (1600×1000×24) with Vulkan lavapipe; no desktop session, no screen-recording
  grant.
- Revision: `origin/main` at `0fafd31fbc`. The binary was built in the task
  worktree (`qa/624-widget-gallery-before`, tree identical to `0fafd31fbc` plus
  the temporary hold pause described under Grab, reverted before this commit)
  with `--features "integration-test spaceport-keymap/test-support"`; the dev
  strip in the frames names that branch.
- Fixture: `target/debug/spaceport --sidebar-test` with
  `HERDR_TEST_LOCAL_CONTROLS_ONLY=1` (`HERDR_TEST_LOCAL_CONTROLS_LIGHT=1` for the
  light frames; dark is the built-in Default theme), a private `HOME` and
  `XDG_*` sandbox with stub openers, and no Herdr daemon or socket.
- Grab: `magick import -window <window id>` of the process's own X11 window
  while the fixture held each width, moved to the screen origin first and
  cropped by the window's own X11 id. The fixture's `HERDR_TEST_LOCAL_CONTROLS_CAPTURE`
  path was not used: it writes frames through `window.render_to_image()`, which
  is not implemented on Linux and returns "render_to_image not implemented for
  this platform". To hold each width for the grab, the worktree carried a
  temporary (uncommitted, reverted before this commit) change to
  `smoke_local_controls::verify`: it added 1280 to the width loop (the committed
  loop only adds 1280 when `HERDR_TEST_LOCAL_CONTROLS_CAPTURE` is set, which is
  the path that needs `render_to_image()`), drew the frame, then drove a READY
  line and a 6 s hold per width for `magick import`. The fixture passed its own
  checks (`LOCAL CONTROLS native PASS`) in both runs.
- The command in the mockup (`native_local_controls` through `live_gui` with
  `HERDR_TEST_LOCAL_CONTROLS_CAPTURE`) remains the macOS route; it is the same
  fixture and the same widths.

## Results

| Appearance | Width | Pixels | Result |
| --- | --- | --- | --- |
| Dark | 800 | 800×600 | pass |
| Dark | 360 | 360×600 | pass |
| Dark | 1280 | 1280×600 | pass |
| Light | 800 | 800×600 | pass |
| Light | 360 | 360×600 | pass |
| Light | 1280 | 1280×600 | pass |

Every frame was checked non-blank (ImageMagick: colour count, mean, standard
deviation). Input method: none — the fixture is synthetic and types nothing.

## Checksums

| File | SHA-256 |
| --- | --- |
| `before-dark-800.png` | `d8b679d3328fd3ed4092b8439f5e89395c542e03c628a2bdde1bcf01a6ff6c91` |
| `before-dark-360.png` | `eb3f21de9915551c7b1e44216fe8f66004a7a1bf59c092de711a01a6a97719de` |
| `before-dark-1280.png` | `a622cf9428e1e7d3a7a79eba75426745d892bed08389a84fabe9a7d86a9e5260` |
| `before-light-800.png` | `37674b22c0b461a92d4881d7981148bcd8ffb830ff789fce61731091f3896342` |
| `before-light-360.png` | `480cf96e9ba6b3040b617c4470c8cc93ca32052090670445b2db0be4d1b3cd3a` |
| `before-light-1280.png` | `cce013f2f00b19bb53d4f4c5c6c100bafcb367b337457cfbd1f9a08079e9e190` |

## Not run, and why

- 390 px frames: the mockup says the 390 frames repeat the narrow case the 360
  frame already covers, and asks that only the six frames above be kept.
- Add Device frames (`{theme}-add-1280.png`, `{theme}-add-390.png`): a different
  page (the Add Device dialog) with no gallery counterpart; excluded by the
  mockup.
- macOS capture path (`window.render_to_image()` through `live_gui`): this host
  is Linux and the platform has no `render_to_image`. The macOS titlebar and
  menu bar are not shown; the Linux window frame is.
- After frames: the gallery fixture does not exist yet (g624 slice 2).
- Keyboard, focus and interaction behaviour: not exercised by these frames;
  covered by the fixture's own headless checks.
