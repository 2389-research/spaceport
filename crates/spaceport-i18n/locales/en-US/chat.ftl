# Agent chats: the layouts they draw in, where the new-chat launcher sits,
# and everything a chat pane shows.

chat-layout-timeline = Timeline
chat-layout-bubbles = Bubbles
chat-layout-terminal = Terminal
chat-layout-document = Document
chat-layout-cards = Cards
chat-layout-imessage = iMessage
chat-layout-ia = iA
chat-layout-opencode = OpenCode
chat-status-commands = commands
chat-launcher-plus = On + hover
chat-launcher-beside = After +
chat-launcher-leading = Before tabs
chat-launcher-trailing = Right end
chat-launcher-button = One button
chat-launcher-off = Off

# A chat pane's header: the agent's state, the clients watching it, and the
# button back to the chat from the agent's own terminal. The states are in the
# order the header shows them, what needs the user first.
# The agent waits on the user: an approval, or a question it asked.
chat-needs-input = Needs input
chat-status-stopping = Stopping
chat-status-working = Working
chat-status-starting = Starting
chat-status-idle = Idle
chat-status-failed = Failed
chat-status-exited = Exited
# $status is one of the states above; $elapsed how long the turn has
# taken, such as "12s".
chat-status-elapsed = { $status } { $elapsed }
# $count is how many windows show this chat.
chat-watching = { $count } watching
chat-reconnecting = Reconnecting…
chat-show-chat = Chat
chat-show-terminal = Show the agent's terminal
# The transcript's region for a screen reader.
chat-transcript = Conversation
# The control that changes how the transcript's rows read.
chat-layout-switch = Chat layout: { $layout }
# The header control that shows or hides the plan and the files a turn changed.
chat-rail-controls = Plan and changed files
# The boundary above the oldest message kept: the transcript is bounded, and
# the messages that were dropped before it are named rather than missed.
chat-history-dropped = Earlier messages are not shown. This conversation keeps its most recent ones.
chat-jump-to-end = Scroll to the latest message
chat-jump-waiting = New output below
chat-pinned-prompt = Go to this prompt

# A chat pane's identity under its agent: where its program runs, the folder
# and model the session reported, and who takes its typing.
chat-identity-host-local = this machine
# $host is an SSH host's name.
chat-identity-host-ssh = { $host }
chat-identity-input-owned = You type here
chat-identity-input-read-only = Read-only transcript
chat-identity-input-terminal = Input stays in the agent's terminal
# A New Chat button's tooltip: $agent is the agent's name, $host where the
# chat will run, and $folder the focused pane's working directory.
chat-entry-line = New { $agent } chat on { $host }. { chat-identity-input-owned }.
chat-entry-line-folder = New { $agent } chat on { $host }, in { $folder }. { chat-identity-input-owned }.
# A New Chat menu row's dimmed text: where the chat will run and who types in it.
chat-entry-detail = { $host } · { chat-identity-input-owned }
chat-entry-detail-folder = { $host } · { $folder } · { chat-identity-input-owned }
# $host is where a new chat would run.
chat-entry-no-agents = No installed agent was found on { $host }

# The composer.
chat-composer-placeholder = Message the agent — / for commands, Shift-Enter for a new line
chat-composer-closed = The agent cannot take prompts
chat-composer-restart = { $agent } exited — send a prompt to start it again
chat-read-only-hint = Continue this conversation in its terminal.
chat-reply-in-terminal = Reply in terminal
# Files copying to an SSH host before the prompt is sent. $host is its name.
chat-copying-files = { $count ->
    [one] Copying a file to { $host }…
   *[other] Copying { $count } files to { $host }…
}
chat-preparing-pictures = { $count ->
    [one] Preparing a picture…
   *[other] Preparing { $count } pictures…
}
# The file picker's button.
chat-files-attach = Attach
# $error says why, in the system's or the app's words.
chat-files-not-attached = Files not attached: { $error }
chat-image-not-attached = Image not attached: { $error }
chat-files-too-many = A prompt takes at most { $count } files
chat-files-copying = Files are still being copied; send once they are attached
chat-prompt-too-long = The prompt is longer than the agent accepts
chat-select-less = Select less text to copy
# $error is why the chat could not start.
chat-start-failed = The chat did not start: { $error }

# The agent's terminal input under a chat that is shown in its terminal.
chat-input-awaiting-fit = Activate to fit agent input
chat-input-blocked = Question or approval pending · original agent input
chat-input-ready = Agent input · same session
chat-input-fit = Fit input
chat-input-compact = Compact input
chat-input-expand = Expand input

# Who said what, and what the agent is doing.
chat-you = You
chat-delivered = Delivered
chat-typing = typing…
chat-queued = Queued
# The queued prompt a row opens, named by the start it shows folded.
chat-queue-prompt = Queued prompt: { $preview }
chat-queue-remove = Remove queued prompt
# The control under an opened prompt that copies all of it.
chat-queue-copy = Copy prompt
chat-queue-copied = Copied the prompt
# A queued prompt past the client's copy bound, with the reason it gives.
chat-queue-not-copied = Prompt not copied: { $error }
# Said under an opened prompt whose drawn text stops before its end.
chat-queue-cut = The rest of this prompt is too long to show here; Copy takes all of it.
# A queue a stop, or a sign-in, holds until the user resumes it.
chat-queue-paused = Paused
chat-queue-needs-sign-in = Needs sign-in
chat-queue-resume = Resume
# Clear drops every queued prompt, so it arms on the first click and the
# second one, which names how many it drops, clears.
chat-queue-clear = Clear
chat-queue-clear-confirm = Clear { $count }?
chat-queue-clear-keep = Keep
chat-working = Working
chat-working-writing = Writing
chat-working-thinking = Thinking
# What the agent is doing now: one of the words above, or the step it runs.
chat-working-doing = { $doing }…
# What a running step works on, when it names a file.
chat-working-deleting = Deleting { $target }
chat-working-editing = Editing { $target }
chat-working-moving = Moving { $target }
chat-working-reading = Reading { $target }
chat-working-searching = Searching { $target }
# Steps running beside the one the working row names.
chat-working-more = +{ $count } more
# Steps running that the open list of them has no room for.
chat-working-hidden = { $count ->
    [one] { $count } more step not shown
   *[other] { $count } more steps not shown
}
chat-answer-cut = The rest of this answer is too long to show here; Copy takes all of it.

# Copy buttons and what their flash says.
chat-copy = Copy
chat-copy-message-done = Copied the message
chat-copy-answers-label = Copy answers
chat-copy-answers-done = Copied the answers
chat-copy-code-label = Copy code
chat-copy-code-done = Copied the code
chat-copy-latex-label = Copy LaTeX
chat-copy-latex-done = Copied the LaTeX

# A tool call's card: its kind, where it stands, and its output.
chat-tool-read = Read
chat-tool-edit = Edit
chat-tool-delete = Delete
chat-tool-move = Move
chat-tool-search = Search
chat-tool-run = Run
chat-tool-think = Think
chat-tool-subagent = Sub-agent
chat-tool-fetch = Fetch
chat-tool-mode = Mode
chat-tool-other = Tool
chat-tool-state-pending = pending
chat-tool-state-running = running
chat-tool-state-done = done
chat-tool-state-failed = failed
chat-tool-state-stopped = stopped
# A sub-agent's steps.
chat-tool-steps = { $count ->
    [one] { $count } step
   *[other] { $count } steps
}
# A tool that asks the user questions.
chat-tool-ask-user = Ask user
chat-tool-more-lines = { $count ->
    [one] { $count } more line
   *[other] { $count } more lines
}
chat-tool-terminal-elsewhere = Terminal output shows in the program's own view
# $id is the terminal's identifier.
chat-tool-terminal = Terminal { $id }: output is available in the program's terminal view.
# What an opened call says about the agent's own record of it.
chat-tool-name = Program: { $name }
chat-tool-command = Command: { $command }
# $code is a process's exit status.
chat-tool-exit = Exit { $code }
# The agent sent more input or output than the transcript keeps.
chat-tool-payload-cut = … (more was sent than this card keeps)
chat-tool-input = Input
chat-tool-output = Output
# Labels on their own lines around a file's text before and after a change.
chat-diff-before = Before:
chat-diff-after = After:
chat-diff-new-file = New file:
# Items past the ones listed.
chat-more = and { $count } more

# The agent's answers to questions it asked, as Markdown.
chat-answers-preparing = Preparing answers…
chat-answers-record = Original record
# $number counts the questions from 1.
chat-question-number = Question { $number }
chat-question-answer = Answer
chat-question-truncated = … (answers truncated)

# A pending structured question, and the form that answers it.
# $agent is the agent's name; $host where its program runs.
chat-question-target = { $agent } · { $host }
# $folder is the conversation's working folder.
chat-question-target-folder = { $agent } · { $host } · { $folder }
# $id is the agent's own identity for the request.
chat-question-request = request { $id }
chat-question-submit = Submit
chat-question-decline = Decline
chat-question-cancel = Cancel
# The connection is down: the draft is kept, but nothing can be sent.
chat-question-offline = Not connected. Your answer is kept and can be sent once the chat reconnects.
# $kind is the kind of field this window cannot show, as the agent named it.
chat-question-unsupported = This question asks for { $kind }, which this window cannot show. Answer it in the agent's terminal.
# $max is the most choices the field takes.
chat-question-limit = Choose at most { $max }
# $field is the field's own label, as the agent wrote it.
chat-question-required = { $field } (required)
chat-question-error-choice = { $field }: choose one option
chat-question-error-choices = { $field }: choose at least one option
chat-question-error-text = { $field }: type an answer
# $max is the field's limit.
chat-question-error-too-many = { $field }: at most { $max } choices
# $max is the field's byte limit.
chat-question-error-too-long = { $field }: longer than { $max } bytes
chat-question-error-unsupported = { $field }: this kind of field cannot be shown here
chat-question-error-field = { $field }: this answer cannot be sent
chat-question-error-invalid = This answer cannot be sent

# What became of an answer a person reviewed, beside the draft they read it
# from. Each ending says one thing, and none of them offers a retry: the answer
# is written once, and a draft that did not reach the agent stays with the
# request to review again.
chat-question-delivery-accepted = Answer accepted
chat-question-delivery-accepted-detail = The agent acknowledged your answer, so the request is answered.
chat-question-delivery-uncertain = It may have arrived
chat-question-delivery-uncertain-detail = Your answer was written once and no acknowledgement came back, so nothing proves the agent received it. It is not sent again. Check the agent's terminal, and review the request again if it still waits.
chat-question-delivery-not-sent = Not sent
chat-question-delivery-not-sent-detail = No writer took your answer before the connection ended, so the agent never received it and the request still waits. Nothing is replayed; your answer stays with the request until you review it again.
chat-question-delivery-refused = Not accepted

# The answer a person reviewed, as the panel that asks them to confirm it. It
# draws the request the agent asked and the exact answer the review holds, so
# nothing written can differ from what a person read there.
chat-question-review-title = Check this answer
# What confirming the reviewed action writes, one per form action.
chat-question-review-action-submit = Send this answer
chat-question-review-action-decline = Decline this request
chat-question-review-action-cancel = Cancel this request
# The control that confirms the reviewed action, one per form action.
chat-question-review-confirm-submit = Confirm and send
chat-question-review-confirm-decline = Confirm and decline
chat-question-review-confirm-cancel = Confirm and cancel
# The review writes nothing until a person confirms it.
chat-question-review-not-sent = Nothing has been sent yet.
# Above the request the person is answering.
chat-question-review-request = The request, as the agent asked it
# A field the answer carries nothing for, so an empty field is read rather than
# passed over.
chat-question-review-empty = No answer
# A decline and a cancel answer the request itself and carry no field.
chat-question-review-no-fields = This answer carries no fields.
# Returns to the draft, keeping the reviewed answer unsent.
chat-question-review-back = Back to edit
# A review activation while one is already held.
chat-question-review-already = This answer is already being checked.
# Confirming when the form holds no review to hand over.
chat-question-review-nothing = There is no reviewed answer to send.
# The chat's session identity could not be read for this answer.
chat-question-review-unavailable = This answer cannot be reviewed from this connection. Your draft is kept.

# Pages and pictures in a message.
chat-page-open-in-browser = Open in browser
chat-page-html-lines = { $count ->
    [one] HTML page · { $count } line
   *[other] HTML page · { $count } lines
}
chat-page-opened = Opened the page in your browser
# $host is an SSH host's name.
chat-page-remote = That page is on { $host }; open it there to see it
chat-page-failed = The page could not be shown: { $error }
chat-picture = Picture
chat-picture-web = A picture on the web
# $host is the web server the picture comes from.
chat-picture-web-warning = Loading it tells { $host } this machine's address
chat-picture-load = Load from { $host }
chat-visual-drawing = Drawing diagram…
chat-visual-loading = Loading image…
chat-visual-not-drawn = Not drawn: { $error }
chat-visual-image-failed = [image] { $error }
# A code block with no language named.
chat-code = Code
# $lines and $characters are the limits, already formatted.
chat-code-truncated = Preview limited to { $lines } lines and { $characters } characters per line; Copy code includes the full block.
chat-math-unavailable = Equation preview unavailable; original LaTeX is shown below.
chat-summary = Context summary
chat-summary-show = Show
chat-summary-hide = Hide

# The side rail: the agent's plan and the files it changed.
chat-rail-plan = PLAN
chat-rail-changed = CHANGED
chat-rail-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
# $done of $total steps of the agent's plan are done.
chat-plan-progress = Plan { $done }/{ $total }

# What still runs after a turn: sub-agents, background shells, and tasks.
chat-running-subagents = { $count ->
    [one] { $count } sub-agent
   *[other] { $count } sub-agents
}
chat-running-shells = { $count ->
    [one] { $count } background shell
   *[other] { $count } background shells
}
chat-running-tasks = { $count ->
    [one] { $count } task
   *[other] { $count } tasks
}
# $summary lists what runs, such as "2 sub-agents · 1 task".
chat-running-still = { $summary } still running
chat-running-what = What
chat-running-time = Time
chat-running-status = Status
chat-running-running = Running
chat-running-done = Done
chat-running-failed = Failed
chat-running-stopped = Stopped

# The agent's settings menu in the chat header.
chat-settings-search = Search…
chat-settings-hint = { $name }: { $value }
chat-settings-mode = Mode
chat-settings-auto-accept-on = Auto-accepting
chat-settings-auto-accept-off = Asks first
chat-settings-no-match = No match

# Cards and forms an agent's answer shows. $title is the action's own
# label, and $caption what pressing it does.
chat-form-action = { $title } · { $caption }
chat-form-draft = Add to message
chat-form-send = Send to agent
chat-form-read-only = Read-only transcript
# The range a slider takes.
chat-form-range = { $min } to { $max }
chat-form-not-ready = The agent is not ready to receive this form
chat-form-busy = Finish your current message before sending this form

# Searching the conversation on screen. The count is which match of how many
# the list shows, or how many were found while none is shown.
chat-search-placeholder = Find in conversation
chat-search-label = Search the conversation
chat-search-match = { $current } of { $total }
chat-search-found = { $total } found
# The controls beside the field, named for a screen reader.
chat-search-next = Next match
chat-search-previous = Previous match
chat-search-refresh = Search again
chat-search-term-empty = Type something to search.
# $chars is how many characters the term held, $limit how many it may hold.
chat-search-term-long = The search is too long ({ $chars } characters); it can hold { $limit }.
chat-search-no-match = No match for this search in the conversation.
chat-search-no-conversation = This chat does not name a conversation yet, so it cannot be searched.
# What a search could not read, each its own sentence and never shown as a
# search that found nothing.
chat-search-cutoff-no-record = No history is kept for this conversation yet, so nothing was searched.
chat-search-cutoff-unobserved = The search covers only what this client read; earlier time was not observed.
chat-search-cutoff-evicted = Older history was dropped, so the search covers only the part kept.
chat-search-cutoff-restarted = The daemon restarted, so the search covers only history since then.
chat-search-no-answer = Part of this conversation was read without a fresh answer from the program.
# $count is the most matches one search keeps.
chat-search-clipped = The search stopped at { $count } matches; the conversation may hold more.
# Why the bar offers an explicit Refresh rather than a step.
chat-search-refresh-evicted = This entry is no longer in the retained history.
chat-search-refresh-rewritten = This entry changed since the search, so the match is gone.
chat-search-refresh-conversation = The conversation or connection changed. Search again.
chat-search-stopped = The search did not finish. Search again.
# Why the copy could not be read for the reading at hand.
chat-search-range-boot = The daemon restarted after this search began. Search again.
chat-search-range-conversation = The retained copy is not this conversation. Search again.
chat-search-range-elsewhere = The reading now names another host or pane. Search again.
chat-search-range-empty = The search covers no retained history.
chat-search-range-generation = The connection started again. Search again.
