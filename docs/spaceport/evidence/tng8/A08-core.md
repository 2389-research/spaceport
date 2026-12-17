# A08 partial launch and membership — private Core (Core leg)

Session `P2` (private Core). Both of the fixtures A08's Core leg names ran and
passed, and the Core pass rule clause holds, so this leg moves to `passed`. The
Herdr 1 leg is untouched.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Commands | `P2-d`: `HERDR_CORE_TEST_BINARY=… cargo test --locked -p spaceport-gpui --bin spaceport core_terminals::workspace_ui::tests::live -- --ignored --nocapture`; `P2-c`: the same `cargo test` with `core_terminals::workspace_document::edit::tests::live` |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | each fixture's own `tempfile` sandbox under `HERDR_TEST_TMPDIR=/tmp` (`hcgmem*`, `hcedit*`) with its own `HOME`, `XDG_*`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`; `server stop` ends only that core |
| Logs | [`logs/P2d-workspace-ui-live.log`](logs/P2d-workspace-ui-live.log), [`logs/P2c-workspace-document-live.log`](logs/P2c-workspace-document-live.log) |

## Result

`P2-d` **3 passed, 0 failed**; `P2-c` **4 passed, 0 failed**. The two fixtures
A08 names are in them:

```
test …::live::ui_refuses_same_group_conflict_and_fences_an_uncertain_version ... ok
test …::live::membership_edits_only_the_private_core_document ... ok
```

Against the row's pass rule — "the conflict is reported while the fixture
terminal stays alive and ungrouped":

- **The terminal exists first.** The fixture starts `sh -c "sleep 120"` through
  the Core client, records the pid Core reports, and keeps it live across the
  whole test.
- **The conflict is reported.** A second client renames the same group while the
  test window is still on version 1. The window's Add click is refused and the
  flash text names the group id; the document stays at version 2 with the other
  writer's label.
- **The terminal stays alive and ungrouped.** After the refusal, the Core list
  has exactly one terminal at the original address with the **same pid**, and
  the group row has an **empty member list** — the terminal was never added to
  it. No rollback killed or restarted the process.
- **The retry is fenced, not repeated blindly.** The fixture raises a
  `WriteUnknown` at version 2, the guard blocks the next Add click with an
  "unconfirmed" message and no document write, and only after the document
  advances to version 3 does the same click succeed at version 4 — with the
  same terminal pid still listed.
- **Membership writes only the private Core document.** `P2-c`'s
  `membership_edits_only_the_private_core_document` adds and removes a member
  through the document and asserts `core.list(false)` has no terminals at all,
  so the membership edit created and killed nothing.

## What this record does not prove

The "launch" in this fixture is a Core `run` call and a document write, not an
app-side launch: no window started the terminal through the sidebar's own launch
action, and `P2-d` drives a GPUI test window, not a native one. The Herdr 1 half
of A08 — the same conflict path in a real window, with the terminal outside the
group and `spaceport window list --json` — needs `M·M8` and has not run.
