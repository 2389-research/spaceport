# A Rex tab's own menu: the tab a right-click names, and where Rex can move
# it. Rex owns the layout, so these are the only two gestures offered.

rex-tab-menu-move-to-workspace = Move Tab to Workspace…
# The page listing what Rex expects to resume for each terminal of this tab's
# workspace, worded from the one report `spaceport rex doctor` reads.
rex-tab-menu-pane-details = Pane details
# Beside a workspace row that cannot take this tab: it is still listed, so a
# reader can see their own workspace rather than wonder where it went.
rex-tab-menu-current = current workspace
rex-tab-menu-only-tab = { $workspace } is this workspace’s only tab. Moving it leaves { $other } empty — the workspace keeps existing and is not ended.
# Rex answered and refused the move. The sentence words the one refusal a
# transfer earns: the destination has no room for the tab.
rex-tab-menu-move-full = Rex said { $destination } is full. Nothing moved — { $tab } is still in { $source }.
# The device is not connected, so nothing was sent.
rex-tab-menu-move-reconnect = Reconnect the Rex device before moving a tab.
rex-tab-menu-move-unconfirmed = Couldn’t confirm the move. Check the destination workspace before trying again. The request is not resent.
rex-tab-menu-move-destination-gone = { $destination } was removed mid-request. Couldn’t confirm the move. Check the workspace list before trying again.
rex-tab-menu-move-elsewhere = Another client moved this tab. { $tab } is no longer in { $source } — find it where it is now.
# The picker named a workspace the device stopped listing before the move was
# sent, so nothing left this client.
rex-tab-menu-move-no-destination = { $destination } is no longer listed. Nothing moved — { $tab } is still in { $source }.
