# A21 desktop notifications — Linux desktop fixture (Herdr 1 leg, partial)

Session `L` ([desktop record](logs/L3-desktop-niri-wayland.log)). Partial
attestation; the leg stays `not_run` until the sheet's remaining halves run.

## What ran

| Field | Value |
| --- | --- |
| Revision | `29e9d3b05f` |
| Runtime | Herdr `0.9.5` `herdr-linux-x86_64` via `HERDR_TEST_BINARY`, digest-verified |
| Command | `just test-gui ~/qualification/herdr` (live_gui suite, serial, real desktop) |
| Machine | Fedora 44, niri 26.04 (Wayland, tiling), host `tinyboi` |
| Result | `native_notifications` **passed**: all four offline previews drawn at narrow/wide sizes; disabled/delayed policy bypass and the inert offline command verified |

## What this record does not prove

A21's pass rule also covers real delivered notifications against a desktop
notification daemon and the user's dismissal flow; this run verified the app's
own notification surfaces and policy paths, not the D-Bus delivery leg. The
`core` leg has not run.

## 2026-12-17 — the same fixture at `b663b6f463`

`native_notifications` ran alone on the owner's niri 26.04 Wayland session:
**1 passed, 0 failed** in 4.97 s, `NOTIFICATIONS native PASS: all four offline
previews drawn at narrow/wide sizes; disabled/delayed policy bypass and inert
offline command verified` — [L3 log](logs/L3-desktop-niri-wayland-20261217.log).
It also passed inside the full 14-fixture sweep
([L5](logs/L5-sweep-desktop-niri-wayland-20261217.log)).

Still owed, unchanged: a heard notification and a dismissal pass against the
session's notification service (this host's niri session does own
`org.freedesktop.Notifications`, so only a person is missing), the Windows run
and the `core` leg. The leg stays `not_run`.

## D-Bus delivery leg (2026-12-17)

See [`logs/L4-niri-wayland-desktop-20261217.log`](logs/L4-niri-wayland-desktop-20261217.log).
An isolated Herdr 0.9.5 daemon and a Spaceport app attached over `--socket`,
with `[ui.toast] delivery = "system"` in the app's view settings (local
`notifications.enabled` default `false`), posted one
`org.freedesktop.Notifications.Notify` per spaced `herdr notification show` on
the real session bus: `app_name "Spaceport"`, the sent title and body, the
`default` action. None was posted while the host was muted
(`spaceport host mute local`), one after unmute, and none after
`spaceport app quit`. Two shows under ~0.5 s apart produced one Notify.

Still not proved: a workspace- or tab-scoped mute of a `NeedsAttention` or
`Finished` notice (those need a detected agent in a pane; the custom notice
carries no workspace or pane — a device mute does hold it back and is what the
table tests), and the `core` leg.
