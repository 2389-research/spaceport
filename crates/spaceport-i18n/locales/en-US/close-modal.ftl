# Asking before a pane or a tab closes.

# $agent is an agent's name, such as Claude.
close-modal-agent-waiting = { $agent } is waiting on you.
close-modal-agent-working = { $agent } is working.
close-modal-agents-busy = { $count } agents are working or waiting on you.
# A pane with no label, no reported title and no agent program.
close-modal-untitled-pane = Untitled pane
close-modal-pane-title = Close pane?
close-modal-tab-title = Close tab?
# A herdr-core pane closes in the window; only its Core ends its terminal.
close-modal-core-pane-note = This closes the pane in this window. Its terminal ends on the herdr-core that runs it, when Spaceport can reach that Core.
# A herdr-core tab closes in the window; each of its panes' terminals ends on
# the Core that runs it, when Spaceport can reach that Core.
close-modal-core-tab-note = { $count ->
    [one] This closes the tab in this window. The terminal of its 1 pane ends on the herdr-core that runs it, when Spaceport can reach that Core.
   *[other] This closes the tab in this window. The terminals of its { $count } panes end on the herdr-core that runs them, when Spaceport can reach that Core.
}
close-modal-pane-note = This terminates the pane and its running processes. This cannot be undone.
close-modal-tab-note = This terminates every pane and running process in this tab. This cannot be undone.
close-modal-do-not-ask = Do not ask again
close-modal-cancel = Cancel
close-modal-close-pane = Close pane
close-modal-close-tab = Close tab
