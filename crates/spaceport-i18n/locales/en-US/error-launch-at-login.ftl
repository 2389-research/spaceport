# Why launch at login could not be turned on or off.
# spaceport-launcher.exe is a file name; the rest is macOS's own answer.

# $path is where the launcher should be.
error-launch-at-login-no-launcher = Launch at login needs spaceport-launcher.exe beside the app, at { $path }
error-launch-at-login-current-exe = Could not find the running executable
# $operation is what failed on the startup entry in the registry.
error-launch-at-login-registry = { $operation ->
    [open] Could not open the startup entry
    [read] Could not read the startup entry
    [write] Could not write the startup entry
   *[remove] Could not remove the startup entry
}
error-launch-at-login-too-old = Launch at login needs macOS 13 or later
error-launch-at-login-unavailable = The system did not answer about the login item
# $reason is what the system said, when it says.
error-launch-at-login-add-refused = The system refused to add the login item: { $reason }
error-launch-at-login-remove-refused = The system refused to remove the login item: { $reason }
