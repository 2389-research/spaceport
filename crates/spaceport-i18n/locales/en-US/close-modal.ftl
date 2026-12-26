# Asking before a pane or a tab closes.

# $agent is an agent's name, such as Claude.
# herdr-core keeps no record of whether a result was read.
close-modal-agent-finished = { $agent } finished. Check its result before closing.
close-modal-agent-unclear = Spaceport can't tell what { $agent } is doing.
close-modal-agent-unread = { $agent } finished, and its result is unread.
close-modal-agent-waiting = { $agent } is waiting on you.
close-modal-agent-working = { $agent } is working.
close-modal-agents-busy = { $count } agents are working or waiting on you.
close-modal-panes-at-risk = { $count } panes may still have work running or unread.
# $program is a command's name, such as cargo.
close-modal-program-running = { $program } is still running.
close-modal-unclear = Spaceport can't tell whether anything is still running here.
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
# A Rex workspace ends on its server, not only in this window.
close-modal-rex-session-title = End workspace?
close-modal-rex-session-note = This ends the workspace and every terminal and running process in it on the Rex server. Closing this window or switching away only hides it. This cannot be undone.
close-modal-rex-session-confirm = End workspace
# Herdr 1 reports agents but no other program, so nothing else can count as busy there.
close-modal-only-when-busy = From now on, ask only when a pane is busy. In Herdr 1 only agents count, so a build or an editor closes without asking.
close-modal-cancel = Cancel
close-modal-close-pane = Close pane
close-modal-close-tab = Close tab
