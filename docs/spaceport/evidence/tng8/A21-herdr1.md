# A21 desktop notifications — Linux and Windows captures (Herdr 1 leg, partial)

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

## Windows capture, 2026-12-17 (session `W`, CI)

The same fixture ran on the `windows-native` job, which is session `W`'s
machine. This is the third platform whose own notification surfaces are
attested; the delivery leg is still unproven, and here for a different reason
than on Linux (WinRT toasts, not D-Bus).

| Field | Value |
| --- | --- |
| Revision | `0103c49283e893f3659b98da0587829f872d6ccb` (merge of PR #1170, `main`) |
| Run | [50109061521](https://github.com/2389-research/spaceport/actions/runs/50109061521), `push` to `main`, 2026-12-17 |
| Jobs | `Windows native GUI (windows-2025)` job `154501265033`, runner `blacksmith-4vcpu-windows-2025`; `Windows native GUI (windows-11-arm)` job `154501265077`, runner label `windows-11-arm` (GitHub-hosted image `windows-11-vs2026-arm64` `20261213.244.1`, Windows 11 `10.0.26200`, x64-emulated Herdr) |
| Runtime | Herdr `0.9.5`, asset `herdr-windows-x86_64.zip`, sha256 `d2c6c9c971c43a0bfdde8c692a9a1a7a45c3e4807cd01ae45662b4734fac1cbf` (the `scripts/install-herdr-windows.py` pin at that commit) |
| Command | `cargo test --locked -p spaceport-gpui --features integration-test --test live_gui -- --ignored --nocapture --test-threads=1` |
| Result | `native_notifications` **passed on both runners**, printing `NOTIFICATIONS native PASS: all four offline previews drawn at narrow/wide sizes; disabled/delayed policy bypass and inert offline command verified` |
| Logs | [`logs/W-windows-native-2025.log`](logs/W-windows-native-2025.log), [`logs/W-windows-native-11-arm.log`](logs/W-windows-native-11-arm.log) |

The sibling job `Windows check (windows-2025, default)` (job `154501265068`)
also ran the Windows-only toast code through its unit tests, and they passed
natively:

- `window::system_notifications::toast::tests::a_click_opens_the_notification_link_and_text_stays_text`
  — builds the toast XML through WinRT's `XmlDocument`, and checks the
  `spaceport://notification?tag=…` launch link parses back to the same tag,
  that title/body text is escaped rather than markup, and that the audio
  element is silent.
- `window::system_notifications::toast::tests::tags_fit_windows_limit_and_stay_stable`
  — Windows' 16-character tag limit, with stable tags per target.
- `window::system_notifications::handler::tests::protocol_toasts_require_the_current_executable_as_the_handler`
  — the `spaceport://` handler is this executable, else GPUI's own toasts post.

Log: [`logs/W-windows-check-2025-summary.log`](logs/W-windows-check-2025-summary.log).

### What the Windows capture still does not prove

The fixture draws the app's four previews (needs-attention, finished,
update-installed, custom) at 360x240 and 1200x780 and checks that an offline
preview bypasses the disabled/delayed policy and that the offline notification
command neither navigates nor steals focus. It never posts a toast to the
shell. Nothing in either job shows a banner appearing in the notification
centre, a person dismissing one, a click on a *delivered* toast reaching the
app through protocol activation, the taskbar badge, a sound, or notifications
stopping when the app exits. The unit tests above prove the toast document and
the handler check; they do not prove Windows displays the result — an unpackaged
app's toasts are dropped without the `AppUserModelId` its `prepare()` registers
and the Start-menu shortcut the installer creates, and neither the tests nor
the fixture go through `prepare()` on a real notification centre. Per-workspace
and per-agent preference routing was not exercised on Windows either. The leg
stays `not_run`.
