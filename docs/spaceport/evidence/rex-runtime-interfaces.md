# Rex runtime interfaces: the contract streams A–D build against

[#1045](https://github.com/2389-research/spaceport/issues/1045) asks for one agreed set of Rust
interfaces before streams A–D of [#1037](https://github.com/2389-research/spaceport/issues/1037)
build their parts. The contract is
[docs/11-rex-runtime-interfaces.md](../docs/11-rex-runtime-interfaces.md); this note records what it
settled, what it could not, and what was actually checked. **No runtime code changed and no Rex
server, socket, tunnel or window was started for this slice.**

## What the contract settles

- One owner per responsibility, from endpoint choice and identity verification in
  `spaceport-rex-client`, through supervision and recovery in the runtime, to rendering in
  `spaceport-gpui`, and the shared report types in `spaceport-control-protocol`.
- Typed identities: the saved target as the device key, `control::Pin` as the only proof of
  identity, and a connection generation paired with the device that every event, snapshot and
  receipt must carry — including the rule that anything from an ended generation is dropped.
- Capabilities, refusals and gaps spelled once, errors mapped to one diagnosis by variant, the
  snapshot boundary and ordering rules, the bounded queues and memory budgets with their owners,
  cancellation and shutdown, and the four operation receipt states.
- The reconnect rule the contract left open: an unchanged device is retried by the app on a capped,
  staggered backoff; a changed identity, a refusal or another version stops and waits for the user;
  disconnect, disabling Rex, quit or the last window closing stops everything. The
  [Rex contract](../docs/09-rex-contract.md) and the client README now point at it instead of requiring
  **Reconnect** for every loss.
- The fixture hooks (committed replay captures, the #1053 scenario index, the decoder baselines and
  the two probes) and the acceptance owners for each stream.

The plan gained `RA` for the runtime move (#1046): stream A was the one stream with no task.

## What stays open

- The generation type's shape, and whether `spaceport-rex-runtime` keeps `Monitor` or replaces it,
  is #1046's decision. The contract only requires that it exists and that GPUI never mints one.
- Mobile consumption is #552's, under its own build, trust and release rules.
- Direct Tailscale HTTPS and a mixed-version fleet have no recorded live run; both stay
  fixture-only claims in the contract.

## Checks run

Run from the repository root on the branch `docs/1045-rex-runtime-interfaces`:

| Command | Result |
| --- | --- |
| `just check-spec` | 46 tool tests pass; package check passes (506 local links, 23 tasks, 87 scenarios) |
| `just check-file-size` | all source files within 1,000 lines |
| `just check-sorted` | all keep-sorted regions sorted |
| `just check-conventions` | pass |
| `just check-i18n` | 2,412 messages in 117 files valid and used |
| `just check-commits` | pass |

No Rust suite was run: the only crate file touched is `crates/spaceport-rex-client/README.md`,
which the crate includes as documentation and which no test reads. Nothing here shows a Rex
behavior; the contract's claims about behavior cite the tests and probes that already cover them.
