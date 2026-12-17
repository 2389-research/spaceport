//! Usage text for every control command.
use crate::cli::control::FAMILIES;

const COMMON: &str = "\
Panes belong to their runtime's own CLI, not to these commands: `herdr` for a
Herdr 1 workspace, tab, pane, agent or scrollback (`herdr pane read`), and
`hc`, the herdr-core runtime CLI, for a herdr-core (Core) terminal (`hc ls`,
`hc read`, `hc send`).

Every command accepts --json, printing one JSON document (`events --follow`
and `rex watch` write one object per line instead), and --window ID, acting in
that window
(IDs come from `window list`); a command about the whole app, such as `status`
or `caffeine`, only checks that the window is there. By default a command acts
in the window showing the caller's workspace (HERDR_WORKSPACE_ID), and exits 5
when no window shows it; outside Herdr, in the frontmost window.
Exit status: 0 done, 1 refused, 2 invalid arguments, 3 Spaceport not running,
4 nothing yet (no notes, no events, no chat panes, no ports, no log, a key not
set, or the wait not met), 5 not found, 6 busy (a dialog is open), 7 timed
out, 8 unsupported on this platform or by this app version.";

/// Usage for one family, or the list of families.
pub(crate) fn usage(name: Option<&str>) -> String {
    match name {
        Some(name) => {
            let usage = FAMILIES
                .iter()
                .find(|family| family.name == name)
                .map_or("", |family| family.usage);
            format!("{usage}\n\n{COMMON}")
        }
        None => {
            let mut text = String::from("spaceport COMMAND ... [--json] [--window ID]\n\n");
            for family in FAMILIES {
                text.push_str(&format!("  {:<14}{}\n", family.name, family.summary));
            }
            text.push_str("\nRun `spaceport COMMAND --help` for one command's usage.\n\n");
            text.push_str(COMMON);
            text
        }
    }
}
