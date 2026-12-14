# Answering an agent’s questions in chat

Today, Spaceport shows [past answers](../crates/spaceport-gpui/src/chat/view/entries/questions.rs).
You can [respond to permission requests](../crates/spaceport-gpui/src/chat/view/panels.rs), but you cannot
fill in a new questionnaire here. [Card controls](../crates/spaceport-gpui/src/chat/view/widgets.rs)
prepare prompts. Sending a prompt does not answer a particular request.

This is a proposal for [#567](https://github.com/2389-research/spaceport/issues/567), not a description of shipped controls.
The [question model](https://github.com/2389-research/spaceport/blob/e961cd17825df55e5ae42984f95709080644b024/crates/spaceport-chat-protocol/src/model/question.rs)
landed in [#606](https://github.com/2389-research/spaceport/pull/606). At `e961cd178`, the
[desktop client](https://github.com/2389-research/spaceport/blob/e961cd17825df55e5ae42984f95709080644b024/crates/spaceport-chat-core/src/link.rs#L348)
still sends `questions: false`. Only offer answers when the client and server agree on a supported question revision.

## What to use for each field

Show the agent, conversation and question number above the form. Keep the choice label as its accessible
name and put any explanation in `aria_description`. Let people read the explanation before choosing.

| Proposed field or action | What the person does | What #567 needs |
|---|---|---|
| `Select` | Tab to the group and use arrows to pick one option. | Use the [radio mark](../crates/spaceport-widgets/src/toggles.rs). Add group focus, selected state and position, for example “Fast, selected, 1 of 3”. |
| `MultiSelect` | Press Space to check or clear each option. | The checkbox mark alone has no action. Use the named row from [#618](https://github.com/2389-research/spaceport/issues/618) if available. Explain the limit when another check would exceed `max`. |
| `Text` | Type a short answer, such as a host name. | Use [SearchInput](../crates/spaceport-textfield/src/search_input.rs) without its frame and set its label. |
| `Editor` | Type notes. Enter inserts a line; Tab leaves the field. | [MultilineInput](../crates/spaceport-textfield/src/multiline_input.rs) needs a way to set its private label for screen readers. |
| Missing or invalid value | Read the reason beside the field, correct it and try again. | Focus the first error and announce it. Translate `AnswerError` through Fluent. The general message above the composer cannot identify a field by itself. |
| `Submit` | Send the entire form once. | Use the [shared button](../crates/spaceport-widgets/src/controls.rs). Do not submit while an input method is composing text or a reply is pending. |
| `Decline` | Explicitly say no. | Send `Answer::Decline` without draft text. |
| `Cancel` | Dismiss without answering. | Send `Answer::Cancel` without text. The server can also cancel when a turn ends. |
| `Unsupported` | Learn why the form is unavailable. | Never offer partial submission. Explain the refusal if the client receives a field it cannot display. |

Validate the whole `Answer::Submit` against the current `Question` before sending. Reject unknown choices,
duplicate fields and excess selections. Check both text fields against their byte limits and the overall
answer limit. Keep overlong text editable rather than silently cutting it off. At `e961cd178`,
`Question::validate` checks that required fields are present. An empty list or string can still be present.
For a question that requires a selection or text, reject those empty values too.

## Try two questions on one card

One request contains two fields: “Which checks should run?” (`lint`, `test`, at least one required)
and “Notes for the reviewer” (optional, several lines).

1. Type notes and press Submit with both boxes clear. Nothing is sent. Focus returns to the choices and the form says “Pick at least one check”.
2. Check `lint` and `test`. Submit once. The agent receives both choices and the notes together. A second click sends nothing. If another window answered first, show that the request has closed.
3. Repeat with a fresh request. Disconnect halfway through typing. Keep the notes visible, mark the card disconnected and disable all reply actions. Do not send anything on reconnect.
4. Restore editing only if the same session, server epoch (`Cursor.epoch`), question ID and fields return. If the request was replaced, discard the draft. Restart the server and reuse the number: the new card must still be blank.
5. On separate fresh requests, try Decline and Cancel. Confirm each sends only the chosen outcome. Neither is a default answer.

The chat pane owns drafts. Unlike a card keyed by entry and block, each draft belongs to the request
identified in step 4. Recheck that identity for every action, including a queued click after switching
chats. Follow the existing `Request::live` check and also confirm the question is still pending.
Only chat sends `Command::AnswerQuestion`. Shared controls never send replies or decide session status.

## What to borrow from GPUI Kit

[GPUI Kit’s questionnaire](https://github.com/longbridge/gpui-kit/tree/main/crates/base/src/questionnaire)
separates validation from the words shown for each error and handles keys while the form has focus.
Use those ideas, not its survey flow. Previous, Next and Skip do not express Decline or Cancel.
Keep both fields visible and send one result. No new dependency or second question model is needed.

## Evidence and handoff

Compared `gh pr diff 606 -R 2389-research/spaceport` with the linked sources and the GPUI Kit questionnaire
source. This was a source review, not a running form or a screen reader test. The [catalog](../crates/spaceport-widgets/README.md)
classification stays local. Before building visible controls, review an interactive mockup with the
[#563](https://github.com/2389-research/spaceport/issues/563) team. Include native captures and keyboard
and screen reader checks in #567. The gallery does not need to ship first.
