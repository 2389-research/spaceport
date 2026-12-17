//! Spaceport's versioned presentation grouping, stored as an opaque Core document.
//! This module changes view metadata only; terminal processes remain Core-owned.

pub(super) mod edit;
mod error;

pub use error::{Error, Result};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use spaceport_core_client::wire::Doc;
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

const SCHEMA_VERSION: u64 = 1;
const MAX_LABEL_CHARS: usize = 200;
pub(super) const NAME: &str = "spaceport";

#[derive(Clone, Debug)]
pub(super) struct VersionedDocument {
    pub version: u64,
    pub value: Document,
}

impl VersionedDocument {
    pub fn read(doc: Doc) -> Result<Self> {
        Ok(Self {
            version: doc.version,
            value: Document::read(doc.value)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    schema_version: u64,
    workspaces: Vec<Workspace>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    pub id: Uuid,
    pub label: String,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub launch_on: Option<String>,
    #[serde(default)]
    pub members: Vec<TerminalRef>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TerminalRef {
    pub core_id: String,
    pub terminal_id: String,
    /// The permanent id of the machine `terminal_id` names, when Core's catalog
    /// reported one. Core lets a saved machine be renamed, and its name taken
    /// by another machine, so the address alone can name a different machine
    /// later. A ref written before the catalog named ids keeps `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine_id: Option<String>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

impl TerminalRef {
    /// The terminal's own id: what follows the machine in a qualified address.
    pub fn local_id(&self) -> &str {
        local_id(&self.terminal_id)
    }

    /// Whether a terminal on `core_id`, on the machine `machine_id` and
    /// addressed as `terminal_id`, is this member's. Two refs that name the
    /// same permanent machine and local id are one terminal, however Core
    /// spells that machine's name now.
    pub fn same_terminal(
        &self,
        core_id: &str,
        machine_id: Option<&str>,
        terminal_id: &str,
    ) -> bool {
        if self.core_id != core_id {
            return false;
        }
        match (self.machine_id.as_deref(), machine_id) {
            (Some(mine), Some(theirs)) => {
                mine == theirs && self.local_id() == local_id(terminal_id)
            }
            // Without a permanent id on both sides, the address is the whole
            // identity the ref holds.
            _ => self.terminal_id == terminal_id,
        }
    }
}

impl Document {
    /// Core returns null and version zero before this name has been written.
    pub fn read(value: Value) -> Result<Self> {
        if value.is_null() {
            return Ok(Self {
                schema_version: SCHEMA_VERSION,
                workspaces: Vec::new(),
                extra: BTreeMap::new(),
            });
        }
        if let Some(version) = value.get("schema_version").and_then(Value::as_u64) {
            if version > SCHEMA_VERSION {
                return Err(Error::NewerSchema(version));
            }
            if version != SCHEMA_VERSION {
                return Err(Error::UnsupportedSchema(version));
            }
        }
        let document: Self = serde_json::from_value(value)?;
        document.validate()?;
        Ok(document)
    }

    pub fn write(&self) -> Result<Value> {
        Ok(serde_json::to_value(self)?)
    }

    pub fn workspaces(&self) -> &[Workspace] {
        &self.workspaces
    }

    pub fn create(&mut self, id: Uuid, label: &str) -> Result<()> {
        if id.is_nil() {
            return Err(Error::InvalidWorkspaceId);
        }
        validate_label(label)?;
        if self.workspaces.iter().any(|workspace| workspace.id == id) {
            return Err(Error::DuplicateWorkspace(id));
        }
        self.workspaces.push(Workspace {
            id,
            label: label.to_owned(),
            archived: false,
            launch_on: None,
            members: Vec::new(),
            extra: BTreeMap::new(),
        });
        Ok(())
    }

    pub fn rename(&mut self, id: Uuid, label: &str) -> Result<()> {
        validate_label(label)?;
        self.find_mut(id)?.label = label.to_owned();
        Ok(())
    }

    pub fn archive(&mut self, id: Uuid, archived: bool) -> Result<()> {
        self.find_mut(id)?.archived = archived;
        Ok(())
    }

    pub fn add_member(
        &mut self,
        id: Uuid,
        core_id: &str,
        terminal_id: &str,
        machine_id: Option<&str>,
    ) -> Result<()> {
        validate_terminal_ref(core_id, terminal_id, machine_id)?;
        let workspace = self.find_mut(id)?;
        if workspace
            .members
            .iter()
            .any(|member| member.same_terminal(core_id, machine_id, terminal_id))
        {
            return Err(Error::DuplicateTerminalRef);
        }
        workspace.members.push(TerminalRef {
            core_id: core_id.to_owned(),
            terminal_id: terminal_id.to_owned(),
            machine_id: machine_id.map(str::to_owned),
            extra: BTreeMap::new(),
        });
        Ok(())
    }

    pub fn remove_member(&mut self, id: Uuid, core_id: &str, terminal_id: &str) -> Result<()> {
        let workspace = self.find_mut(id)?;
        let Some(index) = workspace
            .members
            .iter()
            .position(|member| member.core_id == core_id && member.terminal_id == terminal_id)
        else {
            return Err(Error::MissingTerminalRef);
        };
        workspace.members.remove(index);
        Ok(())
    }

    pub fn delete(&mut self, id: Uuid) -> Result<()> {
        let Some(index) = self
            .workspaces
            .iter()
            .position(|workspace| workspace.id == id)
        else {
            return Err(Error::MissingWorkspace(id));
        };
        self.workspaces.remove(index);
        Ok(())
    }

    fn find_mut(&mut self, id: Uuid) -> Result<&mut Workspace> {
        self.workspaces
            .iter_mut()
            .find(|workspace| workspace.id == id)
            .ok_or(Error::MissingWorkspace(id))
    }

    fn validate(&self) -> Result<()> {
        let mut ids = HashSet::new();
        for workspace in &self.workspaces {
            if workspace.id.is_nil() {
                return Err(Error::InvalidWorkspaceId);
            }
            if !ids.insert(workspace.id) {
                return Err(Error::DuplicateWorkspace(workspace.id));
            }
            validate_label(&workspace.label)?;
            if workspace
                .launch_on
                .as_deref()
                .is_some_and(|id| !valid_core_id(id))
            {
                return Err(Error::InvalidCoreId);
            }
            let mut members: Vec<&TerminalRef> = Vec::new();
            for member in &workspace.members {
                validate_terminal_ref(
                    &member.core_id,
                    &member.terminal_id,
                    member.machine_id.as_deref(),
                )?;
                // A rename leaves two addresses for one terminal, so the refs
                // are compared by the identity they kept, not by their text.
                if members.iter().any(|prior| {
                    prior.same_terminal(
                        &member.core_id,
                        member.machine_id.as_deref(),
                        &member.terminal_id,
                    )
                }) {
                    return Err(Error::DuplicateTerminalRef);
                }
                members.push(member);
            }
        }
        Ok(())
    }
}

fn validate_label(label: &str) -> Result<()> {
    if label.trim().is_empty()
        || label.chars().count() > MAX_LABEL_CHARS
        || label.chars().any(char::is_control)
    {
        return Err(Error::InvalidLabel);
    }
    Ok(())
}

/// A member's address, plus the permanent id of the machine it names when the
/// catalog reported one. An id is only recorded beside a qualified address,
/// whose prefix spells the machine that id belongs to.
fn validate_terminal_ref(core_id: &str, terminal_id: &str, machine_id: Option<&str>) -> Result<()> {
    if !valid_core_id(core_id) || !valid_terminal_address(terminal_id) {
        return Err(Error::InvalidTerminalRef);
    }
    if machine_id.is_some_and(|id| !valid_core_id(id) || !terminal_id.contains('/')) {
        return Err(Error::InvalidTerminalRef);
    }
    Ok(())
}

fn valid_core_id(id: &str) -> bool {
    !id.trim().is_empty()
        && id.len() <= 128
        && !id.contains('/')
        && !id.chars().any(char::is_control)
}

/// The terminal address Core reported: a local id (`t7`), or a machine's
/// name and the local id running there (`box/t7`). At most one slash, with
/// both sides present.
fn valid_terminal_address(id: &str) -> bool {
    if id.is_empty()
        || id.len() > spaceport_backend::MAX_TERMINAL_ID
        || id.chars().any(char::is_control)
    {
        return false;
    }
    match id.split_once('/') {
        None => true,
        Some((machine, local)) => !machine.is_empty() && !local.is_empty() && !local.contains('/'),
    }
}

fn local_id(terminal_id: &str) -> &str {
    terminal_id
        .split_once('/')
        .map_or(terminal_id, |(_, local)| local)
}

#[cfg(test)]
mod tests;
