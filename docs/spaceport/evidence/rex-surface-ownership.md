# Rex surface ownership: one window draws one device

Issue #1065 asks for Rex workspaces in more than one native window. This slice
gives each device's Rex surface exactly one owning window, which is the
prerequisite for that: before it, every open window painted the same surface
from the same app-global `Monitor`, so a second window drew a second copy of
the device's panes with no owner of its keys.

## What changed

`Monitor` keeps the app's verification, observation, screen samples and input
attachment, and now also records `surface: Option<WindowId>` — the one window
that draws them.

- `Monitor::shows(window)` is the window-level question every input, pointer,
  paint, tab-strip, status-bar and command gate now asks, replacing the
  device-level `visible()` those gates used to share. `visible()` stays for the
  device's own intent (whether it has a surface to offer at all).
- A window claims the surface in the paths that show the device: selecting a
  workspace or pane, restoring a reconnected pane, showing an empty device, and
  the `Choosing` state a shared window keeps after a disconnect. A window that
  opens while no window holds the surface (the owner closed) claims it, which
  is how reopening brings the device back.
- Taking the surface from another window releases that window's input stream
  and parked streams: their views belong to frames the old window no longer
  draws, so they are not reused here.
- A closed window gives the surface back through `on_window_closed`, which
  releases the stream and the parked views. Session state lives on the Rex
  server, so the sessions stay and the device's observation stays readable;
  another window picks the surface up by selecting the device.
- `Monitor::screen_target` answers nothing while no window holds the surface,
  so the screen exporter stops asking for panes nobody is looking at.

## Verification

Platform: macOS 26 (Darwin 25.6.0, arm64) with rustc 1.100.0, as
`rust-toolchain.toml` pins it. Every command ran in the task worktree, based
on `origin/main` at `43672ff19f`.

| Command | Result |
| --- | --- |
| `cargo test --locked -p spaceport-gpui --bin spaceport` | 4530 passed, 12 ignored |
| `cargo test --locked -p spaceport-gpui --test cli` | 28 passed |
| `cargo clippy --locked -p spaceport-gpui --all-targets --features integration-test -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |
| `just check-file-size check-sorted check-conventions check-i18n` | all pass |
| `just check-spec` | pass |

The new tests in `rex/tests/surface.rs` cover: a second window drawing no part
of the surface the first holds; picking the device in another window moving the
surface to it; a closed window giving the device back with its roster, health
and sessions intact, and a later window drawing it again; and a device no
window draws exporting no frames and typing nothing until a window takes it
back.

## Limits this slice does not lift

- One surface per device, and one device in the foreground, so two windows
  cannot show two workspaces of one device at the same time. That needs the
  workspace, tab and pane selection to be window-scoped, which today lives in
  `Monitor::selected` and in each `Space` and `Tab`.

  Lifted by issue #1620's first slice: `Monitor` now holds a place per drawing
  window (`rex/selection.rs`), and each window resolves its own workspace, tab
  and pane from it. Two windows draw two workspaces of one device at once; the
  tests are `rex/tests/selection.rs`.
- Input and resize ownership transfer when two windows show the same pane is
  therefore not exercised; the slice prevents that state instead of defining
  it. The device still holds one input attachment, which follows the window
  that picked last.
- `single_window` in `menu/devices/add_device/rex.rs` still refused a
  connection request while more than one window was open. The refusal also kept
  several fixtures from reaching a real socket, so slice 1 left it for its own
  change with fixtures that do not depend on it.

  Lifted by g1622 (#1711): the refusal and its `add-device-rex-window` message
  are gone. Add Device, Reopen, launch-open and automatic retry work with more
  than one window open; a closed window releases its hold on every device in
  the fleet, a landing claims the device it connected to rather than the front
  one, and an automatic retry lands in the window holding the device's surface.
- No native or live Rex check was added: no mockup or before/after capture
  applies, because the change is which window draws an existing surface rather
  than a new control.
