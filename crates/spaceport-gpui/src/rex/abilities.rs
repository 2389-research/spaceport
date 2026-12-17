// ABOUTME: Say what this client can do with one Rex device now, and the proof each refused action lacks.
// ABOUTME: Read the doctor's own abilities, so a device's panel and `rex doctor` cannot disagree.
use crate::i18n::fl;
use spaceport_control_protocol::protocol::rex::{Ability, Action, Refusal};

/// What one device's abilities read as: the actions this client offers now,
/// and one line per missing proof naming the actions it blocks.
pub(crate) struct Lines {
    /// The actions offered now, in catalog order.
    pub(crate) can: Vec<String>,
    /// One line per missing proof, in the order its first action appears.
    pub(crate) refused: Vec<String>,
}

/// The lines a device shows under its row. Refused actions are grouped by the
/// proof they share, so the reason is written once instead of once per action.
/// A device that offers nothing shows its reason alone: it names no action
/// because it blocks every one of them.
pub(crate) fn lines(abilities: &[Ability]) -> Lines {
    let mut can = Vec::new();
    let mut groups: Vec<(Refusal, Vec<String>)> = Vec::new();
    for ability in abilities {
        let Some(refusal) = ability.refusal else {
            can.push(action(ability.action));
            continue;
        };
        match groups.iter_mut().find(|(seen, _)| *seen == refusal) {
            Some((_, blocked)) => blocked.push(action(ability.action)),
            None => groups.push((refusal, vec![action(ability.action)])),
        }
    }
    let separator = fl!("rex-abilities-list");
    let nothing = can.is_empty();
    let refused = groups
        .into_iter()
        .map(|(refusal, blocked)| {
            let reason = reason(refusal);
            if nothing {
                reason
            } else {
                fl!(
                    "rex-abilities-refused",
                    actions = blocked.join(&separator),
                    reason = reason
                )
            }
        })
        .collect();
    Lines { can, refused }
}

/// One action's name in the panel, as the object of "can".
fn action(action: Action) -> String {
    match action {
        Action::Observe => fl!("rex-abilities-action-observe"),
        Action::Screens => fl!("rex-abilities-action-screens"),
        Action::Input => fl!("rex-abilities-action-input"),
        Action::Resize => fl!("rex-abilities-action-resize"),
        Action::History => fl!("rex-abilities-action-history"),
        Action::Create => fl!("rex-abilities-action-create"),
    }
}

/// Why an action is refused, in the words of the proof it is missing.
fn reason(refusal: Refusal) -> String {
    match refusal {
        Refusal::NoRoster => fl!("rex-abilities-why-no-roster"),
        Refusal::StaleRoster => fl!("rex-abilities-why-stale-roster"),
        Refusal::NoSample => fl!("rex-abilities-why-no-sample"),
        Refusal::NoAttachment => fl!("rex-abilities-why-no-attachment"),
    }
}

#[cfg(test)]
mod tests;
