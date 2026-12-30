# Ask Spaceport, first slice: the read-only observation

## What this records

GitHub issue #974 asks for Ask Spaceport: a separate activity-bar chat that
answers from bounded read-only Spaceport session data across connected
workspaces and devices, with installed agents owning model routing and sign-in.
This note records the first slice built on `main` and what each later slice
still needs.

The issue's design notes (`overview-meta-chat.md`,
`ask-spaceport-implementation.md`, `ask-spaceport-runtime-evidence.md`, and the
Ask decision it calls D70) existed only on `feat/overview-meta-chat`, one
commit of 132 files and 10,042 insertions. That branch (1,838 commits behind
`main` when this slice landed, and predating the `sheprd-*` to `spaceport-*`
crate rename) is not mergeable. Under the 2026-12-30 operator ruling (option
b), the three notes were archived at
https://artifacts.folk-fujita.ts.net/p/spaceport-974-ask-branch-notes/, the
remote branch was deleted, and issue #974 was re-scoped against current main —
the re-scope, its first seam and its non-goals live there. On `main`, D70 is
the different decision about the Herdr install card: the Ask scope needs a
decision number the owner assigns, and this slice invents none.

## What the first slice is

Task 2 of the sequence: the observation broker and its shared types. A chat
cannot answer "what is happening?" before something can read that safely, and
that read is useful on its own to a person or an agent.

- `crates/spaceport-control-protocol/src/protocol/observe.rs` owns the family:
  `observe sessions` pages the rows, and `observe show TARGET` answers one. A
  page asks at most 64 rows from an offset of at most one million, and carries
  the daemon's own status per row (`idle`, `working`, `blocked`, `done`,
  `unknown`), `total`, `next` and `coverage`.
- `crates/spaceport-gpui/src/control/server/observe.rs` walks every open
  window's endpoints, not only the frontmost: a person's sessions are wherever
  their windows left them. A row is a pane, from the snapshot's pane list and
  the panes only an agent names, with the workspace and tab labels the snapshot
  lists and the agent the sidebar names.
- A target is this app run's own word for one row: sixteen hexadecimal digits
  digested from the instance, the window, the host, the daemon boot and the
  pane. A target from another run, another window or before a daemon restart
  names no row, so a caller can never read a row the app did not issue.
- `coverage` states each host the app looked at and why one offered nothing:
  `disabled`, `no_snapshot`, or `no_host` for a window showing no Herdr 1 host.
  A short page therefore never reads as "nothing is running".
- Nothing reads a terminal cell, prompt, path or draft, and nothing connects,
  focuses, sends, spawns or writes. Reading is the whole family.
  `PROTOCOL_VERSION` is 53.

## What it does not do

- No activity section, no conversation, no controller, no persistence, and no
  agent role: a chat surface without a qualified helper could not answer, and a
  placeholder is not a first cut.
- No excerpt reads of a terminal or a conversation. Those need a bounded source
  the app does not hold today: the daemon owns the surface, and reading it is a
  worker request, not a snapshot field.
- No Pi, Codex or Claude Code qualification, and no settings: installed agents
  keep their own routing and sign-in, and no endpoint or API key is asked for
  anywhere.

## Later slices

1. Excerpt reads: a bounded terminal and conversation excerpt per target,
   through the existing workers, with the source identity and freshness this
   family already names.
2. The restricted Pi 1.5.2 helper: inventory, denied-tool activation, owned
   child shutdown, and literal question text, all proven offline first.
3. The durable controller: one app-owned conversation across windows, a saved
   draft per window, and automatic continuation only for a confirmed graceful
   interruption.
4. The native activity section and Settings: a new `ActivityPanel` value, its
   Fluent copy, and an interactive mockup published at
   `spaceport-974-ask-spaceport` before any of it is built, with native
   before-and-after captures beside it.

## Checks run for this slice

`cargo test -p spaceport-control-protocol`, `cargo test -p spaceport-protocol`,
`cargo test -p spaceport-gpui --bin spaceport -- control:: cli::`, strict
Clippy for the three crates with `--all-targets`, and the canonical format,
file size, sorting, conventions, i18n and help-snapshot checks. Each is listed
with its result in the commit's PR notes rather than repeated here.
