# A24 offline behavior — Linux desktop fixture (Herdr 1 leg, partial)

Session `L` ([desktop record](logs/L3-desktop-niri-wayland.log)). Partial
attestation; the leg stays `not_run` until the sheet's remaining halves run.

## What ran

| Field | Value |
| --- | --- |
| Revision | `29e9d3b05f` |
| Runtime | Herdr `0.9.5` `herdr-linux-x86_64` via `HERDR_TEST_BINARY`, digest-verified |
| Command | `just test-gui ~/qualification/herdr` (live_gui suite, serial, real desktop) |
| Machine | Fedora 44, niri 26.04 (Wayland, tiling), host `tinyboi` |
| Result | `native_notifications` **passed**, including the offline half: all four offline previews drawn at narrow/wide sizes and the offline command verified inert; `native_gui_live` also **passed**, showing reconnect with persisted state and a re-verified input pipeline after the connection came back |

## What this record does not prove

A24's full scenario (a daemon that disappears mid-session, stale-projection
suppression across a restart — the A53 rule) ran only through the fixture's
own offline/reconnect steps. The `core` leg has not run.
