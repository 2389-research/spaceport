# The sidebar beside the terminals: its headings, rows, footer, and the
# compact rail. Names of workspaces, branches, agents, and devices are the
# user's and the daemon's, never messages.

# Headings over the lists. Lowercase in English; a layout with title case
# capitalizes the first letter.
sidebar-header-spaces = workspaces
sidebar-header-devices = devices
sidebar-header-agents = agents
sidebar-rex-title = Rex · read only
sidebar-rex-input-start = Rex · Connecting terminal…
sidebar-rex-input-live = Rex · Shared input active
# Typing arrived before the terminal could take it: the line stays shut.
sidebar-rex-input-held = Rex · Input held · Press Ctrl-C to type
sidebar-rex-input-failed = Rex · Read only · Input stopped. Click to retry.
# A second window showing the pane the keys are already in: it paints the
# same stream, and a click there takes them.
sidebar-rex-input-elsewhere = Rex · Read only · Another window has the keyboard. Click to type here.
# The pane's tab moved to another workspace and its stream was reopened there:
# nothing typed reaches the shell until that stream paints its first frame.
sidebar-rex-input-reopening = Rex · Reopening the stream
sidebar-rex-workspace-pending = Creating a Rex workspace…
sidebar-rex-workspace-reconnect = Reconnect the Rex device before creating a workspace.
sidebar-rex-workspace-missing = Rex created the workspace. Reconnect to refresh the list.
sidebar-rex-workspace-refused = Rex declined the workspace request.
sidebar-rex-workspace-unknown = Couldn’t confirm creation. Check the Rex workspace list before trying again.
# A preset’s one workspace, reported in the window after `rex preset launch`
# created it.
sidebar-rex-preset-launched = Rex created the workspace for { $preset }.
sidebar-rex-end-action = End Workspace…
sidebar-rex-end-pending = Ending a Rex workspace…
sidebar-rex-end-reconnect = Reconnect the Rex device before ending a workspace.
sidebar-rex-end-gone = That Rex workspace is no longer listed.
sidebar-rex-end-applied = Rex ended the workspace.
sidebar-rex-end-refused = Rex declined to end the workspace.
sidebar-rex-end-unknown = Couldn’t confirm the workspace ended. Check the Rex workspace list before trying again.
# A key asked a Rex workspace for something this app has never verified Rex
# doing. The name is the catalog's, so it reads as the palette's row does.
sidebar-rex-action-unverified = { $command } is not available in a Rex workspace. Rex owns the layout and its panes, and this app has verified no Rex request that changes them.
sidebar-rex-action-history = { $command } is not available in a Rex workspace. This window keeps no pane history for a Rex device.
sidebar-rex-action-elsewhere = { $command } is not available in a Rex workspace. It belongs to another backend or another view.
sidebar-rex-live = Live
sidebar-rex-stale = Stale
sidebar-rex-lost = Connection lost
sidebar-rex-reconnect = Reconnect
# A restart that found the pane it saved gone, or its native IDs reused by
# other terminals. Neither creates a replacement.
sidebar-rex-restore-missing = The pane Spaceport last showed is gone. Open a terminal to continue.
sidebar-rex-restore-replaced = The terminal Spaceport last showed now belongs to another. Choose a pane before typing.
sidebar-rex-denied = Access denied
sidebar-rex-failed = Connection failed
sidebar-rex-connecting = Connecting…
sidebar-rex-empty = No terminals
# The workspace left behind by its only tab moving away: Rex keeps it, and
# nothing was closed to empty it.
sidebar-rex-space-emptied = This workspace is empty. Its only tab moved to { $other }. The workspace still exists and is not ended — nothing was closed.
# The Rex surface after its device was disconnected, until the user picks
# where the keyboard should go.
sidebar-rex-choose = Select a device or Herdr to type
sidebar-rex-activate = Click to open terminal
sidebar-rex-no-preview = Preview unavailable · Click to open terminal
sidebar-rex-limit = Screen exceeds the preview limit
sidebar-rex-blocked = Blocked
sidebar-rex-working = Working
sidebar-rex-error = Error
sidebar-rex-done = Done
sidebar-rex-idle = Idle
sidebar-rex-no-report = No report
sidebar-rex-unknown = Unknown
sidebar-rex-unsupported = Unsupported
sidebar-rex-detached = Detached
# The workspace this window gave to another window: it draws no terminal until
# one of the two windows takes the workspace back.
sidebar-rex-moved = Rex · open in another window
sidebar-rex-moved-body = { $workspace } is open in another window. Type there, or bring it back here.
sidebar-rex-moved-back = Bring It Back Here
# The torn-off window's tab menu: back to the window the workspace left.
sidebar-rex-move-back = Move to Original Window
# Under that row, for the rows a strip's menu offers a Herdr tab and a Rex one
# has no verified request for.
sidebar-rex-tab-note = The strip's other rows change Rex's layout, which this client has verified no request for.
# What a screen reader calls each list.
sidebar-label = Sidebar
sidebar-workspaces-label = Workspaces
sidebar-devices-label = Devices
sidebar-agents-label = Agents
# The draggable height of the ambient lane at the panel's foot, and the height
# a screen reader hears for it.
sidebar-ambient-lane-label = Ambient lane height
sidebar-ambient-lane-value = { $height } pixels
# Shown in place of the agents list when it is empty.
sidebar-no-agents = no agents
sidebar-no-matching-agents = no matching agents

# The footer's buttons, lowercase like the headings, and their names for
# screen readers and tooltips.
sidebar-new = new
sidebar-new-workspace = New workspace
sidebar-menu = menu
sidebar-menu-label = Menu

# The agents header's sort, which a click toggles: by workspace, or the
# agents that want attention first.
sidebar-sort-grouped = grouped
sidebar-sort-priority = priority
# A screen reader's name for the sort button; $sort is one of the above.
sidebar-agents-sort = Sort agents: { $sort }
# A plugin's agents view, which names itself; $view is the plugin's name.
sidebar-agents-view = Agents: { $view }

# The Rex attention inbox, above the agent rows: its heading, how many events
# nobody settled, and the two actions a row offers. The actions stay short to
# fit the panel; their names for screen readers say the whole of it.
sidebar-header-inbox = inbox
sidebar-inbox-unread = { $count } unread
sidebar-inbox-acknowledge = ack
sidebar-inbox-acknowledge-label = Acknowledge { $event }
sidebar-inbox-snooze = snooze 1h
sidebar-inbox-snooze-label = Snooze { $event } for an hour
# Why an inbox row's click opened no terminal. The event is a record of what
# the app last read, so a target or pane it names may be gone; the row stays
# unread either way.
sidebar-inbox-open-device = The device this event names is not connected, so no terminal opens.
sidebar-inbox-open-pane = Action refused: that agent's pane is no longer open on { $device } — nothing was sent
sidebar-inbox-open-pane-local = Action refused: that agent's pane is no longer open — nothing was sent
sidebar-inbox-open-refused = This window could not open the event's terminal now, so no terminal opens.
# A stretch of a verified device's activity the inbox could not read, drawn
# above the inbox rows. $from and $to are times in the reader's own timezone,
# and $device is the device whose activity it was.
sidebar-inbox-gap = Activity between { $from } and { $to } was not recoverable
sidebar-inbox-gap-device = Activity between { $from } and { $to } on { $device } was not recoverable
# A gap's end on another day than the reading: $day is a weekday key and
# $time the clock, as in "Mon 09:12".
sidebar-inbox-gap-day = { $day ->
        [mon] Mon
        [tue] Tue
        [wed] Wed
        [thu] Thu
        [fri] Fri
        [sat] Sat
       *[sun] Sun
    } { $time }

# An agent's or workspace's status, as its row's state text shows it.
# Lowercase in English, matching what the terminal client prints.
sidebar-status-working = working
sidebar-status-blocked = blocked
sidebar-status-done = done
sidebar-status-idle = idle
sidebar-status-unknown = unknown

# A row's name for screen readers is its parts joined by this separator.
sidebar-spoken-separator = {", "}
sidebar-spoken-linked-worktree = linked worktree
sidebar-spoken-connected = connected
sidebar-spoken-disconnected = disconnected
# How many of a device's agents work; $count reads like "2/5".
sidebar-spoken-working = { $count } working

# The compact rail's tooltips. Each wraps the one before it: an agent or
# workspace $name, then where it is, its status, and the device it runs on.
sidebar-rail-in = { $name } in { $place }
sidebar-rail-status = { $text } ({ $status })
sidebar-rail-host = { $host }: { $text }
# A device's letter whose rows are folded away; $host is its name.
sidebar-rail-collapsed = { $host } (collapsed)

# The tooltip on the mark before a device's name: where it runs and how it
# is reached.
sidebar-origin-local = This machine
sidebar-origin-ssh = SSH host
sidebar-origin-tailscale = Tailscale host over SSH
sidebar-origin-wsl = WSL distribution

# $error is why the daemon refused to reorder the workspaces.
sidebar-workspace-move-not-sent = Workspace move not sent: { $error }

# The badge on a repository's own checkout, the first card of its group in
# the Orca layout.
sidebar-primary = primary
sidebar-spoken-muted = notifications muted

# Activity groups and approximate idle ages in the priority Agents panel.
sidebar-agents-waiting = Waiting for you
sidebar-agents-working = Working
sidebar-agents-done = Done
sidebar-agents-idle-recent = Idle · under 1 hour
sidebar-agents-idle-hours = Idle · 1–5 hours
sidebar-agents-idle-long = Idle · 5+ hours
sidebar-agents-idle = Idle
sidebar-agents-other = Other
sidebar-agents-offline = Offline
sidebar-idle-age-minutes = { $count }m
sidebar-idle-age-hours = { $count }h
sidebar-idle-age-days = { $count }d
sidebar-idle-at-least = ≥{ $age }
sidebar-agents-quiet = Quiet
