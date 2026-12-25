# Rex P1 — layout request payloads and what stays unverified

Issue [#1051](https://github.com/2389-research/spaceport/issues/1051), part of
[#1037](https://github.com/2389-research/spaceport/issues/1037) stream C (RX12,
RX18, RX19) and [#551](https://github.com/2389-research/spaceport/issues/551).
Interfaces: [shared runtime interfaces](../docs/11-rex-runtime-interfaces.md) §9.
Contract: [Rex contract](../docs/09-rex-contract.md) (R4).

Interactive mockup: [spaceport-rex-end-workspace](https://artifacts.folk-fujita.ts.net/p/spaceport-rex-end-workspace/).

Slice 1 wires one layout mutation: ending a Rex workspace with `session.destroy`.
It does not guess the body of any other layout method. The probe tool now has a
read-only `--mutations` mode that records `api list` and `api describe` for the
layout methods and the window-create method `api list` names, so later slices
read the schema instead of guessing.

## Proven verbatim by the probe fixtures

The probes call the Rex CLI's `api call -s SESSION` form. The `-s` flag selects
the session; the WebSocket payload our client writes spells that selection as
the same top-level `session_id` field every session-scoped method already uses
(`session.view`, `session.list_clients`, `session.list_blocks`,
`session.attach`, `session.detach`). The authorization for that mapping is the
probe line with `-s` and no payload for `session.view` (`probe api call -s "$sid"
session.view >view.json`, `probe-rex-macos.sh:590`): our client calls
`session.view` with `{"session_id": ...}` and observes the same answer. Line
numbers below are for this branch's `probe-rex-macos.sh`, after its `--mutations`
block; each quoted command is the stable anchor if the script shifts again.

| Method | Payload the probe proves (besides `-s SESSION`) | Probe line |
| --- | --- | --- |
| `session.destroy` | none beyond `-s` → `{"session_id": ...}` in our payload | `probe-rex-macos.sh:629`, `probe-rex-ssh.sh:434` |
| `session.transfer_window` | `{window_id, to_session_id}` | `probe-rex-macos.sh:624-625` |
| `session.detach_block` | `{block_id}` | `probe-rex-macos.sh:634`, `660` |
| `session.move_block` | `{block_id, anchor_block_id}` | `probe-rex-macos.sh:639-640` |
| `session.float_block` | `{block_id, bounds}` | `probe-rex-macos.sh:643-644` |
| `session.focus_block` | `{block_id}` | `probe-rex-macos.sh:158` |
| `client.set_label` | `{label}` | `probe-rex-macos.sh:517`, `588` |
| `com.superlogical.terminal.program_status` | `{block_id, args: {}}` | `probe-rex-macos.sh:592` |

Exact probe lines:

```sh
# probe-rex-macos.sh:158 (session.focus_block)
probe api call -s "$sid" session.focus_block "$(jq -cn --arg b "$first" '{block_id:$b}')" >focused.json
# probe-rex-macos.sh:517 and 588 (client.set_label)
probe api call client.set_label '{"label":"startup-end"}' >marker.json
probe api call client.set_label '{"label":"passive-end"}' >marker.json
# probe-rex-macos.sh:590, 592, 613, 614
probe api call -s "$sid" session.view >view.json
probe api call -s "$sid" com.superlogical.terminal.program_status "$(jq -cn --arg b "$bid" '{block_id:$b,args:{}}')"
probe api call -s "$sid" session.list_clients >members.json
probe api call -s "$sid" session.view >view-after.json
# probe-rex-macos.sh:624-629 (transfer_window then destroy)
probe api call -s "$second" session.transfer_window \
  "$(jq -cn --arg w "$window" --arg s "$sid" '{window_id:$w,to_session_id:$s}')" >transfer.json
probe api call -s "$second" session.destroy >closed.json
# probe-rex-macos.sh:634, 639-644, 660
probe api call -s "$sid" session.detach_block "$(jq -cn --arg b "$bid" '{block_id:$b}')" >unplaced.json
probe api call -s "$sid" session.move_block \
  "$(jq -cn --arg b "$bid" --arg a "$moved" '{block_id:$b,anchor_block_id:$a}')" >split.json
probe api call -s "$sid" session.float_block \
  "$(jq -cn --arg b "$bid" '{block_id:$b,bounds:[0.1,0.1,0.5,0.5]}')" >float.json
probe api call -s "$sid" session.detach_block "$(jq -cn --arg b "$moved" '{block_id:$b}')" >unplaced-anchor.json
# probe-rex-ssh.sh:434 (unchanged on this branch)
probe api call -s "$sid" session.destroy >destroyed.json
```

### `session.destroy` payload decision

The probes pass no explicit argument after `session.destroy`; the session is the
`-s` selection. Because `Control::call` has no envelope-level session selector
and every session-scoped call in this client carries `{"session_id": ...}` in
the payload, the end writer sends `{"session_id": SESSION_ID}`. This is recorded
as a known open risk: if the installed revision 31 schema turns out to take no
payload and select the session another way, `--mutations` will show it and the
payload is the one line to change (`crates/spaceport-rex-client/src/control/layout.rs`).

**Settled on 24 December 2026 (#1713).** The `--mutations` capture ran against Rex
1.0.1 (`fd6318a2`), and `session.destroy` takes `session_id` in the payload.
The payload was right, but the call also needs an attached client. See
[the reconciliation note](rex-p1-mutation-reconciliation.md#issue-1713--an-end-needs-an-attached-client).

### CLI confirmation precedent

`control/server/tabs.rs` (`close_in_window`) closes a tab at once from the
control socket "without the confirmation a click's close asks for first,
because the command names the tab and its reply reports the close it made".
`chat clear-queue` likewise hands the program its own command and answers what
was asked. `spaceport rex end` follows that precedent: the command names the
device and session and its reply is the in-flight receipt naming the recorded
operation. The sidebar row action has no typed target, so its End Workspace…
dialog always asks first, and cancelling asks Rex nothing.

## Unverified at payload level — do not guess

The probe fixtures never call these, so their bodies stay unknown until the
`--mutations` describe capture runs:

- `session.new_split`
- the window-create / new-tab method name `api list` advertises
- `session.create` fields for `cwd`, `command`, `args` and `env` (only `label`
  and `initial_windows` with the default shell are verified)
- `session.set_label` for a workspace
- `session.close_window`
- any `close_block` or equivalent
- interrupt / resume methods

## Deliberately not wired

These methods are proven enough to know their wire shape, but wiring them in
slice 1 would violate the contract or misname the action:

- `session.focus_block` — changes server focus; the contract forbids claiming or
  moving server focus. `route` keeps pane focus local.
- `client.set_label` as a workspace rename — it labels the client, not the
  workspace.
- `session.detach_block` as Close Pane — the process keeps running; detaching is
  not a close.

Every other tab, pane, split, move and rename command stays
`Route::Refused(Refusal::Unverified)`.

## Schema capture mode (not run here)

`docs/spaceport/tools/probe-rex-macos.sh --mutations` runs only read calls:

```sh
probe api list --json >mutations/api-list.json
for method in session.new_split session.set_label session.close_window session.destroy \
  session.transfer_window session.detach_block session.move_block session.float_block \
  session.focus_block client.set_label com.superlogical.terminal.program_status; do
  probe api describe "$method" --json >"mutations/$method.json" 2>"mutations/$method.err" || true
done
jq -r '.methods[].name | select(test("window") and (test("create") or test("new") or test("open")))' \
  mutations/api-list.json |
  while IFS= read -r method; do
    probe api describe "$method" --json >"mutations/$method.json" 2>"mutations/$method.err" || true
  done
```

It also describes every method `api list` names that matches `window` and
`create|new|open`, because the window-create method name is one of the unknowns
above.

**Not run in this change.** It needs a disposable Rex binary and macOS; the
worktree had no fixture server. Deferred to CI/owners.
