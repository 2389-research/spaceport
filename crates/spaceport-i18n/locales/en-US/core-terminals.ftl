# Terminals that herdr-core (Herdr 2) runs, drawn by the app in tabs.

core-terminals-open-workspace = Open a workspace first
core-terminals-local-only = Herdr 2 terminals run only on this computer
core-terminals-too-many-tabs = Too many tabs are open
core-terminals-connecting = Connecting to herdr-core…
# $reason is the error, in English or from herdr-core.
core-terminals-unavailable = herdr-core is unavailable: { $reason }
core-terminals-start-failed = Could not start a terminal: { $reason }
# $reason is the error, in English or from herdr-core.
core-terminals-rename-failed = Could not name this pane: { $reason }
core-terminals-move-failed = Could not move this pane to that tab
core-terminals-exited = Exited with code { $code }
core-terminals-ended = Ended
# What an agent in a split pane reports, beside its title.
core-terminals-state-blocked = blocked
core-terminals-state-done = done
core-terminals-state-idle = idle
core-terminals-state-working = working
core-terminals-mirror-needs-pane = Click a Herdr 2 pane to mirror first
# Shown on a watch-only view of a terminal another view types into.
core-terminals-watching = Watching
# Shown on a remote pane that dropped keys and waits for Ctrl-C.
core-terminals-input-held = Input held · Press Ctrl-C to type
# Shown on a pane whose host turned the size down. It stays attached, so the
# keys it does take still arrive.
core-terminals-resize-unsupported = This host cannot resize this pane · typing still works
core-terminals-resize-denied = This host refused to resize this pane · typing still works
# Shown on a pane that came back to a history offset it no longer holds, such
# as a Rex pane a restart resumed. The pane lands on the oldest row it has, so
# this says why it is not the row the user left it on.
core-terminals-history-expired = Earlier history is gone · showing this pane's oldest rows
core-terminals-menu-mirror = Mirror in New Tab
# The sidebar's list of herdr-core panes, under the agents.
core-terminals-sidebar = Herdr 2

core-terminals-machine-heading = Herdr 2
core-terminals-machine-empty = No Core machines saved
core-terminals-machine-not-current = no current machine list from Core
core-terminals-machine-more = { $count } more Core machines
# $machine is a machine's name Core saved. Shown when a pick names one Core
# no longer reports connected, so no terminal can start there.
core-terminals-machine-offline = Herdr 2 cannot start a terminal on { $machine } now
# $reason comes from Core or the local Core client.
core-terminals-machine-unavailable = Core machine list unavailable: { $reason }
core-terminals-machine-groups = Groups stored on this Core
core-terminals-machine-groups-loading = Loading this Core's groups…
core-terminals-machine-groups-stale = This Core's groups are not current.
core-terminals-machine-groups-error = Could not load this Core's groups: { $reason }
core-terminals-machine-groups-empty = No groups stored on this Core
core-terminals-machine-groups-more = { $count } more groups
