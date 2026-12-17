# Spaceport groups in Core's watched presentation document.
core-workspace-section = Core groups
core-workspace-new = New
core-workspace-empty = No Core groups yet
core-workspace-more = { $count } more Core groups
core-workspace-connect = Connect to Core to load groups
core-workspace-join-error = Could not connect to Core: { $reason }
core-workspace-loading = Loading Core groups…
core-workspace-error = Could not load Core groups: { $reason }
core-workspace-stale = Core groups are not current. Wait for a refresh before editing.
core-workspace-target-error = Could not open Core group: { $reason }
core-workspace-unknown = Core did not confirm the edit ({ $reason }). Wait for a new document version before editing another group.
core-workspace-uncertain = An earlier edit is still unconfirmed. Wait for a new document version before editing another group.
core-workspace-worker-error = Could not start Core group edit: { $reason }
core-workspace-worker-lost = Core did not confirm the edit. Wait for a new document version before editing another group.
core-workspace-rename = Rename
core-workspace-rename-title = Rename Core group
core-workspace-archive = Archive
core-workspace-restore = Restore
core-workspace-delete = Delete
core-workspace-delete-title = Delete Core group
core-workspace-delete-note = Delete “{ $name }” ({ $id }) from the grouping document? Its terminals keep running.
core-workspace-editing = Saving Core group…
core-workspace-changed = Core groups changed. Close and reopen the dialog before editing.
core-workspace-actions = Core group actions
core-workspace-member-add = Add terminal to Core group
core-workspace-member-added = Added { $terminal } to { $group }. Its name opens the terminal.
core-workspace-member-available = Add a terminal this Core reports
core-workspace-member-open = Open { $terminal }
core-workspace-member-remove = Remove terminal from Core group
core-workspace-member-unavailable = unavailable
# Opening a member fails because its Core is not connected.
core-workspace-member-no-core = Herdr Core isn't connected, so { $terminal } cannot open.
# ... because the group document does not list the member yet.
core-workspace-member-stale = Core groups are not current, so { $terminal } cannot open yet.
# ... because the Core has not reported the member running.
core-workspace-member-unseen = { $terminal } has not been seen yet, so it cannot open.
# ... because the member was added on a machine this Core no longer reports.
core-workspace-member-machine-gone = { $terminal } is on a machine this Core no longer reports, so it cannot open.
core-workspace-members-more = { $count } more terminal references
