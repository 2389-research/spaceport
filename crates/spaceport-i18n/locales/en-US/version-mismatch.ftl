# The notice that a Herdr daemon refused this app's handshake. $place is
# "local" for this device, or "host" for an SSH or WSL device named $host.
# $version is the daemon's version. The command to run, `herdr update`, is
# shown beside the text.
# $app is the client product name.

version-mismatch-daemon-title = Herdr needs an update
version-mismatch-client-title = { $app } needs an update
version-mismatch-daemon-old = { $place ->
        [local] The Herdr daemon on this device (version { $version }) is too old for this app. Run this command in a terminal; the app reconnects once the updated daemon is running.
       *[host] The Herdr daemon on { $host } (version { $version }) is too old for this app. Run this command on { $host }; the app reconnects once the updated daemon is running.
    }
# Releases before the endpoint protocol report no version; $minimum is the
# oldest Herdr this app works with.
version-mismatch-daemon-silent = { $place ->
        [local] The Herdr daemon on this device did not answer this app's handshake. This app needs Herdr { $minimum } or newer. Run this command in a terminal; the app reconnects once the updated daemon is running.
       *[host] The Herdr daemon on { $host } did not answer this app's handshake. This app needs Herdr { $minimum } or newer. Run this command on { $host }; the app reconnects once the updated daemon is running.
    }
version-mismatch-client-old = { $place ->
        [local] The Herdr daemon on this device (version { $version }) is newer than this app supports. Update this app to connect.
       *[host] The Herdr daemon on { $host } (version { $version }) is newer than this app supports. Update this app to connect.
    }
version-mismatch-client-old-unknown = { $place ->
        [local] The Herdr daemon on this device is newer than this app supports. Update this app to connect.
       *[host] The Herdr daemon on { $host } is newer than this app supports. Update this app to connect.
    }
# The connection dialled a socket path that is not a session's herdr-client.sock,
# so the refusal may be the wrong socket rather than an old daemon: `herdr status
# server` prints a session's own herdr.sock beside the client one this app needs.
version-mismatch-other-socket = The socket this window dialled may be the wrong one. `herdr status server` prints a session's herdr.sock, which this app cannot attach to; use the herdr-client.sock beside it.
# $command is the command copied to the clipboard.
version-mismatch-copied = Copied `{ $command }`
version-mismatch-copy = Copy Command
# The primary action off macOS, where no in-app updater exists and a release
# page is the only update route.
version-mismatch-open-releases = Open the Releases Page
version-mismatch-dismiss = Dismiss
