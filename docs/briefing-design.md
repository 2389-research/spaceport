# Spaceport Briefing design

[Program #698](https://github.com/2389-research/spaceport/issues/698) · [Native studies](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing/) · [Delivery plan](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-releases/)

**Briefing helps you decide what to do next. Terminal takes you straight to the agent’s existing interactive session.** These are different destinations. No part of Briefing is rendered inside the agent’s TUI.

## The visit

You return after lunch. Four agents are listed. Two need you. Mira has a release question, Sol has a survey, Ellis is working and Jules has finished. You can tell which two are waiting, see how recently Spaceport observed them, and open Ellis’s Pi session without first reading an update.

When enabled, Briefing is the usual entry for an agent visit. An explicit terminal destination still opens the terminal. Preserve the existing host, workspace and pane navigation. Do not create a second home screen or require users to select a mode each time.

1. Select a row to see what changed **Since last checked**. Show the latest observation and any missing interval. If there is no history, say so.
2. Show the original open request first when the source supplies it. Show evidence beneath it, with times. A count, status or model guess is not a question.
3. Offer only actions the selected session actually supports. Keep Terminal reachable from both the row and detail without an intermediate screen.
4. On return, restore the selection, reading position, unsent text and keyboard intent. Do not resend anything or advance the review marker.

## Layout and input

- **GPUI:** reuse the agent list and native selection, focus and navigation controls. Keep one selection owner. The prototype’s extra rail is exploratory; do not repeat the roster in a second permanent list. Keyboard users can move among agents, inspect detail and reach Terminal without triggering it by selecting a row. Don’t intercept the normal TUI’s keys.
- **iPhone and Android:** use the normal list and detail navigation. The Terminal button is a separate accessible target, not a swipe-only action. Back returns to the previous context. Avoid losing text when the keyboard opens or the host rotates.
- **iPad and Duo:** put the list beside the detail when space permits. Collapse to a single column without changing the target. Preserve a survey across width and keyboard changes. Use available space, not a device-name guess. Estimated Duo frames are not proof of a fold.
- **All clients:** state is readable without color or animation. Announce the agent, location and status once. Give the shortcut an agent-specific name. Test long and right-to-left names, large text, keyboard navigation and screen readers. Respect reduced motion and privacy covers.

[Desktop](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing/#Desktop/question) · [Mobile comparison](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing/#compare/list) · [Duo study](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing/#Duo/survey). These studies use synthetic data. The desktop app is standalone GPUI. Android captures are offscreen Views. The Apple studies use SwiftUI in simulators. None proves a live handoff or real message delivery.

## Desktop proposal · Workspace Briefing

[Try the workspace tab](https://artifacts.folk-fujita.ts.net/p/spaceport-workspace-briefing/) · [Prototype source](../design/workspace-briefing/) · [All briefings discussion](https://github.com/2389-research/spaceport/issues/1655)

This study explores a different desktop entry point. Each workspace gets an optional first tab for unanswered questions and recent changes. Overview still spans workspaces. Selecting an agent in the sidebar goes straight to its terminal. Briefing starts no process and leaves terminal numbers alone.

Choose **Compare** to see the native macOS roster beside the proposal. Open the preview build question, switch workspaces, then come back. Each workspace remembers its last tab. Marking an update reviewed leaves the question open.

The study uses sample reports and simulated terminals. It sends no replies and runs no model. The existing entry preference and mobile flows remain unchanged.

## What each state permits

| Observation | Show | Offer only when supported |
| --- | --- | --- |
| Open question | Original wording, fields, choices, limits and expiry | Edit, review, submit or defer |
| Waiting without a request | Waiting, location and last observation | Terminal; no inferred approval button |
| Working | Last known change and evidence | Steer the active turn; never silently queue or interrupt |
| Finished | Reported outcome and evidence | Mark reviewed or give a new task |
| Idle | Last activity, not a claim of success | Write a new instruction |
| Failed | Reported error and time, without speculative diagnosis | Inspect or redirect if allowed |
| Offline or partial | Last seen time and missing coverage | Inspect retained facts; disable stale delivery |
| No verified terminal | Explain why the shortcut is unavailable | Continue using a valid conversation independently |

Only report progress percentages supplied by a trusted source. Keep finished work distinct from failed work and from requests for input. Do not change Dock badge policy as a side effect. Derive live activity from daemon observations, never from a local record of user actions.

## Data and trust boundaries

**Separate the visit, the terminal and the conversation.** Two panes can observe the same provider session. A conversation can exist without a pane. A pane-only TUI may support no structured requests. A host title, display name, process name or current focus is not enough to join them.

- Identify the host and backend first. Scope a Herdr pane to the correct daemon boot and workspace. Resolve a Core terminal through its current store and stable terminal identity. Validate the selected conversation binding separately. A title change does not replace a session.
- Keep connection generation, projection revision, input authorization and request identity separate. Revalidate immediately before navigation or delivery. Reject expired, replaced and ambiguous targets. Never use whichever pane happens to be focused.
- Reading Briefing does not focus, resize, attach to or read other terminals. Deliberately opening Terminal uses the existing navigation path, which can change shared daemon focus. Check the result before accepting input. Do not promise that an explicit focus change is local to the phone.
- A lost acknowledgement means delivery is uncertain. Preserve the draft, report uncertainty and never retry automatically. Replacing the target while reviewing invalidates confirmation.

The first version keeps a bounded, in-memory record of permitted observations. Store provenance, sequence, observation time and coverage, not terminal cells. Bound by count and bytes. Eviction, restart or a discontinuity must not become “nothing happened.” Only **Mark reviewed** advances that session’s marker, up to the last event the user actually saw. New arrivals stay unread. Hide, Clear and Undo, if added, change only the local list. Never dismiss a real request with a list action.

## Delivery boundaries

**R1:** observed changes, truthful gaps, direct TUI navigation and return. Keep existing ways to answer available. Protect drafts on explicit leave or eviction. No automatic persistence of private terminal text. Turning Briefing off restores existing navigation without ending a session, losing unsent work or replaying a command.

**R2:** verified original questions, full surveys, steering, new tasks and search of retained history. A suggested reply is editable. Show the exact target, action and payload before confirmation. Selection alone never sends. Later is local; Decline and Cancel are distinct provider actions. Reject unsupported fields rather than submitting a partial form. Never send generated shell input. Mobile has no established native chat route at the reviewed baseline. If no authorized route exists, keep prompts in the TUI and explicitly defer mobile delivery.

**R3:** aggregate Live Activity counts and observation time only. Mark a known pause immediately. After unlock, refresh the waiting list rather than guessing a pane. Test Duo separately. On eligible devices, offer local generation only with consent, bounded evidence and a deterministic fallback. No cloud fallback. Never let a summary override a request or enable an action.

## What would make us stop

A wrong-target focus or send, lost draft, leaked private content, made-up outcome, hidden request or automatic replay blocks the affected feature. Compare time to a correct decision and unnecessary scrollback visits on the same synthetic journeys. Speed does not compensate for a wrong decision. Defer bulk clearing, arbitrary history ranges, remote push and any new service until separately scoped.
