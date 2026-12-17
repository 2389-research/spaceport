# A53 event epoch and document refresh — Linux saved-state phase receipts (Herdr 1 leg, partial)

Session `L` (Linux row of the [tng8 run sheet](../tng8-run-sheet.md)). Partial
attestation; the leg stays `not_run` until the sheet's remaining halves run.

## What ran

The record cites the phase receipts the two Linux saved-state runs already
produced on `tinyboi` — the fixture whose artifact list A09's row names:

| Field | Value |
| --- | --- |
| Revisions | `8c94dd66f9` (first run), `29e9d3b05f` (rerun after the evidence-dir move) |
| Runtime | Herdr `0.9.5` `herdr-linux-x86_64`, digest-verified; one daemon for the whole scenario |
| Command | the `native_saved_state_recovery` commands in [L1-L2](logs/L1-L2-fedora44-xvfb.log) |
| Machine | Fedora 44, x86_64; Xvfb-owned display |

## What the receipts show against A53's rule

- **A runtime restart replaces stale projections rather than suppressing new
  events.** The fixture launches three GUIs (`a`, `b`, `c`) against one
  continuously observed daemon; each launch re-reads the saved state and the
  receipts show the fresh authoritative list each time (`a-restored`,
  `b-restored`, `c-restored`), not a projection stuck at the previous boot.
- **A change while disconnected is not lost.** GUI B's tab close is persisted
  (`after-b` snapshot), and GUI C restores exactly the survivor — the change
  made while no GUI was attached is delivered to the next client rather than
  suppressed by the older sequence.
- **Stale data is rejected, not shown.** Phase C's deliberately corrupted
  ambiguous layout (`before-c`) is refused: the window shows the repair
  guidance (OCR-verified `repair-{640,900}.png`) and the files after (`after-c`)
  match the pre-corruption state, proving old bytes never presented as live.
- **The event stream is bounded and typed to the end.** The witness observed
  one welcome per launch (boot id + focused workspace in
  `herdr-welcome.json`), the daemon survived all three GUI quits, and its
  shutdown receipt (`herdr-events.txt`) records the typed `ServerShutdown`
  followed by EOF — no unbounded queue, no missed typed event.

## What this record does not prove

A53's pass rule's Core half (`P2·P2-a`, `P2·P2-e` — the restarted *hub*
reporting `missed`, the document re-read through the unchanged machine ID)
belongs to the `core` leg, which has not run. This record covers only the
saved-state half on the Herdr 1 leg.

## 2026-12-17 — the saved-state receipts at `b663b6f463`

`native_saved_state_recovery` ran again on `tinyboi` (Fedora 44, owned Xvfb):
**1 passed, 0 failed** in 26.04 s, with the same receipt set
([L1-L2 log](logs/L1-L2-fedora44-xvfb-20261217.log), files under
[`_raw/session-l-20261217/saved-state/`](_raw/session-l-20261217/saved-state/)).
It re-tests the same three claims as the earlier run, all of which held again:
three GUI launches against one continuously observed daemon each restoring the
fresh authoritative list (`a-restored`, `b-restored`, `c-restored`), GUI B's
tab close persisted and delivered to GUI C (`after-b` → `c-restored`), and the
corrupted layout refused with `after-c` matching `before-c`. The corruption in
`before-c-editor-groups.json` is a duplicated `id` key in one group's `pick`
(`{"kind":"page","id":300,"id":3}`), so readers that keep the first or the
last key disagree on the tab; the file's bytes are unchanged after the
refusal, and `backup.json` records a separate rejection of
`browser-tabs.json`.

The `core` half of A53's rule (`P2·P2-a`, `P2·P2-e`) still has no Linux
record: no herdr-core binary was available on this host. The leg stays
`not_run`.
