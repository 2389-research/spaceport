# What this client can do with one saved Rex device right now, in the device's
# own panel in Devices. The abilities themselves come from the same call
# `spaceport rex doctor` reports, so the two never disagree.

# Above the list: what Spaceport can do with this device now.
rex-abilities-heading = WHAT SPACEPORT CAN DO WITH THIS DEVICE NOW
# The actions offered now. $actions is their names joined by
# rex-abilities-list, each one rex-abilities-action-*.
rex-abilities-can = Can { $actions }
# One action this client refuses, and the one proof it is missing. $actions is
# the refused actions sharing that proof, joined by rex-abilities-list, and
# $reason is one rex-abilities-why-* message.
rex-abilities-refused = { $actions }: { $reason }
# Separates two names in a list the messages above take as one argument.
rex-abilities-list = {", "}

# Action names, as what a person can do with the device.
rex-abilities-action-observe = observe
rex-abilities-action-screens = read screens
rex-abilities-action-input = type
rex-abilities-action-resize = resize
rex-abilities-action-history = scroll back
rex-abilities-action-create = create a session

# The proof a refused action is missing. Each stands alone when every action
# is refused, so each reads as a sentence about the device.
rex-abilities-why-no-roster = not connected yet
rex-abilities-why-stale-roster = its session list is stale
rex-abilities-why-no-sample = no pane screen yet
rex-abilities-why-no-attachment = typing is not attached
