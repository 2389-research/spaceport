# A16 concurrent permission response — private Core (Core leg)

Session `P2` (private Core). A16's Core fixture is `P2-b` and it passed, so this
leg moves to `passed`. The Herdr 1 leg is untouched.

## What ran

| Field | Value |
| --- | --- |
| Revision | `d81d019884` (`origin/main` tip; tree clean apart from the records this session adds) |
| Runtime | `/Users/clint/.local/bin/herdr-core` → `~/.local/share/herdr-core/active/Herdr Core.app/Contents/MacOS/herdr-core`, `hc 0.1.19`, 6,239,216 bytes, sha256 `98b0653b40f22028eea6020b6bf3e39ff77e6012286437ca9f8efd24b7ecd758`, selected explicitly through `HERDR_CORE_TEST_BINARY` |
| Host adapter | `target/release/sheprd-acp`, built by `cargo build --locked --release -p spaceport-gpui -p spaceport-acp` (`just build-release`), 6,065,088 bytes, sha256 `8614c6e629dc3bb9136ec78b7fe635b2bba60193797a3ecbe49de80204b23e01`, selected explicitly through `SHEPRD_ACP_TEST_BINARY` |
| Command | `HERDR_CORE_TEST_BINARY=… SHEPRD_ACP_TEST_BINARY=… cargo test --locked -p spaceport-core-client --features adapter-live-test --lib acp -- --ignored --nocapture` (`P2-b`) |
| Machine | macOS 15.7.1 (Darwin 24.6.0), arm64, host `maximum-entropy` |
| Isolation | the fixture's `Sandbox`: private `tempfile` under `/tmp` (`hc*`) with its own `HOME`, `XDG_*`, `HC_SOCKET` and `HC_LAUNCHD_DIRECT`; the adapter runs under Core with the deterministic `crates/spaceport-core-client/tests/fixtures/acp_peer.py` as its agent, so no host-side agent, credential or network is involved |
| Logs | [`logs/P2b-adapter-live.log`](logs/P2b-adapter-live.log), [`logs/P2-build-release.log`](logs/P2-build-release.log) |

## Result

`P2-b` passed **2 passed, 0 failed**. The fixture A16 names:

```
private Core pid 81814, adapter pid 81845, terminal t1, endpoint e3a9bdc21cb74bf995abc98428c3012b, sandbox /tmp/hcPzc0Cr
test tests::live::acp::a_core_owned_adapter_shares_one_permission_result ... ok
```

Against the row's Core pass rule — "the second answer is rejected with a typed
rejection and the transcript records exactly one decision":

- The first chat client prompts and Core raises a permission titled
  `Run fixture command`; the client answers `allow`.
- A **second** client attaches, sees that permission in its snapshot, and
  answers `deny` to the same id. Its ack carries
  `rejected: Some(Rejection::UnknownPermission)` — a typed rejection, not a
  second decision.
- A third client's snapshot and follow-up changes end with the agent's reply
  `chosen allow` and an **empty** permission list: exactly one decision was
  recorded for the one request.

## What this record does not prove

- The "expired request" variant is exercised only as this same
  `UnknownPermission` rejection after the request is resolved. No time-based
  expiry path is driven by the fixture.
- "Descriptive tool text cannot grant consent" is the Herdr 1 half of A16's
  pass rule and is not tested here; the deterministic peer's prompt title is a
  fixed string in the fixture, not tool output.
- The reply text `chosen allow` comes from the deterministic `acp_peer.py`, not
  from a real agent, and the peer protocol is what is qualified — not native
  GUI parity.
