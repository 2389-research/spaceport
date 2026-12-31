# `spaceport deck`: the opt-in Stream Deck+ starter profile Decker reads, and
# what preview, install and uninstall say about the files they touch.

deck-already-installed = A Spaceport deck profile is already recorded at { $config }. Run `spaceport deck uninstall` there first, so its backup is not replaced by a second install.
deck-app-missing = The Spaceport executable { $app } was not found. Pass --app PATH to the build the deck's button should run.
deck-feature-missing = { $app } does not offer `ui panel overview`, so its Overview button would do nothing. Use a Spaceport build that has it (`spaceport ui --help` lists the panel command).
deck-destination = { $path } is in the way: it exists and is not a file. Move it aside and try again.
deck-no-home = The home directory is not set, so Decker's config path is unknown. Pass --config PATH.
deck-io = Could not { $action } { $path }: { $reason }
deck-not-installed = No Spaceport deck profile is recorded at { $config }: there is nothing to restore.
deck-windows-unreadable = { $app } answered `window list --json` with something that is not a list of windows, so the button cannot name one. Pass --window ID.
deck-windows-unavailable = { $app } did not answer `window list`: is Spaceport running? Start it and retry, or pass --window ID from `spaceport window list`.
deck-window-none = No Spaceport window is open for the Overview button to bind to. Start Spaceport and open a window, or pass --window ID.
deck-window-many = Spaceport has { $count } windows open and none active. Pass --window ID from `spaceport window list` to pick the one the deck opens.
deck-orphan-backup = An earlier install left { $backup } without a record, so Spaceport will not replace { $config } over it. Copy the backup back to the config path, or delete the backup, and try again.
deck-preview-title = Spaceport deck profile preview: nothing was written.
deck-preview-write = Would write { $config } with one Overview button for window { $window } of { $app }.
deck-preview-backup = Would keep the existing Decker config byte-for-byte as { $backup }.
deck-preview-fresh = There is no Decker config there yet, so nothing would be backed up.
deck-preview-run = Run Decker on it with: decker run --config { $config }
deck-installed = Installed the Spaceport deck profile at { $config } with one Overview button for window { $window } of { $app }.
deck-installed-backup = The existing Decker config was kept byte-for-byte as { $backup }.
deck-installed-fresh = There was no Decker config there before, so there was nothing to back up.
deck-installed-run = Run Decker on it with: decker run --config { $config }
deck-restored = Restored { $config } from { $backup } byte-for-byte and removed the Spaceport deck profile record.
deck-removed = Removed the Spaceport deck profile at { $config }: there was no earlier config to restore.
deck-conflict-title = The Decker config at { $config } changed since Spaceport installed it. It was kept as it is.
deck-conflict-backup = The config from before the install is still at { $backup }; compare the two and copy back by hand if you want it.
deck-conflict-fresh = There was no Decker config before the install, so there is no backup to restore.
