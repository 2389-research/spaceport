//! Applies one Spaceport grouping edit against Core's versioned document.
//! Callers run this blocking operation on a worker, never the UI thread.

mod error;

pub(in crate::core_terminals) use error::{Error, Result};

use super::{Document, NAME, VersionedDocument, Workspace};
use spaceport_core_client::{Core, Method};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::core_terminals) enum Edit {
    // keep-sorted start
    AddMember {
        id: Uuid,
        core_id: String,
        terminal_id: String,
        /// The permanent id of the machine `terminal_id` names, when Core's
        /// catalog reported one.
        machine_id: Option<String>,
    },
    Archive {
        id: Uuid,
        archived: bool,
    },
    Create {
        id: Uuid,
        label: String,
    },
    Delete {
        id: Uuid,
    },
    MoveMember {
        /// The group that counts the member now.
        from: Uuid,
        /// The group it lands in.
        to: Uuid,
        core_id: String,
        terminal_id: String,
        /// The member's permanent machine id, carried so the move does not
        /// drop the identity the ref kept.
        machine_id: Option<String>,
    },
    RemoveMember {
        id: Uuid,
        core_id: String,
        terminal_id: String,
    },
    Rename {
        id: Uuid,
        label: String,
    },
    // keep-sorted end
}

/// The workspace positions an edit's meaning depends on: the one record it
/// changes, or, for a move, the record it takes the member from and the one
/// it gives it to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Positions {
    One(Uuid),
    Two { from: Uuid, to: Uuid },
}

impl Positions {
    /// In the order a refusal should name: a move's source before its
    /// destination.
    fn ids(self) -> impl Iterator<Item = Uuid> {
        let (first, second) = match self {
            Self::One(id) => (Some(id), None),
            Self::Two { from, to } => (Some(from), Some(to)),
        };
        [first, second].into_iter().flatten()
    }
}

impl Edit {
    fn positions(&self) -> Positions {
        match self {
            Self::MoveMember { from, to, .. } => Positions::Two {
                from: *from,
                to: *to,
            },
            Self::Create { id, .. }
            | Self::AddMember { id, .. }
            | Self::Rename { id, .. }
            | Self::Archive { id, .. }
            | Self::RemoveMember { id, .. }
            | Self::Delete { id } => Positions::One(*id),
        }
    }

    /// The refusals an edit answers before the document is read or written.
    fn check(&self) -> Result<()> {
        match self {
            Self::MoveMember { from, to, .. } if from == to => Err(Error::SameWorkspace),
            _ => Ok(()),
        }
    }

    fn change(&self, document: &mut Document) -> super::Result<()> {
        match self {
            Self::AddMember {
                id,
                core_id,
                terminal_id,
                machine_id,
            } => document.add_member(*id, core_id, terminal_id, machine_id.as_deref()),
            Self::Create { id, label } => document.create(*id, label),
            Self::Rename { id, label } => document.rename(*id, label),
            Self::Archive { id, archived } => document.archive(*id, *archived),
            Self::Delete { id } => document.delete(*id),
            Self::MoveMember {
                from,
                to,
                core_id,
                terminal_id,
                machine_id,
            } => {
                // Remove first, so a fence that broke at the source reports the
                // member the user named as missing there, rather than as a
                // duplicate at the destination they also named.
                document.remove_member(*from, core_id, terminal_id)?;
                document.add_member(*to, core_id, terminal_id, machine_id.as_deref())
            }
            Self::RemoveMember {
                id,
                core_id,
                terminal_id,
            } => document.remove_member(*id, core_id, terminal_id),
        }
    }

    /// The position whose record moved since `base`, if any. `None` means the
    /// rebase is safe and the edit still means what it meant.
    fn conflict(&self, base: &Document, latest: &Document) -> Option<Uuid> {
        let closing = matches!(self, Self::Create { .. });
        self.positions().ids().find(|id| {
            let before = record(base, *id);
            let after = record(latest, *id);
            if closing {
                after.is_some()
            } else {
                before != after
            }
        })
    }
}

fn record(document: &Document, id: Uuid) -> Option<&Workspace> {
    document.workspaces().iter().find(|item| item.id == id)
}

/// Reads the local Spaceport document, including Core's CAS version.
pub(in crate::core_terminals) fn read(core: &Core) -> Result<VersionedDocument> {
    Ok(VersionedDocument::read(core.doc_get(NAME, None)?)?)
}

/// Commits one edit. A definite version conflict gets one rebase, while every
/// workspace the edit names still reads as it did. A timed-out write carries
/// the version it tried, including after a rebase.
pub(in crate::core_terminals) fn apply(
    core: &Core,
    base: VersionedDocument,
    edit: &Edit,
) -> Result<VersionedDocument> {
    apply_with(
        base,
        edit,
        || read(core),
        |value, version| core.doc_set(NAME, value, version, None),
    )
}

fn apply_with(
    base: VersionedDocument,
    edit: &Edit,
    mut read_latest: impl FnMut() -> Result<VersionedDocument>,
    mut write: impl FnMut(
        &serde_json::Value,
        u64,
    ) -> std::result::Result<u64, spaceport_core_client::Error>,
) -> Result<VersionedDocument> {
    edit.check()?;
    let mut desired = base.value.clone();
    edit.change(&mut desired)?;
    match write(&desired.write()?, base.version) {
        Ok(version) => Ok(VersionedDocument {
            version,
            value: desired,
        }),
        Err(error) if is_conflict(&error) => {
            let latest = read_latest()?;
            if let Some(changed) = edit.conflict(&base.value, &latest.value) {
                return Err(Error::Changed(changed));
            }
            let mut merged = latest.value;
            edit.change(&mut merged)?;
            match write(&merged.write()?, latest.version) {
                Ok(version) => Ok(VersionedDocument {
                    version,
                    value: merged,
                }),
                Err(error) if is_conflict(&error) => Err(Error::Conflict),
                Err(error) => Err(write_error(latest.version, error)),
            }
        }
        Err(error) => Err(write_error(base.version, error)),
    }
}

fn write_error(version: u64, error: spaceport_core_client::Error) -> Error {
    // A malformed success or an internal refusal can follow a committed CAS.
    // Only outbound failures and Core's pre-write refusals are definite.
    let definite = match &error {
        spaceport_core_client::Error::Busy
        | spaceport_core_client::Error::Frame(_)
        | spaceport_core_client::Error::Json(_)
        | spaceport_core_client::Error::Unsupported(_) => true,
        spaceport_core_client::Error::Refused {
            kind: Some(kind), ..
        } if kind == "conflict" || kind == "invalid_params" => true,
        _ => false,
    };
    if definite {
        Error::Core(error)
    } else {
        Error::WriteUnknown {
            version,
            source: error,
        }
    }
}

fn is_conflict(error: &spaceport_core_client::Error) -> bool {
    matches!(
        error,
        spaceport_core_client::Error::Refused {
            method: Method::DocSet,
            kind: Some(kind),
            ..
        } if kind == "conflict"
    )
}

#[cfg(test)]
mod tests;
