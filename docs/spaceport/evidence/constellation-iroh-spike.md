# Constellation iroh spike — dependency cost, reachability and D84 bounds

**Date:** 2026-12-22. **Host:** macOS 15.7.1 (Darwin 24.6.0) arm64, Apple M4 Max,
16 cores, 128 GiB. **Base:** `origin/main` `002e990df0`.
**Toolchain:** rustc 1.100.0, cargo 1.100.0, cargo-deny 0.20.2.

**Verdict: proceed** to an iroh 1.7.0 endpoint behind the slice-2 `Directory`
trait, with the risks named below. This PR is the spike only: no endpoint, no
record transport, no committed dependency, and no edit to `deny.toml`,
`AGENTS.md` or the decision ledger. No acceptance leg advanced.

## 1. Fixed constraints

[D84](../plan/decisions.json) allows an iroh presence-only peer transport
behind `trait Directory` with two bounds: D15 still applies (a peer is reached
by an explicit iroh ticket / `EndpointID`; no signed DNS, Mainline DHT, mDNS
or embedded Tailscale login), and the local control socket is never exposed to
a peer. This spike enabled no address-lookup service: every endpoint used
`Endpoint::builder(presets::Minimal).clear_address_lookup()`, and no discovery
crate was contacted. The relay tested here was an explicit relay URL in the
dial address (`EndpointAddr::with_relay_url`), not automatic lookup.

The probe is a throwaway binary under `/tmp/spaceport-iroh-spike/iroh-probe`
(not in the repository). It dials one in-process peer on the same host and
echoes 25 bytes over QUIC/TLS. Two endpoints only ran on this host; a two-machine
run and NAT traversal are still part of the acceptance slice.

## 2. What it pulls

`iroh = "=1.7.0"` is edition 2024, `rust-version = "1.91"`, MIT OR Apache-2.0.
It is the QUIC/TLS stack itself, not a thin wrapper:

| Clue | iroh 1.7.0 dependency |
| --- | --- |
| QUIC | `noq` 1.7.0, `noq-proto` 1.7.0, `noq-udp` 1.7.0 (`noq` is the crypto/QUIC fork; `quinn` is not in the tree) |
| TLS / crypto | `rustls` 0.23.48, `ed25519-dalek` 3.0.0, `aws-lc-rs`/`ring` via noq; default feature `tls-ring-ml-kem` enables `ring`, `ring-ml-kem`, `ml-kem` |
| Async runtime | `tokio` 1.54.1 (`rt`, `net`, `fs`, `io-util`, `sync`, `macros`), `tokio-stream`, `tokio-util`, `tokio-websockets`, `tokio-rustls` |
| HTTP / relay | `reqwest` 0.13.5 (`rustls-no-provider`, `stream`), `hyper` 1.13.1, `h2`, `iroh-relay` 1.7.0 |
| Network / NAT | `netwatch` 0.20.3, `portmapper` 0.20.3 (default feature; `igd-next` 0.18.0), `netlink-sys` on Linux |
| Identity / naming | `iroh-base` 1.7.0, `iroh-dns` 1.7.0, `n0-dns-resolver` 0.1.2, `n0-future` 0.3.2, `n0-watcher` 1.0.1 |
| Platform | `jni` 0.22.5 (Android), Apple `system-configuration` / `security-framework`, `plist`, WASM deps (`wasm-bindgen-futures` etc. in Cargo.lock) |

Default features are `metrics`, `fast-apple-datapath`, `portmapper` and
`tls-ring-ml-kem`. One review-relevant detail: `fast-apple-datapath` enables
`noq-udp`'s `apple_fast.rs`, which uses `unsafe` and `dlopen2` to resolve
Apple's private `sendmsg_x` at runtime. That is inside the dependency, not our
`unsafe_code = "deny"` crates, but it should be a named review point and
`default-features = false, features = ["tls-ring"]` removes that feature.
Measured tree-only effect of that alternate feature set: active
`aarch64-apple-darwin` normal tree 231 crates instead of 244, and standalone
lock 358 packages instead of 369 (11 fewer: `portmapper`, `igd-next`,
`xmltree`, `xml-rs`, `ml-kem` family); build time for it was not run.

### 2.1 Cargo.lock delta in the workspace

A temporary workspace member `crates/spike-iroh-probe` with
`iroh = "=1.7.0"` and tokio dev-style features was added, `cargo metadata
--format-version 1` was run, and the lock diff was counted. `Cargo.toml` and
`Cargo.lock` were then restored and the temporary crate removed; `git status`
is clean.

```text
baseline packages: 956
with iroh packages: 1086
added count: 130
removed count: 0
```

The 130 added entries are 129 external crates plus the temporary probe crate.
They include cross-target entries because Cargo.lock resolves every shipped
target; the clean macOS build compiled 257 crates (`grep -c '^   Compiling '`).
New crates include `iroh` 1.7.0, `iroh-base` 1.7.0, `iroh-dns` 1.7.0,
`iroh-relay` 1.7.0, `iroh-metrics` 1.0.3, `noq`/`noq-proto`/`noq-udp` 1.7.0,
`reqwest` 0.13.5, `hyper`/`h2`/`hyper-util`/`hyper-rustls`, `tokio-*` helpers,
`netwatch`, `portmapper`, `igd-next`, `ed25519-dalek` 3.0.0, `ml-kem`,
`jni`, and platform crates. `tokio` itself was already in the baseline lock
(1.54.1) but was not in the active workspace graph; it becomes active with
iroh because iroh directly depends on it.

Active normal dependency tree for the target (`cargo tree -p spike-iroh-probe
--target aarch64-apple-darwin --edges normal --prefix none | awk '{print $1}' |
sort -u | wc -l`): **244** crates (probe included).

### 2.2 Build cost and binary size

Measured with a fresh target directory under the worktree's `target/` and a
warm cargo registry cache; download/network time is excluded. Commands:

```sh
cd /tmp/spaceport-iroh-spike/base-probe
/usr/bin/time -p env CARGO_TARGET_DIR=/Users/clint/code/spaceport/.worktrees/g1257-iroh-spike/target/spike-clean-base cargo build --release

cd /tmp/spaceport-iroh-spike/iroh-probe
/usr/bin/time -p env CARGO_TARGET_DIR=/Users/clint/code/spaceport/.worktrees/g1257-iroh-spike/target/spike-clean-iroh cargo build --release
/usr/bin/time -p env CARGO_TARGET_DIR=/Users/clint/code/spaceport/.worktrees/g1257-iroh-spike/target/spike-clean-iroh-debug cargo build
```

| Measure | Empty base binary | iroh probe (default features) |
| --- | --- | --- |
| Clean release build | 0.28 s real, 0.14 s user, 0.10 s sys | 85.12 s real, 391.20 s user, 24.52 s sys |
| Clean debug build | not timed (trivial) | 45.12 s real, 160.61 s user, 24.10 s sys |
| Crates compiled | 1 | 257 (`Compiling` lines) |
| Release binary | 430,848 bytes | 15,834,208 bytes (unstripped) |
| Debug binary | — | 58,265,432 bytes (standalone default debuginfo; workspace sets `debug = "line-tables-only"`) |
| Target directory (`du -sh`) | 880 KB | 561 MB (release target directory) |

The probe binary is not a stripped application binary and includes no UI; the
delta is the cost of the iroh tree in an otherwise empty executable. A full
`spaceport-gpui` workspace build/test was not run in this spike (it would
rebuild the whole application); the compile numbers above bound the added
crate graph.

### 2.3 cargo-deny against the current configuration

With the temporary member in the graph, `cargo deny check` reported:

```text
error[banned]: crate 'tokio = 1.54.1' is explicitly banned
warning[duplicate]: ... (82 duplicate warnings, baseline was 80)
advisories ok, bans FAILED, licenses ok, sources ok
```

Licences, advisories and sources passed for all 129 added crates. The only
error is the existing workspace-wide tokio ban at `deny.toml:83`. Duplicate
warnings rose from 80 to 82; these are warnings, not failures.

## 3. Reachability without Tailscale

Every run used `presets::Minimal` + `clear_address_lookup()` and printed the
selected path from `Connection::paths()` plus the server's `IncomingAddr`.
The builder core was:

```rust
let mut builder = Endpoint::builder(presets::Minimal)
    .clear_address_lookup()
    .relay_mode(if relay { RelayMode::Default } else { RelayMode::Disabled });
if clear_ip { builder = builder.clear_ip_transports(); }
if loopback {
    builder = builder
        .clear_ip_transports()
        .bind_addr((std::net::Ipv4Addr::LOCALHOST, 0))?;
}
if accepts { builder = builder.alpns(vec![ALPN.to_vec()]); }
let endpoint = builder.bind().await?;
```

The dial address was the server's `EndpointAddr` ticket (`endpoint.addr()`) for
direct modes, or `EndpointAddr::new(server.id()).with_relay_url(relay_url)` for
relay modes. `EndpointAddr` carries the explicit `EndpointId` plus its IP
addresses or relay URL; no discovery lookup was installed. The test message was
25 bytes (`spaceport-iroh-spike-ping`); `echo_ok=true` in every successful run
means it crossed the selected path and arrived back.

| Mode | Dial address | Server / client relay | Connect | Selected path and echo |
| --- | --- | --- | --- | --- |
| `direct` (LAN interfaces) | server ticket with explicit IPs | disabled | 15 ms | `Ip(192.168.23.57:56813)` direct, selected, RTT 2.3 ms; echo true |
| `direct-loopback` | server ticket with `127.0.0.1` only | disabled | 14 ms | `Ip(127.0.0.1:59448)` direct, selected, RTT 0.97 ms; echo true |
| `relay-only` | explicit relay URL only; `clear_ip_transports()` on both ends | n0 `https://use1-1.relay.n0.iroh.link./`, connected | 150 ms | `Relay(https://use1-1.relay.n0.iroh.link./)` selected on both ends, RTT 48-141 ms; echo true |
| `relay-ticket` | explicit relay URL only; IP transports left enabled | n0 relay online in 3.09 s (server), 3.09 s (client) | 59 ms | initial path relay (51 ms RTT), then PathId(1) `Ip(192.168.23.57:51898)` direct/selected at 0.59 ms; echo true |

Exact key lines from the runs:

```text
# direct
connected_ms=16
client_after_connect: id=PathId(0) remote=Ip(192.168.23.57:56813) local=Ip(Some(192.168.23.57)) is_ip=true is_relay=false selected=true rtt=2.413937ms
server_saw_incoming_addr=Ip(192.168.23.57:53477)
echo_ok=true

# direct-loopback
server_addr_addrs={Ip(127.0.0.1:59448)}
connected_ms=14
client_after_connect: id=PathId(0) remote=Ip(127.0.0.1:59448) local=Ip(Some(127.0.0.1)) is_ip=true is_relay=false selected=true rtt=1.046504ms
server_saw_incoming_addr=Ip(127.0.0.1:53167)
echo_ok=true

# relay-only
server_online_ms=1157
server_relay url=https://use1-1.relay.n0.iroh.link./ connected=true auth_denied=None last_error=None
connected_ms=150
client_after_connect: id=PathId(0) remote=Relay(https://use1-1.relay.n0.iroh.link./) local=Relay(RelayUrl("https://use1-1.relay.n0.iroh.link./")) is_ip=false is_relay=true selected=true rtt=141.487792ms
server_selected_path=id=PathId(0) remote=Relay(https://use1-1.relay.n0.iroh.link./) ... is_ip=false is_relay=true selected=true rtt=47.908158ms
echo_ok=true

# relay-ticket
server_online_ms=3091
server_relay url=https://use1-1.relay.n0.iroh.link./ connected=true auth_denied=None last_error=None
connected_ms=59
client_after_connect: id=PathId(0) remote=Relay(https://use1-1.relay.n0.iroh.link./) ... is_relay=true selected=true rtt=51.182792ms
client_after_echo: id=PathId(0) remote=Relay(...) is_relay=true selected=false rtt=50.871724ms
client_after_echo: id=PathId(1) remote=Ip(192.168.23.57:51898) ... is_ip=true is_relay=false selected=true rtt=591.292µs
server_saw_incoming_addr=Relay { url: RelayUrl("https://use1-1.relay.n0.iroh.link./"), ... }
echo_ok=true
```

The `direct` ticket listed a Tailscale interface address (`100.122.79.66`) and
two LAN addresses; the selected path was a LAN address. The `direct-loopback`
run bound and dialed only `127.0.0.1`. No Tailscale process, login or tailnet
was used by iroh in either case; iroh established its own UDP/QUIC path.

**Path conclusion:** both paths work from this host without Tailscale and
without discovery. The explicit ticket direct path is fast and works on
loopback/LAN; the public n0 relay works and is reachable (online ~1.2-3.1 s,
relay RTT ~48-150 ms), and when both IP transports are present holepunching
upgrades an initial relay connection to direct. The relay is an explicit relay
URL in the dial address, not automatic discovery, but it is a third-party n0
endpoint that sees endpoint IDs and source addresses (self-hostable later via
`RelayMode::Custom`). A two-machine NAT traversal run remains unmeasured.

## 4. macOS `local_network_access()` state

`iroh` 1.7.0, `noq` 1.7.0 and `netwatch` 0.20.3 expose no Local Network
permission query or state API. `Endpoint::bind` reports only `BindError::Sockets
{ source: io::Error }` for a failed bind; `RelayStatus::last_error` reports
relay failures. Neither distinguishes Local Network privacy from an offline
host. Spaceport therefore keeps its own check in
`crates/spaceport-client/src/local_network.rs` (`local_network_access()`), which
sends an empty multicast DNS packet and maps `HostUnreachable`/`BrokenPipe` to
`Denied`; no UI was built in this spike.

On this host, compiling the identical probe standalone and running it from the
same shell context returned:

```text
-Err((BrokenPipe, "Broken pipe (os error 32)"))
Denied
```

This is the ad-hoc binary's answer, not a signed Spaceport app bundle's
permission; the real app's responsible-process entry is separate. Notably the
same shell could still complete loopback/LAN same-host direct and internet
relay connections, so the `Denied` state cannot be inferred from iroh
connectivity success and must be shown as its own state from Spaceport's own
check. Cross-host LAN direct under `Denied` was not tested.

## 5. The tokio ban and the cargo-deny mechanism gap

The operator ruling (issue #1257, 2026-12-22) widens the `deny.toml:83` tokio
ban for the constellation transport crate. The only cargo-deny mechanism for an
explicit-ban exception is `[bans].deny[].wrappers` (`skip-tree` only affects
duplicate-version detection, not explicit bans). Its actual semantics are:
**every direct dependent of the banned crate must be listed in `wrappers`, or
the ban still fails**; it is not a subtree exception rooted at one crate, and
wrapper names are global crate names.

Verified on the temporary workspace graph with the temporary probe member:

- `wrappers = ["spaceport-constellation"]` produced `bans FAILED` with
  `error[banned] tokio` and 22 `unmatched-wrapper` warnings (one per direct
  parent present in the deny.toml target graph, including the temporary
  `spike-iroh-probe` crate) plus one `unused-wrapper` warning for
  `spaceport-constellation`.
- A list containing the 22 shipped-target direct parents plus
  `wasm-bindgen-futures`, `zbus` and `spaceport-constellation` passed
  (`bans ok`) with 3 unused-wrapper warnings (`spaceport-constellation`,
  `wasm-bindgen-futures`, `zbus`).
- All-target `cargo metadata` exposed 24 direct tokio dependents including the
  temporary probe; the shipped-target `deny.toml` graph exposed the 22 below.
  `wasm-bindgen-futures` is a wasm-target parent, and `zbus` appeared only in
  the all-target metadata graph (it is not part of iroh's own tree).

The exact shipped-target list that cargo-deny reported as direct parents (with
the temporary probe crate standing in for the future transport crate):

```text
backon, h2, hyper, hyper-rustls, hyper-util, igd-next, iroh, iroh-dns,
iroh-relay, n0-dns-resolver, n0-future, netlink-sys, netwatch, noq,
portmapper, reqwest, spike-iroh-probe, tokio-rustls, tokio-stream,
tokio-util, tokio-websockets, tower
```

For the transport-crate PR, replace `spike-iroh-probe` with the real transport
crate if it directly depends on tokio (if it only depends on iroh, it is not a
direct tokio parent), and verify the list against the real lock; add
`wasm-bindgen-futures` if a wasm target is ever added to `deny.toml.targets`.
The global-wrapper caveat: any of those 22 crate names, wherever it appears in
the graph, is allowed to depend on tokio; a workspace crate outside the list
that directly adds tokio is still denied. The D84 amendment should say this
plainly.

**Landing decision (supervisor, 2026-12-22):** this spike PR makes no
`deny.toml`, `AGENTS.md` or `decisions.json` edit. The exception lands in the
transport-crate PR that brings iroh into the real graph, with the wrapper list
verified against the real lock, an AGENTS.md exception sentence, and a D84
amendment decision. Writing a speculative 22-crate list now would be unchecked
and would silently allow tokio through those names before the crate that needs
it exists.

## 6. CI and mobile implications

- Build/test: 257 crates compile in a clean dev build (45 s on this M4 Max);
  release adds 85 s for an otherwise empty binary. CI's existing dependency
  cache should cover the tree once warmed, but any cold macOS/Linux/Windows job
  builds the 129 new crates. The full workspace timing was not run.
- Binary: release probe 15.83 MB versus 0.43 MB base (unstripped, default
  features). The real app is already large and links GPUI; this delta is still
  a real release-size cost to measure on the app binary later.
- Licences/advisories/sources pass current `deny.toml`; duplicates rise by two
  groups. Tokio is the only ban failure and needs the wrapper list above.
- Mobile via FFI later: iroh is intended for FFI (crate builds a `cdylib` and
  supports wasm), pulls `jni`/Apple system crates in the lock, and `rustup`
  has `aarch64-apple-ios` / `aarch64-apple-ios-sim` installed on this host.
  No iOS or Android build was run. `iroh-ffi` is not published on crates.io
  from this host (API returned 404 on 2026-12-22), so FFI wrappers or a vendored
  binding are a later slice decision.

## 7. Verdict and open risks

**Proceed** to the endpoint behind `trait Directory`, with these named risks
and gates before the acceptance run:

1. **Build/CI and binary cost:** ~130 new lock entries, 257 compiled crates,
   ~45 s dev / ~85 s release clean cost in a minimal probe, ~15.4 MB unstripped
   release delta. Measure the full app `spaceport-gpui` release build on CI
   before accepting the slice size; follow up on build caching and perhaps
   `default-features = false` if review objects to the private Apple datapath
   feature.
2. **No discovery / explicit tickets only (D15):** the probe deliberately
   cleared address lookup. The product must carry explicit tickets/EndpointIDs;
   a ticket with only an EndpointID and no address cannot connect without a
   discovery service. The relay URL is explicit in the dial address; default
   n0 relay dependence and its metadata exposure are named, and self-hosted
   relay remains available later.
3. **Two-machine and NAT traversal unmeasured:** this spike only ran two
   endpoints on one host. Cross-host direct, relay-only from separate NATs,
   and the acceptance's kill/expiry/block connectivity checks remain for the
   slice run.
4. **macOS Local Network privacy:** iroh has no API for it; keep Spaceport's
   own `local_network_access()` and render `Denied` separately. A signed app's
   permission state and cross-host LAN behavior under `Denied` were not tested.
5. **Tokio ban mechanism:** `wrappers` is global by crate name and needs all
   direct dependent names; land it with the real dependency graph as described
   in §5, not speculatively in this evidence-only PR.
6. **Private Apple fast path:** default features compile `noq-udp`'s
   `dlopen`-based `sendmsg_x` path; decide in review whether to keep default
   features or disable `fast-apple-datapath` (alternate tree is 231 vs 244
   active crates; build time not measured).
7. **Mobile/FFI later:** no iOS/Android build run; `iroh-ffi` not on crates.io
   at this date.

Not run: full workspace build/test with iroh, two-machine connectivity,
cross-host NAT traversal, signed-app Local Network state, iOS/Android builds,
and the actual `deny.toml`/`AGENTS.md`/decision edits (deferred by the landing
decision in §5).

## Appendix — throwaway probe and reproduction

The probe source lived at `/tmp/spaceport-iroh-spike/iroh-probe` and was not
committed. Its manifest was:

```toml
[package]
name = "iroh-probe"
version = "0.1.0"
edition = "2024"

[dependencies]
iroh = "=1.7.0"
tokio = { version = "1", features = ["rt-multi-thread", "macros", "time", "net", "io-util", "sync"] }
anyhow = "1"
```

It had four modes (`direct`, `direct-loopback`, `relay-only`, `relay-ticket`),
built the endpoint as shown in §3, dialed the server's explicit `EndpointAddr`
(or relay-only address), echoed 25 bytes, and printed `Connection::paths()` on
both sides. Run commands used for the outputs above:

```sh
cd /tmp/spaceport-iroh-spike/iroh-probe
CARGO_TARGET_DIR=/Users/clint/code/spaceport/.worktrees/g1257-iroh-spike/target/spike-probe cargo run --quiet -- direct
CARGO_TARGET_DIR=/Users/clint/code/spaceport/.worktrees/g1257-iroh-spike/target/spike-probe cargo run --quiet -- direct-loopback
CARGO_TARGET_DIR=/Users/clint/code/spaceport/.worktrees/g1257-iroh-spike/target/spike-probe cargo run --quiet -- relay-only
CARGO_TARGET_DIR=/Users/clint/code/spaceport/.worktrees/g1257-iroh-spike/target/spike-probe cargo run --quiet -- relay-ticket
```

The temporary workspace member used for the lock/dependency count and
cargo-deny checks was removed; `git status` reported no changes outside this
evidence file.
