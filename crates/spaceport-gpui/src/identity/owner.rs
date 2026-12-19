// ABOUTME: The typed owner key of one pane on either backend: Herdr 1 and Core, never mixed.
// ABOUTME: Two separate wrappers and two separate lookups, so no Core target goes through Herdr 1.

//! One typed key per eligible agent pane, built from the runtime namespace, the
//! stable endpoint or machine ID, the workspace scope and the owning pane or
//! terminal ID (PRD H-01, ID-01). Herdr 1 reads its `ClientShellAgent`; Core
//! reads its own terminal address, `t7` or `box/t7`.
//!
//! The two adapters answer two types, [`Herdr1Key`] and [`CoreKey`], and
//! nothing converts one into the other, so the compiler refuses a Core target
//! handed to a Herdr 1 lookup.
//!
//! `boot_id`, the projection revision and `state_change_seq` stay outside the
//! key: they fence asynchronous work and do not change a mark, so reconnecting
//! to the same proven owner keeps its identity.

use spaceport_client::protocol::ClientShellAgent;

use super::allocator::Owner;
use super::hash::{self, owner_hash};

/// Which daemon owns a terminal. The runtime namespace is the scope's first
/// field, so a key on one backend can never equal a key on the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Runtime {
    Herdr1,
    Core,
}

impl Runtime {
    /// The runtime's name in the scope tuple.
    fn as_str(self) -> &'static str {
        match self {
            Self::Herdr1 => "herdr1",
            Self::Core => "core",
        }
    }
}

/// One Herdr 1 agent's owner key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Herdr1Key(Owner);

impl Herdr1Key {
    /// The owner this key names.
    pub(crate) fn owner(&self) -> &Owner {
        &self.0
    }

    /// The owner hash `H` of this key (PRD H-02).
    pub(crate) fn hash(&self) -> u32 {
        owner_hash(&self.0.scope, &self.0.id)
    }
}

/// One Core terminal's owner key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CoreKey(Owner);

impl CoreKey {
    /// The owner this key names.
    pub(crate) fn owner(&self) -> &Owner {
        &self.0
    }

    /// The owner hash `H` of this key (PRD H-02).
    pub(crate) fn hash(&self) -> u32 {
        owner_hash(&self.0.scope, &self.0.id)
    }
}

/// The key of Herdr 1 agent `agent` on the endpoint `endpoint_id`: its pane ID,
/// scoped to its workspace.
///
/// Neither wire type carries a creation generation, so this key is scoped to
/// the current attachment: a daemon that reused one `pane_id` under one
/// `boot_id` would give two panes one key. That limit is written down rather
/// than guessed at; the endpoint or `boot_id` a replaced pane arrives under is
/// what tells them apart (A5, #1372).
pub(crate) fn herdr1(endpoint_id: &str, agent: &ClientShellAgent) -> Herdr1Key {
    Herdr1Key(owner(
        Runtime::Herdr1,
        endpoint_id,
        &agent.workspace_id,
        &agent.pane_id,
    ))
}

/// The key of the Core terminal at `address` — `t7`, or `box/t7` on a machine
/// this core added — in `workspace_id` of the Core endpoint `core_id`.
pub(crate) fn core(core_id: &str, workspace_id: &str, address: &str) -> CoreKey {
    CoreKey(owner(Runtime::Core, core_id, workspace_id, address))
}

/// The owner one backend's scope and ID name. The scope is the compact JSON
/// array of the runtime, the endpoint and the workspace, so no two of them
/// concatenate into another owner's scope.
fn owner(runtime: Runtime, endpoint_id: &str, workspace_id: &str, id: &str) -> Owner {
    Owner::new(
        &hash::json_array(&[runtime.as_str(), endpoint_id, workspace_id]),
        id,
    )
}
