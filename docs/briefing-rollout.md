# Briefing rollout: entry, fallback and evidence

[Decision #732](https://github.com/2389-research/spaceport/issues/732) · [Design](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-design/) · [Implementation plan](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-implementation/)

**Keep current navigation by default during rollout.** A person can opt into
Briefing as the usual way to visit an agent. Terminal always means the normal
interactive TUI in the selected live pane. The client issues below implement
this preference. This decision does not authorize a transport or release.

## One choice per installation

Use the client's existing preference store. `existing` and `briefing` below
name behaviors, not prescribed storage keys. No per-host mode or daemon state.

| Client | Implementation and restart check |
| --- | --- |
| GPUI [#823](https://github.com/2389-research/spaceport/issues/823) | Use the existing targeted config edit and configuration command. Check window restoration and explicit terminal destinations. |
| SwiftUI [#824](https://github.com/2389-research/spaceport/issues/824) | Use local preferences. Verify Home and foreground on iPhone and iPad. |
| Android Views [#826](https://github.com/2389-research/spaceport/issues/826) | Use local preferences. Recreate the activity and verify Back protects unsent text. |

Changing the preference affects the **next choice**. It must not move the
current view, focus or resize a terminal, close a session, reconnect, send or
replay input. Preserve unsent text and selection for their original target.
Restart with each value, a missing setting and an invalid value. Missing is
normal. On an invalid or unreadable value, use existing navigation and the
client's normal settings diagnostics. Do not rewrite unrelated settings.

## Desktop workspace tab

[What we learned from the desktop trial](workspace-briefing-lessons.md) covers the evidence, tradeoffs and open questions.

Run `spaceport config set agent_entry workspace` to pin Briefing before the numbered tabs in Herdr 1 workspaces.
Selecting an agent still opens its own terminal. Use `spaceport config set agent_entry existing` to hide the tab.
The separate `briefing` choice keeps the agent visit described below.

Open the tab to see reported tasks, pending decisions and unread changes in this workspace.
Select a task to read the observed changes. Use Terminal to visit its existing pane.
Mark reviewed advances only the selected record. A waiting agent stays visible until its status changes.

[Compare the desktop designs](https://artifacts.folk-fujita.ts.net/p/spaceport-workspace-briefing/).
The native tab uses observed metadata. It never sends a reply.

### On-device workspace summary

In a local Apple silicon debug build, open Briefing and choose **Review context**.
Build with the macOS 26 SDK or newer. The model requires macOS 26 or later and Apple Intelligence.
[Compare the preview and result](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-context/).

Check the text before selecting **Summarize on this Mac**. Each confirmation permits one local run.
The preview includes up to eight tasks and 8 KiB of text from this workspace.
It shows task titles, reported state, available progress, unread changes and Git branch information.

**Review context** reads up to 24 visible rows per agent, including background tabs in this workspace.
Spaceport uses the existing Herdr 1 command on the local or SSH host.
It skips panes scrolled away from the bottom and never asks for scrollback.
The preview labels each terminal excerpt with its tab and pane.
Each excerpt keeps up to three lines and 480 bytes. Terminal text may include commands, drafts or private details.
Check the preview before you continue. Choose **Cancel** to discard it. Review again for fresh output.

Terminal excerpts work with ACP off. A verified, attached chat takes precedence when available.
That preview can include the latest submitted prompt, its latest reply, two questions and the first permission title.
Spaceport opens no chats for Briefing. The optional [chat reader](rich-chat.md) only applies to chat transcripts.

After summarizing, use **Needs you** to open a waiting agent, a pending question or a permission request.
**Suggested next steps** flags reported failures and likely blockers or questions in reviewed text.
Spaceport checks a few English phrases. It may miss an issue or flag an old failure.
Choose **Open Tab** or press Command-Enter on a focused action to visit its original pane.
Spaceport checks the session again. It never types, approves a request or marks a task reviewed on your behalf.

**Worth knowing** shows a short paragraph from Apple Intelligence based on reviewed terminal excerpts or replies and their task titles.
It leads with a blocker, decision or change and connects related results.
Spaceport keeps pane labels, prompts, Git details and unread counts out of the model input.
**Can leave alone** counts working sessions in this review with no reported request or suggested check.
Generated prose can misattribute results. Check the source before acting on a claim.

When only named tasks are available, Apple Intelligence selects a reviewed task and status verbatim.
Agent names and counts alone do not start a summary.
**Since last checked** stays factual. Summarizing never marks anything reviewed.

Offline, incomplete, empty or unknown reports offer no generation.
If generation fails, the report remains available. There is no cloud fallback.
Cancel stops a run. Hide, leaving the tab or a change to the reviewed context clears the result.
Spaceport stores no generated history.

On Apple silicon, `just bundle debug` uses jq to find this build's Swift helper.
The app runs the helper inside its bundle, even after moving the app to another Mac.
An unbundled Cargo build uses its own build directory. Preview and production builds omit the study.

## Resolve a visit

1. **Check the destination first.** Reject a stale host, boot, generation,
   ambiguous selection or replaced pane. Say what changed and require a fresh
   choice. Never substitute the current pane. A verified conversation may have
   no terminal; explain why its shortcut is unavailable.
2. **Honor explicit Terminal.** Revalidate the live pane independently of the
   conversation. If an agent restarted in that exact pane, Terminal can still
   open it, but no old request, draft or answer follows the new conversation.
   Only deliberate terminal navigation may change shared daemon focus.
3. **Otherwise choose the entry.** Off, unavailable build or ordinary non-agent
   pane: use existing navigation, with no dead Briefing controls. On: open the
   selected agent's detail without touching the terminal. If observations are
   missing or partial, show the gap and last observation if known. A missing
   observation is neither proof of a missing pane nor authorization to open one.
4. **Gate actions separately.** Disabling steering must leave reading intact.
   An entry preference never authorizes answers, approvals, steering, search
   or new tasks. [Mobile decision #720](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-mobile-transport/)
   is reopened (operator, 2026-12-22; [#1658](https://github.com/2389-research/spaceport/issues/1658))
   to decide the mobile conversation route; until a route exists, native
   conversation operations stay unavailable — use the existing TUI.

## Evidence for the six native runs (#770–775)

Use `spaceport.vibes-evidence/1` in a separate Briefing report. Pass these cases
explicitly to `scripts/vibes_evidence.py` from the repository root:

```sh
python3 scripts/vibes_evidence.py --evidence "$REPORT" \
  --case entry-off --case entry-on --case collision-same-name-other-host \
  --case missing-history --case long-right-to-left-name \
  --case offline --case replaced-pane --case generation-restart
```

Use the collision, missing-history, replaced-pane and generation-restart
journeys from #722 and the offline and long Arabic name cases from #638.
Record all eight cases on each platform, including missing runs. Pin the report to
one full build revision; never combine native results from different builds.

- `verified` and `failed` require matching `build_revision`, `device`, `os`,
  `input` and an HTTPS `capture` page. Name the keyboard, screen reader and
  text size. Show the same disposable data before and after, beside the reviewed
  design. A reviewer must inspect the linked evidence; a valid URL is not proof.
- `blocked`, `not-run` and `source-only` are not passes. Explain the gap in
  `note`. Do not promote simulator studies or headless checks to device proof.

Synthetic record fragment, not a complete report or an observed result:

```json
{"case":"entry-on","platform":"desktop-macos","outcome":"not-run","note":"Example only: no native run."}
```

## Pass criteria and rollback

- With AI off, visit an agent, use its existing TUI and return. Verify the
  selection, anchor and draft. Test keyboard and screen reader navigation at
  default and large text sizes. Read long right-to-left names in logical order.
  On both list and detail, each Terminal shortcut identifies its agent and, for
  duplicate names, its host. Do not rely on color or motion alone.
- Repeat offline, with a coverage gap and with a replaced target. Record the
  actual announcement, refusal and recovery. No focus or input to a substitute.
- Switch back to `existing` with a draft. Verify no immediate side effects and
  terminal-first behavior on the next visit. Wrong-target action, draft loss,
  fabricated outcome or hidden request blocks that target's rollout.
- After macOS and iPhone qualify, #827 compares both entry paths before #776.
  Record time to a correct decision, unnecessary scrollback visits, missed
  requests and wrong targets on matched synthetic tasks. For #821 repeat the
  deterministic comparison on the new build alongside generation. Keep the
  original baseline separate; never relabel old evidence as a new build.
