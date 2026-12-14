# Chat attach protocol

The wire between `sheprd-acp`, the chat program that runs an ACP agent inside a
Herdr pane, and the clients that show its conversation: the program's own
terminal view and Sheprd. The program is the only ACP client of the agent;
everything here is the conversation as it already projected it, so a client
needs no ACP types and no per-agent knowledge.

## Model

`Transcript` is the whole conversation a client draws: entries (user, agent,
thought, image, tool call, turn summary, notice), the turn status and when the running
turn started, pending permission requests, the plan, session modes and
settings (ACP config options: model, thinking level, mode, and others),
context window use and cost, queued prompts, how many clients watch, and
whether permission requests are auto-accepted. While they are, the program
answers each one with its allow option (once before always) as it arrives;
a request that offers none still waits for a person. `Change` is
one step from one transcript to the next, and `Transcript::apply` is the only
reducer: the program and every client run the same function, so they cannot
disagree about what a change means. A change that does not fit (an unknown
entry, a resolved permission that was never asked) is an error and leaves the
transcript as it was.

`Replica` is how a client follows the stream: a transcript together with the
`Cursor` it reflects. `reset` takes a snapshot. `follow` takes a change only
right after the one before it, the same epoch and the next sequence number,
applies it, and returns what it `Touched` (one entry, a truncation, or
something beside the entries) so the client redraws only that. A change that
does not follow (`Error::StreamGap`, with both positions) or does not fit
keeps the transcript, so it can stay on screen, and forgets the position:
`since` then returns nothing, and the next connection gets a snapshot.
`Change::touched` names every variant, so a new change must be classified
there once rather than in each client.

An image is a PNG, JPEG, GIF, or WebP as base64 text of at most
`MAX_IMAGE_DATA` bytes, either an entry of its own (from the user or the agent)
or part of a tool call's content. The program keeps other media as a named
placeholder such as `[image]`, and so does its own terminal view for every
image; a graphical client decodes the bytes itself, with its own bounds.

`questions` holds the structured questions the agent asked and no client has
answered yet. A question is not a permission request: it is a message and one
or more fields, each one choice, several choices, free text, or free text over
several lines, and each required or optional. A client answers it by
submitting its fields, declining, or cancelling; `Question::validate` is the
one place that says whether a submitted answer fits, naming the field that does
not. The model follows ACP v1 form elicitation (`elicitation/create`, as
published by `agent-client-protocol-schema` 1.24.0), narrowed to what this
program shows; `QUESTIONS` names the revision this program implements, and this
crate owns the model. An adapter translates its provider's own question schema
into it rather than inventing a second one, and a field of a kind the model
does not carry is `QuestionKind::Unsupported`, so the program refuses the whole
question instead of showing part of it. Nothing answers a question without a
person: not auto-accept, which answers permission requests only, and not a
program whose attached clients do not show questions.

A prompt may carry files as `Attachment`s, by absolute path on the machine
the program runs on, at most `MAX_ATTACHMENTS`. The program reads them when
the prompt goes out: a picture as an image when the agent takes images, a
text file as embedded text when it takes embedded context, and anything else
as a link to the file.

The prompts the program accepted and has not sent wait in `queued`, oldest
first, and `hold` says why they wait instead of going to the agent: `stopped`
when a client asked to stop the running turn, `sign_in` when the provider
refused it for want of credentials. A held queue sends nothing, not even a
prompt written after it, until a client asks to resume: `Command::Stop` holds
the queue, where `Command::Cancel` drops it as it always has. Dropping a
prompt names it in a warning, so its words are never lost in silence.

Sub-agents and background shells the agent started are `Activity` records
in `activities`, keyed by the tool call that started them: a label (the
sub-agent's description or the shell's command), when it started and ended,
an optional detail such as a sub-agent's latest step, and its state
(`running`, `finished`, `failed`, `killed`). They outlive turns, since a
background shell keeps running after the turn that started it ends.
`Change::Activity` adds one or replaces the one with the same call id; the
reducer refuses text over `MAX_ACTIVITY_TEXT` and keeps at most
`MAX_ACTIVITIES`, dropping the oldest that has ended, and refusing a new one
when all of them still run. A tool call a sub-agent made names that
sub-agent's call as its `parent`, and the sub-agent's own call has the
`subagent` kind. An unknown activity kind reads as `other` and an unknown
state as `finished`, so a newer program never leaves an older client showing
something as running forever.

A tool call's `detail`, when its agent said more than ACP's title, kind and
status, holds what it was given and what it returned, the command its input
named, how its process ended, and the program's own name for the call. Its
input and output are `ToolPayload`s: a string's own text, or indented JSON,
with `cut` marking one past the bytes the program keeps. A client draws a
detail as text, never something it acts on: no path in it is followed and no
command in it is run. A call whose agent said nothing beyond the card has no
`detail`.

`assist` holds what every client does the same way with that model:
completing the agent's slash commands, recalling earlier prompts, and stepping
a setting. `display` formats durations, token counts, costs, and turn
summaries alike in every client.

## Wire

Frames are a little-endian `u32` byte length and a JSON payload, at most
`MAX_FRAME_SIZE` bytes. A client sends `Hello` with the protocol version and,
when reconnecting, the `Cursor` it last applied. The program answers `Welcome`,
then either the changes after that cursor or a `Snapshot`, then every change as
it happens (a client applies them through `Replica`, above). The cursor's epoch changes whenever the program starts or reloads
its session, so a cursor from an earlier run always gets a snapshot.

`Hello` also carries the `REVISION` the client reads: additions within one
protocol version that an older client could not decode. Revision 1 adds
`Change::Activity`. A client that sends no revision always starts from a
snapshot, and each change it could not read reaches it as `Change::Clients`
with the count it already holds, so its cursor still moves one step at a time.

`Hello` says whether the client shows structured questions, and `Welcome`
answers with the `QUESTIONS` revision the program offers that client, or says
nothing when it asks it nothing. A question is sent only to a client that
declared it, and a client that did not is never sent one, in a snapshot either:
a question change reaches it as the status it already has, so its stream still
moves one step at a time. `Command::AnswerQuestion` answers one question, and
the first answer settles it: the agent hears one outcome, every client drops
the question, and a second answer — from another client, after a cancel, or
after the conversation reset — is refused as `Rejection::UnknownQuestion`. A
client that did not declare questions is refused as `Rejection::Unsupported`,
and an answer that does not fit the question as `Rejection::InvalidAnswer`.

Clients send `Command`s with a client-chosen `CommandId`; the program answers
each once with `Ack`, and remembers recent command IDs in a bounded cache.
After a disconnect, a client may send a frame it knows was never written.
A written command without an acknowledgement has an unknown outcome. An `Ack`
means the program accepted the command. The agent may still be acting on it.

A client that falls behind is disconnected rather than buffered without bound;
it reconnects with its cursor and gets the changes it missed, or a snapshot when
they are no longer kept.

## Discovery

The program reports a Herdr pane metadata token named `TOKEN` whose value is
its `EndpointId`. `endpoint_address(id)` turns the id into where it listens: a
socket in the private `endpoint_dir` on Unix, a named pipe on Windows. A client
never connects to a path read from daemon data, and connects through
`spaceport_client::private_endpoint`, which keeps the endpoint to its user on
both platforms.

## Errors

The crate exports `Error` and `Result<T>`. Framing failures keep their I/O and
JSON sources; transcript failures name the entry or permission that did not
fit.
