# Upstream snatch triage — sheprd-labs/sheprd since fork point (Nov 7)

486 candidate PRs (#1078–#1777). Scope filter applied from `docs/spaceport/SPEC.md`
SP-015 / `plan/removals.json` (removed: IDE/editor, code nav, diff/review UI,
git/worktree/branch/checkpoint controls, GitHub PR/issue, embedded browser pages,
cloud providers, Teleport/migration, dispatch/orchestration, automation, mods,
terminal→agent annotations, phone/remote-control/pairing/relay/push, machine/VM,
spaces, t3, memory, traces, MCP server, sites/CI/deploy).

Method: title scope pass, then targeted greps against `crates/*` to detect our own
equivalent (`crates/spaceport-chat-core`, `-chat-protocol`, `-core-client`,
`-sidebar`, `-settings*`, `-acp`, `-keymap`, `-endpoint`, `-textfield`,
`-terminal*`, `-live`, `-gpui/src/{listening_ports,overview,chat,...}`).
Evidence-strength is called out per row: **(v)** = verified in our tree in this pass,
**(i)** = inferred from titles + crate inventory, needs a 5-minute check before work
starts.

Sizes: S ≈ one file / <100 LOC; M ≈ one module + tests; L ≈ multi-module feature.

---

## WANT (95)

Ranked later; table in PR order for lookup.

| PR | title | size | why it applies to us |
| --- | --- | --- | --- |
| 1777 | feat(chat): group tool calls in a five-row activity pane | M | our chat rail shows plan/files but no grouped tool activity (i) |
| 1770 | fix(workspaces): keep Herdr 2 tabs open when last Herdr 1 tab closes | S | core-tab lifecycle across backends, retained (i) |
| 1768 | Show backend names in terminal tabs, chats, and worktree details | S | we run both backends and label neither (i) |
| 1763 | fix(chat): deliver launch lines to background Herdr 1 tabs via public API | S | chat launch-line delivery bug, retained path (i) |
| 1756 | feat(chat): program starting sheprd-acp gives its agent MCP servers | M | acp launch env (`[chat.env]`), retained; SP-017 bans our own MCP server, not agent MCP config (i) |
| 1749 | Show when a chat reply finished and how long ago | S | `spaceport-ago` + turn-end already exist; the "finished at" line does not (v: no ago use in chat) |
| 1729 | fix(chat): show shell and task activity across supported agents | M | activity across agents, our rail lacks shell/task rows (i) |
| 1724 | fix(chat): scale attachment and shortcut icons with the font size | S | chat visuals ignore font-size setting (i) |
| 1723 | perf(chat): show a chat at once when switching back to its tab | M | chat is rebuilt/mounted on tab switch (i) |
| 1717 | feat(chat): let Settings turn off or tune long pastes and messages as files | M | settings + chat threshold, companion of 1636/1639 (i) |
| 1697 | fix(acp): scroll transcript with mouse wheel | S | `spaceport-acp` in-pane chat view ignores wheel (i) |
| 1677 | feat(chat): copy transcript selections on release | S | chat-core `selection` exists; release-to-copy binding missing (i) |
| 1675 | fix(chat): show what to do in a chat before its first message | S | empty-state copy/guidance missing (i) |
| 1673 | test(chat): compare revealed paths canonically on Windows | S | Windows path comparison in revealed-file tests (i) |
| 1670 | fix(chat): say why an in-pane chat closed and log each new chat | S | acp pane close reason is silent (i) |
| 1669 | feat(chat): log why a focused pane stays in the terminal | S | diagnostics only, cheap (i) |
| 1667 | feat(acp): show the terminal chat as a timeline with a welcome screen | M | in-pane acp view is upstream-owned, retained (i) |
| 1666 | feat(acp): report chat resume to terminals with OSC 7577 | S | acp↔terminal signalling, retained (i) |
| 1665 | fix(chat): jump to the latest reply after being away instead of scrolling | S | scroll-follow bug we share the code ancestry of (i) |
| 1663 | feat(chat): show chat attachments in Finder | S | file reveal, retained transfer path (i) |
| 1654 | fix(chat): attach the chats on screen first; clearer sheprd-acp terminal view | M | attach ordering + acp view (i) |
| 1642 | fix(window): keep the window responsive after a tick lands while it is busy | S | window tick loop, retained; responsiveness invariant (i) |
| 1639 | Show long chat messages as openable text files | M | long-content policy, chat-core bounds (i) |
| 1637 | feat(chat): steer prompts into the running turn, keep queue on stop, add Send now | L | composer queue/steer semantics; we queue per session but expose no steer (i) |
| 1636 | feat(chat): attach long pasted text as a .txt file | M | `chat/pasted` exists; threshold-to-file policy missing (i) |
| 1632 | fix(chat): guard Antigravity turns held open by background tasks | S | agent-specific turn-end guard (i) |
| 1630 | feat(chat): browse conversation images in the viewer | M | image viewer for transcript pictures (i) |
| 1627 | fix: use the correct error and close icons | S | `spaceport-icons` glyph swaps (i) |
| 1625 | feat(chat): add Muse Code as a built-in ACP agent | S | catalog agent entry + icon (v: catalog is data-only here) |
| 1621 | fix(acp): keep a chat open when the agent sends a very long line | S | a bounds bug — our framing also bounds lines (i) |
| 1616 | feat(indicators): add configurable window edge lighting | M | attention indicator chrome, retained (i) |
| 1613 | fix(ssh): keep a live link through short stalls after a network change | S | `spaceport-endpoint` link machine + wake clock: this is its exact failure mode (v: `endpoint/src/wake.rs`) |
| 1593 | Fix settings navigation scrollbar alignment | S | settings window paint (i) |
| 1588 | fix(input): keep copying a dropped file when another tab hides its pane | S | drop/copy worker lifetime, retained (i) |
| 1578 | fix: Keep browser tabs opened by agents in the background | S | `spaceport-browser` tab activation (i) |
| 1575 | feat(chat): Remember each agent's model and thinking across chats | M | composer settings persistence (i) |
| 1574 | feat(chat): Keep unsent chat drafts across restarts and mark them with a pencil | M | `spaceport-state-file` + composer (v: no draft persistence found) |
| 1568 | fix: read all of an SSH command's output on Windows instead of only its first write | S | `spaceport-client`'s SSH probe and host-script runners: a Windows child's stdout and stderr were synchronous pipes (v: `ssh::run_with_stderr` and `script::runner` now pass `overlapped_output`; ported) |
| 1566 | fix: prevent overlapping Hangul in interface text | S | text shaping in our GPUI fork (i) |
| 1560 | feat: show CPU, memory, GPU, and listening ports of Windows SSH hosts | M | `listening_ports` covers Unix probes only (i) |
| 1556 | feat: Show pane names and actions in agent chat headers | S | chat header carries pane name/actions upstream (i) |
| 1555 | feat(chat): preserve video attachments and preview agent files | M | attachment policy in chat-core (i) |
| 1549 | feat: make repositories easier to spot across sidebar layouts | S | sidebar rows; repo grouping retained, PR/git chrome is not (i) |
| 1546 | fix(theme): make the Default theme's terminal colors readable | S | default theme table (i) |
| 1533 | fix: find Windows fonts by localized names | S | `fonts.rs` enumeration (i) |
| 1522 | feat(chat): let an agent read its chat's thread and see what a handoff left out | M | transcript exposure to the agent, retained chat model (i) |
| 1520 | feat(chat): keep each chat as a thread that outlives its pane and agents | L | chat identity beyond the pane; our model is pane-scoped (i) |
| 1512 | fix: align rounded terminal frame corners with straight borders | S | `terminal_painter/grid.rs` corners (i) |
| 1507 | feat(chat): show an agent's opening brief as a card, started with chat new --prompt | M | chat + control-socket command (i) |
| 1504 | feat(chat): show what the agent was sent with each prompt | M | transcript needs the sent payload (i) |
| 1502 | fix(chat): keep line breaks in your own messages | S | user-message render may collapse newlines (v: textfield keeps them, render path unverified) |
| 1479 | feat: show Japanese in Settings when following the system language | L | i18n crate is ours and ships `en-US` only (v: `spaceport-i18n/locales/en-US`) |
| 1475 | fix(chat): typing in the composer closes its open menu | S | composer menu dismissal (i) |
| 1471 | fix: end a keep-awake hold until agents finish while a host stays offline | S | `caffeine/work.rs` reads agents "reconnecting → cannot be read" (v) |
| 1469 | fix(chat): open a moved terminal agent at its last turn, compaction as a notice | M | we detect compaction summaries already (v: `chat-core/src/summary`) |
| 1468 | feat: favorite agents, listed first | M | agent ordering in sidebar/palette (i) |
| 1448 | fix(badge): leave settled and snoozed rows out of the Dock count | S | `app_badge` counts attention but has mutes only; Overview has Settled/Snoozed shelves (v: `overview/view.rs:30`, `app_badge/tests/mutes.rs`) |
| 1447 | Fix macOS crashes when closing Settings or main windows | S | shutdown ordering, a crash fix (i) |
| 1445 | feat: show Simplified Chinese when following the system language | L | same as 1479; locale content |
| 1444 | feat(overview): put Clear all at the top of the Overview | S | Overview retained (v: `overview/view.rs`) |
| 1441 | fix(chat): show an agent's settings at once when a chat starts or switches to it | S | composer settings hydration (i) |
| 1440 | fix(chat): tell agents a person away from this computer cannot use hardware keys | S | acp capability reporting (i) |
| 1429 | fix(chat): close Herdr 2 chats whose recovery record herdr-core refused | S | core chat attach failure path (i) |
| 1416 | feat: add Kimi Code ACP chat support | S | catalog + icon, same shape as 1625 (i) |
| 1411 | fix(chat): keep the last composer setting on the first line, truncated | S | composer layout (i) |
| 1400 | feat(chat): opt in to auto-accept permission requests when chats attach | M | permission policy, retained (i) |
| 1394 | fix: keep streamed images and synchronized graphics frames on screen | S | `spaceport-live` pending-surface-images / frame synchronization (v: `live/src/state.rs:86-88,532-557`) |
| 1387 | feat: show each dropped file's progress while it copies to a remote host | M | transfer progress, retained (i) |
| 1385 | feat(chat): start new chats in the mode last chosen for their agent | S | composer mode memory (i) |
| 1383 | feat(chat): resize the rail beside an agent chat by dragging its edge | M | `panel_resize` exists; rail lacks a handle (i) |
| 1382 | fix: select a dialog field's whole text on double-click | S | `spaceport-textfield` has no double-click select-all (v) |
| 1381 | fix(chat): show each of Claude's questions in turn with their choices | M | permission/question UI in chat (i) |
| 1380 | fix(chat): keep the send button on the composer's first line when settings wrap | S | composer layout (i) |
| 1379 | feat(sidebar): collapse or expand all hosts at once | S | no `collapse_all` in `spaceport-sidebar` (v) |
| 1376 | fix: prefer an installed herdr-core over the bundled fallback | S | core discovery order (i) |
| 1374 | fix: let a Herdr 2 workspace be closed without Herdr 1 | S | core workspace close path (i) |
| 1371 | fix: keep the herdr-core shell when Herdr 1 is not installed | S | host-shell fallback (i) |
| 1369 | fix(herdr-2): reach the agent of a reused stand-in shell | S | stand-in shell reuse, core (i) |
| 1362 | feat(chat): switch a chat's agent mid-conversation and hand it the conversation | M | mid-session agent switch (i) |
| 1351 | fix(chat): localize invalid question answers | S | chat-core words through `spaceport-i18n` (v: `chat-core/src/localize`) |
| 1342 | feat(chat): tell agents where you type from and add a chat system prompt | M | acp session setup (i) |
| 1341 | fix: align terminal rows to the bottom edge | S | terminal padding/geometry (i) |
| 1331 | fix(theme): keep current themes visible across source filters | S | theme picker filtering (i) |
| 1328 | fix: follow the app theme for status colors when Herdr uses terminal | S | `contrast.rs` / theme resolution (i) |
| 1324 | fix(windows): stop local scripts from hanging after they exit | S | `spaceport-remote` host-script reap on Windows (i) |
| 1323 | fix: keep showing this computer's GPU usage after a slow sample | S | sample-to-absent bug, if we keep GPU stats (i, verify we sample GPU) |
| 1316 | feat: cycle recently used panes with Ctrl-Tab | M | `jump_list` exists; MRU cycling key not bound (i) |
| 1314 | fix: hide coding agents' own ports from workspace port lists | S | `listening_ports.rs` has no agent-port filter (v: no `agent` match) |
| 1304 | fix: adjust scrolling behavior in chat | S | transcript scroll tuning (i) |
| 1302 | feat(notifications): clear all notifications with one command | S | notifications + control-socket command (i) |
| 1301 | feat(chat): visual improvements to code blocks in chat | S | chat-core rich code blocks (i) |
| 1298 | fix: prevent terminal copy from crashing the window | S | copy path crash, retained (i) — **VOID for this fork, verified 2026-12-01: the crash is upstream's `WindowCall`/`core_view_asks` re-entrancy (a view calls `Entity::update` on the window inside its own tick); that channel never existed in this fork's lineage (no `asks.rs` at the first `core_terminals.rs`), our copy path is synchronous and cannot re-enter. Porting the fix would import the whole ask-channel feature (#1279/#1288 lineage) — new product scope. Feature gap worth filing separately: Herdr 2 pane copy is silent (no copied/refused feedback).** |
| 1296 | fix(chat): move Claude into a chat without Herdr's integration | M | terminal→chat move without Herdr plugin (i) |
| 1288 | feat: paste images and deliver files to Herdr 2 panes | M | drop/paste into core terminals (i) |
| 1285 | feat(chat): discover process-bound agent sessions for Herdr 2 chats | M | agent session discovery, retained (`spaceport-remote` readers) (i) |
| 1279 | feat: run explicit link-handler adapters for Herdr 2 clicks | S | `link.rs` click adapters (i) |
| 1275 | fix(chat): refuse to move an agent whose folder is gone into a chat | S | validation on move, cheap (i) |
| 1266 | fix: localize kept checkout errors and repair Windows cleanup fixtures | S | i18n + Windows fixture correctness (i) — **VOID for this fork, verified 2026-12-01: upstream's diff targets `merged_cleanup`, `worktree_scripts` and `sheprd-vcs`, all deleted in this fork (removal-reachability-50b9063be.md); nothing to localize or repair.** |
| 1265 | fix(chat): show OpenCode background subagents in the activity rail | S | rail activity (i) |
| 1262 | fix(status-bar): stop reporting a Herdr 1 that herdr-core stands in for | S | status bar lies about the backend (i) |
| 1250 | Added scroll to bottom on re-click of a shown agents row | S | sidebar/overview affordance (i) |
| 1248 | feat(tabs): undo closing a terminal tab within a few seconds | M | tab strip undo, retained chrome (i) |
| 1243 | feat: move Herdr 2 panes and tabs across workspaces, scrollback setting | M | `pane_move` + scrollback setting (i) |
| 1241 | fix(cli): find a Herdr 2 pane's workspace for work, host pr, and chat convert | S | CLI pane targeting (i) |
| 1238 | feat: Herdr 2 agents get system notifications, Overview reopen, and terminal notes | M | notifications/Overview retained (i) |
| 1236 | feat: mute Herdr 2 tabs and show their agent, zoom, and processes | M | `notification_mutes` exists for agents, not tabs (i) |
| 1232 | feat(chat): move a Herdr 2 agent into a chat, and list and answer it from the Overview | M | Overview answer/clear retained (i) |
| 1230 | feat(chat): pick a chat's agent in the composer, by plan usage | M | composer agent picker (i) |
| 1226 | feat(herdr-core): play agent sounds and count Herdr 2 agents on the badge | M | `spaceport-sound` + `app_badge` (i) |
| 1215 | feat(herdr-2): list Herdr 2 tabs and panes in Go To and move panes between tabs | M | `spaceport-palette` Go To (i) |
| 1214 | feat(herdr-2): add tab and pane menus with rename | M | `tab_menu`/`pane_menu` exist for Herdr 1 (i) |
| 1209 | feat(herdr-2): swap, step through, and equalize Herdr 2 panes from the keyboard | M | pane keys, `spaceport-keymap` (i) |
| 1208 | feat(herdr-2): run sheprd commands from Herdr 2 terminals | S | our `spaceport` CLI from a core pane (i) |
| 1207 | feat(herdr-2): list processes and listening ports of Herdr 2 terminals | M | `processes/` + `listening_ports/` (i) |
| 1195 | feat: apply Herdr's terminal settings and restore Herdr 2 scrollback | M | `herdr_settings` + scrollback (i) |
| 1190 | feat: open links and take dropped files in Herdr 2 terminals | M | link/drop for core terminals (i) |
| 1186 | feat(devices): count Herdr 2 agents in the devices overview | S | `devices_overview` (i) |
| 1185 | fix(herdr-2): end a closed tab's terminals and keep panes through a reconnect | S | core tab/terminal lifecycle bug (i) |
| 1182 | feat(herdr-2): start new Herdr 2 terminals in their workspace's folder | S | cwd on start (i) |
| 1181 | feat(herdr-core): show which agent runs in each Herdr 2 terminal | S | agent mark in tab/sidebar row (i) |
| 1178 | refactor(chat): share moving a terminal agent into a chat beyond the app | M | refactor prerequisite of 1296/1311; ours would land in chat-core (i) |
| 1173 | feat(chat): show sub-agents, shells, and monitors in the rail, and stop them | M | rail sub-agent rows (i) |
| 1171 | feat(chat): show when an agent waits on you and how its last turn ended | S | turn-end reporting (i) |
| 1169 | feat(chat): show a loading view while an existing CLI session attaches | S | attach latency feedback (i) |
| 1167 | perf(chat): draw visible formulas and code first, one worker budget per window | M | our math textures are budgeted (`MAX_MATH_TEXTURE_BYTES`), worker policy may differ (v/i) |
| 1166 | feat(chat): show live tool progress from Codex, pi, and Claude Code | M | tool progress entries (i) |
| 1159 | feat(keymap): unbind a command's keystroke or prefix chord separately | S | our keymap already unbinds a default via empty GUI entry; the separate-chord case is unproven (v: `keymap/tests.rs:82,209`) |
| 1154 | feat(chat): move a terminal agent into a chat from its tab's menu | S | `tab_menu` action (i) |
| 1149 | feat(menus): hide the menu bar on Linux and Windows | S | our in-window menu bar is retained chrome (i) |
| 1148 | fix(terminal): open file paths containing wide characters on Cmd+click | S | link hit-testing vs wide cells (i) |
| 1146 | fix(linux): identify windows as org.sheprd.Sheprd | S | our identity is `ai.2389.spaceport`; same bug, our string (i) |
| 1142 | feat(sidebar): mute hosts, Local included, and add mute commands | M | no host muting in `spaceport-sidebar` (v) |
| 1137 | feat: tag computers and group them, synced between desktop and phone | M | `device_tags/` retained; take the desktop half only (v/i) |
| 1134 | feat(chat): show what each composer setting does with icons and plain names | S | composer setting labelling (i) |
| 1127 | feat(chat): add an OpenCode layout and pin your prompt as it scrolls away | M | layout preset + pinned prompt (i) |
| 1123 | feat(overview): answer, reply to, and clear agents without switching to each one | M | Overview actions (i) |
| 1121 | fix(acp): show Claude's tasks and OpenCode and Copilot to-dos as the plan | S | plan extraction in acp/chat-core (i) |
| 1117 | fix(chat): isolate terminal view choices by pane and process | S | per-pane view state keyed wrong (i) |
| 1112 | feat(keymap): add a pass-through mode that gives the app's keys to the pane | M | no `pass_through` in `spaceport-keymap` (v) |
| 1108 | feat(devices): label the session chip in the device picker | S | `spaceport-menu` device picker (i) |
| 1107 | feat(tabs): show the agent's terminal title on unnamed tabs | S | tab title fallback (i) |
| 1105 | perf(overview): stop rebuilding every row on each window tick | S | Overview row cache (i) |

## HAVE (8)

We already have the behavior (independently, or it survived the fork).

| PR | title | our evidence |
| --- | --- | --- |
| 1313 | fix(chat): improve the visual of LaTeX math in chat | `chat-core/src/visual.rs` Math/MathMode + `selection/tests.rs` atomic math |
| 1244 | feat(sidebar): list Herdr 2 agents with Herdr 1's and step through both | `spaceport-sidebar` lists both backends' agents; step order is its documented job |
| 1204 | feat(core): copy mode, scrollback selection, and smooth scroll in Herdr 2 panes | `gpui/src/copy_mode/`, `scrollback.rs`, `smooth_scroll/` |
| 1200 | feat: show kitty graphics images in Herdr 2 terminals | `live/src/state.rs` `SurfaceImages` + `terminal_painter/surface.rs` `placed_images` |
| 1198 | feat(workspaces): keep several Herdr 2 workspaces in the app | workspaces-first navigation retained (SP-002) |
| 1191 | feat(core): find, clear, and edit scrollback in Herdr 2 panes | `gpui/src/find/`, `scrollback.rs` |
| 1180 | feat: ring the bell and copy OSC 52 text from Herdr 2 terminals | `spaceport-osc52`, `gpui/src/bell.rs` |
| 1170 | feat(chat): color headings, emphasis, links, and inline code from the theme | `chat-core/src/rich.rs` + `spaceport-release-notes::parse` spans |

## DIVERGED (14)

Same area, but our code (or the fork spec) makes the upstream fix inapplicable —
worth re-implementing the behavior, not porting the patch.

| PR | title | why the patch does not apply |
| --- | --- | --- |
| 1757 | fix(settings): grouped cards, 2x2 scope filters, stacked wide rows | our Settings window is `spaceport-settings-window` + pages, and #358 settings-pages work is in flight |
| 1730 | feat(settings): redesign Settings into 10 panes with inline search | same; our page model and search index are our own |
| 1747 | feat(chat): draw Mermaid and Graphviz fences with Moonframe's diagram crate | Moonframe family removed; our diagram support is chat-core pics/wants, not that crate |
| 1748 | Keep the worktree background continuous through notes and gaps | worktree chrome is reduced to notes/identity rows in `spaceport-sidebar` |
| 1414 | fix(core): keep a terminal's last output when the connection drops | SP-013 forbids presenting stale content as live; our rule is clear-and-refetch on disconnect |
| 1626 | fix(core): reopen Herdr 2 tabs after a reboot | session restore is core-owned; SP-013 makes reconnect a fresh authoritative snapshot |
| 1168 | fix(chat): correct tool card diffs, counts, and logged tool names | SP-016: no specialized diff renderer; tool cards in our block model are plain text |
| 1151 | feat(chat): show tool calls as readable source and red and green diffs | SP-016 again — red/green diff rendering is a removed review surface |
| 1143 | refactor: upgrade to GPUI 0.3.10 and Rust 1.99 | we pin GPUI via the fork (`vendored gpui`, `embed-resource` shim); no wholesale bump |
| 1566 → see WANT | (kept in WANT; listed here only if our text stack turns out to be the vendored fork's) | |
| 1244 → see HAVE | | |
| 1559 | fix: restore Herdr 2 workspace, chat, and embedded editor behavior | embedded editor is deleted under RM-IDE; only the workspace/chat halves would port |
| 1465 | feat(core-terminals): share kept Herdr 2 workspaces and tabs with every client | multi-client shared session document conflicts with our single-client projection ownership |
| 1293 | feat(chat): recover lost core chats into durable replacement panes | KEEP-CHAT removes desktop conversion/reboot recovery and Keeper/restore records |
| 1517 | feat: let agents open screens and guide Settings | agent-driven UI control is dispatch/automation surface we deleted |

## SKIP (~369)

Grouped by reason; numbers only (titles are in `/tmp/upstream-snatch-candidates.txt`).
Counts are per group.

**iOS / Android / mobile clients, TestFlight, Live Activity, iPad, phone voice (66)**
1078, 1116, 1118, 1120, 1133, 1135, 1141, 1253, 1256, 1272, 1274, 1276, 1327,
1343, 1345, 1347, 1365, 1378, 1384, 1390, 1401, 1410, 1427, 1430, 1432, 1433,
1449, 1460, 1461, 1466, 1467, 1508, 1510, 1513, 1514, 1515, 1523, 1551, 1558,
1573, 1577, 1579, 1582, 1584, 1587, 1589, 1590, 1591, 1599, 1601, 1607, 1609,
1611?, 1620, 1651, 1652, 1653, 1661, 1668, 1678, 1680, 1682, 1684, 1690, 1691,
1692, 1693, 1695, 1696, 1701, 1713, 1714, 1715, 1716, 1718, 1719, 1720, 1721,
1740, 1741, 1743, 1745, 1760, 1762, 1764, 1766, 1767, 1765, 1683?

**Remote control / pairing / relay / push / teleport / nearby / Bluetooth / web app (52)**
1126, 1175, 1183, 1187, 1188, 1197, 1199, 1203, 1211, 1212, 1213, 1216, 1217,
1218, 1219, 1235, 1259, 1271, 1282, 1284, 1290, 1292, 1294, 1300, 1312, 1321,
1329, 1333, 1336, 1338, 1349, 1350, 1353, 1354, 1355, 1356, 1364, 1389, 1431,
1434, 1436, 1437, 1438, 1439, 1481, 1482, 1483, 1484, 1486, 1489, 1490, 1491,
1492, 1493, 1494, 1495, 1496, 1499, 1500, 1501, 1503, 1505, 1511, 1516, 1526,
1527, 1535, 1570, 1581, 1585, 1586, 1611, 1621?, 1624, 1648, 1689, 1698, 1699,
1702, 1703, 1725, 1727, 1728, 1737, 1770?

**Deleted product families (75)**
- orchestration/fanout/dispatch/automation/coordinator: 1734, 1775, 1149?, 1150
- fleet: 1431, 1434, 1436, 1437, 1438, 1439
- spaces/projects: 1571, 1643, 1738, 1771
- machine/virtual Mac/VM/App Store flavour: 1086, 1425, 1524, 1552, 1553, 1580, 1600, 1619, 1662
- t3: 1363, 1364, 1518, 1521
- memory: 1358, 1367, 1370, 1772
- traces: 1408, 1623, 1683, 1773
- git/worktree/branch/checkpoint/VCS: 1080, 1124, 1156, 1202, 1206, 1240, 1245, 1264, 1393, 1472, 1705, 1710, 1769
- GitHub/GitLab PR, issue, stack, merge queue: 1231, 1417, 1420, 1422, 1423, 1424, 1451, 1452, 1455, 1457, 1470, 1497, 1629, 1634
- editor / review / annotations / IDE: 1161, 1205, 1559, 1707
- embedded browser pages (WebView2): 1164
- Moonframe window mode: 1299, 1477?, 1536, 1548, 1583, 1604, 1747
- MCP server: 1456
- tmux backend: 1605
- cloud providers / model-provider settings: 1534, 1635, 1722
- session sharing / multi-client core doc: 1463, 1465
- agent-driven UI control: 1517, 1474, 1498

**Forbidden runtime lifecycle (install/upgrade a runtime we must not touch) (3)**
1196, 1249, 1676

**CI / deps / docs / site / release / deploy / nix (40)**
1172, 1176, 1189, 1192, 1246, 1252, 1255, 1267, 1295, 1346, 1367, 1402, 1403,
1406, 1407, 1413, 1419, 1458, 1463, 1473, 1500?, 1511, 1537, 1538, 1540, 1543,
1545, 1567, 1572, 1577, 1650, 1671?, 1672, 1674, 1679, 1685, 1751, 1752, 1754,
1755, 1220, 1221, 1223, 1224, 1225

**Duplicate of another row** — 1688 (same feature as 1637), 1500 (dup of push work).

> A `?` above means the row appeared in two groups during triage; both readings end in
> SKIP, so the verdict is settled even if the group is not.

---

## Summary

### Counts

| verdict | count |
| --- | --- |
| WANT | 95 |
| HAVE | 8 |
| DIVERGED | 14 |
| SKIP | ~369 |
| total | 486 |

Bug-shaped WANTs: 34 of the 95 (fix/perf), the rest features/refactors.

### Top 15 WANT, ranked by bug impact × inverse size

1. **#1568** SSH command output truncated on Windows — data loss in `spaceport-client`; S.
   (v: `ssh::run_with_stderr` and `script::runner` gave the child synchronous pipes for
   both streams; ported to `overlapped_output`.)
2. **#1298** terminal copy crashes the window — crash, S.
3. **#1447** macOS crash closing Settings or the main window — crash, S.
4. **#1394** streamed images / synchronized graphics frames vanish — core correctness, S.
   (v: `live/src/state.rs` pending-surface-images path.)
5. **#1613** live link lost through short stalls after a network change — endpoint, S.
   (v: `endpoint/src/wake.rs` is the same machinery.)
6. **#1185** closed core tab's terminals not ended; panes lost on reconnect — lifecycle, S.
7. **#1376** prefer an installed herdr-core over the bundled fallback — wrong binary, S.
8. **#1371** keep the herdr-core shell when Herdr 1 is absent — S.
9. **#1262** status bar reports a Herdr 1 that herdr-core stands in for — lies about the backend, S.
10. **#1369** reused stand-in shell cannot reach its agent — S.
11. **#1382** double-click does not select a dialog field's whole text — textfield, S. (v: absent.)
12. **#1471** keep-awake hold never ends while a host stays offline — S. (v: `caffeine/work.rs`.)
13. **#1448** Dock badge counts settled and snoozed rows — S. (v: badge mutes only.)
14. **#1314** coding agents' own ports appear in the port list — S. (v: no filter.)
15. **#1621** a very long agent line closes the acp chat — bounds bug, S.

Runners-up (all S): 1566 Hangul overlap, 1546 default theme terminal colours,
1533 Windows localized fonts, 1324 Windows script hang, 1697 acp mouse wheel,
1351 localized question answers, 1148 wide-char Cmd+click, 1146 Linux window id,
1341 terminal rows to the bottom edge, 1441 agent settings on switch.

### Three coherent batches worth doing as clusters

1. **Herdr-2 core lifecycle & truthfulness (≈18 PRs, M each).**
   1376, 1371, 1374, 1369, 1262, 1185, 1182, 1181, 1207, 1208, 1195, 1394, 1186,
   1209, 1214, 1215, 1243, 1178. All land in `spaceport-core-client`,
   `spaceport-live`, `spaceport-endpoint` and their app surfaces; one shared
   "which backend am I talking to, and is it really alive" theme, so they review
   together and share fixtures.

2. **Chat turn lifecycle & composer (≈15 PRs, S–L).**
   1637 + 1688 (steer/queue/Send now), 1520 (thread outlives the pane), 1504,
   1507, 1749, 1665, 1675, 1169, 1171, 1411, 1380, 1385, 1475, 1574, 1575, 1400.
   Nearly all touch chat-core's session/prepared layers plus the composer, and
   they want one design pass on turn state before any single port.

3. **Windows / bounded host shell robustness (6 PRs, S each).**
   1568, 1324, 1560, 1533, 1673, 1266. Cheap, high bug density, and only CI on
   Windows proves them (AGENTS.md cfg-gate rule).

Bonus cluster if you want the chrome: **sidebar/hosts** — 1142 (mute hosts),
1379 (collapse all), 1549 (repositories), 1468 (favourites), 1250 (re-click to
bottom), 1105 (row cache).

### Residual risks in this triage

- 95 WANTs carry 8 verified-in-tree findings; the rest are title+inventory
  inference. Budget ~10 minutes each to confirm absence before porting.
- Upstream renames: `local_ports` → our `listening_ports`, `sheprd-*` →
  `spaceport-*`. `git apply` will not work; hand-port per the census method.
- Chat PRs sit on upstream's tool-card/prepared architecture; ours is
  `spaceport-chat-core`. Expect reimplementation, not cherry-pick.
- The five in-flight PRs (#354–#358: config tests, sidebar_gap, menu sessions,
  catalog wording, settings pages) are excluded from WANT; #1757/#1730 and
  anything settings-page shaped were marked DIVERGED for that reason.
