# A54 no automatic conversion/resume — private Core (partial, Core leg)

Session `P2` (private Core). This is a partial attestation: the detach half ran
on a private Core and shows an adapter surviving every client detaching, but
showing/hiding native chat and the missing-adapter message need `M·M4` in a real
window. The Core leg stays `not_run`.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Host adapter | `target/release/sheprd-acp`, built by `cargo build --locked --release -p spaceport-gpui -p spaceport-acp`, 6,065,088 bytes, sha256 `8614c6e629dc3bb9136ec78b7fe635b2bba60193797a3ecbe49de80204b23e01`, selected through `SHEPRD_ACP_TEST_BINARY` |
| Command | `HERDR_CORE_TEST_BINARY=… SHEPRD_ACP_TEST_BINARY=… cargo test --locked -p spaceport-core-client --features adapter-live-test --lib acp -- --ignored --nocapture` (`P2-b`) |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | fixture `Sandbox`: private `tempfile` under `/tmp` (`hc*`) with its own `HOME`, `XDG_*`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`; the adapter's agent is the deterministic `acp_peer.py`, so no host-side agent process is involved |
| Log | [`logs/P2b-adapter-live.log`](logs/P2b-adapter-live.log) |

## Result

`P2-b` passed **2 passed, 0 failed**. The fixture A54 names:

```
private Core pid 81814, adapter pid 81845, terminal t1, endpoint e3a9bdc21cb74bf995abc98428c3012b, sandbox /tmp/hcPzc0Cr
same adapter epoch after reconnect: 4a4e1181-0a76-4d3b-a954-a9e08babf447
private terminal killed, Core child reaped, and sandbox removed
test tests::live::acp::detach::a_core_owned_adapter_survives_all_clients_detaching ... ok
```

Against the row's pass rule — "no show/hide or restore changes the adapter or
agent PID set":

- Core reports the adapter's pid at run time (`adapter pid 81845`) and the same
  pid in the attached terminal.
- Two chat clients attach, one turn completes ("before detach", answered
  `allow`), and then **every** viewer and the `Core` handle are dropped. No
  client remains to own or restart the adapter.
- A fresh `Core` connection lists the terminal as `Live` with the **same
  pid 81845**, the same labels, and `keep == false`; reattaching reports the
  same pid again.
- The chat client reconnects to the same live process: the cursor epoch is
  unchanged (`4a4e1181-…`), its sequence is higher, the transcript entries and
  session are identical, and a second turn ("after reattach", answered `deny`)
  appends to the same conversation.
- The fixture ends only its own terminal (`kill` → `Finished`), stops its own
  core, and asserts the serve child was reaped and the sandbox removed.

## What this record does not prove

- **Show and hide of native chat** are not exercised: no window is involved and
  no view was opened or closed. A54's Core fixture is the detach/reattach path.
- **The missing-adapter message** is unattested here; that is the explicit
  "absent adapter produces an explicit message" clause and needs `M·M4`.
- The removal audit the row also cites
  ([t04-teleport-engine-removal.md](../t04-teleport-engine-removal.md),
  [t06-chat-lifecycle-policy-removal.md](../t06-chat-lifecycle-policy-removal.md))
  was not re-derived. The Herdr 1 leg stays `not_run`.
