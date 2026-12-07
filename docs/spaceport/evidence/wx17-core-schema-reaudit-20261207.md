# wx17: the Core 0.1.20+ schema re-audit

Task `wx17` (#322) asked: when Core 0.1.20 ships, diff the framed JSON-RPC
schema and credit-flowed stream behavior against `spaceport-core-client`'s
expectations, and either confirm the D69 opt-in gate can flip or name what
breaks. This audit ran 2026-12-07 against **Core 0.1.23** (tagged, commit
`d2148434`) — the newest release — comparing its `schema/hc.openrpc.json`
against 0.1.20's (`de97ea5`, the audited tag) and against the client's own
contract.

## Method table

| Check | Result |
| --- | --- |
| Every method `spaceport-core-client` calls | **All 17 present in 0.1.23** (`Method::ALL` in `crates/spaceport-core-client/src/method.rs` vs the OpenRPC table) |
| Methods removed since 0.1.20 | none |
| Methods added since 0.1.20 | `terminal.put_begin`, `terminal.put_chunk`, `terminal.put_finish`, `terminal.put_abort` (chunked binary transfer, 0.1.22) — additive; the client does not call them |

## The deltas that touch Spaceport's calls

- **`doc.set` internal error code −32000 → −32603.** Invisible to the client:
  refusals are matched by `data.kind` (`Refusal::into_error` in
  `crates/spaceport-core-client/src/connection.rs`), never by numeric code.
- **`events.subscribe` gains an optional `docs` parameter** (document
  filtering, 0.1.22). `paramStructure` stays `by-name`; the client sends its
  existing params by name and the new one is optional — additive.
- **`terminal.kill` / `terminal.label` gain an `unavailable` error kind.**
  Additive error variants; the client's `Refusal` carries `data.kind` through
  as an opaque string.
- **`terminal.run`'s description** now documents OSC 7577 resume for kept
  terminals. Parameter list unchanged.
- **`terminal.put`'s description** documents chunked transfer on a direct
  route. Its own request/result schema is **unchanged**; `hello`,
  `terminal.attach` request and result are **unchanged** byte-for-byte.

## Stream behavior deltas worth noting (from the changelog and schema)

- Chunked `terminal.put_*` (0.1.22): a future client improvement for large
  writes, not a compatibility requirement — the single-shot `terminal.put`
  still works against 0.1.23.
- `docs` filtering on subscriptions (0.1.22): an unfiltered subscriber hears
  everything as before; the client's current subscription shape is preserved.
- OSC 7577 resume (0.1.23): a Core-side behavior; the client's attach and
  event handling is unaffected.

## Verdict

**No breaking delta against `spaceport-core-client`.** Every method the client
calls survives 0.1.20 → 0.1.23 with unchanged request/result shapes; the only
wire-visible changes are additive parameters, additive error kinds, and a
numeric error code the client never matches on. The `MIN_VERSION` floor
("0.1.13") needs no change, and nothing in 0.1.23 breaks the credit-flowed
stream expectations `A12`'s live tests assert.

Per wx17's own terms, this confirms the schema half of the D69 opt-in gate's
re-audit. What it does not settle: the live `just test-core <binary>` run
against a real 0.1.23 binary (the behavioral half), and the owner's separate
decision to flip Core-by-default (#327) — which this record unblocks but does
not make.
