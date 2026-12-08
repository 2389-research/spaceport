# Upstream census — 2026-12-08

Range: `e43c8fd329bbd88dbd2926dec17aac46e2a59ee2` to `83f6c7b64b4c41ab9a4d647d7269c236129d4b86` on `upstream/main`.

Every commit in it is classified the way the 2026-11-30 triage
classified its range: a `fix` or `perf` subject is bug-shaped, `feat` is
a feature, and everything else is skipped. A commit is in scope when at
least one of its paths, renamed `sheprd-` to `spaceport-`, exists in this
tree — the file itself, or a crate we still have. That count is the
port-cost proxy, so fewer paths means a cheaper port. Bug fixes rank by
impact before cost: the subject's words score a crash, panic or data loss
above a wrong or missing thing above any other fix, so a crash spanning
four files still leads a one-file test-gate fix. Items sharing their first
path render as one line with a count, since that path is the batch they
would form, and the clusters table tallies those paths' crates and areas.
The verdict for each area (want, have, diverged, skip) still needs a
reading of the patch; see
[the triage](upstream-snatch-triage-2026-11-30.md).

| what | count |
| --- | --- |
| commits in range | 1,386 |
| merges | 437 |
| bug-shaped (`fix`/`perf`) | 563 |
| bug-shaped in our tree | 434 |
| features (`feat`) | 177 |
| features in our tree | 144 |
| out of scope (no path in our tree) | 162 |
| skipped (not a fix) | 646 |

## In-scope bug fixes (434)

- `1d13e7b21f33ae0527aa2a65cf69fa9d140cf7d1` fix(remote): bound trace writes, reap child on drop, and avoid broker hang — `crates/spaceport-gpui/src/traces/replication.rs`, `crates/spaceport-gpui/src/traces/replication/tests.rs`
- `e966608f3f8ea615810c8001c6693dd5f2549583` fix(chat): fit default-width composer footer labels without truncation — `crates/spaceport-gpui/src/chat/tests/layouts/settings_one_line.rs`, `crates/spaceport-gpui/src/chat/tests/uploads.rs`, `crates/spaceport-gpui/src/chat/view/composer.rs`, `crates/spaceport-gpui/src/chat/view/layout.rs`, `crates/spaceport-gpui/src/chat/view/settings.rs`
- `crates/spaceport-acp/src/session/keep.rs` ×2 — `c75192049a63e9c9adbfc89c14180f020523e5ea` fix(chat): prevent trim-marker panic and history paging…; `35bd442cc80f3bc06c7fbc9ca7839c108d65278c` fix(chat): restore resumed calls' saved output and repo…
- `crates/spaceport-gpui/src/core_terminals/error.rs` ×2 — `a216dcbdef4d2cc15b6e86ea784cb4852f812889` fix(herdr-2): reattach tabs after a core restart; never…; `c6d94bd67b6615b7d506a4fa240610c1dca7ccbe` fix(herdr-2): restart a stale core once when several st…
- `crates/spaceport-client/src/environment.rs` ×2 — `82a8c6599ccf12cb1f61bef9e422291992b20b25` perf(ssh): start ssh by absolute path so it spawns with…; `9ed4ad247cc580f58015b3c45652499d97257951` fix(ssh): stop PATH lookup if a relative entry precedes…
- `9017299ecb772c7c60f02e64c0e92c1b4089e8d9` perf(macos): bypass CAMetalDisplayLink for direct low-latency Metal presentation — `crates/spaceport-gpui/src/metal_latency.rs`
- `daf8724e50a58b6db8c8e8f68ead11c10293177e` fix(i18n): drop the Korean message for reusing a worktree — `crates/spaceport-gpui/locales/ko/worktree-source.ftl`
- `fd527f77ab3c282e532ce9563cf4a851a7358c2f` fix(gpui): clear stale reconnect state in MockPeer::prepare — `crates/spaceport-gpui/src/window/transfers/tests.rs`
- `2bb5acfa0bbb1614af2891af2e9aa9cf0c6d0d7b` fix(chat): drop a stale agent record before a reopened tmux chat starts — `crates/spaceport-acp/src/restore/tmux.rs`, `docs/rich-chat.md`
- `crates/spaceport-gpui/locales/ko/error-local-ports.ftl` ×3 — `3b53ec2a8692d41e10e0425f249080ae2259536a` fix(i18n): drop Korean messages English no longer has; `7145ffaec6e7e3e0942b39c7e162c40984178b47` fix(i18n): drop two Korean messages English no longer h…; `1242a12e56e2b9e2f82750740be76715b169cde1` fix(ci): split endpoint selection submodule and prune s…
- `crates/spaceport-gpui/src/dropdown.rs` ×5 — `5fff144bfe6c859795b2f8aaa3fbe202e3b1239e` fix(ui): fit the dropdown list to its widest row and ce…; `bb1ac6f6076f92f68ce96e0536ae386e65d05db0` fix(ui): size the dropdown list by its widest rows' vis…; `7ba0f1a147124bc166bae8e6e9fef97ca2df8d9d` fix(ui): rank dropdown rows by their width in the list'…; +2 more
- `crates/spaceport-remote/src/server_deploy/cloud_init.rs` ×2 — `804a28304a5087a32ac470ecf168fbe580d843fa` fix: disable droplet SSH password login and reset iOS s…; `1feeaeafbdb20871af77b931885a41f1329707ca` fix: install Node and npm agents unprivileged with SHA-…
- `817bcc1ca5736167bcdedf4a6dc04300c5eba6e3` fix(sidebar): inset rail drop drawer by tab_strip_height and verify clearance — `crates/spaceport-gpui/src/sidebar/host_drop/tests.rs`, `crates/spaceport-gpui/src/window/body.rs`
- `1dc9ff672d69cb14062288f24b77c2d4152f28a7` fix(sidebar): layer collapsed-rail drop drawer above content and below titlebar — `crates/spaceport-gpui/src/sidebar/host_drop/render.rs`, `crates/spaceport-gpui/src/sidebar/host_drop/tests.rs`, `crates/spaceport-gpui/src/window/body.rs`
- `261c9f49fde45c155d3c2f05fb9504092f6b5703` perf(settings): reuse default config when counting modified settings — `crates/spaceport-gpui/src/settings_window/navigation.rs`, `crates/spaceport-gpui/src/settings_window/search.rs`, `crates/spaceport-gpui/src/settings_window/tests/macos_navigation.rs`
- `crates/spaceport-acp/src/agent_auth.rs` ×2 — `2a7dd9f72f96d2c2846c0ceaefc0a0f14f04acc4` fix: harden droplet sudo, agent auth URLs, and Android…; `713bcd8f63c78ae751d94ebeaea0d9820f6c5061` fix: resolve CI rustfmt, clippy, and Kotlin smart-cast…
- `4e2c8c4cfc49cf2ba248ec4674d345702ef0da6c` perf(traces): stop re-reading the year and unchanged transcripts — `crates/spaceport-gpui/src/traces/service.rs`, `crates/spaceport-gpui/src/traces/tests.rs`, `crates/spaceport-gpui/src/traces/tests/activity_cache.rs`
- `6e8b2ebd23dc8d88c025e62d1b29ad9b96ebd5c0` fix(remote): reach relay machines when their first relay never answers — `crates/spaceport-client/src/relay_host.rs`, `crates/spaceport-client/src/relay_host/tests.rs`, `crates/spaceport-client/src/ssh/mux.rs`
- `9f25f70cb25905a68b8e7cbd715d1936f4f89e63` fix(fleet): prefer active updates over stale offered reads across routes — `crates/spaceport-gpui/src/remote_update/batch.rs`, `crates/spaceport-gpui/src/remote_update/window/tests/batch.rs`, `crates/spaceport-gpui/src/settings_window/tests/fleet_updates.rs`
- `crates/spaceport-gpui/src/remote_update.rs` ×2 — `a5671ffc0fc70d19148111e5e1ace12d0b06676d` fix(fleet): prefer fresher reads over stale passive wor…; `cdcb0fc0989512dd135961c35c76564d32554657` fix(fleet): track saved update answer time separately f…
- `aaccaafd0eb5e459bedda01463afebb148cb9f8d` fix(chat): fall back to a login shell when remote sheprd-acp is missing — `crates/spaceport-gpui/src/chat.rs`, `crates/spaceport-gpui/src/chat/core_pane.rs`, `crates/spaceport-gpui/src/chat/core_pane/tests/remote.rs`
- `b48880c6cf4e57e26899190c578056cb38a2e152` perf(chat): pulse the working sign in a view of its own — `crates/spaceport-gpui/src/chat/tests/working.rs`, `crates/spaceport-gpui/src/chat/view/running.rs`, `crates/spaceport-gpui/src/chat/view/working.rs`
- `crates/spaceport-gpui/src/demo/phone.rs` ×3 — `bfd9f319a9ce1243ee7f6051522c3528d9a09849` fix(demo): chunk missed recovery, clear stale phone, sy…; `daa09d7833bc03e29146c0658636bde239f79d59` fix(demo): seal the phone daemon and preserve Linux dis…; `68ea87f7848bd09ea334021b5f09367a93f321ce` fix(demo): keep About first in the app menu and stop a…
- `dc67869d3517dd8392420a5a5bb0462e9ca49500` fix(rex): sync Rex inventory across windows and clear stale tmux OSC status — `crates/spaceport-gpui/src/core_terminals/infos.rs`, `crates/spaceport-gpui/src/core_terminals/rex.rs`, `crates/spaceport-gpui/src/core_terminals/rex/tests.rs`
- `crates/spaceport-gpui/src/menu/settings.rs` ×2 — `ee5e15c8f838b93c94d30d477f712ee8a10f1646` fix(theme): re-resolve stale contrast after async confi…; `d0f79b498a5a2b58e29d8ffc2e5726b8acb3e435` fix(chat): keep the new worktree dialog in step with th…
- `crates/spaceport-core-client/src/reply.rs` ×2 — `07a9a29e559b25948f21e431761e5e83d3ac7e54` fix(notes): keep refused herdr-core notes withdrawable…; `ed5059252c34caa4025c355f810b0048bf950885` fix(notes): keep or withdraw herdr-core notes that were…
- `37317b41b8c651cb51fb17fb4ee214939ea7c28d` perf(ssh): sign in to at most four hosts at once — `crates/spaceport-client/src/ssh/mux/shared.rs`, `crates/spaceport-client/src/ssh/mux/shared/signin.rs`, `crates/spaceport-client/src/ssh/mux/shared/tests.rs`, `crates/spaceport-client/src/ssh/mux/shared/tests/sign_ins.rs`
- `crates/spaceport-gpui/src/control/client/local/demo.rs` ×3 — `60b99b368d7c2f434ebb92d9ed8257a30af62431` fix(demo): never advertise the phone daemon; warn when…; `d46bee62acde0c343539c5f638845ca67d198068` fix(demo): end the phone daemon when the demo app is go…; `9db1a8c4455eb1757b06dbc8625ec5e2cebe146c` fix(demo): wait for quitting demo before relaunching on…
- `crates/spaceport-gpui/src/embed.rs` ×3 — `bf1bae9cce9e54fddbf3a4bb2cc65168343b7505` perf(moonframe): stop rebuilding sidebar rows on every…; `bd64faf1f4f5f157b73edee3533ec0cd57ad1e1d` fix(moonframe): defer right-panel width notifications f…; `62466317995e3214861d78087ec4467e7bf7f381` fix(moonframe): restore body menu bar when a reloaded l…
- `17f6cdff99cb0cccafc4611fd3d8dff56bdde122` fix(sidebar): drop Spaces rows of worktrees removed while the app runs — `crates/spaceport-gpui/src/browser/view.rs`, `crates/spaceport-gpui/src/browser/view/closed_project_prune.rs`, `crates/spaceport-gpui/src/browser/view/closed_project_prune/tests.rs`, `crates/spaceport-gpui/src/browser/view/closed_workspaces.rs`, `crates/spaceport-gpui/src/window/construct.rs`
- `2dc1a5213aacb1d7ab51c0a07cc8ee759881bae1` perf: redraw only when avatars, Git status or quota visibly change — `crates/spaceport-gpui/src/avatars.rs`, `crates/spaceport-gpui/src/avatars/tests.rs`, `crates/spaceport-gpui/src/avatars/tests/reconnect.rs`, `crates/spaceport-gpui/src/avatars/tests/retry.rs`, `crates/spaceport-gpui/src/menu/github.rs`
- `daea870900b8d234b871bdb0d4449796adace7c5` fix(sidebar): keep a dropped sidebar tab in place until the daemon moves it — `crates/spaceport-gpui/src/browser/groups.rs`, `crates/spaceport-gpui/src/sidebar/layout_tests/nested_tab_reorder.rs`, `crates/spaceport-gpui/src/sidebar/render/nested_agents.rs`, `crates/spaceport-gpui/src/sidebar/tab_reorder.rs`, `crates/spaceport-gpui/src/window/tab_drag.rs`
- `4d444cc4b174a8157a805f8fadf35584263a48a1` perf(moonframe): send device load apart from the sidebar state — `crates/spaceport-gpui/moonframe/app/providers/sheprd_device_load/provider.toml`, `crates/spaceport-gpui/src/luau_window.rs`, `crates/spaceport-gpui/src/sidebar/hosted.rs`, `crates/spaceport-gpui/src/sidebar/hosted/devices.rs`, `crates/spaceport-gpui/src/sidebar/hosted/tests/device_disk.rs`, `crates/spaceport-gpui/src/sidebar/hosted/tests/device_gpu.rs`, `crates/spaceport-gpui/src/sidebar/hosted/tests/device_load.rs`
- `crates/spaceport-gpui/src/core_terminals/hosts.rs` ×2 — `653384f109e45c3ffc2f8b706abfc061cc116067` fix(endpoint): expire stale tmux availability and isola…; `06720ede0b33672b17327e86eda456cbc1a1ec9b` fix(details): route core agent menus and prefer saved c…
- `f20f17ce5c1586488100fcdc87ec71bb32665e53` fix(orchestrator): resend a dispatched agent's dropped prompt, on Herdr 2 too — `crates/spaceport-gpui/locales/en-US/error-orchestrator.ftl`, `crates/spaceport-gpui/locales/en-US/error-remote-work.ftl`, `crates/spaceport-gpui/src/i18n/errors/orchestrator.rs`, `crates/spaceport-gpui/src/i18n/errors/remote/work.rs`, `crates/spaceport-gpui/src/i18n/errors/tests/orchestrator.rs`, `crates/spaceport-remote/src/work.rs`, `crates/spaceport-remote/src/work/error.rs`, `crates/spaceport-remote/src/work/output.rs`
- `f8637ace51c1175bcee33157e8d061676d5c46a9` perf(sidebar): draw rows far out of view as placeholders in long lists — `crates/spaceport-gpui/src/sidebar.rs`, `crates/spaceport-gpui/src/sidebar/cull.rs`, `crates/spaceport-gpui/src/sidebar/cull/tests.rs`, `crates/spaceport-gpui/src/sidebar/layout_tests.rs`, `crates/spaceport-gpui/src/sidebar/render.rs`, `crates/spaceport-gpui/src/sidebar/render/lines_under.rs`, `crates/spaceport-gpui/src/window.rs`, `crates/spaceport-gpui/src/window/construct.rs`
- `crates/spaceport-gpui/src/chat/view/machine.rs` ×3 — `be01387d0c14fd4daff709414ca529fada8f0296` fix(machine): fix live VM stream startup races, host ro…; `7e3511829e47e4a089e07aab457b83cde26d0fb6` fix(machine): keep idle VM polls alive and reset previe…; `5755fddd93c037b5a34ee4c9e3df8f3f786976e6` fix(machine): fix live VM clippy lints and cross-platfo…
- `de136f4b70227deb54216265574ae60c7abecb23` fix(automations): fix action input resolution, droplet drops, and sync retry — `crates/spaceport-gpui/src/automations/dispatch.rs`, `crates/spaceport-gpui/src/automations/droplets.rs`, `crates/spaceport-gpui/src/automations/section.rs`, `crates/spaceport-gpui/src/automations/sync.rs`, `crates/spaceport-gpui/src/config.rs`, `crates/spaceport-gpui/src/config/automations.rs`, `crates/spaceport-gpui/src/control/client/hosts.rs`, `crates/spaceport-gpui/src/control/server/hosts/automation.rs`, `crates/spaceport-gpui/src/orchestrator/view/listing.rs`
- `0b17223c9e5ceb878b727a651cfae1b9ea0e356f` perf(hosts): retry and sync each host on its own schedule — `crates/spaceport-gpui/src/agent_favorites.rs`, `crates/spaceport-gpui/src/agent_read.rs`, `crates/spaceport-gpui/src/automations.rs`, `crates/spaceport-gpui/src/device_tags.rs`, `crates/spaceport-gpui/src/endpoint.rs`, `crates/spaceport-gpui/src/endpoint/lifecycle_tests/reconnect_backoff.rs`, `crates/spaceport-gpui/src/lib.rs`, `crates/spaceport-gpui/src/stagger.rs`, `crates/spaceport-gpui/src/text_shortcuts.rs`, `crates/spaceport-gpui/src/traces/replication.rs`
- `crates/spaceport-client/src/lib.rs` ×5 — `7f0bdf6b0e4451b305d48aa31101a2485452951a` fix: harden sidebar host file delivery, atomic publish,…; `ce1ca21e7b6dc983acf55c0911039ff30e43acba` fix(worktrees): keep focus, agent progress, and input r…; `b9a317a97453fcb929deb6525dfba28643f7f1c4` fix(remote): fix Windows build, relay channel budget, a…; +2 more

237 of 277 withheld (`--max 40`).

## In-scope features (144)

- `066478c15df04a1ee5947b690708acb31f0d022b` feat(tmux): reopen chats and shells after Sheprd's tmux server stops — `docs/rich-chat.md`
- `78c9405d8d2197f823ec146b9e8d37d272c0971d` feat(theme): add the PK theme — `crates/spaceport-gpui/src/config/theme.rs`
- `Cargo.lock` ×15 — `997b0c0902e64d2a4ccd07bd8f03228f9b234393` feat(automations): gate steps on AI plan usage with usa…; `ed5cf678b544b571e99f0047d5950efec04569e6` feat(linux): decrypt v11 Chromium cookies via Secret Se…; `ab6298e8413271c7d38a4a03095a2f1653b122d7` feat(automations): run scheduled agents on tmux and fol…; +12 more
- `cd436c976c84d9223602803c3f03899c5cbf5ba4` feat(chat): make text shortcuts popover rows compact one-liners — `crates/spaceport-gpui/src/chat/tests/shortcuts.rs`, `crates/spaceport-gpui/src/chat/view/shortcuts.rs`
- `crates/spaceport-acp/src/context/launch.rs` ×2 — `f856dddda423fdb4c3ad92e80c7f08b5d7d6edca` feat(chat): agents make new worktrees through Sheprd in…; `3057e6e5608eeae5f49033d7fe388df38e37c5ac` feat(chat): allow agents to switch ACP provider and mod…
- `46b41b9f22a87a99a8018eda25df01e35e5a1173` feat(teleport): land work in workspaces the app keeps on other hosts — `crates/spaceport-gpui/src/dispatch/hosts.rs`, `crates/spaceport-gpui/src/menu/teleport.rs`, `crates/spaceport-gpui/src/menu/teleport/tests/kept.rs`
- `crates/spaceport-gpui/locales/en-US/error-orchestrator.ftl` ×3 — `5337cc94ed4edb25b4b0bc60b5cfdf61ef45454c` feat(orchestrator): say when a dispatched agent refuses…; `379bc7670c1809897cbd75247deedf7e4696f153` feat(orchestrator): gather sync problems under a header…; `726284824c0e6ed171f592deaef37ec65cced6dd` feat(orchestrator): dispatch issue and pull request age…
- `8ff858a924c10e5e16d6e2d18089b04fa44ff192` feat(linux): paste copied files from text/uri-list clipboard — `crates/spaceport-gpui/src/window/clipboard.rs`, `crates/spaceport-gpui/src/window/clipboard/linux/tests/current_selection.rs`, `crates/spaceport-gpui/src/window/clipboard/linux/tests/uri_list.rs`
- `d8a959170f535349201e4a01d37ceb87fc22a119` feat(linux): recover connections on network and route changes — `crates/spaceport-gpui/src/endpoint/wake.rs`, `crates/spaceport-gpui/src/endpoint/wake/network_linux.rs`, `crates/spaceport-gpui/src/endpoint/wake/network_linux/tests.rs`
- `218ddbc292278ce3c9f6cdff2375d2855259387b` feat(sidebar): dim sessions untouched for a week — `crates/spaceport-gpui/moonframe/app/mods/worktrees/main.luau`, `crates/spaceport-gpui/src/lib.rs`, `crates/spaceport-gpui/src/project_activity.rs`, `crates/spaceport-gpui/src/sidebar/hosted/devices.rs`
- `2d481001a4f4e849e9da62ccd8391e27332d3cf8` feat(ios): open the chat you are reading in Sheprd on the computer you sit at — `crates/spaceport-gpui/src/core_terminals/phone.rs`, `crates/spaceport-gpui/src/core_terminals/phone/show.rs`, `crates/spaceport-gpui/src/core_terminals/tests/phone.rs`, `crates/spaceport-gpui/src/remote/supervisor/changes.rs`
- `647446da13886b5763e036c1ff4d965a8d64edfa` feat(linux): follow Reduce Motion and pause motion on battery or Power Saver — `crates/spaceport-gpui/src/motion/power.rs`, `crates/spaceport-gpui/src/motion/power/tests.rs`, `crates/spaceport-gpui/src/motion/system.rs`, `crates/spaceport-gpui/src/motion/system/tests.rs`
- `aab16bf5efc25d8de1dc25b51b11b8271422fd71` feat(linux): speak voice replies with local system TTS fallback — `crates/spaceport-gpui/src/voice.rs`, `crates/spaceport-gpui/src/voice/reply.rs`, `crates/spaceport-gpui/src/voice/system.rs`, `crates/spaceport-gpui/src/voice/system/tests.rs`
- `b78d1553dd5ba443c2e5dbd204672226f0e62df7` feat(demo): give the demo's Claude and Codex native chats — `crates/spaceport-gpui/src/demo.rs`, `crates/spaceport-gpui/src/demo/profile.rs`, `crates/spaceport-gpui/src/demo/tests/profiles.rs`, `docs/cli.md`
- `crates/spaceport-gpui/src/control/client/help.rs` ×2 — `c40274892bdd98e730cea4135614d2130591e181` feat(ios): install shared iOS apps over the air through…; `df2f5ade22f013c287a7b7134cfa18aa71388946` feat(worktrees): create worktrees with --yes from SSH h…
- `2eb7844978be8727ea1b59fe81f7f9a578f75d5f` feat(android): install shared Android apps over the air — `AGENTS.md`, `crates/spaceport-gpui/src/control/client/help.rs`, `crates/spaceport-gpui/src/control/client/phone.rs`, `docs/cli.md`, `justfile`
- `45ce785d7a140da79867df23bc1fd3682582cf52` feat(chat): default the tool activity pane to timeline view — `crates/spaceport-gpui/src/chat/tests/tool_pane.rs`, `crates/spaceport-gpui/src/chat/tests/tool_pane_groups.rs`, `crates/spaceport-gpui/src/chat/tool_pane.rs`, `crates/spaceport-gpui/src/chat/view/tool_pane.rs`, `docs/rich-chat.md`
- `crates/spaceport-gpui/locales/en-US/settings.ftl` ×3 — `4e660ebc0be3c644da4747317461958e526b3cb4` feat(settings): start keep awake on launch; `0ebaa938c50cc7d1f165573c69fdf1080baf3400` feat(settings): show Virtual Macs and Fleet in sidebar…; `75f2a7e63795c493d2f813b6a56c5a70ce6f97f5` feat(status-bar): show how many devices are connected,…
- `4e6c071b95240e1eed6a9bebffdb1185c2c527b1` feat(remote): automatically restart an unresponsive remote control daemon — `crates/spaceport-gpui/src/remote/supervisor.rs`, `crates/spaceport-gpui/src/remote/supervisor/heal.rs`, `crates/spaceport-gpui/src/remote/supervisor/heal/tests.rs`, `crates/spaceport-gpui/src/remote/supervisor/tests.rs`, `crates/spaceport-gpui/src/remote/supervisor/tests/heal.rs`
- `assets/icons/README.md` ×2 — `d562a16f608e227d73b5ef02ad9358e49f52b8b5` feat: add a dark macOS app icon; `e2a14e486f5c487d582efe7e9ce9aeb8365a9932` feat(demo): add Try the Demo, sheprd demo commands, and…
- `crates/spaceport-gpui/src/cli/control/phone.rs` ×3 — `d950341b24bb21cd9e7b974ae5b451aa0b9b1962` feat(phone): let agents put text on the phone's clipboa…; `6dba4cd140b2d8829c1acfe8670fdcab5078b315` feat(mobile): show each address's last try and let agen…; `79a7d64d184763642f9f85b6aed0281af687bad1` feat(relay): share a private relay's token from the pho…
- `crates/spaceport-gpui/locales/en-US/chat.ftl` ×4 — `e8a05782746d0f0f294aef1db99db733c3b982ec` feat(chat): preview a long message's text and unfold it…; `88eb4dd13a0576b26db4ef612966d70d1ec5e9d3` feat(chat): show what a waiting command waits for inste…; `55669720f1f05308c91ea478b2af7da118a6c8c7` feat(machine): stream live VM sessions in ACP chat and…; +1 more
- `303f24ad0fdab3dbfba88e1b80023d550daafac3` feat(details): file counts, commit graph and resizable panes — `crates/spaceport-gpui/moonframe/app/main.luau`, `crates/spaceport-gpui/moonframe/app/mods/details/main.luau`, `crates/spaceport-gpui/moonframe/app/providers/material/material.py`, `crates/spaceport-gpui/moonframe/app/providers/material/provider.toml`, `crates/spaceport-gpui/src/luau_window/details.rs`, `crates/spaceport-gpui/src/luau_window/details/tests.rs`
- `44f6bb4718e1706593035e4c6f54a5346b568aed` feat: stream provider-agnostic live cloud-init progress during deploy — `crates/spaceport-gpui/src/settings_window/pages/server_deploy/render.rs`, `crates/spaceport-remote/src/server_deploy.rs`, `crates/spaceport-remote/src/server_deploy/api.rs`, `crates/spaceport-remote/src/server_deploy/cloud_init.rs`, `crates/spaceport-remote/src/server_deploy/error.rs`, `crates/spaceport-remote/src/server_deploy/tests.rs`
- `crates/spaceport-gpui/locales/en-US/remote-share.ftl` ×2 — `4a4b3278340a050091d846c7adc53c9cbd623f54` feat(share): choose 15 min, 1, 6 or 12 hours, or a cust…; `875487202b5d571ccf6a7f4005f571eca7cf7a6c` feat(share): share sessions from connected remote hosts…
- `4d07f6a902c075317d7e0ab3701aa3cb4ea5699d` feat(tmux): build tmux terminals by default, hidden when a build lacks them — `README.md`, `crates/spaceport-acp/Cargo.toml`, `crates/spaceport-gpui/Cargo.toml`, `crates/spaceport-gpui/src/menu/worktree_backend.rs`, `crates/spaceport-gpui/src/menu/worktree_tests/backend.rs`, `justfile`
- `5130481381bd4489758a99f6b350b8a29d28bb29` feat(details): colorize Files and Git Changes rows with built-in file icons — `crates/spaceport-gpui/moonframe/app/components/spaceport-file-icon.luau`, `crates/spaceport-gpui/moonframe/app/mods/details/main.luau`, `crates/spaceport-gpui/moonframe/app/style.luau`, `crates/spaceport-gpui/src/luau_window/details.rs`, `crates/spaceport-gpui/src/luau_window/details/tests.rs`, `crates/spaceport-gpui/src/luau_window/tests/details.rs`
- `ebddcfa3a569095be3b1901b8850d2ffea99f1ee` feat(sidebar): keep busy progress moving, and show it while worktrees are made — `crates/spaceport-gpui/src/menu/workspace/creations/answer.rs`, `crates/spaceport-gpui/src/menu/workspace/creations/row.rs`, `crates/spaceport-gpui/src/menu/workspace/creations/tests.rs`, `crates/spaceport-gpui/src/sidebar.rs`, `crates/spaceport-gpui/src/sidebar/progress.rs`, `crates/spaceport-gpui/src/sidebar/progress/tests.rs`
- `6d2b150ce4a6ea634eeead7f27d04d65a886cffe` feat(remote): show loaders and poll faster during nearby pairing — `crates/spaceport-gpui/src/menu/devices/nearby/render.rs`, `crates/spaceport-gpui/src/progress.rs`, `crates/spaceport-gpui/src/remote/dialog.rs`, `crates/spaceport-gpui/src/remote/dialog/body.rs`, `crates/spaceport-gpui/src/remote/dialog/link.rs`, `crates/spaceport-gpui/src/remote/dialog/relays.rs`, `crates/spaceport-gpui/src/remote/dialog/tests/nearby_code.rs`
- `72cec7aef5862f38a5e528b11fe68961f7e73bb5` feat: hold Edge Lighting and animations still under macOS Reduce Motion — `Cargo.toml`, `crates/spaceport-gpui/README.md`, `crates/spaceport-gpui/src/app.rs`, `crates/spaceport-gpui/src/motion.rs`, `crates/spaceport-gpui/src/motion/system.rs`, `crates/spaceport-gpui/src/window/edge_light.rs`, `crates/spaceport-gpui/src/window/edge_light/tests.rs`
- `crates/spaceport-gpui/locales/en-US/error-chat.ftl` ×2 — `b0eedfeda4f2b53cec1a2d84bfb4e1d59e16a980` feat(status-bar): show pending tab operations and clari…; `4eccb347874459d127e47e886e577fb4cdf8a567` feat(chat): start a chat with a brief on SSH, cloud, an…
- `d7fd5f261037ad8b25a415b5bbdd6962442582f4` feat(fleet): automatically merge connected SSH machines into your fleet — `crates/spaceport-gpui/src/fleet.rs`, `crates/spaceport-gpui/src/fleet/flows.rs`, `crates/spaceport-gpui/src/fleet/join.rs`, `crates/spaceport-gpui/src/fleet/plain.rs`, `crates/spaceport-gpui/src/fleet/tests.rs`, `crates/spaceport-gpui/src/fleet/tests/auto_merge.rs`, `crates/spaceport-gpui/src/fleet/tests/join.rs`
- `2b026953b8cf0598a036c50e0cf35fa55642283c` feat(devices): discover and add hosts from other connected hosts through relays — `crates/spaceport-gpui/locales/en-US/devices-nearby.ftl`, `crates/spaceport-gpui/src/menu/devices/nearby.rs`, `crates/spaceport-gpui/src/menu/devices/nearby/fleet/tests.rs`, `crates/spaceport-gpui/src/menu/devices/nearby/hosts.rs`, `crates/spaceport-gpui/src/menu/devices/nearby/hosts/tests.rs`, `crates/spaceport-gpui/src/menu/devices/nearby/render.rs`, `crates/spaceport-gpui/src/menu/devices/nearby/tests.rs`, `crates/spaceport-gpui/src/remote/nearby/desktop.rs`
- `7ed71140bf0e6332c39d6ea1d0ee7da3e382da2d` feat(linux): support native performance harness input dispatch on X11/XWayland — `crates/spaceport-gpui/PERFORMANCE.md`, `crates/spaceport-gpui/src/app.rs`, `crates/spaceport-gpui/src/cli.rs`, `crates/spaceport-gpui/src/cli/tests.rs`, `crates/spaceport-gpui/src/performance.rs`, `crates/spaceport-gpui/src/performance_native_linux.rs`, `crates/spaceport-gpui/src/performance_native_linux_tests.rs`, `crates/spaceport-gpui/tests/performance_gui.rs`
- `c5e219343bcf2ecc57bd11dbdc64f373e47b5503` feat(linux): render PDF and video thumbnails for chat attachments — `crates/spaceport-gpui/src/chat/tests/file_links/thumbnails.rs`, `crates/spaceport-gpui/src/chat/view/files.rs`, `crates/spaceport-gpui/src/chat/visual/thumbnail.rs`, `crates/spaceport-gpui/src/chat/visual/thumbnail/error.rs`, `crates/spaceport-gpui/src/chat/visual/thumbnail/linux.rs`, `crates/spaceport-gpui/src/chat/visual/thumbnail/tests.rs`, `crates/spaceport-gpui/src/chat/visual/thumbnail/tests/linux.rs`, `crates/spaceport-gpui/src/window/file_links.rs`
- `ec80e23b71c7089f48d03e72d87956d69071a9a9` feat(mods): name each workspace's keeper and each tab and agent's backend — `crates/spaceport-gpui/locales/en-US/error-mods.ftl`, `crates/spaceport-gpui/src/core_terminals/tabs.rs`, `crates/spaceport-gpui/src/core_terminals/tests/kept_checkouts.rs`, `crates/spaceport-gpui/src/mods/render.rs`, `crates/spaceport-gpui/src/mods/state.rs`, `crates/spaceport-gpui/src/mods/tests/example.rs`, `crates/spaceport-gpui/src/mods/tests/state.rs`, `crates/spaceport-gpui/src/mods/tests/worker.rs`
- `crates/spaceport-gpui/config-gpui.example.toml` ×6 — `17be306f3f66c3b5922122c23ae2b5dfbe49edf5` feat(power): hold motion still on battery or in Low Pow…; `8e14bd3182f8b4c90384203e9136a9fa31184a58` feat: switch Edge Lighting off in Indicators; `a9db4915ee48228df7b8de7988f80e905d464416` feat(updater): automatically install app updates by def…; +3 more
- `crates/spaceport-gpui/locales/en-US/settings-fleet.ftl` ×2 — `4a4677df7bc7adbb85d31a87ff3b9ff75de49162` feat(fleet): put Fleet first, show host versions, and c…; `cec4797d5f4b974a29022058734b69287aea27ca` feat(settings): allow restarting local and fleet daemon…
- `a1731cde1149adcfa997deba9b01804c3443f1bd` feat(chat): keep a chat's working spinner while its shells still run — `crates/spaceport-chat-protocol/src/model.rs`, `crates/spaceport-chat-protocol/src/tests/activities.rs`, `crates/spaceport-gpui/src/chat/tests/running.rs`, `crates/spaceport-gpui/src/sidebar/agents.rs`, `crates/spaceport-gpui/src/sidebar/agents/running.rs`, `crates/spaceport-gpui/src/sidebar/agents/running/tests.rs`, `crates/spaceport-gpui/src/sidebar/render/agent_rows.rs`, `crates/spaceport-protocol/src/wire.rs`, `crates/spaceport-protocol/tests/agent_status.rs`
- `crates/spaceport-gpui/README.md` ×9 — `db703e7820ef8b6f18746d1cec66a000c70ac630` feat(voice): add Gemini voices and start speech sooner…; `a46661b11ac1f22d7c03dee295194b3090ee2f8e` feat(linux): read system accent color from Freedesktop…; `d6617ec9e56a5d89829e15808f8d01618ed130ab` feat(devices): replace host sheet pause checkbox with h…; +6 more

43 of 83 withheld (`--max 40`).

## Clusters (17)

| area | fixes | upstream shas |
| --- | --- | --- |
| `crates/spaceport-gpui` | 370 | 370 |
| `crates/spaceport-acp` | 36 | 36 |
| `crates/spaceport-client` | 34 | 34 |
| `docs` | 22 | 22 |
| `crates/spaceport-remote` | 21 | 21 |
| `Cargo.lock` | 13 | 13 |
| `crates/spaceport-chat-protocol` | 12 | 12 |
| `crates/spaceport-core-client` | 8 | 8 |
| `crates/spaceport-control-protocol` | 7 | 7 |
| `crates/spaceport-terminal` | 4 | 4 |
| `Cargo.toml` | 2 | 2 |
| `flake.nix` | 2 | 2 |

5 of 17 areas withheld.

<details>
<summary>Out of scope and skipped (808 commits)</summary>

Out of scope: bug fixes and features whose paths the fork no longer has —
a deleted crate, or a product family (mobile, relay, worktrees) removed at
the fork point.

Skipped, not a fix: the subject prefix is not `fix` or `perf`.

| why | count |
| --- | --- |
| no conventional prefix | 426 |
| test | 102 |
| docs | 37 |
| chore | 33 |
| ci | 23 |
| refactor | 18 |
| build | 3 |
| style | 3 |
| revert | 1 |

</details>
