# The Add Device dialog: its frame and rail, and the SSH host form.

add-device-title = Add Device
add-device-close = Close
# The rail's entries. WSL keeps its own name.
add-device-source-host = SSH host
# The device picker's line under "Add Device…": what this build can add.
add-device-offer-ssh-wsl = An SSH host or a WSL distribution
add-device-offer-ssh = Set up a remote host over SSH

# The SSH form. $target is what the user typed, such as user@host or an
# SSH alias.
add-device-target-placeholder = user@hostname or SSH alias
add-device-label-placeholder = The SSH target
add-device-core-intro = Add a machine that already runs Herdr 2. Core checks the SSH target without installing software or changing host-key trust.
add-device-core-target-required = Enter an SSH target or alias.
add-device-core-connecting = Connecting to the local Core before adding { $target }…
add-device-core-adding = Core is checking and adding { $target }…
add-device-core-waiting = Another window is adding { $target }. Wait for its result.
add-device-core-unavailable = Local Core is unavailable: { $reason }
add-device-core-disconnected = The local Core connection ended. Check Core and submit again.
add-device-core-worker-failed = Could not start the Core add request: { $reason }
add-device-core-unknown = Core did not confirm whether { $target } was added. Check Core's machine list. Spaceport will not send another add request this run. Restarting Spaceport does not prove the outcome.
add-device-herdr = Herdr 2
add-device-rex = Rex
add-device-rex-address = Rex address
add-device-rex-placeholder = https://host.example.ts.net, local or user@host
add-device-rex-label-placeholder = The Rex address
add-device-rex-intro = Use a Tailscale HTTPS address, local for this computer, or an SSH target. Terminal input is shared.
add-device-rex-invalid = Enter a Tailscale HTTPS address, local, a Unix socket or an SSH target.
add-device-rex-busy = Wait for the current Rex connection attempt to finish.
add-device-rex-failed = Could not verify the Rex connection. Check the address, server and access.
add-device-rex-store = Could not save the device. Check the label, saved host and Spaceport state directory.
add-device-rex-duplicate = This Rex host is already saved. Connect from Devices.
add-device-rex-load = Could not read saved Rex devices.
add-device-rex-connect = Connect
add-device-rex-disconnect = Disconnect
add-device-rex-empty = No saved Rex devices.
# A saved device the app opened at launch could not be reached. Its Connect
# stays in Devices; only a device that verified before retries by itself.
add-device-rex-startup-failed = Could not open { $device } at startup. Connect it again from Devices.

# A saved Rex device's own panel, opened from the picker. Its name is a label:
# the address under it is the identity, and renaming never changes it.
add-device-rex-manage = Manage { $device }
add-device-rex-manage-title = Manage saved device
add-device-rex-label-invalid = Use a name without control characters, up to 128 characters.
add-device-rex-label-taken = Another saved device already uses this name.
add-device-rex-missing = That device is already gone. Close this panel and open Devices again.
# A connect answered after the saved record it was started from changed or
# left the catalog (an address moved or a device forgotten while it ran).
add-device-rex-saved-changed = This device's saved record changed while it was connecting. Connect it again from its row.
add-device-rex-proposal-changed = That address answered as a different Rex server or account than the proposal expected. Nothing was saved.
# The address is the identity, so it is changed in its own step and checked
# against the server that answers before anything is saved.
add-device-rex-change-address = Change address…
add-device-rex-address-hint = The name is a label; the address is the identity. A new address is checked against its server before it is saved.
add-device-rex-address-title = Change address
# $device is the saved name. The check has to answer as the same Rex server
# under the same account, or this record is not that device.
add-device-rex-address-note = Spaceport checks the new address before it saves anything: it must answer as the same Rex server under the same account as { $device }. To reach a different server, add it as a new device instead.
add-device-rex-address-taken = Another saved device already uses this address.
add-device-rex-address-connected = A connection is already open at that address. Disconnect it, then change the address again.
add-device-rex-address-changed = That address answered as a different Rex server or account. Nothing was changed; add it as a new device instead.
add-device-rex-address-unreached = Could not check that address. Nothing was changed. Check the address, the server and access.
add-device-rex-address-submit = Verify and save
add-device-rex-address-checking = Verifying…
# The first Connect to a device whose address moved. The move drops the saved
# automatic connection, so this is asked once and answered by the person.
# $device is the saved name and $target the address it answers at now.
add-device-rex-confirm-title = Confirm connection
add-device-rex-confirm-note = Connect { $device } at { $target }? This device's address moved, so Spaceport turned its automatic connection off. Nothing is dialled until you answer, and this answer is kept for the next Connect.
# Refusing to switch a device back on before the Connect the move left is
# answered. The move turned it off; turning it on again would let the next
# launch be the thing that acts on the move.
add-device-rex-confirm-automatic = Answer this device's next Connect first: its address moved, so Spaceport asks before it connects by itself.
# The answer named a move the device has since made again: the ask is redrawn
# on the record as the catalog holds it now, and the person answers the move
# they can see (#1469).
add-device-rex-confirm-stale = The device moved again while the question was open. Check its address and answer again.
# The renewed ask matches more than one saved record by its verified identity:
# which record the question was about cannot be told, so the ask says so
# instead of picking one (#1469).
add-device-rex-confirm-ambiguous = More than one saved device now matches this device's identity. Close this panel and connect the right one from Devices.
add-device-rex-auto-badge = Automatic
# A saved Rex device's roster named the server it talks to, and the api
# revision Spaceport connected on. Absent until a roster is read.
add-device-rex-version = version { $version } · api { $revision }
# The mark beside a version nobody in this app checked. The device connects
# the same way: it never blocks a Connect and never changes its state.
add-device-rex-untested = untested
# What that mark means, on hover and to a screen reader. $revision is the api
# revision Spaceport connected on.
add-device-rex-untested-note = Nobody has checked this Rex version yet. Spaceport connected on API revision { $revision }.
# A switch: whether Spaceport may open this saved device at all. A disabled
# device stays in the list and is never connected, retried or restored.
add-device-rex-enabled = Enabled
add-device-rex-enabled-note = A disabled device stays in this list, and a launch, a retry and a restart leave it closed until it is enabled again. Its automatic connection is paused rather than turned off. Switching it off ends a connection that is open now; the Rex server and the shells running there keep going.
# A switch: whether Spaceport opens this device by itself instead of only when
# asked. The launch's own connect reads it; the choice is saved per device here.
add-device-rex-automatic = Connect automatically
add-device-rex-automatic-note = Spaceport keeps this choice with the saved device. Every device saved before it starts off, so nothing begins connecting by itself.
add-device-rex-move-up = Move up
add-device-rex-move-down = Move down
add-device-rex-order = { $index } of { $count }
add-device-rex-forget = Forget device…
add-device-rex-forget-hint = Removing a device here never stops its Rex server or the shells running on it.
add-device-rex-forget-title = Forget device
# Confirming removal. $device is its name and $target its address.
add-device-rex-forget-note = Forget { $device } ({ $target })? It leaves this Spaceport: the saved entry, its automatic connection and any reconnect stop, and a view showing it detaches. The Rex server and the shells running there keep going.
add-device-rex-forget-submit = Forget device
add-device-rex-forgetting = Forgetting…
# The saved presets, shown beside the saved devices in Devices. A preset is
# read-only here: creating or editing one is the CLI's.
add-device-rex-presets = Presets
add-device-rex-presets-reading = Reading presets…
add-device-rex-presets-empty = No presets yet. Add one with `spaceport rex preset add NAME --device DEVICE`.
add-device-rex-presets-load = Could not read saved Rex presets.
add-device-rex-presets-schema = These presets were written by another version of Spaceport.
# One preset row's short count of what it asks for. $count is a number of steps
# this client cannot create.
add-device-rex-presets-supported = all steps supported
add-device-rex-presets-unsupported = { $count } steps unsupported
add-device-rex-presets-problem = problem: { $problem }
# A preset row's dim detail: the device it binds, the directory it names, how
# its panes are laid out and how many steps it asks for.
add-device-rex-presets-detail = { $device } · { $directory } · { $layout } · { $steps } steps
add-device-rex-presets-none = (none)
add-device-rex-presets-layout-single = single
add-device-rex-presets-layout-columns = columns ×{ $panes }
add-device-rex-presets-layout-rows = rows ×{ $panes }
# The resolved preview of the one open preset, under the list: what it would do
# and where. Arguments stay a count and environment variables stay names.
add-device-rex-presets-field-device = Device
add-device-rex-presets-field-directory = Directory
add-device-rex-presets-field-agent = Agent
add-device-rex-presets-field-arguments = Arguments
add-device-rex-presets-field-environment = Environment
add-device-rex-presets-field-layout = Layout
add-device-rex-presets-preview-device = { $device } · { $target }
add-device-rex-presets-preview-unresolved = no saved device
add-device-rex-presets-preview-arguments = { $count } arguments
add-device-rex-presets-preview-environment = { $names } · names only
# The plan's steps, which the preview names as small wire words.
add-device-rex-presets-step-workspace = Start one default shell
add-device-rex-presets-step-directory = Open the project directory
add-device-rex-presets-step-agent = Start the agent in one pane
add-device-rex-presets-step-arguments = Pass the agent its arguments
add-device-rex-presets-step-environment = Set the environment names
add-device-rex-presets-step-layout = Split the workspace into panes
# An unsupported step and the reason this client cannot create it.
add-device-rex-presets-step-reason = { $step } — { $reason }
add-device-rex-presets-launch = Launch
add-device-rex-presets-launch-note = Runs the same launch as the CLI
# Launch stays visible and says why it is off: a step this client cannot
# create, or a binding that resolved to no single saved device.
add-device-rex-presets-launch-off = Launch is off: { $reason }
add-device-rex-presets-launch-unresolved = Launch is off: this preset names no single saved device
add-device-target = SSH target
add-device-label = Label (optional)
add-device-session = Remote session (optional)
add-device-submit = Add device
add-device-submit-checking = Checking…
add-device-rex-detached = The device was detached before it finished opening
