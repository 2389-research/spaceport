# A07 concurrent workspace edits — private Core (Core leg)

Session `P2` (private Core). A07's Core leg has two named fixtures and both ran
and passed in this session, so this leg moves to `passed`. The Herdr 1 leg is
untouched.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Commands | `P2-c`: `HERDR_CORE_TEST_BINARY=… cargo test --locked -p spaceport-gpui --bin spaceport core_terminals::workspace_document::edit::tests::live -- --ignored --nocapture`; `P2-d`: the same `cargo test` with `core_terminals::workspace_ui::tests::live` |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | each fixture's own `tempfile` sandbox under `HERDR_TEST_TMPDIR=/tmp` (`hcedit*`, `hcgmem*`) with its own `HOME`, `XDG_*`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`; `server stop` ends only that core |
| Logs | [`logs/P2c-workspace-document-live.log`](logs/P2c-workspace-document-live.log), [`logs/P2d-workspace-ui-live.log`](logs/P2d-workspace-ui-live.log) |

## Result

Both suites passed: `P2-c` **4 passed, 0 failed**, `P2-d` **3 passed, 0 failed**.
The two fixtures A07 names are in them:

```
test …::live::disjoint_conflict_rebases_and_same_target_conflict_refuses ... ok
test …::live::ui_membership_rebases_disjoint_client_edit_without_touching_terminal ... ok
```

Against the row's pass rule:

- **A disjoint edit rebases to a new version with the other writer intact.**
  `P2-c` starts two clients from one version, writes a second workspace from
  the second client (version 2, `"Two"`), then renames the first workspace from
  the stale base. The rename is accepted at **version 3** and the saved document
  holds **both** workspaces — the rebase kept the other writer.
- **A same-group edit is refused with a typed conflict rather than
  last-writer-wins.** After a third write archives workspace one (version 4), a
  delete of that workspace from the older base returns
  `Err(Error::Changed(workspace))` naming the id, and the saved document stays
  at version 4 with both workspaces and the archive flag intact.
- **The UI path rebases a disjoint client edit and leaves the terminal
  alone.** `P2-d`'s
  `ui_membership_rebases_disjoint_client_edit_without_touching_terminal` holds
  the test window on version 1 while a second client creates another workspace
  (version 2), then clicks Add on the group. The write is accepted at
  **version 3** and the saved document holds both the other writer's workspace
  and the new member for the fixture terminal. The Core list still has one
  terminal at the same address with the **same pid**. A Remove click then
  empties the group's member list at **version 4**, the other writer's
  workspace is still there, and the same pid and address are still listed.

The UI's same-group refusal — a typed conflict, then a fenced `WriteUnknown`
retry — is A08's named fixture
(`ui_refuses_same_group_conflict_and_fences_an_uncertain_version`), which ran in
the same `P2-d` log; [A08-core.md](A08-core.md) records it.

## What this record does not prove

No native window: `P2-d` drives a GPUI test window
(`sidebar::layout_tests::fixture_core_window`) with simulated clicks and the
fixture Core backend, so it attests the window's own edit path, not an
operator's running app. Nothing here covers Herdr 1, whose leg is `not_run`:
Herdr 1 has no Core document, so A07's Herdr 1 leg has no fixture to run.
