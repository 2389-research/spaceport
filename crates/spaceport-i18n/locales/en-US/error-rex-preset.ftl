# A preset problem names the field or the step that is wrong. Saved device
# names and agent names are data, passed as placeholders.

error-rex-preset-name = Use 1 to 64 characters for the preset name, with no controls
error-rex-preset-device = Use 1 to 256 characters for the saved device, with no controls
error-rex-preset-directory = Use an absolute project directory of at most 4096 characters, with no controls, `.` or `..`
error-rex-preset-agent = Use an agent name or path of at most 256 characters, with no controls
error-rex-preset-argument = Argument { $index } has a control character or is longer than 4096 bytes
error-rex-preset-arguments = Use at most 64 arguments
error-rex-preset-environment = Environment reference { $index } must be a name such as PATH, never a value
error-rex-preset-environment-count = Use at most 64 environment references
error-rex-preset-layout = A split pane layout needs 2 to 8 panes
error-rex-preset-stale-device = No saved Rex device answers to { $device }
error-rex-preset-ambiguous-device = More than one saved Rex device answers to { $device }
error-rex-preset-unsupported-directory = Rex revision 31 cannot open a workspace in a project directory yet
error-rex-preset-unsupported-agent = Rex revision 31 cannot start an agent with this preset yet
error-rex-preset-unsupported-arguments = Rex revision 31 cannot pass agent arguments from a preset yet
error-rex-preset-unsupported-environment = Rex revision 31 cannot set environment references from a preset yet
error-rex-preset-unsupported-layout = Rex revision 31 cannot create a split layout from a preset yet
error-rex-preset-conflict = A preset with that name already exists
error-rex-preset-limit = The preset list is full
error-rex-preset-missing = That preset is gone
error-rex-preset-schema = This Spaceport reads preset schema { $expected }, not { $found }
error-rex-preset-unsafe-path = Presets need a private Spaceport state file
