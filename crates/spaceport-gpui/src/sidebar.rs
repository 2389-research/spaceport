// ABOUTME: Builds workspace and agent navigation in the sidebar.
// ABOUTME: Shares sidebar presentation and accessibility behavior with the window.
//! The sidebar: spaces and agents, the rows that show them, and the hover
//! menu a resting pointer opens.
// i18n: migrated

mod accessibility;
mod activity;
mod agents;
mod cell;
mod device_drag;
mod host_row;
mod hover;
mod layout;
mod metrics;
mod note_line;
mod order;
pub(crate) mod paint;
mod rail;
mod render;
mod reorder;
mod row;
mod search;
mod slide;
mod sticky;
mod surroundings;
mod tag_groups;
mod tokens;
mod view;
mod wash;
mod workspaces;

#[cfg(test)]
mod tests;

#[cfg(any(test, feature = "integration-test"))]
pub(crate) mod layout_tests;

#[cfg(all(feature = "integration-test", target_os = "macos"))]
pub(crate) mod native_tests;

#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) use render::{rex_state_text, rex_status};
pub(crate) use {
    activity::{Activity, ActivityPanel},
    agents::sections::Section as AgentSection,
    agents::{Indicators, agent_name, pane_name, state_label, status_indicator, status_text},
    metrics::{HOST_ARROW_WIDTH, HOVER_MENU_DELAY, HOVER_MENU_SLOP, STATUS_WIDTH},
    paint::label_text,
    rail::SidebarMode,
    render::NestedReveal,
    search::SidebarSearch,
    view::{AmbientView, SidebarView},
    workspaces::{workspace_entries, workspace_label},
};

pub(crate) use layout::SidebarMetrics;
pub(crate) use spaceport_sidebar::device_drag::{DeviceDrag, DevicePlan};
pub(crate) use spaceport_sidebar::hover::{HoverMenu, HoverRest, HoverVoid};
pub(crate) use spaceport_sidebar::order::step as sidebar_step;
pub(crate) use spaceport_sidebar::reorder::{MoveBlock, Plan, WorkspaceDrag, resolve};
pub(crate) use spaceport_sidebar::slide::SidebarSlide;

pub(crate) use view::{element as view_element, panel as view_panel};

use agents::agents_sort;
use metrics::*;
use row::RowBadge;
use workspaces::visible_workspace_entries;

pub(crate) const DEVICE_FOOTER_HEIGHT: f32 = 40.;

#[derive(Clone, Copy)]
pub(crate) enum SidebarDrag {
    Width {
        start: f32,
        width: f32,
    },
    Split,
    /// The locked ambient lane's height, dragged from its upper edge.
    Lane {
        /// Where the pointer came down, until it has moved far enough to be a
        /// drag rather than a click.
        pressed: Option<f32>,
    },
}
