# A25 attachments — local Core stage (partial, Core leg)

Session `P2` (private Core). This is a partial attestation: the Core route A25
needs for a *local* terminal ran, but nothing here puts a file to a remote
machine, and no fixture observes the terminal screen during a transfer. The Core
leg stays `not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Commands | `P2-a`: `HERDR_CORE_TEST_BINARY=… cargo test --locked -p spaceport-core-client live -- --ignored --nocapture`; supporting `cargo test --locked -p spaceport-core-client put` |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | fixture `Sandbox`: private `tempfile` under `/tmp` (`hc*`) with its own `HOME`, `XDG_*`, `TMPDIR`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`; staged files land inside that sandbox directory |
| Logs | [`logs/P2a-core-client-live.log`](logs/P2a-core-client-live.log), [`logs/A25-core-client-put.log`](logs/A25-core-client-put.log) |

## Result

`P2-a` passed **18 passed, 0 failed**; the supporting `put` suite passed **4
passed, 0 failed, 1 ignored**. The fixture A25 names:

```
test tests::live::machines::a_real_core_stages_distinct_binary_files_for_one_terminal ... ok
```

What it asserts:

- Two puts of the **same name** to one terminal produce two different paths:
  `report.bin` and `report-2.bin`, both under the private sandbox, so the second
  transfer does not overwrite the first.
- The recovered bytes are exactly what was sent, including the NUL and `0xFF` /
  `0xFE` bytes: reading each path back gives `[0, 255, 65]` and `[66, 0, 254]`.
  The bytes were not text-encoded on the way.
- Core reports `bytes` matching each file's length for both transfers.

The fixture issues no input or attach write at all: the transfer is a
`terminal.put` call and nothing else, so no path was typed into the terminal by
the transfer step.

## What this record does not prove

- **A remote target.** The terminal is started on the private hub's own core.
  `P2-a`'s fixture-machine test does route a terminal to a `lab` machine, but it
  never puts a file there, so "bytes reach the intended machine" is attested for
  the local machine only.
- **Nothing typed, observed.** The claim rests on the fixture issuing no input,
  not on reading the terminal's cells; no screen assertion exists.
- **The drag/drop and clipboard-image steps** in A25's scenario need `M·M8` and
  have not run. The Herdr 1 leg stays `not_run` with its existing records
  ([b10-binary-transfer-matrix.md](../b10-binary-transfer-matrix.md),
  [t07-terminal-put.md](../t07-terminal-put.md)).
