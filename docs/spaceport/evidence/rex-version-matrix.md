# Rex version matrix — mixed builds and rolling upgrades · #1061

**One window can hold Rex devices on different builds, and each device answers
for itself.** A device that does not serve our revision, or lacks a method, is
refused alone as `incompatible_api`, a field a newer build adds does not drop a
roster, and no capability is ever inferred from an advertisement or a snapshot.
No real Rex server was available for this slice, so the live mixed-version run
is `not_run` below with its reason; every measured row is an offline fixture or
in-process decoder check.

Part of [#1037](https://github.com/2389-research/spaceport/issues/1037) · Stream A
· acceptance [RX26](../plan/acceptance.json) · contract
[docs/11 §4–§5](../docs/11-rex-runtime-interfaces.md#4-capabilities-and-refusals)
· failure harness [index](rex-failure-scenarios.json) · R0 findings
[rex-r0.md](rex-r0.md).

## Newer servers · #1715

Recorded on 24 December 2026 on macOS arm64. This section replaces the exact
server version and reported revision rules in the rest of this note.

Rex 1.1.0-preview.4 (`7d21151e`) reports API revision 69. It also still serves
revision 31. Its handshake answers our hello with `api_revision: 31` and
`api_server_revision: 69`. When no revision is shared, it closes with "no common
API revision: server speaks 0 to 69". Rex 1.0.1 (`fd6318a2`) says "0 to 31".

So the handshake decides compatibility:

- The client asks for exactly revision 31. The welcome must agree on 31.
- `server.status` reports the newest revision a server speaks. Below 31 is
  refused. Above 31 is not.
- The server version is information. The doctor marks one outside
  `TESTED_SERVER_VERSIONS` as `untested`.
- "No common API revision" is `Error::NoSharedRevision`, which is
  `incompatible_api`. Before, it read as refused access. The refusal names the
  range that server speaks; the doctor carries those two numbers as `speaks`
  and says which side to update.
- Method, identity and snapshot format checks are unchanged.
- A saved device holds the host and account, not the version. An upgrade in place
  still matches it. Requests already out are not repeated, because the instance
  in the verified pin changes.

| Check, on 1.0.1 and on 1.1.0-preview.4 | Result |
| --- | --- |
| `probe-rex-macos.sh` (roster, identity, layout moves, restart) | passed on both |
| `probe-rex-macos.sh --startup` | passed on both |
| `probe-rex-macos.sh --terminal` (history, cells, modes, replies, create) | passed on both |
| Native window, SSH and Tailscale against 1.1.0-preview.4 | **not_run** |

## Pinned inputs

| Input | Value | Where |
| --- | --- | --- |
| Base | `origin/main` at `ff837f8865`, branch `feat/1061-rex-capabilities` | this slice |
| API revision | `31` | `EXPECTED_API_REVISION` in `crates/spaceport-control-protocol/src/protocol/rex.rs`; `Principal::validate` in `crates/spaceport-rex-client/src/lib.rs`; `Control::open_at` hello in `crates/spaceport-rex-client/src/control/mod.rs` |
| Server version | `1.0.1` until #1715 | `TESTED_SERVER_VERSIONS` in `protocol/rex.rs` |
| Control protocol | `rex.control.v1` | `PROTOCOL` in `crates/spaceport-rex-client/src/control/mod.rs` |
| Terminal data protocol | `rex.data.terminal.v1` | `crates/spaceport-rex-client/src/control/attachment.rs` |
| Roster fixture | `evidence/rex-revision-31.json` | every compat and roster fixture |
| Platform | macOS Darwin 24.6.0 arm64, `rustc`/`cargo` 1.100.0 | no server, socket, tunnel or window started |

## What the client refuses, and by which symbol

Every rule below is matched on a variant, never on error text. Where two rules
apply, the first one the boundary reaches ends the read.

| Difference a device answers with | Refused as | Symbol | Effect on the device |
| --- | --- | --- | --- |
| `api_revision` below 31 on a roster or pin | `Error::Incompatible(reported)` | `Principal::validate`, `crates/spaceport-rex-client/src/lib.rs` | the read fails whole; no session or block is kept |
| `rex_version` other than 1.0.1 | not refused since #1715 | `Principal::validate` | none; the doctor may say `untested` |
| control handshake `welcome.api_revision != 31`, or hello echoed on another revision | `Error::Incompatible` | `Control::open_at`, `control/mod.rs` | the connection ends before a request is sent |
| `server.version` and `server.status` disagree on the revision | `Error::Identity` | `control/projection.rs` (`Pin` verification) | the pin is not trusted |
| saved record differs from the verified pin | `Error::Identity` via `Host::verify` | `crates/spaceport-gpui/src/rex/hosts.rs` | the device stops for the user; nothing is rewritten |
| one of `SERVER_METHODS` or the terminal `program_status` route is missing | `Error::MissingMethod(route)` | `RosterApi::decode`, `crates/spaceport-rex-client/src/api.rs` | nothing from the shortened catalog is trusted |
| a route is duplicated or redirected | `Error::AmbiguousMethod(route)` | `RosterApi::decode` | the same |
| the server answers `method_not_found` for a request | `control::Error::Unsupported` | `control/inbox.rs` message parsing | mapped to `Failure::IncompatibleApi` |
| a field, method or block type this client does not know | tolerated | serde default in `lib.rs`/`api.rs`; `RosterApi::decode` retains known calls only | known fields keep their meaning; unknown ones are dropped |

`RosterApi::decode` checks only that the roster methods exist and are named
once. An extra method, an extra creator or an extra field is discarded, which
is what lets a newer build's advertisement decode on an older client. The
terminal-only rule is `SERVER_METHODS` plus `com.superlogical.terminal.program_status`.

`rex::doctor::failure` (`crates/spaceport-gpui/src/rex/doctor.rs`) is the one
mapping from those errors to the diagnosis a report carries:

| Diagnosis | Comes from |
| --- | --- |
| `ChangedIdentity` | `Error::Untrusted`, `Error::Identity`, SSH identity or pin refusal |
| `IncompatibleApi` | `Error::Incompatible`, `Error::NoSharedRevision`, `Error::MissingMethod`, `control::Error::Unsupported`, SSH pin wrapping a revision error |
| `AuthorizationDenied` | `control::Error::Denied`, `Refused(401 \| 403)` |
| `Unreachable` | every other error |
| `StaleRoster` | a loss after a roster stood; the last verified state stays |
| `TerminalOnly` | the screen or input channel failed while the roster is live |

## Advertised versus verified

| Claim | What it is | Never allowed to prove |
| --- | --- | --- |
| `rex api list --json` | an advertisement, parsed only by `RosterApi::decode` | that a read, write, attachment or session creation works |
| a verified roster | the device's identity, revision, version and session rows, checked by `Principal::validate` | that a key reaches a shell or that a screen sample arrived |
| a screen sample | one fresh frame from the screen exporter | that the input attachment is live |
| a live input attachment | the shared terminal channel answered a frame for this epoch | that the server accepts a new session |

The per-device `abilities` list is computed in `rex::doctor::abilities`
(`abilities_of(monitor, cx)`) from exactly three proofs in `doctor::proof`:
whether a roster is standing, the screen channel's state and the input
channel's state. The doctor report, the picker panel
(`menu/devices/add_device/rex/abilities.rs`, `render_rex_abilities`) and now
`rex list` all read the same `abilities(proof)` computation, so they cannot
disagree. The rules it
encodes are:

- no roster standing: every action answers `no_roster`;
- a roster standing but no live screen sample: `screens` answers `no_sample`;
- a roster standing but no live attachment: `input`, `resize` and `history`
  answer `no_attachment`, so a snapshot never implies typing;
- a stale roster: `observe` stays offered, `create` answers `stale_roster`;
- a live roster: `observe` and `create` are offered; a mutation still needs its
  own receipt (`control::session::create_session`).

### The "where safe" reading of §4

`docs/11-rex-runtime-interfaces.md` §4 settles the policy for this slice: a
missing method, or a server that does not serve our revision, refuses **that
device** as `Failure::IncompatibleApi`; it is not turned into a partly working
device with a smaller action list, and no per-action subset compatibility is
invented. "Where safe" means the differences that cannot change a read's
meaning are tolerated — unknown fields, unknown methods and unknown block
types are ignored so a newer build that only adds fields still decodes, and an
earlier verified roster stays readable while the device is stopped for review.
A device that never verified a roster grants nothing and names the missing
proof on each action.

## Action × transport × build matrix

Legend: **verified** is backed by a named test or recorded probe below;
**advertised** is a server claim only; **not_run** has no recorded run.
Every `Live` cell refers to the R0 qualification
([rex-r0.md](rex-r0.md)) on Rex 1.0.1, revision 31; no other Rex build was
available for this slice.

| Action | Proof required (`doctor::abilities`) | Local unix (fixture) | Local unix (live, R0) | SSH forward (fixture) | SSH forward (live, R0) | Tailscale HTTPS | Mixed revisions (this slice) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Observe roster | standing verified roster | verified: control/replay/compat tests | verified: Mac probe, `--devices`, `--app` | verified: `ssh::tests`, `tests::watch`, control tests | verified: Mac→Linux probe | identity only (`rex-r0.md` "Direct and local devices"); roster **not_run** | revision 31 read; revision 30 refused `incompatible_api`; a newer server that still serves 31 is read (#1715); unknown fields kept |
| Read screens | fresh screen sample | verified: surface/replay tests, picker panel tests | verified: Mac sidebar preview, `--devices` | verified: `probe-rex-ssh.sh --spaces` in R0 | verified: `--spaces` | **not_run** | roster without sample answers `no_sample` |
| Send input | live input attachment | verified: attachment/input tests | verified: `--devices`, `--terminal` | verified: attachment tests | verified: `--check-terminal` | **not_run** | never granted from a snapshot: `no_attachment` |
| Resize | live input attachment | verified: attachment resize tests | verified: `--desktop`, `--check-terminal` | verified: attachment tests | verified: `--check-terminal` (3 resize calls) | **not_run** | same refusal as input |
| History | live input attachment + terminal snapshot | verified: snapshot/history tests | verified: R0 terminal snapshot (96 lines) | verified: surface tests | verified: `--terminal` | **not_run** | same refusal as input |
| Create workspace (mutation) | live verified roster | verified: `control::session` creation tests | verified: R0 `--devices` created one workspace on the selected local target | verified: session tests | verified: R0 "Saved SSH devices" (New Workspace opened a default shell under the second target) | **not_run** | `create` refused `stale_roster` once the roster goes stale; no pending action is replayed |
| Mixed fleet in one window | per-device proof | verified: `two_builds_side_by_side_each_answer_for_themselves`, `a_build_mismatch_names_itself_and_withdraws_what_it_never_proved` | **not_run**: no second Rex build or binary here | — | — | — | each device answers for itself |

Advertised rows never promote an action: `rex api list` has no column because
it proves no action at all. The live mixed-version run (two real Rex builds
side by side, then upgrade one, then downgrade one) is **not_run**: this slice
has no disposable Rex fixture or second binary, so it stays a fixture-only
claim.

## Fixture coverage this slice added

| Claim | Fixture/test |
| --- | --- |
| unknown fields across roster, principal, session, block, status record, ability and catalog are tolerated | `tests::compat::a_field_this_client_does_not_know_is_not_a_reason_to_drop_a_roster`, `protocol::rex::tests::an_ability_tolerates_a_field_from_another_build`, `a_device_entry_tolerates_fields_from_another_app_build` |
| two builds side by side decode or refuse independently | `tests::compat::two_builds_side_by_side_each_decode_on_their_own_revision` |
| upgrade and downgrade one build, by revision and server version | `tests::compat::an_upgrade_and_a_downgrade_are_refused_or_accepted_by_revision` |
| a missing method on an upgraded or downgraded catalog is named; unknown methods are dropped | `tests::compat::an_advertised_catalog_that_lacks_a_method_names_that_method`, `a_catalog_that_gains_or_loses_a_method_says_which_build_it_is`, `tests::api::require_every_server_method_once_under_its_own_name` |
| an unsupported revision keeps the number it reported | `tests::compat::a_revision_this_client_does_not_speak_is_refused_with_its_number` |
| a reconnect or instance change recomputes the offered actions | `rex::doctor::tests::a_reconnect_recomputes_the_actions_it_offers` |
| a lost epoch revokes its pending request and starts clean, never replaying it | `rex::tests::capabilities::a_lost_epoch_revokes_its_request_and_the_reconnect_starts_clean` |
| the doctor and `rex list` expose the same per-device abilities and refusal reasons | `rex::doctor::tests::a_snapshot_alone_offers_reading_and_refuses_every_typing_action`, `a_build_mismatch_names_itself_and_withdraws_what_it_never_proved`, `menu::devices::add_device::rex::tests::abilities::the_device_list_reports_each_saved_devices_abilities_and_refusal`, `control::client::tests::rex_lines::rex_device_list_shows_each_devices_abilities_and_refusals` |
| the CLI names every action and refusal by its wire word | `control::client::tests::rex_lines::rex_device_list_uses_the_wire_name_for_every_action_and_refusal` |

The scenario index carries this as
[`compat-mixed-versions`](rex-failure-scenarios.json), run offline with
`cargo test --locked -p spaceport-rex-client --all-features --lib tests::compat::`.

## CLI and GUI surface

- `spaceport rex list --json`: each entry of `devices` now carries
  `abilities`, the same [`Ability`](../docs/11-rex-runtime-interfaces.md#12-two-examples)
  shape `rex doctor` reports (`{"action":"input","refusal":"no_attachment"}`),
  in `Action` order. Existing fields and their order are unchanged.
- `spaceport rex list` (text): after the device line it prints `can` and
  `refused` lines with the wire names, matching `rex doctor`'s wording.
- `spaceport rex doctor`: unchanged in shape, schema 2 still, same abilities.
- GUI: the device panel already renders the doctor's abilities through
  `render_rex_abilities`; no new widget was added.
- `spaceport rex agents` / `rex watch` device rows: unchanged. The fleet
  projection (`rex::fleet::Device`) is a pure `Monitor` projection with no
  `App`, used by the attention inbox on every roster delivery, so carrying
  abilities there would thread `App` state through the fleet worker and wake
  watch readers on attachment changes; `rex list` and `rex doctor` carry the
  per-device abilities instead.

## Measured here

Fixture and in-process only; no Rex server, socket, tunnel or native window was
started. Platform, base and toolchain are in [Pinned inputs](#pinned-inputs).
Transport: none (paired in-memory streams and the committed revision 31
capture).

| Command | Result |
| --- | --- |
| `cargo test --locked -p spaceport-control-protocol` | pass: 114 passed, 0 failed |
| `cargo test --locked -p spaceport-rex-client --all-features` | pass: 189 passed, 0 failed, 6 ignored in the library; the `rex_fixture` target 11 passed, 1 ignored; the SSH targets 0 passed, 1 ignored each (live, opt-in) |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- rex::` | pass: 333 passed, 0 failed |
| `cargo test --locked -p spaceport-gpui --bin spaceport -- control::` | pass: 295 passed, 0 failed |
| `cargo test --locked -p spaceport-gpui --test cli` | pass: 36 passed, 0 failed |
| `cargo clippy --locked -p spaceport-control-protocol -p spaceport-rex-client -p spaceport-gpui --all-targets -- -D warnings` | pass: finished with no warnings |
| `just check-file-size && just check-conventions && just check-sorted && just format-check` | pass: all source files within 1,000 lines, conventions and sorted regions clean, `cargo fmt --all -- --check` clean |
| `cd docs/spaceport && python3 tools/spec.py render && python3 tools/spec.py check --skip-schema` | pass: package integrity passed; 688 local file links checked, schema validation skipped |

### Deferred and limits

- The live mixed-version run (two Rex builds side by side, upgrade one,
  downgrade one), both local and over SSH: **not_run**, no disposable Rex
  binary or second build is available here. It needs
  `docs/spaceport/tools/probe-rex-macos.sh` (and `probe-rex-ssh.sh` on an
  authorized Linux fixture) with two explicit Rex binaries; no probe takes a
  second-binary argument yet.
- Tailscale HTTPS live observation, screen, input, resize, history and
  mutation: **not_run**; only identity and listener verification ran in R0
  (#1068).
- Windows, `just ci`, `live_gui` and other platforms: left to CI.
- The acceptance legs in `plan/acceptance.json` stay `not_run` for every
  platform: this slice records fixture and in-process evidence only, which
  never stands in for a live leg under D81.
- Redaction: no capture, address, account, path or terminal text was added or
  changed here; every fixture uses the committed, redacted revision 31 capture
  and synthetic identities.
- Recorded against [#546](https://github.com/2389-research/spaceport/issues/546):
  fixture evidence only; the live mixed-version leg stays *not_run* with the
  reason above.
