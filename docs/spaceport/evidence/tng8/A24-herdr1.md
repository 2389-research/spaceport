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

## 2026-12-17 — the stopped card and the offline paths at `b663b6f463`

Two runs on `tinyboi` ([L1-L2](logs/L1-L2-fedora44-xvfb-20261217.log),
[L3](logs/L3-desktop-niri-wayland-20261217.log)):

- The shutdown fixture's stopped window held `Herdr stopped` with no workspace
  and an empty content area for 32,490 ms, and the card painted its title and
  start action at 640 and 900 (OCR-verified), so the outage is shown as an
  outage rather than as stale content.
- `native_notifications` verified its offline command is inert on Wayland.

Still missing for A24's pass rule: a mutation attempted while stopped being
*refused* with a recorded CLI exit code (`H6`'s
`explicit_socket_shutdown_keeps_attach_only_retry`, which this session did not
run), a saved-file listing showing no transcript under the state directory,
and the `core` leg. The leg stays `not_run`.
