# A53 event epoch and document refresh — private Core (Core leg)

Session `P2` (private Core). All three fixtures A53's Core leg names ran and
passed, so this leg moves to `passed`. The Herdr 1 leg keeps its Linux
saved-state record.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Commands | `P2-a`: `HERDR_CORE_TEST_BINARY=… cargo test --locked -p spaceport-core-client live -- --ignored --nocapture`; `P2-e`: the same `cargo test` with `core_terminals::observation::tests::live` |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | each fixture's own `tempfile` sandboxes under `/tmp` (`hc*`, `hcobs*`) with their own `HOME`, `XDG_*`, `TMPDIR`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`; the "remote" side is a relay script the fixture writes itself, and every core is stopped by `server stop` on drop |
| Logs | [`logs/P2a-core-client-live.log`](logs/P2a-core-client-live.log), [`logs/P2e-observation-live.log`](logs/P2e-observation-live.log) |

## Result

`P2-a` **18 passed, 0 failed**; `P2-e` **2 passed, 0 failed**. The three
fixtures A53 names:

```
test tests::live::remote_document::remote_document_reloads_by_core_id_after_hub_and_machine_reconnect ... ok
test …::live::remote::selected_remote_document_refetches_after_notice_and_reconnect ... ok
test …::live::worker_refetches_local_document_after_notice ... ok
```

Against the row's pass rule:

- **The restarted hub reports `missed`.** The hub core is stopped and restarted,
  and the fixture subscribes again on the restarted hub. When the fixture
  machine is then stopped and restarted, the first batch the stream yields has
  `missed` set; the test waits for that signal, not for a clock.
- **The document is re-read through the unchanged machine ID to the newer
  version.** While the hub was down the remote document advanced from version 1
  to version 2. After the restart the fixture renames the machine (`lab` →
  `work`), and the document read through the **same** `machine_id` returns
  version 2 with the version-2 value — the rename did not change the identity
  the read used.
- **The post-restart event is delivered rather than suppressed by an older
  sequence.** A new write raises the remote document to version 3, and the
  restarted hub's stream delivers a notice naming the renamed machine `work` at
  version 3; the document read afterwards is version 3.
- The supporting `P2-e` tests add the app-worker side: a local document refetch
  after a notice (version 0 → 1 delivered to the mailbox), and a remote
  selection that holds its `Ready` version, goes `Stale` while the machine is
  down, and refetches version 1 and then version 2 after the restart, with the
  hub's own document still at version 0.

## What this record does not prove

- No saved state. `L·L1` still supplies the quit/reopen half of A53's evidence
  ([A53-herdr1.md](A53-herdr1.md)); nothing here restores a window.
- One platform (macOS arm64), one core version (`0.1.19`). The "hub restart"
  is a stop/start of a private `serve` child on the same socket path, not a
  Core upgrade or a machine reboot.
