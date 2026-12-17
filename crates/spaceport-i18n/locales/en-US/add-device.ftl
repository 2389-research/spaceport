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
add-device-rex-window = Use a single Spaceport window to connect Rex.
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
add-device-rex-auto-badge = Automatic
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
add-device-target = SSH target
add-device-label = Label (optional)
add-device-session = Remote session (optional)
add-device-submit = Add device
add-device-submit-checking = Checking…
