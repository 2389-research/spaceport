# Upstream catalog — 2026-12-10

What upstream Sheprd fixed since the fork point that no open issue covers
yet. Written 2026-12-09 against `upstream/main` =
`a80a3bbee4f56e322fc4298a9b55f41633f7f573` (PR #2111).

## What this covers, and what it does not

This picks up where the [2026-12-08 census](upstream-census-2026-12-08.md)
stopped: `83f6c7b64b4c41ab9a4d647d7269c236129d4b86` to `a80a3bbee4`, 320
commits. Everything older was catalogued already — the
[2026-11-30 triage](upstream-snatch-triage-2026-11-30.md), that census, and
the second and third sweeps that produced issues #452–#473 — so it is not
re-listed here. Nothing in this range was filed before this pass, except
where a row names an issue.

Catalogued is not filed. Older work is still open in bulk: the 2026-11-30
triage's WANT list runs to 95 rows, and the census found 434 in-scope fixes
in its own range. Issues #449–#473 hold the ones the sweeps picked — five
queues and twenty member issues. Re-ranking that remainder is a separate
pass; this document does not attempt it.

The range counts 69 bug-shaped commits whose paths map into this tree. A
path maps in when the file exists, or when its crate does, so a mapped path
is a port-cost proxy and not a scope verdict: 28 of the 69 touch a file that
actually exists here, and 41 touch only a crate we still have. Every row
below carries that check; every subject and sha is read from git.

| what | count |
| --- | --- |
| commits in range | 320 |
| merges | 109 |
| bug-shaped (`fix`/`perf`) | 129 |
| bug-shaped with a path in this tree | 69 |
| — of those, touching a file that still exists | 28 |
| features (`feat`) | 39 |
| features with a path in this tree | 24 |
| no path in this tree at all (60 fixes, 15 features) | 75 |
| skipped (not a fix) | 152 |

Verdicts used below: **already filed** means an open issue carries the same
root cause; **worth filing** means the defect is present here and the code
it fixes is code the fork keeps; **out of scope** names the decision or the
missing feature that excludes it; **not a port** is a merge commit or a
mobile-only recipe.


## Already filed (3)

An open issue already carries the same root cause; the row says which.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `4d0e4566c9ba` fix(chat): wake link writer on close so Windows pipes do not deadlock | **#462** — the same named-pipe deadlock on `close`, fixed by sending the writer an explicit close | `crates/spaceport-gpui/src/chat/link.rs` (absent) |
| `8cf6f9438a5d` fix(ssh): drain stderr before post-exit grace overflow in ssh -v -G | **#463**, and the file it fixes is the one #467 adds — `ssh -G`'s stderr is not drained through the post-exit grace, so a `-v` run can overflow the bounded tail | `crates/spaceport-client/src/ssh/mux/identity/stamp.rs` (absent)<br>`crates/spaceport-client/src/ssh/mux/identity/tests.rs` (absent) |
| `def4a8c1f5d4` fix(chat): wake writer thread on reader exit to release Windows pipe | **#462** — the chat link's writer thread stays blocked in `recv()` after the reader exits, holding a Windows named-pipe handle a peer then deadlocks writing to | `crates/spaceport-gpui/src/chat/tests/link.rs` |

## Worth filing (4)

The code each fixes is code the fork keeps, and the defect is present here.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `4150535e152a` fix(cli): drain child pipes concurrently while waiting in CLI tests | the CLI test waits on a child with both pipes piped and never drained, so a command that writes past the pipe buffer reads as a timeout | `crates/spaceport-gpui/tests/cli.rs` |
| `4c7448010f90` fix(chat): center pictures in chat on desktop, iOS and Android | an agent's pictures and their captions sit on the chat column's left edge instead of centered, while a person's stay right-aligned with their bubble | `crates/spaceport-gpui/src/chat/view/embeds.rs`<br>`crates/spaceport-gpui/src/chat/view/visuals.rs` |
| `c1424d8cab75` fix(chat): read three-backtick inline code as text in terminals and pushes | a bubble whose first line is inline code in three backticks is read as a code fence, and the rest of the reply is drawn as code | `crates/spaceport-acp/src/tui/lines.rs`<br>`crates/spaceport-acp/src/tui/lines/tests.rs` |
| `ecb8d90ad6a9` fix: focus and preselect the title when renaming spaces | when a pane another window closed takes its view with it, the tab's pane is focused without asking whether an open menu or dialog holds the keyboard, so focus leaves the dialog and its title has to be clicked before it can be edited. Upstream's deferred-wish half is already guarded here by `keyboard_free`; this is the orphaned-pane path left | `crates/spaceport-gpui/src/browser/groups_view.rs`<br>`crates/spaceport-gpui/src/core_terminals.rs`<br>`crates/spaceport-gpui/src/core_terminals/tests/focus.rs`<br>`crates/spaceport-gpui/src/menu/workspace.rs` |

## Out of scope — automations (3)

Removed by RM-AUTOMATION (D07, D34); D54 keeps the deletion real.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `2caac061edda` fix(automations): open the droplet drawer beside the icon in right-to-left | the automation drop drawer opens from the wrong edge in a right-to-left language and covers its own icon | `crates/spaceport-gpui/src/automations/droplets/drawer.rs` (absent)<br>`crates/spaceport-gpui/src/automations/tests/droplets.rs` (absent) |
| `33b7430b2896` fix(automations): show a compact droplet drawer only when an automation matches | any drag over the window opens a 276 px automation drop drawer, even when no automation matches the file | `crates/spaceport-gpui/src/sidebar/activity.rs` |
| `e8efeb346649` fix(automations): keep droplet drawer titles readable | the drawer's target badge repeats the dragged name and squeezes row titles to a few letters | `crates/spaceport-gpui/src/automations/droplets/drawer.rs` (absent)<br>`crates/spaceport-gpui/src/automations/tests/droplets.rs` (absent) |

## Out of scope — orchestrator and dispatch (4)

Removed by RM-DISPATCH (D13, D27, D31).

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `247498998ee8` fix(orchestrator): stop saying extra instructions are appended verbatim | the dispatch dialog's placeholder still says extra instructions are appended verbatim | `crates/spaceport-gpui/locales/en-US/orchestrator.ftl` (absent)<br>`crates/spaceport-gpui/locales/ko/orchestrator.ftl` (absent) |
| `514127833891` fix(orchestrator): fix PR agent dispatch failures and add text shortcuts | PR agent dispatch fails when a repository's stored Herdr 1 parent workspace is gone | `crates/spaceport-gpui/locales/en-US/orchestrator.ftl` (absent)<br>`crates/spaceport-gpui/locales/ko/orchestrator.ftl` (absent) |
| `74f2ff5a5567` fix(orchestrator): process every drained action notice in poll | `poll` pops one drained action notice and discards the rest, leaving dispatches stuck when several finish together | `crates/spaceport-gpui/src/orchestrator/view.rs` (absent)<br>`crates/spaceport-gpui/src/orchestrator/view/dispatch/tests.rs` (absent) |
| `8ee2823e1962` fix(orchestrator): keep retry branches, dispatch spinner, and picker scroll | a dispatch retry reuses a taken branch, and the dispatch spinner and shortcut picker scroll are lost | `crates/spaceport-gpui/src/orchestrator/host.rs` (absent)<br>`crates/spaceport-gpui/src/orchestrator/view.rs` (absent) |

## Out of scope — GitHub and Greptile (9)

Removed by RM-GITHUB (D31); Greptile was a chat-rail mod and a PR-review feed, and neither is in this tree.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `15db9840e1a7` fix(greptile): keep finding text from forging fix-prompt markers | Greptile finding text can close the untrusted block and forge fix-prompt markers | `crates/spaceport-gpui/src/greptile.rs` (absent)<br>`crates/spaceport-gpui/src/greptile/tests.rs` (absent) |
| `602b3ef11620` fix: let hosts report pull request heads, bases, and sizes | a host's pull request report carries no head commit, base branch or size, so merged-checkout cleanup and PR cards show nothing | `crates/spaceport-gpui/src/sidebar/workspaces.rs`<br>`crates/spaceport-gpui/src/titlebar.rs` |
| `690dfb60f539` fix: refill a host's evicted pull requests at most once per report | a host's evicted pull requests are refilled more than once per report | `crates/spaceport-gpui/src/endpoint.rs` |
| `80f242d63e1b` fix(greptile): log sheprd-greptile events | `sheprd_greptile` is missing from the log-target list its own test enforces; the crate is not linked here, so the list has nothing to miss | `crates/spaceport-gpui/src/log_targets.rs` |
| `bec1cbbfcdcd` fix: keep SSH hosts' reported pull requests complete and their sign-in safe | a host's report omits workspaces whose lookup found nothing, reported badges do not survive a signed-out cleanup, and sign-in codes arrive late | `crates/spaceport-gpui/src/menu/state.rs`<br>`crates/spaceport-gpui/src/sidebar/tag_groups.rs` |
| `e0fa81c87422` fix(greptile): keep sign-outs, other windows, and the review target in sync | Greptile sign-out races a token renewal, and other windows keep a stale sign-in and review target | `crates/spaceport-gpui/src/chat/view/rail/greptile.rs` (absent)<br>`crates/spaceport-gpui/src/greptile.rs` (absent) |
| `e7acae6f3606` fix(greptile): request the permissions Greptile sign-in needs | Greptile's OAuth asks for no scope, so every tool call fails with `Insufficient scope` | `crates/spaceport-gpui/locales/en-US/greptile.ftl` (absent)<br>`crates/spaceport-gpui/src/chat/view/rail/greptile.rs` (absent) |
| `f20cca811439` fix(greptile): stop a request whose sign-in was replaced mid-renewal | a token renewal that finds another account saved sends the new token with the old server's settings | `crates/spaceport-gpui/src/greptile.rs` (absent) |
| `fda1ef7dfee2` fix(greptile): scope the rail to the chat's PR and drop stale results | the Greptile rail uses the Git menu's pull requests, not the chat's own, and keeps results from before a sign-out | `crates/spaceport-gpui/src/control/client/hosts.rs`<br>`crates/spaceport-gpui/src/settings_window.rs` |

## Out of scope — provider settings (1)

The provider registry and its settings tabs went with D73, and sign-in with RM-PROVIDERS (D12, D27).

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `49877846a62f` fix(settings): make provider tabs and status badges readable | provider tabs grow a blank line to 58 px and status badges draw text in its own colour on a wash of it, unreadable on Gruvbox | `crates/spaceport-gpui/src/settings_window/providers.rs` (absent)<br>`crates/spaceport-gpui/src/settings_window/tests/providers.rs` (absent) |

## Out of scope — embedded browser (2)

Removed by RM-BROWSER (D05); D72 keeps links read-only.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `82067855a137` fix(browser): keep a reloaded host page's budget from requests made before it | a reloaded host page's request budget is spent by requests the previous load left queued | `crates/spaceport-gpui/src/browser/host_file.rs` (absent)<br>`crates/spaceport-gpui/src/browser/host_file/tests.rs` (absent) |
| `90e10675152a` fix(browser): harden host page reads and keep requests when a viewer is gone | a host file is read through the handle the script opened after an inode check, and a closed viewer no longer swallows the request | `crates/spaceport-gpui/src/browser/host_file.rs` (absent)<br>`crates/spaceport-gpui/src/browser/host_file/tests.rs` (absent) |

## Out of scope — local VMs (2)

This fork keeps terminals, not a VM manager; no counterpart file survives.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `0abf85b84a9f` fix: preserve default disk when attaching ISO to empty Custom QEMU drives | attaching an ISO to a Custom QEMU machine with an empty drives list drops the implicit primary disk | `crates/spaceport-gpui/src/machine.rs` (absent)<br>`crates/spaceport-gpui/src/machine/backend/kvm/custom.rs` (absent) |
| `12a2e219cce2` fix: fix Linux VM open in Moonframe, RFB display stall, and Custom QEMU ISO UX | a Linux VM opens in the wrong window kind, the KVM RFB display stalls at startup, and the Custom QEMU ISO flow misbehaves | `crates/spaceport-gpui/locales/en-US/machine.ftl` (absent)<br>`crates/spaceport-gpui/locales/en-US/settings-machines.ftl` (absent) |

## Out of scope — phone display streaming (6)

Removed with phone remote control by RM-PHONE (D20, D57).

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `04d14994e8b5` fix(display): fix macOS capture, auto-switch cleanup, timeout, and ETags | macOS host frames are captured through a world-readable temp path, an auto-switched stream is never unsubscribed, and leases and ETags go stale | `crates/spaceport-acp/src/display/host.rs` (absent)<br>`crates/spaceport-acp/src/display/mod.rs` (absent) |
| `4804d00c7265` fix(display): satisfy clippy lints in ADB device and screencap helpers | clippy lints in the ADB device and screencap helpers | `crates/spaceport-acp/src/display/adb.rs` (absent) |
| `83712119ce40` fix(display): keep display bindings for resting and background panes | opening more chats drops the mobile display cards of still-running background chats | `crates/spaceport-gpui/src/chat/chats.rs` |
| `853ed1f711dc` fix(display): prioritize bound displays on mobile and scale portrait Eco frames | bound displays are not prioritized on mobile and portrait Eco frames are not scaled | `crates/spaceport-gpui/src/display/live.rs` (absent)<br>`crates/spaceport-gpui/src/display/tests.rs` (absent) |
| `c8a8e9c7d751` fix(display): harden routing, bounds, teardown, lease renewal, and mobile sync | display capture reads stdout unbounded with no deadline, and capture tools outlive a closed viewer | `crates/spaceport-acp/src/display/scrcpy.rs` (absent)<br>`crates/spaceport-gpui/src/chat/view/display.rs` (absent) |
| `e2eb2aa5a0c9` fix(display): gate non-macOS stream imports and cloud stop parameter | non-macOS stream imports and a cloud stop parameter break a build without the feature | `crates/spaceport-gpui/src/display/discovery.rs` (absent)<br>`crates/spaceport-gpui/src/machine/stream.rs` (absent) |

## Out of scope — Moonframe and mods (5)

Removed by RM-MODS (D34).

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `34e3f6b16c23` fix(moonframe): check section == true and block shadowing bundled mods | `main.luau` tests `section ~= nil`, so normal windows take the modern sidebar, and a user mod can shadow a bundled one | `crates/spaceport-gpui/moonframe/app/main.luau` (absent)<br>`crates/spaceport-gpui/src/luau_window/layouts.rs` (absent) |
| `5337c78941e3` perf(moonframe): virtualize 3-pane and widescreen scroll lists | the 3-pane and widescreen scroll lists render every row instead of virtualizing | `crates/spaceport-gpui/moonframe/app/mods/fleet_table/main.luau` (absent)<br>`crates/spaceport-gpui/moonframe/app/mods/host_dock/main.luau` (absent) |
| `761912d33a0c` fix(moonframe): polish Cmd-drag, card hierarchy, and Greptile findings | Cmd-drag move cues, card hierarchy and the ten layout mods' row content | `crates/spaceport-gpui/moonframe/app/components/spaceport-layout-switcher.luau` (absent)<br>`crates/spaceport-gpui/moonframe/app/components/spaceport-meta-row.luau` (absent) |
| `7bd646190011` fix: reclaim host focus when an open dialog loses focus to the Moonframe window | moving focus from an open dialog to the Moonframe host window does not reclaim it, so typing goes nowhere | `crates/spaceport-gpui/src/embed.rs` (absent)<br>`crates/spaceport-gpui/src/embed/tests.rs` (absent) |
| `cc992ce67268` fix(moonframe): place menu_bar region first in shell root column | the `menu_bar` region is placed after the shell root column instead of first | `crates/spaceport-gpui/moonframe/app/main.luau` (absent) |

## Out of scope — fleet checkpoints (2)

The fleet merge and checkpoint engine is not in this tree; nothing to land in.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `0bfce175439e` fix(fleet): converge concurrent checkpoints and verify adopted state | concurrent fleet checkpoints do not converge, and adoption does not verify the proofs it adopts | `crates/spaceport-gpui/src/fleet/bluetooth.rs` (absent)<br>`crates/spaceport-gpui/src/fleet/flows.rs` (absent) |
| `c506f1853e6a` fix(fleet): preserve ops, removals, and joins across checkpoints | checkpoint adoption can drop verified ops, and unacknowledged removals and admissions are pruned away | `crates/spaceport-gpui/src/fleet/flows.rs` (absent)<br>`crates/spaceport-gpui/src/fleet/tests.rs` (absent) |

## Out of scope — usage and traces (1)

D73 deleted the usage views, and the trace index with them.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `6b3e92fb7a1f` fix: upgrade old trace indexes and keep usage reads current and comparable | a schema-1 usage index migration fails on a missing table, a failed read retries every tick, and the heaviest-session ranking is wrong | `crates/spaceport-gpui/src/usage/activity.rs` (absent) |

## Out of scope — the welcome tour (9)

D37 keeps guided onboarding as explanation and manual setup, not upstream's spotlight tour, which is not in this tree.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `2db9c44aad78` fix(onboarding): stop redrawing when Show me has nothing to light | a spotlight with nothing to light still asks for a frame, and Show me stays offered for a part that is not drawn | `crates/spaceport-gpui/src/tour/render.rs` (absent)<br>`crates/spaceport-gpui/src/tour/tests/window.rs` (absent) |
| `46aed8cbec4f` fix(onboarding): build on Linux, where no browser page needs the tour's cover | the tour's render does not build on Linux, where no browser page needs its cover | `crates/spaceport-gpui/src/tour/render.rs` (absent) |
| `5450342a773c` fix(onboarding): never cover an agent's prompt card with the tour | the tour covers an agent's prompt card, such as a secret or one-time code | `crates/spaceport-gpui/src/control/server/app.rs`<br>`docs/cli.md` |
| `5ff82062c4d6` fix(onboarding): keep the spotlight bubble inside the window at any text size | the spotlight bubble grows past the window with large interface text | `crates/spaceport-gpui/src/tour.rs` (absent)<br>`crates/spaceport-gpui/src/tour/render.rs` (absent) |
| `739b82efe546` fix(onboarding): keep the tour over browser pages and readable at any text size | on Windows a native browser page draws above the tour, and the deck does not grow with the interface text | `crates/spaceport-gpui/src/browser/view_tests.rs`<br>`crates/spaceport-gpui/src/window/render.rs`<br>`crates/spaceport-gpui/src/window/tab_strip.rs` |
| `eb2f0e1f119f` fix(onboarding): build the native tour test on Linux | the native tour test does not build with the integration-test feature | `crates/spaceport-gpui/src/tour/render.rs` (absent) |
| `eb9b0a6ddc3e` fix(onboarding): compile tour_drawn on Linux builds for embedded browser pages | `tour_drawn` does not compile on Linux builds that include browser pages | `crates/spaceport-gpui/src/tour/render.rs` (absent) |
| `fd49bc9b2643` fix(onboarding): open each tour chapter at the top of its words | a new chapter opens scrolled past its own title when the last one was read partway down | `crates/spaceport-gpui/src/tour.rs` (absent)<br>`crates/spaceport-gpui/src/tour/render.rs` (absent) |
| `fdbe0994d582` fix(onboarding): give the keyboard back to the pane in front as the tour closes | closing the tour gives the keyboard to nothing, so typing goes nowhere until a click | `crates/spaceport-gpui/src/tour.rs` (absent)<br>`crates/spaceport-gpui/src/tour/render.rs` (absent) |

## Out of scope — chat features not ported (11)

The chat feature these fix was added upstream after the fork point and is not in this tree.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `0db01edb7838` fix(chat): stop reading Details CI once Details no longer shows it | Details keeps reading CI after Details stops showing it | `crates/spaceport-gpui/src/chat/main_ci.rs` (absent)<br>`crates/spaceport-gpui/src/chat/main_ci/tests.rs` (absent) |
| `2409321c5659` fix(sidebar): refresh cached sidebar when chat monitors change | a chat's running-monitor count changes without refreshing the cached sidebar | `crates/spaceport-gpui/src/chat/tests/running.rs`<br>`crates/spaceport-gpui/src/chat/window.rs` |
| `497c4ccfb64a` fix(chat): make default-branch CI verdicts and reads trustworthy | an incomplete or pending required check reads as passed, and a run with running checks is refreshed too slowly | `crates/spaceport-gpui/src/chat/view/rail.rs` |
| `49d35e6e9dbd` fix(chat): play message effects written on one line | an effect written as `:::slam loud text :::` on one line plays as text, because five readers each kept their own copy of the directive rules | `crates/spaceport-acp/src/tui/lines.rs`<br>`crates/spaceport-acp/src/tui/lines/tests.rs`<br>`crates/spaceport-chat-protocol/src/lib.rs`<br>`crates/spaceport-chat-protocol/src/tests.rs`<br>+3 more in this commit |
| `4d240f97d039` fix(chat): end a bubble whose text opens a code fence on its first line | a bubble whose text opens a fence on its first line is not ended at its `:::` | `crates/spaceport-acp/src/tui/lines.rs`<br>`crates/spaceport-acp/src/tui/lines/tests.rs` |
| `53e3f26ee7df` fix(chat): keep existing rail section ids stable beside CI on main | existing rail section ids change when CI is the only content, so folds reset | `crates/spaceport-gpui/src/chat/rail_folds.rs` (absent) |
| `813a6b378dcf` fix(chat): flush deferred shortcut uses on disconnect and pane reset | deferred text-shortcut use counts are dropped on disconnect and after a pane reset | `crates/spaceport-gpui/src/chat/chats.rs`<br>`crates/spaceport-gpui/src/chat/view/settings.rs`<br>`crates/spaceport-gpui/src/chat/window.rs` |
| `9663f0b61ae2` fix(acp): keep recent chat starts from guests and continued chats | a guest's first prompt carries the person's other chats, and a chat's start is recorded more than once | `crates/spaceport-acp/src/session.rs`<br>`docs/cli.md` |
| `b549c6897018` fix(chat): tell agents to put effect fences on lines of their own | the agent note read `:::slam loud` as one opening and never said each effect fence needs its own line | `crates/spaceport-acp/prompts/desktop.md` (absent)<br>`crates/spaceport-acp/prompts/phone-app.md` (absent) |
| `bcb8371ca0f9` fix(chat): harden mux prewarm, transcript cache bounds, and loading focus | mux prewarm respawns in a loop when a remote host greets and exits, and the transcript cache can save an entry that will not decode | `crates/spaceport-gpui/src/chat/chats.rs` |
| `f6479d43a2a6` fix(chat): run agent slash commands such as OpenCode's /review | a prompt with a context note ahead of it no longer reaches OpenCode as a slash command | `crates/spaceport-acp/src/session/commands.rs` |

## Out of scope — worktree rail panels (1)

Worktree-scoped panels and the automation status beside them are not in this tree.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `350b447243fb` fix(chat): address review findings and localize security-check sample | worktree rail panel bytes are not counted in the compaction budget, the panel set is not reloaded across a harness switch, and the eight-panel limit races | `crates/spaceport-gpui/src/chat/view/rail.rs` |

## Out of scope — the code the patch edits is not here (3)

The file or function these fix was never carried into this fork, so there is nothing to patch.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `2e19f9f79850` fix(chat): drop unit let binding in Linux clipboard write | a clippy `let_unit_value` in the Linux clipboard write | `crates/spaceport-gpui/src/window/clipboard/write.rs` (absent) |
| `cb5632b814b5` fix(chat): preserve permissions on file downloads and gate Linux dead code | `copy_file_safely` persists a download without the source's permissions, losing an executable bit; neither it nor `EncodedImage::to_gpui_image` is in this tree | `crates/spaceport-gpui/src/chat/visual.rs`<br>`crates/spaceport-gpui/src/window/file_links.rs`<br>`crates/spaceport-gpui/src/window/file_links/tests.rs` |
| `fb07080d75a2` fix(chat): guard hard-link downloads and order Linux clipboard copies | downloading an attachment onto a hard link or symlink alias truncates the source file, and Linux clipboard writes are unordered; this tree has no attachment save and no clipboard `write` module to patch | `crates/spaceport-gpui/src/chat/reader.rs`<br>`crates/spaceport-gpui/src/chat/view/copy.rs`<br>`crates/spaceport-gpui/src/chat/visual.rs`<br>`crates/spaceport-gpui/src/dialog_input.rs`<br>+7 more in this commit |

## Not a port (3)

A merge-and-CI commit with no single root cause, or a mobile-only recipe.

| upstream | what it fixes | Spaceport path it would touch |
| --- | --- | --- |
| `41f2b2632df6` fix(ci): localize merge-hosts toggle and align sidebar_drafts fixture | a merge-and-CI commit: localizes the merge-hosts toggle and realigns a sidebar-drafts fixture | `crates/spaceport-control-protocol/src/protocol/hosts.rs`<br>`crates/spaceport-control-protocol/src/protocol/hosts/tests.rs`<br>`crates/spaceport-gpui/README.md`<br>`crates/spaceport-gpui/src/actions.rs`<br>+13 more in this commit |
| `4e06bca103c5` fix(android): resolve relative debug key paths like Gradle in android-debug-key | `just android-debug-key` does not resolve a relative key path the way Gradle does | `justfile` |
| `70ca9128f8e9` fix(ci): merge origin/main, populate WorkspaceRow progress, and sort fields | a merge-and-CI commit over 144 paths: populates `WorkspaceRow` progress and sorts fields | `crates/spaceport-client/src/lib.rs`<br>`crates/spaceport-client/src/limits.rs`<br>`crates/spaceport-client/src/session.rs`<br>`crates/spaceport-control-protocol/src/protocol.rs`<br>+49 more in this commit |

## Commits with no counterpart at all (75)

These touch nothing in this tree — no file, no crate, not even a crate root. They are counted by top-level area so the tail is accounted for, not triaged:

| area | fixes | features |
| --- | ---: | ---: |
| `android` | 41 | 13 |
| `ios` | 29 | 4 |
| `crates` | 13 | 2 |
| `docs` | 6 | 3 |
| `scripts` | 2 | 1 |
| `design` | 1 | 0 |

A commit that touches both `android/` and `ios/` counts in each row. The mobile apps are 41 of the fixes and 13 of the features; `crates/sheprd-remote-control`, `crates/sheprd-fleet-ffi`, `crates/sheprd-relay`, `crates/sheprd-orchestrator` and `crates/sheprd-updater` are crates this fork does not build. AGENTS.md keeps the mobile builds out of the desktop pipeline, and D54 keeps the deletion real.

## Features worth a look (4 of 24)

No feature here is a fix, so none is a filing; these are the four closest to code the fork keeps, and why each still does not land:

| upstream | what it adds | why it does not land here |
| --- | --- | --- |
| `3b7dd4aa6a34` feat(acp): tell new chats which chats you started lately | new chats are told which chats you started lately | the context note it lives in is upstream's `sheprd-acp/src/context`, which this tree does not have |
| `34b737b491db` feat(chat): stage multiple text shortcuts with Cmd/Ctrl-click | chat text shortcuts can be staged with Cmd/Ctrl-click | this tree has keyboard shortcut editing but no chat text-shortcut snippets at all |
| `719fe7af75e3` feat(chat): show image captions and add asset copy and download | pictures get captions, and assets can be copied and downloaded | the save path is what `cb5632b814` and `fb07080d75` harden; this tree draws pictures and has no asset save |
| `0aefa11a5fc6` feat(sidebar): show running monitors on worktree rows | running monitors are shown on worktree rows | worktree rows and chat monitors are both gone from this tree |

The other 20 are mobile, Moonframe layouts, the browser, display streaming, Greptile, the welcome tour, worktree-scoped rail panels, usage and cost views, or CI in the chat rail — each excluded by the same reason its fixes are above.

## The five most valuable unfiled fixes

Four are verified present in this tree and unfiled. The fifth is the fence seam the first row opens, and is fenced as conditional.

1. `c1424d8cab7587` a reply that opens with inline code in three backticks is drawn as code to the end of the bubble. `Fence::open` in `crates/spaceport-acp/src/tui/lines.rs` accepts a backtick in the info string, which CommonMark forbids, and the opening line then never closes. The bug eats the rest of an agent's answer, which makes it the largest user-visible loss in the range.
2. `ecb8d90ad6a964` closing a pane in another window pulls the keyboard out of an open menu or dialog, so a rename dialog's title has to be clicked before it can be edited. Narrow, but it is a lost keystroke, and the guard it needs already exists: `keyboard_free` in `crates/spaceport-gpui/src/core_terminals.rs`.
3. `4150535e152a29` the CLI test waits on a child whose stdout and stderr are piped and never read, so a command that writes past the pipe buffer reads as a timeout. A wrong red on a `just test` run is expensive to diagnose; the fix is local to `crates/spaceport-gpui/tests/cli.rs`.
4. `4c7448010f9062` agent pictures and their captions sit on the chat column's left edge instead of centered, which every reply with a picture shows. `crates/spaceport-gpui/src/chat/view/visuals.rs`.
5. Conditional: `4d240f97d039`, the fence half of the effect-bubble fix. It only matters once this fork has `:::` effects, which it does not; take it with row 1 if the fence parser is touched anyway.

## Method and limits

`git log` and `git diff-tree` over `83f6c7b64b4c41ab9a4d647d7269c236129d4b86..upstream/main`, classified exactly as `scripts/upstream-census.py` classifies (`just upstream-census`, blob-free). Every sha and subject is git's; every path was checked with a stat against this checkout; every one-line description was read from the commit body, and the four worth-filing rows were also checked against the code they name.

Nothing here was built or run. The four filings are code reads, not reproductions, so a filing should carry its own failing test. The `upstream-census-state.json` file still points at `83f6c7b64b`; advancing it is a separate, deliberate step.
