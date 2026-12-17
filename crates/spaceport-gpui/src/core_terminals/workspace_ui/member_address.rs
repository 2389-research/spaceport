//! The Core address a stored group member names, and the machine it sits on.
//! Core spells an address with a machine's name, which a rename reassigns, so
//! a member is followed by the permanent id its ref kept.

use super::super::workspace_document::TerminalRef;
use spaceport_core_client::wire::MachineView;

/// Where a stored member's terminal is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum MemberAddress {
    /// The address Core spells for the member's terminal now.
    Current(String),
    /// Core's catalog omits the machine the ref kept an id for, so Core's
    /// name for that machine is unknown. Opening by the stored name could
    /// reach another machine that took it.
    MachineGone,
}

/// Resolves `member`'s address against the machine catalog Core reports.
pub(super) fn resolve(member: &TerminalRef, machines: Option<&[MachineView]>) -> MemberAddress {
    let Some(machine_id) = member.machine_id.as_deref() else {
        // Stored before Core's catalog named permanent ids: the address is the
        // only name the ref has for the machine it was added on.
        return MemberAddress::Current(member.terminal_id.clone());
    };
    match machine_name(machine_id, machines) {
        Some(name) => MemberAddress::Current(format!("{name}/{}", member.local_id())),
        None => MemberAddress::MachineGone,
    }
}

/// The permanent id of the machine an address's prefix names: what a member
/// ref stores so a later rename cannot point it at another machine. A prefix
/// no machine answers to, or one two machines share, yields `None`.
pub(super) fn permanent_id(address: &str, machines: Option<&[MachineView]>) -> Option<String> {
    let (name, _) = address.split_once('/')?;
    let mut named = machines?
        .iter()
        .filter(|view| view.machine.name == name)
        .map(|view| view.machine.id.clone());
    let only = named.next()?;
    named.next().is_none().then_some(only)
}

fn machine_name<'a>(machine_id: &str, machines: Option<&'a [MachineView]>) -> Option<&'a str> {
    machines?
        .iter()
        .find(|view| view.machine.id == machine_id)
        .map(|view| view.machine.name.as_str())
}

#[cfg(test)]
mod tests;
