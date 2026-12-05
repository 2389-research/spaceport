# Herdr 2 lifecycle cluster — design pass, 2026-12-02

This is the design note the backlog asked for before more of the Herdr 2 lifecycle
cluster was scheduled ([`notes-backlog-2026-11-26.md`](notes-backlog-2026-11-26.md),
Track S). It covers the cluster in issue #364: **five root causes behind 18 upstream
items**, filed 2026-11-30 from
[`investigations/upstream-snatch-triage-2026-11-30.md`](investigations/upstream-snatch-triage-2026-11-30.md)
and [`investigations/upstream-snatch-mechanisms-2026-11-30.md`](investigations/upstream-snatch-mechanisms-2026-11-30.md).

Two notes on the brief:

- The lane's file name is `notes-chat-lifecycle-design.md`; the subject is the Herdr 2
  **core-pane lifecycle** cluster. Chats are involved only because a chat lives in a core
  pane, and the stand-in-shell bug in R1 was found through them.
- The cluster predates eight merged ports of its own items. This pass re-verified every
  claim against main rather than restating the filing, and **most of the cluster has
  already landed**. That is the headline, and it comes before any design.

Verified against `main` at **`69d25060a6`** (2026-12-02), read on 2026-12-02. Every
`path:line` below was read on that commit.

---

## 1. Headline: the cluster is not five root causes any more

The council's 2026-11-30 dispositions were correct for the tree they were read on. They
are not correct for main. Twelve of the eighteen items were real gaps; **nine of those
twelve are fully ported and merged, one is half ported, and two are open.**

| Root cause | Upstream items | State on `69d25060a6` | Where it landed |
| --- | --- | --- | --- |
| R1 — one enumeration of every core pane | #1369, #1181 | **Closed.** Directory built, every caller re-pointed, shell address held | #382 |
| R2 — a tab's terminals are recorded; close ends them | #1185, #1195 | **Closed** for the lifecycle half and the scrollback-survival half; the "scrollback setting" reading has no source in our settings model | #385 |
| R3 — `TerminalInfo` drops the core's pid and foreground | #1207, #1186 | **Half closed.** Wire fields carried, pid-rooted process source and terminal-keyed port scan landed; the two *app surfaces* that would show them are open (§5) | #389 |
| R4 — ambient caller identity | #1208 | **Closed** | #378 |
| R5 — no pane/tab edit vocabulary | #1209, #1214, #1215, #1243 | **Steps 1 and 2 closed; steps 3 and 4 open** (§5) | #388, #399 |
| One-off — a new core terminal's folder | #1182 | **Closed** | #379 |
| HAVE — already in tree | #1376, #1371, #1374, #1262, #1394 | **Verified present, with test anchors** (§4) | — |
| VOID — supports a deleted feature | #1178 (and #1296, #1232, #1154, #1241's third) | **Verified void**: no chat-convert path exists in this fork | — |

What that means for scheduling:

1. **R1, R2, R4 and the one-off need nothing.** Do not file them again. Their children
   (#365, #366, #368, #370) are done and recorded as such in the backlog; #367 is done
   except for the two residuals in §5.
2. **The only remaining root cause is R5, steps 3–4.** #1215 (Go To rows, move between
   tabs) and #1243 (move across workspaces) are the last two gaps of the eighteen.
3. **Two residual surfaces from R3's app half** carved themselves out during the port
   (§5.1, §5.2). They are new backlog rows, not a root cause; both are small and both were
   deliberately left when their primitive landed.
4. **`Edit::disjoint`'s one-workspace assumption is confirmed, not overturned** — it is
   the only structural wall left in the cluster. R5 step 4's design in §5.5 is the answer
   to it.
5. **The GitHub issue bodies are stale, deliberately left alone here.** #365, #366, #367
   and #368 still open with "verified absent" and their port specs; #369 carries a
   progress line instead. [`notes-backlog-2026-11-26.md`](notes-backlog-2026-11-26.md)'s
   Track S is the corrected record. Closing or annotating those four is a separate chore —
   it needs the owner's call on whether a landed snatch child gets closed or marked
   delivered.

---

## 2. How this was verified

Mechanism-level, per the census lesson (`.../upstream-snatch-triage-2026-11-30.md`,
"Residual risks": *path-based triage rows need mechanism-level verification*): for each
item, the code path that would have to exist was read, not the file that would hold it.

- `git log --oneline` over the window since the filing, to find every merge that touched
  the cluster, then each merge's diff and message.
- Targeted reads of the mechanism: `core_terminals/panes.rs`, `core_terminals/tabs.rs`,
  `browser/src/store.rs`, `core_terminals/workspace_document{,/edit}.rs`,
  `spaceport-panes/src/lib.rs`, `processes.rs`, `listening_ports/scan.rs`,
  `core-client/src/backend.rs`, `backend/src/terminal.rs`,
  `palette/go_to.rs`, `palette/activate.rs`, `spaceport-palette/src/{action,frecency,target}.rs`.
- Every test anchor named in §3–§4 was read; none was run (docs-only lane, and the
  headless core fixtures need no desktop but do need a build).
- Not done here: re-reading the upstream diffs (no upstream checkout in this worktree).
  Where the ported shape differs from upstream, the fork's own commit messages state the
  reason and are the better record — cited inline.

---

## 3. Root causes, one by one

### R1 — one enumeration of every core pane (#1369, #1181) — closed

**The claim was**: the window's core panes live in three silently divergent views
(`shown()`, `chat_terminals`, `core_sidebar_rows`), none of which includes the stand-in
shell, and a reused shell is held by its name while everything else addresses it by the
core's terminal address.

**On main** there is one directory, and every caller reads it:

- `crates/spaceport-gpui/src/core_terminals/panes.rs:42` — `CoreTerminals::panes` yields a
  `CorePane { owner, terminal, info, drives }` for **each tab's panes and the stand-in
  shell**, mirrors included and flagged `drives: false` (`panes.rs:42-65`). `PaneOwner` is
  `Tab(TabId)` or `Shell` (`panes.rs:17-24`); `pane_view` (`panes.rs:67`) resolves a pane's
  view from the same pair.
- `core_terminals.rs:389` `chat_terminals` = `panes(cx)` filtered to `drives` — so a chat
  in the shell is now a chat target, which is what #1369 was really about.
- `core_terminals/sidebar.rs:109` `core_sidebar_panes` → `workspace_rows`
  (`sidebar.rs:145-162`): driven panes of the focused scope's workspace, plus the shell,
  mirrors dropped because their terminal is listed where it types.
- `core_terminals/split.rs:293` `core_pane_label` takes `PaneOwner`, so the shell's agent
  is reported — the #1181 half — from `pane.info.agent` (`core_terminals/agents.rs:39`).
- `core_terminals/fallback.rs:64` `reused_id` holds a reused shell by **the address the
  core lists it under**, keeping the name only for a shell that ended between the refusal
  and the list (`fallback.rs:52-74`, `:123` the `name_taken` match).

Tests: `core_terminals/tests/panes.rs:93,119,143`,
`core_terminals/tests/fallback_reuse.rs:28,40,51`, `chat/tests/core_panes.rs:179`.

Core method vs app-local: **app-local**. No wire or protocol change; `infos` already held
every `TerminalInfo`.

Residual, and it is a real one: **a chat cannot be *started* in the stand-in shell**,
because a `Purpose` needs a tab and the shell is none (#382's message says so; the child
issue records the same unknown). Nothing in the cluster's eighteen items asks for it. It
stays unfiled until someone wants a chat there.

### R2 — a closed core tab ends its terminals; reconnect keeps the panes (#1185, #1195) — closed

**The claim was**: only the multi-pane close path ended a terminal, so closing a core tab
left its terminals running on the daemon, and the reconnect dropped the app-side scrollback.

**On main**:

- `crates/spaceport-browser/src/store.rs:454-466` — `Store::close` queues a closed
  `Location::CoreTerminal`'s terminals (`ending`, `store.rs:231`) unless the tab only
  mirrors (`observe`), and does **not** offer it for reopening.
- `store.rs:469-486` `take_ending` drops a terminal another driven tab still holds and
  dedups (two tabs closing on one terminal in a tick is a real case: #385's third commit),
  `:490` `has_ending`.
- `core_terminals/tabs.rs:279-303` `end_closed_core_terminals` joins the core first if the
  window is not connected, ends nothing when no core answers, and drains on
  `end_core_terminal` (`tabs.rs:305`), a kill worker — never the UI thread.
- **The lifecycle rule is intact and tested**: `Store::detach` (a window closing or
  detaching) queues nothing; `browser/src/store/tests/core_terminals.rs:75`
  `detaching_a_terminal_tab_ends_nothing`, and
  `core_terminals/tests/tab_close.rs:116,218` prove the two halves (mirror spared, no core
  answering ends nothing).
- Scrollback: the port read #1195 as **survival**, not a setting. `terminal.attach` takes
  the history lines to paint first, and each attach now asks for them
  (`crates/spaceport-core-client/src/backend/terminal.rs:49`);
  `core_terminals/tests/tab_close.rs:174`
  `a_reconnect_attaches_every_pane_again_asking_for_the_scrollback`.

The one thing that did **not** change is the app-side bound:
`crates/spaceport-gpui/src/core_terminals/hub.rs:15` `SCROLLBACK: usize = 10_000`, passed
at `:325,338`. That is deliberate and verified, not an oversight: Herdr's own config has no
scrollback-line count (`crates/spaceport-settings/src/herdr_settings.rs:295-322` — the
nearest keys are `mouse_scroll_lines` and `pane_history`), so there is nothing to read.
**#1195's "apply Herdr's terminal settings" reading therefore has no source in this fork**
and should stay closed. If the owner ever wants a configurable history, it is a new
setting in `spaceport-settings`, not a port.

Tests: `core_terminals/tests/tab_close.rs:116,174,218`,
`browser/src/store/tests/core_terminals.rs:27,75`.

Core method vs app-local: **app-local**; `terminal.kill` and `terminal.attach`'s existing
`history` parameter were already in the method table.

### R3 — `TerminalInfo` throws away the core's pid and foreground (#1207, #1186) — half closed

**The claim was**: `info()` narrowed the wire record to `TerminalInfo`, which had no pid,
so a core pane could have no process list, no ports, and no agents-overview row.

**On main** the data is carried and one surface consumes it:

- `crates/spaceport-backend/src/terminal.rs:100` `foreground: Option<Box<Foreground>>` and
  `:109` `pid: Option<u32>`; `Foreground` at `:114-125` (`argv`, `cwd`, `name`, `pid`).
  Both `Option`, additive, exactly as the cluster's decision 4 required, because
  `spaceport-backend` is also consumed by the phone path.
- `crates/spaceport-core-client/src/backend.rs:256` `info()` fills both, `:279-296` the
  `pid`/`foreground_of` narrowing (the core sends a signed pid; `pid()` refuses `0` and
  negatives).
- `crates/spaceport-gpui/src/processes.rs:118-136` — `Source::Core { root, foreground,
  terminal }`, a pid-rooted listing that asks no CLI, reusing `Watch`/`Identity`/`Outcome`
  unchanged. **Nothing outside tests constructs it** (`#[cfg_attr(not(test),
  allow(dead_code))]`, dated 2026-12-02): this is §5.1.
- `crates/spaceport-gpui/src/listening_ports/scan.rs:77` reads `HC_TERMINAL_ID` in the
  scan step and prints `C <pid> <terminal>`; `parse` returns a terminal-keyed port map
  beside the workspace-keyed one (`listening_ports/tests/core_terminals.rs:15,105,120`).
  **No surface reads the terminal-keyed map** (the scan's own docs say so): this is §5.2.
- #1186's half: `devices_overview/model.rs:138-150` `AgentTarget::Core { core_id,
  terminal, .. }`, the local core's agents appended and tallied with each daemon's
  (`devices_overview/tests/core_agents.rs:75`
  `a_core_agents_tally_counts_both_backends_and_its_row_shows_its_pane`).

Tests: `spaceport-core-client/src/tests/backend.rs` (info carries pid/foreground),
`processes/tests.rs:257` `a_core_pid_lists_its_own_tree_and_kills_nothing_outside_it`,
`listening_ports/tests/core_terminals.rs:15,105`.

Core method vs app-local: **`TerminalInfo` widening in `spaceport-backend` +
`spaceport-core-client` (done, additive)**; the residuals are app-local. No core method
was needed and none was added: the wire contract in
`docs/spaceport/evidence/t00-core-runtime.json` already marked `pid` and `foreground`
required.

### R4 — ambient caller identity (#1208) — closed

**The claim was**: `HC_TERMINAL_ID` was never read, so `spaceport <command>` from a core
terminal could not name itself.

**On main**: `crates/spaceport-gpui/src/control/client.rs:151-156` resolves
`HERDR_PANE_ID`, else `HC_TERMINAL_ID`; the doc at `:151` and
`crates/spaceport-control-protocol/src/protocol.rs:148` name both;
`docs/cli.md:64` documents the rule; the process default and the chat caller path use it
(`control/client/local/processes.rs`, `control/server/chat.rs:147`, `control/server.rs:201`).

Tests: `control/client/tests/caller.rs:15,29,40,51` (core names the caller, a Herdr pane
wins, an empty pane falls through, neither refuses), plus a `box/t7` qualified address
(`local/processes/tests.rs:97`) — the value shape the child issue had left open.

Core method vs app-local: **app-local**.

### R5 — the app-local pane/tab model has no edit vocabulary (#1209, #1214, #1215, #1243) — steps 1–2 closed, 3–4 open

**The claim was**: no `swap`/`equalize`/move in `spaceport-panes`, no core tab/pane menus,
no Go To rows for core panes, and `Edit::disjoint` assumes one workspace per edit.

**Landed**:

- Step 1 (#1209): `crates/spaceport-panes/src/lib.rs:513` `Panes::swap`, `:523`
  `Panes::equalize`; command arms in `core_terminals/commands.rs:86-95` (directional swap
  keeps the keyboard with the pane that moved; equalize goes through `Store::edit_panes`),
  tests `core_terminals/tests/pane_swap.rs:109,144`.
- Step 2 (#1214): core tab and pane menus, `core_terminals/menu.rs:91-115` rows
  (`NewTab`, `Rename`, `Close`; a split pane adds split/zoom/mirror; a lone pane has no
  zoom; a mirror only closes), rename via `terminal.label` with the name kept under
  `spaceport.name` (`menu.rs:29-46,305-345`), tests `core_terminals/tests/menus.rs:57-201`.

**Open, and confirmed open on main** (2026-12-02, after #402 — re-verified against
`2aa4b0a389`):

- **Go To core rows: LANDED in #402** (2026-12-02). The palette now lists each core tab
  and the panes it drives, aiming at a new pure-model `Action::Core`/`Identity::Core`
  resolved and fenced app-side against the store — exactly the shape this note's slice
  L3 proposed (`NavigationTarget` untouched). Move-to-tab also landed in #402 (this
  note's L4): one `Store::update`, the view entity re-keyed so the worker keeps the
  terminal, offered only from a tab holding 2+ panes. Both reviewer-recorded
  follow-ups landed after it: a row listed under the tab a pane has since left now
  follows it to the tab that holds it (`Store::holder`, answering only when one
  driving tab of that tab's workspace holds it, so a mirror is no second home), which
  made the `DestinationRemoved` wording right again — a genuinely gone pane, or one no
  single driving tab of the workspace holds, is the only refusal left — pinned by
  `palette/tests/core_rows.rs:choosing_a_row_whose_pane_moved_shows_the_tab_that_holds_it`;
  and the stale-row window is now only as long as a palette stays open:
  `open_palette` rebuilds every row from the store as it is, a listed tab row can lag
  a move made after it was listed, and choosing it still reaches the pane
  (`an_opened_palette_lists_a_pane_under_the_tab_it_moved_into`), with no live refresh
  subscription.
- **No pane can move to another workspace or core group (L5).** Cross-group moves are
  still impossible: `Edit::id()` returns one `Uuid`, `Edit::disjoint` compares one
  workspace (`workspace_document/edit.rs:44,75-81`); a move is two positions in one CAS
  write. (Within one workspace's tabs, #402 landed the move.)
  `spaceport-panes` can `remove` (`lib.rs:479`) and `split` (`:465`), so the app-local move
  is expressible but not written. Herdr 1's model for it is `pane_menu::Destination` +
  `Page::MovePane` (`pane_menu/moves.rs:20-50,113-130`), which is CLI-worker-backed and
  therefore not reusable as is.
- **A cross-workspace (cross-group) move hits the structural wall.**
  `crates/spaceport-gpui/src/core_terminals/workspace_document/edit.rs:13-31` has six
  edits; `id()` (`:44`) returns **one** `Uuid`, `disjoint()` (`:75-81`) compares **one**
  workspace record between base and latest, and `Error::Changed(Uuid)` names one position.
  A move is `RemoveMember` here **and** `AddMember` there in one CAS write, which this
  alphabet cannot say. `Document::validate` (`workspace_document.rs:177-206`) refuses a
  duplicate member **within** a workspace and permits the same terminal in two, so a move
  must be atomic or a reader briefly sees both.
- #1243's scrollback setting: closed with R2 above (no source in Herdr's settings).

---

## 4. HAVE and VOID, re-verified

| Upstream | Claim | Verified on `69d25060a6` |
| --- | --- | --- |
| #1376 | prefer an installed core over the bundled fallback | `crates/spaceport-gpui/src/bundled.rs:19` `locate_installed`, used at `core_terminals/hub.rs:331`; test `bundled/tests/core.rs:6` `installed_core_skips_the_app_bundle` |
| #1371 | keep the herdr-core shell when Herdr 1 is absent | `core_terminals/fallback.rs:123` reuses a `name_taken` shell instead of failing; tests `core_terminals/tests/fallback_reuse.rs`, `core_terminals/tests/spawn_queue.rs` |
| #1262 | the status bar does not report a Herdr 1 that core stands in for | `window/status_bar.rs:458` `core_fallback_status`, used at `:46`; tests `window/tests/core_unavailable.rs:62` |
| #1374 | a core workspace can be closed without Herdr 1 | the full edit set at `workspace_document/edit.rs:13-31` (`Create`, `Rename`, `Archive`, `Delete`, `AddMember`, `RemoveMember`) with `workspace_document/tests/` |
| #1394 | streamed images and synchronized frames stay on screen | the projection half now has a fixture: `state/tests/sync_frames.rs:72,119` (#383); the emulator half is `spaceport-terminal`'s `sync_pending`/`end_sync` |
| #1178 (+#1296, #1232, #1154, #1241's third) | chat-convert refactor | **void**: `grep -ri "chat convert" crates/ docs/` finds only the removed-feature list in `docs/spaceport/evidence/t10-removal-scenarios-20261117.md`; no convert path exists to refactor |

No HAVE call was wrong. Nothing in this table should be filed.

---

## 5. What is left, designed

Five slices, smallest first. **None of them needs a new core method** — the pinned table
(`crates/spaceport-core-client/src/method.rs:30-50`) has `doc.get`, `doc.set`,
`terminal.label`, `terminal.kill`, `terminal.run` and `terminal.attach`, which is
everything a move and a renamed pane need; it has no pane/tab method and these slices do
not want one. That answers the cluster's decision 5 for R5: **the moves are app-local, so
no child issue needs rewriting on that ground.**

### 5.1 A core pane's process list (R3 residual, upstream #1207 app half) — S–M

**Why**: the primitive landed (`processes.rs:118-136`) and nothing opens it. A user can see
a Herdr 1 pane's processes and cannot see a core pane's, though the pid is right there.

**Design**: the core pane menu grows a Processes row; the page it opens is the existing
`PaneProcesses` watch (`pane_menu/processes.rs:17-99`) fed a `Source::Core` built from the
pane's `TerminalInfo`:

```
Source::Core {
    root: info.pid?,                                  // None → no row (the program is gone)
    foreground: info.foreground.as_ref().map(|f| f.pid),
    terminal: info.id.to_string(),
}
```

The only real decision is **who renders it** (Q4). The cheap shape reuses the existing
page by making its state source-agnostic: `PaneProcesses` and `Watch` already are; the
render takes `&PaneMenu` only to reach them (`pane_menu/processes.rs:342`), so it becomes
`&PaneProcesses` and both menus can call it. `pane_menu/processes.rs` is 610 lines, so the
shared render goes to `pane_menu/processes/view.rs` rather than growing that file toward
the ceiling.

**Owner ruling (2026-12-03) — this settles Q4**: extend the Herdr pane menu. The page is
the pane menu's, not a separate core page: one `PaneProcesses` state in `MenuState`, one
`PaneProcesses`/`KillProcesses` page, one render, and an `Owner` naming the pane the list
belongs to and how it is fenced — the Herdr pane by the connection's snapshot, a core pane
by the tab that still shows its terminal. So the render takes `&PaneProcesses` and reads
the name the page was opened with, and the shared paint lives in
`pane_menu/processes/view.rs` instead of growing the state file toward the ceiling.

**Refusals to keep**: no row when `pid` is `None`; a tab's menu never offers it, and a
mirror's menu stays Close alone, because a mirror only watches (`core_terminals/menu.rs`);
the kill guard stays rooted at the core terminal's own tree
(`processes/tests.rs:257`), never a pid from another backend.

**Deliberate asymmetry**: a failed `Watch::start` keeps a Herdr menu open with its own
error line, while a core menu flashes the window and stays on its rows — the core menu has
no error line of its own. Both paths refuse to open a dead page.

**Tests**: a core pane's menu offers Processes while a tab's or a mirror's does not; the
page lists the tree from the recorded root with the foreground job marked; killing reaps
only that tree; a tab that no longer shows the terminal stops the list rather than
signalling for it (`core_terminals/tests/pane_processes.rs`).

### 5.2 A core terminal's listening ports (R3 residual, upstream #1207) — M

**Why**: the scan already attributes a listener to the core terminal that started it
(`listening_ports/scan.rs:77` and the `C` lines), and every surface is workspace-keyed, so
a server started in a core terminal is found and shown nowhere. This is the one place R3's
"blocks processes/ports for core panes" is still literally true.

**Design**: the surfaces are already keyed by a string workspace id; a core group's id is a
UUID (`browser/src/store.rs:77-103`). Two candidate shapes, and this is Q5:

- **(a) Group-keyed**: the window supplies a terminal→group map each tick (a member's
  group, from `workspace_document`), and the scan's terminal-keyed ports are re-keyed to
  the group, so the sidebar chip and `spaceport ports` show them with no new surface
  plumbing. Owner-visible consequence: a core terminal that is in no group shows its ports
  nowhere.
- **(b) Terminal-keyed surface**: a core pane's port list (a menu page, or the sidebar
  chip on the pane row). More honest, more chrome.

Deliberately **not** recording a pid→terminal map yet: #389's message argued nothing would
read it, and (a) needs the terminal→*group* map instead.

**Owner ruling (2026-12-03) — this settles Q5: (b), keyed per terminal.** Ports for a
Herdr 2 terminal are shown, and the map stays terminal-keyed; no terminal→group map is
built. Landed as the slice below.

**Landed**: the chips line a Herdr workspace's row carries is drawn under a core pane's
sidebar row, from `ListeningPorts::local_terminal` (`listening_ports.rs`), and `chips`
takes a `Place` naming where a click opens it — that workspace of an endpoint, or a core
terminal, whose pages open with the system handler because it belongs to no endpoint's
workspace. A window showing only the core holds no endpoint, so `watched_hosts`
(`window/monitors.rs`) watches this computer while the core is enabled; a herdr-core
terminal runs here. Transparent: a terminal whose programs listen on nothing draws no
line, and `show_listening_ports` still hides all of them.

**Refusals kept**: no line for a terminal on another machine the core added — this
computer's scan cannot see its programs, and the core never reports it either; the shell
standing in for Herdr 1 is a terminal here, so its row lists its ports like any other,
while its row still opens no tab. Two surfaces stay workspace-keyed on purpose — the
`spaceport ports` command and the group menu's port rows — because the terminal→group map
was deliberately not built; a terminal keyed only by `HC_TERMINAL_ID` also merges across
two cores on one machine that reuse a token, which the per-terminal ruling accepts.

**Tests**: `core_terminals/tests/sidebar_ports.rs` (the line rides under its row and holds
its own terminal's ports; a click opens the page; a silent terminal and a hidden setting
draw none), `window/tests/scan_hosts.rs` (a core-only window scans this computer), and
`listening_ports/tests/core_terminals.rs` (the terminal-keyed accessor and its bounds).

### 5.3 Go To lists core tabs and panes (R5 step 3a, upstream #1215) — M

**Why**: Go To is the app's one "take me there" surface, and it cannot reach a core pane.
The pieces now exist: R1's directory says which panes a window can address, R1's labels
give each an agent name and status, and `show_core_pane` (`core_terminals/sidebar.rs:124`)
already focuses one from a row click.

**Design**:

- **Row source**: the window's own core — `Observation::projection()`
  (`core_terminals/observation.rs:72,208-240`: `terminals()`, `core_id()`, `document()`,
  `group_key`), crossed with `CoreTerminals::panes(cx)` for owners and `Store` for tab
  titles. Not the endpoint list: a core is joined per window, and another machine's core is
  observed but not driven. Whether rows for *other* machines are wanted anyway is Q1.
- **Rows**: one per core group (title = group label, detail = core id and pane count), then
  one per driven pane under it (title = `core_pane_label`'s name, badge = its status,
  detail = group · tab · `info.cwd`). Mirrors excluded, as the sidebar excludes them; the
  stand-in shell excluded, since it has no tab to show (Q3).
- **Fence and identity**: a new app-level target, `CoreTarget { core_id, group: Uuid,
  terminal: TerminalId }`, validated at activation against
  `Projection::observes(core_id, terminal)` (`observation.rs:78`), the group still existing
  (`group_key`), and the tab still holding the pane in `Store`
  (`browser/src/store.rs:375` `in_core_group`). **`NavigationTarget` must not gain a core
  variant**: it is the Herdr snapshot fence (`exists_in(snapshot, boot)`), re-exported by
  `spaceport-activation` for the phone (`crates/spaceport-activation/src/lib.rs:33`).
- **Vocabulary**: `Action::GoCore { target }` and `Identity::GoCore(..)` in
  `crates/spaceport-palette/src/action.rs` (crate-private to the app: only
  `spaceport-gpui` depends on `spaceport-palette`), plus an activation arm in
  `palette/activate.rs` that selects the group and calls `show_core_pane`.
- **Frecency**: a `Key::CorePane { core_id, group, id }` variant
  (`crates/spaceport-palette/src/frecency.rs:22-41`) is additive to the saved history, and
  `Key::valid()` (`:44-60`) gives it the same field bounds. Whether core rows should rank
  by history at all is Q7.

**Tests**: rows list every driven pane and no mirror; a row's status badge is the core's
agent status; choosing one selects the group and focuses the pane; a row whose terminal the
projection no longer holds refuses with the palette's existing "destination gone" wording
rather than navigating; a stale `core_id` (another core bound since) refuses.

### 5.4 Move a pane to another tab (R5 step 3b, upstream #1215) — M

**Why**: split, swap, equalize, zoom and close exist; a pane cannot change tab, which is the
one rearrangement the Herdr 1 menu has and the core menu lacks.

**Design**: a Move row on a driven core pane opens a picker page listing the group's other
driven tabs and "New tab". Choosing one:

1. `Store::edit_panes(to_tab, |panes| panes.split(&at, Axis::Row, terminal.clone()))` —
   the destination tab's pane in use as the split point;
2. `Store::edit_panes(from_tab, |panes| panes.remove(&terminal))`;
3. re-key the view: `CoreTerminals.views`' `(TabId, TerminalId)` key moves with it
   (`core_terminals.rs:338`), so `sync_core_views` finds it in the new tab;
4. **end nothing**: the terminal keeps running, the store's `take_ending` already refuses a
   terminal another tab types into (`store.rs:469-486`). A source tab emptied by the move
   closes with nothing queued.

Both store edits are in-memory on the UI thread within one update. The order matters: split
into the destination first (non-destructive), then remove from the source; the reverse order
would leave the pane in no tab at all if the split were refused. If the source `remove`
returns `false` — it cannot for a pane the picker listed, but the tree is shared between
windows — the split is undone by removing the pane from the destination tree. Either way no
terminal request is sent from this path.

**Refusals**: a mirror pane offers no Move (it does not drive its terminal); a mirror tab is
not a destination (Q2).

**Tests**: a pane moves to a named tab and the source tab keeps its other panes; moving the
last pane of a tab closes that tab and kills nothing; a move into a mirror tab is refused;
the moved pane's view is the same terminal (no re-attach, no new `terminal.run`).

### 5.5 Move a pane across core groups (R5 step 4, upstream #1243) — L

**Why**: this is the structural wall. `Edit::disjoint` gives every edit exactly one
workspace id, and a cross-group move is two positions changed atomically.

**Design**:

1. **Vocabulary**: `Edit::MoveMember { from: Uuid, to: Uuid, core_id, terminal_id }`.
   `Document` needs no new method (it already has `remove_member`/`add_member`,
   `workspace_document.rs:125,145`); the variant's `change()` calls both, in that order, so
   the pair is one value and one CAS write. Refusals: `from == to`, `MissingTerminalRef` at
   the source, `DuplicateTerminalRef` at the target.
2. **The alphabet widening** (the part the council flagged): `Edit::id() -> Uuid` and
   `disjoint()` widen from **one** workspace to the set an edit touches — one for the six
   existing variants, two for a move — with `disjoint()` comparing each position's record
   between base and latest, and `Error::Changed` naming the position that moved rather than
   "the" workspace. This is a refactor of `edit.rs:44,75-81` plus `error.rs`, not a
   parallel path. The rebase test is the point of it: a concurrent rename of **either**
   group must rebase or refuse deterministically.
3. **Layout**: after the write succeeds, the view and pane tree move as in §5.4, plus the
   tab: either join a driven tab already in the target group (`Store::in_core_group`,
   `store.rs:375`) or open one there. A `CoreGroupKey` carries the same
   `hub_core_id`/`machine_id`/`document_name` scope (`store.rs:82-115`), so a tab created
   in another group of the same document is the same scope with a different
   `workspace_id`.
4. **Ordering rule**: the document write is a blocking worker call
   (`workspace_ui.rs:737` `edit::apply`); the layout change follows the answer, so the
   window never shows a membership the document does not hold (Q6). A failed write leaves
   the pane where it is and reports through the existing flash.
5. **Never restarts anything**: grouping is presentation (`workspace_document.rs:1-2` "This
   module changes view metadata only; terminal processes remain Core-owned"). The moved
   terminal is not re-run, re-attached, or killed.

**Tests**: `edit.rs` unit tests for `MoveMember` (both positions applied in one write;
refusals above); a rebase test where either group's label changed since the base; a headless
test that a pane moves across groups, the source tab closes, and no `terminal.kill` and no
`terminal.run` is sent; that the same terminal cannot end up in both groups.

**Depends on**: §5.4 (its layout step is reused), and nothing else.

---

## 6. Open questions for the owner

**Q1 — Go To's core scope.** Rows for this window's joined core only, or also for other
machines' cores the window only observes? The observe-only rows would have no destination,
so they would be a listing, not navigation. Recommendation: this window's core only, ships
smaller and keeps "a Go To row always goes somewhere".

**Q2 — mirrors in moves and Go To.** A mirror tab watches a terminal another tab drives.
Should a move into a mirror tab be refused (recommended, matches "a mirror only watches"),
and should mirror panes stay out of Go To (recommended, matches the sidebar)?

**Q3 — the stand-in shell in Go To.** It is not a tab, so a row has no tab to show. Keep it
out of Go To and reachable through its chat only (recommended, and already true after R1)?

**Q4 — where a core pane's process list is drawn.** Extend the Herdr pane menu's page with
a `Source` (S, one state holder, but the pane menu's fields are Herdr-shaped:
`menu.pane.daemon`, `pane.target.pane`, `pane_menu/processes.rs:164-182`), or give the core
menu its own page reusing `PaneProcesses` and a source-agnostic render (M, cleaner
ownership, splits `pane_menu/processes.rs`). Recommendation: the second, because the first
puts a core pane inside a Herdr pane's state.

**Q5 — ports for a core terminal at all?** If yes, group-keyed (a) or a terminal-keyed
surface (b) (§5.2)? (a) is smaller and reuses every existing list; (b) is more honest about
a terminal in no group. Recommendation: (a), with the "in no group shows nowhere" gap
accepted and documented.

**Q6 — what the window shows while a cross-group write is in flight.** Hold the pane where
it is until the document answers (recommended, consistent with the other document edits), or
move it optimistically and roll back on refusal? The second needs a rollback path the app
does not have anywhere today.

**Q7 — should core rows carry palette history?** A `Key::CorePane` variant is additive to
the saved file, but a core terminal's address changes when its program restarts (the
terminal ends) while a group's UUID does not. Key on `group + core_id + terminal`, or rank
core rows without history (recommended: history only if Q1 keeps rows local, since a local
core's addresses are stable within a boot).

**Q8 — CLI parity.** `spaceport tab focus|close ID` already covers core terminal tabs
(`docs/cli.md:132-138`), and nothing in these slices needs a new command. Confirm that a
per-pane focus command is out of scope for this cluster (it would be a `spaceport focus
--pane core:ID` shaped addition, and AGENTS.md's rule would then want it in the skill's
command table too).

---

## 7. Sequenced slices for the backlog

Order: the two independent residuals first (both small, both unblock nothing), then Go To
(R5 step 3a), then the move to a tab (3b), then the cross-group move (4, the only L).

| # | Slice | Upstream | Size | Depends on | First task | Done when |
| --- | --- | --- | --- | --- | --- | --- |
| L1 | A core pane's process list (§5.1) | #1207 | S–M | Q4 | Read `pane_menu/processes.rs:164-200` and decide the render's owner | A core pane's menu lists its tree; killing reaps only that tree |
| L2 | A core terminal's listening ports (§5.2) | #1207 | M | Q5 | ~~Read `listening_ports/scan.rs`'s two maps and pick the key~~ **LANDED 2026-12-03**: terminal-keyed, on the pane's sidebar row | Landed |
| L3 | ~~Go To lists core tabs and panes~~ **LANDED in #402 (2026-12-02)** | #1215 | — | — | Landed as `Action::Core`/`Identity::Core` with an app-side store fence; follow-ups: stale-row refresh, `DestinationRemoved` wording | Landed |
| L4 | ~~Move a pane to another tab~~ **LANDED in #402 (2026-12-02)** | #1215 | — | — | Landed in the same PR: one `Store::update`, view re-key keeps the worker, 2+ panes required | Landed |
| L5 | ~~Move a pane across core groups (§5.5)~~ **LANDED 2026-12-04 (#421)**: one `doc.set`, write-then-layout, no terminal request | #1243 | L | L4, Q6 | Widen `Edit::id`/`disjoint` to positions, then add `MoveMember` | One CAS write moves a member between two groups; a concurrent rename of either rebases or refuses; nothing restarts |

Do **not** file slices for R1, R2, R4, the one-off, or the HAVE items. Do not re-open
#1195's setting reading. #367 and #369 keep their existing numbers; L1–L2 close #367's
residual, L3–L5 close #369's steps 3–4.

### The rules these slices must not break

1. **Closing or detaching the GUI leaves daemons and their terminals running.** Only a tab
   close ends a core terminal, and only on a worker (`AGENTS.md`, cluster decision 3;
   tested at `browser/src/store/tests/core_terminals.rs:75`).
2. **Grouping is presentation.** A move rewrites the document and the local layout; it never
   ends, restarts or re-attaches a terminal.
3. **No new core method.** If a slice finds itself wanting one, stop: it means the move was
   a core-document operation after all, and the child issue gets rewritten (cluster
   decision 5).
4. **`TerminalInfo`'s new fields stay `Option`.** `spaceport-backend` feeds the phone path;
   keep the change additive (cluster decision 4, honoured in #389).
5. **One fixture for the family.** `core_terminals/tests/scripted_core.rs` plus
   `Observation::set_terminals_for_test` (`core_terminals/observation.rs:488`) is the shared
   peer that presents a tab of two panes, a name-taken stand-in, a mirror and a pid
   (cluster decision 2). L3–L5 should extend it rather than start a second harness.

---

## 8. Sources

- Issue #364 — cluster index, five root causes, the 18 dispositions, shared decisions.
- Children #365–#370 for R1–R5 and the one-off, with their per-item port specs and the
  progress notes that recorded #388 and #399.
- [`investigations/upstream-snatch-triage-2026-11-30.md`](investigations/upstream-snatch-triage-2026-11-30.md)
  — the batch-1 list, sizes, and the census method note.
- [`investigations/upstream-snatch-mechanisms-2026-11-30.md`](investigations/upstream-snatch-mechanisms-2026-11-30.md)
  — the upstream mechanism for #1185 (a squash commit, `b58b6b7`), the method-diff caveat,
  and the mechanism-reading standard this pass follows.
- [`notes-backlog-2026-11-26.md`](notes-backlog-2026-11-26.md) — Track S, which records
  S1–S7 as done except #369 steps 3–4.
- Merges: #378 (R4), #379 (one-off), #382 (R1), #385 (R2), #388 (R5 step 1), #389 (R3),
  #399 (R5 step 2), #383 (#1394's fixture).
