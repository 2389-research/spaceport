# What Rex says about a saved program after a restart, in the pane details page
# and `spaceport rex doctor`. One report words both, so they cannot disagree.
# Every resume claim says expected and never promises a program will come back.

# The page's own name, and what it lists.
resume-details-title = Pane details
# $count is how many terminals the workspace holds, $workspace its own label.
resume-details-subtitle = { $count ->
    [one] One terminal in { $workspace } · resume states from Rex
   *[other] { $count } terminals in { $workspace } · resume states from Rex
}
# Shown while the workspace's records are still being read.
resume-reading = Reading this workspace’s resume records…
# What Spaceport dropped of the reply, so a reader knows a record is not a
# command: the command, what the program reported and its paths never arrive.
resume-details-privacy = Privacy: Rex also sent a saved command and paths. Spaceport keeps the program name, trust and reason only — command and paths never reach the window, logs or CLI.

# The three answers, as a terminal's row and its detail name them.
resume-state-expected = Expected to resume
resume-state-shell = Will return as a shell
resume-state-unknown = Unknown

# Under the state: what it means, and the line that keeps "expected" from
# reading as a promise. $program is the program the saved record names.
resume-expected-body = A saved record is chosen and trusted. Rex would restore { $program } after a restart — expected, not promised.
resume-expected-note = Rex treats resume as a hint: a restart, a changed rule or a busy program can still change the outcome.
resume-shell-body = A saved record exists, but Rex would not restore it.
# $reason is one resume-reason-* message.
resume-shell-reason = Reason: { $reason }
resume-shell-note = Rex may still restore it through a detection rule — this does not promise that it won’t resume.
# Unknown never says a program will not resume.
resume-unknown-note = A program can also resume through a detection rule without reporting, so this does not mean it will not resume.

# Why Rex would not restore a saved record, in plain words.
resume-reason-untrusted = The rule that saved it no longer trusts it.
resume-reason-not-chosen = Another saved record is the one Rex would run.
resume-reason-rule-gone = No rule matches this pane any more.
resume-reason-changed = The saved command changed after it was saved.
resume-reason-unknown = Rex gave a reason this Spaceport does not recognise yet.

# Why there is no answer for a terminal at all.
resume-why-no-record = No saved record for this terminal.
resume-why-read-failed = Spaceport couldn’t read this terminal’s record.
resume-why-no-method = This server has no program_resume_records method.
