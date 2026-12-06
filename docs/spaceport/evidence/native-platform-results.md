# Native platform results: development fork

This is the observed native desktop state, not a release qualification. Test
processes used isolated fixture paths. Earlier fixture checks did not change any installed package, personal daemon,
installed Core or real tailnet.

| Platform | Native evidence | Open gate |
| --- | --- | --- |
| macOS | The pinned upstream and initial fork both launched fixture windows; `native_sidebar` failed on Orca's 79.47071 px glyph advance in a 79 px box, though the glyph was unclipped ([baseline](t00-baseline.md), [upstream log](t00-upstream-native-sidebar.log), [fork log](t00-native-sidebar.log)). A later fork run with a one-device-pixel tolerance passed 72 Classic frames, Superset, Orca, Minimal and dialog checks, then failed at decoy activation (`key=false`, `resized=true`, `app_active=false`, `app_hidden=false`) ([follow-on log](t03-native-sidebar-tolerance.log)). At `c3cfdf82`, the isolated `native_pages` fixture also launched but failed before page input because its window never became active ([page fixture](t11-native-pages-activation.md)). The diagnostic run found a visible regular-policy window while `loginwindow` held the foreground. | Run on an unlocked idle desktop, compare pinned upstream activation, then rerun retained Core workspace, chat, input, notification, package and updater scenarios in the final app. |
| Windows | No native Spaceport run. Source and cross-platform tests cannot prove the named pipe, launcher, input, notifications or package/update behavior. | A50 and package/identity scenarios not run. |
| Linux | Two native fixtures ran under their own cookie-protected Xvfb display (X11 protocol) on a developer Fedora 44 machine at `8c94dd66f9` (2026-12-06): `native_saved_state_recovery` passed in 9.86 s (A09) and `native_local_shutdown_and_reconnect` passed in 39.01 s (A22), each against the digest-verified Herdr 0.9.5 Linux binary with a complete evidence tree ([session-L log](tng8/logs/L1-L2-fedora44-xvfb.log), [A09 record](tng8/A09-herdr1.md), [A22 record](tng8/A22-herdr1.md)). Both legs stay `not_run`; the records say what they do not prove. | Wayland run, the user-desktop rows (A03, A21, A24, A53), the `core` leg, and package/identity scenarios not run. A51 remains open. |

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
