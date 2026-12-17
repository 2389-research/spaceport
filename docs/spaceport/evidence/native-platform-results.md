# Native platform results: development fork

This is the observed native desktop state, not a release qualification. Test
processes used isolated fixture paths. Earlier fixture checks did not change any installed package, personal daemon,
installed Core or real tailnet.

| Platform | Native evidence | Open gate |
| --- | --- | --- |
| macOS | The pinned upstream and initial fork both launched fixture windows; `native_sidebar` failed on Orca's 79.47071 px glyph advance in a 79 px box, though the glyph was unclipped ([baseline](t00-baseline.md), [upstream log](t00-upstream-native-sidebar.log), [fork log](t00-native-sidebar.log)). A later fork run with a one-device-pixel tolerance passed 72 Classic frames, Superset, Orca, Minimal and dialog checks, then failed at decoy activation (`key=false`, `resized=true`, `app_active=false`, `app_hidden=false`) ([follow-on log](t03-native-sidebar-tolerance.log)). At `c3cfdf82`, the isolated `native_pages` fixture also launched but failed before page input because its window never became active ([page fixture](t11-native-pages-activation.md)). The diagnostic run found a visible regular-policy window while `loginwindow` held the foreground. | Run on an unlocked idle desktop, compare pinned upstream activation, then rerun retained Core workspace, chat, input, notification, package and updater scenarios in the final app. |
| Windows | No native Spaceport run. Source and cross-platform tests cannot prove the named pipe, launcher, input, notifications or package/update behavior. | A50 and package/identity scenarios not run. |
| Linux | The same machine also ran the full live_gui suite on its real desktop — Fedora 44, **niri 26.04 (Wayland, tiling)** — at `29e9d3b05f`: 8 passed, 6 failed in 17.95 s. `native_gui_live` completed the whole interaction journey inside a compositor-managed tile (attach, 12 UI steps, shell I/O, verified native resize, reconnect with persisted state, input pipeline, external workspace push, second window), and `native_notifications` passed its offline previews and policy paths ([desktop record](tng8/logs/L3-desktop-niri-wayland.log); [A21](tng8/A21-herdr1.md), [A24](tng8/A24-herdr1.md)). The six failures are triaged in that record: two fontconfig-probe tolerance gaps (#428), a tiling-geometry fixture assumption (#429), one deliberately unclassified menu-paint question (#430), and two stale-evidence-dir reruns that passed green immediately after. The A09/A22 Xvfb fixtures re-ran green the same day (9.54 s / 38.88 s). **Rerun 2026-12-17** on the same niri desktop at `87b81edab` plus PR #1183's fixture commit `362e64142`, with `DISPLAY`/`WAYLAND_DISPLAY` exported ([L5](tng8/logs/L5-niri-desktop-suite-20261217.log)): **13 passed, 1 failed** — `native_gui_live` (10.42 s), `native_application_menus` (15.75 s), the three `native_input_shutdown_*` fixtures, `chat_start::native_chat_start_errors`, `native_local_controls`, `native_notifications`, `native_shared_settings_fallback`, `preview_branding`, `native_sidebar_probe_failure_exits_without_aborting` and the Xvfb `saved_state`/`shutdown` filters all passed; `native_sidebar` fails only on the #428 font-probe class (the glyph ink reaches ~2.2 px above the label mask in this host's fontconfig face). The A21 D-Bus delivery leg ran against the real session bus ([A21](tng8/A21-herdr1.md)). | `native_sidebar` font probe on this host, the `core` leg, native clipboard matrix (macOS-gated), native screenshots (Linux GPUI has no `render_to_image`), the Wayland `L1`/`L2` runs (need `weston`), and package/identity scenarios. A51 remains open. |

The private pinned-Core macOS tests under T00/T02/T03/T05 exercise real Core
processes and local/fixture remote methods, but they do not open the final
Spaceport desktop UI. A49–A51 remain `not_run` as complete acceptance cases;
G-PLATFORM remains open. The current branch has ongoing source removals, so
these earlier native results do not qualify the later code revisions.
Doctor Biz also [reports successful live remote terminal use](user-remote-terminal-smoke-20261109.md).
That report covers connection and interactive input/output in the user's setup;
its executable/runtime identities were not captured, so it does not qualify a
specific candidate or close the complete platform scenarios.
The [decoy activation audit](t11-sidebar-activation-audit.md) narrows the
earlier failure to an inactive AppKit test process and records the missing
upstream comparison. The newer page fixture found a visible, regular-policy
window while `loginwindow` was frontmost. This does not classify the cause or
close A49.

## D61 macOS signed preview

[Preview `20261109.1`](t12-macos-signed-preview.md) and the later
[chat-lifecycle preview `20261110.1`](t12-macos-preview-20261110.1.md) record actual arm64 debug
Developer ID apps and DMGs, accepted by Apple notarization with stapled tickets
and Gatekeeper acceptance. The exact shipped executables passed CLI smoke
from a read-only DMG mount. This is packaging/signing evidence, not a native GUI
journey or installation: no final preview window was launched. The earlier UI
activation results above still apply only to their named revisions. Windows
signing was deferred for this task; the full platform gates remain open.

The later preview's actual signed adapter also passed the two isolated Core
process/protocol fixtures (permissions and detach/reconnect). Those use a fixed
ACP peer, not a native app journey or real provider agent. Neither signed
preview was installed or launched as a GUI in this phase.
