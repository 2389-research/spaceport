# The Briefing roster: the agents one device's last reading listed, with what
# each asks of the person. Agent, workspace and device names are the daemon's,
# never messages.

# The list's name, for a screen reader that only hears it.
briefing-list-label = Agents since last check

# A connection that has published no reading yet: the list claims nothing about
# any session, which is not the same as a device that listed no agent.
briefing-list-unread = Reading this device's agents…

# The reading listed no agent at all. Each state names the one machine the
# reading came from and one next step there. Nothing is installed or started
# for the person: an agent appears only once its daemon reports one.
briefing-list-empty-this-machine = No agents are running on this machine. Open a terminal here and start an agent; Briefing lists it once it runs.
# The same state for another machine; $host is the SSH host the reading came
# from, such as studio.example.
briefing-list-empty-other = No agents are running on { $host }. Open a terminal on that host and start an agent; Briefing lists it once it runs.

# The link stopped refreshing, so every row, or a detail, is what the device
# last reported rather than what it says now.
briefing-retained = Showing what this device last reported. Its connection is down.

# Listings the reading could not make a row of, stated rather than hidden.
# $count is how many listings were left out.
briefing-list-unidentified = { $count ->
    [one] One agent named no pane, so it has no row.
   *[other] { $count } agents named no pane, so they have no rows.
}
briefing-list-ambiguous = { $count ->
    [one] One agent is listed twice, so it has no row.
   *[other] { $count } agents are listed twice, so they have no rows.
}

# What a row or a detail says the session asks of the person, matching the
# English examples the client's catch-up tests pin.
briefing-attention-working = working
briefing-attention-waiting = waiting for you
briefing-attention-finished = finished
briefing-attention-idle = idle
briefing-attention-failed = failed
briefing-attention-unknown = status unknown
briefing-attention-offline = not reachable
briefing-attention-absent = not listed

# When the report behind a row or a detail was made; $age is "4 min ago".
briefing-row-age = reported { $age }
briefing-row-age-unstated = reported at an unknown time
# An agent the caller has no name for. Never the pane id the row is keyed by.
briefing-row-unnamed = Unnamed agent
# A row's name for a screen reader: the agent, what it asks of the person, and
# when it was reported.
briefing-row-spoken = { $name }, { $status }, { $age }

# Why no row of the reading is the session the person chose. The selection is
# stated, never moved to a substitute row.
briefing-chosen-duplicate = The agent you chose is listed twice, so no row is yours.
briefing-chosen-empty = The agent you chose is not running on this device.
briefing-chosen-missing = The agent you chose is no longer listed.
briefing-chosen-unavailable = This device has not reported its agents yet.
briefing-chosen-unidentified = The agent you chose could not be placed in this list.
briefing-chosen-wrong-host = The agent you chose is on another device.

# The open Briefing surface across the window's body: the roster of one device
# and the one action that leaves it for a chosen agent's exact terminal.
# $host is the saved device label; $name is the agent's own row name.
briefing-surface-title = Briefing
briefing-surface-label = Briefing for { $host }
briefing-surface-close = Back to terminal
briefing-terminal = Terminal
briefing-terminal-label = Open the terminal for { $name } on { $host }

# Why a chosen row opens no terminal. Each case stays apart so the person is
# told what changed instead of being given a substitute pane.
briefing-open-unread = This device has not reported its agents yet, so no terminal opens.
briefing-open-unlisted = This agent is no longer listed on this device, so no terminal opens.
briefing-open-ambiguous = This agent is listed twice, so no single terminal is yours to open.
briefing-open-unverified = This window cannot verify the agent's pane, so no terminal opens.
briefing-open-elsewhere = The agent's pane is no longer the place it was listed in, so no terminal opens.
briefing-open-missing = The agent's place is gone from this device's reading, so no terminal opens.
briefing-open-context = This reading contradicts itself, so no terminal opens.
briefing-open-blocked = This window could not open the terminal now, so no terminal opens.

# The detail of one session: its catch-up since the person's last check, then
# every stretch this client cannot account for. The name, status, times and
# status words are the roster's own, so a row and its detail agree.

# The detail's name for a screen reader: the agent, what it asks now, and the
# interval it shows.
briefing-detail-label = { $name }, { $status }, since last checked
# The list of changes since the person's last check, for a screen reader.
briefing-detail-changes-label = Changes since you last checked

# One change: the daemon's status word and when the report behind it was read.
# $reported is "reported 4 min ago" from briefing-row-age.
briefing-detail-change = { $status }, { $reported }
# A reading that answered without listing the session, and when it was read.
briefing-detail-change-unlisted = not listed, { $read }

# When this client read an answer; $age is "4 min ago".
briefing-detail-read = read { $age }
briefing-detail-read-unstated = read at an unknown time

# The only state in which the detail says nothing happened.
briefing-detail-quiet = Nothing changed since you last checked.

# Every stretch of the interval the client cannot account for, each its own
# sentence. None of these is the same as a quiet interval.
briefing-detail-no-record = No history for this agent yet: nothing before now was kept.
briefing-detail-replaced = An earlier record of this agent was replaced, so what it reported before is not shown.
briefing-detail-lost = Part of this time was not kept, so it is not shown.
briefing-detail-no-answer = Part of this time was read without a fresh report from the device.
briefing-detail-unrecorded = This report does not match the saved history. Changes since the last saved report may be missing.

# The one control that advances a review marker: it marks only what the detail
# on display showed. $name is the agent's own row name, $host the device label.
briefing-review = Mark reviewed
briefing-review-label = Mark { $name } on { $host } reviewed

# What an explicit review did to the selected session's marker. The marker
# reaches only the facts the detail showed, never a change that arrived later.
briefing-review-done = Marked { $name } reviewed as of what you saw.
briefing-review-after-gap = Marked { $name } reviewed as of what you saw, though part of that time was not kept.
briefing-review-unchanged = { $name } was already reviewed as of what you saw.
briefing-review-refused = The review record for { $name } could not account for what you saw, so nothing was marked.

# Why an explicit review moved no marker.
briefing-review-undisplayed = No detail is on display to mark reviewed.

# Why a chosen row opened no detail and marked nothing.
briefing-choice-stale = The device's connection changed before this agent was chosen. Choose the agent again.
briefing-choice-elsewhere = This agent's device was replaced before it was chosen. Choose the agent again.

# Why a prepared detail is no longer drawn beside the rows in hand.
briefing-detail-detached = The device's connection changed, so this agent's detail is not shown. Choose the agent again.
briefing-detail-elsewhere = The agent's device was replaced, so this agent's detail is not shown. Choose the agent again.

# The workspace tab uses only events the desktop observed.
briefing-workspace-heading = Workspace briefing
briefing-workspace-summary = { $waiting } waiting · { $working } working · { $finished } finished
briefing-workspace-empty = No agents in this workspace.
briefing-workspace-partial = Some agents could not be matched to a workspace.
briefing-workspace-waiting = Waiting or failed
briefing-workspace-done = Completed
briefing-workspace-busy = In progress
briefing-workspace-other = Other sessions
briefing-workspace-changes = { $count ->
    [one] 1 unread change
   *[other] { $count } unread changes
}
briefing-workspace-tab = Tab { $number }

briefing-ai-failures = { $count } failed
briefing-ai-idle = { $count } idle
briefing-ai-start = Summarize on this Mac
briefing-ai-review = Review context
briefing-ai-input = Review reads up to 24 visible rows per agent in this workspace, including background tabs. No scrollback.
briefing-ai-reading = Reading visible terminal text…
briefing-ai-terminal-failed = Couldn’t read the terminal. The report is still available.
briefing-ai-check = Check for private details. Apple Intelligence will summarize excerpts and task titles once on this Mac.
briefing-ai-running = Summarizing on this Mac…
briefing-ai-cancel = Cancel
briefing-ai-hide = Hide
briefing-ai-result = Apple Intelligence · { $text }
briefing-ai-no-excerpt = No readable terminal text, verified replies or task titles yet.
briefing-ai-unavailable = Apple Intelligence is unavailable on this Mac.
briefing-ai-failed = Couldn’t summarize. The report is still available.

briefing-action-waiting = Respond to the waiting agent · { $text }
briefing-action-investigate = Check the blocker · { $text }
briefing-action-review = Review this · { $text }
briefing-action-suggested = Suggested next steps
briefing-action-worth = Worth knowing
briefing-action-quiet = Can leave alone
briefing-action-open = Open Tab { $tab } · { $pane } →
briefing-action-uninterrupted = { $count ->
    [one] 1 agent working with no reported request.
   *[other] { $count } agents working with no reported request.
}
briefing-action-needed = Needs you
briefing-action-decide = Decide · { $text }
briefing-action-permission = Review permission · { $text }
