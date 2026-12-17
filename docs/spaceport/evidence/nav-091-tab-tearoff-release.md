# NAV-091 tab tear-off: does a release outside the window reach `release_tab_drag`

Check of the `native-checks` row NAV-091 (`decided-changes.md` on `docs/behavior-spec`: "run tab
tear-off by hand on macOS, X11 and Wayland once a desktop is free; fix only the platforms where a
release outside the window does not end the drag"). Base `5587c243c2`, rustc 1.100.0, macOS arm64.

**No platform failed, so no behaviour changed.** The check below is a code check of the GPUI
backends plus a headless test at the app's own seam. It is **not** a hand drag: nobody drove a real
mouse here, and the X11 and Wayland answers are read from the backends, not run on a compositor.

## The seam

A tab tears off when a `MouseUp` reaches `SpaceportWindow::release_tab_drag`
(`crates/spaceport-gpui/src/window/tab_drag.rs:415`) while the drag is carried past the window's
edges. The window, not the strip, takes that release: `tab_drag_listeners` registers
`window.on_mouse_event` for `MouseUpEvent` in the capture phase
(`crates/spaceport-gpui/src/window/tab_strip.rs:279`), so the event is offered to the window before
anything under the pointer. Whether the pointer is outside comes from the last mouse move, measured
against `window.viewport_size()` (`tab_drag.rs:367`); the release itself only has to arrive.

`move_tab_drag` also ends a drag on a move with no button held (`tab_drag.rs:359`, "A release
outside the window never reaches the strip"). That branch is the fallback for a lost release: it
drops the drag without opening a window.

## Per platform

| Platform | Release outside the window reaches `release_tab_drag` | Why |
| --- | --- | --- |
| macOS | Yes | AppKit sends `mouseDragged:` and `mouseUp:` to the view that took `mouseDown:` for the whole press, wherever the pointer goes; both are registered on GPUI's content view (`gpui_platform_macos-0.3.0/src/window.rs:131,171`) and turned into GPUI events from `locationInWindow` with no bounds filter (`events.rs:180-200`). The card's own window ignores mouse events, so it cannot take the drop (`crates/spaceport-gpui/src/window/tab_float.rs:128`). |
| X11 | Yes | The X server's implicit passive grab on `ButtonPress` keeps motion and release with the pressing window. GPUI dispatches `XinputMotion` as `MouseMove` with the held button (`gpui_platform_linux-0.3.0/src/linux/x11/client.rs:1343-1390`) and `XinputButtonRelease` as `MouseUp` to that window (`client.rs:1318-1336`), keeping coordinates outside the window rather than clamping them. |
| Wayland | Yes, by protocol | While a button is held the pointer keeps its focus (the implicit grab `wl_data_device.start_drag` relies on), so no `wl_pointer.leave` arrives mid-drag. GPUI dispatches `Motion` with surface-local coordinates that may fall outside the surface (`client.rs:2480`) and `Button Released` as `MouseUp` (`client.rs:2615`). Not run on a compositor here. |

## What was run

```sh
cargo test --locked -p spaceport-gpui --bin spaceport -- window::tab_strip::tests::tear_off
```

Result: 18 passed, 0 failed.

| Test | Proves |
| --- | --- |
| `a_tab_dropped_outside_the_window_opens_in_a_new_one` | A release past the window's edges, dispatched through the window's mouse listeners, opens the tab in a new window |
| `a_tab_carried_out_of_the_window_waits_for_its_release` (new) | Leaving the window does not end the drag: the tab stays carried there and only the release out there tears it off |
| `a_tab_dropped_inside_the_window_tears_nothing_off` | A release inside the window tears nothing off |

The new test fails if the app stops treating a position past the viewport as outside: forcing
`outside` false in `move_tab_drag` fails it along with 15 of the other tear-off tests.

## Still open

- A hand drag on a real desktop, macOS included, has not been done. The decision asks for one; this
  check narrows it to "the release arrives", which is what the app had no proof of.
- A Wayland compositor that sent `wl_pointer.leave` mid-press would clear GPUI's pointer focus
  (`client.rs:2463`), the release would never arrive, and `tab_drag.rs:359` would end the drag
  without a tear-off. No compositor here was tried; no fix was made, per the decision to keep the
  behaviour as it is.
- The behaviour row itself lives on `docs/behavior-spec`, which this branch does not change.
