# A06 workspace document CRUD — private Core (partial, Core leg)

Session `P2` (private Core). This is a partial attestation: the named live test
passed, but it creates no terminal, so the clause "the fixture terminal's PID is
unchanged after archive and delete" is not asserted anywhere. The Core leg stays
`not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Command | `HERDR_CORE_TEST_BINARY=/Users/clint/.local/bin/herdr-core cargo test --locked -p spaceport-gpui --bin spaceport core_terminals::workspace_document::edit::tests::live -- --ignored --nocapture` (`P2-c`) |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | the fixture's own `tempfile` sandbox under `HERDR_TEST_TMPDIR=/tmp` (`hcedit*`) with its own `HOME`, `XDG_*`, `HC_SOCKET`, `HC_SESSION=edit` and `HC_LAUNCHD_DIRECT`; `server stop` ends only that core and the directory is removed on drop |
| Log | [`logs/P2c-workspace-document-live.log`](logs/P2c-workspace-document-live.log) |

## Result

`P2-c` passed **4 passed, 0 failed**. The fixture A06 names is
`create_rename_archive_delete_only_the_grouping_document`:

```
test core_terminals::workspace_document::edit::tests::live::create_rename_archive_delete_only_the_grouping_document ... ok
test core_terminals::workspace_document::edit::tests::live::disjoint_conflict_rebases_and_same_target_conflict_refuses ... ok
test core_terminals::workspace_document::edit::tests::live::membership_edits_only_the_private_core_document ... ok
test core_terminals::workspace_document::edit::tests::live::uncontended_move_between_groups_is_one_document_write ... ok
```

What the named test asserts, clause by clause against the row:

- **Create, rename, archive, delete.** Four versioned writes to the namespaced
  document: version 0 → 1 (create) → 2 (rename) → 3 (archive) → 4 (delete),
  with the archived row still readable before the delete and an empty workspace
  list after it.
- **No other-namespace write.** `core.doc_get("other-client", None)` is still
  version 0 after the whole sequence.
- **No process kill.** After the whole sequence `core.list(false)` returns no
  terminals, so nothing was started that could have been killed. This is the
  honest reading: the fixture works on the document alone.

## What this record does not prove

The row's Core pass rule also asks that "the fixture terminal's PID is unchanged
after archive and delete". No terminal exists in this fixture, so no PID is
observed and that clause is unattested, not satisfied. The tests also never
assert anything about files on disk ("no file deletion"); they only show the
document namespace. `P2-c`'s three sibling tests (conflict rebase, membership,
move) passed in the same run; the conflict-rebase and membership ones are cited
by A07 and A08, and the move one by no row. The Herdr 1 leg (`P1-a` plus the
`M·M6` native workspace controls) is untouched by this session. The Core leg
stays `not_run` until a fixture observes a live terminal's PID across an archive
and a delete.
