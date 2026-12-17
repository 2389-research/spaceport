# Replay fixtures

One file here is one Rex control exchange recorded against a disposable server, plus the roster
that server showed at the time. `src/replay/` replays it through the real control client without a
server, a clock or a thread. Read [`../../README.md`](../../README.md) for what the seven injected
faults mean.

## What a capture holds

```json
{
  "api_revision": 31,
  "expected": {"sessions": [{"blocks": ["b1"], "revision": 7, "session_id": "s1"}]},
  "format": 1,
  "frames": [
    {"at": "hello", "direction": "out", "text": "{\"type\":\"hello\", ...}"},
    {"at": "welcome", "direction": "in", "text": "{\"type\":\"welcome\", ...}"}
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
- `at` names the checkpoint a plan may inject a fault at, just before that frame. Names are unique
  and every fault fires at exactly one of them.
- `target` is the identity the client verified before the exchange. Replay feeds it to the control
  client, so a capture only replays against the server it recorded.
- `expected` is the server's own roster, recorded independently of the client's projection. A
  replay that publishes anything else reports a roster divergence instead of converging.
- `format`, `protocol`, `api_revision` and `transport` version the capture. A fixture whose
  `welcome` frame disagrees with them, or whose `target.endpoint` does not match its `transport`
  (`unix` and `ssh` carry `unix:///…`, `tailscale` carries `https://…`), is refused before replay.

## Record a capture

Use a disposable server, one client and no other writer. The exchange is the `hello`, the
`welcome`, and each request with the reply the server sent for it, in the order they crossed the
socket. Record the client frame as it was written and the server frame as it was read; never
reorder, reformat or summarize them.

In code, `spaceport_rex_client::replay::Recording` wraps the stream the control client opens and
keeps those frames in wire order, each comparable as JSON because the client writes its own field
order. Connecting to the server, verifying its identity and reading its roster independently of the
client stay with the caller: `spaceport rex` has no `capture` subcommand yet, because a live
recording needs a disposable Rex server that no offline check can stand in for.

Then sanitize it before it is committed:

```bash
spaceport rex sanitize recorded.json --out capture.json   # redact identities, or refuse secrets
spaceport rex inspect capture.json                        # what a reader is committing
spaceport rex replay capture.json --seed 7                # break it at a drawn checkpoint
```

`spaceport rex sanitize` rewrites the account, host, instance, user, uid, gid and home directory a
capture records, and refuses the capture outright when it carries a credential field, a recognized
token prefix or private key material. A refused capture cannot be replayed either, so a secret
cannot reach CI by accident. Sanitizing twice changes nothing.
A test calls the same three reads directly: `Fixture::decode`,
`spaceport_rex_client::replay::sanitize` and `Fixture::summary` (what `rex inspect` prints, with
the protocol, API revision, transport, target, frame count, request methods and checkpoints).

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
