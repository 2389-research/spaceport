# Answering an agent’s questions in chat

A question form sends one reply to a specific request. A [chat card](../crates/spaceport-gpui/src/chat/view/widgets.rs)
prepares a prompt instead. Sending that prompt does not answer the request.

The [original handoff to #567](https://github.com/2389-research/spaceport/issues/567#issuecomment-7713374723)
preceded [the desktop implementation](https://github.com/2389-research/spaceport/pull/680).
The [desktop client](../crates/spaceport-chat-core/src/link.rs) now advertises question support.
The [protocol](../crates/spaceport-chat-protocol/src/model/question.rs) defines the fields and answers.

## Which control handles each field?

The [form](../crates/spaceport-gpui/src/chat/view/panels/questions.rs) names each group and option.
An option’s explanation is a description, not part of its name.

| Field or action | What the person does | What the desktop uses |
|---|---|---|
| `Select` | Use the arrow keys to pick one option. | A named radio button with a [radio mark](../crates/spaceport-widgets/src/toggles.rs) and selection state. |
| `MultiSelect` | Press Space to check or clear an option. | A named checkbox with a shared mark. The form owns the choices and selection limits. |
| `Text` | Type a short answer, such as a host name. | A frameless [SearchInput](../crates/spaceport-textfield/src/search_input.rs) with the field label. |
| `Editor` | Type notes. Enter inserts a line. | A [MultilineInput](../crates/spaceport-textfield/src/multiline_input.rs) with the field label. |
| Missing or invalid value | Correct the field and try again. | The draft identifies the field and the reason. Empty selections and whitespace-only text count as missing. |
| Submit | Send all answers together. | A form button. While a reply is pending, all three actions are disabled. |
| Decline | Explicitly say no. | `Answer::Decline`, without draft text. |
| Cancel | Dismiss without answering. | `Answer::Cancel`, without draft text. |
| Unsupported field | Read why the form cannot be submitted. | Submit is disabled for the whole request. Decline and Cancel remain available when connected and able to reply. |

## Try two questions on one form

Ask “Which checks should run?” with `lint` and `test` as choices and at least one required.
Add “Notes for the reviewer” as an optional multiline field. Use a fresh request for each trial.

1. Type notes but leave both boxes clear. Press Submit. Check that the error identifies the missing choice and nothing is sent.
2. Check both boxes. Submit twice. Check that the agent receives one reply containing both choices and the notes.
3. Disconnect halfway through typing. Check that the draft survives, no answer is sent on reconnect and the same request can be edited again.
4. Replace the question or restart the server and reuse its number. Check that the replacement opens blank. Try a delayed click from the previous form. It must not answer the new question.
5. Try Decline, then Cancel on another request. Check that each sends only its own outcome.

The [chat draft](../crates/spaceport-gpui/src/chat/question_form.rs) belongs to the pending request,
not the shared control. It compares the question number and all fields. When both conversation epochs
are known, they must match too. A temporarily unknown epoch during disconnect does not discard the draft.
[Chat’s event handlers](../crates/spaceport-gpui/src/chat/window/questions.rs) decide whether the pane
can still answer and send the reply. A checkbox must never send it.

## What to borrow from GPUI Kit

[GPUI Kit’s questionnaire](https://github.com/longbridge/gpui-kit/tree/main/crates/base/src/questionnaire)
separates validation from error wording and handles keys while the form has focus. Those ideas fit here.
Previous, Next and Skip cannot express Decline or Cancel. A mark alone cannot name a group, own its
focus or check whether the request is still live. Keep those responsibilities in chat. No gallery,
second question model or new dependency is needed.

## Evidence

Reviewed the [form tests](../crates/spaceport-gpui/src/chat/tests/question_forms.rs) and the linked
sources at `ef842db5a6` with `git show` and `git grep`. The tests cover two-field replies, missing
answers, disconnects, keyboard navigation and input composition. The walkthrough above is a manual
checklist, not a record of a device or screen reader run. The [catalog](../crates/spaceport-widgets/README.md)
continues to classify the chat controls as local.
