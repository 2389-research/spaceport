# Replay fixtures

One file here is one Rex control exchange recorded against a disposable server, plus the roster
that server showed at the time. `src/replay/`, compiled only for the crate's unit tests
(`#[cfg(test)]`), replays it through the real control client without a server, a clock or a thread.
Read [`../../README.md`](../../README.md) for what the seven injected faults mean.

## What a capture holds

```json
{
  "api_revision": 31,
  "expected": {"sessions": [{"blocks": ["b1"], "revision": 7, "session_id": "s1"}]},
  "format": 1,
  "frames": [
    {"after_ms": 0, "at": "hello", "direction": "out", "text": "{\"type\":\"hello\", ...}"},
    {"after_ms": 2, "at": "welcome", "direction": "in", "text": "{\"type\":\"welcome\", ...}"}
  ],
  "name": "one-session",
  "protocol": "rex.control.v1",
  "target": {"account": "account", "api_revision": 31, "endpoint": "unix:///run/user/1000/rex/server.sock",
             "host_id": "host", "instance_id": "instance",
             "principal": {"gid": 1000, "kind": "peer", "transport": "unix", "uid": 1000},
             "rex_version": "1.0.1"},
  "transport": "unix"
}
```

- `frames` is the whole exchange in wire order, client first. `direction` is `out` for a client
  frame and `in` for a server frame. Each `text` is one WebSocket text message, unparsed.
- `after_ms` is how long after the previous frame (or after the capture starts, for the first)
  the frame crossed the wire, in milliseconds. A replay reads its clock from these: the control
  client compares its request deadlines against that clock and never the process clock. A frame
  without an `after_ms` cannot carry its own time and the capture is refused (`Untimed`).
- `at` names the checkpoint a plan may inject a fault at, just before that frame. Names are unique
  and every fault fires at exactly one of them.
- `target` is the identity the client verified before the exchange. Replay feeds it to the control
  client, so a capture only replays against the server it recorded.
- `expected` is the server's own roster, recorded independently of the client's projection. A
  replay that publishes anything else reports a roster divergence instead of converging.
- `format`, `protocol`, `api_revision` and `transport` version the capture. A fixture whose
  `welcome` frame disagrees with them, or whose `target.endpoint` does not match its `transport`
  (`unix` and `ssh` carry `unix:///…`, `tailscale` carries `https://…`), is refused before replay.

## Refused captures

One file under `refused/` is a capture this build must never replay or sanitize. The accepted
captures sit at the top level and are loaded as the replay corpus; nothing here reads `refused/`
as a corpus. `src/replay/tests/refusals.rs` reads every file below and asserts the refusal by
error variant, never by its wording; `sanitize` yields no capture for any of them.

| File | Why it is refused |
| --- | --- |
| `refused/refused-credential-field.json` | a frame carries the credential field `authorization` (`Private::Field`) |
| `refused/refused-token-prefix.json` | a frame carries an `sk-` token (`Private::Token`) |
| `refused/refused-key-material.json` | a frame carries PEM private key material (`Private::Key`) |
| `refused/refused-unknown-format.json` | `format` is `2`, which this build does not read (`Format`) |
| `refused/refused-wrong-protocol.json` | `protocol` is `rex.control.v2`, not this client's (`Protocol`) |
| `refused/refused-wrong-api-revision.json` | `target.api_revision` disagrees with the capture's `api_revision` (`Target`) |
| `refused/refused-transport-mismatch.json` | `transport` is `unix` but `target.endpoint` is an `https://` origin (`Transport`) |

## Record a capture

Use a disposable server, one client and no other writer. The exchange is the `hello`, the
`welcome`, and each request with the reply the server sent for it, in the order they crossed the
socket. Record the client frame as it was written and the server frame as it was read; never
reorder, reformat or summarize them.

The command line has no `capture`, `inspect`, `sanitize` or `replay` verb. The replay harness lives
behind `#[cfg(test)]` in `spaceport-rex-client`, and the captures committed here are already
sanitized. Connecting to a disposable server, verifying its identity and reading its roster
independently of the client stay with the probes in the crate README.

Before a capture is committed, sanitize it with the test-only `replay::sanitize` helper and inspect
it with `Fixture::summary`; both are reachable only from this crate's unit tests.
`replay::sanitize` rewrites the account, host, instance, user, uid, gid and home directory a
capture records, and refuses the capture outright when it carries a credential field, a recognized
token prefix or private key material. A refused capture cannot be replayed either, so a secret
cannot reach CI by accident. Sanitizing twice changes nothing, and
`replay::tests::redaction::a_committed_capture_survives_sanitizing_unchanged` fails when a capture
here still carries an identity.

A test calls the same three reads directly: `Fixture::decode`, `replay::sanitize` and
`Fixture::summary` (with the protocol, API revision, transport, target, frame count, request
methods and checkpoints). Run the corpus with
`cargo test --locked -p spaceport-rex-client --lib replay::`.

Adding a refusal means adding its file under `refused/`, naming its reason in the table above,
asserting its error variant in `src/replay/tests/refusals.rs`, and adding its name and bytes to
`crates/spaceport-gpui/tests/cli/refused.rs`, which runs the shipped binary against every refused
fixture. The command line has no `sanitize` verb to redact a capture with: the harness is
test-only, and `spaceport-gpui`'s `cli::tests::control_commands::rex_has_no_inspect_sanitize_or_replay_verbs`
pins that.

## Add a minimized regression

1. Reproduce the failure with a seeded plan over an existing capture first:
   `Plan::seeded(&fixture, seed)` names the fault and checkpoint it drew.
2. Reduce the capture to the frames that still fail. Drop trailing frames and every request the
   failure does not reach; keep the `welcome`, the `target` and the frames around the checkpoint.
3. Add the file here and register it in `src/replay/tests.rs` so the corpus replays it unbroken.
4. Name the fault explicitly in `src/replay/tests/faults.rs` with `Plan::at(checkpoint, fault)`,
   next to the assertion that states the outcome. Do not leave the case to a seed.
5. Keep `expected` as the server really showed it, not as the client projected it.

A capture is offline evidence about the client. Live, native and long-running evidence stays with
the probes in the crate README.
