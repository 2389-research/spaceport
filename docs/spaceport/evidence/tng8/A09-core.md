# A09 view-only restore — document refetch on private Core (partial, Core leg)

Session `P2` (private Core). This is a partial attestation: A09's Core leg is
the supporting `P2·P2-e` half only — a document refetch after a notice and after
a hub/machine reconnect — while the row's pass rule is about saved-state restore
on a real desktop. The Core leg stays `not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Command | `HERDR_CORE_TEST_BINARY=/Users/clint/.local/bin/herdr-core cargo test --locked -p spaceport-gpui --bin spaceport core_terminals::observation::tests::live -- --ignored --nocapture` (`P2-e`) |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | two fixture-owned sandboxes under `HERDR_TEST_TMPDIR=/tmp` (`hcobs*`): a hub and a "remote" core reached through a `$TEST_*` relay script the fixture writes and chmods itself; each has its own `HOME`, `XDG_*`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`, and both are stopped by `server stop` on drop |
| Log | [`logs/P2e-observation-live.log`](logs/P2e-observation-live.log) |

## Result

`P2-e` passed **2 passed, 0 failed**:

```
test core_terminals::observation::tests::live::worker_refetches_local_document_after_notice ... ok
test core_terminals::observation::tests::live::remote::selected_remote_document_refetches_after_notice_and_reconnect ... ok
```

- The local worker reads document version 0, a `doc.set` raises it to 1, and the
  worker publishes version 1 after the notice. The worker thread is joined, so
  the assertion is on a delivered mailbox entry, not on a sleep.
- The remote selection keeps the permanent machine ID across a notice, a remote
  stop, a **stale** projection while the machine is gone, a remote restart, and
  a later version 2 write; the hub's own document stays at version 0 throughout,
  so the remote read is not served from the hub's copy.

## What this record does not prove

Nothing about saved state. A09's pass rule is that a quit and reopen over
surviving, missing and renamed references shows fresh authoritative state,
reattaches survivors, and never restarts an absent agent — that is `L·L1`'s
evidence (already recorded on the [Herdr 1 leg](A09-herdr1.md)), and its
receipts (`complete.txt`, the phase JSON, the sha256 files) are not produced by
any Core command. What this session adds is only that the document a restored
view would re-read is refetched rather than cached on Core. The Core leg stays
`not_run`, and the sheet gives no Core fixture that restores a saved state.
