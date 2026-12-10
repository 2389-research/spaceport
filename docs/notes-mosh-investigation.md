# Mosh for Spaceport Mobile: the answer is reconnect, not a new transport

Issue: [#339](https://github.com/2389-research/spaceport/issues/339) (investigation),
sibling [#340](https://github.com/2389-research/spaceport/issues/340) (the reconnect plan).
Worktree: `/Users/clint/code/spaceport/.worktrees/task-339`, branch `task/339`, base
`aff8f06ac` (#488). Nothing committed, nothing staged.

Scope: reading and writing. No build, no device, no live host. Everything below is
either **counted** from the code (with `path:line`) or **quoted** from an upstream source
with its date. Nothing here is **measured** on a link; §4 says which questions a phone
and a disposable host would still have to answer.

Status at a glance:

- The transport is a **russh client inside the mobile library**: one SSH connection from
  the phone to the operator's account, many channels on it, no relay. Verified in
  `mobile/rust/src/ssh/`.
- Mosh carries exactly **one stateful terminal stream**. In this client that could
  replace at most the iOS Ghostty pane attachment. On Android it would replace nothing:
  input and screen cells both travel over the Herdr bridge, not over a PTY.
- Everything else the client does — roster, Go To, history search, file and image
  staging, key enrollment, the loopback service preview — is a discrete request on the
  same SSH connection. Mosh cannot carry any of it, so SSH stays open beside it:
  two transports, two liveness states, two failures to explain.
- The gap that is real and fixable is **reconnect latency, not the transport**. Neither
  client observes a network change (`ConnectivityManager`, `NWPathMonitor`: zero hits in
  `mobile/`), recovery is **one attempt per established connection**, and a link that
  silently black-holes is noticed by russh's keepalive after about **120 s**.
- **Recommendation:** do not adopt mosh. Do the reconnect work (#340 steps 1–2), keep
  mosh as a documented fallback gated on the measurement in §4. The transport route does
  not change, so no D-number is owed.

Two statements in #339/#340 are out of date as of this reading, both corrected below:
a wire-compatible mosh exists in **Rust** (so the C++/NDK objection is gone), and the
"6–8 round trips, estimated" figure can now be **counted** from the code (§4).

## 1. What the transport is today

| Piece | Where | What it is |
| --- | --- | --- |
| SSH client | `mobile/rust/src/ssh/transport.rs:83` | `russh` 0.65.3 (`mobile/rust/Cargo.toml:23`), in-process, on a per-connection current-thread tokio runtime (`ssh/mod.rs:55`) |
| Connection setup | `ssh/transport.rs:150` `open_bridge` | TCP + KEX + auth, then one non-PTY `exec` of `/bin/sh -c` running Herdr's candidate probe and `remote-client-bridge` (`crates/spaceport-client/src/ssh.rs:89`) |
| Auth | `ssh/transport.rs:99` | account password, or a P-256 key signed by the phone's secure hardware (`ssh/enclave.rs`) |
| Host key | `ssh/transport.rs:43` `check_server_key` | checked before authentication; an unknown or changed key is an error, not a prompt |
| Keepalive | `ssh/transport.rs:88` | `keepalive_interval: Some(30 s)`, `keepalive_max` left at russh's default 3 |
| Setup bound | `ssh/transport.rs:57` | 30 s for connect+auth+exec |
| Bridge | `crates/spaceport-client/src/connect.rs:135` | roster, surface cells, focus fences, input on the bridge channel |
| Per-pane PTY | `ssh/pty/channel.rs:37,72,130` | second and third channels: `herdr pane get <pane>`, `request_pty(true, "xterm-256color", …)`, `herdr terminal attach <id>`; 10 s bound (`channel.rs:10`), two in flight (`pty/open.rs:19`) |
| Port forward | `ssh/service_preview.rs:68` | `channel_open_direct_tcpip` for a remote loopback HTTP preview |
| File/image staging | `ssh/images.rs` | private staging on the same SSH host, pasted back as a path |
| Key enrollment | `ssh/enroll.rs` | appends to `authorized_keys`, then verifies a fresh key-only login |

Two rendering models share that connection, and the difference decides what mosh could
touch at all:

- **Android** draws Herdr's cells from the bridge and sends input as correlated
  `ClientPaneInputEvent`s (`mobile/rust/src/controller.rs:396`). No PTY channel is used.
- **iOS** renders Herdr's `terminal attach` byte stream in Ghostty
  (`mobile/apple/Sources/DirectPaneAttachment.swift:24`), and Ghostty's replies to
  program queries go back up that same channel — `mobile/README.md:231`: "Queries from
  programs in the pane still reach Ghostty."

Reconnect is one attempt, deliberately. `mobile/README.md:358` — "Spaceport tries one
fresh connection" — is implemented in both clients as a latch:
`TransportRecovery.kt` (`take(established, transportLost, focusInterrupted)`) and
`mobile/apple/Sources/TransportRecovery.swift` (same contract, plus a deferral while a
scene is inactive). The Rust side arms it: `transport_lost()` needs a real snapshot
behind it (`controller.rs:263`), and a resume that runs out of time raises
`ResumeTimeout` (`projection/resume.rs:88`) against the shared 5 s activation budget
(`crates/spaceport-activation/src/fence.rs:24`).

## 2. What mosh would change

### 2.1 What it buys, from upstream (read 2026-12-08)

| Claim | Source |
| --- | --- |
| Roaming across IP changes, sleep/wake, and lossy links; state sync instead of a byte backlog | `mosh(1)`, `README.md` of `mobile-shell/mosh` |
| Predictive local echo, underlined until the server confirms | `mosh(1)` |
| Bootstraps **over SSH**, then closes SSH and runs over UDP | `mosh(1)` |
| Default UDP ports 60000–61000; "requires UDP to pass between client and server"; no X or port forwarding; sshfs unsupported | `mosh(1)` |
| `mosh-server` is unprivileged and can live in the user's home directory | `mosh(1)` |
| A dormant session is not reaped by default; `MOSH_SERVER_NETWORK_TMOUT` is unset unless the host sets it | `src/frontend/mosh-server.cc:395,730` |
| Reattach from a *new* client process is documented, but manual: keep the printed key and port, then `MOSH_KEY=… mosh-client ip port` | mosh.org, "Getting Mosh" |
| Last upstream release 1.4.0, 2022-10-27 | GitHub releases API |

### 2.2 What it costs

- **A host dependency.** `mosh-server` must be on the host and on `PATH`; client and
  server must agree on the protocol version. That rewrites `mobile/README.md:4` — "The
  host needs an ordinary SSH account with a POSIX shell and a compatible installed
  Herdr 1" — into something larger, and it is the one promise every other mobile
  document repeats.
- **UDP reachability, unmeasured.** Carrier CGNAT, hotel and corporate networks mangle
  the 60000–61000 range far more readily than they break TCP 22/443. Any mosh path needs
  a reachability test, a fallback, and a diagnostic a user can act on. Nothing in this
  repository can predict that rate; §4.
- **A second secret with its own lifetime.** SSP uses AES-128-OCB with keys handed over
  the SSH channel; reattaching after iOS suspends or kills the app means storing that key
  and port on the phone. That is a new key lifetime beside the host key and the phone
  key, and #339 already names it as a cost.
- **Terminal semantics.** `mosh-server` runs a VT emulator and ships framebuffer diffs
  (`src/terminal/terminaldisplay.cc`, `terminalframebuffer.cc`), so the child's bytes
  never reach the phone. Putting it under Herdr's attach stream inserts a second emulator
  between Herdr and Ghostty — the "queries from programs still reach Ghostty" promise
  becomes mosh's emulator's problem, not Ghostty's.
- **No port forwarding.** `service_preview.rs:68` is a shipped mobile feature built on
  `direct-tcpip`. Mosh cannot carry it (verified above), so the SSH connection must stay
  regardless.
- **Licence.** Upstream is GPLv3-or-later (`COPYING`), with the App Store exception
  mosh.org records for 1.2.3 (Oct 2012). `deny.toml:55` allowlists one fixed set of
  licences, none of them GPL, and says to add a scoped exception rather than widen the
  list; the mobile crate set has its own lockfile (`mobile/rust/Cargo.lock`) and is not
  covered by the root `cargo-deny` job today. So it is an owner licence call, not a build
  failure — but it is a call, and it recurs for every bundled binary.

### 2.3 Correction: a Rust mosh now exists

#339 says "There is no maintained Rust mosh client." As of 2026-12-08 that is not true:

| Crate | Version, date | Licence | Notes |
| --- | --- | --- | --- |
| `mosh` (+ `mosh-network`, `mosh-terminal`, `mosh-platform`) | 0.1.5, 2026-12-08; first published 2026-10-14 | GPL-3.0-or-later | Pure Rust port of mosh master, "wire-compatible with mosh 1.4"; 59 total downloads; one crates.io owner; its own README says v0.1 and "no independent security audit" |
| `libmoshpit` / `moshpit` | 0.26.1, 2026-12-03 | — | Same family of idea, not wire-compatible with mosh |

This removes the C++/NDK/App-Store-build objection and replaces it with a supply-chain
question (two months old, one maintainer, no audit, and its `mosh-server` is Unix-only —
`mosh-platform` owns the tty, pty and process layer). It does **not** touch any other row
of §2.2: the host still needs a server binary, UDP still has to pass, and the client is
still one stateful terminal stream. If mosh is ever green-lit, the Rust port is the
version to spike, not the C++ one.

### 2.4 What mosh could and could not replace

| Client path | Carrier today | Could mosh carry it? |
| --- | --- | --- |
| Roster / Home observation | bridge channel | No |
| Focus fences, Go To, pane map, pane tools | bridge channel | No |
| Android screen cells and input | bridge channel | No |
| iOS Ghostty pane attachment | PTY channel | Yes, as its only channel |
| History search | bridge request | No |
| Image and file staging | SSH exec on the host | No |
| Key enrollment and verification login | SSH channel | No |
| Loopback service preview | `direct-tcpip` | No (mosh has no forwarding) |

The consequence is the decisive one: a mosh path adds a transport rather than replacing
one. The phone would hold a UDP session for one pane and an SSH connection for every
other surface, and "is the host reachable" would have two answers that could disagree.

## 3. The three options

### A. Ship mosh as (part of) the mobile transport

- Carries: the iOS pane stream only; nothing on Android.
- New on the phone: a UDP client, its keys, its own "last contact" state, its own UI.
- New on the host: `mosh-server` on `PATH` and a UDP port in 60000–61000 reachable from
  the phone, installed and pinned like any other host package.
- New in CI: `mobile/build-android` and `mobile/build-apple` grow a second native
  dependency path (Gradle/NDK today; Xcode frameworks or SwiftPM, as the Ghostty package
  already does), and `.github/workflows/android-release.yml` / `ios-testflight.yml` grow
  a licence and export-compliance answer.
- Effort: extra large, and it leaves the reconnect problem unsolved for everything that
  is not a terminal.
- Verdict: no. The one thing it would fix is the pane stream's liveness; the phone's
  "can I type yet" question is answered by the bridge, which mosh never touches.

### B. Emulate mosh's useful behaviour over the existing transport — **recommended**

Four properties are worth taking; none needs a new dependency or a host change:

1. **Notice the network, don't wait for the keepalive.** Subscribe to
   `ConnectivityManager` (Android) and `NWPathMonitor` (iOS) and, on a path change, run
   the resume check immediately with a short deadline. Today the client learns nothing
   until the user acts or the 120 s keepalive budget expires. This lives in the client
   controllers, so no protocol and no host requirement changes.
2. **Do not spend the one attempt on a dead socket.** Today, a failed resume consumes
   `TransportRecovery`'s single allowance; a fresh handshake started beside the resume
   check, keeping whichever succeeds first, costs nothing when the resume works and turns
   a lost attempt into a recovered one.
3. **Show the gap honestly.** Last screen plus a quiet "reconnecting" state is already
   the pattern (`mobile/README.md` Last screen, `park()` in
   `mobile/apple/Sources/MobileConnection.swift`); the missing piece is the trigger, not
   the presentation.
4. **Skip predictive echo.** On Android there is no PTY to echo into — cells come from
   Herdr, and Compose already draws typed text immediately. On iOS, unacknowledged local
   bytes would put the phone's screen ahead of Herdr's authoritative cells, which is the
   divergence the fence design exists to prevent.

Cost: client-side only, roughly #340's 300–500 lines plus tests. This is also the only
option that helps Android, which is where "it feels stuck" would show first.

### C. Do nothing

- Cheap and honest: Herdr already owns the session, so nothing is lost server-side when
  the phone disappears, and the one-shot resume is already tested (`tests/resume.rs`,
  `tests/park_peer.rs`, both `TransportRecovery` suites).
- But it leaves a measurable defect in place: up to ~120 s of silent staleness with no
  signal to the user, and a single failure ending in "select the pane again". #340's
  measurement step (a reconnect timeline in Copy connection diagnostics) is the cheap
  way to find out whether that is actually what users hit.
- Verdict: do nothing *about mosh* — that is this option, and it is right — but not
  nothing about reconnect.

## 4. What can be derived here, and what still needs a device

The diagnostic report today carries the build, connection stage, last failure stage,
negotiated capabilities and the last roster observation
(`mobile/apple/Sources/MobileConnection.swift:53`, `SessionController.kt:90`). It carries
no timings, so #339's scenario table cannot be filled from a checkout.

| Question | What the code already says | Status |
| --- | --- | --- |
| Round trips for a fresh connection | 1 TCP + 1–2 KEX + 1 `ssh-userauth` service request (russh `encrypted.rs:1122`) + 1 password or 2 publickey (`client/mod.rs:536`) + 1 channel open + 1 `exec` + 1–2 bridge hello/welcome/snapshot = **8–10** | counted, not measured |
| Round trips to the first pane byte | + channel open, `herdr pane get`, PTY open, `terminal attach` = **3–4** more | counted |
| Resume from parked | 1 request + 35 ms polls against the 5 s fence budget, then one fresh connection | counted |
| Detection of a silently dead link | keepalive every 30 s, error once `alive_timeouts > keepalive_max` (3), i.e. the 4th tick ≈ **120 s**; a refused or unreachable route fails sooner | counted from russh 0.65.3 |
| Wi-Fi→LTE handoff recovery time | unknown; no network observer exists to start it | **unmeasured** |
| One-shot-resume failure rate over ≥10 attempts | unknown | **unmeasured** |
| Keystroke-to-echo p50/p95 over LTE vs Wi-Fi | Android: one bridge round trip. iOS: one PTY round trip. Numbers need a link | **unmeasured** |
| Whether a tailnet (D15) keeps the address across a handoff, so TCP survives | plausible; no telemetry or corpus in this repo says how our users connect | **unmeasured** |
| UDP 60000–61000 success rate on carrier networks | nothing here can predict it | **unmeasured**, and the gate on any mosh spike |

Honest limit: this note was written without a phone, a cellular plan, or a disposable
host. Claiming any of the unmeasured rows would be inventing evidence, which
`plan/gaps.json` (`G-PUSH-TRANSPORT`) already forbids for the neighbouring push work.

## 5. Recommendation

**Do not adopt mosh for the mobile client. Fix reconnect, and keep mosh as a documented
fallback.**

1. Land #340 steps 1–2: a reconnect timeline in Copy connection diagnostics, then a
   network-change trigger, a foreground handshake raced against the resume check, and a
   shorter foreground keepalive — with the existing guarantees intact (one in-flight
   request, no replay of unacknowledged input, a refused resume still requires a fresh
   selection).
2. Fill the §4 table on both platforms over cellular and Wi-Fi before deciding anything
   else. If the numbers show the complaint is *reconnection failure*, step 1 closes it.
   If they show it is *keystroke-to-echo at high RTT*, that is the only result that
   justifies revisiting mosh.
3. If mosh is ever revisited, spike `mosh-rs` (§2.3) for the iOS pane channel only, opt-in
   per host, with `mosh-server` detection, an explicit UDP-reachability failure message,
   the SSH connection retained for everything in §2.4, and no predictive echo. Do not
   ship the C++ client.
4. Record the outcome where the next reader will find it. The transport route does not
   change, so no D-number is required; if the owner wants the "SSH-only host, no bundled
   relay" promise to stop being implicit, that is a one-line decision entry written by
   them, not by this note.

## 6. What would change this answer

- A measurement showing most failures are *latency*, not connectivity, on both
  platforms — predictive echo then has a real customer.
- A plan to move the roster and pane paths off discrete SSH channels (a Herdr-side
  multiplexed session), which would remove the two-transport objection that decides this
  today.
- A decision to allow a Spaceport helper process on the host. That is the route D56
  closes ("no new Spaceport transport/federation service") and it is not this note's to
  reopen.
