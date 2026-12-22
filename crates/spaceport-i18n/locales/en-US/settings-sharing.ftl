# Settings > Sharing: this instance's presence switch and ticket, and the peer
# claims a poll stands on. Counts only, read-only. The page's heading and lead
# are in settings.ftl.

## The page's sections, the switch, and the off state.

settings-sharing-section-instance = This instance
settings-sharing-section-peers = Peers you dial
settings-sharing-off = Sharing is off. Nothing is published and no peer is read.

## Sharing is on: this instance's status row and its ticket.

settings-sharing-status = Sharing · counts only · read-only · instance { $instance }
settings-sharing-ticket = Your ticket
settings-sharing-ticket-note = for this launch
settings-sharing-ticket-not-ready = This launch’s ticket is not ready yet.
settings-sharing-copy = Copy

## Peers you dial: the ticket field, its button, and the read-only stance.

settings-sharing-paste-placeholder = Paste a peer's ticket
settings-sharing-add = Add
settings-sharing-refused = Could not add peer: { $error }
settings-sharing-read-only = Read-only: a peer shows the key it signed its counts with — never a name, pane, path or command. Nothing here can connect to, type into or change a peer.

## One peer's standing claim, as a row draws it. The counts name no status at
## zero, as the CLI's own row does.

settings-sharing-chip-claimed = claimed presence · counts only · read-only
settings-sharing-counts = sessions { $sessions } · agents { $agents }
settings-sharing-counts-states = sessions { $sessions } · agents { $agents } · { $states }
settings-sharing-working = working { $count }
settings-sharing-blocked = blocked { $count }
settings-sharing-done = done { $count }
settings-sharing-idle = idle { $count }
settings-sharing-unknown-agents = unknown { $count }
settings-sharing-renews = renews before { $seconds } s

## A lapsed claim: muted, never a claim row.

settings-sharing-chip-expired = expired · left out
settings-sharing-lapsed-seconds = last claimed { $seconds } s ago
settings-sharing-lapsed-minutes = last claimed { $minutes } { $minutes ->
    [one] minute
   *[other] minutes
} ago
settings-sharing-none-claiming = No peer is claiming presence right now.

## The peer poll did not answer, or could not run. It never reads as zero
## peers: the count is the peers the poll could not reach.

settings-sharing-unknown-title = Unknown — { $count ->
    [0] the local network check could not run
    [one] { $count } peer could not be reached
   *[other] { $count } peers could not be reached
}
settings-sharing-unknown-note = A peer that cannot be reached is not listed as zero peers. The next poll tries again on its own.

## macOS Local Network privacy refused this process: its own state, with the
## way to fix it.

settings-sharing-denied-title = Local network access is off for Spaceport — Denied
settings-sharing-denied-note = macOS is not letting Spaceport reach the local network, so no peer can be checked. The list is unknown, not empty.
settings-sharing-open-settings = Open System Settings

## Nothing claimed and nothing lapsed: a quiet line, never a zero count.

settings-sharing-no-peers = No peers yet.

## The switch row's title and description, which search matches too.

settings-sharing-enabled = Share this instance's presence
settings-sharing-enabled-description = Publishes a signed record of your session and agent counts and renews it before 90 seconds pass. Off by default.
