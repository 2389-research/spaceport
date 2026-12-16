# Desktop agent-status pilot

The desktop half of the agent-status pilot
([#639](https://github.com/2389-research/spaceport/issues/639), part of
[#633](https://github.com/2389-research/spaceport/issues/633)): what the GPUI
sidebar says about the ten cases in [`agent-status.json`](agent-status.json), from
the functions a row calls and from the accessibility tree a drawn frame builds.
All 17 headless checks passed, including the eight that inspect drawn frames.
No native screen reader was tested.

- Revision: `d8a1ad2fa250887ab941ed8343b58d799000c41d`, on branch `vibes/639`.
- Checks:
  [`sidebar/tests/vibes_cases.rs`](../../crates/spaceport-gpui/src/sidebar/tests/vibes_cases.rs)
  and its
  [`vibes_cases/rendered.rs`](../../crates/spaceport-gpui/src/sidebar/tests/vibes_cases/rendered.rs).
- [Role guidance at the reviewed revision](https://github.com/2389-research/spaceport/blob/820a92b794cdc32614632445e8730c0887582a14/docs/vibes-roles.md).

## What the check does

`cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::tests::vibes_cases`

It reads one file, the shared set, and takes only each case's `snapshot` — the
daemon-shaped input — as data. Expected names are compared against what the
client produces; no expectation is ever written back into an input, so a case
cannot pass by being fed its own answer. The publishable excerpt leaves out
daemon fields the row never reads; the test fills those with blanks so a
synthetic snapshot parses, and nothing else.

The names come from the same functions `render/agent_rows.rs` calls:
`spaceport_client::text::agent_name`, `pane_name`, `agent_place`,
`status_text`, `state_label`, and `sidebar::accessibility::agent_name`. The row
count comes from `sidebar::agents::panel_agents`, so a host with no snapshot is
asked the same way the panel asks it.

## What the drawn checks add

Those names are the functions' answers. `vibes_cases/rendered.rs` asks the same
cases of a frame instead: it draws the real sidebar in a headless GPUI window
with accessibility on, and reads the tree GPUI would hand the platform's
adapter (`Window::debug_a11y_tree_json`). Each agent row is a `ListItem` under
the list named `Agents`; the assertion is on that node's `label`, so a row that
paints a state without saying it fails here even when the functions behind it
answer correctly.

The window is put in the set's own layout, `configured-flat-single-host`:
`usage.inline` with custom agent lines, in one agents list with no section
heading over it. That is the only layout whose row names the workspace;
finding 1 below keeps the default row's different name as a product question.
The drawn checks also read the row's role and whether it is selected, and that a
pane with no agent projection leaves only its workspace's row.

| Case | What the check holds the desktop to |
|---|---|
| `working` | The row says the name, the word and the workspace, and the word is the daemon's own name for the status it sent. |
| `blocked` | The agent's `state_labels` entry replaces the app's word, unchanged, and the row speaks it. |
| `done` | The word and the place, as `working`. |
| `idle` | The parts the snapshot determines. The age is checked by name as a gap, below. |
| `unknown` | The agent's row says `unknown`; its workspace's row says nothing. |
| `stale` | The same input as `working`, because the desktop snapshot carries no observation time, so the row cannot differ. |
| `unbranded` | `AgentIcon::from_identity("fixture-custom")` is `Generic`, and the row still names the agent, its state and its place. |
| `offline` | No snapshot: `panel_agents` lists no agent, so no row names anything. |
| `missing-state` | An empty roster: no agent row, and the workspace's row names the place. |
| `long-right-to-left-name` | The name is spoken whole and once, the snapshot's own string unchanged, with no direction control in it; the state follows as its own part. |

| Drawn case | What the drawn frame is held to |
|---|---|
| all ten | The agents list holds the number of `ListItem` rows the case records, and each row's label is the recorded name. |
| `blocked` | The label carries the agent's own words for the state, not the app's word for the status, and the row is the selected `ListItem`. |
| `unbranded` | The generic mark decorates the row and does not name it: the label still carries the agent and its state. |
| `long-right-to-left-name` | One occurrence of the name, no direction control, no ellipsis: the drawn text is not shortened for the drawing. |
| `idle` | The label says the state and carries no age, since this client did not watch the row turn idle. |
| `missing-state` | No agent row at all; the workspaces list's row names the place. |
| `offline` | No agent row for a host that answered nothing. |
| `stale` | The same label as `working`, for the same input. |

## Findings

Each is a decision about the product or the set, not something these tests
decide. File separately; the set is not edited to match a client.

1. **The default row names the tab and the directory, not the workspace.**
   `render/agent_rows.rs` draws Herdr's own terminal row whenever its
   configured lines are empty — every sidebar that has not replaced the agent
   rows — and whenever the agent's pane is in the snapshot, which it is against
   a running daemon. That row's name (`agents/terminal_row.rs::spoken`) is the
   agent, state, tab number, directory and host, even for one host. For example:
   `Fixture Builder, working, #1, work, Fixture Host`. The set records the workspace instead,
   `Fixture Builder, working, Fixture Workspace`, which is the
   `sidebar/accessibility.rs` composition the row uses only with configured
   rows. `the_default_row_names_the_tab_number_and_directory_not_the_workspace`
   pins which row is which. Decide whether the set records the default row or
   the configured one.
2. **An observed idle row puts its age inside the spoken state.**
   The client observes idle time before displaying a snapshot. If it saw the
   transition, `agent_cell` can include elapsed time, for example “idle · 15m”.
   If it missed the transition, the first hour can have no age. The fixture’s
   mobile view records an observed onset. The desktop tests use only the
   snapshot, so the drawn row says “idle” and carries no age; the age itself is
   not checked.
3. **The desktop has no freshness.** `ClientShellSnapshot` carries no
   observation time (`crates/spaceport-protocol/src/wire.rs`), and the client's
   own `last_agent_snapshot_ms` only dates an idle age
   (`crates/spaceport-live/src/projection.rs`). `stale` therefore cannot be a
   desktop row state: the test asserts the stale case gives the desktop the
   same input as the live one. That does not verify the requirement to distinguish an old observation from
   a live one. A native check is still needed.

## Not tested here, by name

- **The platform's announcement.** A headless frame now builds the tree (above),
  but whether macOS, the Linux desktop or Windows announces it — with VoiceOver,
  Orca or Narrator — is still a person's check.
  `crates/spaceport-gpui/tests/accessibility_windows.rs` reads a real UI
  Automation tree, but it is Windows-only and needs `HERDR_TEST_BINARY`. Not
  run: needs a person at a machine, on macOS, Linux and Windows separately.
- **Theme contrast, text scaling, keyboard order and reduced motion** — the
  rest of #639's scope. `Theme::muted`/`subtext`, `FontConfig`,
  `chrome_focus::Region::Sidebar` and `spaceport-motion` are all untouched by
  this check; they need the running app and a person.
- **The idle age** (finding 2) and **the stale case as a distinct desktop
  state** (finding 3).
- **A second host in a name.** Every case lists one host, so the device part a
  flat list adds among several (`row_cx.host`) is not covered.
- **A blocked row's affordances.** `agent_cell` binds a click to focus the pane
  and a right-click to open the pane menu; no desktop code path turns `blocked`
  into an answer. These tests assert the words, not the controls, and the
  fixture checker is what refuses an answering interaction in the set.
- **The painted row.** Truncation, clipping, the dot's color and size, and
  layout under each density live in `sidebar/layout_tests/`; this pilot checks
  names and state words only.
- **The `missing-state` pane itself.** A pane with no agent projection has no
  sidebar row of its own; only its workspace's row was checkable.
- **The status bar's line** for `offline`. `state::status_text` is tested in
  `state/tests`; here the check is only that no agent row is painted.

## Run state

Run in this worktree:

- `python3 scripts/test_vibes_fixtures.py` — accepted all ten cases and refused
  all fifteen malformed examples. The set is unchanged by this record.
- `cargo fmt --all -- --check` — clean.
- `rustfmt --edition 2024 --check` on `vibes_cases.rs`, its `rendered.rs` and
  nothing else — clean.
- `cargo test --locked -p spaceport-gpui --bin spaceport -- sidebar::tests::vibes_cases`
  on macOS passed all 17 tests, including eight drawn-frame tests, with the
  local test changes on `6de7dc4c8f1cf185643fa47f520103860a8eedba`.

  That runs both halves. `sidebar::tests::vibes_cases::rendered::` alone runs
  the drawn frames; each test needs no daemon, no window server and no fixture
  on disk beyond `agent-status.json`, which is compiled in.

  After that run, a lint pass touched only these two files: their `expect`
  calls became panics that print the tree (`expect_used` is denied; only
  `unwrap` is allowed in this test module), the tree's node lookup lost its
  second copy, and the assertions in three tests moved from substrings of a
  label to whole spoken parts, which is what a listener hears. No assertion's
  subject changed, and the set's meaning is the same: the fixture checker above
  still reports the recorded names. After these edits, the same 17 tests passed
  again on macOS with `--offline` on top of `10a4386de7`.

Native checks still to run:

- macOS: no window, screen reader or screenshot. Linux and Windows: no build
  or native check. No test connected to a daemon. The strings above come from
  reading the source, not from hearing a screen reader.
- Visible change: none. No control, state or layout moves, so this needs no
  mockup and no before-and-after capture; it is test and record only.
- The set keeps its own record: no fixture was edited, and none of these
  findings was folded back into `agent-status.json`.
