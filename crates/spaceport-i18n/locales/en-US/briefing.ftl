# The Briefing roster: the agents one device's last reading listed, with what
# each asks of the person. Agent, workspace and device names are the daemon's,
# never messages.

# The list's name, for a screen reader that only hears it.
briefing-list-label = Agents since last check

# A connection that has published no reading yet: the list claims nothing about
# any session, which is not the same as a device that listed no agent.
briefing-list-unread = Reading this device's agents…

# The reading listed no agent at all.
briefing-list-empty = No agents are running on this device.

# The link stopped refreshing, so every row is what the device last reported
# rather than what it says now.
briefing-list-retained = Showing what this device last reported. Its connection is down.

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

# What a row says the session asks of the person, matching the English examples
# the client's catch-up tests pin.
briefing-attention-working = working
briefing-attention-waiting = waiting for you
briefing-attention-finished = finished
briefing-attention-idle = idle
briefing-attention-failed = failed
briefing-attention-unknown = status unknown
briefing-attention-offline = not reachable
briefing-attention-absent = not listed

# When the report behind a row was made; $age is "4 min ago".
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
