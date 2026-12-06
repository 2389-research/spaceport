// ABOUTME: Defines which session or workspace a mobile create action addresses.
// ABOUTME: Validates the new destination against the roster at submission.
use super::{ClientShellSnapshot, ObservedSnapshot, OwnedNavigationTarget};
use serde_json::Value;
use spaceport_client::response;
use std::sync::Arc;

pub(crate) enum FocusAction {
    Select(OwnedNavigationTarget),
    CreateTab {
        workspace: String,
        source_tab: Option<String>,
    },
    CreateWorkspace {
        label: String,
    },
}

impl From<OwnedNavigationTarget> for FocusAction {
    fn from(target: OwnedNavigationTarget) -> Self {
        Self::Select(target)
    }
}

impl FocusAction {
    pub(crate) fn reachable_in(&self, snapshot: &ClientShellSnapshot) -> bool {
        match self {
            Self::Select(target) => target.reachable_in(snapshot),
            Self::CreateTab {
                workspace,
                source_tab,
            } => {
                snapshot
                    .workspaces
                    .iter()
                    .any(|w| &w.workspace_id == workspace)
                    && source_tab.as_ref().is_none_or(|tab| {
                        snapshot.focused_workspace_id.as_ref() == Some(workspace)
                            && snapshot.focused_tab_id.as_ref() == Some(tab)
                    })
            }
            Self::CreateWorkspace { .. } => true,
        }
    }
}

#[derive(Clone)]
pub(crate) enum Kind {
    Tab { workspace: String },
    Workspace,
}

#[derive(Clone)]
pub(super) struct Creation {
    kind: Kind,
    before: Option<Arc<ClientShellSnapshot>>,
}

impl Creation {
    pub(super) fn new(kind: Kind, before: Option<&ObservedSnapshot>) -> Self {
        Self {
            kind,
            before: before.map(|s| Arc::clone(&s.snapshot)),
        }
    }

    pub(super) fn destination(&self, payload: &Value) -> Option<(OwnedNavigationTarget, String)> {
        let before = self.before.as_ref()?;
        let (target, workspace) = match &self.kind {
            Kind::Workspace => {
                let result = response::tagged(payload, "workspace_created").ok()?;
                let id = result["workspace"]["workspace_id"].as_str()?;
                if id.is_empty() {
                    return None;
                }
                (OwnedNavigationTarget::Workspace(id.into()), id)
            }
            Kind::Tab { workspace } => {
                let result = response::tagged(payload, "tab_created").ok()?;
                let tab = &result["tab"];
                let id = tab["tab_id"].as_str()?;
                if id.is_empty() || tab["workspace_id"].as_str()? != workspace {
                    return None;
                }
                (OwnedNavigationTarget::Tab(id.into()), workspace.as_str())
            }
        };
        target
            .exists_in(before, &before.boot_id)
            .is_err()
            .then(|| (target, workspace.to_owned()))
    }
}

/// A creation can change all three focus IDs. The terminal must belong to the requested workspace.
pub(super) fn shows_workspace(snapshot: &ClientShellSnapshot, workspace: &str) -> bool {
    snapshot.focused_workspace_id.as_deref() == Some(workspace)
        && snapshot.tabs.iter().any(|tab| {
            tab.workspace_id == workspace && Some(&tab.tab_id) == snapshot.focused_tab_id.as_ref()
        })
        && snapshot.panes.iter().any(|pane| {
            pane.workspace_id == workspace
                && Some(&pane.tab_id) == snapshot.focused_tab_id.as_ref()
                && Some(&pane.pane_id) == snapshot.focused_pane_id.as_ref()
        })
}
