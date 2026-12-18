# A51 native Linux acceptance — Fedora 44, Xvfb and niri Wayland (Herdr 1 leg, partial)

The Linux session matrix #321 (`r844`) asks for, in this directory's shape, and
the record A51's `herdr1` leg cites. It is a partial attestation: three of
A51's cells need a person at the window (heard notifications, clipboard by
hand, IME composition through ibus **and** fcitx) and three package/distro
cells were not run, so the leg stays `not_run`.

## Environment

| Field | Value |
| --- | --- |
| Revision | `b663b6f463` (origin/main tip at run time, tree clean; build from a fresh clone at `~/code/spaceport-linux-qual`) |
| Host | `tinyboi`, Fedora 44 Workstation, kernel 7.3.7-200.fc44.x86_64, x86_64, 8 vCPU / 15 GiB |
| Window systems | Owned cookie-protected **Xvfb** (`xorg-x11-server-Xvfb-21.1.26`) for the saved-state and shutdown fixtures; the owner's **niri 26.04** Wayland session (`wayland-1`) for the desktop fixtures |
| Runtime | Herdr `0.9.5` `herdr-linux-x86_64`, 30,285,672 bytes, sha256 `14d9e8bc8b4a9e0118d77c32266f76d461f09b40342eb23752960bd89f59929d`, selected through `HERDR_TEST_BINARY` and digest-checked by each fixture before start |
| Toolchain | rustc 1.100.0 (Fedora 1.100.0-1.fc44); `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`, `HERDR_TEST_TMPDIR=/tmp` |
| Capture tools | `xdotool` 3.20211022.1, ImageMagick 7.1.2.36 (`import`), tesseract 5.5.4, `mesa-vulkan-drivers` 26.2.8 |
| Installed package | `spaceport-20261217.1-1.x86_64` (unsigned preview, built 2026-12-16 18:00, installed 2026-12-17 09:00:21); `/usr/bin/spaceport` sha256 `bf274091e36ced0c3e783ec5eecb939d8f923cfbf952c5814c86ea1c5dcf59a0` |

Build profile and `HERDR_TEST_TMPDIR` match the earlier session-L run
([L1-L2](logs/L1-L2-fedora44-xvfb.log)); the dev profile has debug info off, so
the binaries are not byte-identical to CI's.

## A51's cells

| Cell | Window system | Result | Logs |
| --- | --- | --- | --- |
| Attach / handshake / resize / detach / reconnect on a real desktop | niri Wayland | **pass** — `native_gui_live`: attach to an isolated daemon, 12 verified UI steps, shell output, native resize 52x40 → 86x28, reconnect with persisted state, fresh input after reconnect | [L3](logs/L3-desktop-niri-wayland-20261217.log) |
| Full fixture sweep on a real desktop | niri Wayland | **13 passed, 1 failed** in 236.69 s; the one failure is `native_sidebar`, a host-font metric class (see below) | [L5](logs/L5-sweep-desktop-niri-wayland-20261217.log) |
| X11 saved-state and shutdown fixtures | owned Xvfb | **pass** — `native_saved_state_recovery` 26.04 s, `native_local_shutdown_and_reconnect` 47.69 s, both `complete.txt` | [L1-L2](logs/L1-L2-fedora44-xvfb-20261217.log) |
| Wayland leg (#427) | — | **partial** — the real niri desktop runs above are Wayland; the fixtures' own headless Wayland path is not reachable yet, see "#427 and #430" | [L3](logs/L3-desktop-niri-wayland-20261217.log) |
| Notifications and sound (A21) | niri Wayland | **partial** — `native_notifications` passed (four offline previews at narrow/wide, disabled/delayed policy bypass, inert offline command); no heard notification and no human dismissal pass ran. The session does own `org.freedesktop.Notifications` (DankMaterialShell), so that leg is available on this host | [L3](logs/L3-desktop-niri-wayland-20261217.log) |
| Clipboard under Wayland **and** X11 | — | **not run** — the repository's only clipboard fixture (`tests/support/clipboard_guard.rs`) is macOS-only, and no hand copy/paste ran. `wl-copy`/`wl-paste` and `xclip` are installed, but a scripted round trip is not the user path A51 means | — |
| Terminal input and IME (A11) | — | **not run** — needs a person composing CJK and accented text through ibus *and* fcitx. `ibus` 1.5.34 is installed here; `fcitx`/`fcitx5` are **not** installed, so the fcitx half cannot run on this host as configured | — |
| Package install (`.rpm`) | Xvfb | **pass** — the installed package's own `/usr/bin/spaceport` ran the whole saved-state journey through `SPACEPORT_TEST_GUI`, `complete.txt` present, 73-file evidence tree | [L4](logs/L4-package-saved-state-xvfb-20261217.log) |
| Package install (`.deb`) | — | **not run here** — Fedora 44 has no `apt`; the `.deb` route is qualified by `.github/workflows/linux-preview.yml` on ubuntu-24.04 | — |
| Package install (`.pkg.tar.zst`) | — | **not run** — no Arch-family host was available | — |
| Package identity and signing | — | **observed, unsigned** — the installed RPM reports `Signature : (none)`; G-RELEASE still owns this | [L4](logs/L4-package-saved-state-xvfb-20261217.log) |
| Uninstall cleanliness | — | **not run as a remove** — the installed package's complete file list is recorded as the audit input: `/usr/bin/spaceport`, `/usr/bin/sheprd-acp`, one `.desktop` entry, one icon, five license files, and no systemd user units. A remove-and-audit pass is still owed | [L4](logs/L4-package-saved-state-xvfb-20261217.log) |
| Layout/popup under tiling | niri Wayland | **pass** — `native_application_menus`: painted menu-bar geometry, native clicks and keyboard reachability at two widths | [L3](logs/L3-desktop-niri-wayland-20261217.log) |

Raw receipts for the two Xvfb fixtures and the package run are under
[`_raw/session-l-20261217/`](_raw/session-l-20261217/): `complete.txt`,
`hold.txt`, the phase `*.json` and `*.sha256` receipts, the OCR `-text.txt`
reads, `herdr.sha256`, `xvfb.log`, `spaceport.jsonl` and the start-button TSV.
Only text receipts are committed: the PNG frames and `rejected-tabs.bin`
stayed in the local evidence tree on the host. `cleanup.txt` is written by the
saved-state fixture only; the shutdown fixture records its outcome in
`complete.txt`.

## #427 and #430

**#427** (a Wayland display path for the `live_gui` suite) has a display layer
but no reachable fixture: `tests/live_gui/display_server.rs` already selects a
headless Weston (`SPACEPORT_LIVE_GUI_DISPLAY=wayland`) or Xvfb, and points the
GUI's `WAYLAND_DISPLAY` at its own socket. Both fixtures that own a display
still call `DisplayServer::require_x11` before any capture or input, and that
method's message names #427. Weston is not installed on this host
(`/usr/bin/weston` absent), so even the display half would refuse here. No
fixture was run through the Wayland branch, and this record does not claim one.

**#430** (the earlier run's "menu did not paint" under niri) has an observed
answer: `native_application_menus` passes at `b663b6f463`, alone and inside the
full sweep.

## Session L's rows

Every row session L names ran at this revision; each per-leg record carries the
new run and the halves still owed:

| Row | This session's run | Leg status |
| --- | --- | --- |
| A03 | `L2` fake-`herdr` trap stayed empty through a 32.49 s stopped hold, then the start button reconnected | `not_run` — macOS `M·M6` still owed |
| A09 | `L1` three-launch restore, refusal and cleanup, `complete.txt` | `not_run` — see [A09-herdr1](A09-herdr1.md) |
| A21 | `L3c` notifications fixture on Wayland | `not_run` — heard delivery, Windows and the `core` leg owed |
| A22 | `L2` GUI quit with the daemon surviving it | `not_run` — fresh attach after quit and `M·M6` owed |
| A24 | `L2` stopped card at 640/900, `L3c` offline paths | `not_run` — mutation-while-stopped refusal (`H6`) and the `core` leg owed |
| A53 | `L1` phase receipts across three GUIs on one daemon | `not_run` — the `core` leg owed |

## What this record does not prove

- Any `core` leg: no herdr-core binary for Linux was available on this host,
  so no Core scenario was run at all.
- The human cells A51 names: a heard notification, a hand copy/paste under
  both window systems, IME composition through ibus *and* fcitx.
- A distro-clean package lifecycle: no `.deb`, no `.pkg.tar.zst`, no remove
  and post-remove audit.
- `native_sidebar`'s failure cause. On this host it fails reproducibly with
  `child glyphs clipped` while the host's default sans-serif is `Adwaita Sans`;
  the record states the observation and does not classify it as a product
  defect or a probe defect.
- A Wayland run of the saved-state or shutdown fixtures (see #427).
- The installed package's source revision: the RPM records a version and a
  build date, not a commit.
