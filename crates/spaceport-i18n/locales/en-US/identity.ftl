# The session identity badge's own words: the one tooltip it shows and the
# sentence it says when the pane has no room for the size the reader asked for.
# The commands that fold, hide, show and reveal it are named in commands.ftl.

## The tooltip, after the pointer has rested on the badge. Each line states one
## fact of the identity the badge draws.

identity-tooltip-host = Host { $host }
identity-tooltip-tab = Tab { $tab }
identity-tooltip-code = Code { $code }
identity-tooltip-status = Status { $status }
identity-tooltip-action = Click to fold or expand this session’s badge

## IN-02: an expansion the pane is too small for keeps the compact tab and says
## why, and a second activation of the same control cancels the request.

identity-fold-explain = Expand the pane to show the full badge.
