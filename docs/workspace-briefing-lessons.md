# What we learned from Workspace Briefing

*Desktop trial · 26 December 2026*

**The useful unit is a decision with a destination.** A returning engineer needs to know who needs an answer,
what happened, and which terminal to open. Even a good paragraph can leave the reader hunting for the right terminal.

In one synthetic exercise, the agent reported passing smoke checks and an untested updater.
It also asked, “Should I test the updater before release?”
Show the question first, with a shortcut to that agent. The smoke checks explain the choice.
A summary that says the checks passed can lose the entire reason to come back.

[Try the comparison and see the native capture](https://artifacts.folk-fujita.ts.net/p/spaceport-briefing-context/) · [Enable or disable the tab](briefing-rollout.md#desktop-workspace-tab)

## What changed our minds

| Trial | What we saw | What we kept |
| --- | --- | --- |
| Agent list | Four working agents could all look alike. Unread counts said nothing about the work. | Keep counts for orientation. Group the work by what needs attention. |
| Workspace tab | Device health and agent load already have a home in Devices overview. | Put Briefing before the numbered tabs in one workspace. Keep direct agent visits intact. |
| Chat excerpts | Every agent could report status while every excerpt was missing. | Treat a verified chat as one source. Support terminal-only sessions too. |
| Visible terminal text | A few lines exposed useful results alongside prompts, controls and old failures. | Read on request, limit each excerpt, show the source and allow cancellation. |
| Editorial summary | A shorter account made results easier to scan. The reader still had to find the source. | Give the model the writing job. Let Spaceport bind each request to its source. |

## Why a live agent had no excerpt

Herdr can report a pane, agent and status without a conversation. The first chat-based trial needed a verified,
attached transcript. Installing a reader alone could never guarantee that every terminal had one.

Two executables caused confusion. They do different jobs.

- **`sheprd-acp`** supports [structured chat](rich-chat.md). For existing CLI sessions, it runs where the agent runs.
  The Mac observer checks process identity and searches the default transcript directories.
  Custom profiles can make that lookup unreliable. Leave observation off for those profiles.
- **`briefing-model`** runs on the Mac displaying Spaceport. It calls Apple Intelligence once per confirmation.
  The terminal trial bundles this executable and leaves ACP off. A remote workspace needs its existing Herdr CLI.

The original [rollout plan](plans/2026-12-15-briefing.md) excludes terminal capture.
The Apple silicon debug trial deliberately tests a narrower exception after **Review context**.
Opening the tab alone reads no terminal text. Preview and production builds omit the experiment.
Keep the original rollout rule until the team decides whether visible reads belong in a release.

## What crosses each boundary

1. **Review context** prefers an attached, verified chat. Otherwise Spaceport can read up to 24 visible rows per agent,
   including background tabs in the workspace. For SSH, those rows travel back to the Mac before model consent.
   Spaceport skips scrolled panes and checks identity before and after the read. It never requests scrollback.
2. **The preview** holds up to eight tasks and 8 KiB. Each terminal excerpt keeps at most three lines and 480 bytes.
   The filters can miss a draft or a secret. Cancel if the preview contains anything unsuitable.
   Review again to refresh the screen sample.
3. **Summarize on this Mac** sends reviewed replies or terminal excerpts, with task titles when available,
   to a fresh local model session. Git details, unread counts, pane IDs, structured prompts and requests stay out
   of the model fields. Those details can still occur inside terminal text.
   With only named tasks, the model selects one title and status verbatim.
   Provider names and counts alone cannot start generation.
4. **The result** lasts for this review. Hide it or leave the tab to clear it.
   A changed binding invalidates the review. Spaceport keeps no summary history and has no cloud fallback.

The [editorial prompt](../crates/spaceport-gpui/BriefingModel.swift) asks for one paragraph of at most 50 words.
Lead with the most important failure, decision or change. Preserve uncertainty. Skip routine activity.
Never infer next steps or release readiness. The model can exceed the requested word count.

One run of the packaged model received three synthetic notes in this order.

- The reconnect fix passed all 18 tests.
- Fixed the tab order.
- The signing step failed. The build is blocked.

It returned the following paragraph.

> The signing step failed, and the build is blocked. The reconnect fix passed all 18 tests. The tab order was fixed.

It got the priority right. The paragraph still gives no way to reach the blocked session.

## How the trial chooses an action

| Section | Evidence | Limit |
| --- | --- | --- |
| **Needs you** | A pending chat question, a permission request or a reported waiting state | Waiting alone cannot tell us the exact question. |
| **Suggested next steps** | A reported failure or a phrase in a reviewed reply or terminal excerpt | A question on screen might be old. Treat it as a lead. |
| **Worth knowing** | The local model’s account of the reviewed notes | It can attribute a result to the wrong task. |
| **Can leave alone** | Working sessions in the reviewed sample without a request or detected check | Missing evidence can look quiet. This count cannot establish that everything is fine. |

Spaceport builds the [actions](../crates/spaceport-gpui/src/briefing/surface/workspace/actions.rs) before generation.
The result panel can still show them if generation fails and the reviewed input remains valid.
Only a successful run adds the editorial paragraph and quiet count.
**The next change worth testing is showing verified requests before generation.** A person should be able to answer
a waiting agent even when Apple Intelligence is unavailable or they decline to share an excerpt with it.

Two cases belong in every regression run.

- “Signing failed. Smoke checks passed.” keeps the signing check. “Build failed. Rerun passed.” clears it.
  The English phrase rules cannot reliably match every retry to the right failure.
- Select one agent and focus another agent’s action. Click or press Command-Enter.
  Both routes must open the focused action’s original pane. Replace that session and repeat.
  Refuse the stale shortcut. Never type, approve or mark reviewed as a side effect.

## Evidence and limits

The local Mac run passed 261 Briefing tests, including disposable Herdr reads.
A native GPUI run used a synthetic conversation and the real on-device model.
We also unpacked the app outside the build tree and ran its bundled model on four synthetic inputs.
The archive used ad hoc signing. Signature verification passed, but Gatekeeper rejected an earlier ad hoc download.
A portable bundle needs its own model executable. A distributable build still needs signing and notarization.

The [test commands](../AGENTS.md#workspace-briefing-checks) cover the separate components.
We have yet to qualify a full two-Mac SSH round trip, accessibility, or other platforms.
These trials establish behavior on the fixtures. They do not establish that people make better decisions.

For the next comparison, give each participant the same mix of a waiting agent, a recovered failure,
an unresolved failure and an unrelated success. Compare the workspace report alone with the action view.
Record time to the right pane, missed questions, false alarms and wrong targets.
Stop rollout on any wrong target or hidden request. Keep private terminal text out of the evidence.
