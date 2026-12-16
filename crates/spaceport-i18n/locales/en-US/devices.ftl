# The sidebar's device footer, the device picker and the Windows jump list.

# A task in the Windows jump list. $name is the saved device's name.
devices-jump-list-show = Show { $name }

# Shown where Add Device cannot open.
devices-unavailable-socket = Device setup is unavailable with an explicit socket.
devices-unavailable-development = Device setup is unavailable with a development catalog.
# The footer's Settings button, with the key that opens Settings.
devices-settings = Settings
devices-settings-shortcut = Settings ({ $shortcut })
devices-all = All Devices
# How many devices the sidebar lists, when the user picked several.
devices-picked = { $count } Devices
# What a screen reader calls the picker button. $device is the picked
# device's name, or "All Devices".
devices-picker-connected = Devices: { $device }, connected
devices-picker-disconnected = Devices: { $device }, disconnected
devices-hosts = { $count ->
        [one] { $count } host
       *[other] { $count } hosts
    }
# The device scope and session picker apply to Herdr 1.
devices-heading = Herdr 1
devices-ssh = SSH · { $target }
devices-local = Local · { $target }
devices-local-default = Local
devices-tailscale = Tailscale HTTPS · { $target }
devices-add-methods = SSH, Tailscale or local
devices-multi-select-macos = ⌘-click or Space for several
devices-multi-select = Ctrl-click or Space for several
devices-all-detail = { $count ->
        [one] { $count } device · { $connected } connected
       *[other] { $count } devices · { $connected } connected
    }
devices-this-device = This device
# A device row's detail: where it is, then its state, such as online.
devices-row-detail = { $place } · { $state }
devices-add = Add Device…
# The chip on a device row that unfolds its sessions. $device is the device's name.
devices-sessions-toggle = Sessions on { $device }
# The heading over passive agent activity.
devices-activity-heading = AGENT ACTIVITY · 2 H
# Opens the Devices overview.
devices-activity-overview = Overview
devices-activity-working = { $count } working
devices-activity-blocked = { $count } blocked
