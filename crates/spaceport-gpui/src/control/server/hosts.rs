//! `host`, `ports`, `load`, and what the
//! window gathers about its hosts, read from the state it already keeps.
//! Nothing here starts a lookup, a scan, or a sample of its own; a request
//! answers from the latest one, and says why when there is none.
mod load;
mod mute;
mod ports;

#[cfg(test)]
mod tests;

use super::{Watches, in_free_window, in_window, socket, target, window_for};
use crate::i18n::Localize as _;
use crate::{
    SpaceportWindow,
    browser::PageOpened,
    control::protocol::{
        Call, Caller, ErrorCode, Response,
        hosts::{HostOp, Reply},
    },
};
use gpui::App;

pub(super) fn serve(
    call: Call<HostOp>,
    incoming: socket::Incoming,
    watches: &mut Watches,
    cx: &mut App,
) {
    let caller = &call.caller;
    let response = match call.op {
        HostOp::List => in_window(caller, cx, |view, _, cx| Response::Host {
            reply: Reply::Hosts {
                hosts: view.control_hosts(cx),
            },
        }),
        HostOp::Mute { host, muted } => in_window(caller, cx, |view, _, cx| {
            mute::set(view, caller, host.as_deref(), muted, cx)
        }),
        HostOp::Select { id } => in_free_window(caller, cx, |view, _, cx| {
            select(view, &id, |view, id| view.select_endpoint(id, cx))
        }),
        HostOp::Tag { id, tags } => in_window(caller, cx, |view, _, cx| tag(view, &id, tags, cx)),
        HostOp::Ports => in_window(caller, cx, |view, _, _| ports::list(view, caller)),
        HostOp::Load => in_window(caller, cx, |view, _, _| load::list(view)),
        HostOp::Forward { port } => in_window(caller, cx, |view, _, cx| {
            ports::forward(view, caller, port, cx)
        }),
        HostOp::Unforward { port } => in_window(caller, cx, |view, _, cx| {
            ports::unforward(view, caller, port, cx)
        }),
        HostOp::OpenPort { port } => return ports::open(call.caller, port, incoming, watches, cx),
    };
    incoming.respond(response);
}

/// The endpoint and workspace a request is about: the caller's own workspace
/// when this window shows it, else the window's focused workspace on its
/// selected host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Place {
    pub index: usize,
    pub endpoint: String,
    pub label: String,
    pub workspace: String,
}

impl Place {
    pub(super) fn of(view: &SpaceportWindow, caller: &Caller) -> Result<Self, Response> {
        let target = target(caller);
        let (index, workspace) = target
            .strictness()
            .iter()
            .find_map(|strict| view.control_target(&target, *strict))
            .ok_or_else(|| {
                Response::error(
                    ErrorCode::WorkspaceNotFound,
                    match &caller.workspace_id {
                        Some(id) => format!("This window does not show workspace {id}"),
                        None => "The window shows no workspace".into(),
                    },
                )
            })?;
        let endpoint = &view.endpoints[index];
        Ok(Self {
            index,
            endpoint: endpoint.id.clone(),
            label: endpoint.label.clone(),
            workspace,
        })
    }
}

/// The host named by ID, else by label.
fn named<'a>(
    view: &'a SpaceportWindow,
    name: &str,
) -> Result<&'a crate::endpoint::Endpoint, Response> {
    view.endpoints
        .iter()
        .find(|endpoint| endpoint.id == name)
        .or_else(|| {
            view.endpoints
                .iter()
                .find(|endpoint| endpoint.label.eq_ignore_ascii_case(name))
        })
        .ok_or_else(|| {
            Response::error(
                ErrorCode::NotFound,
                format!("No host is named {name}; `spaceport host list` lists them"),
            )
        })
}

/// Replaces the tags of the host named by ID or label.
fn tag(view: &mut SpaceportWindow, name: &str, tags: Vec<String>, cx: &mut App) -> Response {
    let endpoint = match named(view, name) {
        Ok(endpoint) => endpoint,
        Err(response) => return response,
    };
    let (id, label) = (endpoint.id.clone(), endpoint.label.clone());
    crate::device_tags::DeviceTags::set(cx, &id, tags);
    Response::done(format!("Tagged {label}"))
}

/// Shows the host named by ID or label. `choose` is the window's own
/// selection, as clicking the host in the sidebar does.
fn select(
    view: &mut SpaceportWindow,
    name: &str,
    choose: impl FnOnce(&mut SpaceportWindow, &str) -> crate::Result<()>,
) -> Response {
    let endpoint = match named(view, name) {
        Ok(endpoint) => endpoint,
        Err(response) => return response,
    };
    let (id, label) = (endpoint.id.clone(), endpoint.label.clone());
    if !endpoint.enabled() {
        return Response::error(
            ErrorCode::InvalidRequest,
            format!("Host {label} is turned off; turn it on in the sidebar first"),
        );
    }
    let reason = match choose(view, &id) {
        Ok(()) => return Response::done(format!("Showing {label}")),
        // The window's own words, which its status bar shows too.
        Err(crate::Error::Endpoint(
            error @ crate::endpoint::Error::SurfaceSwitchingUnsupported,
        )) => error.localize(),
        Err(_) => format!("Spaceport could not switch to {label}"),
    };
    Response::error(ErrorCode::Failed, reason)
}

/// The answer to a request that opened a URL with the system handler.
/// `None` is a page that opens later, through a tunnel still connecting.
pub(super) fn page_answer(how: Option<PageOpened>, done: impl FnOnce() -> String) -> Response {
    match how {
        Some(PageOpened::SystemBrowser) => Response::done(done()),
        None => Response::done(format!("{}, once its tunnel connects", done())),
        Some(PageOpened::Unreachable) => {
            Response::error(ErrorCode::Failed, "This window does not show that host")
        }
    }
}
