# Constellation slice 3 — iroh transport behind `Directory`

**Date:** 2026-12-22. **Host:** macOS 15.7.1 (Darwin 24.6.0) arm64, Apple M4 Max.
**Base:** `origin/main` `1da60f8d9d` (the merged iroh spike PR #1673).
**Toolchain:** rustc 1.100.0, cargo 1.100.0, cargo-deny 0.20.2.
**Spike this follows:** [constellation-iroh-spike.md](constellation-iroh-spike.md).

This slice puts an iroh 1.7.0 endpoint behind the slice-2 `Directory` trait
(`crates/spaceport-control-protocol/src/presence/directory.rs`): presence
records only, explicit tickets only, never the control socket (D84). It does
not add UI rows, `share_enabled`, or any CLI change, and it runs no acceptance
leg.

## 1. What was built

`crates/spaceport-constellation`:

- `PeerDirectory::bind(Options { bind, peers, relay_mode })` builds the endpoint
  from `iroh::endpoint::presets::Minimal` with `clear_address_lookup()`, sets
  the one ALPN (`spaceport/constellation/presence/1`), and starts an accept loop
  that answers record requests. `ticket()` returns the explicit `EndpointAddr`
  a peer dials; a peer left with only its `EndpointId` cannot be reached.
- `Directory for PeerDirectory`: `publish` holds one record per instance in
  memory (replacing what that instance left), `withdraw` removes it, and
  `poll(now)` opens one QUIC/TLS connection per configured peer, sends the one
  request (`records`), reads a bounded answer (at most `MAX_RECORDS` canonical
  records, `MAX_BYTES * MAX_RECORDS` bytes), closes, and applies the local
  directory's rules: signature-invalid chunks and trailing bytes count
  `unreadable`, `expires_at <= now` counts `expired`, one record per instance
  by newest sequence, and the rest past `MAX_RECORDS` counts `skipped`.
- `Bind::Any` (iroh's unspecified IPv4/IPv6 sockets) and `Bind::Loopback`
  (`127.0.0.1` random port) are closed alternatives; `Options::default()`
  disables relays and has no peers.
- Failures are a `thiserror::Error` in `src/error.rs` with the transport source
  kept (`Bind`, `Address`, `Runtime`, `Connect`, `Open`, `Write`, `Finish`,
  `Read`, `TooLong`, `Timeout`).

Two additive edits in `crates/spaceport-control-protocol/src/presence` were
needed for any non-local `Directory` implementation (approved by the supervisor
for card g1257; no trait signature or existing variant changed):

- `Poll::new(records, unreadable, expired, skipped)` in `presence/directory.rs`.
- `DirectoryError::Peer { action, peer, source }` in
  `presence/directory/error.rs`, with a Display test in
  `presence/directory/tests.rs`.

## 2. iroh feature set

```toml
iroh = { default-features = false, features = ["tls-ring"], version = "=1.7.0" }
```

This drops the default `tls-ring-ml-kem`, `portmapper` and
`fast-apple-datapath` (a `dlopen`'d private Apple API; spike §2): the lock gains
120 packages (baseline 956 → 1076) and removes none, against 130 with default
features. `tracing` is a normal workspace dependency; `tokio` is used only by
this crate (`rt-multi-thread`, `time`).

## 3. Tokio exception (D84 amendment D86)

`deny.toml`'s `[bans].deny` tokio entry gained `wrappers`: the direct tokio
parents of the `tls-ring` tree for the release targets plus
`spaceport-constellation` (20 names: `backon`, `h2`, `hyper`, `hyper-rustls`,
`hyper-util`, `iroh`, `iroh-dns`, `iroh-relay`, `n0-dns-resolver`, `n0-future`,
`netlink-sys`, `netwatch`, `noq`, `reqwest`, `spaceport-constellation`,
`tokio-rustls`, `tokio-stream`, `tokio-util`, `tokio-websockets`, `tower`).
`igd-next` and `portmapper` from the spike's list are not in this tree.
`just audit-deps` reports `bans ok` with no unmatched or unused wrapper.

The caveat is recorded in `deny.toml`, `AGENTS.md` and decision
[D86](../plan/decisions.json): `wrappers` is global by crate name, so any crate
bearing one of those names anywhere in the graph may depend on tokio, while a
workspace crate not on the list that adds tokio is still denied.

## 4. Graph side effect: `tracing/log`

`iroh` → `noq` → `noq-udp` has default feature `tracing-log`, which turns
`tracing/log` on workspace-wide (`cargo tree --workspace -e features -i
tracing`). That enlarges `tracing::debug!`/`warn!` expansions, so eight
pre-existing functions with Linux-only `cognitive_complexity` allowances now
cross the 25 ceiling on macOS too (matching the numbers those allowances
already recorded for Linux). This PR widens each existing item-scoped allow to
every target, re-dated 2026-12-22 with the cause and the actual number:
`spaceport-client`'s `connect.rs:262` (38), `ssh/mux/shared.rs:480` (26),
`surface_images.rs:143` (27), `terminal_attach.rs:322` (26);
`spaceport-control-protocol/src/socket.rs:138` (26);
`spaceport-gpui`'s `app.rs:473` (41, recorded as 39 before), `host_menu.rs:80`
(54), `terminal_painter/frame.rs:84` (30). No new allow was added.

## 5. What ran

- `cargo test --locked -p spaceport-constellation`: 4 wire unit tests and 6
  `tests/loopback.rs` integration tests passed (0.03 s and 0.10 s). The
  integration target binds two in-process endpoints on `127.0.0.1` only, relay
  disabled, dialled by explicit ticket: publish → poll reads the record and the
  counts alone, `PresenceRecord::open` refuses an unaccepted key
  (`UnknownInstance`) and accepts it once remembered, withdraw removes it from
  the next poll, a tampered record is `unreadable` on the wire and refused as
  `Tampered` by `open`, an expired record counts `expired`, the newest sequence
  wins, and an `EndpointId` with no address fails `poll` with a
  `DirectoryError::Peer` that keeps its source. These tests use loopback
  networking (an integration target).
- `cargo test --locked -p spaceport-control-protocol -p spaceport-client`:
  passed (718 + 3 + 114 + 1 tests).
- `cargo clippy --locked -p spaceport-constellation --all-targets -- -D warnings`:
  passed on macOS.
- `cargo clippy --locked --workspace --all-targets --no-default-features -- -D warnings`
  and the default-features pass: both passed. The `--all-features` pass was not
  run: `sparkle-updater`'s build script requires `Sparkle.framework`
  (`SPARKLE_FRAMEWORK_PATH`), which is not downloaded on this host.
- `cargo test --locked -p spaceport-gpui --bin spaceport -- rex:: terminal_painter:: app::`:
  473 passed.
- `just audit-deps`, `just check-spec check-file-size check-sorted
  check-conventions check-i18n`, `cargo fmt --all -- --check`: all passed.
- Direct path: the loopback integration tests above use the direct IP path.
- Relay path with this feature set: a throwaway probe (not committed) built
  both endpoints with `presets::Minimal`, `clear_address_lookup()`,
  `clear_ip_transports()` and `RelayMode::Default`, waited `online()`, and
  dialled `EndpointAddr::new(server.id()).with_relay_url(relay)`. On this host:

  ```text
  online_ms=1191
  server_relay=https://use1-1.relay.n0.iroh.link./
  connected_ms=56
  client_path remote=relay:https://use1-1.relay.n0.iroh.link./ is_relay=true is_ip=false selected=true rtt_ms=51.32
  echo_ok=true
  ```

## 6. Not run and owed

- **Two-machine / relay / NAT acceptance leg: `not_run`.** No cross-host run,
  no relay-only-across-NATs run, no holepunch check, and none of the
  acceptance's kill/expiry/block connectivity legs. Only one host ran the
  loopback integration tests and one explicit-relay probe. The spike §7 risks
  (build/CI and binary cost, two-machine path, signed-app Local Network state,
  mobile/FFI) stand.
- **Peer-claim UI rows mockup: owed by a later slice.** This slice has no UI,
  no `share_enabled` and no CLI change, and no mockup was made.
- `--all-features` clippy pass on this host (Sparkle) and a full
  `spaceport-gpui` release build/size measurement were not run here.
