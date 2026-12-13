# Upstream census — 2026-12-11

Range: `83f6c7b64b4c41ab9a4d647d7269c236129d4b86` to
`fc12f899fc309b155188a5567b6005503607f692` on `upstream/main`. Dates
2026-12-04 → 2026-12-11; it starts where the
[2026-12-08 census](upstream-census-2026-12-08.md) stopped.

Every commit is classified the way the 2026-11-30 triage classified its
range: a `fix` or `perf` subject is bug-shaped, `feat` is a feature, and
everything else is skipped. A commit is in scope when at least one of its
paths, renamed `sheprd-` to `spaceport-`, exists in this tree — the file
itself, or a crate we still have. That count is the port-cost proxy, so
fewer paths means a cheaper port. Items sharing their first path render as
one row with a count, since that path is the batch they would form.

| what | count |
| --- | --- |
| commits in range | 906 |
| merges | 336 |
| bug-shaped (`fix`/`perf`) | 330 |
| bug-shaped in our tree | 177 |
| features (`feat`) | 128 |
| features in our tree | 79 |
| out of scope (no path in our tree) | 202 |
| skipped (not a fix) | 448 |

Every sha, subject and path below is `scripts/upstream-census.py`'s output
(`just upstream-census`, blob-free, read-only). The file-existence calls are
`find`/`grep` against this checkout, named as such. Nothing here was built
or run.

## Two things to read before the rows

**1. Triage is carried over, not re-derived.** Range `83f6c7b..a80a3bbe`
is already triaged commit by commit in the
[2026-12-10 catalog](upstream-catalog-2026-12-10.md): 69 in-scope fixes,
row by row, with a verdict (already filed / worth filing / out of scope /
not a port) and a one-line root cause read from the patch body. This census
does not re-decide those. Read the catalog for that subrange and this
document for the two-day delta on top (`a80a3bbe..fc12f899`) plus the
cross-tree verdicts below.

**2. Three of the catalog's four "worth filing" rows are now stale.** They
landed on our main since it was written, so they are not filings:

| upstream | verdict now | proof in this tree |
| --- | --- | --- |
| `c1424d8cab75` fix(chat): read three-backtick inline code as text | **already fixed here** | `Fence::open` at `crates/spaceport-acp/src/tui/lines.rs:191-210` returns `None` when a backtick fence's info string holds a backtick, and already accepts `~` markers — so the tilde-fence finding (`0a02dbb024`) is in too |
| `4150535e152a` fix(cli): drain child pipes concurrently in CLI tests | **already fixed here** | `crates/spaceport-gpui/tests/cli.rs:74-135` — `drain` spawns a reader per pipe, `collect` bounds it with `DRAIN_LIMIT`, and the timeout path drains both before it panics |
| `4c7448010f90` fix(chat): center pictures in chat | **already fixed here** | `crates/spaceport-gpui/src/chat/view/visuals.rs:96-97` — `Author::User => row.justify_end()`, `Author::Agent => row.justify_center()` |
| `ecb8d90ad6a9` fix: focus and preselect the title when renaming spaces | **still open here** — see the shortlist | `keyboard_free` exists (`crates/spaceport-gpui/src/core_terminals.rs:937`) but only the deferred-wish site uses it (`:697`); `focus_core_terminal` (`:864`) takes the keyboard unconditionally |

**3. Most in-scope rows are crate-root-only.** The script counts a path as
ours when its *crate* exists, so a row can be "in scope" with no portable
file at all. These were checked and are absent here, so Batch 3 planning
should not chase them: `spaceport-chat-protocol/src/thread.rs`,
`gpui/src/session_model.rs`, `gpui/src/chat/rail_merge.rs`,
`gpui/src/chat/chats/history.rs`, `gpui/src/chat/{next_steps,view/next_steps}.rs`,
`client/src/core_bridge.rs`, `gpui/src/settings_window/providers/reviews.rs`,
`acp/src/multiplex.rs`, `acp/src/session/media.rs`, `acp/src/pull_requests.rs`,
`gpui/src/aux_window.rs`, `gpui/src/window/sheprd_announcement.rs`,
`gpui/src/sidebar/agents/live.rs`, `gpui/src/embed.rs`, `gpui/src/luau_window.rs`,
`gpui/src/core_terminals/workspaces.rs`, `gpui/src/worktree_scripts.rs`,
`gpui/src/endpoint/lifecycle_tests/slow_activation.rs`,
`client/src/integrity.rs`, `gpui/src/chat/view/display/viewer.rs`.

**Mobile.** `mobile/android/` and `mobile/apple/` both exist in this tree,
and the script leaves `mobile/` unrenamed, so a mobile fix would count as in
scope if the file were present. No in-scope fix in this range lists a
`mobile/` path: upstream's mobile work in this range is Android/iOS-only and
sits in the 202 out-of-scope commits (the catalog's tail table counts 41
Android and 29 iOS fixes in its own subrange). The only mobile mention among
the 177 is `a9d2f2381338` fix(mobile): run agents' views off the main thread
and cap their timers, which is in scope only through `docs/rich-chat.md`.

## In-scope bug fixes by crate/area (177)

A fix counts in every area its paths touch, once per area. These are the
script's own tallies.

| area | fixes |
| --- | ---: |
| `crates/spaceport-gpui` | 151 |
| `crates/spaceport-acp` | 24 |
| `crates/spaceport-chat-protocol` | 15 |
| `docs` | 15 |
| `crates/spaceport-client` | 6 |
| `scripts` | 6 |
| `crates/spaceport-control-protocol` | 3 |
| `Cargo.lock` | 2 |
| `.claude` | 1 |
| `.github` | 1 |
| `crates/spaceport-remote` | 1 |
| `justfile` | 1 |

The shape is unchanged from the two prior censuses: upstream churn is almost
all `spaceport-gpui`, and the focus crates (`spaceport-acp`,
`spaceport-client`, `spaceport-chat-protocol`) carry the rest.

## In-scope fixes with a portable file here, ranked by impact

Ranked by the subject's damage first (crash/panic/data loss, then wrong or
missing, then the rest) and port cost second. **Size** is S (1–2 files of
ours), M (3–5), or L (6+), from the path census below, not from reading the
patch. "Files here" is the count that survives in this tree.

### chat and chat protocol

- `65db1e460d76` fix(chat): keep older cards live on reconnect and harden… — `crates/spaceport-acp/src/mirror.rs` — **M**, 2/2 files here (the mirror module and its transcript tree survive)
- `3d65b4ce305d` fix(chat): keep lazy images reachable across backoff… — `crates/spaceport-acp/src/mirror.rs` — **M**, 2/2
- `548f0b749df0` fix(chat): never credit a pull request a person's text only mentions — `crates/spaceport-acp/src/attach.rs`, `attach/downgrade.rs`, `acp/src/observe.rs`, `acp/src/rail_mcp.rs`, `crates/spaceport-chat-protocol/src/wire.rs`, `crates/spaceport-gpui/src/chat/link.rs`, `chat/tests.rs` — **not portable**: the path count (10/19) measured files, but every hunk is a delta against the pull-request model this fork dropped (`PullRequest`, `Transcript::pull_requests`, `Change::PullRequest`, `Hello::viewed` — zero hits; wire `REVISION` is 1 here, upstream 11; `pull_requests.rs`/`printed.rs` absent). Porting means building revisions 2–12 first; not a fix (#520 closed on that evidence)
- `03b4a6f49314` fix(chat): remove the context pane's duplicate close button — `crates/spaceport-gpui/src/chat/view/rail.rs`, `chat/tests/timeline.rs` — **S**, 2/3
- `2dde45613a68` fix(chat): keep action buttons inert in SSH chats and whole in voice — `crates/spaceport-gpui/src/chat/view/rich/links.rs`, `crates/spaceport-gpui/src/voice/chunks.rs` — **S**, 2/4 (we have no `::button` renderer, so the inert-in-SSH half is the live part)
- `8089944bba98` fix(chat): keep text an input method commits in agent views' fields — `crates/spaceport-gpui/src/mods/kit.rs` — **out**: mods removed by RM-MODS
- `f6479d43a2a6` fix(chat): run agent slash commands such as OpenCode's /review — `crates/spaceport-acp/src/session/commands.rs` — **S**, 1/2
- `fc37313f2c53` fix(chat): carry the pi program choice into remote worktree launches — `crates/spaceport-gpui/src/chat/start.rs`, `chat/tests/start.rs` — **S**, 2/4
- `d71d8c901e33` fix(settings): recheck the pi agent gate before saving the picker — `crates/spaceport-gpui/src/settings_window/inputs.rs` — **S**, 1/3
- `9663f0b61ae2` fix(acp): keep recent chat starts from guests and continued chats — `crates/spaceport-acp/src/session.rs`, `crates/spaceport-gpui/src/control/client/work/memory.rs` — **M**, 2/6 (`acp/src/context*` is absent here)

### herdr 2 core terminals

- `6558beecc032` fix(core-terminals): keep shortcuts and menu commands working in Herdr 2 tabs — `crates/spaceport-gpui/src/core_terminals/tests.rs`, `crates/spaceport-gpui/src/window/commands.rs` — **M**, 2/3
- `5397c7c9156d` fix(herdr-2): keep a live pane's tab and an ended archi… — `crates/spaceport-gpui/src/core_terminals.rs` — **not portable** (the collapsed row said read the patch; read): half 1 fixes `closes_when_ended`, which exists only upstream (`ebf56a3c2` is not an ancestor here — a stale ended view is already a no-op in our store-based layout); half 2 needs `worktree_scripts::ARCHIVE_LABEL`, and no archive-script feature exists here. Porting would mean importing the tabs-close-on-exit behavior change first; not a fix (#524 closed on that evidence)
- `8c868aeaed7b` fix: preserve pending history jumps and restore returne… — `crates/spaceport-gpui/src/core_terminals.rs` — **S/M**, 2/2 shown
- `ebf56a3c287d` fix(herdr-2): close a terminal tab when its last program exits — `crates/spaceport-gpui/src/core_terminals/tabs.rs`, `core_terminals/tests.rs` — **M**, 2/5 (`worktree_scripts.rs` absent)

### window, focus, settings, linux

- `ecb8d90ad6a9` fix: focus and preselect the title when renaming spaces — `crates/spaceport-gpui/src/browser/groups_view.rs`, `core_terminals.rs`, `core_terminals/tests/focus.rs`, `menu/workspace.rs` — **M**, 4/8 (the `embed`/`luau_window` half is mods)
- `fefd2eb2d35d` fix(linux): bring the Settings window to the front when it is already open — `crates/spaceport-gpui/src/settings_window/open.rs` — **out of the portable set**: `aux_window.rs` is absent
- `d49a90d80b07` fix(i18n): mark the privacy notice's stop command as shell data — `crates/spaceport-gpui/src/daemon/warning.rs` — **S**, 1/1

### client, ssh, windows

- `5de83f03aecc` fix(windows): connect to herdr-core when UAC is off — `crates/spaceport-client/src/private_endpoint/windows.rs`, `private_endpoint/windows/security.rs`, `transport/windows.rs`, `transport/tests/owned.rs` — **M**, 4/6, **Windows only**
- `d94d7592c838` fix(windows): explain access denied when Sheprd runs below medium integrity — `crates/spaceport-client/src/private_endpoint/windows.rs`, `private_endpoint/windows/security.rs`, `transport/windows.rs`, `lib.rs`, `settings_files.rs` — **M**, 6/7, **Windows only** (`integrity.rs` is the missing one)
- `9d9a287a36e0` fix(gpui): keep a slow SSH host selected while its terminal loads — `crates/spaceport-gpui/src/endpoint/polling.rs`, `endpoint/lifecycle_tests.rs` — **S/M**, 2/4

### display, machine, browser, fleet, orchestration, tour, announcements

Out of scope for this tree by earlier decisions, and listed so the tail is
accounted for rather than skipped silently: display streaming and the inline
viewer (`04d14994e8b5`, `c8a8e9c7d751`, `72d46b9e5359`, `4ed473d299d4`,
`122458a8386f`, `853ed1f711dc`, `e9…`), local VMs (`0abf85b84a9f`,
`12a2e219cce2`, `400380b56a69`, `0aef11b4fa78`, `cc99c7c8f9eb`), the embedded
browser (`82067855a137`, `90e10675152a`, `dc72bad1ab64`), fleet checkpoints
(`0bfce175439e`, `c506f1853e6a`, `45a317cacda2`, `cb79942a02a7`), the
orchestrator (`74f2ff5a5567`, `8ee2823e1962`, `39c63b06f570`,
`e2741f898e31`), the welcome tour (`fd49bc9b2643`, `fdbe0994d582`,
`739b82efe546`, `b7591208e4a2`, `5ff82062c4d6`, `46aed8cbec4f`,
`eb2f0e1f119f`, `eb9b0a6ddc3e`), announcements (`451c1bcac0a9`,
`d3e595766798`, `063d96fd6c9d`, `55ab0e72f03c`), Greptile (`15db9840e1a7`,
`e0fa81c87422`, `e7acae6f3606`, `f20cca811439`, `fda1ef7dfee2`), reviews
(`3e1eb5752d5f`, `a9971869f181`, `0c8ab2247e3a`, `655dc1f9ec7d`,
`75deee2acf67`), the library (`b01e74f50393`, `bfbee06cbeb5`,
`f615ec074543`), usage and traces (`6b3e92fb7a1f`, `f3fd6265f1c2`,
`672dccf3d67e`, `e9582ef8b03a`), automations (`2caac061edda`,
`33b7430b2896`, `e8efeb346649`, `b836d2612c58`, `0b423652879877`), and the
release/CI scripts (`86b404dd0f82`, `d7aeb50daddf`, `623f7cd353a3`,
`5a3291795b49`, `02ce65cdb6d6`, `d3c67d0cfb6f`, `fe0c7200937c`).

Two rows are **not a port**: `41f2b2632df6` and `70ca9128f8e9` are
merge-and-CI commits across 15 and 144 paths with no single root cause;
`4e06bca103c5` is `justfile` only.

## Ready to snatch

Unfiled (nothing in #449–#473 carries these shas; they are all newer than
the sweeps' ranges) and unlanded here (checked against this checkout).
Ranked by user impact. Size from the file count that survives here.

1. **`ecb8d90ad6a9` — a rename dialog loses the keyboard.** Closing a pane
   in another window pulls focus into the tab's pane without asking whether
   a menu or dialog holds it, so the title has to be clicked before it can
   be typed into. **Why it matters:** a lost keystroke in a dialog the person
   is already typing into, and it is the one catalog row still open here.
   **M** (4 of 8 paths survive). Verified absent: `keyboard_free` at
   `core_terminals.rs:937` guards `:697` only; `focus_core_terminal`
   (`:864`) takes the keyboard unconditionally.
2. **`6558beecc032` — Herdr 2 tabs swallow shortcuts and menu commands.**
   **Why it matters:** Herdr 2 is our primary backend (AGENTS.md), so every
   keyboard path in a core tab is affected. **M** (2 of 3).
3. **`65db1e460d76` — a reconnecting chat drops the cards it already showed.**
   **Why it matters:** a chat's own history visibly empties and refills on a
   network blip. **M** (2 of 2; the mirror module and transcript tree are
   whole here).
4. **`548f0b749df0` — a chat is credited with a pull request its text only
   mentions.** **Why it matters:** the rail then offers merge controls for a
   PR the chat never worked on; this is data integrity, not layout. **L**
   (10 of 19 — the `spaceport-acp/pull_requests.rs` half is absent, so scope
   the port to the attach and wire halves).
5. **`5de83f03aecc` — Windows cannot reach herdr-core with UAC off.**
   **Why it matters:** the client is unusable on that configuration.
   **M** (4 of 6). Windows only; prove it on the Windows CI job.
6. **`d94d7592c838` — Windows reports a bare "access denied" below medium
   integrity.** **Why it matters:** turns an unusable app into an explained
   one; same code as 5. **M** (6 of 7). Windows only.
7. **`5397c7c9156d` — a live pane's tab and an ended archive lose their
   state.** **Why it matters:** visible tab loss in Herdr 2. **S/M** (2 of 2
   shown; the row is collapsed, so read the patch before sizing).
8. **`f6479d43a2a6` — slash commands such as OpenCode's `/review` no longer
   run.** **Why it matters:** a prompt with a context note ahead of it stops
   being a slash command, so the agent runs the wrong thing. **S** (1 of 2).
9. **`9d9a287a36e0` — a slow SSH host loses its selection while its terminal
   loads.** **Why it matters:** the person's click reads as ignored on a slow
   link. **S/M** (2 of 4).
10. **`fc37313f2c53` — the chosen pi program is dropped for remote worktree
    launches.** **Why it matters:** a remote chat starts the wrong program.
    **S** (2 of 4).
11. **`03b4a6f49314` — the context pane draws two close buttons.** **S**
    (2 of 3). Cheap, cosmetic, take it with any rail work.
12. **`d71d8c901e33` — the pi agent gate is not rechecked before saving.**
    **Why it matters:** a picker saves a program the gate has since refused.
    **S** (1 of 3).

Not in the shortlist on purpose: `3d65b4ce305d`, `8c868aeaed7b` and
`2dde45613a68` are the same-area siblings of items above and read better as
one batch than as separate ports; `ebf56a3c287d` is two-thirds absent; and
the three stale catalog rows (top of this document) need no work at all.

## What this document does not settle

- The verdict per row is still a reading of the patch. Only the three stale
  rows and `ecb8d90ad6a9` were read against this tree; the rest carry file
  counts, not a HAVE/DIVERGED call.
- `docs/investigations/upstream-census-state.json` still points at
  `83f6c7b64b4c`. Advancing it to `fc12f899fc30` is a separate, deliberate
  step — do it only once the delta is triaged.
- The uncapped script listing that produced the counts above is regenerable
  with `just upstream-census --since 83f6c7b64b4c`; this document curates it
  rather than reproducing all 177 rows.
